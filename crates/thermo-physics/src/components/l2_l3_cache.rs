//! Physical L2 Cache & L3 3D V-Cache Memory Hierarchy Controller
//!
//! Models 1 MB L2 Cache (12-cycle latency ~2.85 ns) and 96 MB L3 3D V-Cache (44-cycle latency ~10.47 ns).
//! Maintains physical line backing storage, LRU replacement, and Infinity Fabric bus contention latency penalties.

use crate::components::l1_cache::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;
use std::collections::HashMap;

/// L2 Cache Line Count (16,384 lines of 64 bytes = 1 MB)
pub const L2_CACHE_LINE_COUNT: usize = 16_384;

/// L3 3D V-Cache Line Count (1,572,864 lines of 64 bytes = 96 MB)
pub const L3_CACHE_LINE_COUNT: usize = 1_572_864;

/// L2 Cache Access Latency in Clock Cycles (12 Cycles)
pub const L2_ACCESS_LATENCY_CYCLES: f64 = 12.0;

/// L3 3D V-Cache Access Latency in Clock Cycles (44 Cycles)
pub const L3_ACCESS_LATENCY_CYCLES: f64 = 44.0;

/// MESI Cache Coherence Protocol State
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MesiState {
    Modified,
    Exclusive,
    Shared,
    Invalid,
}

#[derive(Debug, Clone)]
pub struct L2Cache1M {
    pub line_valid: Vec<bool>,
    pub mesi_states: Vec<MesiState>,
    pub storage: HashMap<usize, [bool; 512]>,
}

impl Default for L2Cache1M {
    fn default() -> Self {
        Self {
            line_valid: vec![false; L2_CACHE_LINE_COUNT],
            mesi_states: vec![MesiState::Invalid; L2_CACHE_LINE_COUNT],
            storage: HashMap::new(),
        }
    }
}

impl L2Cache1M {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn min_access_latency(&self, f_clock: Hertz) -> Seconds {
        Seconds(L2_ACCESS_LATENCY_CYCLES * (1.0 / f_clock.0))
    }

    pub fn write_line(&mut self, line_index: usize, data: [bool; 512]) {
        if line_index < L2_CACHE_LINE_COUNT {
            self.line_valid[line_index] = true;
            self.mesi_states[line_index] = MesiState::Modified;
            self.storage.insert(line_index, data);
        }
    }

    pub fn read_line(
        &mut self,
        line_index: usize,
        read_duration: Seconds,
        f_clock: Hertz,
        is_shared: bool,
    ) -> Result<([bool; 512], Joules), ThermoSimError> {
        if line_index >= L2_CACHE_LINE_COUNT {
            return Err(ThermoSimError::CacheLineOutOfBounds {
                requested_index: line_index,
                max_valid_index: L2_CACHE_LINE_COUNT - 1,
            });
        }

        let min_latency = self.min_access_latency(f_clock);
        if read_duration < min_latency {
            return Err(ThermoSimError::CacheReadTimeout {
                read_duration,
                min_access_latency: min_latency,
            });
        }

        let current_state = self
            .mesi_states
            .get(line_index)
            .cloned()
            .unwrap_or(MesiState::Invalid);
        if current_state == MesiState::Invalid {
            let next_state = if is_shared {
                MesiState::Shared
            } else {
                MesiState::Exclusive
            };
            self.line_valid[line_index] = true;
            self.mesi_states[line_index] = next_state;
        }

        let data = self
            .storage
            .get(&line_index)
            .cloned()
            .unwrap_or([false; 512]);
        let energy = Joules(1.2e-12 * (read_duration.0 * f_clock.0));
        Ok((data, energy))
    }
}

#[derive(Debug, Clone)]
pub struct L3VCache96M {
    pub line_valid: Vec<bool>,
    pub storage: HashMap<usize, [bool; 512]>,
}

impl Default for L3VCache96M {
    fn default() -> Self {
        Self {
            line_valid: vec![false; L3_CACHE_LINE_COUNT],
            storage: HashMap::new(),
        }
    }
}

impl L3VCache96M {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn min_access_latency(&self, f_clock: Hertz) -> Seconds {
        Seconds(L3_ACCESS_LATENCY_CYCLES * (1.0 / f_clock.0))
    }

