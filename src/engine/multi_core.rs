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
    pub cooling_system: crate::physics::cooling::CoolingSystemModel,
    pub aggregate_energy_joules: f64,
    pub total_executed_cycles: u64,
}

impl Default for MultiCoreProcessor7800X3D {
    fn default() -> Self {
        Self {
            cores: vec![CoreModule7800X3D::new(); NUM_PHYSICAL_CORES],
            shared_l3: L3VCache96M::new(),
            cooling_system: crate::physics::cooling::CoolingSystemModel::default(),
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

        let mut core_powers = [Watts(0.0); 8];
        for (i, core) in self.cores.iter_mut().enumerate() {
            let (e_core, p_core) = core.execute_bitplane_step()?;
            step_total_energy += e_core.0;
            step_total_power += p_core.0;
            core_powers[i] = p_core;
        }

        let unthrottled_power = Watts(step_total_power);

        // Step dynamic 2D spatial die cooling system
        let dt = Seconds(3.0 / self.cores[0].f_clock.0);
        self.cooling_system.step_spatial_thermal_mass(&core_powers, Kelvin(300.15), dt);

        for (i, core) in self.cores.iter_mut().enumerate() {
            core.temp = self.cooling_system.die_heatmap.core_temperatures[i];
        }

        if unthrottled_power.0 > MAX_PACKAGE_TDP_WATTS {
            return Err(ThermoSimError::ThermalBudgetExceeded {
                dissipated_power: unthrottled_power,
                max_allowed_power: Watts(MAX_PACKAGE_TDP_WATTS),
            });
        }

        // DVFS Thermal Throttling: If package power exceeds 90% of 120W TDP (108W), scale core frequency for future cycles
        if unthrottled_power.0 > 108.0 {
            let throttle_factor = (108.0 / unthrottled_power.0).min(1.0);
            for core in self.cores.iter_mut() {
                core.f_clock = Hertz((core.f_clock.0 * throttle_factor).max(1.5e9));
            }
        }

        let energy_unit = Joules(step_total_energy);
        self.aggregate_energy_joules += step_total_energy;
        self.total_executed_cycles += 3;

        Ok((energy_unit, unthrottled_power))
    }

    /// Broadcast MESI Invalid invalidation to remote cores holding l2_index
    pub fn broadcast_invalidation(&mut self, writing_core_idx: usize, l2_index: usize) {
        for (i, core) in self.cores.iter_mut().enumerate() {
            if i != writing_core_idx && l2_index < L2_CACHE_LINE_COUNT {
                core.memory.l2.mesi_states[l2_index] = MesiState::Invalid;
                core.memory.l2.line_valid[l2_index] = false;
            }
        }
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

    /// Calculate PCIe 6.0 / CXL 3.0 inter-socket fabric latency & transfer energy
    pub fn calculate_interconnect_transfer_cost(
        &self,
        bytes_transferred: usize,
    ) -> (u64, Joules) {
        // PCIe 6.0 Flit latency: 24 clock cycles base
        let latency_cycles = 24u64 + ((bytes_transferred / 64) as u64 * 4);
        // CXL 3.0 transfer energy: 9.6 pJ / byte
        let energy_pj = (bytes_transferred as f64) * 9.6;
        (latency_cycles, Joules(energy_pj * 1.0e-12))
    }
}
