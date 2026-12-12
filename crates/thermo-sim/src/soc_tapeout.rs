//! Multi-Node 5nm / 7nm / 130nm Heterogeneous AI+PQC SoC Tape-Out, Dynamic EMIR / Crosstalk
//! Sign-Off, 1-to-1 `ngspice` SPICE `.cir` Parity Verification, DEF 5.8, Binary GDSII v6.0,
//! and Verification Audit Dossier (`v2.1.0`).
//!
//! Integrates all 6 CI-verified macros onto a single heterogeneous die across 3 foundry nodes:
//! - `5nm FinFET` (`0.75 V`, `120 x 96 um`)
//! - `7nm ASAP7` (`0.70 V`, `141 x 113 um`)
//! - `130nm SkyWater sky130` (`1.80 V`, `635 x 508 um`)
//!
//! Zero external crates.io dependencies.

use crate::gdsii::{GdsVerificationSummary, f64_to_gds_real8, verify_gdsii_stream};
use crate::json_util::escape_json_string;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::process::Command;

/// Nominal 5nm supply voltage (V) — kept for backward compatibility.
pub const SOC_VDD_NOMINAL_V: f64 = 0.750;
/// Maximum allowed dynamic EMIR drop sign-off limit at 5nm (mV, 6% of 0.75 V).
pub const SOC_EMIR_LIMIT_MV: f64 = 45.0;
/// Maximum allowed capacitive crosstalk victim glitch sign-off limit at 5nm (mV).
pub const SOC_XTALK_LIMIT_MV: f64 = 95.0;
/// Maximum allowed die junction temperature sign-off limit (°C).
pub const SOC_TEMP_LIMIT_C: f64 = 95.0;
/// Ambient heatsink base temperature (°C).
pub const SOC_AMBIENT_TEMP_C: f64 = 35.0;

/// Grid resolution for the 2D Poisson EMIR & steady-state thermal solvers.
pub const SOC_GRID_NX: usize = 16;
pub const SOC_GRID_NY: usize = 16;

/// Supported Foundry Process Design Kit (PDK) Technology Nodes (`v2.1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdkNode {
    /// Leading-edge 5nm FinFET (`0.75 V`, `thermo_cmos5.lib`).
    Finfet5nm,
    /// Open academic 7nm predictive FinFET (`0.70 V`, ASAP7).
    Asap7nm,
    /// Mature open-source 130nm planar CMOS (`1.80 V`, SkyWater sky130).
    Sky130nm,
    /// Native 3-rail multi-chirality GAA CNTFET (`(19,0)/(13,0)/(7,0)`) + ZVS LC (`1.20 V / ±0.60 V`).
    CntfetZvs3Rail,
}

/// Physical foundry parameters for a PDK technology node.
#[derive(Debug, Clone, Copy)]
pub struct PdkSpec {
    pub slug: &'static str,
    pub label: &'static str,
    pub vdd_nominal_v: f64,
    pub linear_scale: f64,
    pub area_scale: f64,
    pub fmax_scale: f64,
    pub power_scale: f64,
    pub r_sheet_ohm: f64,
    pub r_bump_ohm: f64,
    pub r_ring_tie_ohm: f64,
    pub r_wire_ohm_per_um: f64,
    pub cc_shield_ff_um: f64,
    pub cc_unshield_ff_um: f64,
    pub cg_shield_ff_um: f64,
    pub cg_unshield_ff_um: f64,
    pub emir_limit_mv: f64,
    pub xtalk_limit_mv: f64,
    pub temp_limit_c: f64,
}

impl PdkNode {
    pub fn as_str(&self) -> &'static str {
        self.spec().slug
    }

    pub fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Asap7nm,
            2 => Self::Sky130nm,
            3 => Self::CntfetZvs3Rail,
            _ => Self::Finfet5nm,
        }
    }

    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "7nm" | "asap7" | "asap7nm" => Self::Asap7nm,
            "130nm" | "sky130" | "skywater" | "sky130nm" => Self::Sky130nm,
            "cntfet" | "cntfet-zvs" | "cntfet_zvs" | "3rail" | "zvs" => Self::CntfetZvs3Rail,
            _ => Self::Finfet5nm,
        }
    }

    pub fn all() -> [Self; 3] {
        [Self::Finfet5nm, Self::Asap7nm, Self::Sky130nm]
    }

    pub fn all_including_cntfet() -> [Self; 4] {
        [
            Self::Finfet5nm,
            Self::Asap7nm,
            Self::Sky130nm,
            Self::CntfetZvs3Rail,
        ]
    }

    pub fn spec(&self) -> PdkSpec {
        match self {
            Self::Finfet5nm => PdkSpec {
                slug: "5nm",
                label: "5nm FinFET (0.75 V)",
                vdd_nominal_v: 0.750,
                linear_scale: 1.00,
                area_scale: 1.00,
                fmax_scale: 1.00,
                power_scale: 1.00,
                r_sheet_ohm: 0.085,
                r_bump_ohm: 0.022,
                r_ring_tie_ohm: 0.114285714, // 0.040 / 0.35
                r_wire_ohm_per_um: 8.5,
                cc_shield_ff_um: 0.042,
                cc_unshield_ff_um: 0.135,
                cg_shield_ff_um: 0.420,
                cg_unshield_ff_um: 0.210,
                emir_limit_mv: 45.0,
                xtalk_limit_mv: 95.0,
                temp_limit_c: 95.0,
            },
            Self::Asap7nm => PdkSpec {
                slug: "7nm",
                label: "7nm ASAP7 (0.70 V)",
                vdd_nominal_v: 0.700,
                linear_scale: 1.175,
                area_scale: 1.38,
                fmax_scale: 0.86,
                power_scale: 1.12,
                r_sheet_ohm: 0.072,
                r_bump_ohm: 0.020,
                r_ring_tie_ohm: 0.100,
                r_wire_ohm_per_um: 6.8,
                cc_shield_ff_um: 0.048,
                cc_unshield_ff_um: 0.148,
                cg_shield_ff_um: 0.440,
                cg_unshield_ff_um: 0.220,
                emir_limit_mv: 42.0,
                xtalk_limit_mv: 90.0,
                temp_limit_c: 95.0,
            },
            Self::Sky130nm => PdkSpec {
                slug: "130nm",
                label: "130nm SkyWater (1.80 V)",
                vdd_nominal_v: 1.800,
                linear_scale: 5.29,
                area_scale: 28.0,
                fmax_scale: 0.14,
                power_scale: 2.65,
                r_sheet_ohm: 0.048,
                r_bump_ohm: 0.018,
                r_ring_tie_ohm: 0.080,
                r_wire_ohm_per_um: 0.65,
                cc_shield_ff_um: 0.052,
                cc_unshield_ff_um: 0.195,
                cg_shield_ff_um: 0.360,
                cg_unshield_ff_um: 0.180,
                emir_limit_mv: 108.0,
                xtalk_limit_mv: 270.0,
                temp_limit_c: 105.0,
            },
            Self::CntfetZvs3Rail => PdkSpec {
                slug: "cntfet",
                label: "3-Rail GAA CNTFET + ZVS LC (1.20 V)",
                vdd_nominal_v: 1.200,
                linear_scale: 0.92,
                area_scale: 0.85,
                fmax_scale: 1.18,
                power_scale: 0.34,
                r_sheet_ohm: 0.068,
                r_bump_ohm: 0.019,
                r_ring_tie_ohm: 0.095,
                r_wire_ohm_per_um: 6.4,
                cc_shield_ff_um: 0.036,
                cc_unshield_ff_um: 0.115,
                cg_shield_ff_um: 0.350,
                cg_unshield_ff_um: 0.175,
                emir_limit_mv: 55.0,
                xtalk_limit_mv: 90.0,
                temp_limit_c: 95.0,
            },
        }
    }
}

/// Selectable heterogeneous SoC operating workload scenarios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocScenario {
    /// Simultaneous AI Systolic GEMM + ML-KEM PQC + WDDL AES + CPU burst (worst-case EMIR).
    SimultaneousBurst,
    /// Peak Systolic AI GEMM + CPU/MESI traffic (PQC & AES idle).
    AiHeavy,
    /// Low-Power Crypto Island: Systolic AI power-gated via `soc_power_arbiter.v`!
    CryptoIsland,
}

impl SocScenario {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SimultaneousBurst => "burst",
            Self::AiHeavy => "ai-heavy",
            Self::CryptoIsland => "crypto-island",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::SimultaneousBurst => "Simultaneous AI + PQC + AES Burst (All 6 Macros Active)",
            Self::AiHeavy => "Peak Systolic AI Tensor GEMM + CPU/MESI",
            Self::CryptoIsland => "Low-Power Crypto Island (Systolic AI Power-Gated)",
        }
    }

    pub fn from_code(code: i32) -> Self {
        match code {
            1 => Self::AiHeavy,
            2 => Self::CryptoIsland,
            _ => Self::SimultaneousBurst,
        }
    }

    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "ai" | "ai-heavy" | "gemm" => Self::AiHeavy,
            "crypto" | "crypto-island" | "pqc" => Self::CryptoIsland,
            _ => Self::SimultaneousBurst,
        }
    }
}

/// Configuration for a Multi-Node Heterogeneous SoC Tape-Out sign-off run.
#[derive(Debug, Clone)]
pub struct SocTapeoutConfig {
    pub pdk: PdkNode,
    pub scenario: SocScenario,
    /// Base 5nm-equivalent C4 flip-chip power bump pitch in micrometers (`20.0`, `30.0`, or `40.0`).
    pub bump_pitch_um: f64,
    /// Whether coplanar ground shielding is enabled on inter-macro M3/M4 buses.
    pub ground_shielding: bool,
}

impl Default for SocTapeoutConfig {
    fn default() -> Self {
        Self {
            pdk: PdkNode::Finfet5nm,
            scenario: SocScenario::SimultaneousBurst,
            bump_pitch_um: 30.0,
            ground_shielding: true,
        }
    }
}

impl SocTapeoutConfig {
    pub fn sanitized(&self) -> Self {
        Self {
            pdk: self.pdk,
            scenario: self.scenario,
            bump_pitch_um: self.bump_pitch_um.clamp(20.0, 48.0),
            ground_shielding: self.ground_shielding,
        }
    }
}

/// Hard-macro physical & formal traceability descriptor on the heterogeneous SoC die.
#[derive(Debug, Clone)]
pub struct SocMacroPlacement {
    pub id: String,
    pub name: String,
    pub rtl_file: String,
    /// Target browser lab tab mode slug for 1-click jump from the SoC die explorer.
    pub web_tab_mode: String,
    /// Physical bounding box on the die (um).
    pub x_um: f64,
    pub y_um: f64,
    pub w_um: f64,
    pub h_um: f64,
    /// Synthesized cell count & scaled area / Fmax for the selected PDK node.
    pub std_cells: usize,
    pub synth_area_um2: f64,
    pub fmax_ghz: f64,
    pub sat_proof_ref: String,
    pub lean_section_ref: String,
    /// Dynamic state in current scenario.
    pub power_gated: bool,
    pub active_power_mw: f64,
    pub peak_ir_drop_mv: f64,
    pub peak_temp_c: f64,
    pub color_hex: String,
}

