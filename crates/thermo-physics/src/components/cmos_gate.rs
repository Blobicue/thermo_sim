//! CMOS Logic Gate Physical Component Layer
//!
//! Models physical CMOS Inverters, NAND2, NOR2, and Transmission Gates built from ScalableTransistors.
//! Enforces activity-factor dynamic switching energy (0.5 * C * V^2 on transition), short-circuit crowbar current,
//! fan-out load scaling, static leakage power, and propagation delay limits.

use crate::components::transistor::*;
use crate::physics::constants::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;
use std::cell::Cell;

/// Maximum allowable fan-out load ratio before signal integrity degrades (Max Fan-Out = 16)
pub const MAX_ALLOWED_FAN_OUT: usize = 16;

/// CMOS Inverter (NOT Gate)
#[derive(Debug, Clone)]
pub struct CmosInverter {
    pub nmos: ScalableTransistor,
    pub pmos: ScalableTransistor,
    pub last_output: Cell<Option<bool>>,
}

impl Default for CmosInverter {
    fn default() -> Self {
        let nmos = ScalableTransistor::new_nmos_5nm();
        let mut pmos = ScalableTransistor::new_pmos_5nm();
        // Scale PMOS width for symmetric switching (W_p ~ 1.63 * W_n)
        pmos.width = Meters(nmos.width.0 * 1.63);
        Self {
            nmos,
            pmos,
            last_output: Cell::new(None),
        }
    }
}

impl CmosInverter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Calculate total intrinsic input gate capacitance
    pub fn input_capacitance(&self) -> Farads {
        let c_n = self.nmos.total_gate_capacitance().0;
        let c_p = self.pmos.total_gate_capacitance().0;
        Farads(c_n + c_p)
    }

    /// Calculate propagation delay accounting for fan-out load count: tau_prop = tau_0 * (1 + 0.5 * fan_out)
    pub fn calculate_propagation_delay(
        &self,
        v_dd: Volts,
        fan_out: usize,
    ) -> Result<Seconds, ThermoSimError> {
        if fan_out > MAX_ALLOWED_FAN_OUT {
            return Err(ThermoSimError::FanOutOverload {
                fan_out_count: fan_out,
                max_allowed_fan_out: MAX_ALLOWED_FAN_OUT,
            });
        }

        let tau_0 = self.nmos.calculate_intrinsic_switching_delay(v_dd)?.0;
        let tau_prop = tau_0 * (1.0 + 0.5 * (fan_out as f64));
        Ok(Seconds(tau_prop))
    }

    /// Evaluate NOT gate logic operation with activity-factor dynamic switching, crowbar current, and timing validation
    pub fn evaluate(
        &self,
        input_high: bool,
        v_dd: Volts,
        fan_out: usize,
        pulse_width: Seconds,
    ) -> Result<(bool, Joules), ThermoSimError> {
        let prop_delay = self.calculate_propagation_delay(v_dd, fan_out)?;

        if pulse_width < prop_delay {
            return Err(ThermoSimError::TransistorSwitchingTimeout {
                pulse_width,
                intrinsic_delay: prop_delay,
            });
        }

        let output_high = !input_high;
        let previous = self.last_output.get();
        self.last_output.set(Some(output_high));

        // Activity factor alpha: 1 if output changed state, 0 if output remained unchanged
        let switched = match previous {
            Some(prev_state) => prev_state != output_high,
            None => true, // initial power-on switch
        };

        let c_load = self.input_capacitance().0 * (1.0 + 0.5 * (fan_out as f64));

        let e_dynamic = if switched {
            // Charging node: 0.5 * C_load * V_DD^2 + short-circuit crowbar energy
            let crowbar_energy = 0.05 * (c_load * v_dd.0.powi(2)); // ~5% crowbar dissipation
            0.5 * c_load * v_dd.0.powi(2) + crowbar_energy
        } else {
            0.0
        };

        // Static leakage energy during pulse width duration
        let static_power = self.nmos.calculate_static_leakage_power(v_dd).0
            + self.pmos.calculate_static_leakage_power(v_dd).0;
        let e_static = static_power * pulse_width.0;

        Ok((output_high, Joules(e_dynamic + e_static)))
    }
}

/// 2-Input CMOS NAND Gate
#[derive(Debug, Clone)]
pub struct CmosNand2 {
    pub nmos_a: ScalableTransistor,
    pub nmos_b: ScalableTransistor,
    pub pmos_a: ScalableTransistor,
    pub pmos_b: ScalableTransistor,
    pub last_output: Cell<Option<bool>>,
}

