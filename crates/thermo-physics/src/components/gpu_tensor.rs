//! GPU Tensor Core Matrix Multiply-Accumulate Accelerator (`gpu_tensor`)
//!
//! Models 32-thread SIMT Warps, 16x16 FP16 Tensor Core MMA units,
//! and HBM3e 1,024-bit wide PHY bus bandwidth (1.2 TB/s).

use crate::types::errors::ThermoSimError;
use crate::types::units::*;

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

    /// Execute 16x16 FP16 Tensor Core Matrix Multiply-Accumulate step across SIMT Warps: C = A * B
    pub fn execute_mma_fp16(
        &mut self,
        matrix_a: &[f32; 256],
        matrix_b: &[f32; 256],
        cpu_f_clock: Hertz,
    ) -> Result<([f32; 256], u64, Joules, Watts), ThermoSimError> {
        let mut out_matrix = [0.0f32; 256];

        // Perform actual 16x16 FP16 matrix multiplication: C[i, j] = sum_k (A[i, k] * B[k, j])
        for row in 0..16 {
            for col in 0..16 {
                let mut sum = 0.0f32;
                for k in 0..16 {
                    sum += matrix_a[row * 16 + k] * matrix_b[k * 16 + col];
                }
                out_matrix[row * 16 + col] = sum;
            }
        }

        // HBM3e memory transfer latency: 2048 bytes @ 1.2 TB/s = 1.7067 ns
        let hbm_transfer_time_sec = (256 * 8) as f64 / HBM3E_BANDWIDTH_BYTES_PER_SEC;
        let gpu_exec_time_sec = 12.0 / 1.8e9; // 12 GPU cycles @ 1.8 GHz Core Clock
        let total_time_sec = hbm_transfer_time_sec + gpu_exec_time_sec;

        let cpu_cycles = (total_time_sec * cpu_f_clock.0).ceil() as u64;

        // Energy model: 512 FP16 ops per 16x16 MMA @ 0.8 pJ/op = 409.6 pJ
        let energy_joules = 409.6e-12;
        let power_watts = energy_joules * cpu_f_clock.0;

        self.total_mma_operations += 512;
        self.total_hbm_bytes_transferred += 2048;
        self.total_energy_joules += energy_joules;

        Ok((
            out_matrix,
            cpu_cycles,
            Joules(energy_joules),
            Watts(power_watts),
        ))
    }
}
