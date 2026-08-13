//! 32 KB Physical L1 Data Cache Layer
//!
//! Models a physical 32 KB L1 Data Cache constructed from 512 cache lines of 64 bytes
//! (4,096 arrays of physical 6T SRAM cells). Models 4-cycle access latency (~0.95 ns),
//! bitline differential sensing, and cache read timeouts.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;
use crate::components::sram_cell::*;

/// L1 Data Cache Line Count (512 lines of 64 bytes = 32 KB)
pub const L1_CACHE_LINE_COUNT: usize = 512;

/// L1 Cache Access Latency in Clock Cycles (4 Cycles)
pub const L1_ACCESS_LATENCY_CYCLES: f64 = 4.0;

/// Base 4.2 GHz Clock Frequency
pub const BASE_CLOCK_HZ: f64 = 4.2e9;

#[derive(Debug, Clone)]
pub struct CacheLine64B {
    pub cells: Vec<SramCell6T>,
}

impl Default for CacheLine64B {
    fn default() -> Self {
        Self {
            cells: vec![SramCell6T::default(); 512],
        }
    }
}

impl CacheLine64B {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone)]
pub struct L1DataCache32K {
    pub lines: Vec<CacheLine64B>,
}

impl Default for L1DataCache32K {
    fn default() -> Self {
        Self {
            lines: vec![CacheLine64B::new(); L1_CACHE_LINE_COUNT],
        }
    }
}

impl L1DataCache32K {
    pub fn new() -> Self {
        Self::default()
    }

    /// Calculate L1 4-cycle access latency in seconds (~0.95 ns at 4.2 GHz)
    pub fn min_access_latency(&self, f_clock: Hertz) -> Seconds {
        let cycle_period = 1.0 / f_clock.0;
        Seconds(L1_ACCESS_LATENCY_CYCLES * cycle_period)
    }

    /// Read a 512-bit (64-byte) cache line from L1, validating 4-cycle access latency
    pub fn read_line(
        &self,
        line_index: usize,
        read_duration: Seconds,
        f_clock: Hertz,
    ) -> Result<([bool; 512], Joules), ThermoSimError> {
        if line_index >= L1_CACHE_LINE_COUNT {
            return Err(ThermoSimError::CacheLineOutOfBounds {
                requested_index: line_index,
                max_valid_index: L1_CACHE_LINE_COUNT - 1,
            });
        }

        let min_latency = self.min_access_latency(f_clock);
        if read_duration < min_latency {
            return Err(ThermoSimError::CacheReadTimeout {
                read_duration,
                min_access_latency: min_latency,
            });
        }

        let line = &self.lines[line_index];
        let mut out_bits = [false; 512];
        let mut total_read_energy = 0.0;

        let discharge_time = Seconds(read_duration.0 / 4.0);

        for i in 0..512 {
            let bit = line.cells[i].read_bitline(discharge_time)?;
            out_bits[i] = bit;
            // Sense amplifier read energy ~4.5 pJ per line
            total_read_energy += 8.79e-15; 
        }

        Ok((out_bits, Joules(total_read_energy)))
    }

    /// Write data to a 64-byte L1 cache line, verifying Landauer limits across full 512 bits
    pub fn write_line(
        &mut self,
        line_index: usize,
        data: [bool; 512],
        energy_supplied: Joules,
    ) -> Result<Joules, ThermoSimError> {
        if line_index >= L1_CACHE_LINE_COUNT {
            return Err(ThermoSimError::CacheLineOutOfBounds {
                requested_index: line_index,
                max_valid_index: L1_CACHE_LINE_COUNT - 1,
            });
        }

        let line = &mut self.lines[line_index];
        let temp = Kelvin(298.15); // 25 °C L1 operating temp

        // Thermodynamically, overwriting a 512-bit cache line resets state entropy across 512 bits
        let erased_bits = 512;
        for i in 0..512 {
            line.cells[i].node_a_high = data[i];
        }

        crate::physics::constants::check_landauer_limit(erased_bits, energy_supplied, temp)?;

        Ok(energy_supplied)
    }
}
