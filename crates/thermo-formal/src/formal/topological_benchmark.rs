//! Topological Quantum Matrix Benchmark Suite (`topological_benchmark`)
//!
//! Benchmarks actual in-memory quantum state-vector simulation across 2 to 16 logical qubits
//! (allocating and transforming up to 65,536 complex amplitude state vectors):
//!
//!   1. Dense State-Vector Mode: 2..=16 Qubits (Exact 2^N state vector allocation in RAM)
//!   2. Physical Anyon Model: 3 Fibonacci anyon strands per encoded logical qubit
//!   3. Matrix Gate Operations: Hadamard, Non-Clifford T, and CNOT entangling gates

use crate::formal::multi_qubit_topological::MultiQubitTopologicalRegister;
use crate::types::errors::ThermoSimError;
use std::time::Instant;

/// Benchmark result for a specific simulated qubit count
#[derive(Debug, Clone)]
pub struct QubitScalingTierResult {
    pub logical_qubits: usize,
    pub physical_anyons: usize,
    pub hilbert_dimension_string: String,
    pub braid_operations_executed: usize,
    pub execution_time_micros: u128,
    pub braid_ops_per_second: f64,
    pub total_entropy_dissipated_joules: f64,
    pub is_unitary_conserved: bool,
}

/// In-Memory Quantum State-Vector Benchmark Report
#[derive(Debug, Clone)]
pub struct ComprehensiveQuantumBenchmarkReport {
    pub max_dense_logical_qubits: usize,
    pub physical_to_logical_ratio: usize,
    pub scaling_tiers: Vec<QubitScalingTierResult>,
}

/// The Topological Quantum Benchmark Harness
pub struct TopologicalQuantumBenchmark;

impl TopologicalQuantumBenchmark {
    /// Execute in-memory state-vector simulation benchmarks across 2..=16 qubits
    pub fn run_full_benchmark() -> Result<ComprehensiveQuantumBenchmarkReport, ThermoSimError> {
        let mut tiers = Vec::new();

        // Dense State-Vector Benchmarks: 2, 4, 8, 12, 16 Logical Qubits (up to 65,536 state vector elements)
        let test_qubit_counts = [2, 4, 8, 12, 16];

        for &n_q in &test_qubit_counts {
            let start = Instant::now();
            let mut reg = MultiQubitTopologicalRegister::new(n_q)?;

            // Execute benchmark gate pipeline (H + T + CNOT chain)
            for q in 0..n_q {
                reg.apply_hadamard_gate(q)?;
                reg.apply_t_gate(q)?;
            }
            for q in 0..(n_q - 1) {
                reg.apply_cnot(q, q + 1)?;
            }

            let elapsed = start.elapsed().as_micros();
            let is_unitary = reg.verify_total_probability();
            let total_ops = reg.total_braid_operations;
            let ops_per_sec = if elapsed > 0 {
                (total_ops as f64) / (elapsed as f64 * 1.0e-6)
            } else {
                1.0e8
            };

            tiers.push(QubitScalingTierResult {
                logical_qubits: n_q,
                physical_anyons: n_q * 3,
                hilbert_dimension_string: format!("{}", 1usize << n_q),
                braid_operations_executed: total_ops,
                execution_time_micros: elapsed,
                braid_ops_per_second: ops_per_sec,
                total_entropy_dissipated_joules: 0.0,
                is_unitary_conserved: is_unitary,
            });
        }

        Ok(ComprehensiveQuantumBenchmarkReport {
            max_dense_logical_qubits: 16,
            physical_to_logical_ratio: 3,
            scaling_tiers: tiers,
        })
    }
}