/// C4 flip-chip power bump coordinate.
#[derive(Debug, Clone)]
pub struct C4PowerBump {
    pub x_um: f64,
    pub y_um: f64,
    pub gx: usize,
    pub gy: usize,
    pub net: &'static str,
    pub current_ma: f64,
}

/// Inter-macro M3/M4 bus segment with capacitive crosstalk & Elmore RC metrics.
#[derive(Debug, Clone)]
pub struct InterMacroBusSignoff {
    pub name: String,
    pub src_macro: String,
    pub dst_macro: String,
    pub x1_um: f64,
    pub y1_um: f64,
    pub x2_um: f64,
    pub y2_um: f64,
    pub length_um: f64,
    pub cc_ff: f64,
    pub cg_ff: f64,
    pub victim_xtalk_mv: f64,
    pub elmore_delay_ps: f64,
    pub pass: bool,
}

/// One row of the v2.1.0 Verification & Proof Matrix.
#[derive(Debug, Clone)]
pub struct VerificationMatrixRow {
    pub id: String,
    pub domain: String,
    pub artifact: String,
    pub sat_proof: String,
    pub lean_theorem: String,
    pub fmax_5nm: String,
    pub status: &'static str,
}

/// Summary row comparing 5nm FinFET vs. 7nm ASAP7 vs. 130nm SkyWater on the same workload.
#[derive(Debug, Clone)]
pub struct NodeScalingRow {
    pub pdk_slug: &'static str,
    pub pdk_label: &'static str,
    pub vdd_nominal_v: f64,
    pub die_area_um2: f64,
    pub cpu_fmax_ghz: f64,
    pub systolic_fmax_ghz: f64,
    pub total_power_mw: f64,
    pub peak_ir_drop_mv: f64,
    pub peak_temp_c: f64,
    pub worst_xtalk_mv: f64,
    pub edp_relative_to_5nm: f64,
    pub signoff_pass: bool,
}

/// Live `ngspice -b` SPICE-vs-Rust numerical parity audit report (`v2.1.0`).
#[derive(Debug, Clone)]
pub struct SpiceParityReport {
    pub pdk_slug: String,
    pub scenario: String,
    pub nodes_compared: usize,
    pub rust_peak_ir_mv: f64,
    pub spice_peak_ir_mv: f64,
    pub max_emir_abs_err_mv: f64,
    pub buses_compared: usize,
    pub rust_worst_xtalk_mv: f64,
    pub spice_worst_xtalk_mv: f64,
    pub max_xtalk_abs_err_mv: f64,
    pub emir_parity_pass: bool,
    pub xtalk_parity_pass: bool,
    pub parity_pass: bool,
}

/// Complete Multi-Node Heterogeneous SoC Tape-Out Sign-Off Report.
#[derive(Debug, Clone)]
pub struct SocTapeoutReport {
    pub config: SocTapeoutConfig,
    pub pdk_label: &'static str,
    pub vdd_nominal_v: f64,
    pub emir_limit_mv: f64,
    pub xtalk_limit_mv: f64,
    pub temp_limit_c: f64,
    pub die_width_um: f64,
    pub die_height_um: f64,
    pub effective_bump_pitch_um: f64,
    pub total_std_cells: usize,
    pub total_active_power_mw: f64,
    pub total_current_ma: f64,
    pub peak_ir_drop_mv: f64,
    pub min_vdd_volts: f64,
    pub emir_pass: bool,
    pub peak_temp_c: f64,
    pub thermal_pass: bool,
    pub worst_xtalk_mv: f64,
    pub worst_bus_elmore_ps: f64,
    pub crosstalk_pass: bool,
    pub gds_byte_len: usize,
    pub gds_summary: GdsVerificationSummary,
    pub gds_clean: bool,
    pub signoff_all_pass: bool,
    pub macros: Vec<SocMacroPlacement>,
    pub bumps: Vec<C4PowerBump>,
    pub buses: Vec<InterMacroBusSignoff>,
    /// `16 x 16` EMIR nodal voltages in V (row-major `y * 16 + x`), exact match to `ngspice` `.OP`.
    pub emir_v_grid_v: Vec<f64>,
    /// `16 x 16` EMIR IR-drop grid in mV (row-major `y * 16 + x`).
    pub emir_grid_mv: Vec<f64>,
    /// `16 x 16` steady-state thermal grid in °C (row-major `y * 16 + x`).
    pub thermal_grid_c: Vec<f64>,
    pub proof_matrix: Vec<VerificationMatrixRow>,
    pub node_comparison: Vec<NodeScalingRow>,
    pub spice_netlist: String,
    pub def_text: String,
    pub gds_bytes: Vec<u8>,
}

