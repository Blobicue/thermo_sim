//! Scalable Semiconductor Transistor Model (N-MOS & P-MOS)
//!
//! Implements exact 5nm FinFET semiconductor physics: Velocity saturation, DIBL,
//! dynamic oxide capacitance (EOT vs High-k), quantum tunneling leakage, sub-threshold leakage scaling,
//! and static power dissipation.

use crate::physics::constants::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

/// Transistor Type (NMOS or PMOS)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransistorType {
    NMOS,
    PMOS,
}

/// Oxide Permittivity (SiO2): 3.9 * epsilon_0 (F/m)
pub const EPSILON_OX_SIO2: f64 = EPSILON_SIO2 * VACUUM_PERMITTIVITY;

/// High-k Permittivity (HfO2): 25.0 * epsilon_0 (F/m)
pub const EPSILON_OX_HFO2: f64 = EPSILON_HFO2 * VACUUM_PERMITTIVITY;

/// Oxide Dielectric Breakdown Electric Field (V/cm)
pub const DIELECTRIC_BREAKDOWN_LIMIT_V_PER_CM: f64 = 1.0e7;

/// Carrier Saturation Velocity in Silicon (m/s)
pub const CARRIER_SATURATION_VELOCITY: f64 = 1.0e5; // 10^7 cm/s = 10^5 m/s

/// DIBL (Drain-Induced Barrier Lowering) Coefficient
pub const DIBL_COEFFICIENT: f64 = 0.05; // 50 mV/V

#[derive(Debug, Clone)]
pub struct ScalableTransistor {
    pub kind: TransistorType,
    /// Channel Width (meters) - e.g. 50 nm = 50e-9 m
    pub width: Meters,
    /// Channel Length (meters) - e.g. 5 nm = 5e-9 m
    pub length: Meters,
    /// Equivalent Oxide Thickness EOT (meters) - e.g. 1.2 nm = 1.2e-9 m
    pub tox: Meters,
    /// Threshold Voltage (Volts) - e.g. 0.35 V
    pub v_th: Volts,
    /// Electron/Hole Mobility (m^2 / V*s)
    pub mobility: f64,
    /// Operating Temperature (Kelvin)
    pub temp: Kelvin,
    /// Dynamic operating lifetime accumulation (nanoseconds)
    pub elapsed_lifetime_ns: f64,
}

impl ScalableTransistor {
    /// Create a new N-MOS transistor with modern 5nm FinFET-equivalent dimensions
    pub fn new_nmos_5nm() -> Self {
        Self {
            kind: TransistorType::NMOS,
            width: Meters(50.0e-9), // 50 nm total fin width
            length: Meters(5.0e-9), // 5 nm gate length
            tox: Meters(1.2e-9),    // 1.2 nm EOT gate oxide
            v_th: Volts(0.35),      // 0.35 V threshold
            mobility: 0.04,         // electron mobility
            temp: Kelvin(ROOM_TEMP_KELVIN),
            elapsed_lifetime_ns: 100.0,
        }
    }

    /// Create a new P-MOS transistor with modern 5nm FinFET-equivalent dimensions
    pub fn new_pmos_5nm() -> Self {
        Self {
            kind: TransistorType::PMOS,
            width: Meters(50.0e-9),
            length: Meters(5.0e-9),
            tox: Meters(1.2e-9),
            v_th: Volts(0.35),
            mobility: 0.015, // hole mobility is lower
            temp: Kelvin(ROOM_TEMP_KELVIN),
            elapsed_lifetime_ns: 100.0,
        }
    }

    /// Calculate Gate Oxide Capacitance per unit area: C_ox = eps_ox / t_ox (F/m^2) using High-k HfO2
    pub fn oxide_capacitance_per_area(&self) -> f64 {
        EPSILON_OX_HFO2 / self.tox.0
    }

    /// Calculate Total Gate Capacitance: C_gate = C_ox * W * L (Farads)
    pub fn total_gate_capacitance(&self) -> Farads {
        let c_ox = self.oxide_capacitance_per_area();
        let c_gate = c_ox * self.width.0 * self.length.0;
        Farads(c_gate)
    }

    /// Calculate Dynamic Sub-Threshold Swing Factor: n = 1 + (C_depletion / C_ox)
    /// Coupled dynamically to tox (C_ox = eps_ox / tox)
    pub fn subthreshold_swing_factor_n(&self) -> f64 {
        let c_ox = self.oxide_capacitance_per_area();
        let c_depletion = 1.0e-3; // typical depletion capacitance (F/m^2)
        1.0 + (c_depletion / c_ox)
    }

    /// Calculate Physical Sub-Threshold Swing (S = n * V_T * ln(10)) in mV/decade
    pub fn calculate_subthreshold_swing_mv_per_dec(&self) -> f64 {
        let n = self.subthreshold_swing_factor_n();
        let v_t = (BOLTZMANN_K * self.temp.0) / ELEMENTARY_CHARGE;
        let s_volts = n * v_t * std::f64::consts::LN_10;
        s_volts * 1000.0 // convert to mV/dec
    }

