//! AMD Ryzen 7 7800X3D Core 0 Physical Engine Assembly
//!
//! Unifies 32 ZMM registers, VpAlu512 SIMD vector ALU engine, Memory Hierarchy Controller
//! (L1/L2/L3 V-Cache), and DVFS unit into a single physical execution pipeline.

use crate::components::alu_vector::*;
use crate::components::l2_l3_cache::*;
use crate::components::zmm_register::*;
use crate::physics::constants::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

#[derive(Debug, Clone)]
pub struct CoreTelemetry {
    pub clock_frequency_hz: f64,
    pub supply_voltage_v: f64,
    pub core_temperature_k: f64,
    pub total_energy_joules: f64,
    pub current_power_watts: f64,
    pub executed_cycles: u64,
}

#[derive(Debug, Clone)]
pub struct CoreModule7800X3D {
    pub zmm_registers: Vec<ZmmRegister512>,
    pub alu: VpAlu512,
    pub memory: MemoryHierarchyController,
    pub f_clock: Hertz,
    pub v_dd: Volts,
    pub temp: Kelvin,
    pub total_energy_joules: f64,
    pub executed_cycles: u64,
}

impl Default for CoreModule7800X3D {
    fn default() -> Self {
        let temp = Kelvin(ROOM_TEMP_KELVIN);
        Self {
            zmm_registers: vec![ZmmRegister512::new(temp); 32],
            alu: VpAlu512::new(),
            memory: MemoryHierarchyController::new(),
            f_clock: Hertz(4.2e9), // 4.2 GHz Base
            v_dd: Volts(1.10),     // 1.10 V
            temp,
            total_energy_joules: 0.0,
            executed_cycles: 0,
        }
    }
}

impl CoreModule7800X3D {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set Dynamic Voltage & Frequency Scaling (DVFS) operating point
    pub fn set_dvfs(&mut self, f_clock: Hertz, v_dd: Volts) {
        self.f_clock = f_clock;
        self.v_dd = v_dd;
    }

    /// Calculate static sub-threshold leakage power across core transistors at operating temperature T
    pub fn calculate_core_static_leakage_power(&self) -> Watts {
        let mut nmos = crate::components::transistor::ScalableTransistor::new_nmos_5nm();
        let mut pmos = crate::components::transistor::ScalableTransistor::new_pmos_5nm();
        nmos.temp = self.temp;
        pmos.temp = self.temp;
        // ~1,000,000 active logic transistors per core die
        let gate_count = 1_000_000.0;
        let static_p = (nmos.calculate_static_leakage_power(self.v_dd).0
            + pmos.calculate_static_leakage_power(self.v_dd).0)
            * (gate_count / 2.0);
        Watts(static_p)
    }

    /// Execute a full end-to-end 3-cycle universal bit-plane beta-reduction step (T0 -> T1 -> T2)
    pub fn execute_bitplane_step(&mut self) -> Result<(Joules, Watts), ThermoSimError> {
        let reg0 = self.zmm_registers[0].clone(); // Tag0
        let reg1 = self.zmm_registers[1].clone(); // Tag1

        // T0: Execute VPANDD to generate Redex Mask in ZMM2
        let (redex_mask, e_t0, p_t0) =
            self.alu
                .execute_vpand(&reg0, &reg1, self.v_dd, self.f_clock)?;
        self.zmm_registers[2] = redex_mask.clone();

        // T1: Execute VPXORD to shift De Bruijn indices in ZMM3
        let reg3 = self.zmm_registers[3].clone();
        let (db_shifted, e_t1, p_t1) =
            self.alu
                .execute_vpxor(&reg3, &redex_mask, self.v_dd, self.f_clock)?;
        self.zmm_registers[3] = db_shifted;

        // T2: Re-bind root tags in ZMM0
        let (tag0_next, e_t2, p_t2) =
            self.alu
                .execute_vpor(&reg0, &redex_mask, self.v_dd, self.f_clock)?;
        self.zmm_registers[0] = tag0_next;

        let static_power = self.calculate_core_static_leakage_power();
        let dynamic_power = Watts((p_t0.0 + p_t1.0 + p_t2.0) / 3.0);
        let step_power = Watts(dynamic_power.0 + static_power.0);

        let step_energy =
            Joules((e_t0.0 + e_t1.0 + e_t2.0) + (static_power.0 * (3.0 / self.f_clock.0)));

        self.total_energy_joules += step_energy.0;
        self.executed_cycles += 3;

        Ok((step_energy, step_power))
    }

    /// Get current physical telemetry metrics
    pub fn get_telemetry(&self, current_power: Watts) -> CoreTelemetry {
        CoreTelemetry {
            clock_frequency_hz: self.f_clock.0,
            supply_voltage_v: self.v_dd.0,
            core_temperature_k: self.temp.0,
            total_energy_joules: self.total_energy_joules,
            current_power_watts: current_power.0,
            executed_cycles: self.executed_cycles,
        }
    }
}
