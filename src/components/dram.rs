//! Off-Chip DDR5 RAM Memory Controller & Bank Architecture (`dram`)
//!
//! Models DDR5-6000 timing parameters (CL30-38-38-96), row buffer hits vs conflicts,
//! bank activation power (E_act), tRAS row active bounds, and tREFI refresh stalls.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// DDR5-6000 Timing Specifications
pub const DDR5_FREQ_HZ: f64 = 3.0e9; // 3000 MHz clock rate (DDR5-6000 MT/s)
pub const DDR5_CL_CYCLES: u64 = 30;  // CAS Latency (10.0 ns)
pub const DDR5_T_RCD_CYCLES: u64 = 38; // Row to Column Delay (12.67 ns)
pub const DDR5_T_RP_CYCLES: u64 = 38;  // Row Precharge Delay (12.67 ns)
pub const DDR5_T_RAS_CYCLES: u64 = 96; // Minimum Row Active Time (32.0 ns)
pub const DDR5_TREFI_INTERVAL_NS: f64 = 7800.0; // Refresh Interval (7.8 microseconds)

#[derive(Debug, Clone)]
pub struct Ddr5BankState {
    pub open_row: Option<usize>,
    pub is_active: bool,
    pub row_activate_timestamp_ns: f64,
}

#[derive(Debug, Clone)]
pub struct Ddr5MemoryController {
    pub banks: Vec<Ddr5BankState>,
    pub bank_count: usize,
    pub total_access_energy_joules: f64,
    pub total_refresh_energy_joules: f64,
    pub total_dram_cycles: u64,
    pub last_refresh_timestamp_ns: f64,
}

impl Default for Ddr5MemoryController {
    fn default() -> Self {
        Self {
            banks: vec![
                Ddr5BankState { open_row: None, is_active: false, row_activate_timestamp_ns: 0.0 };
                16 // 16 Bank Architecture
            ],
            bank_count: 16,
            total_access_energy_joules: 0.0,
            total_refresh_energy_joules: 0.0,
            total_dram_cycles: 0,
            last_refresh_timestamp_ns: 0.0,
        }
    }
}

impl Ddr5MemoryController {
    pub fn new() -> Self {
        Self::default()
    }

    /// Advance DRAM clock controller time by elapsed CPU cycle time (nanoseconds)
    pub fn tick_time(&mut self, elapsed_time_ns: f64) {
        self.last_refresh_timestamp_ns += elapsed_time_ns;
        if self.last_refresh_timestamp_ns >= DDR5_TREFI_INTERVAL_NS {
            self.last_refresh_timestamp_ns = 0.0;
            self.total_refresh_energy_joules += 5.2e-8; // 52 nJ refresh burst
        }
    }

    /// Access DDR5 RAM at `address` for `is_write`, returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn access_memory(
        &mut self,
        address: usize,
        _is_write: bool,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let bank_idx = (address / 64) % self.bank_count;
        let row_idx = address / (64 * 1024);

        let is_hit = match self.banks[bank_idx].open_row {
            Some(r) => r == row_idx,
            None => false,
        };

        // 1. Calculate DDR5 bus latency
        let mut dram_cycles = if is_hit {
            DDR5_CL_CYCLES // Row Buffer Hit: 30 DRAM cycles (~10.0 ns)
        } else {
            DDR5_T_RP_CYCLES + DDR5_T_RCD_CYCLES + DDR5_CL_CYCLES // Row Buffer Conflict: 106 DRAM cycles (~35.3 ns)
        };

        // 2. Enforce tRAS minimum row active time penalty if row closed prematurely
        if !is_hit && self.banks[bank_idx].is_active {
            let active_dram_cycles = DDR5_T_RAS_CYCLES;
            if dram_cycles < active_dram_cycles {
                dram_cycles = active_dram_cycles;
            }
        }

        // 3. Periodic tREFI refresh stall check (every 7.8 microseconds)
        let mut refresh_stall_ns = 0.0;
        self.last_refresh_timestamp_ns += (dram_cycles as f64) / DDR5_FREQ_HZ * 1.0e9;
        if self.last_refresh_timestamp_ns >= DDR5_TREFI_INTERVAL_NS {
            refresh_stall_ns = 100.0; // 100 ns refresh stall penalty (tRFC)
            self.last_refresh_timestamp_ns = 0.0;
            self.total_refresh_energy_joules += 5.2e-8; // 52 nJ refresh burst
        }

        // Convert DRAM clock cycles (3.0 GHz) + refresh stall to host CPU clock cycles
        let latency_ns = ((dram_cycles as f64) / DDR5_FREQ_HZ * 1.0e9) + refresh_stall_ns;
        let cpu_cycles = (latency_ns * 1.0e-9 * cpu_f_clock.0).ceil() as u64;

        // Energy model: 1.25 nJ per 64-byte burst read/write + 0.45 nJ bank activate
        let energy_joules = if is_hit {
            1.25e-9
        } else {
            1.25e-9 + 0.45e-9
        };

        // Update Bank State
        self.banks[bank_idx].open_row = Some(row_idx);
        self.banks[bank_idx].is_active = true;
        self.total_access_energy_joules += energy_joules;
        self.total_dram_cycles += dram_cycles;

        Ok((cpu_cycles, Joules(energy_joules)))
    }
}