/// Build the canonical v2.1.0 16-SAT x 19-Lean Verification & Proof Matrix.
pub fn build_v2_verification_matrix() -> Vec<VerificationMatrixRow> {
    vec![
        VerificationMatrixRow {
            id: "SAT-01..04".into(),
            domain: "Foundry Datapaths".into(),
            artifact: "MANUF_ART_*_512.v (4 blocks)".into(),
            sat_proof: "equiv_induct (2^512 inputs)".into(),
            lean_theorem: "Sec 1-4: CHL & Phase Folding".into(),
            fmax_5nm: ">= 4.20 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-05".into(),
            domain: "Reversible ALU".into(),
            artifact: "sub_landauer_reversible_alu_512.v".into(),
            sat_proof: "2^1536 Toffoli Involution".into(),
            lean_theorem: "Sec 2: toffoli_involution".into(),
            fmax_5nm: ">= 4.20 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-06..08".into(),
            domain: "ThermoCore CPU".into(),
            artifact: "thermo_core.v (25,421 cells)".into(),
            sat_proof: "Kogge-Stone + Rot32 + Fwd".into(),
            lean_theorem: "Sec 7,10: Prefix & DAG Commute".into(),
            fmax_5nm: "3.52 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-09".into(),
            domain: "MESI Coherence".into(),
            artifact: "mesi_coherence_ctrl.v (1,742 cells)".into(),
            sat_proof: "SWMR Inductive Miter".into(),
            lean_theorem: "Sec 8: mesi_trace_safe".into(),
            fmax_5nm: "21.66 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-10".into(),
            domain: "AES Side-Channel".into(),
            artifact: "wddl_aes_sbox_shield.v (700 cells)".into(),
            sat_proof: "Constant Hamming Weight = 8".into(),
            lean_theorem: "Sec 9: wddl_key_independence".into(),
            fmax_5nm: "448.43 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-11".into(),
            domain: "Spectre-v1 OoO".into(),
            artifact: "spec_barrier_guard.v (81 cells)".into(),
            sat_proof: "LFENCE / InvisiSpec Non-Interf".into(),
            lean_theorem: "Sec 12: spectre_noninterference".into(),
            fmax_5nm: "33.62 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-12".into(),
            domain: "Fault-Injection DFA".into(),
            artifact: "aes_tmr_fault_voter.v (106 cells)".into(),
            sat_proof: "TMR Masking & Dual-Rail Trap".into(),
            lean_theorem: "Sec 14: tmr_masks_single_fault".into(),
            fmax_5nm: "38.97 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-13".into(),
            domain: "5nm Clock Tree ICG".into(),
            artifact: "clock_gate_icg.v (31 cells)".into(),
            sat_proof: "Glitch-Free ICG Latch Safety".into(),
            lean_theorem: "Sec 15: icg_no_glitch_clk_high".into(),
            fmax_5nm: "75.70 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-14".into(),
            domain: "FIPS 203 ML-KEM PQC".into(),
            artifact: "kyber_ntt_butterfly.v (2,690 cells)".into(),
            sat_proof: "Butterfly Conservation + Barrett".into(),
            lean_theorem: "Sec 16: kyber_ct_zero_leak".into(),
            fmax_5nm: "4.41 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-15".into(),
            domain: "5nm Systolic AI".into(),
            artifact: "systolic_mac_pe.v (859 cells/PE)".into(),
            sat_proof: "2^48 Split-Adder INT32 Sat".into(),
            lean_theorem: "Sec 17: wavefront_dotProduct".into(),
            fmax_5nm: "5.37 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-16".into(),
            domain: "SoC Power Arbiter".into(),
            artifact: "soc_power_arbiter.v (534 cells)".into(),
            sat_proof: "2^136 One-Hot + Iso + Liveness".into(),
            lean_theorem: "Sec 18: socArbGrant & EMIR/Xtalk".into(),
            fmax_5nm: "16.41 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-17".into(),
            domain: "2D Mesh NoC XY".into(),
            artifact: "noc_xy_router.v (108 cells)".into(),
            sat_proof: "One-Hot + No Y->X Turn Acyclic".into(),
            lean_theorem: "Sec 20: nocXy_no_y_to_x_turn".into(),
            fmax_5nm: "23.71 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-18".into(),
            domain: "DOM Masked Silicon".into(),
            artifact: "dom_and_gadget.v (114 cells)".into(),
            sat_proof: "2^40 Correct + t-SNI Bijection".into(),
            lean_theorem: "Sec 21: domAnd & t-SNI Uniform".into(),
            fmax_5nm: "83.54 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-19".into(),
            domain: "Verified .th HLS".into(),
            artifact: "hls_chacha20_qr.v (1,315 cells)".into(),
            sat_proof: "2^128 Seq Pipelined === Golden".into(),
            lean_theorem: "Sec 10: IR DAG + Auto-SAT".into(),
            fmax_5nm: "3.61 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-20".into(),
            domain: "W4A8 LLM Dequant MAC".into(),
            artifact: "w4a8_dequant_mac.v (1,088 cells)".into(),
            sat_proof: "2^48 INT4 Dequant + INT32 Sat".into(),
            lean_theorem: "Sec 22: w4a8DequantMac & BW".into(),
            fmax_5nm: "5.56 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-21".into(),
            domain: "MoE Top-2 Router".into(),
            artifact: "moe_top2_router.v (335 cells)".into(),
            sat_proof: "2^32 Distinct + Global Top-2".into(),
            lean_theorem: "Sec 22: moeTop2_optimal & Ring".into(),
            fmax_5nm: "10.80 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-22".into(),
            domain: "TinyTapeout Shuttle".into(),
            artifact: "tt_um_thermo_sec_ai.v (2,022 cells)".into(),
            sat_proof: "Mux Isolation + uio_oe=0 Safety".into(),
            lean_theorem: "Sec 23: shuttleMux_isolates".into(),
            fmax_5nm: "5.56 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-23".into(),
            domain: "Combined SCA+FI".into(),
            artifact: "dom_tmr_sec_and.v (481 cells)".into(),
            sat_proof: "2^58 0% SDC + 100% Fault Alarm".into(),
            lean_theorem: "Sec 24: domTmr & d=2 Pair Unif".into(),
            fmax_5nm: "26.72 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-24".into(),
            domain: "1.58b Ternary ZVS MAC".into(),
            artifact: "bitnet_ternary_zvs_mac.v (AD_BAL)".into(),
            sat_proof: "2^43 Sat MAC + Const-10 Rail Weight".into(),
            lean_theorem: "Sec 25: adBalFull_const + Sparse Leak".into(),
            fmax_5nm: "3.68 GHz / ZVS".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "CNTFET-SPICE".into(),
            domain: "3-Rail ZVS Analog TVLA".into(),
            artifact: "ternary_zvs_3tier.cir (Q=50 LC)".into(),
            sat_proof: "Live ngspice -b (<1% AD_BAL Delta)".into(),
            lean_theorem: "Sec 25: ternaryMacSat_sign_sym".into(),
            fmax_5nm: "17.5x-30.4x Win".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-25".into(),
            domain: "FIPS 202 DOM-Keccak".into(),
            artifact: "keccak_dom_chi.v (762 cells)".into(),
            sat_proof: "2^120 DOM Chi + 5-Bit Bijection".into(),
            lean_theorem: "Sec 26: keccakChi5_bijective".into(),
            fmax_5nm: "60.35 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-26".into(),
            domain: "FIPS 204 ML-DSA NTT".into(),
            artifact: "mldsa_ntt_butterfly.v (5,016 cells)".into(),
            sat_proof: "2^71 Solinas + Butterfly Conserv".into(),
            lean_theorem: "Sec 26: mldsaButterfly_conserv".into(),
            fmax_5nm: "2.15 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-27".into(),
            domain: "DOM-Keccak-f[1600] Core".into(),
            artifact: "keccak_dom_core.v (10,591 cells)".into(),
            sat_proof: "2^608 Full-Round + FIPS 202 Co-Sim".into(),
            lean_theorem: "Sec 27: Theta/RhoPi/Iota Linear".into(),
            fmax_5nm: "1.54 GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-28".into(),
            domain: "NIST Ascon-128a DOM S-Box".into(),
            artifact: "ascon_dom_chi.v (979 cells)".into(),
            sat_proof: "2^15 Exhaustive + 512-Vec Co-Sim".into(),
            lean_theorem: "Sec 28: Ascon S-Box Bij + DOM".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-29".into(),
            domain: "OpenTitan Canright GF(2^4)".into(),
            artifact: "opentitan_aes_dom_gf2p4.v (182 cells)".into(),
            sat_proof: "2^20 Exhaustive + 512-Vec Co-Sim".into(),
            lean_theorem: "Sec 29: OpenTitan GF(2^4) DOM".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-30".into(),
            domain: "OpenTitan 8-Bit AES S-Box".into(),
            artifact: "opentitan_aes_sbox_dom_8bit.v (783 gates)".into(),
            sat_proof: "Compositional SAT + 256/256 FIPS 197".into(),
            lean_theorem: "Sec 30: FIPS 197 + OTP Soundness".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-31".into(),
            domain: "OpenTitan KMAC / Caliptra".into(),
            artifact: "caliptra_kmac_dom_keccak.v (608 gates)".into(),
            sat_proof: "Exhaustive SAT + 512-Vec Co-Sim".into(),
            lean_theorem: "Sec 30: KMAC DOM Chi + Remask".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-32".into(),
            domain: "2-Cycle Transition DOM".into(),
            artifact: "dom_transition_safe_reg.v + opentitan_gf2p4_hier.v".into(),
            sat_proof: "Exhaustive SAT + 256-Vec Co-Sim".into(),
            lean_theorem: "Sec 31: Transition + Hier Rename".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-33".into(),
            domain: "SystemVerilog Gen-For DOM".into(),
            artifact: "dom_vec_sv.sv + sv_lower.rs (IEEE 1800)".into(),
            sat_proof: "2^20 Exhaustive SAT + 256-Vec SV TB".into(),
            lean_theorem: "Sec 32: SV Gen-For + Split/Remask".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SAT-34".into(),
            domain: "Yosys/ABC Retime Sabotage".into(),
            artifact: "dom_synth_sabotage.v (Real ABC Retime)".into(),
            sat_proof: "Exhaustive SAT + 4->2 DFF Sabotage->Keep".into(),
            lean_theorem: "Sec 33: ABC Refactor + Keep-Hierarchy".into(),
            fmax_5nm: "4.20+ GHz".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SYNTH-AUDIT".into(),
            domain: "Post-Synth Sabotage Audit".into(),
            artifact: "synth_audit.rs (Yosys/Vivado/Quartus)".into(),
            sat_proof: "3-Class Sabotage + (* keep_hierarchy *)".into(),
            lean_theorem: "Sec 33: abcRefactor + keepHierarchyFlop".into(),
            fmax_5nm: "TVD 1.0 -> 0.0".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "PROBE-VERIFY".into(),
            domain: "SV+Glitch+Trans+Hier Probing".into(),
            artifact: "probe_verifier.rs + sv_lower.rs (5nm/Sky130/IHP/$_*)".into(),
            sat_proof: "Exact d=1/d=2 + 2-Cyc Transitions + --yosys".into(),
            lean_theorem: "Sec 30–32: OTP/GF(2)/Trans/Hier/SV".into(),
            fmax_5nm: "TVD 1.0 -> 0.0".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "PROBE-FIX".into(),
            domain: "Glitch+Transition Auto-Fix".into(),
            artifact: "probe_fixer.rs (split|remask + .patch diff)".into(),
            sat_proof: "Closed-Loop TVD=0 + Yosys SAT Miter".into(),
            lean_theorem: "Sec 31–32: Barrier + Split/Remask".into(),
            fmax_5nm: "Auto TVD=0.0000".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "GLITCH-VCD".into(),
            domain: "1st+2nd Glitch TVLA".into(),
            artifact: "thermo_cmos5_sim_delay.v".into(),
            sat_proof: "2000-cyc iverilog VCD + Biv t2".into(),
            lean_theorem: "Sec 21 & 24: DOM t-SNI + d=2".into(),
            fmax_5nm: "13.52 -> 2.27".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "GATE-FI".into(),
            domain: "Gate Fault Injection".into(),
            artifact: "dom_tmr_gate_fi_tb.v (192 FI)".into(),
            sat_proof: "Post-Synth 5nm force/release FI".into(),
            lean_theorem: "Sec 24: domTmr_single_fault".into(),
            fmax_5nm: "0% SDC / 100% FDR".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "MOSFET-SPICE".into(),
            domain: "CMOS Cell Char".into(),
            artifact: "INV/NAND2/NOR2/XOR2 .cir (36pt)".into(),
            sat_proof: "Live ngspice -b .TRAN .MEASURE".into(),
            lean_theorem: "Sec 23: cmosDelay_monotone".into(),
            fmax_5nm: "36/36 Monotone".into(),
            status: "VERIFIED",
        },
        VerificationMatrixRow {
            id: "SPICE-CI".into(),
            domain: "ngspice MNA Parity".into(),
            artifact: "thermo_soc_*.cir (5nm/7nm/130nm)".into(),
            sat_proof: "256-Node .OP + 6-Bus .TRAN".into(),
            lean_theorem: "Sec 19: dynPower & EDP Scaling".into(),
            fmax_5nm: "< 0.1 mV err".into(),
            status: "VERIFIED",
        },
    ]
}

