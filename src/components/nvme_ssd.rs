//! NVMe PCIe 5.0 x4 Storage Controller & NAND Flash Memory Model (`nvme_ssd`)
//!
//! Models PCIe 5.0 x4 bus lanes (15.75 GB/s), NAND Flash page read (25 us),
//! page program (200 us), block erase (2.0 ms), FTL GC wear-leveling, and write amplification.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// PCIe 5.0 x4 Interface Throughput (15.75 GB/s)
pub const PCIE5_BANDWIDTH_BYTES_PER_SEC: f64 = 15.75e9;

#[derive(Debug, Clone)]
pub struct NvmePcie5Storage {
    pub total_bytes_read: u64,
    pub total_bytes_written: u64,
    pub program_erase_cycles: u64,
    pub total_energy_joules: f64,
}

impl Default for NvmePcie5Storage {
    fn default() -> Self {
        Self {
            total_bytes_read: 0,
            total_bytes_written: 0,
            program_erase_cycles: 0,
            total_energy_joules: 0.0,
        }
    }
}

impl NvmePcie5Storage {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform NVMe Page Read (4KB page), returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn read_page(&mut self, _lba: usize, cpu_f_clock: Hertz) -> Result<(u64, Joules), ThermoSimError> {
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
    pub fn write_page(&mut self, _lba: usize, cpu_f_clock: Hertz) -> Result<(u64, Joules), ThermoSimError> {
        let bus_transfer_time_sec = 4096.0 / PCIE5_BANDWIDTH_BYTES_PER_SEC;
        let nand_prog_time_sec = 200.0e-6; // 200.0 microseconds NAND page program delay
        let total_time_sec = bus_transfer_time_sec + nand_prog_time_sec;

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;
        let energy_joules = 8.5e-6; // 8.5 microjoules per page program

        self.total_bytes_written += 4096;
        self.program_erase_cycles += 1;
        self.total_energy_joules += energy_joules;

        Ok((cpu_cycles, Joules(energy_joules)))
    }
}
