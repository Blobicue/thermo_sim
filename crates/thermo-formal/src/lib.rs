//! `thermo-formal` — Formal Verification, Lean 4 Kernel Bridge, Theorem DAG & Verilog Foundry
//!
//! Default features include only grounded verification, Clifford+T optimization, CHL isomorphism,
//! independent verifiers, Lean 4 kernel bridge, theorem DAG, and Verilog synthesis.
//! Speculative conceptual modules (`pqc_ledger`, `photonic_crossbar`, `quantum_vqe`, `hybrid_mesh`)
//! and Tier 5/6 speculative horizon synthesis are gated behind the opt-in `experimental` feature.

pub mod formal;
pub mod foundry;
pub mod theorem_tree;

pub use thermo_physics::{components, dag, physics, types};
pub use thermo_sim::engine;