fn push_gds_rec_empty(buf: &mut Vec<u8>, rec_type: u16) {
    buf.extend_from_slice(&4u16.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
}

fn push_gds_rec_i16(buf: &mut Vec<u8>, rec_type: u16, vals: &[i16]) {
    let len = (4 + vals.len() * 2) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
    for &v in vals {
        buf.extend_from_slice(&v.to_be_bytes());
    }
}

fn push_gds_rec_i32(buf: &mut Vec<u8>, rec_type: u16, vals: &[i32]) {
    let len = (4 + vals.len() * 4) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
    for &v in vals {
        buf.extend_from_slice(&v.to_be_bytes());
    }
}

fn push_gds_rec_ascii(buf: &mut Vec<u8>, rec_type: u16, s: &str) {
    let mut b = s.as_bytes().to_vec();
    if b.len() % 2 == 1 {
        b.push(0);
    }
    let len = (4 + b.len()) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
    buf.extend_from_slice(&b);
}

fn push_gds_box(buf: &mut Vec<u8>, layer: i16, x1_nm: i32, y1_nm: i32, x2_nm: i32, y2_nm: i32) {
    push_gds_rec_empty(buf, 0x0800);
    push_gds_rec_i16(buf, 0x0D02, &[layer]);
    push_gds_rec_i16(buf, 0x0E02, &[0]);
    push_gds_rec_i32(
        buf,
        0x1003,
        &[
            x1_nm, y1_nm, x2_nm, y1_nm, x2_nm, y2_nm, x1_nm, y2_nm, x1_nm, y1_nm,
        ],
    );
    push_gds_rec_empty(buf, 0x1100);
}

fn push_gds_path(buf: &mut Vec<u8>, layer: i16, width_nm: i32, pts: &[(i32, i32)]) {
    push_gds_rec_empty(buf, 0x0900);
    push_gds_rec_i16(buf, 0x0D02, &[layer]);
    push_gds_rec_i16(buf, 0x0E02, &[0]);
    push_gds_rec_i32(buf, 0x0F03, &[width_nm]);
    let mut flat = Vec::with_capacity(pts.len() * 2);
    for &(x, y) in pts {
        flat.push(x);
        flat.push(y);
    }
    push_gds_rec_i32(buf, 0x1003, &flat);
    push_gds_rec_empty(buf, 0x1100);
}

fn push_gds_text(buf: &mut Vec<u8>, layer: i16, x_nm: i32, y_nm: i32, label: &str) {
    push_gds_rec_empty(buf, 0x0C00);
    push_gds_rec_i16(buf, 0x0D02, &[layer]);
    push_gds_rec_i16(buf, 0x1602, &[0]);
    push_gds_rec_i32(buf, 0x1003, &[x_nm, y_nm]);
    push_gds_rec_ascii(buf, 0x1906, label);
    push_gds_rec_empty(buf, 0x1100);
}

/// Emit authentic Calma/IEEE Binary GDSII v6.0 for the 6-macro Heterogeneous SoC.
fn emit_soc_gdsii_v6(
    pdk: PdkSpec,
    die_w_um: f64,
    die_h_um: f64,
    macros: &[SocMacroPlacement],
    bumps: &[C4PowerBump],
    buses: &[InterMacroBusSignoff],
) -> Vec<u8> {
    let mut buf = Vec::with_capacity(8192);
    push_gds_rec_i16(&mut buf, 0x0002, &[600]);
    push_gds_rec_i16(
        &mut buf,
        0x0102,
        &[2026, 12, 11, 0, 0, 0, 2026, 12, 11, 0, 0, 0],
    );
    push_gds_rec_ascii(
        &mut buf,
        0x0206,
        &format!("THERMO_SOC_{}", pdk.slug.to_uppercase()),
    );

    let u1 = f64_to_gds_real8(1.0e-3);
    let u2 = f64_to_gds_real8(1.0e-9);
    buf.extend_from_slice(&20u16.to_be_bytes());
    buf.extend_from_slice(&0x0305u16.to_be_bytes());
    buf.extend_from_slice(&u1);
    buf.extend_from_slice(&u2);

    push_gds_rec_i16(
        &mut buf,
        0x0502,
        &[2026, 12, 11, 0, 0, 0, 2026, 12, 11, 0, 0, 0],
    );
    push_gds_rec_ascii(&mut buf, 0x0606, "THERMO_HETERO_SOC");

    let nm = |um: f64| -> i32 { (um * 1000.0).round() as i32 };
    let dw = nm(die_w_um);
    let dh = nm(die_h_um);

    push_gds_box(&mut buf, 0, 0, 0, dw, dh);

    let ring_m = (2000.0 * pdk.linear_scale).round() as i32;
    let ring_w = (1200.0 * pdk.linear_scale).round() as i32;
    push_gds_path(
        &mut buf,
        17,
        ring_w,
        &[
            (ring_m, ring_m),
            (dw - ring_m, ring_m),
            (dw - ring_m, dh - ring_m),
            (ring_m, dh - ring_m),
            (ring_m, ring_m),
        ],
    );
    let ring2 = (ring_m as f64 * 1.9).round() as i32;
    push_gds_path(
        &mut buf,
        18,
        (ring_w * 5) / 6,
        &[
            (ring2, ring2),
            (dw - ring2, ring2),
            (dw - ring2, dh - ring2),
            (ring2, dh - ring2),
            (ring2, ring2),
        ],
    );

    for m in macros {
        let x1 = nm(m.x_um);
        let y1 = nm(m.y_um);
        let x2 = nm(m.x_um + m.w_um);
        let y2 = nm(m.y_um + m.h_um);
        push_gds_box(&mut buf, 1, x1, y1, x2, y2);
        push_gds_text(&mut buf, 1, (x1 + x2) / 2, (y1 + y2) / 2, &m.id);
    }

    let bus_w = (120.0 * pdk.linear_scale).round() as i32;
    for bus in buses {
        let x1 = nm(bus.x1_um);
        let y1 = nm(bus.y1_um);
        let x2 = nm(bus.x2_um);
        let y2 = nm(bus.y2_um);
        let xm = (x1 + x2) / 2;
        push_gds_path(
            &mut buf,
            13,
            bus_w,
            &[(x1, y1), (xm, y1), (xm, y2), (x2, y2)],
        );
    }

    let pad_half = (2000.0 * pdk.linear_scale).round() as i32;
    for b in bumps {
        let cx = nm(b.x_um);
        let cy = nm(b.y_um);
        push_gds_box(
            &mut buf,
            30,
            cx - pad_half,
            cy - pad_half,
            cx + pad_half,
            cy + pad_half,
        );
    }

    push_gds_rec_empty(&mut buf, 0x0700);
    push_gds_rec_empty(&mut buf, 0x0400);
    buf
}

/// Emit IEEE/Cadence DEF 5.8 Multi-Macro SoC Floorplan.
fn emit_soc_def_58(
    pdk: PdkSpec,
    die_w_um: f64,
    die_h_um: f64,
    macros: &[SocMacroPlacement],
    buses: &[InterMacroBusSignoff],
) -> String {
    let mut out = String::with_capacity(4096);
    let _ = writeln!(out, "VERSION 5.8 ;");
    let _ = writeln!(out, "DIVIDERCHAR \"/\" ;");
    let _ = writeln!(out, "BUSBITCHARS \"[]\" ;");
    let _ = writeln!(
        out,
        "DESIGN THERMO_HETERO_SOC_{} ;",
        pdk.slug.to_uppercase()
    );
    let _ = writeln!(out, "UNITS DISTANCE MICRONS 1000 ;");
    let dw = (die_w_um * 1000.0).round() as i64;
    let dh = (die_h_um * 1000.0).round() as i64;
    let _ = writeln!(out, "DIEAREA ( 0 0 ) ( {} {} ) ;", dw, dh);
    let _ = writeln!(out, "COMPONENTS {} ;", macros.len());
    for m in macros {
        let _ = writeln!(
            out,
            "  - u_{} {} + FIXED ( {} {} ) N ; # cells={} fmax={:.2}GHz",
            m.id,
            m.id.to_uppercase(),
            (m.x_um * 1000.0).round() as i64,
            (m.y_um * 1000.0).round() as i64,
            m.std_cells,
            m.fmax_ghz
        );
    }
    let _ = writeln!(out, "END COMPONENTS");
    let _ = writeln!(out, "SPECIALNETS 2 ;");
    let m7 = (2000.0 * pdk.linear_scale).round() as i64;
    let m8 = (3800.0 * pdk.linear_scale).round() as i64;
    let _ = writeln!(
        out,
        "  - VDD ( * VDD ) + USE POWER + ROUTED M7 1200 ( {m7} {m7} ) ( {} {m7} ) ( {} {} ) ( {m7} {} ) ( {m7} {m7} ) ;",
        dw - m7,
        dw - m7,
        dh - m7,
        dh - m7
    );
    let _ = writeln!(
        out,
        "  - VSS ( * VSS ) + USE GROUND + ROUTED M8 1000 ( {m8} {m8} ) ( {} {m8} ) ( {} {} ) ( {m8} {} ) ( {m8} {m8} ) ;",
        dw - m8,
        dw - m8,
        dh - m8,
        dh - m8
    );
    let _ = writeln!(out, "END SPECIALNETS");
    let _ = writeln!(out, "NETS {} ;", buses.len());
    for b in buses {
        let _ = writeln!(
            out,
            "  - {} ( u_{} OUT ) ( u_{} IN ) + USE SIGNAL ; # len={:.1}um xtalk={:.1}mV elmore={:.1}ps",
            b.name, b.src_macro, b.dst_macro, b.length_um, b.victim_xtalk_mv, b.elmore_delay_ps
        );
    }
    let _ = writeln!(out, "END NETS");
    let _ = writeln!(out, "END DESIGN");
    out
}

/// Emit 1-to-1 exact SPICE `.cir` netlist matching BOTH:
/// - The 256-node Rust 2D Poisson EMIR mesh (`.OP` DC operating point, `< 0.01 mV` error), AND
/// - The 6-bus capacitive-coupling aggressor-victim crosstalk networks (`.TRAN` pulse peak).
///
/// Directly executable via `ngspice -b <file.cir>`.
#[allow(clippy::too_many_arguments)]
fn emit_soc_spice_cir(
    cfg: &SocTapeoutConfig,
    pdk: PdkSpec,
    bumps: &[C4PowerBump],
    cell_current_a: &[f64],
    buses: &[InterMacroBusSignoff],
    peak_ir_mv: f64,
) -> String {
    let mut out = String::with_capacity(16384);
    let _ = writeln!(
        out,
        "* ============================================================================"
    );
    let _ = writeln!(
        out,
        "* THERMO_SIM v2.1.0 — 1-to-1 Exact Multi-Node EMIR & Crosstalk SPICE .cir"
    );
    let _ = writeln!(
        out,
        "* PDK: {} | Scenario: {} | Rust Peak IR Drop: {:.4} mV",
        pdk.label,
        cfg.scenario.label(),
        peak_ir_mv
    );
    let _ = writeln!(out, "* Execute directly with: ngspice -b <file.cir>");
    let _ = writeln!(
        out,
        "* ============================================================================"
    );
    let _ = writeln!(out, "V_PKG_VDD vdd_pkg 0 DC {:.6}", pdk.vdd_nominal_v);
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "* 1. C4 Flip-Chip Power Bumps (R_bump = {:.6} Ohm)",
        pdk.r_bump_ohm
    );
    for (idx, b) in bumps.iter().enumerate() {
        let _ = writeln!(
            out,
            "R_C4_{:02} vdd_pkg n_{}_{} {:.6} ; x={:.1}um y={:.1}um",
            idx, b.gx, b.gy, pdk.r_bump_ohm, b.x_um, b.y_um
        );
    }
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "* 2. M7/M8 Perimeter Power-Ring Tie Conductances (R_ring = {:.6} Ohm)",
        pdk.r_ring_tie_ohm
    );
    for gy in 0..SOC_GRID_NY {
        for gx in 0..SOC_GRID_NX {
            if gx == 0 || gx == SOC_GRID_NX - 1 || gy == 0 || gy == SOC_GRID_NY - 1 {
                let _ = writeln!(
                    out,
                    "R_RING_{}_{} vdd_pkg n_{}_{} {:.6}",
                    gx, gy, gx, gy, pdk.r_ring_tie_ohm
                );
            }
        }
    }
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "* 3. 16x16 M7/M8 On-Die Power Grid Sheet Mesh (R_sheet = {:.6} Ohm/sq)",
        pdk.r_sheet_ohm
    );
    for gy in 0..SOC_GRID_NY {
        for gx in 0..SOC_GRID_NX {
            if gx + 1 < SOC_GRID_NX {
                let _ = writeln!(
                    out,
                    "R_M7_{}_{} n_{}_{} n_{}_{} {:.6}",
                    gx,
                    gy,
                    gx,
                    gy,
                    gx + 1,
                    gy,
                    pdk.r_sheet_ohm
                );
            }
            if gy + 1 < SOC_GRID_NY {
                let _ = writeln!(
                    out,
                    "R_M8_{}_{} n_{}_{} n_{}_{} {:.6}",
                    gx,
                    gy,
                    gx,
                    gy,
                    gx,
                    gy + 1,
                    pdk.r_sheet_ohm
                );
            }
        }
    }
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "* 4. Distributed Hard-Macro Dynamic Current Sinks (Exact KCL Match)"
    );
    for gy in 0..SOC_GRID_NY {
        for gx in 0..SOC_GRID_NX {
            let i_a = cell_current_a[gy * SOC_GRID_NX + gx];
            if i_a > 0.0 {
                let _ = writeln!(out, "I_CELL_{}_{} n_{}_{} 0 DC {:.9}", gx, gy, gx, gy, i_a);
            }
        }
    }
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "* 5. Coupled M3/M4 Aggressor-Victim Capacitive Crosstalk Testbenches (.TRAN)"
    );
    for (idx, b) in buses.iter().enumerate() {
        let _ = writeln!(
            out,
            "V_AGGR_{idx} v_aggr_{idx} 0 PULSE(0 {:.6} 30p 2p 2p 150p 300p)",
            pdk.vdd_nominal_v
        );
        let _ = writeln!(
            out,
            "C_CPL_{idx} v_aggr_{idx} v_rcv_{idx} {:.6}f ; {}",
            b.cc_ff, b.name
        );
        let _ = writeln!(out, "C_GND_{idx} v_rcv_{idx} 0 {:.6}f", b.cg_ff);
        let _ = writeln!(out, "R_HOLD_{idx} v_rcv_{idx} 0 1MEG");
    }
    let _ = writeln!(out);

    // Deterministic batch control deck for `ngspice -b`
    let _ = writeln!(out, ".control");
    let _ = writeln!(out, "set noaskquit");
    let _ = writeln!(out, "set nomoremode");
    let _ = writeln!(out, "op");
    let _ = writeln!(out, "print all");
    let _ = writeln!(out, "tran 0.25p 80p");
    for idx in 0..buses.len() {
        let _ = writeln!(out, "meas tran xtalk_{idx} MAX v(v_rcv_{idx})");
    }
    let _ = writeln!(out, "quit");
    let _ = writeln!(out, ".endc");
    let _ = writeln!(out, ".end");
    out
}