    /// Verify Boltzmann Tyranny limit (S >= 60 mV/dec at 300K)
    pub fn verify_boltzmann_tyranny(
        &self,
        configured_swing_mv_per_dec: f64,
    ) -> Result<(), ThermoSimError> {
        let min_physical_swing = self.calculate_subthreshold_swing_mv_per_dec();
        if configured_swing_mv_per_dec < min_physical_swing {
            Err(ThermoSimError::BoltzmannTyrannyViolation {
                configured_swing_mv_per_dec,
                min_physical_swing_mv_per_dec: min_physical_swing,
            })
        } else {
            Ok(())
        }
    }

    /// Verify Gate Oxide Electric Field against Dielectric Breakdown (E_ox = V_gs / t_ox)
    pub fn verify_dielectric_breakdown(&self, v_gs: Volts) -> Result<(), ThermoSimError> {
        let tox_cm = self.tox.0 * 100.0; // convert to cm
        let e_field_v_per_cm = v_gs.0.abs() / tox_cm;

        if e_field_v_per_cm > DIELECTRIC_BREAKDOWN_LIMIT_V_PER_CM {
            Err(ThermoSimError::DielectricBreakdown {
                electric_field_v_per_cm: e_field_v_per_cm,
                breakdown_limit_v_per_cm: DIELECTRIC_BREAKDOWN_LIMIT_V_PER_CM,
            })
        } else {
            Ok(())
        }
    }

    /// Calculate 5nm FinFET Velocity-Saturated Saturation Drain Current with DIBL and CLM:
    /// I_ds_sat = W * C_ox * v_sat * (V_gs - V_th_eff) * (1 + lambda * V_ds)
    pub fn calculate_saturation_drain_current_ds(
        &self,
        v_gs: Volts,
        v_ds: Volts,
    ) -> Result<f64, ThermoSimError> {
        self.verify_dielectric_breakdown(v_gs)?;

        // Effective V_th with Drain-Induced Barrier Lowering (DIBL) at V_ds and dynamic BTI aging
        let bti_drift = self
            .calculate_bti_threshold_drift(self.elapsed_lifetime_ns)
            .0;
        let v_th_eff = (self.v_th.0 + bti_drift - (DIBL_COEFFICIENT * v_ds.0)).max(0.01);

        if v_gs.0 < v_th_eff {
            return Err(ThermoSimError::InsufficientGateDrive {
                v_gs,
                v_th: Volts(v_th_eff),
            });
        }

        let c_ox = self.oxide_capacitance_per_area();
        let v_overdrive = v_gs.0 - v_th_eff;
        let clm_factor = 1.0 + 0.05 * v_ds.0; // Channel Length Modulation lambda = 0.05 V^-1

        // 5nm FinFET Velocity Saturation regime (linear overdrive scaling)
        let i_ds_sat = self.width.0 * c_ox * CARRIER_SATURATION_VELOCITY * v_overdrive * clm_factor;
        Ok(i_ds_sat)
    }

    pub fn calculate_saturation_drain_current(&self, v_gs: Volts) -> Result<f64, ThermoSimError> {
        self.calculate_saturation_drain_current_ds(v_gs, v_gs)
    }

    /// Calculate Bias Temperature Instability (BTI/HCI) threshold voltage aging drift (Volts)
    /// Follows physical fractional power-law dependence: Delta V_th ~ T^2 * t^n (where n = 0.25)
    pub fn calculate_bti_threshold_drift(&self, elapsed_ns: f64) -> Volts {
        let temp_factor = (self.temp.0 / ROOM_TEMP_KELVIN).powi(2);
        let time_factor = (elapsed_ns.max(0.001)).powf(0.25);
        Volts(0.0025 * temp_factor * time_factor)
    }

    /// Calculate Static Sub-Threshold Leakage Current at Operating Temperature T (Amperes)
    pub fn calculate_subthreshold_leakage_current(&self, v_ds: Volts) -> f64 {
        let n = self.subthreshold_swing_factor_n();
        let v_t = (BOLTZMANN_K * self.temp.0) / ELEMENTARY_CHARGE;
        let bti_drift = self
            .calculate_bti_threshold_drift(self.elapsed_lifetime_ns)
            .0;
        let v_th_eff = (self.v_th.0 + bti_drift - (DIBL_COEFFICIENT * v_ds.0)).max(0.01);

        let i_0 = 1.0e-7 * (self.width.0 / self.length.0); // reference sub-threshold current
        let temp_factor = (self.temp.0 / ROOM_TEMP_KELVIN).powi(2);

        let exponent = -v_th_eff / (n * v_t);
        let i_sub = i_0 * temp_factor * exponent.exp() * (1.0 - (-v_ds.0 / v_t).exp());
        i_sub.max(1.0e-12)
    }

