//! Platform Controller Hub (PCH Chipset) & PCIe Root Complex (`pch_chipset`)
//!
//! Models the motherboard Platform Controller Hub (Southbridge), Direct Media Interface
//! (DMI 4.0 x8 @ 15.75 GB/s), PCIe Root Complex topology, and eSPI/LPC bus latency.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// DMI 4.0 x8 Bus Link Throughput (15.75 GB/s)
pub const DMI4_BANDWIDTH_BYTES_PER_SEC: f64 = 15.75e9;

#[derive(Debug, Clone)]
pub struct PlatformControllerHub {
    pub total_dmi_bytes_transferred: u64,
    pub total_transactions_count: u64,
    pub total_energy_joules: f64,
}

impl Default for PlatformControllerHub {
    fn default() -> Self {
        Self {
            total_dmi_bytes_transferred: 0,
            total_transactions_count: 0,
            total_energy_joules: 0.0,
        }
    }
}

impl PlatformControllerHub {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform CPU-to-PCH DMI 4.0 transaction (e.g. 64-byte payload), returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn transfer_dmi_payload(
        &mut self,
        payload_bytes: usize,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let bus_transfer_time_sec = (payload_bytes as f64) / DMI4_BANDWIDTH_BYTES_PER_SEC;
        let pch_route_delay_sec = 12.0e-9; // 12.0 ns PCH internal switch packet routing delay
        let total_time_sec = bus_transfer_time_sec + pch_route_delay_sec;

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;

        // Energy model: 0.85 nJ per 64-byte PCH transaction
        let energy_joules = 0.85e-9 * ((payload_bytes as f64) / 64.0).max(1.0);

        self.total_dmi_bytes_transferred += payload_bytes as u64;
        self.total_transactions_count += 1;
        self.total_energy_joules += energy_joules;

        Ok((cpu_cycles, Joules(energy_joules)))
    }
}