impl Default for CmosNand2 {
    fn default() -> Self {
        Self {
            nmos_a: ScalableTransistor::new_nmos_5nm(),
            nmos_b: ScalableTransistor::new_nmos_5nm(),
            pmos_a: ScalableTransistor::new_pmos_5nm(),
            pmos_b: ScalableTransistor::new_pmos_5nm(),
            last_output: Cell::new(None),
        }
    }
}

impl CmosNand2 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluate 2-Input NAND gate logic operation
    pub fn evaluate(
        &self,
        in_a: bool,
        in_b: bool,
        v_dd: Volts,
        fan_out: usize,
        pulse_width: Seconds,
    ) -> Result<(bool, Joules), ThermoSimError> {
        if fan_out > MAX_ALLOWED_FAN_OUT {
            return Err(ThermoSimError::FanOutOverload {
                fan_out_count: fan_out,
                max_allowed_fan_out: MAX_ALLOWED_FAN_OUT,
            });
        }

        // Pull-down path has 2 NMOS in series (doubling effective resistance)
        let tau_0 = self.nmos_a.calculate_intrinsic_switching_delay(v_dd)?.0 * 2.0;
        let prop_delay = Seconds(tau_0 * (1.0 + 0.5 * (fan_out as f64)));

        if pulse_width < prop_delay {
            return Err(ThermoSimError::TransistorSwitchingTimeout {
                pulse_width,
                intrinsic_delay: prop_delay,
            });
        }

        let output_high = !(in_a && in_b);
        let previous = self.last_output.get();
        self.last_output.set(Some(output_high));

        let switched = match previous {
            Some(prev_state) => prev_state != output_high,
            None => true,
        };

        let c_load = self.nmos_a.total_gate_capacitance().0 * 4.0 * (1.0 + 0.5 * (fan_out as f64));
        // Fundamental Landauer minimum energy penalty for 2:1 irreversible information destruction at dynamic junction temperature
        let e_landauer = BOLTZMANN_K * self.nmos_a.temp.0 * std::f64::consts::LN_2;

        let e_dynamic = if switched {
            let crowbar_energy = 0.05 * (c_load * v_dd.0.powi(2));
            0.5 * c_load * v_dd.0.powi(2) + crowbar_energy + e_landauer
        } else {
            // Internal node parasitic capacitance charging on input-only transition
            0.25 * (0.5 * c_load * v_dd.0.powi(2)) + e_landauer
        };

        let static_power = self.nmos_a.calculate_static_leakage_power(v_dd).0 * 2.0
            + self.pmos_a.calculate_static_leakage_power(v_dd).0 * 2.0;
        let e_static = static_power * pulse_width.0;

        Ok((output_high, Joules(e_dynamic + e_static)))
    }
}

/// 2-Input CMOS NOR Gate
#[derive(Debug, Clone)]
pub struct CmosNor2 {
    pub nmos_a: ScalableTransistor,
    pub nmos_b: ScalableTransistor,
    pub pmos_a: ScalableTransistor,
    pub pmos_b: ScalableTransistor,
    pub last_output: Cell<Option<bool>>,
}

impl Default for CmosNor2 {
    fn default() -> Self {
        Self {
            nmos_a: ScalableTransistor::new_nmos_5nm(),
            nmos_b: ScalableTransistor::new_nmos_5nm(),
            pmos_a: ScalableTransistor::new_pmos_5nm(),
            pmos_b: ScalableTransistor::new_pmos_5nm(),
            last_output: Cell::new(None),
        }
    }
}

