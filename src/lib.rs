//! THERMO_SIM — First-Principles Physics & Thermodynamic Hardware Simulator Engine
//!
//! Grounds computation directly in thermodynamics, electromagnetism, and semiconductor physics.
//! Any assembly, clocking, or memory operation that violates physical law produces a hard refusal error.

pub mod components;
pub mod dag;
pub mod engine;
pub mod formal;
pub mod foundry;
pub mod physics;
pub mod types;

pub use components::alu_vector::*;
pub use components::cmos_gate::*;
pub use components::dram::*;
pub use components::gpu_tensor::*;
pub use components::l1_cache::*;
pub use components::l2_l3_cache::*;
pub use components::nvme_ssd::*;
pub use components::sram_cell::*;
pub use components::transistor::*;
pub use components::zmm_register::*;
pub use dag::*;
pub use engine::core_module::*;
pub use engine::hardware_deployer::*;
pub use engine::multi_core::*;
pub use engine::project_library::*;
pub use physics::constants::*;
pub use types::errors::ThermoSimError;
pub use types::units::*;
