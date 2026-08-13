//! AMD Ryzen 7 7800X3D 8-Core Physical Processor Assembly
//!
//! Scales CoreModule7800X3D across all 8 physical cores (16 threads) sharing the 96 MB 3D V-Cache.
//! Manages parallel bit-plane execution, Infinity Fabric bus contention, static leakage power, and package TDP thermal limits.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;
use crate::components::l2_l3_cache::*;
use crate::engine::core_module::*;

/// Total Number of Physical Cores (8 Cores)
pub const NUM_PHYSICAL_CORES: usize = 8;

/// Maximum Package Thermal TDP Limit (120 Watts)
pub const MAX_PACKAGE_TDP_WATTS: f64 = 120.0;

#[derive(Debug, Clone)]
pub struct ProcessorTelemetry {
    pub active_cores: usize,
    pub aggregate_energy_joules: f64,
    pub aggregate_power_watts: f64,
    pub total_executed_cycles: u64,
}

#[derive(Debug, Clone)]
pub struct MultiCoreProcessor7800X3D {
    pub cores: Vec<CoreModule7800X3D>,
    pub shared_l3: L3VCache96M,
    pub aggregate_energy_joules: f64,
    pub total_executed_cycles: u64,
}

impl Default for MultiCoreProcessor7800X3D {
    fn default() -> Self {
        Self {
            cores: vec![CoreModule7800X3D::new(); NUM_PHYSICAL_CORES],
            shared_l3: L3VCache96M::new(),
            aggregate_energy_joules: 0.0,
            total_executed_cycles: 0,
        }
    }
}

impl MultiCoreProcessor7800X3D {
    pub fn new() -> Self {
        Self::default()
    }

    /// Execute a parallel 3-cycle beta reduction step across all 8 physical cores (4,096 parallel streams)
    pub fn execute_parallel_step(&mut self) -> Result<(Joules, Watts), ThermoSimError> {
        let mut step_total_energy = 0.0;
        let mut step_total_power = 0.0;

        for core in self.cores.iter_mut() {
            let (e_core, p_core) = core.execute_bitplane_step()?;
            step_total_energy += e_core.0;
            step_total_power += p_core.0;
        }

        let mut power_unit = Watts(step_total_power);
        
        // DVFS Thermal Throttling: If package power exceeds 90% of 120W TDP (108W), scale core frequency
        if power_unit.0 > 108.0 {
            let throttle_factor = (MAX_PACKAGE_TDP_WATTS / power_unit.0).min(1.0);
            for core in self.cores.iter_mut() {
                core.f_clock = Hertz(core.f_clock.0 * throttle_factor);
            }
            power_unit = Watts(power_unit.0 * throttle_factor);
        }

        if power_unit.0 > MAX_PACKAGE_TDP_WATTS {
            return Err(ThermoSimError::ThermalBudgetExceeded {
                dissipated_power: power_unit,
                max_allowed_power: Watts(MAX_PACKAGE_TDP_WATTS),
            });
        }

        let energy_unit = Joules(step_total_energy);
        self.aggregate_energy_joules += step_total_energy;
        self.total_executed_cycles += 3;

        Ok((energy_unit, power_unit))
    }

    /// Get aggregate processor telemetry
    pub fn get_processor_telemetry(&self, current_power: Watts) -> ProcessorTelemetry {
        ProcessorTelemetry {
            active_cores: NUM_PHYSICAL_CORES,
            aggregate_energy_joules: self.aggregate_energy_joules,
            aggregate_power_watts: current_power.0,
            total_executed_cycles: self.total_executed_cycles,
        }
    }
}