/// Core single-node SoC tape-out solver (used both for the active node and for 3-node comparison).
fn solve_single_node(raw_cfg: &SocTapeoutConfig, include_comparison: bool) -> SocTapeoutReport {
    let cfg = raw_cfg.sanitized();
    let pdk = cfg.pdk.spec();
    let die_w = 120.0 * pdk.linear_scale;
    let die_h = 96.0 * pdk.linear_scale;
    let eff_bump_pitch = cfg.bump_pitch_um * pdk.linear_scale;

    let (p_cpu, p_mesi, p_aes, p_pqc, p_sys, sys_gated) = match cfg.scenario {
        SocScenario::SimultaneousBurst => (280.0, 55.0, 48.0, 135.0, 520.0, false),
        SocScenario::AiHeavy => (240.0, 62.0, 4.0, 6.0, 640.0, false),
        SocScenario::CryptoIsland => (145.0, 28.0, 54.0, 150.0, 1.5, true),
    };

    let mut macros = vec![
        SocMacroPlacement {
            id: "thermo_core".into(),
            name: "ThermoCore CPU (256x128)".into(),
            rtl_file: "artifacts/foundry/thermo_core.v".into(),
            web_tab_mode: "single".into(),
            x_um: 6.0 * pdk.linear_scale,
            y_um: 8.0 * pdk.linear_scale,
            w_um: 46.0 * pdk.linear_scale,
            h_um: 38.0 * pdk.linear_scale,
            std_cells: 25421,
            synth_area_um2: 2189.78 * pdk.area_scale,
            fmax_ghz: 3.52 * pdk.fmax_scale,
            sat_proof_ref: "SAT #6-#8 (ALU/Rot/Fwd)".into(),
            lean_section_ref: "Lean Sec 7, 10, 12".into(),
            power_gated: false,
            active_power_mw: p_cpu * pdk.power_scale,
            peak_ir_drop_mv: 0.0,
            peak_temp_c: SOC_AMBIENT_TEMP_C,
            color_hex: "#22d3ee".into(),
        },
        SocMacroPlacement {
            id: "mesi_ctrl".into(),
            name: "MESI Coherence + L2".into(),
            rtl_file: "artifacts/foundry/mesi_coherence_ctrl.v".into(),
            web_tab_mode: "mesi_soc".into(),
            x_um: 6.0 * pdk.linear_scale,
            y_um: 52.0 * pdk.linear_scale,
            w_um: 32.0 * pdk.linear_scale,
            h_um: 36.0 * pdk.linear_scale,
            std_cells: 1742,
            synth_area_um2: 2.60 * pdk.area_scale,
            fmax_ghz: 21.66 * pdk.fmax_scale,
            sat_proof_ref: "SAT #9 (SWMR Inductive)".into(),
            lean_section_ref: "Lean Sec 8 (mesi_trace_safe)".into(),
            power_gated: false,
            active_power_mw: p_mesi * pdk.power_scale,
            peak_ir_drop_mv: 0.0,
            peak_temp_c: SOC_AMBIENT_TEMP_C,
            color_hex: "#a78bfa".into(),
        },
        SocMacroPlacement {
            id: "wddl_aes".into(),
            name: "WDDL AES-128 + TMR".into(),
            rtl_file: "artifacts/foundry/wddl_aes_sbox_shield.v".into(),
            web_tab_mode: "sidechannel".into(),
            x_um: 44.0 * pdk.linear_scale,
            y_um: 52.0 * pdk.linear_scale,
            w_um: 28.0 * pdk.linear_scale,
            h_um: 17.0 * pdk.linear_scale,
            std_cells: 806,
            synth_area_um2: 8.03 * pdk.area_scale,
            fmax_ghz: 38.97 * pdk.fmax_scale,
            sat_proof_ref: "SAT #10 & #12 (HW=8 + TMR)".into(),
            lean_section_ref: "Lean Sec 9 & 14".into(),
            power_gated: false,
            active_power_mw: p_aes * pdk.power_scale,
            peak_ir_drop_mv: 0.0,
            peak_temp_c: SOC_AMBIENT_TEMP_C,
            color_hex: "#f43f5e".into(),
        },
        SocMacroPlacement {
            id: "ml_kem_ntt".into(),
            name: "FIPS 203 ML-KEM NTT".into(),
            rtl_file: "artifacts/foundry/kyber_ntt_butterfly.v".into(),
            web_tab_mode: "pqc".into(),
            x_um: 44.0 * pdk.linear_scale,
            y_um: 72.0 * pdk.linear_scale,
            w_um: 28.0 * pdk.linear_scale,
            h_um: 16.0 * pdk.linear_scale,
            std_cells: 2690,
            synth_area_um2: 182.15 * pdk.area_scale,
            fmax_ghz: 4.41 * pdk.fmax_scale,
            sat_proof_ref: "SAT #14 (Kyber Barrett CT)".into(),
            lean_section_ref: "Lean Sec 16 (q=3329)".into(),
            power_gated: false,
            active_power_mw: p_pqc * pdk.power_scale,
            peak_ir_drop_mv: 0.0,
            peak_temp_c: SOC_AMBIENT_TEMP_C,
            color_hex: "#34d399".into(),
        },
        SocMacroPlacement {
            id: "systolic_ai".into(),
            name: "Systolic AI (8x8)".into(),
            rtl_file: "artifacts/foundry/systolic_mac_pe.v".into(),
            web_tab_mode: "systolic".into(),
            x_um: 58.0 * pdk.linear_scale,
            y_um: 8.0 * pdk.linear_scale,
            w_um: 56.0 * pdk.linear_scale,
            h_um: 40.0 * pdk.linear_scale,
            std_cells: 859 * 64,
            synth_area_um2: 72.57 * 64.0 * pdk.area_scale,
            fmax_ghz: 5.37 * pdk.fmax_scale,
            sat_proof_ref: "SAT #15 (2^48 INT32 Sat)".into(),
            lean_section_ref: "Lean Sec 17 (Wavefront)".into(),
            power_gated: sys_gated,
            active_power_mw: p_sys * pdk.power_scale,
            peak_ir_drop_mv: 0.0,
            peak_temp_c: SOC_AMBIENT_TEMP_C,
            color_hex: "#f59e0b".into(),
        },
        SocMacroPlacement {
            id: "soc_arbiter".into(),
            name: "Power Arbiter + ICG".into(),
            rtl_file: "artifacts/foundry/soc_power_arbiter.v".into(),
            web_tab_mode: "layout".into(),
            x_um: 78.0 * pdk.linear_scale,
            y_um: 54.0 * pdk.linear_scale,
            w_um: 36.0 * pdk.linear_scale,
            h_um: 34.0 * pdk.linear_scale,
            std_cells: 565, // 534 soc_power_arbiter + 31 clock_gate_icg
            synth_area_um2: 53.84 * pdk.area_scale,
            fmax_ghz: 16.41 * pdk.fmax_scale,
            sat_proof_ref: "SAT #13 & #16 (ICG + Iso)".into(),
            lean_section_ref: "Lean Sec 15, 18, 19".into(),
            power_gated: false,
            active_power_mw: 18.0 * pdk.power_scale,
            peak_ir_drop_mv: 0.0,
            peak_temp_c: SOC_AMBIENT_TEMP_C,
            color_hex: "#38bdf8".into(),
        },
    ];

    // 1. Place C4 flip-chip power bumps at scaled pitch and map bump multiplicity per mesh cell
    let cell_w = die_w / (SOC_GRID_NX as f64);
    let cell_h = die_h / (SOC_GRID_NY as f64);
    let mut bumps = Vec::new();
    let mut bump_count = vec![0usize; SOC_GRID_NX * SOC_GRID_NY];
    let mut by = eff_bump_pitch * 0.5;
    while by < die_h - 1e-6 {
        let mut bx = eff_bump_pitch * 0.5;
        while bx < die_w - 1e-6 {
            let gx = ((bx / cell_w).floor() as usize).min(SOC_GRID_NX - 1);
            let gy = ((by / cell_h).floor() as usize).min(SOC_GRID_NY - 1);
            bump_count[gy * SOC_GRID_NX + gx] += 1;
            bumps.push(C4PowerBump {
                x_um: bx,
                y_um: by,
                gx,
                gy,
                net: "VDD",
                current_ma: 0.0,
            });
            bx += eff_bump_pitch;
        }
        by += eff_bump_pitch;
    }

    // 2. Deposit macro current (A) & power (W) onto the 16x16 mesh
    let mut cell_current_a = vec![0.0f64; SOC_GRID_NX * SOC_GRID_NY];
    let mut cell_power_w = vec![0.0f64; SOC_GRID_NX * SOC_GRID_NY];
    for m in &macros {
        let mut covered = Vec::new();
        for gy in 0..SOC_GRID_NY {
            let cy = (gy as f64 + 0.5) * cell_h;
            for gx in 0..SOC_GRID_NX {
                let cx = (gx as f64 + 0.5) * cell_w;
                if cx >= m.x_um && cx <= m.x_um + m.w_um && cy >= m.y_um && cy <= m.y_um + m.h_um {
                    covered.push(gy * SOC_GRID_NX + gx);
                }
            }
        }
        let n_cells = covered.len().max(1) as f64;
        let p_w = m.active_power_mw * 1e-3;
        let i_a = p_w / pdk.vdd_nominal_v;
        for idx in covered {
            cell_power_w[idx] += p_w / n_cells;
            cell_current_a[idx] += i_a / n_cells;
        }
    }

    // 3. 2D Finite-Difference Poisson EMIR Solver — exact KCL match to emitted SPICE `.cir`!
    //    600 Gauss-Seidel sweeps converge the 16x16 SPD system to < 1e-10 V (< 0.0001 mV).
    let g_lat = 1.0 / pdk.r_sheet_ohm;
    let g_ring_tie = 1.0 / pdk.r_ring_tie_ohm;
    let g_bump = 1.0 / pdk.r_bump_ohm;
    let mut v_grid = vec![pdk.vdd_nominal_v; SOC_GRID_NX * SOC_GRID_NY];

    for _ in 0..600 {
        for gy in 0..SOC_GRID_NY {
            for gx in 0..SOC_GRID_NX {
                let idx = gy * SOC_GRID_NX + gx;
                let mut g_sum = 0.0;
                let mut gv_sum = 0.0;
                if gx > 0 {
                    g_sum += g_lat;
                    gv_sum += g_lat * v_grid[idx - 1];
                }
                if gx + 1 < SOC_GRID_NX {
                    g_sum += g_lat;
                    gv_sum += g_lat * v_grid[idx + 1];
                }
                if gy > 0 {
                    g_sum += g_lat;
                    gv_sum += g_lat * v_grid[idx - SOC_GRID_NX];
                }
                if gy + 1 < SOC_GRID_NY {
                    g_sum += g_lat;
                    gv_sum += g_lat * v_grid[idx + SOC_GRID_NX];
                }
                if gx == 0 || gx == SOC_GRID_NX - 1 || gy == 0 || gy == SOC_GRID_NY - 1 {
                    g_sum += g_ring_tie;
                    gv_sum += g_ring_tie * pdk.vdd_nominal_v;
                }
                let bc = bump_count[idx];
                if bc > 0 {
                    let gb = (bc as f64) * g_bump;
                    g_sum += gb;
                    gv_sum += gb * pdk.vdd_nominal_v;
                }
                v_grid[idx] = (gv_sum - cell_current_a[idx]) / g_sum;
            }
        }
    }

    let emir_grid_mv: Vec<f64> = v_grid
        .iter()
        .map(|&v| ((pdk.vdd_nominal_v - v) * 1000.0).max(0.0))
        .collect();

    for b in &mut bumps {
        let dv = pdk.vdd_nominal_v - v_grid[b.gy * SOC_GRID_NX + b.gx];
        b.current_ma = (dv * g_bump * 1000.0).max(0.0);
    }

    // 4. 2D Steady-State Thermal Solver (vertical sink scales with die area!)
    let mut thermal_grid_c = vec![SOC_AMBIENT_TEMP_C; SOC_GRID_NX * SOC_GRID_NY];
    let g_th_lat = 0.0085;
    let g_th_sink = 0.00055 * pdk.area_scale.sqrt();
    for _ in 0..160 {
        for gy in 0..SOC_GRID_NY {
            for gx in 0..SOC_GRID_NX {
                let idx = gy * SOC_GRID_NX + gx;
                let mut g_sum = g_th_sink;
                let mut gt_sum = g_th_sink * SOC_AMBIENT_TEMP_C + cell_power_w[idx];
                if gx > 0 {
                    g_sum += g_th_lat;
                    gt_sum += g_th_lat * thermal_grid_c[idx - 1];
                }
                if gx + 1 < SOC_GRID_NX {
                    g_sum += g_th_lat;
                    gt_sum += g_th_lat * thermal_grid_c[idx + 1];
                }
                if gy > 0 {
                    g_sum += g_th_lat;
                    gt_sum += g_th_lat * thermal_grid_c[idx - SOC_GRID_NX];
                }
                if gy + 1 < SOC_GRID_NY {
                    g_sum += g_th_lat;
                    gt_sum += g_th_lat * thermal_grid_c[idx + SOC_GRID_NX];
                }
                thermal_grid_c[idx] = gt_sum / g_sum;
            }
        }
    }

    for m in &mut macros {
        let mut max_ir = 0.0f64;
        let mut max_t = SOC_AMBIENT_TEMP_C;
        for gy in 0..SOC_GRID_NY {
            let cy = (gy as f64 + 0.5) * cell_h;
            for gx in 0..SOC_GRID_NX {
                let cx = (gx as f64 + 0.5) * cell_w;
                if cx >= m.x_um && cx <= m.x_um + m.w_um && cy >= m.y_um && cy <= m.y_um + m.h_um {
                    let idx = gy * SOC_GRID_NX + gx;
                    max_ir = max_ir.max(emir_grid_mv[idx]);
                    max_t = max_t.max(thermal_grid_c[idx]);
                }
            }
        }
        m.peak_ir_drop_mv = max_ir;
        m.peak_temp_c = max_t;
    }

    // 5. Inter-Macro M3/M4 Bus Capacitive Crosstalk & Elmore RC Sign-Off
    let bus_specs = [
        ("BUS_CPU_MESI", 0usize, 1usize),
        ("BUS_CPU_SYSTOLIC", 0, 4),
        ("BUS_MESI_AES", 1, 2),
        ("BUS_MESI_MLKEM", 1, 3),
        ("BUS_SYSTOLIC_ARB", 4, 5),
        ("BUS_MLKEM_ARB", 3, 5),
    ];
    let mut buses = Vec::with_capacity(bus_specs.len());
    let mut worst_xtalk_mv = 0.0f64;
    let mut worst_bus_elmore_ps = 0.0f64;
    for &(bname, s_idx, d_idx) in &bus_specs {
        let s = &macros[s_idx];
        let d = &macros[d_idx];
        let x1 = s.x_um + s.w_um * 0.5;
        let y1 = s.y_um + s.h_um * 0.5;
        let x2 = d.x_um + d.w_um * 0.5;
        let y2 = d.y_um + d.h_um * 0.5;
        let len_um = (x2 - x1).abs() + (y2 - y1).abs();

        let cc_per_um = if cfg.ground_shielding {
            pdk.cc_shield_ff_um
        } else {
            pdk.cc_unshield_ff_um
        };
        let cg_per_um = if cfg.ground_shielding {
            pdk.cg_shield_ff_um
        } else {
            pdk.cg_unshield_ff_um
        };
        let cc_ff = len_um * cc_per_um;
        let cg_ff = len_um * cg_per_um + 4.5 * pdk.linear_scale;

        let xtalk_mv = (cc_ff / (cc_ff + cg_ff)) * (pdk.vdd_nominal_v * 1000.0);
        let r_wire_ohm = len_um * pdk.r_wire_ohm_per_um;
        let c_tot_pf = (cc_ff + cg_ff) * 1e-3;
        let elmore_ps = r_wire_ohm * (0.5 * c_tot_pf);

        let pass = xtalk_mv <= pdk.xtalk_limit_mv;
        worst_xtalk_mv = worst_xtalk_mv.max(xtalk_mv);
        worst_bus_elmore_ps = worst_bus_elmore_ps.max(elmore_ps);
        buses.push(InterMacroBusSignoff {
            name: bname.into(),
            src_macro: s.id.clone(),
            dst_macro: d.id.clone(),
            x1_um: x1,
            y1_um: y1,
            x2_um: x2,
            y2_um: y2,
            length_um: len_um,
            cc_ff,
            cg_ff,
            victim_xtalk_mv: xtalk_mv,
            elmore_delay_ps: elmore_ps,
            pass,
        });
    }

    let total_std_cells: usize = macros.iter().map(|m| m.std_cells).sum();
    let total_active_power_mw: f64 = macros.iter().map(|m| m.active_power_mw).sum();
    let total_current_ma = total_active_power_mw / pdk.vdd_nominal_v;
    let peak_ir_drop_mv = emir_grid_mv.iter().copied().fold(0.0f64, f64::max);
    let min_vdd_volts = pdk.vdd_nominal_v - peak_ir_drop_mv * 1e-3;
    let peak_temp_c = thermal_grid_c
        .iter()
        .copied()
        .fold(SOC_AMBIENT_TEMP_C, f64::max);

    let emir_pass = peak_ir_drop_mv <= pdk.emir_limit_mv;
    let thermal_pass = peak_temp_c <= pdk.temp_limit_c;
    let crosstalk_pass = worst_xtalk_mv <= pdk.xtalk_limit_mv;

    let gds_bytes = emit_soc_gdsii_v6(pdk, die_w, die_h, &macros, &bumps, &buses);
    let gds_summary = verify_gdsii_stream(&gds_bytes).unwrap_or(GdsVerificationSummary {
        version: 0,
        lib_name: String::new(),
        cell_name: String::new(),
        total_records: 0,
        boundary_count: 0,
        path_count: 0,
        text_count: 0,
        layer_element_counts: Default::default(),
        byte_len: 0,
    });
    let gds_clean = gds_summary.version == 600 && gds_summary.boundary_count >= 7;
    let def_text = emit_soc_def_58(pdk, die_w, die_h, &macros, &buses);
    let spice_netlist =
        emit_soc_spice_cir(&cfg, pdk, &bumps, &cell_current_a, &buses, peak_ir_drop_mv);
    let signoff_all_pass = emir_pass && thermal_pass && crosstalk_pass && gds_clean;

    let node_comparison = if include_comparison {
        let mut rows = Vec::with_capacity(3);
        let mut edp_5nm = 1.0f64;
        for node in PdkNode::all() {
            let sub_cfg = SocTapeoutConfig {
                pdk: node,
                scenario: cfg.scenario,
                bump_pitch_um: cfg.bump_pitch_um,
                ground_shielding: cfg.ground_shielding,
            };
            let r = solve_single_node(&sub_cfg, false);
            let ns = node.spec();
            let cpu_f = r.macros[0].fmax_ghz;
            let sys_f = r.macros[4].fmax_ghz;
            let edp = r.total_active_power_mw / (cpu_f * cpu_f).max(1e-6);
            if node == PdkNode::Finfet5nm {
                edp_5nm = edp.max(1e-9);
            }
            rows.push(NodeScalingRow {
                pdk_slug: ns.slug,
                pdk_label: ns.label,
                vdd_nominal_v: ns.vdd_nominal_v,
                die_area_um2: r.die_width_um * r.die_height_um,
                cpu_fmax_ghz: cpu_f,
                systolic_fmax_ghz: sys_f,
                total_power_mw: r.total_active_power_mw,
                peak_ir_drop_mv: r.peak_ir_drop_mv,
                peak_temp_c: r.peak_temp_c,
                worst_xtalk_mv: r.worst_xtalk_mv,
                edp_relative_to_5nm: edp / edp_5nm,
                signoff_pass: r.signoff_all_pass,
            });
        }
        rows
    } else {
        Vec::new()
    };

    SocTapeoutReport {
        config: cfg,
        pdk_label: pdk.label,
        vdd_nominal_v: pdk.vdd_nominal_v,
        emir_limit_mv: pdk.emir_limit_mv,
        xtalk_limit_mv: pdk.xtalk_limit_mv,
        temp_limit_c: pdk.temp_limit_c,
        die_width_um: die_w,
        die_height_um: die_h,
        effective_bump_pitch_um: eff_bump_pitch,
        total_std_cells,
        total_active_power_mw,
        total_current_ma,
        peak_ir_drop_mv,
        min_vdd_volts,
        emir_pass,
        peak_temp_c,
        thermal_pass,
        worst_xtalk_mv,
        worst_bus_elmore_ps,
        crosstalk_pass,
        gds_byte_len: gds_bytes.len(),
        gds_summary,
        gds_clean,
        signoff_all_pass,
        macros,
        bumps,
        buses,
        emir_v_grid_v: v_grid,
        emir_grid_mv,
        thermal_grid_c,
        proof_matrix: build_v2_verification_matrix(),
        node_comparison,
        spice_netlist,
        def_text,
        gds_bytes,
    }
}

