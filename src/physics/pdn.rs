//! Power Delivery Network (PDN) & Transient Voltage Droop Engine
//!
//! Models PCB trace inductance (L = 0.5 nH), decoupling capacitance (C_dec = 10 µF),
//! current derivative transient (di/dt), and VRM switching voltage sags (Delta V = L * di/dt).

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// Minimum allowable operating supply voltage before digital brownout occurs (0.95 V)
pub const MIN_OPERATING_VDD_THRESHOLD: f64 = 0.95;

#[derive(Debug, Clone)]
pub struct PowerDeliveryNetwork {
    /// Nominal supply voltage V_DD (Volts)
    pub nominal_v_dd: Volts,
    /// PCB power plane trace inductance L (Henries) - e.g. 0.5 nH = 0.5e-9 H
    pub trace_inductance: f64,
    /// On-die decoupling capacitance C_dec (Farads) - e.g. 10 µF = 10.0e-6 F
    pub dec_capacitance: f64,
    /// Previous cycle current draw (Amperes)
    pub last_current_draw: f64,
}

impl Default for PowerDeliveryNetwork {
    fn default() -> Self {
        Self {
            nominal_v_dd: Volts(1.10),
            trace_inductance: 0.5e-9,  // 0.5 nH
            dec_capacitance: 10.0e-6,  // 10 µF
            last_current_draw: 5.0,    // 5.0 A baseline current
        }
    }
}

impl PowerDeliveryNetwork {
    pub fn new(nominal_v_dd: Volts) -> Self {
        Self {
            nominal_v_dd,
            trace_inductance: 0.5e-9,
            dec_capacitance: 10.0e-6,
            last_current_draw: 5.0,
        }
    }

    /// Evaluate current derivative di/dt and calculate effective transient supply voltage V_effective = V_DD - L * (di/dt)
    pub fn evaluate_voltage_droop(
        &mut self,
        new_current_draw: f64,
        clock_period: Seconds,
    ) -> Result<Volts, ThermoSimError> {
        let delta_i = new_current_draw - self.last_current_draw;
        let di_dt = delta_i / clock_period.0;
        self.last_current_draw = new_current_draw;

        // L * (di/dt) transient voltage droop
        let l_droop = self.trace_inductance * di_dt;
        // Decoupling capacitor dampening mitigation
        let dampening_factor = 0.85;
        let net_droop_volts = (l_droop * dampening_factor).max(0.0);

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
