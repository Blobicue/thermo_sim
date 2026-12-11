//! Active Physical Fault-Injection Lab: 5nm Vdd-Glitch Setup-Slack Physics,
//! Full 10-Round FIPS 197 AES-128 & Genuine Piret-Quisquater Round-9 DFA (`fault_injection`)
//!
//! Completes the `thermo_sim` hardware-security trilogy (`v0.8` CPA + `v1.1` Spectre-v1 + `v1.3` DFA):
//! 1. Exact 10-round FIPS 197 AES-128 encryption + invertible 11-round key schedule (`K10 -> K0`)
//! 2. 5nm FinFET CMOS alpha-power Vdd-droop setup-time violation model (`T_clk = 238.1 ps @ 4.2 GHz`):
//!    - `Safe` (`slack >= 0 ps`): glitch too weak -> 0 faults, 0 key bytes leaked
//!    - `SingleByteDfaWindow` (`-65 <= slack < 0 ps`): clean single-byte Round-9 fault before MixColumns
//!    - `MultiByteCollapse` (`slack < -65 ps`): severe over-glitching corrupts multiple columns
//! 3. Genuine Piret-Quisquater Round-9 Differential Fault Analysis (2 faults/column = 8 faults total)
//!    intersecting GF(2^8) MixColumns differentials to collapse 2^32 -> ~256 -> 1 unique 32-bit K10
//!    subkey per column and invert back to the exact 128-bit master AES key (16/16 bytes!)
//! 4. Honest 3-way hardware defense comparison:
//!    - `UnprotectedAes`: 16/16 master key bytes recovered (1.00x area/energy)
//!    - `TmrMajorityVoter`: 0/16 leaked (masks 100% of single-lane glitches, 3.05x area/energy;
//!      proven by `FormalLean.tmr_masks_lane*_fault` & 12th Yosys SAT proof)
//!    - `DualRailFaultTrap`: 0/16 leaked (detects & zeroizes ciphertext on any single-lane glitch,
//!      2.04x area/energy; proven by `FormalLean.dual_rail_trap_zeroizes_any_fault` & 12th SAT proof)

use crate::sidechannel::{AES_SBOX, parse_aes128_key_hex};

/// Standard FIPS 197 Appendix B test plaintext (`3243f6a8885a308d313198a2e0370734`).
pub const FIPS197_TEST_PLAINTEXT: [u8; 16] = [
    0x32, 0x43, 0xF6, 0xA8, 0x88, 0x5A, 0x30, 0x8D, 0x31, 0x31, 0x98, 0xA2, 0xE0, 0x37, 0x07, 0x34,
];

/// Standard FIPS 197 Appendix B test key (`2b7e151628aed2a6abf7158809cf4f3c`).
pub const FIPS197_TEST_KEY: [u8; 16] = [
    0x2B, 0x7E, 0x15, 0x16, 0x28, 0xAE, 0xD2, 0xA6, 0xAB, 0xF7, 0x15, 0x88, 0x09, 0xCF, 0x4F, 0x3C,
];

/// Standard FIPS 197 Appendix B expected ciphertext (`3925841d02dc09fbdc118597196a0b32`).
pub const FIPS197_TEST_CIPHERTEXT: [u8; 16] = [
    0x39, 0x25, 0x84, 0x1D, 0x02, 0xDC, 0x09, 0xFB, 0xDC, 0x11, 0x85, 0x97, 0x19, 0x6A, 0x0B, 0x32,
];

const AES_RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

/// Hardware fault-injection defense mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultDefenseMode {
    UnprotectedAes,
    TmrMajorityVoter,
    DualRailFaultTrap,
}

impl FaultDefenseMode {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::UnprotectedAes => "unprotected",
            Self::TmrMajorityVoter => "tmr",
            Self::DualRailFaultTrap => "dual_rail",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::UnprotectedAes => "Unprotected 5nm AES-128",
            Self::TmrMajorityVoter => "TMR Majority Voter (3-Way)",
            Self::DualRailFaultTrap => "Dual-Rail Fault Trap (Zeroize)",
        }
    }

    pub fn area_overhead_ratio(&self) -> f64 {
        match self {
            Self::UnprotectedAes => 1.00,
            Self::TmrMajorityVoter => 3.05,
            Self::DualRailFaultTrap => 2.04,
        }
    }

    pub fn parse_slug(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "unprotected" | "none" | "vuln" => Some(Self::UnprotectedAes),
            "tmr" | "voter" | "triple" => Some(Self::TmrMajorityVoter),
            "dual_rail" | "dual" | "trap" => Some(Self::DualRailFaultTrap),
            _ => None,
        }
    }
}