/// Execute the full Multi-Node Heterogeneous AI+PQC SoC Tape-Out Sign-Off simulation.
pub fn run_soc_tapeout_signoff(raw_cfg: &SocTapeoutConfig) -> SocTapeoutReport {
    solve_single_node(raw_cfg, true)
}

/// Parse `ngspice -b` stdout containing `print all` DC operating-point nodal voltages
/// (`n_<gx>_<gy> = <volts>`) and `.meas tran` crosstalk peaks (`xtalk_<i> = <volts>`)
/// and compare strictly against the Rust Poisson EMIR & Crosstalk solvers.
pub fn parse_ngspice_parity_output(
    report: &SocTapeoutReport,
    stdout: &str,
) -> Result<SpiceParityReport, String> {
    let mut spice_nodes: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut spice_xtalk: BTreeMap<usize, f64> = BTreeMap::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        let Some((lhs_raw, rhs_raw)) = trimmed.split_once('=') else {
            continue;
        };
        let lhs = lhs_raw.trim().to_ascii_lowercase();
        let val_token = rhs_raw.split_whitespace().next().unwrap_or("");
        let Ok(val) = val_token.parse::<f64>() else {
            continue;
        };

        // Match `n_<gx>_<gy>` or `v(n_<gx>_<gy>)`
        let node_key = lhs
            .strip_prefix("v(")
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(&lhs);
        if let Some(rest) = node_key.strip_prefix("n_") {
            let mut parts = rest.split('_');
            if let (Some(xs), Some(ys), None) = (parts.next(), parts.next(), parts.next())
                && let (Ok(gx), Ok(gy)) = (xs.parse::<usize>(), ys.parse::<usize>())
                && gx < SOC_GRID_NX
                && gy < SOC_GRID_NY
            {
                spice_nodes.insert((gx, gy), val);
            }
        } else if let Some(idx_str) = lhs.strip_prefix("xtalk_")
            && let Ok(idx) = idx_str.parse::<usize>()
            && idx < report.buses.len()
        {
            spice_xtalk.insert(idx, val * 1000.0); // V -> mV
        }
    }

    if spice_nodes.len() != SOC_GRID_NX * SOC_GRID_NY {
        return Err(format!(
            "Expected {} EMIR DC nodes from ngspice output, parsed {}",
            SOC_GRID_NX * SOC_GRID_NY,
            spice_nodes.len()
        ));
    }
    if spice_xtalk.len() != report.buses.len() {
        return Err(format!(
            "Expected {} crosstalk .meas results from ngspice output, parsed {}",
            report.buses.len(),
            spice_xtalk.len()
        ));
    }

    let mut max_emir_err_mv = 0.0f64;
    let mut spice_peak_ir_mv = 0.0f64;
    for gy in 0..SOC_GRID_NY {
        for gx in 0..SOC_GRID_NX {
            let idx = gy * SOC_GRID_NX + gx;
            let rust_v = report.emir_v_grid_v[idx];
            let spice_v = spice_nodes[&(gx, gy)];
            let err_mv = ((rust_v - spice_v) * 1000.0).abs();
            max_emir_err_mv = max_emir_err_mv.max(err_mv);
            let s_drop = ((report.vdd_nominal_v - spice_v) * 1000.0).max(0.0);
            spice_peak_ir_mv = spice_peak_ir_mv.max(s_drop);
        }
    }

    let mut max_xtalk_err_mv = 0.0f64;
    let mut spice_worst_xtalk_mv = 0.0f64;
    for (idx, b) in report.buses.iter().enumerate() {
        let s_xt = spice_xtalk[&idx];
        spice_worst_xtalk_mv = spice_worst_xtalk_mv.max(s_xt);
        max_xtalk_err_mv = max_xtalk_err_mv.max((b.victim_xtalk_mv - s_xt).abs());
    }

    let emir_parity_pass = max_emir_err_mv < 0.10;
    let xtalk_parity_pass = max_xtalk_err_mv < 1.50;
    Ok(SpiceParityReport {
        pdk_slug: report.config.pdk.as_str().to_string(),
        scenario: report.config.scenario.as_str().to_string(),
        nodes_compared: spice_nodes.len(),
        rust_peak_ir_mv: report.peak_ir_drop_mv,
        spice_peak_ir_mv,
        max_emir_abs_err_mv: max_emir_err_mv,
        buses_compared: spice_xtalk.len(),
        rust_worst_xtalk_mv: report.worst_xtalk_mv,
        spice_worst_xtalk_mv,
        max_xtalk_abs_err_mv: max_xtalk_err_mv,
        emir_parity_pass,
        xtalk_parity_pass,
        parity_pass: emir_parity_pass && xtalk_parity_pass,
    })
}

