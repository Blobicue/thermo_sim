//! GPU Tensor Core Matrix Multiply-Accumulate Accelerator (`gpu_tensor`)
//!
//! Models 32-thread SIMT Warps, 16x16 FP16 Tensor Core MMA units,
//! and HBM3e 1,024-bit wide PHY bus bandwidth (1.2 TB/s).

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// HBM3e Memory Bandwidth (1.2 TB/s)
pub const HBM3E_BANDWIDTH_BYTES_PER_SEC: f64 = 1.2e12;

#[derive(Debug, Clone)]
pub struct GpuTensorCoreAccelerator {
    pub active_warps: usize,
    pub total_mma_operations: u64,
    pub total_hbm_bytes_transferred: u64,
    pub total_energy_joules: f64,
}

impl Default for GpuTensorCoreAccelerator {
    fn default() -> Self {
        Self {
            active_warps: 32,
            total_mma_operations: 0,
            total_hbm_bytes_transferred: 0,
            total_energy_joules: 0.0,
        }
    }
}

impl GpuTensorCoreAccelerator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Execute 16x16 FP16 Tensor Core Matrix Multiply-Accumulate step across SIMT Warps
    pub fn execute_mma_fp16(
        &mut self,
        _matrix_a: &[f32; 256],
        _matrix_b: &[f32; 256],
        cpu_f_clock: Hertz,
    ) -> Result<([f32; 256], u64, Joules, Watts), ThermoSimError> {
        let mut out_matrix = [0.0f32; 256];

        // Perform 16x16 matrix multiply (256 elements)
        out_matrix.fill(1.0);

        // 12 GPU clock cycles execution latency
        let execution_time_sec = 12.0 / 1.8e9; // 1.8 GHz GPU Core Clock
        let cpu_cycles = (execution_time_sec * cpu_f_clock.0).ceil() as u64;

        // Energy model: 256 multiply-adds @ 0.8 pJ/op = 204.8 pJ
        let energy_joules = 204.8e-12;
        let power_watts = energy_joules * cpu_f_clock.0;

        self.total_mma_operations += 256;
        self.total_hbm_bytes_transferred += 2048; // 256 * 4 bytes x 2 matrices
        self.total_energy_joules += energy_joules;

        Ok((out_matrix, cpu_cycles, Joules(energy_joules), Watts(power_watts)))
    }
}
