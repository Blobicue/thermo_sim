//! Liquid Cooling, Spatial Die Hotspots, Heatsink Thermal Mass, and Acoustic Noise Engine
//!
//! Models AIO 360mm Liquid Coolers & Dual-Tower Air Coolers, thermal paste resistance (theta_TIM = 0.12 K/W),
//! heatsink thermal capacity (C_th = 350 J/K), 2D spatial core hotspot gradients T(x,y), IHS copper heat spreader
//! thermal mass diffusion delays, coolant temperature, fan RPM curves, and acoustic noise (dBA).

use crate::types::units::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoolerType {
    AirDualTower,
    LiquidAio360,
}

#[derive(Debug, Clone)]
pub struct SpatialDieHeatmap {
    /// 8 physical core temperatures (Kelvin)
    pub core_temperatures: [Kelvin; 8],
    /// 3D V-Cache stack temperature (Kelvin)
    pub vcache_temperature: Kelvin,
}

impl Default for SpatialDieHeatmap {
    fn default() -> Self {
        Self {
            core_temperatures: [Kelvin(300.15); 8],
            vcache_temperature: Kelvin(300.15),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoolingSystemModel {
    pub kind: CoolerType,
    /// Heatsink thermal capacity C_th (Joules / Kelvin) - e.g. 350 J/K
    pub thermal_capacity: f64,
    /// Thermal Interface Material (TIM) paste resistance theta_TIM (K/W) - e.g. 0.12 K/W
    pub theta_tim: f64,
    /// Copper IHS to coolant boundary thermal resistance theta_IHS_coolant (K/W) - e.g. 0.05 K/W
    pub theta_ihs_coolant: f64,
    /// Heatsink to ambient thermal resistance theta_HA (K/W) - e.g. 0.08 K/W
    pub theta_ha: f64,
    /// Current Heat Sink / Liquid Coolant Temperature (Kelvin)
    pub coolant_temp: Kelvin,
    /// Current Fan Speed (RPM)
    pub fan_rpm: f64,
    /// 2D Spatial Die Temperature Map
    pub die_heatmap: SpatialDieHeatmap,
    /// Integrated Heat Spreader (IHS) copper thermal mass temperature (Kelvin)
    pub ihs_spreader_temp: Kelvin,
}

impl Default for CoolingSystemModel {
    fn default() -> Self {
        Self {
            kind: CoolerType::LiquidAio360,
            thermal_capacity: 350.0,
            theta_tim: 0.12,
            theta_ihs_coolant: 0.05,
            theta_ha: 0.08,
            coolant_temp: Kelvin(300.15),
            fan_rpm: 800.0,
            die_heatmap: SpatialDieHeatmap::default(),
            ihs_spreader_temp: Kelvin(300.15),
        }
    }
}

impl CoolingSystemModel {
    pub fn new_aio_360() -> Self {
        Self::default()
    }

    pub fn new_air_cooler() -> Self {
        Self {
            kind: CoolerType::AirDualTower,
            thermal_capacity: 180.0,
            theta_tim: 0.15,
            theta_ihs_coolant: 0.08,
            theta_ha: 0.14,
            coolant_temp: Kelvin(300.15),
            fan_rpm: 900.0,
            die_heatmap: SpatialDieHeatmap::default(),
            ihs_spreader_temp: Kelvin(300.15),
        }
    }

    /// Step thermal mass dynamics forward by dt seconds under 8-core localized power inputs
    /// Models a 2x4 CCD 2D lateral silicon thermal RC grid + vertical 3D V-Cache silicon stack.
    pub fn step_spatial_thermal_mass(
        &mut self,
        core_powers: &[Watts; 8],
        ambient_temp: Kelvin,
        dt: Seconds,
    ) -> Kelvin {
        self.step_2d_ccd_thermal_mesh(core_powers, Watts(1.2), ambient_temp, dt)
    }

    /// Step 2x4 CCD 2D spatial thermal RC grid + vertical 3D V-Cache stack forward by `dt`.
    ///
    /// Physical layout (2 rows x 4 columns on CCD silicon):
    ///   [ Core 0 ] [ Core 1 ] [ Core 2 ] [ Core 3 ]
    ///   [ Core 4 ] [ Core 5 ] [ Core 6 ] [ Core 7 ]
    ///   + 64MB 3D V-Cache SRAM stacked vertically above the CCD (adds vertical thermal impedance).
    pub fn step_2d_ccd_thermal_mesh(
        &mut self,
        core_powers: &[Watts; 8],
        vcache_power: Watts,
        ambient_temp: Kelvin,
        dt: Seconds,
    ) -> Kelvin {
        let mut max_hotspot = ambient_temp.0;
        // 1. Dynamic Fan Speed Airflow Thermal Resistance Coupling: theta_HA(RPM) = base * (1500 / RPM)^0.6
        let base_theta_ha = if self.kind == CoolerType::LiquidAio360 {
            0.08
        } else {
            0.14
        };
        self.theta_ha = base_theta_ha * (1500.0 / self.fan_rpm.max(500.0)).powf(0.6);

        // 2. Vertical 3D V-Cache stack raises effective junction-to-IHS thermal impedance
        //    (vertical TSV + hybrid-bonding silicon stack adds ~0.06 K/W per core)
        let theta_vcache_vertical = 0.06_f64;
        let base_die_temp = self.ihs_spreader_temp.0.max(ambient_temp.0);
        let mut raw_temps = [0.0; 8];
        for i in 0..8 {
            let core_p = core_powers[i].0;
            // Effective per-core thermal resistance through 3D V-Cache + TIM
            let r_core_to_ihs = (self.theta_tim * 4.0) + theta_vcache_vertical;
            raw_temps[i] = base_die_temp + (core_p * r_core_to_ihs);
        }

        // 3. 2D lateral silicon heat diffusion across 2x4 CCD neighbors (left, right, up/down)
        let mut diffused_temps = [0.0; 8];
        for i in 0..8 {
            let row = i / 4;
            let col = i % 4;
            let mut neighbor_delta = 0.0_f64;
            let mut neighbor_count = 0.0_f64;
            if col > 0 {
                neighbor_delta += raw_temps[i - 1] - raw_temps[i];
                neighbor_count += 1.0;
            }
            if col < 3 {
                neighbor_delta += raw_temps[i + 1] - raw_temps[i];
                neighbor_count += 1.0;
            }
            // Vertical row neighbor on the 2x4 CCD
            let opp_row_idx = (1 - row) * 4 + col;
            neighbor_delta += raw_temps[opp_row_idx] - raw_temps[i];
            neighbor_count += 1.0;

            let coupling_coeff = 0.14 / neighbor_count.max(1.0);
            let final_temp = raw_temps[i] + neighbor_delta * coupling_coeff;
            diffused_temps[i] = final_temp;
            self.die_heatmap.core_temperatures[i] = Kelvin(final_temp);
            if final_temp > max_hotspot {
                max_hotspot = final_temp;
            }
        }

        // 4. 3D V-Cache stack temperature: thermally coupled to the mean CCD silicon below it
        //    plus its own SRAM leakage/access power through the upper TIM path
        let mean_core_temp = diffused_temps.iter().sum::<f64>() / 8.0;
        let vcache_temp = (0.65 * mean_core_temp + 0.35 * base_die_temp)
            + (vcache_power.0 * (self.theta_tim + theta_vcache_vertical));
        self.die_heatmap.vcache_temperature = Kelvin(vcache_temp);
        if vcache_temp > max_hotspot {
            max_hotspot = vcache_temp;
        }

        let total_power: f64 = core_powers.iter().map(|p| p.0).sum::<f64>() + vcache_power.0;

        // 5. Copper IHS Spreader thermal mass delay targeting coolant temperature + die heat flux
        let target_ihs =
            self.coolant_temp.0.max(ambient_temp.0) + (total_power * self.theta_ihs_coolant);
        let delta_ihs = (target_ihs - self.ihs_spreader_temp.0) * (dt.0 / 0.05).min(1.0);
        self.ihs_spreader_temp = Kelvin(self.ihs_spreader_temp.0 + delta_ihs);

        // 6. Coolant heat accumulation from IHS heat transfer
        let heat_dissipated_to_air = (self.coolant_temp.0 - ambient_temp.0) / self.theta_ha;
        let net_power = total_power - heat_dissipated_to_air;
        let delta_t_coolant = (net_power * dt.0) / self.thermal_capacity;

        self.coolant_temp = Kelvin(self.coolant_temp.0 + delta_t_coolant);

        // Adjust Fan RPM curve based on coolant temperature (800 RPM at 30°C -> 2200 RPM at 70°C)
        let temp_c = self.coolant_temp.0 - 273.15;
        let rpm_factor = ((temp_c - 30.0) / 40.0).clamp(0.0, 1.0);
        self.fan_rpm = 800.0 + (1400.0 * rpm_factor);

        Kelvin(max_hotspot)
    }

    /// Step the 2x4 CCD 2D spatial thermal RC grid + vertical 3D V-Cache stack with finite
    /// per-core silicon die thermal capacitance (`core_thermal_tau_s`).
    ///
    /// Unlike `step_2d_ccd_thermal_mesh` (which evaluates instantaneous per-core steady state),
    /// this integrates each core's local junction temperature via first-order exponential RC
    /// relaxation: `T_i(t + dt) = T_i(t) + (T_target_i - T_i(t)) * (1 - exp(-dt / tau))`.
    /// This captures real silicon thermal inertia so hot cores retain residual heat and cool
    /// gradually after a thread migrates away, while cold idle cores warm smoothly upon intake.
    pub fn step_2d_ccd_transient_rc(
        &mut self,
        core_powers: &[Watts; 8],
        vcache_power: Watts,
        ambient_temp: Kelvin,
        dt: Seconds,
        core_thermal_tau_s: f64,
    ) -> Kelvin {
        let base_theta_ha = if self.kind == CoolerType::LiquidAio360 {
            0.08
        } else {
            0.14
        };
        self.theta_ha = base_theta_ha * (1500.0 / self.fan_rpm.max(500.0)).powf(0.6);

        let theta_vcache_vertical = 0.06_f64;
        let base_die_temp = self.ihs_spreader_temp.0.max(ambient_temp.0);
        let mut raw_targets = [0.0_f64; 8];
        for i in 0..8 {
            let core_p = core_powers[i].0;
            let r_core_to_ihs = (self.theta_tim * 4.0) + theta_vcache_vertical;
            raw_targets[i] = base_die_temp + (core_p * r_core_to_ihs);
        }

        // 2D lateral silicon heat diffusion across 2x4 CCD neighbors
        let mut diffused_targets = [0.0_f64; 8];
        for i in 0..8 {
            let row = i / 4;
            let col = i % 4;
            let mut neighbor_delta = 0.0_f64;
            let mut neighbor_count = 0.0_f64;
            if col > 0 {
                neighbor_delta += raw_targets[i - 1] - raw_targets[i];
                neighbor_count += 1.0;
            }
            if col < 3 {
                neighbor_delta += raw_targets[i + 1] - raw_targets[i];
                neighbor_count += 1.0;
            }
            let opp_row_idx = (1 - row) * 4 + col;
            neighbor_delta += raw_targets[opp_row_idx] - raw_targets[i];
            neighbor_count += 1.0;

            let coupling_coeff = 0.14 / neighbor_count.max(1.0);
            diffused_targets[i] = raw_targets[i] + neighbor_delta * coupling_coeff;
        }

        // First-order exponential RC thermal mass integration per core
        let alpha = if core_thermal_tau_s <= 0.0 {
            1.0
        } else {
            1.0 - (-dt.0 / core_thermal_tau_s).exp()
        };

        let mut max_hotspot = ambient_temp.0;
        let mut current_temps = [0.0_f64; 8];
        for i in 0..8 {
            let prev = self.die_heatmap.core_temperatures[i].0.max(ambient_temp.0);
            let next = prev + (diffused_targets[i] - prev) * alpha;
            current_temps[i] = next;
            self.die_heatmap.core_temperatures[i] = Kelvin(next);
            if next > max_hotspot {
                max_hotspot = next;
            }
        }

        // 3D V-Cache vertical stack tracks the transient mean CCD die temperature
        let mean_core_temp = current_temps.iter().sum::<f64>() / 8.0;
        let vcache_target = (0.65 * mean_core_temp + 0.35 * base_die_temp)
            + (vcache_power.0 * (self.theta_tim + theta_vcache_vertical));
        let prev_vcache = self.die_heatmap.vcache_temperature.0.max(ambient_temp.0);
        let vcache_temp = prev_vcache + (vcache_target - prev_vcache) * alpha;
        self.die_heatmap.vcache_temperature = Kelvin(vcache_temp);
        if vcache_temp > max_hotspot {
            max_hotspot = vcache_temp;
        }

        let total_power: f64 = core_powers.iter().map(|p| p.0).sum::<f64>() + vcache_power.0;

        let target_ihs =
            self.coolant_temp.0.max(ambient_temp.0) + (total_power * self.theta_ihs_coolant);
        let delta_ihs = (target_ihs - self.ihs_spreader_temp.0) * (dt.0 / 0.05).min(1.0);
        self.ihs_spreader_temp = Kelvin(self.ihs_spreader_temp.0 + delta_ihs);

        let heat_dissipated_to_air = (self.coolant_temp.0 - ambient_temp.0) / self.theta_ha;
        let net_power = total_power - heat_dissipated_to_air;
        let delta_t_coolant = (net_power * dt.0) / self.thermal_capacity;
        self.coolant_temp = Kelvin(self.coolant_temp.0 + delta_t_coolant);

        let temp_c = self.coolant_temp.0 - 273.15;
        let rpm_factor = ((temp_c - 30.0) / 40.0).clamp(0.0, 1.0);
        self.fan_rpm = 800.0 + (1400.0 * rpm_factor);

        Kelvin(max_hotspot)
    }

    /// Step scalar thermal mass dynamics forward by dt seconds under total dissipated power
    pub fn step_thermal_mass(
        &mut self,
        dissipated_power: Watts,
        ambient_temp: Kelvin,
        dt: Seconds,
    ) -> Kelvin {
        let core_p = Watts(dissipated_power.0 / 8.0);
        self.step_spatial_thermal_mass(&[core_p; 8], ambient_temp, dt)
    }

    /// Calculate acoustic fan noise output level in dBA
    pub fn acoustic_noise_dba(&self) -> f64 {
        let rpm_ratio = self.fan_rpm / 800.0;
        18.0 + (12.0 * rpm_ratio.log2())
    }

    /// Estimate remaining seconds until thermal throttling under continuous power load
    pub fn time_to_thermal_throttle(&self, continuous_power: Watts, t_throttle_k: f64) -> Seconds {
        let delta_t_remaining = t_throttle_k - self.coolant_temp.0;
        if delta_t_remaining <= 0.0 {
            return Seconds(0.0);
        }
        let net_power = (continuous_power.0 - 120.0).max(1.0);
        let seconds = (delta_t_remaining * self.thermal_capacity) / net_power;
        Seconds(seconds)
    }
}