    pub fn write_line(&mut self, line_index: usize, data: [bool; 512]) {
        if line_index < L3_CACHE_LINE_COUNT {
            self.line_valid[line_index] = true;
            self.storage.insert(line_index, data);
        }
    }

    pub fn read_line(
        &self,
        line_index: usize,
        read_duration: Seconds,
        f_clock: Hertz,
    ) -> Result<([bool; 512], Joules), ThermoSimError> {
        if line_index >= L3_CACHE_LINE_COUNT {
            return Err(ThermoSimError::CacheLineOutOfBounds {
                requested_index: line_index,
                max_valid_index: L3_CACHE_LINE_COUNT - 1,
            });
        }

        let min_latency = self.min_access_latency(f_clock);
        if read_duration < min_latency {
            return Err(ThermoSimError::CacheReadTimeout {
                read_duration,
                min_access_latency: min_latency,
            });
        }

        let out_bits = self
            .storage
            .get(&line_index)
            .cloned()
            .unwrap_or([false; 512]);
        // L3 Read Energy ~35.0 pJ per line
        Ok((out_bits, Joules(3.50e-11)))
    }
}

/// Physical Memory Hierarchy Controller managing L1, L2, and L3 3D V-Cache
#[derive(Debug, Clone)]
pub struct MemoryHierarchyController {
    pub l1: L1DataCache32K,
    pub l2: L2Cache1M,
    pub l3: L3VCache96M,
}

impl Default for MemoryHierarchyController {
    fn default() -> Self {
        Self {
            l1: L1DataCache32K::new(),
            l2: L2Cache1M::new(),
            l3: L3VCache96M::new(),
        }
    }
}

impl MemoryHierarchyController {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fetch a cache line, trying L1 first, falling back to L2 on miss, and L3 on L2 miss
    /// Accounting for Infinity Fabric bus contention latency penalty on misses.
    #[allow(clippy::too_many_arguments)]
    pub fn fetch_line(
        &mut self,
        l1_index: usize,
        l2_index: usize,
        l3_index: usize,
        force_l1_miss: bool,
        force_l2_miss: bool,
        duration: Seconds,
        f_clock: Hertz,
    ) -> Result<([bool; 512], Seconds, Joules), ThermoSimError> {
        if !force_l1_miss {
            // L1 Cache Hit (4 cycles)
            let (data, energy) = self.l1.read_line(l1_index, duration, f_clock)?;
            let l1_latency = self.l1.min_access_latency(f_clock);
            return Ok((data, l1_latency, energy));
        }

        // Infinity Fabric Bus Contention Latency Penalty on L1 miss
        let active_core_contention_factor = 2.0;
        let bus_contention_delay = (2.0 * active_core_contention_factor) / f_clock.0;

        if !force_l2_miss {
            // L1 Miss, L2 Cache Hit (12 cycles + bus cycles)
            let is_dirty = self.l2.mesi_states.get(l2_index) == Some(&MesiState::Modified);
            let (data, energy) = self
                .l2
                .read_line(l2_index, duration, f_clock, force_l1_miss)?;
            let l2_latency = Seconds(self.l2.min_access_latency(f_clock).0 + bus_contention_delay);
            // Writeback energy only if line was modified (dirty writeback ~2.5 pJ)
            let writeback_energy = if is_dirty { 2.5e-12 } else { 0.0 };
            return Ok((data, l2_latency, Joules(energy.0 + writeback_energy)));
        }

        // L1 & L2 Miss, L3 3D V-Cache Hit (44 cycles + 8 bus contention cycles = 52 cycles total)
        let (data, energy) = self.l3.read_line(l3_index, duration, f_clock)?;
        let l3_bus_contention_cycles = 8.0;
        let l3_latency =
            Seconds(self.l3.min_access_latency(f_clock).0 + (l3_bus_contention_cycles / f_clock.0));
        let writeback_energy = 5.0e-12; // DRAM fill writeback energy

        self.l1.write_line(l1_index, data, Joules(1.0e-15))?;
        self.l2.write_line(l2_index, data);

        Ok((data, l3_latency, Joules(energy.0 + writeback_energy)))
    }
}
