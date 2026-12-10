//! Hybrid Quantum-Classical Topological Co-Processor Mesh (`hybrid_mesh`)
//!
//! Theorem H15: Hybrid Topological Quantum-Classical Coherence Invariant.
//! Manages zero-copy coherent memory binding between classical 512-bit AVX-512 ZMM vector
//! registers and N-qubit topological anyon registers via deterministic CXL 3.0 coherency:
//!
//!   Classical AVX-512 Vector State <===(CXL 3.0 Zero-Copy)===> Topological Anyon Manifold
//!   Continuous Parametric Dispatch: ZMM[theta_0..theta_7] -> Parallel Unitary Braid Rotations
//!   Entropy Invariant: Classical Dissipation + Topological Unitary (dS = 0) <= TDP Limit

use crate::components::zmm_register::ZmmRegister512;
use crate::formal::multi_qubit_topological::MultiQubitTopologicalRegister;
use crate::formal::topological_quantum::{Complex64, UnitaryMatrix2x2};
use crate::types::errors::ThermoSimError;
use crate::types::units::Kelvin;

/// A coherent hybrid execution frame binding classical registers to quantum anyon registers
#[derive(Debug, Clone)]
pub struct HybridExecutionFrame {
    pub frame_id: u64,
    pub classical_zmm: ZmmRegister512,
    pub quantum_register: MultiQubitTopologicalRegister,
    pub active_cxl_coherence: bool,
    pub total_hybrid_cycles: u64,
    pub total_energy_joules: f64,
}

/// The Hybrid Quantum-Classical Co-Processor Engine
pub struct HybridQuantumClassicalMesh {
    pub num_qubits: usize,
    pub cxl_latency_cycles: u64,
}

impl Default for HybridQuantumClassicalMesh {
    fn default() -> Self {
        Self {
            num_qubits: 8,
            cxl_latency_cycles: 42,
        }
    }
}

impl HybridQuantumClassicalMesh {
    pub fn new(num_qubits: usize) -> Result<Self, ThermoSimError> {
        if num_qubits == 0 || num_qubits > 16 {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: "HybridQuantumClassicalMesh".to_string(),
                missing_prerequisite_node: "num_qubits".to_string(),
                reason: format!(
                    "Supported qubit count is 1..=16 (requested: {})",
                    num_qubits
                ),
            });
        }
        Ok(Self {
            num_qubits,
            cxl_latency_cycles: 42,
        })
    }

    /// Allocate a new coherent hybrid execution frame
    pub fn create_frame(&self, frame_id: u64) -> Result<HybridExecutionFrame, ThermoSimError> {
        let q_reg = MultiQubitTopologicalRegister::new(self.num_qubits)?;
        Ok(HybridExecutionFrame {
            frame_id,
            classical_zmm: ZmmRegister512::new(Kelvin(300.0)),
            quantum_register: q_reg,
            active_cxl_coherence: true,
            total_hybrid_cycles: 0,
            total_energy_joules: 0.0,
        })
    }

    /// Dispatch 8 classical rotation parameters from a 512-bit ZMM vector directly into 8 topological qubits
    pub fn dispatch_zmm_parametric_rotations(
        &self,
        frame: &mut HybridExecutionFrame,
        param_zmm: &[f64; 8],
    ) -> Result<(), ThermoSimError> {
        let n = self.num_qubits.min(8);

        for (q, &theta) in param_zmm.iter().enumerate().take(n) {
            // Parametric Z-rotation: R_z(theta) = diag(e^{-i*theta/2}, e^{i*theta/2})
            let u_rot = UnitaryMatrix2x2 {
                m: [
                    [Complex64::from_polar(1.0, -theta / 2.0), Complex64::zero()],
                    [Complex64::zero(), Complex64::from_polar(1.0, theta / 2.0)],
                ],
            };
            frame
                .quantum_register
                .apply_single_qubit_unitary(q, &u_rot)?;
        }

        frame.total_hybrid_cycles += self.cxl_latency_cycles;
        frame.total_energy_joules += (self.cxl_latency_cycles as f64) * 1.75e-13;

        Ok(())
    }

    /// Read quantum measurement probabilities directly into classical 512-bit ZMM vector format
    pub fn read_probabilities_to_zmm(&self, frame: &HybridExecutionFrame) -> [f64; 8] {
        let mut out = [0.0; 8];
        let n = (1 << self.num_qubits).min(8);
        for (i, slot) in out.iter_mut().enumerate().take(n) {
            *slot = frame.quantum_register.state_probability(i);
        }
        out
    }
}