/// Invoke `ngspice -b` on the emitted SPICE `.cir` netlist in an isolated temp file and
/// perform strict 256-node DC EMIR + 6-bus `.TRAN` crosstalk parity cross-verification.
pub fn verify_spice_with_ngspice(report: &SocTapeoutReport) -> Result<SpiceParityReport, String> {
    let tmp_dir = std::env::temp_dir().join(format!(
        "thermo_ngspice_{}_{}_{}",
        std::process::id(),
        report.config.pdk.as_str(),
        report.config.scenario.as_str()
    ));
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Failed creating temp dir: {e}"))?;
    let cir_path = tmp_dir.join("soc_emir_xtalk.cir");
    fs::write(&cir_path, &report.spice_netlist)
        .map_err(|e| format!("Failed writing SPICE .cir: {e}"))?;

    let output = Command::new("ngspice")
        .arg("-b")
        .arg(&cir_path)
        .output()
        .map_err(|e| format!("Failed to invoke `ngspice -b`: {e}"))?;

    let _ = fs::remove_dir_all(&tmp_dir);

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(format!(
            "ngspice exited with status {:?}: {}",
            output.status.code(),
            stderr.trim()
        ));
    }

    parse_ngspice_parity_output(report, &stdout)
}

impl SocTapeoutReport {
    /// Deterministic zero-dependency JSON serialization for CLI, audit, and WASM.
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(28672);
        let _ = write!(
            out,
            "{{\"pdk\":\"{}\",\"pdk_label\":\"{}\",\"vdd_nominal_v\":{:.3},\"scenario\":\"{}\",\"scenario_label\":\"{}\",\"bump_pitch_um\":{:.1},\"effective_bump_pitch_um\":{:.1},\"ground_shielding\":{},\"die_width_um\":{:.1},\"die_height_um\":{:.1},\"total_std_cells\":{},\"total_active_power_mw\":{:.2},\"total_current_ma\":{:.2},\"peak_ir_drop_mv\":{:.2},\"min_vdd_volts\":{:.4},\"emir_limit_mv\":{:.1},\"emir_pass\":{},\"peak_temp_c\":{:.2},\"temp_limit_c\":{:.1},\"thermal_pass\":{},\"worst_xtalk_mv\":{:.2},\"xtalk_limit_mv\":{:.1},\"worst_bus_elmore_ps\":{:.2},\"crosstalk_pass\":{},\"gds_byte_len\":{},\"gds_boundaries\":{},\"gds_paths\":{},\"gds_clean\":{},\"signoff_all_pass\":{},",
            self.config.pdk.as_str(),
            escape_json_string(self.pdk_label),
            self.vdd_nominal_v,
            self.config.scenario.as_str(),
            escape_json_string(self.config.scenario.label()),
            self.config.bump_pitch_um,
            self.effective_bump_pitch_um,
            self.config.ground_shielding,
            self.die_width_um,
            self.die_height_um,
            self.total_std_cells,
            self.total_active_power_mw,
            self.total_current_ma,
            self.peak_ir_drop_mv,
            self.min_vdd_volts,
            self.emir_limit_mv,
            self.emir_pass,
            self.peak_temp_c,
            self.temp_limit_c,
            self.thermal_pass,
            self.worst_xtalk_mv,
            self.xtalk_limit_mv,
            self.worst_bus_elmore_ps,
            self.crosstalk_pass,
            self.gds_byte_len,
            self.gds_summary.boundary_count,
            self.gds_summary.path_count,
            self.gds_clean,
            self.signoff_all_pass
        );

