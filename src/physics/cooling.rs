//! Liquid Cooling, Heatsink Thermal Mass, and Acoustic Noise Engine
//!
//! Models AIO 360mm Liquid Coolers & Dual-Tower Air Coolers, thermal paste resistance (theta_TIM = 0.15 K/W),
//! heatsink thermal capacity (C_th = 250 J/K), coolant temperature, fan RPM curves, and acoustic noise (dBA).

use crate::types::units::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoolerType {
    AirDualTower,
    LiquidAio360,
}

#[derive(Debug, Clone)]
pub struct CoolingSystemModel {
    pub kind: CoolerType,
    /// Heatsink thermal capacity C_th (Joules / Kelvin) - e.g. 250 J/K
    pub thermal_capacity: f64,
    /// Thermal Interface Material (TIM) paste resistance theta_TIM (K/W) - e.g. 0.15 K/W
    pub theta_tim: f64,
    /// Heatsink to ambient thermal resistance theta_HA (K/W) - e.g. 0.10 K/W
    pub theta_ha: f64,
    /// Current Heat Sink / Liquid Coolant Temperature (Kelvin)
    pub coolant_temp: Kelvin,
    /// Current Fan Speed (RPM)
    pub fan_rpm: f64,
}

impl Default for CoolingSystemModel {
    fn default() -> Self {
        Self {
            kind: CoolerType::LiquidAio360,
            thermal_capacity: 350.0, // 350 J/K high liquid thermal capacity
            theta_tim: 0.12,         // 0.12 K/W premium TIM paste
            theta_ha: 0.08,          // 0.08 K/W 360mm radiator
            coolant_temp: Kelvin(300.15),
            fan_rpm: 800.0,          // 800 RPM baseline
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
            theta_ha: 0.14,
            coolant_temp: Kelvin(300.15),
            fan_rpm: 900.0,
        }
    }

    /// Step thermal mass dynamics forward by dt seconds under dissipated power input
    pub fn step_thermal_mass(&mut self, dissipated_power: Watts, ambient_temp: Kelvin, dt: Seconds) -> Kelvin {
        // Power flowing into coolant/heatsink: P_in = (T_junction - T_coolant) / theta_TIM
        let t_junction = ambient_temp.0 + (dissipated_power.0 * (self.theta_tim + self.theta_ha));
        
        // Heat transfer: dT_coolant = (P_dissipated - (T_coolant - T_ambient) / theta_HA) * dt / C_th
        let heat_dissipated_to_air = (self.coolant_temp.0 - ambient_temp.0) / self.theta_ha;
        let net_power = dissipated_power.0 - heat_dissipated_to_air;
        let delta_t_coolant = (net_power * dt.0) / self.thermal_capacity;

        self.coolant_temp = Kelvin(self.coolant_temp.0 + delta_t_coolant);

        // Adjust Fan RPM curve based on coolant temperature (800 RPM at 30°C -> 2200 RPM at 70°C)
        let temp_c = self.coolant_temp.0 - 273.15;
        let rpm_factor = ((temp_c - 30.0) / 40.0).clamp(0.0, 1.0);
        self.fan_rpm = 800.0 + (1400.0 * rpm_factor);

        Kelvin(t_junction)
    }

    /// Calculate acoustic fan noise output level in dBA
    pub fn acoustic_noise_dba(&self) -> f64 {
        // Baseline 18 dBA at 800 RPM scaling to 42 dBA at 2200 RPM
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
