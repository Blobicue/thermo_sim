//! Formal Verification, Lean 4 / Ladderlang Homomorphisms & Constructive Proof Engines
//!
//! Bridges abstract mathematical proposition logic to reversible thermodynamic silicon circuits.
//! Speculative/conceptual horizon modules (`hybrid_mesh`, `photonic_crossbar`, `pqc_ledger`,
//! `quantum_vqe`) are gated behind the opt-in `experimental` Cargo feature.

pub mod ascon_dom_chi_rtl;
pub mod audit_pack;
pub mod caliptra_kmac_dom_rtl;
pub mod chl_isomorphism;
pub mod clock_gate_rtl;
pub mod compcert_thermo;
pub mod dom_gadget_rtl;
pub mod dom_tmr_rtl;
#[cfg(feature = "experimental")]
pub mod hybrid_mesh;
pub mod keccak_dom_core_rtl;
pub mod kyber_ntt_rtl;
pub mod moe_router_rtl;
pub mod multi_qubit_topological;
pub mod noc_router_rtl;
pub mod opentitan_aes_dom_rtl;
pub mod opentitan_aes_sbox_dom_8bit_rtl;
#[cfg(feature = "experimental")]
pub mod photonic_crossbar;
pub mod pqc_hash_rtl;
#[cfg(feature = "experimental")]
pub mod pqc_ledger;
pub mod probe_fixer;
pub mod probe_verifier;
pub mod proof_by_simulation;
#[cfg(feature = "experimental")]
pub mod quantum_vqe;
pub mod rtl_cosim;
pub mod sc_benchmark_ledger;
pub mod sc_jit_verifier;
pub mod sc_lean_bridge;
pub mod sc_memory_verifier;
pub mod sc_verilog_verifier;
pub mod scp_attestation;
pub mod shuttle_asic_rtl;
pub mod silicon_benchmark;
pub mod soc_arbiter_rtl;
pub mod spec_barrier_rtl;
pub mod stream_quantization;
pub mod sv_dom_rtl;
pub mod sv_lower;
pub mod synth_audit;
pub mod synth_audit_rtl;
pub mod systolic_mac_rtl;
pub mod t_gate_optimizer;
pub mod tactic_morphogenesis;
pub mod ternary_zvs_rtl;
pub mod thermo_cluster_soc_rtl;
pub mod thermo_core_rtl;
pub mod tmr_fault_rtl;
pub mod topoladder_lang;
pub mod topological_benchmark;
pub mod topological_quantum;
pub mod transition_dom_rtl;
pub mod w4a8_mac_rtl;
pub mod wddl_rtl;
pub mod yosys_sat;