/// Physical 5nm CMOS timing regime under a Vdd droop glitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlitchRegime {
    SafeNoFault,
    SingleByteDfaWindow,
    MultiByteCollapse,
}

impl GlitchRegime {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::SafeNoFault => "safe",
            Self::SingleByteDfaWindow => "dfa_window",
            Self::MultiByteCollapse => "multi_byte_crash",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::SafeNoFault => "Safe Timing Margin (No Setup Fault)",
            Self::SingleByteDfaWindow => "Single-Byte Round-9 Setup-Violation DFA Window!",
            Self::MultiByteCollapse => "Severe Over-Glitch (Multi-Byte Corruption)",
        }
    }
}

/// Physical timing evaluation of a 5nm Vdd-droop glitch pulse during AES Round 9.
#[derive(Debug, Clone)]
pub struct GlitchPhysicsTelemetry {
    pub nominal_vdd_v: f64,
    pub glitch_droop_mv: f64,
    pub effective_vdd_v: f64,
    pub clock_period_ps: f64,
    pub nominal_crit_path_ps: f64,
    pub glitched_crit_path_ps: f64,
    pub setup_slack_ps: f64,
    pub regime: GlitchRegime,
}

/// Evaluate 5nm alpha-power CMOS setup-time violation under a Vdd voltage-droop glitch.
pub fn evaluate_vdd_glitch_physics(glitch_droop_mv: f64) -> GlitchPhysicsTelemetry {
    let nominal_vdd_v = 0.75;
    let clock_period_ps = 238.1; // 4.20 GHz
    let nominal_crit_path_ps = 195.0; // 43.1 ps nominal setup margin
    let droop = glitch_droop_mv.clamp(0.0, 340.0);
    let effective_vdd_v = (nominal_vdd_v - droop * 1e-3).max(0.35);
    let glitched_crit_path_ps = nominal_crit_path_ps * (nominal_vdd_v / effective_vdd_v).powf(1.35);
    let setup_slack_ps = clock_period_ps - glitched_crit_path_ps;

    let regime = if setup_slack_ps >= 0.0 {
        GlitchRegime::SafeNoFault
    } else if setup_slack_ps >= -65.0 {
        GlitchRegime::SingleByteDfaWindow
    } else {
        GlitchRegime::MultiByteCollapse
    };

    GlitchPhysicsTelemetry {
        nominal_vdd_v,
        glitch_droop_mv: droop,
        effective_vdd_v,
        clock_period_ps,
        nominal_crit_path_ps,
        glitched_crit_path_ps,
        setup_slack_ps,
        regime,
    }
}

// ================================================================================================
// 1. Exact Full 10-Round FIPS 197 AES-128 & Invertible Key Schedule
// ================================================================================================

fn build_inv_sbox() -> [u8; 256] {
    let mut inv = [0u8; 256];
    for (i, &s) in AES_SBOX.iter().enumerate() {
        inv[s as usize] = i as u8;
    }
    inv
}

#[inline]
fn xtime(x: u8) -> u8 {
    let shifted = x << 1;
    if (x & 0x80) != 0 {
        shifted ^ 0x1B
    } else {
        shifted
    }
}

#[inline]
fn gf_mul(a: u8, b: u8) -> u8 {
    match a {
        1 => b,
        2 => xtime(b),
        3 => xtime(b) ^ b,
        _ => {
            let mut res = 0u8;
            let mut aa = a;
            let mut bb = b;
            for _ in 0..8 {
                if (bb & 1) != 0 {
                    res ^= aa;
                }
                aa = xtime(aa);
                bb >>= 1;
            }
            res
        }
    }
}