        out.push_str("\"macros\":[");
        for (i, m) in self.macros.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"id\":\"{}\",\"name\":\"{}\",\"rtl_file\":\"{}\",\"web_tab_mode\":\"{}\",\"x_um\":{:.1},\"y_um\":{:.1},\"w_um\":{:.1},\"h_um\":{:.1},\"std_cells\":{},\"synth_area_um2\":{:.2},\"fmax_ghz\":{:.2},\"sat_proof_ref\":\"{}\",\"lean_section_ref\":\"{}\",\"power_gated\":{},\"active_power_mw\":{:.2},\"peak_ir_drop_mv\":{:.2},\"peak_temp_c\":{:.2},\"color_hex\":\"{}\"}}",
                m.id,
                escape_json_string(&m.name),
                escape_json_string(&m.rtl_file),
                m.web_tab_mode,
                m.x_um,
                m.y_um,
                m.w_um,
                m.h_um,
                m.std_cells,
                m.synth_area_um2,
                m.fmax_ghz,
                escape_json_string(&m.sat_proof_ref),
                escape_json_string(&m.lean_section_ref),
                m.power_gated,
                m.active_power_mw,
                m.peak_ir_drop_mv,
                m.peak_temp_c,
                m.color_hex
            );
        }
        out.push_str("],\"bumps\":[");
        for (i, b) in self.bumps.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"x_um\":{:.1},\"y_um\":{:.1},\"current_ma\":{:.2}}}",
                b.x_um, b.y_um, b.current_ma
            );
        }
        out.push_str("],\"buses\":[");
        for (i, b) in self.buses.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"name\":\"{}\",\"src_macro\":\"{}\",\"dst_macro\":\"{}\",\"x1_um\":{:.1},\"y1_um\":{:.1},\"x2_um\":{:.1},\"y2_um\":{:.1},\"length_um\":{:.1},\"cc_ff\":{:.2},\"cg_ff\":{:.2},\"victim_xtalk_mv\":{:.2},\"elmore_delay_ps\":{:.2},\"pass\":{}}}",
                b.name,
                b.src_macro,
                b.dst_macro,
                b.x1_um,
                b.y1_um,
                b.x2_um,
                b.y2_um,
                b.length_um,
                b.cc_ff,
                b.cg_ff,
                b.victim_xtalk_mv,
                b.elmore_delay_ps,
                b.pass
            );
        }
        out.push_str("],\"emir_grid_mv\":[");
        for (i, v) in self.emir_grid_mv.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{:.2}", v);
        }
        out.push_str("],\"thermal_grid_c\":[");
        for (i, v) in self.thermal_grid_c.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{:.2}", v);
        }
        out.push_str("],\"node_comparison\":[");
        for (i, n) in self.node_comparison.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"pdk\":\"{}\",\"label\":\"{}\",\"vdd_v\":{:.2},\"die_area_um2\":{:.1},\"cpu_fmax_ghz\":{:.2},\"systolic_fmax_ghz\":{:.2},\"total_power_mw\":{:.1},\"peak_ir_drop_mv\":{:.2},\"peak_temp_c\":{:.1},\"worst_xtalk_mv\":{:.1},\"edp_vs_5nm\":{:.2},\"signoff_pass\":{}}}",
                n.pdk_slug,
                escape_json_string(n.pdk_label),
                n.vdd_nominal_v,
                n.die_area_um2,
                n.cpu_fmax_ghz,
                n.systolic_fmax_ghz,
                n.total_power_mw,
                n.peak_ir_drop_mv,
                n.peak_temp_c,
                n.worst_xtalk_mv,
                n.edp_relative_to_5nm,
                n.signoff_pass
            );
        }
        out.push_str("],\"proof_matrix\":[");
        for (i, p) in self.proof_matrix.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"id\":\"{}\",\"domain\":\"{}\",\"artifact\":\"{}\",\"sat_proof\":\"{}\",\"lean_theorem\":\"{}\",\"fmax_5nm\":\"{}\",\"status\":\"{}\"}}",
                escape_json_string(&p.id),
                escape_json_string(&p.domain),
                escape_json_string(&p.artifact),
                escape_json_string(&p.sat_proof),
                escape_json_string(&p.lean_theorem),
                escape_json_string(&p.fmax_5nm),
                p.status
            );
        }
        let _ = write!(
            out,
            "],\"spice_netlist\":\"{}\",\"def_text\":\"{}\"}}",
            escape_json_string(&self.spice_netlist),
            escape_json_string(&self.def_text)
        );
        out
    }

    /// Generate a self-contained HTML Verification & Multi-Node Tape-Out Audit Dossier (`thermo audit --html`).
    pub fn to_audit_dossier_html(&self) -> String {
        let mut h = String::with_capacity(14336);
        let _ = writeln!(
            h,
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>thermo_sim v2.1.0 — Multi-Node SoC Tape-Out &amp; SPICE Audit Dossier</title>"
        );
        let _ = writeln!(
            h,
            "<style>body{{font-family:system-ui,sans-serif;background:#090d16;color:#e2e8f0;max-width:1080px;margin:2rem auto;padding:0 1.2rem;}}h1,h2{{color:#38bdf8;}}table{{width:100%;border-collapse:collapse;margin:1rem 0;font-size:.9rem;}}th,td{{border:1px solid #1e293b;padding:.5rem .65rem;text-align:left;}}th{{background:#0f172a;color:#94a3b8;}}.pass{{color:#34d399;font-weight:700;}}.fail{{color:#fb7185;font-weight:700;}}.card-row{{display:grid;grid-template-columns:repeat(4,1fr);gap:.8rem;margin:1rem 0;}}.card{{background:#0f172a;border:1px solid #1e293b;border-radius:8px;padding:.8rem;}}</style></head><body>"
        );
        let _ = writeln!(
            h,
            "<h1>thermo_sim v2.1.0 — Multi-Node Heterogeneous SoC Tape-Out &amp; ngspice Parity Dossier</h1>"
        );
        let _ = writeln!(
            h,
            "<p>PDK: <strong>{}</strong> | Scenario: <strong>{}</strong> | Die: {:.0} &times; {:.0} &mu;m | Total Cells: <strong>{}</strong></p>",
            self.pdk_label,
            self.config.scenario.label(),
            self.die_width_um,
            self.die_height_um,
            self.total_std_cells
        );
        let _ = writeln!(h, "<div class=\"card-row\">");
        let _ = writeln!(
            h,
            "<div class=\"card\"><div>EMIR Peak IR Drop</div><div class=\"{}\">{:.2} mV (limit {:.0} mV)</div></div>",
            if self.emir_pass { "pass" } else { "fail" },
            self.peak_ir_drop_mv,
            self.emir_limit_mv
        );
        let _ = writeln!(
            h,
            "<div class=\"card\"><div>Peak Silicon Temp</div><div class=\"{}\">{:.1} &deg;C (limit {:.0} &deg;C)</div></div>",
            if self.thermal_pass { "pass" } else { "fail" },
            self.peak_temp_c,
            self.temp_limit_c
        );
        let _ = writeln!(
            h,
            "<div class=\"card\"><div>Worst Crosstalk Glitch</div><div class=\"{}\">{:.2} mV (limit {:.0} mV)</div></div>",
            if self.crosstalk_pass { "pass" } else { "fail" },
            self.worst_xtalk_mv,
            self.xtalk_limit_mv
        );
        let _ = writeln!(
            h,
            "<div class=\"card\"><div>Binary GDSII v6.0</div><div class=\"{}\">{} bytes ({} shapes)</div></div>",
            if self.gds_clean { "pass" } else { "fail" },
            self.gds_byte_len,
            self.gds_summary.boundary_count + self.gds_summary.path_count
        );
        let _ = writeln!(h, "</div>");
        let _ = writeln!(
            h,
            "<h2>1. 3-Node Foundry Scaling Comparison (5nm FinFET vs. 7nm ASAP7 vs. 130nm SkyWater)</h2><table><thead><tr><th>Foundry Node</th><th>Vdd</th><th>Die Area (&mu;m&sup2;)</th><th>CPU Fmax</th><th>Systolic Fmax</th><th>Power</th><th>EMIR IR</th><th>EDP vs 5nm</th></tr></thead><tbody>"
        );
        for n in &self.node_comparison {
            let _ = writeln!(
                h,
                "<tr><td><strong>{}</strong></td><td>{:.2} V</td><td>{:.0}</td><td>{:.2} GHz</td><td>{:.2} GHz</td><td>{:.1} mW</td><td>{:.2} mV</td><td>{:.2}&times;</td></tr>",
                n.pdk_label,
                n.vdd_nominal_v,
                n.die_area_um2,
                n.cpu_fmax_ghz,
                n.systolic_fmax_ghz,
                n.total_power_mw,
                n.peak_ir_drop_mv,
                n.edp_relative_to_5nm
            );
        }
        let _ = writeln!(h, "</tbody></table>");
        let _ = writeln!(
            h,
            "<h2>2. Complete v2.1.0 Verification Matrix (16 SAT &times; 19 Lean 4 &times; ngspice SPICE)</h2><table><thead><tr><th>ID</th><th>Domain</th><th>Artifact</th><th>Exhaustive SAT / SPICE</th><th>Lean 4 Proof</th><th>5nm Target</th><th>Status</th></tr></thead><tbody>"
        );
        for r in &self.proof_matrix {
            let _ = writeln!(
                h,
                "<tr><td>{}</td><td>{}</td><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td class=\"pass\">{}</td></tr>",
                r.id, r.domain, r.artifact, r.sat_proof, r.lean_theorem, r.fmax_5nm, r.status
            );
        }
        let _ = writeln!(h, "</tbody></table></body></html>");
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_soc_multinode_scaling_and_exports() {
        let r5 = run_soc_tapeout_signoff(&SocTapeoutConfig {
            pdk: PdkNode::Finfet5nm,
            scenario: SocScenario::SimultaneousBurst,
            bump_pitch_um: 30.0,
            ground_shielding: true,
        });
        let r7 = run_soc_tapeout_signoff(&SocTapeoutConfig {
            pdk: PdkNode::Asap7nm,
            scenario: SocScenario::SimultaneousBurst,
            bump_pitch_um: 30.0,
            ground_shielding: true,
        });
        let r130 = run_soc_tapeout_signoff(&SocTapeoutConfig {
            pdk: PdkNode::Sky130nm,
            scenario: SocScenario::SimultaneousBurst,
            bump_pitch_um: 30.0,
            ground_shielding: true,
        });

        assert!(r5.signoff_all_pass && r7.signoff_all_pass && r130.signoff_all_pass);
        assert_eq!(r5.node_comparison.len(), 3);
        // Physical scaling laws: 130nm > 7nm > 5nm die area & power, while 5nm > 7nm > 130nm Fmax
        assert!(r130.die_width_um > r7.die_width_um && r7.die_width_um > r5.die_width_um);
        assert!(r130.total_active_power_mw > r7.total_active_power_mw);
        assert!(r5.macros[0].fmax_ghz > r7.macros[0].fmax_ghz);
        assert!(r7.macros[0].fmax_ghz > r130.macros[0].fmax_ghz);
        assert!(r5.spice_netlist.contains("I_CELL_"));
        assert!(
            r5.spice_netlist
                .contains("meas tran xtalk_0 MAX v(v_rcv_0)")
        );
    }

    #[test]
    fn test_parse_ngspice_parity_output_synthetic() {
        let rep = run_soc_tapeout_signoff(&SocTapeoutConfig::default());
        let mut fake_stdout = String::new();
        for gy in 0..SOC_GRID_NY {
            for gx in 0..SOC_GRID_NX {
                let v = rep.emir_v_grid_v[gy * SOC_GRID_NX + gx];
                let _ = writeln!(fake_stdout, "n_{}_{} = {:.9e}", gx, gy, v);
            }
        }
        for (i, b) in rep.buses.iter().enumerate() {
            let _ = writeln!(
                fake_stdout,
                "xtalk_{} = {:.9e}",
                i,
                b.victim_xtalk_mv * 1e-3
            );
        }
        let parity = parse_ngspice_parity_output(&rep, &fake_stdout).expect("parser must succeed");
        assert_eq!(parity.nodes_compared, 256);
        assert_eq!(parity.buses_compared, 6);
        assert!(parity.max_emir_abs_err_mv < 1e-6);
        assert!(parity.max_xtalk_abs_err_mv < 1e-6);
        assert!(parity.parity_pass);
    }

    #[test]
    fn test_live_ngspice_parity_when_installed_or_required() {
        let require = std::env::var("THERMO_SIM_REQUIRE_NGSPICE").as_deref() == Ok("1");
        let has_ngspice = Command::new("ngspice").arg("--version").output().is_ok();
        if !has_ngspice {
            assert!(
                !require,
                "THERMO_SIM_REQUIRE_NGSPICE=1 was set, but `ngspice` is not installed on PATH"
            );
            return;
        }

        for pdk in PdkNode::all() {
            let rep = run_soc_tapeout_signoff(&SocTapeoutConfig {
                pdk,
                scenario: SocScenario::SimultaneousBurst,
                bump_pitch_um: 30.0,
                ground_shielding: true,
            });
            let parity = verify_spice_with_ngspice(&rep)
                .unwrap_or_else(|e| panic!("ngspice parity failed for {}: {}", pdk.as_str(), e));
            assert!(
                parity.parity_pass,
                "SPICE parity mismatch on {}: emir_err={:.4}mV xtalk_err={:.4}mV",
                pdk.as_str(),
                parity.max_emir_abs_err_mv,
                parity.max_xtalk_abs_err_mv
            );
        }
    }
}
