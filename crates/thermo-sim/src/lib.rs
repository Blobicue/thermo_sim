//! `thermo-sim` — Clock-Cycle Execution Engine, ISA, Proof Certificates & Project Library
//!
//! Builds on `thermo-physics` with zero external crates.io dependencies.

pub mod clock_tree;
pub mod compiler;
pub mod dom_masking;
pub mod engine;
pub mod fault_injection;
pub mod gdsii;
pub mod hls_synth;
pub mod json_util;
pub mod llm_inference;
pub mod manhattan_router;
pub mod ml_kem_ntt;
pub mod noc_mesh;
pub mod physical_layout;
pub mod pqc_hash;
pub mod sec_audit;
pub mod sidechannel;
pub mod soc_tapeout;
pub mod speculative_ooo;
pub mod spice_char;
pub mod systolic_array;
pub mod ternary_zvs;
pub mod trace_export;
pub mod trace_ingest;
pub mod vcd_power;
pub mod vcd_tvla;

pub use engine::core_module::*;
pub use engine::hardware_deployer::*;
pub use engine::multi_core::*;
pub use engine::project_library::*;
pub use thermo_physics::*;
