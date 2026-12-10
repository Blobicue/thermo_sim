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
    pub fn step_spatial_thermal_mass(
        &mut self,
        core_powers: &[Watts; 8],
        ambient_temp: Kelvin,
        dt: Seconds,
    ) -> Kelvin {
        let mut max_hotspot = ambient_temp.0;
        // 1. Dynamic Fan Speed Airflow Thermal Resistance Coupling: theta_HA(RPM) = 0.08 * (1500 / RPM)^0.6
        let base_theta_ha = if self.kind == CoolerType::LiquidAio360 {
            0.08
        } else {
            0.14
        };
        self.theta_ha = base_theta_ha * (1500.0 / self.fan_rpm.max(500.0)).powf(0.6);

        // 2. Calculate per-core spatial hotspots T_core[i] with lateral silicon heat diffusion between adjacent cores
        let mut raw_temps = [0.0; 8];
        for i in 0..8 {
            let core_p = core_powers[i].0;
            raw_temps[i] = self.ihs_spreader_temp.0 + (core_p * self.theta_tim * 4.0);
        }

        // Apply lateral thermal diffusion across adjacent cores
        for i in 0..8 {
            let left = if i > 0 {
                raw_temps[i - 1]
            } else {
                raw_temps[i]
            };
            let right = if i < 7 {
                raw_temps[i + 1]
            } else {
                raw_temps[i]
            };
            let diffusion_heat = ((left - raw_temps[i]) + (right - raw_temps[i])) / 10.0;
            let final_temp = raw_temps[i] + diffusion_heat;
            self.die_heatmap.core_temperatures[i] = Kelvin(final_temp);
            if final_temp > max_hotspot {
                max_hotspot = final_temp;
            }
        }

        let total_power: f64 = core_powers.iter().map(|p| p.0).sum();

        // 3. Copper IHS Spreader thermal mass delay targeting coolant temperature + die heat flux
        let target_ihs = self.coolant_temp.0 + (total_power * self.theta_ihs_coolant);
        let delta_ihs = (target_ihs - self.ihs_spreader_temp.0) * (dt.0 / 0.05).min(1.0);
        self.ihs_spreader_temp = Kelvin(self.ihs_spreader_temp.0 + delta_ihs);

        // 4. Coolant heat accumulation from IHS heat transfer
        let heat_transferred_from_ihs =
            (self.ihs_spreader_temp.0 - self.coolant_temp.0) / self.theta_ihs_coolant;
        let heat_dissipated_to_air = (self.coolant_temp.0 - ambient_temp.0) / self.theta_ha;
        let _net_heat_rate = heat_transferred_from_ihs - heat_dissipated_to_air;
        let net_power = total_power - heat_dissipated_to_air;
        let delta_t_coolant = (net_power * dt.0) / self.thermal_capacity;

        self.coolant_temp = Kelvin(self.coolant_temp.0 + delta_t_coolant);

        // Adjust Fan RPM curve based on coolant temperature (800 RPM at 30°C -> 2200 RPM at 70°C)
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