/// Expand 128-bit master key into all 11 round keys (`round_keys[0..=10]`).
pub fn aes128_expand_key(master_key: &[u8; 16]) -> [[u8; 16]; 11] {
    let mut rk = [[0u8; 16]; 11];
    rk[0] = *master_key;
    for r in 1..=10 {
        let prev = rk[r - 1];
        let mut cur = [0u8; 16];
        // RotWord + SubWord + Rcon on last 4-byte word of prev round key
        cur[0] = prev[0] ^ AES_SBOX[prev[13] as usize] ^ AES_RCON[r - 1];
        cur[1] = prev[1] ^ AES_SBOX[prev[14] as usize];
        cur[2] = prev[2] ^ AES_SBOX[prev[15] as usize];
        cur[3] = prev[3] ^ AES_SBOX[prev[12] as usize];
        for i in 4..16 {
            cur[i] = prev[i] ^ cur[i - 4];
        }
        rk[r] = cur;
    }
    rk
}

/// Exact inverse of the AES-128 key schedule: recovers the 128-bit master key `K0` from `K10`!
pub fn invert_aes128_round10_key(k10: &[u8; 16]) -> [u8; 16] {
    let mut cur = *k10;
    for r in (1..=10).rev() {
        let mut prev = [0u8; 16];
        for i in (4..16).rev() {
            prev[i] = cur[i] ^ cur[i - 4];
        }
        prev[0] = cur[0] ^ AES_SBOX[prev[13] as usize] ^ AES_RCON[r - 1];
        prev[1] = cur[1] ^ AES_SBOX[prev[14] as usize];
        prev[2] = cur[2] ^ AES_SBOX[prev[15] as usize];
        prev[3] = cur[3] ^ AES_SBOX[prev[12] as usize];
        cur = prev;
    }
    cur
}

fn add_round_key(state: &mut [u8; 16], rk: &[u8; 16]) {
    for i in 0..16 {
        state[i] ^= rk[i];
    }
}

fn sub_bytes(state: &mut [u8; 16]) {
    for b in state.iter_mut() {
        *b = AES_SBOX[*b as usize];
    }
}

fn shift_rows(state: &mut [u8; 16]) {
    let s = *state;
    for col in 0..4 {
        for row in 0..4 {
            state[col * 4 + row] = s[((col + row) % 4) * 4 + row];
        }
    }
}

fn mix_columns(state: &mut [u8; 16]) {
    for col in 0..4 {
        let i = col * 4;
        let (a0, a1, a2, a3) = (state[i], state[i + 1], state[i + 2], state[i + 3]);
        state[i] = gf_mul(2, a0) ^ gf_mul(3, a1) ^ a2 ^ a3;
        state[i + 1] = a0 ^ gf_mul(2, a1) ^ gf_mul(3, a2) ^ a3;
        state[i + 2] = a0 ^ a1 ^ gf_mul(2, a2) ^ gf_mul(3, a3);
        state[i + 3] = gf_mul(3, a0) ^ a1 ^ a2 ^ gf_mul(2, a3);
    }
}

/// Full 10-round FIPS 197 AES-128 encryption with optional fault mask injected right before
/// Round-9 `MixColumns` (column-major byte indices `0..16`).
pub fn aes128_encrypt_with_r9_fault(
    plaintext: &[u8; 16],
    master_key: &[u8; 16],
    r9_fault_mask: Option<&[u8; 16]>,
) -> [u8; 16] {
    let rk = aes128_expand_key(master_key);
    let mut state = *plaintext;
    add_round_key(&mut state, &rk[0]);

    for (r, round_key) in rk.iter().enumerate().take(10).skip(1) {
        sub_bytes(&mut state);
        shift_rows(&mut state);
        if r == 9
            && let Some(mask) = r9_fault_mask
        {
            for i in 0..16 {
                state[i] ^= mask[i];
            }
        }
        mix_columns(&mut state);
        add_round_key(&mut state, round_key);
    }

    // Round 10 (no MixColumns)
    sub_bytes(&mut state);
    shift_rows(&mut state);
    add_round_key(&mut state, &rk[10]);
    state
}

