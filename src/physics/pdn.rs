//! Power Delivery Network (PDN) & Transient Voltage Droop Engine
//!
//! Models PCB trace inductance (L = 0.5 nH), decoupling capacitance (C_dec = 10 µF),
//! Equivalent Series Resistance (R_esr = 2.5 mΩ), Equivalent Series Inductance (L_esl = 0.1 nH),
//! current derivative transient (di/dt), and VRM PID loop voltage recovery.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// Minimum allowable operating supply voltage before digital brownout occurs (0.95 V)
pub const MIN_OPERATING_VDD_THRESHOLD: f64 = 0.95;

#[derive(Debug, Clone)]
pub struct PowerDeliveryNetwork {
    /// Nominal supply voltage V_DD (Volts)
    pub nominal_v_dd: Volts,
    /// PCB power plane trace inductance L_trace (Henries) - e.g. 0.5 nH = 0.5e-9 H
    pub trace_inductance: f64,
    /// On-die decoupling capacitance C_dec (Farads) - e.g. 10 µF = 10.0e-6 F
    pub dec_capacitance: f64,
    /// Capacitor Equivalent Series Resistance R_esr (Ohms) - e.g. 2.5 mΩ
    pub r_esr: f64,
    /// Capacitor Equivalent Series Inductance L_esl (Henries) - e.g. 0.1 nH
    pub l_esl: f64,
    /// Previous cycle current draw (Amperes)
    pub last_current_draw: f64,
    /// Accumulated charge deficit in decoupling capacitor Q_deficit (Coulombs)
    pub q_deficit: f64,
}

impl Default for PowerDeliveryNetwork {
    fn default() -> Self {
        Self {
            nominal_v_dd: Volts(1.10),
            trace_inductance: 0.5e-9,  // 0.5 nH
            dec_capacitance: 10.0e-6,  // 10 µF
            r_esr: 0.0025,             // 2.5 mΩ
            l_esl: 0.1e-9,             // 0.1 nH
            last_current_draw: 5.0,    // 5.0 A baseline current
            q_deficit: 0.0,
        }
    }
}

impl PowerDeliveryNetwork {
    pub fn new(nominal_v_dd: Volts) -> Self {
        Self {
            nominal_v_dd,
            trace_inductance: 0.5e-9,
            dec_capacitance: 10.0e-6,
            r_esr: 0.0025,
            l_esl: 0.1e-9,
            last_current_draw: 5.0,
            q_deficit: 0.0,
        }
    }

    /// Evaluate current derivative di/dt and calculate effective transient supply voltage
    /// V_effective = V_DD - (I_draw * R_esr + (L_trace + L_esl) * di/dt + Q_deficit / C_dec)
    pub fn evaluate_voltage_droop(
        &mut self,
        new_current_draw: f64,
        clock_period: Seconds,
    ) -> Result<Volts, ThermoSimError> {
        let delta_i = new_current_draw - self.last_current_draw;
        let di_dt = delta_i / clock_period.0;
        self.last_current_draw = new_current_draw;

        // Electromigration Black's equation trace current density validation: J = I / A <= 1.0e6 A/cm^2
        let trace_area_cm2 = 1.0e-4; // 0.01 mm^2 PCB trace cross-sectional area
        let current_density = new_current_draw / trace_area_cm2;
        if current_density > 1.0e6 {
            return Err(ThermoSimError::VoltageDroopBrownout {
                v_dd_droop: Volts(0.0),
                min_v_dd_threshold: Volts(MIN_OPERATING_VDD_THRESHOLD),
                current_di_dt: di_dt,
            });
        }

        // Dynamic decoupling capacitor charge depletion
        self.q_deficit += (delta_i * clock_period.0).max(0.0);
        // VRM PID loop recovery (tau_vrm = 2.5 µs)
        let vrm_recovery_rate = 0.05 * (clock_period.0 / 2.5e-6);
        self.q_deficit = (self.q_deficit * (1.0 - vrm_recovery_rate)).max(0.0);

        // Combined impedance droop/overshoot: I * R_esr + (L_trace + L_esl) * di/dt + Q_deficit / C_dec
        let esr_droop = (new_current_draw - 5.0).max(0.0) * self.r_esr;
        let l_total = self.trace_inductance + self.l_esl;
        let l_droop = l_total * di_dt;
        let cap_droop = self.q_deficit / self.dec_capacitance;

        let net_droop_volts = esr_droop + l_droop + cap_droop;

        let v_effective = Volts(self.nominal_v_dd.0 - net_droop_volts);
        let min_threshold = Volts(MIN_OPERATING_VDD_THRESHOLD);

        if v_effective < min_threshold {
            return Err(ThermoSimError::VoltageDroopBrownout {
                v_dd_droop: v_effective,
                min_v_dd_threshold: min_threshold,
                current_di_dt: di_dt,
            });
        }

        Ok(v_effective)
    }
}
