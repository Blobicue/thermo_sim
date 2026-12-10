//! Predictive Silicon Self-Healing & Aging Remapper (`aging_remapper`)
//!
//! Tracks transistor threshold voltage aging drift (BTI ΔV_th ∝ t^0.25, HCI wear) monotonically,
//! models active thermal relaxation/recovery phases, and dynamically re-routes hot vector register slates
//! to cooler, unaged silicon reserve zones with exhaustion refusal guarantees.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct PhysicalSlateWearState {
    pub physical_slate_id: usize,
    pub cumulative_active_cycles: u64,
    pub accumulated_temperature_k: f64,
    pub bti_threshold_drift_volts: f64, // Monotonically accumulated ΔV_th drift in Volts
    pub is_quarantined_for_cooling: bool,
}

#[derive(Debug, Clone)]
pub struct SiliconAgingRemapper {
    pub slate_wear_table: HashMap<usize, PhysicalSlateWearState>,
    pub logical_to_physical_map: [usize; 32], // Maps logical zmm0..zmm31 to physical silicon slates
    pub threshold_drift_limit_volts: f64,     // 0.020 V (20 mV) maximum safe drift
    pub total_self_healing_remaps_count: usize,
}

impl Default for SiliconAgingRemapper {
    fn default() -> Self {
        let mut wear_table = HashMap::new();
        let mut map = [0usize; 32];
        for i in 0..64 {
            wear_table.insert(
                i,
                PhysicalSlateWearState {
                    physical_slate_id: i,
                    cumulative_active_cycles: 0,
                    accumulated_temperature_k: 300.0,
                    bti_threshold_drift_volts: 0.0,
                    is_quarantined_for_cooling: false,
                },
            );
        }
        for (i, slot) in map.iter_mut().enumerate() {
            *slot = i; // Initial 1:1 mapping
        }

        Self {
            slate_wear_table: wear_table,
            logical_to_physical_map: map,
            threshold_drift_limit_volts: 0.020, // 20 mV threshold drift trigger
            total_self_healing_remaps_count: 0,
        }
    }
}

impl SiliconAgingRemapper {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record instruction activity on a logical register and update its physical BTI drift monotonically
    pub fn record_activity_and_check_remapping(
        &mut self,
        logical_reg: usize,
        cycles: u64,
        temperature_k: f64,
    ) -> (usize, bool) {
        let phys_id = self.logical_to_physical_map[logical_reg % 32];
        let mut needs_remap = false;

        // 1. Process active stress on current physical slate
        if let Some(state) = self.slate_wear_table.get_mut(&phys_id) {
            state.cumulative_active_cycles += cycles;
            state.accumulated_temperature_k = temperature_k;

            // Monotonic incremental BTI wear model: ΔV_drift += A * (T/300)^2 * (Δt)^0.25
            let delta_time_factor = (cycles as f64).powf(0.25).max(1.0);
            let temp_factor = (temperature_k / 300.0).powi(2);
            let delta_drift = 3.5e-4 * temp_factor * delta_time_factor;
            state.bti_threshold_drift_volts += delta_drift;

            if state.bti_threshold_drift_volts >= self.threshold_drift_limit_volts {
                state.is_quarantined_for_cooling = true;
                needs_remap = true;
            }
        }

        // 2. Process thermal relaxation / recovery on all non-active quarantined slates
        for (id, state) in self.slate_wear_table.iter_mut() {
            if *id != phys_id && state.is_quarantined_for_cooling {
                // Exponential Newton cooling towards ambient 300K
                state.accumulated_temperature_k =
                    (state.accumulated_temperature_k * 0.95 + 300.0 * 0.05).max(300.0);

                // Physical BTI relaxation occurs only once temperature drops below 310 K
                if state.accumulated_temperature_k <= 310.0 {
                    let recovery_rate = 5.0e-5 * (cycles as f64).powf(0.15);
                    state.bti_threshold_drift_volts =
                        (state.bti_threshold_drift_volts - recovery_rate).max(0.0);
                    if state.bti_threshold_drift_volts < self.threshold_drift_limit_volts * 0.5 {
                        // Un-quarantine once healed below 50% threshold limit
                        state.is_quarantined_for_cooling = false;
                    }
                }
            }
        }

        if needs_remap {
            // Find coolest available physical slate in the 32..64 reserve pool
            let mut best_target = None;
            let mut lowest_drift = f64::MAX;

            for i in 32..64 {
                if let Some(candidate) = self.slate_wear_table.get(&i)
                    && !candidate.is_quarantined_for_cooling
                    && candidate.bti_threshold_drift_volts < lowest_drift
                {
                    lowest_drift = candidate.bti_threshold_drift_volts;
                    best_target = Some(i);
                }
            }

            if let Some(target) = best_target {
                self.logical_to_physical_map[logical_reg % 32] = target;
                self.total_self_healing_remaps_count += 1;
                (target, true)
            } else {
                // Reserve pool exhausted: keep mapped but flag refusal/unavailability
                (phys_id, false)
            }
        } else {
            (phys_id, false)
        }
    }

    /// Get current physical slate ID for a given logical ZMM register
    pub fn get_physical_slate(&self, logical_reg: usize) -> usize {
        self.logical_to_physical_map[logical_reg % 32]
    }
}