/// Hardware-protected encryption modeling single-lane fault injection on lane 0:
/// Returns `(output_ciphertext, fault_alarm_triggered, fault_masked_by_tmr)`.
fn hardware_aes128_under_glitch(
    plaintext: &[u8; 16],
    master_key: &[u8; 16],
    r9_fault_mask: &[u8; 16],
    mode: FaultDefenseMode,
) -> ([u8; 16], bool, bool) {
    let has_fault = r9_fault_mask.iter().any(|&b| b != 0);
    let clean = aes128_encrypt_with_r9_fault(plaintext, master_key, None);
    if !has_fault {
        return (clean, false, false);
    }
    let glitched_lane0 = aes128_encrypt_with_r9_fault(plaintext, master_key, Some(r9_fault_mask));

    match mode {
        FaultDefenseMode::UnprotectedAes => (glitched_lane0, false, false),
        FaultDefenseMode::TmrMajorityVoter => {
            // Bitwise TMR majority vote over (lane0_glitched, lane1_clean, lane2_clean)
            let mut voted = [0u8; 16];
            let mut mismatch = false;
            for i in 0..16 {
                let (a, b, c) = (glitched_lane0[i], clean[i], clean[i]);
                voted[i] = (a & b) | (b & c) | (a & c);
                if a != b || b != c {
                    mismatch = true;
                }
            }
            (voted, mismatch, mismatch)
        }
        FaultDefenseMode::DualRailFaultTrap => {
            // 2-way comparator: any mismatch between lane0 & lane1 triggers alarm and zeroizes output!
            let mismatch = glitched_lane0 != clean;
            if mismatch {
                ([0u8; 16], true, false)
            } else {
                (clean, false, false)
            }
        }
    }
}

// ================================================================================================
// 2. Genuine Piret-Quisquater Round-9 Column Differential Fault Analysis Solver
// ================================================================================================

/// The 4 ciphertext byte indices diffused from column `col ∈ 0..4` of Round-9 `MixColumns`
/// after Round-10 `ShiftRows`.
pub fn r9_col_to_ct_indices(col: usize) -> [usize; 4] {
    [
        col * 4,
        ((col + 3) % 4) * 4 + 1,
        ((col + 2) % 4) * 4 + 2,
        ((col + 1) % 4) * 4 + 3,
    ]
}

const MC_COL_COEFFS: [[u8; 4]; 4] = [
    [2, 1, 1, 3], // fault in row 0
    [3, 2, 1, 1], // fault in row 1
    [1, 3, 2, 1], // fault in row 2
    [1, 1, 3, 2], // fault in row 3
];