    /// Calculate Quantum Tunneling Gate Leakage Current (Amperes) with Breakdown Check
    pub fn calculate_gate_tunneling_leakage_current(
        &self,
        v_gs: Volts,
    ) -> Result<f64, ThermoSimError> {
        self.verify_dielectric_breakdown(v_gs)?;
        let e_field = v_gs.0.abs() / self.tox.0; // V/m
        let area = self.width.0 * self.length.0;
        let a_const = 1.5e-6; // Fowler-Nordheim pre-factor
        let b_const = 2.5e10; // tunneling barrier factor

        if e_field <= 0.0 {
            return Ok(0.0);
        }
        Ok(area * a_const * (e_field * e_field) * (-b_const / e_field).exp())
    }

    /// Calculate Poole-Frenkel Trap-Assisted High-Temperature Oxide Leakage Current (Amperes)
    pub fn calculate_poole_frenkel_leakage_current(&self, v_gs: Volts) -> f64 {
        let e_field = (v_gs.0.abs() / self.tox.0).max(1.0e4); // V/m
        let area = self.width.0 * self.length.0;
        let phi_b = 1.35; // HfO2-silicon trap barrier height (1.35 eV)
        let q = ELEMENTARY_CHARGE;
        let k_b = BOLTZMANN_K;
        let eps_ox = EPSILON_HFO2 * VACUUM_PERMITTIVITY;

        let beta_pf = (q / (std::f64::consts::PI * eps_ox)).sqrt();
        let pf_exponent = ((beta_pf * q * e_field.sqrt()) - phi_b * q) / (k_b * self.temp.0);

        let i_pf = area * e_field * 1.0e-16 * pf_exponent.exp();
        i_pf.clamp(0.0, 1.0e-6)
    }

    /// Calculate Total Static Leakage Power Dissipation P_leakage(T) = I_sub * V_ds + (I_gate + I_pf) * V_gs (Watts)
    pub fn calculate_static_leakage_power_full(&self, v_gs: Volts, v_ds: Volts) -> Watts {
        let i_sub = self.calculate_subthreshold_leakage_current(v_ds);
        let i_gate = self
            .calculate_gate_tunneling_leakage_current(v_gs)
            .unwrap_or(1.0e-6);
        let i_pf = self.calculate_poole_frenkel_leakage_current(v_gs);

        let p_sub = i_sub * v_ds.0;
        let p_gate = (i_gate + i_pf) * v_gs.0.abs();
        Watts(p_sub + p_gate)
    }

    pub fn calculate_static_leakage_power(&self, v_ds: Volts) -> Watts {
        self.calculate_static_leakage_power_full(v_ds, v_ds)
    }

    /// Dynamically update junction temperature based on dissipated power and thermal resistance theta_ja (K/W)
    pub fn update_junction_temperature(
        &mut self,
        dissipated_power: Watts,
        ambient_temp: Kelvin,
        theta_ja: f64,
    ) {
        let t_junction = ambient_temp.0 + (dissipated_power.0 * theta_ja);
        self.temp = Kelvin(t_junction);
    }

    /// Calculate Dynamic Switching Capacitance including Miller Effect C_gd amplification: C_eff = C_gate + (1 + A_v) * C_gd
    pub fn total_effective_switching_capacitance(&self) -> Farads {
        let c_gate = self.total_gate_capacitance().0;
        let c_gd_overlap = 0.20 * c_gate; // 20% gate-drain overlap capacitance
        let voltage_gain_av = 5.0; // Typical 5nm FinFET inverter stage voltage gain
        let c_miller = (1.0 + voltage_gain_av) * c_gd_overlap;
        Farads(c_gate + c_miller)
    }

    /// Calculate Intrinsic Gate Switching Delay: tau_gate = (C_eff * V_DD) / I_ds_sat
    pub fn calculate_intrinsic_switching_delay(
        &self,
        v_dd: Volts,
    ) -> Result<Seconds, ThermoSimError> {
        let c_eff = self.total_effective_switching_capacitance().0;
        let i_ds_sat = self.calculate_saturation_drain_current(v_dd)?;

        let tau = (c_eff * v_dd.0) / i_ds_sat;
        Ok(Seconds(tau))
    }

    /// Execute a Gate Switch transition (0 -> 1 or 1 -> 0), validating physical switching pulse width
    pub fn switch_gate(&self, v_dd: Volts, pulse_width: Seconds) -> Result<Joules, ThermoSimError> {
        let intrinsic_delay = self.calculate_intrinsic_switching_delay(v_dd)?;

        if pulse_width < intrinsic_delay {
            return Err(ThermoSimError::TransistorSwitchingTimeout {
                pulse_width,
                intrinsic_delay,
            });
        }

        // Dynamic Switching Energy: E_dynamic = 0.5 * C_eff * V_DD^2
        let c_eff = self.total_effective_switching_capacitance().0;
        let e_dynamic = Joules(0.5 * c_eff * v_dd.0.powi(2));

        Ok(e_dynamic)
    }
}