impl CmosNor2 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluate 2-Input NOR gate logic operation
    pub fn evaluate(
        &self,
        in_a: bool,
        in_b: bool,
        v_dd: Volts,
        fan_out: usize,
        pulse_width: Seconds,
    ) -> Result<(bool, Joules), ThermoSimError> {
        if fan_out > MAX_ALLOWED_FAN_OUT {
            return Err(ThermoSimError::FanOutOverload {
                fan_out_count: fan_out,
                max_allowed_fan_out: MAX_ALLOWED_FAN_OUT,
            });
        }

        // Pull-up path has 2 PMOS in series
        let tau_0 = self.pmos_a.calculate_intrinsic_switching_delay(v_dd)?.0 * 2.0;
        let prop_delay = Seconds(tau_0 * (1.0 + 0.5 * (fan_out as f64)));

        if pulse_width < prop_delay {
            return Err(ThermoSimError::TransistorSwitchingTimeout {
                pulse_width,
                intrinsic_delay: prop_delay,
            });
        }

        let output_high = !(in_a || in_b);
        let previous = self.last_output.get();
        self.last_output.set(Some(output_high));

        let switched = match previous {
            Some(prev_state) => prev_state != output_high,
            None => true,
        };

        let c_load = self.pmos_a.total_gate_capacitance().0 * 4.0 * (1.0 + 0.5 * (fan_out as f64));
        // Fundamental Landauer minimum energy penalty for 2:1 irreversible information destruction at dynamic junction temperature
        let e_landauer = BOLTZMANN_K * self.pmos_a.temp.0 * std::f64::consts::LN_2;

        let e_dynamic = if switched {
            let crowbar_energy = 0.05 * (c_load * v_dd.0.powi(2));
            0.5 * c_load * v_dd.0.powi(2) + crowbar_energy + e_landauer
        } else {
            // Internal node parasitic capacitance charging on input-only transition
            0.25 * (0.5 * c_load * v_dd.0.powi(2)) + e_landauer
        };

        let static_power = self.nmos_a.calculate_static_leakage_power(v_dd).0 * 2.0
            + self.pmos_a.calculate_static_leakage_power(v_dd).0 * 2.0;
        let e_static = static_power * pulse_width.0;

        Ok((output_high, Joules(e_dynamic + e_static)))
    }
}

/// Physical CMOS 1-Bit Half Adder (XOR + AND)
#[derive(Debug, Clone, Default)]
pub struct CmosHalfAdder {
    pub nand1: CmosNand2,
    pub nand2: CmosNand2,
    pub nand3: CmosNand2,
    pub nand4: CmosNand2,
    pub inv: CmosInverter,
}

impl CmosHalfAdder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates 1-bit Half Adder: Sum = a ^ b, Carry = a & b
    pub fn evaluate(
        &self,
        a: bool,
        b: bool,
        v_dd: Volts,
        pulse_width: Seconds,
    ) -> Result<(bool, bool, Joules), ThermoSimError> {
        // Constructive NAND-based XOR: nand(nand(a, nand(a,b)), nand(b, nand(a,b)))
        let (n_ab, e1) = self.nand1.evaluate(a, b, v_dd, 2, pulse_width)?;
        let (n_a_ab, e2) = self.nand2.evaluate(a, n_ab, v_dd, 1, pulse_width)?;
        let (n_b_ab, e3) = self.nand3.evaluate(b, n_ab, v_dd, 1, pulse_width)?;
        let (sum, e4) = self.nand4.evaluate(n_a_ab, n_b_ab, v_dd, 1, pulse_width)?;

        // Carry = !n_ab
        let (carry, e5) = self.inv.evaluate(n_ab, v_dd, 1, pulse_width)?;

        let total_energy = Joules(e1.0 + e2.0 + e3.0 + e4.0 + e5.0);
        Ok((sum, carry, total_energy))
    }
}

/// Physical CMOS 1-Bit Full Adder (Cascaded Half Adders + OR)
#[derive(Debug, Clone, Default)]
pub struct CmosFullAdder {
    pub ha1: CmosHalfAdder,
    pub ha2: CmosHalfAdder,
    pub nor_gate: CmosNor2,
    pub inv: CmosInverter,
}

impl CmosFullAdder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates 1-bit Full Adder: Sum = a ^ b ^ cin, Cout = (a & b) | (cin & (a ^ b))
    pub fn evaluate(
        &self,
        a: bool,
        b: bool,
        cin: bool,
        v_dd: Volts,
        pulse_width: Seconds,
    ) -> Result<(bool, bool, Joules), ThermoSimError> {
        let (s1, c1, e1) = self.ha1.evaluate(a, b, v_dd, pulse_width)?;
        let (sum, c2, e2) = self.ha2.evaluate(s1, cin, v_dd, pulse_width)?;

        // OR = !(c1 NOR c2)
        let (nor_out, e3) = self.nor_gate.evaluate(c1, c2, v_dd, 1, pulse_width)?;
        let (cout, e4) = self.inv.evaluate(nor_out, v_dd, 1, pulse_width)?;

        let total_energy = Joules(e1.0 + e2.0 + e3.0 + e4.0);
        Ok((sum, cout, total_energy))
    }
}