/// Given a single clean/faulty ciphertext pair `(c, c_fault)` for column `col`, return ALL
/// 32-bit Round-10 subkey candidates `[k0, k1, k2, k3]` consistent with a single-byte Round-9
/// fault in column `col`. Collapses 2^32 down to ~150..400 candidates!
fn solve_r9_column_fault_candidates(
    c: &[u8; 16],
    c_fault: &[u8; 16],
    col: usize,
    inv_sbox: &[u8; 256],
) -> Vec<[u8; 4]> {
    let idx = r9_col_to_ct_indices(col);
    // If any of the 4 column ciphertext bytes did not change (e.g. no fault or zeroized differently),
    // verify the fault actually affected this column cleanly.
    if (0..4).any(|j| c[idx[j]] == c_fault[idx[j]]) {
        return Vec::new();
    }

    let mut out: Vec<[u8; 4]> = Vec::new();
    let mut byte_sols: [Vec<u8>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

    for coeffs in &MC_COL_COEFFS {
        for delta in 1u8..=255 {
            let mut possible = true;
            for j in 0..4 {
                byte_sols[j].clear();
                let target_diff = gf_mul(coeffs[j], delta);
                let cj = c[idx[j]];
                let cfj = c_fault[idx[j]];
                for k in 0u16..256 {
                    let kb = k as u8;
                    if (inv_sbox[(cj ^ kb) as usize] ^ inv_sbox[(cfj ^ kb) as usize]) == target_diff
                    {
                        byte_sols[j].push(kb);
                    }
                }
                if byte_sols[j].is_empty() {
                    possible = false;
                    break;
                }
            }
            if !possible {
                continue;
            }
            for &k0 in &byte_sols[0] {
                for &k1 in &byte_sols[1] {
                    for &k2 in &byte_sols[2] {
                        for &k3 in &byte_sols[3] {
                            out.push([k0, k1, k2, k3]);
                        }
                    }
                }
            }
        }
    }

    out.sort_unstable();
    out.dedup();
    out
}

/// Filter an existing Round-10 column candidate set using a second independent faulty ciphertext.
fn filter_r9_column_candidates(
    candidates: &[[u8; 4]],
    c: &[u8; 16],
    c_fault2: &[u8; 16],
    col: usize,
    inv_sbox: &[u8; 256],
) -> Vec<[u8; 4]> {
    let idx = r9_col_to_ct_indices(col);
    if (0..4).any(|j| c[idx[j]] == c_fault2[idx[j]]) {
        return Vec::new();
    }

    let mut kept = Vec::new();
    for &cand in candidates {
        let mut d = [0u8; 4];
        for j in 0..4 {
            d[j] = inv_sbox[(c[idx[j]] ^ cand[j]) as usize]
                ^ inv_sbox[(c_fault2[idx[j]] ^ cand[j]) as usize];
        }
        // Check if `d` matches `{2,1,1,3} * delta` (cyclic rotation for any row 0..3)
        let matches = MC_COL_COEFFS.iter().any(|coeffs| {
            // Find the position where coeff == 1 to extract `delta` directly
            let mut delta = 0u8;
            for j in 0..4 {
                if coeffs[j] == 1 {
                    delta = d[j];
                    break;
                }
            }
            delta != 0 && (0..4).all(|j| gf_mul(coeffs[j], delta) == d[j])
        });
        if matches {
            kept.push(cand);
        }
    }
    kept
}

// ================================================================================================
// 3. Campaign Reports & 3-Way Hardware Defense Comparison
// ================================================================================================

/// Per-column Piret-Quisquater DFA breakdown (showing 2^32 -> ~256 -> 1 collapse!).
#[derive(Debug, Clone)]
pub struct DfaColumnResult {
    pub col: usize,
    pub ct_indices: [usize; 4],
    pub candidates_after_fault1: usize,
    pub candidates_after_fault2: usize,
    pub unique_subkey_recovered: bool,
    pub recovered_k10_bytes: [Option<u8>; 4],
    pub true_k10_bytes: [u8; 4],
}

/// Complete DFA fault-injection campaign report for one hardware defense mode.
#[derive(Debug, Clone)]
pub struct DfaModeReport {
    pub mode: FaultDefenseMode,
    pub true_key_hex: String,
    pub recovered_key_hex: String,
    pub bytes_recovered: usize,
    pub faults_injected: usize,
    pub faults_masked_by_tmr: usize,
    pub fault_alarms_raised: usize,
    pub zeroized_outputs: usize,
    pub clean_ciphertext_hex: String,
    pub sample_faulty_ciphertext_hex: String,
    pub sample_diff_mask: [u8; 16],
    pub area_energy_overhead_ratio: f64,
    pub columns: Vec<DfaColumnResult>,
}

/// Honest 3-way Active Fault-Injection Comparison:
/// Unprotected AES-128 vs. TMR Majority Voter vs. Dual-Rail Fault-Detection Trap.
#[derive(Debug, Clone)]
pub struct DfaThreeWayReport {
    pub glitch: GlitchPhysicsTelemetry,
    pub true_key_hex: String,
    pub plaintext_hex: String,
    pub clean_ciphertext_hex: String,
    pub unprotected: DfaModeReport,
    pub tmr: DfaModeReport,
    pub dual_rail: DfaModeReport,
}

fn bytes16_to_hex(b: &[u8; 16]) -> String {
    let mut s = String::with_capacity(32);
    for &x in b {
        s.push_str(&format!("{:02x}", x));
    }
    s
}

/// Run a genuine Piret-Quisquater Round-9 DFA campaign under one `FaultDefenseMode`.
pub fn run_dfa_campaign(
    master_key: &[u8; 16],
    plaintext: &[u8; 16],
    glitch: &GlitchPhysicsTelemetry,
    mode: FaultDefenseMode,
) -> DfaModeReport {
    let inv_sbox = build_inv_sbox();
    let round_keys = aes128_expand_key(master_key);
    let true_k10 = round_keys[10];
    let clean_ct = aes128_encrypt_with_r9_fault(plaintext, master_key, None);

    let mut faults_injected = 0usize;
    let mut faults_masked_by_tmr = 0usize;
    let mut fault_alarms_raised = 0usize;
    let mut zeroized_outputs = 0usize;
    let mut sample_faulty_ct = clean_ct;
    let mut sample_diff_mask = [0u8; 16];

    let mut recovered_k10 = [None; 16];
    let mut columns = Vec::with_capacity(4);

    // Inject 2 independent Round-9 glitches per column (8 glitches total across the 4 AES columns)
    for col in 0..4 {
        let mut mask1 = [0u8; 16];
        let mut mask2 = [0u8; 16];
        match glitch.regime {
            GlitchRegime::SafeNoFault => {}
            GlitchRegime::SingleByteDfaWindow => {
                // Fault 1: single byte at row 0 of `col`; Fault 2: single byte at row 2 of `col`
                mask1[col * 4] = 0x5A ^ ((col as u8).wrapping_mul(0x23));
                mask2[col * 4 + 2] = 0xA7 ^ ((col as u8).wrapping_mul(0x31));
            }
            GlitchRegime::MultiByteCollapse => {
                // Severe over-glitch corrupts 2+ columns simultaneously (violates single-byte model)
                mask1[col * 4] = 0x5A;
                mask1[((col + 1) % 4) * 4 + 1] = 0xC3;
                mask2[col * 4 + 2] = 0xA7;
                mask2[((col + 2) % 4) * 4 + 3] = 0x99;
            }
        }

        let (ct1, alarm1, masked1) =
            hardware_aes128_under_glitch(plaintext, master_key, &mask1, mode);
        let (ct2, alarm2, masked2) =
            hardware_aes128_under_glitch(plaintext, master_key, &mask2, mode);

        if glitch.regime != GlitchRegime::SafeNoFault {
            faults_injected += 2;
        }
        if alarm1 {
            fault_alarms_raised += 1;
        }
        if alarm2 {
            fault_alarms_raised += 1;
        }
        if masked1 {
            faults_masked_by_tmr += 1;
        }
        if masked2 {
            faults_masked_by_tmr += 1;
        }
        if mode == FaultDefenseMode::DualRailFaultTrap && alarm1 && ct1 == [0u8; 16] {
            zeroized_outputs += 1;
        }
        if mode == FaultDefenseMode::DualRailFaultTrap && alarm2 && ct2 == [0u8; 16] {
            zeroized_outputs += 1;
        }

        if col == 0 {
            sample_faulty_ct = ct1;
            for i in 0..16 {
                sample_diff_mask[i] = clean_ct[i] ^ ct1[i];
            }
        }

        // Attacker only observes valid non-zeroized faulty ciphertexts that differ from clean_ct
        let valid_pair1 =
            ct1 != clean_ct && !(mode == FaultDefenseMode::DualRailFaultTrap && alarm1);
        let valid_pair2 =
            ct2 != clean_ct && !(mode == FaultDefenseMode::DualRailFaultTrap && alarm2);

        let cands1 = if valid_pair1 {
            solve_r9_column_fault_candidates(&clean_ct, &ct1, col, &inv_sbox)
        } else {
            Vec::new()
        };
        let cands2 = if !cands1.is_empty() && valid_pair2 {
            filter_r9_column_candidates(&cands1, &clean_ct, &ct2, col, &inv_sbox)
        } else {
            Vec::new()
        };

        let ct_indices = r9_col_to_ct_indices(col);
        let unique = cands2.len() == 1;
        let mut rec_col_bytes = [None; 4];
        if unique {
            let k_col = cands2[0];
            for j in 0..4 {
                rec_col_bytes[j] = Some(k_col[j]);
                recovered_k10[ct_indices[j]] = Some(k_col[j]);
            }
        }

        columns.push(DfaColumnResult {
            col,
            ct_indices,
            candidates_after_fault1: cands1.len(),
            candidates_after_fault2: cands2.len(),
            unique_subkey_recovered: unique,
            recovered_k10_bytes: rec_col_bytes,
            true_k10_bytes: [
                true_k10[ct_indices[0]],
                true_k10[ct_indices[1]],
                true_k10[ct_indices[2]],
                true_k10[ct_indices[3]],
            ],
        });
    }

    // If all 16 Round-10 subkey bytes were uniquely recovered, invert K10 -> Master Key K0!
    let all_k10_recovered = recovered_k10.iter().all(|b| b.is_some());
    let (recovered_key_hex, bytes_recovered) = if all_k10_recovered {
        let mut k10 = [0u8; 16];
        for i in 0..16 {
            k10[i] = recovered_k10[i].unwrap_or(0);
        }
        let rec_master = invert_aes128_round10_key(&k10);
        let matched = (0..16).filter(|&i| rec_master[i] == master_key[i]).count();
        (bytes16_to_hex(&rec_master), matched)
    } else {
        ("????????????????????????????????".to_string(), 0)
    };

    DfaModeReport {
        mode,
        true_key_hex: bytes16_to_hex(master_key),
        recovered_key_hex,
        bytes_recovered,
        faults_injected,
        faults_masked_by_tmr,
        fault_alarms_raised,
        zeroized_outputs,
        clean_ciphertext_hex: bytes16_to_hex(&clean_ct),
        sample_faulty_ciphertext_hex: bytes16_to_hex(&sample_faulty_ct),
        sample_diff_mask,
        area_energy_overhead_ratio: mode.area_overhead_ratio(),
        columns,
    }
}

/// Run honest 3-way Active Fault-Injection Comparison across Unprotected, TMR & Dual-Rail Trap.
pub fn run_dfa_three_way(key_hex: &str, glitch_droop_mv: f64) -> Result<DfaThreeWayReport, String> {
    let master_key = parse_aes128_key_hex(key_hex)?;
    let glitch = evaluate_vdd_glitch_physics(glitch_droop_mv);
    let pt = FIPS197_TEST_PLAINTEXT;
    let clean_ct = aes128_encrypt_with_r9_fault(&pt, &master_key, None);

    let unprotected = run_dfa_campaign(&master_key, &pt, &glitch, FaultDefenseMode::UnprotectedAes);
    let tmr = run_dfa_campaign(
        &master_key,
        &pt,
        &glitch,
        FaultDefenseMode::TmrMajorityVoter,
    );
    let dual_rail = run_dfa_campaign(
        &master_key,
        &pt,
        &glitch,
        FaultDefenseMode::DualRailFaultTrap,
    );

    Ok(DfaThreeWayReport {
        glitch,
        true_key_hex: bytes16_to_hex(&master_key),
        plaintext_hex: bytes16_to_hex(&pt),
        clean_ciphertext_hex: bytes16_to_hex(&clean_ct),
        unprotected,
        tmr,
        dual_rail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fips197_full_10_round_aes128_and_key_schedule_inversion() {
        let ct = aes128_encrypt_with_r9_fault(&FIPS197_TEST_PLAINTEXT, &FIPS197_TEST_KEY, None);
        assert_eq!(
            ct, FIPS197_TEST_CIPHERTEXT,
            "FIPS 197 Appendix B AES-128 ciphertext must match bit-for-bit"
        );
        let rk = aes128_expand_key(&FIPS197_TEST_KEY);
        let inverted = invert_aes128_round10_key(&rk[10]);
        assert_eq!(inverted, FIPS197_TEST_KEY);
    }

    #[test]
    fn test_piret_quisquater_dfa_recovers_full_128bit_key_and_tmr_dualrail_block_it() {
        // 155 mV Vdd droop sits right inside the 5nm single-byte Round-9 setup-violation window
        let cmp = run_dfa_three_way("2b7e151628aed2a6abf7158809cf4f3c", 155.0).unwrap();
        assert_eq!(cmp.glitch.regime, GlitchRegime::SingleByteDfaWindow);
        assert!(cmp.glitch.setup_slack_ps < 0.0);

        // Unprotected AES-128: full 16/16 master key recovered from just 2 faults per column!
        assert_eq!(cmp.unprotected.bytes_recovered, 16);
        assert_eq!(
            cmp.unprotected.recovered_key_hex,
            "2b7e151628aed2a6abf7158809cf4f3c"
        );
        for col in &cmp.unprotected.columns {
            assert!(col.candidates_after_fault1 >= 1);
            assert_eq!(col.candidates_after_fault2, 1);
            assert!(col.unique_subkey_recovered);
        }

        // TMR Majority Voter: masks 100% of single-lane glitches -> 0/16 key recovered!
        assert_eq!(cmp.tmr.bytes_recovered, 0);
        assert_eq!(cmp.tmr.faults_masked_by_tmr, 8);

        // Dual-Rail Fault Trap: detects & zeroizes 100% of glitched encryptions -> 0/16 recovered!
        assert_eq!(cmp.dual_rail.bytes_recovered, 0);
        assert_eq!(cmp.dual_rail.fault_alarms_raised, 8);
        assert_eq!(cmp.dual_rail.zeroized_outputs, 8);

        // Below timing-violation threshold (40 mV): Safe regime -> 0/16 leaked even on Unprotected
        let safe_cmp = run_dfa_three_way("2b7e151628aed2a6abf7158809cf4f3c", 40.0).unwrap();
        assert_eq!(safe_cmp.glitch.regime, GlitchRegime::SafeNoFault);
        assert_eq!(safe_cmp.unprotected.bytes_recovered, 0);
    }
}
