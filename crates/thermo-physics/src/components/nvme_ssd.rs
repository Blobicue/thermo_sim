//! NVMe PCIe 5.0 x4 Storage Controller & NAND Flash Memory Model (`nvme_ssd`)
//!
//! Models PCIe 5.0 x4 bus lanes (15.75 GB/s), NAND Flash page read (25 us),
//! page program (200 us), block erase (2.0 ms), FTL GC wear-leveling, and P/E cycle degradation.

use crate::types::errors::ThermoSimError;
use crate::types::units::*;

/// PCIe 5.0 x4 Interface Throughput (15.75 GB/s)
pub const PCIE5_BANDWIDTH_BYTES_PER_SEC: f64 = 15.75e9;

/// NAND Flash Block Size (64 Pages = 256 KB per Block)
pub const NAND_PAGES_PER_BLOCK: usize = 64;

#[derive(Debug, Clone)]
pub struct NvmePcie5Storage {
    pub total_bytes_read: u64,
    pub total_bytes_written: u64,
    pub written_pages_in_current_block: usize,
    pub program_erase_cycles: u64,
    pub total_energy_joules: f64,
    pub total_gc_pauses: u64,
    pub current_active_block: usize,
    pub block_pe_cycles: Vec<u64>,
}

impl Default for NvmePcie5Storage {
    fn default() -> Self {
        Self {
            total_bytes_read: 0,
            total_bytes_written: 0,
            written_pages_in_current_block: 0,
            program_erase_cycles: 0,
            total_energy_joules: 0.0,
            total_gc_pauses: 0,
            current_active_block: 0,
            block_pe_cycles: vec![0; 128], // 128 Flash Blocks
        }
    }
}

impl NvmePcie5Storage {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform NVMe Page Read (4KB page), returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn read_page(
        &mut self,
        _lba: usize,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let bus_transfer_time_sec = 4096.0 / PCIE5_BANDWIDTH_BYTES_PER_SEC;
        let nand_read_time_sec = 25.0e-6; // 25.0 microseconds NAND page read delay
        let total_time_sec = bus_transfer_time_sec + nand_read_time_sec;

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;
        let energy_joules = 1.2e-6; // 1.2 microjoules per page read

        self.total_bytes_read += 4096;
        self.total_energy_joules += energy_joules;

        Ok((cpu_cycles, Joules(energy_joules)))
    }

    /// Perform NVMe Page Program/Write (4KB page), returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn write_page(
        &mut self,
        _lba: usize,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let bus_transfer_time_sec = 4096.0 / PCIE5_BANDWIDTH_BYTES_PER_SEC;
        let nand_prog_time_sec = 200.0e-6; // 200.0 microseconds NAND page program delay
        let mut total_time_sec = bus_transfer_time_sec + nand_prog_time_sec;

        self.written_pages_in_current_block += 1;

        // FTL Garbage Collection & Wear Leveling trigger when current block is full (64 pages = 256 KB)
        if self.written_pages_in_current_block >= NAND_PAGES_PER_BLOCK {
            let target_block = self.current_active_block;
            let (erase_cycles, erase_energy) = self.erase_block(target_block, cpu_f_clock)?;
            total_time_sec += (erase_cycles as f64) / cpu_f_clock.0;
            self.total_energy_joules += erase_energy.0;

            // Wear leveling: Switch active allocation pointer to next block
            self.current_active_block =
                (self.current_active_block + 1) % self.block_pe_cycles.len();
            self.written_pages_in_current_block = 0;
            self.total_gc_pauses += 1;
        }

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;
        let energy_joules = 8.5e-6; // 8.5 microjoules per page program

        self.total_bytes_written += 4096;
        self.total_energy_joules += energy_joules;

        Ok((cpu_cycles, Joules(energy_joules)))
    }

    /// Perform NAND Flash Block Erase (256 KB block, 2.0 ms latency), incrementing P/E cycle count
    pub fn erase_block(
        &mut self,
        block_idx: usize,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let erase_time_sec = 2.0e-3; // 2.0 milliseconds block erase delay (tBERS)
        let cpu_cycles = (erase_time_sec * cpu_f_clock.0).ceil() as u64;
        let energy_joules = 45.0e-6; // 45 microjoules per block erase

        if block_idx < self.block_pe_cycles.len() {
            self.block_pe_cycles[block_idx] += 1;
        }
        self.program_erase_cycles += 1;

        Ok((cpu_cycles, Joules(energy_joules)))
    }
}
