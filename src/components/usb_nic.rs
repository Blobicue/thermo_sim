//! USB 3.2 Host Controller & 10GbE Network Interface Card DMA (`usb_nic`)
//!
//! Models USB 3.2 Gen 2x2 (20 Gbps) host PHY controller delay, packet framing,
//! and 10GbE Network Interface Card (NIC) PCIe DMA packet transfer latency.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// USB 3.2 Gen 2x2 Throughput (20 Gbps = 2.5 GB/s)
pub const USB32_BANDWIDTH_BYTES_PER_SEC: f64 = 2.5e9;

/// 10GbE Network Throughput (10 Gbps = 1.25 GB/s)
pub const NIC10G_BANDWIDTH_BYTES_PER_SEC: f64 = 1.25e9;

#[derive(Debug, Clone)]
pub struct UsbAndNetworkController {
    pub total_usb_bytes: u64,
    pub total_nic_bytes: u64,
    pub total_packets_processed: u64,
    pub total_energy_joules: f64,
}

impl Default for UsbAndNetworkController {
    fn default() -> Self {
        Self {
            total_usb_bytes: 0,
            total_nic_bytes: 0,
            total_packets_processed: 0,
            total_energy_joules: 0.0,
        }
    }
}

impl UsbAndNetworkController {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform USB 3.2 Gen 2x2 Host Transfer (e.g. 512 bytes), returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn transfer_usb_data(
        &mut self,
        payload_bytes: usize,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let bus_transfer_time_sec = (payload_bytes as f64) / USB32_BANDWIDTH_BYTES_PER_SEC;
        let usb_phy_delay_sec = 45.0e-9; // 45.0 ns USB 3.2 PHY packet framing delay
        let total_time_sec = bus_transfer_time_sec + usb_phy_delay_sec;

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;
        let energy_joules = 2.1e-9 * ((payload_bytes as f64) / 512.0).max(1.0);

        self.total_usb_bytes += payload_bytes as u64;
        self.total_packets_processed += 1;
        self.total_energy_joules += energy_joules;

        Ok((cpu_cycles, Joules(energy_joules)))
    }

    /// Perform 10GbE NIC Network DMA Packet Transfer (e.g. 1500-byte Ethernet Frame), returning (elapsed_cpu_cycles, energy_dissipated)
    pub fn transfer_nic_dma_packet(
        &mut self,
        frame_bytes: usize,
        cpu_f_clock: Hertz,
    ) -> Result<(u64, Joules), ThermoSimError> {
        let bus_transfer_time_sec = (frame_bytes as f64) / NIC10G_BANDWIDTH_BYTES_PER_SEC;
        let nic_ring_delay_sec = 85.0e-9; // 85.0 ns NIC ring buffer DMA interrupt delay
        let total_time_sec = bus_transfer_time_sec + nic_ring_delay_sec;

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;
        let energy_joules = 5.4e-9 * ((frame_bytes as f64) / 1500.0).max(1.0);

        self.total_nic_bytes += frame_bytes as u64;
        self.total_packets_processed += 1;
        self.total_energy_joules += energy_joules;

        Ok((cpu_cycles, Joules(energy_joules)))
    }
}
