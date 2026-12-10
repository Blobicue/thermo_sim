//! 5nm CMOS Side-Channel Power & V_dd Droop Correlation Power Analysis (CPA) Lab (`sidechannel`)
//!
//! Zero-dependency physics-grounded hardware side-channel attack & countermeasure engine:
//! 1. Models full 16-byte FIPS 197 AES-128 Round-1 (`AddRoundKey + SubBytes`) dynamic switching
//!    energy and PDN V_dd droop across three 5nm CMOS hardware implementations:
//!    - `UnprotectedCmos` (single-rail 5nm CMOS: leaks Hamming-weight switching energy)
//!    - `WddlDualRail` (Wave Dynamic Differential Logic dual-rail precharge: constant 128 rising
//!      transitions per cycle, formally verified in `FormalLean.wddl_vec_constant_hamming_weight`)
//!    - `BooleanMasked` (1st-order Boolean share masking: zero 1st-order correlation, formally
//!      verified in `FormalLean.boolean_mask_first_order_unbiased`)
//! 2. Executes genuine 256-hypothesis Pearson Correlation Power Analysis (CPA) across all 16 key
//!    bytes, computing recovered key hex, true-key rank, peak |r|, SNR, energy overhead, and
//!    Measurements-to-Disclosure (MTD) curves.

use std::f64::consts::PI;

/// Default FIPS 197 Appendix B AES-128 test vector key: `2b7e151628aed2a6abf7158809cf4f3c`
pub const DEFAULT_AES128_KEY: [u8; 16] = [
    0x2B, 0x7E, 0x15, 0x16, 0x28, 0xAE, 0xD2, 0xA6, 0xAB, 0xF7, 0x15, 0x88, 0x09, 0xCF, 0x4F, 0x3C,
];

/// Exact FIPS 197 AES Forward S-Box (256-byte bijective nonlinear substitution over GF(2^8))
#[rustfmt::skip]
pub const AES_SBOX: [u8; 256] = [
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    0xCA, 0x82, 0xC9, 0x7D, 0xFA, 0x59, 0x47, 0xF0, 0xAD, 0xD4, 0xA2, 0xAF, 0x9C, 0xA4, 0x72, 0xC0,
    0xB7, 0xFD, 0x93, 0x26, 0x36, 0x3F, 0xF7, 0xCC, 0x34, 0xA5, 0xE5, 0xF1, 0x71, 0xD8, 0x31, 0x15,
    0x04, 0xC7, 0x23, 0xC3, 0x18, 0x96, 0x05, 0x9A, 0x07, 0x12, 0x80, 0xE2, 0xEB, 0x27, 0xB2, 0x75,
    0x09, 0x83, 0x2C, 0x1A, 0x1B, 0x6E, 0x5A, 0xA0, 0x52, 0x3B, 0xD6, 0xB3, 0x29, 0xE3, 0x2F, 0x84,
    0x53, 0xD1, 0x00, 0xED, 0x20, 0xFC, 0xB1, 0x5B, 0x6A, 0xCB, 0xBE, 0x39, 0x4A, 0x4C, 0x58, 0xCF,
    0xD0, 0xEF, 0xAA, 0xFB, 0x43, 0x4D, 0x33, 0x85, 0x45, 0xF9, 0x02, 0x7F, 0x50, 0x3C, 0x9F, 0xA8,
    0x51, 0xA3, 0x40, 0x8F, 0x92, 0x9D, 0x38, 0xF5, 0xBC, 0xB6, 0xDA, 0x21, 0x10, 0xFF, 0xF3, 0xD2,
    0xCD, 0x0C, 0x13, 0xEC, 0x5F, 0x97, 0x44, 0x17, 0xC4, 0xA7, 0x7E, 0x3D, 0x64, 0x5D, 0x19, 0x73,
    0x60, 0x81, 0x4F, 0xDC, 0x22, 0x2A, 0x90, 0x88, 0x46, 0xEE, 0xB8, 0x14, 0xDE, 0x5E, 0x0B, 0xDB,
    0xE0, 0x32, 0x3A, 0x0A, 0x49, 0x06, 0x24, 0x5C, 0xC2, 0xD3, 0xAC, 0x62, 0x91, 0x95, 0xE4, 0x79,
    0xE7, 0xC8, 0x37, 0x6D, 0x8D, 0xD5, 0x4E, 0xA9, 0x6C, 0x56, 0xF4, 0xEA, 0x65, 0x7A, 0xAE, 0x08,
    0xBA, 0x78, 0x25, 0x2E, 0x1C, 0xA6, 0xB4, 0xC6, 0xE8, 0xDD, 0x74, 0x1F, 0x4B, 0xBD, 0x8B, 0x8A,
    0x70, 0x3E, 0xB5, 0x66, 0x48, 0x03, 0xF6, 0x0E, 0x61, 0x35, 0x57, 0xB9, 0x86, 0xC1, 0x1D, 0x9E,
    0xE1, 0xF8, 0x98, 0x11, 0x69, 0xD9, 0x8E, 0x94, 0x9B, 0x1E, 0x87, 0xE9, 0xCE, 0x55, 0x28, 0xDF,
    0x8C, 0xA1, 0x89, 0x0D, 0xBF, 0xE6, 0x42, 0x68, 0x41, 0x99, 0x2D, 0x0F, 0xB0, 0x54, 0xBB, 0x16,
];

/// Hardware side-channel protection architecture under evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountermeasureMode {
    /// Standard single-rail 5nm CMOS S-Box + register latch (leaks Hamming weight on power/V_dd rail)
    UnprotectedCmos,
    /// Wave Dynamic Differential Logic (WDDL) dual-rail precharge (constant 128 rising transitions)
    WddlDualRail,
    /// 1st-Order Boolean Masking (`SBox(pt ^ k) ^ m` and `m` evaluated as two independent shares)
    BooleanMasked,
}

impl CountermeasureMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::UnprotectedCmos => "Unprotected 5nm CMOS",
            Self::WddlDualRail => "WDDL Dual-Rail Precharge",
            Self::BooleanMasked => "1st-Order Boolean Masked",
        }
    }

    pub fn slug(&self) -> &'static str {
        match self {
            Self::UnprotectedCmos => "unprotected",
            Self::WddlDualRail => "wddl",
            Self::BooleanMasked => "masked",
        }
    }
}

/// Configuration for a 5nm CMOS side-channel CPA campaign.
#[derive(Debug, Clone)]
pub struct SideChannelConfig {
    pub secret_key: [u8; 16],
    pub num_traces: usize,
    pub target_byte: usize,
    pub mode: CountermeasureMode,
    /// Nominal 5nm supply voltage (default 1.10 V)
    pub vdd_volts: f64,
    /// Effective switched capacitance per S-Box output bit + driver (default 42.0 fF)
    pub c_bit_farads: f64,
    /// Electronic + Johnson-Nyquist measurement noise sigma in picojoules (default 0.08 pJ)
    pub noise_sigma_pj: f64,
    /// Deterministic PRNG seed for reproducible plaintexts, masks, and thermal noise
    pub seed: u64,
}

impl Default for SideChannelConfig {
    fn default() -> Self {
        Self {
            secret_key: DEFAULT_AES128_KEY,
            num_traces: 600,
            target_byte: 0,
            mode: CountermeasureMode::UnprotectedCmos,
            vdd_volts: 1.10,
            c_bit_farads: 42.0e-15,
            noise_sigma_pj: 0.04,
            seed: 0x5EED_CAFE_0800_1337,
        }
    }
}

/// Per-byte CPA recovery result.
#[derive(Debug, Clone)]
pub struct ByteCpaResult {
    pub byte_index: usize,
    pub true_key_byte: u8,
    pub recovered_byte: u8,
    pub recovered_correctly: bool,
    pub true_key_rank: usize,
    pub true_key_abs_r: f64,
    pub max_wrong_abs_r: f64,
    pub margin: f64,
}

/// One checkpoint along the Measurements-to-Disclosure (MTD) curve for `target_byte`.
#[derive(Debug, Clone)]
pub struct MtdPoint {
    pub trace_count: usize,
    pub true_key_abs_r: f64,
    pub max_wrong_abs_r: f64,
    pub recovered_correctly: bool,
}

/// Complete report for one 5nm CPA attack run (all 16 AES-128 key bytes + target-byte spectrum & MTD).
#[derive(Debug, Clone)]
pub struct SideChannelCpaReport {
    pub mode: CountermeasureMode,
    pub num_traces: usize,
    pub target_byte: usize,
    pub true_key_hex: String,
    pub recovered_key_hex: String,
    pub bytes_recovered_correctly: usize,
    pub avg_energy_pj_per_enc: f64,
    pub avg_vdd_droop_mv: f64,
    pub target_byte_result: ByteCpaResult,
    pub target_mtd_traces: Option<usize>,
    pub all_bytes: Vec<ByteCpaResult>,
    /// Absolute Pearson |r| across all 256 key hypotheses `0x00..=0xFF` for `target_byte`
    pub target_hypothesis_abs_r: [f64; 256],
    /// MTD progression curve for `target_byte`
    pub mtd_curve: Vec<MtdPoint>,
}

/// Head-to-head 3-way comparison across Unprotected CMOS, WDDL Dual-Rail, and 1st-Order Boolean Masking.
#[derive(Debug, Clone)]
pub struct ThreeWaySideChannelReport {
    pub unprotected: SideChannelCpaReport,
    pub wddl: SideChannelCpaReport,
    pub masked: SideChannelCpaReport,
    pub wddl_energy_overhead_ratio: f64,
    pub masked_energy_overhead_ratio: f64,
}

/// Parse a 32-hex-char (128-bit) AES key string (optional `0x` prefix / spaces allowed).
pub fn parse_aes128_key_hex(input: &str) -> Result<[u8; 16], String> {
    let cleaned: String = input
        .trim()
        .strip_prefix("0x")
        .or_else(|| input.trim().strip_prefix("0X"))
        .unwrap_or(input.trim())
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != ':')
        .collect();
    if cleaned.len() != 32 {
        return Err(format!(
            "AES-128 key must be exactly 32 hex characters (16 bytes), got {} chars.",
            cleaned.len()
        ));
    }
    let mut key = [0u8; 16];
    for (i, slot) in key.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&cleaned[2 * i..2 * i + 2], 16).map_err(|_| {
            format!(
                "Invalid hex byte at position {}: '{}'",
                i,
                &cleaned[2 * i..2 * i + 2]
            )
        })?;
    }
    Ok(key)
}

pub fn format_key_hex(key: &[u8; 16]) -> String {
    let mut out = String::with_capacity(32);
    for &b in key {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

/// Zero-dependency deterministic SplitMix64 PRNG with Box-Muller Gaussian sampling.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(0x9E37_79B9_7F4A_7C15),
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_uniform_open(&mut self) -> f64 {
        // Strictly in (0, 1) for safe ln() in Box-Muller
        let v = (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64);
        v.clamp(1.0e-12, 1.0 - 1.0e-12)
    }

    fn next_gaussian(&mut self) -> f64 {
        let u1 = self.next_uniform_open();
        let u2 = self.next_uniform_open();
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }
}

/// Run a full 16-byte AES-128 Round-1 5nm CMOS side-channel trace acquisition + 256-hypothesis CPA attack.
pub fn run_sidechannel_cpa(config: &SideChannelConfig) -> SideChannelCpaReport {
    let num_traces = config.num_traces.clamp(16, 4096);
    let target_byte = config.target_byte.min(15);
    let vdd = config.vdd_volts.clamp(0.6, 1.5);
    // Single-bit 0->1 dynamic switching energy in picojoules: E_bit = 0.5 * C * V_dd^2 * 1e12
    let e_bit_pj = 0.5 * config.c_bit_farads * vdd * vdd * 1.0e12;
    let static_base_pj = 0.45; // Constant static leakage baseline per cycle (pJ)

    let mut pt_rng = SplitMix64::new(config.seed);
    let mut mask_rng = SplitMix64::new(config.seed ^ 0xA5A5_5A5A_1234_5678);
    let mut noise_rng = SplitMix64::new(config.seed ^ 0xF00D_BEEF_9988_7766);

    let mut plaintexts: Vec<[u8; 16]> = Vec::with_capacity(num_traces);
    let mut trace_energy_pj: Vec<f64> = Vec::with_capacity(num_traces);
    let mut sum_energy_pj = 0.0_f64;
    let mut sum_droop_mv = 0.0_f64;

    for _ in 0..num_traces {
        let mut pt = [0u8; 16];
        let lo = pt_rng.next_u64();
        let hi = pt_rng.next_u64();
        pt[0..8].copy_from_slice(&lo.to_le_bytes());
        pt[8..16].copy_from_slice(&hi.to_le_bytes());

        // Evaluate 5nm switching transitions for all 16 AES-128 SubBytes outputs
        let switched_bits: u32 = match config.mode {
            CountermeasureMode::UnprotectedCmos => {
                let mut hw = 0u32;
                for b in 0..16 {
                    let sbox_out = AES_SBOX[(pt[b] ^ config.secret_key[b]) as usize];
                    hw += sbox_out.count_ones();
                }
                hw
            }
            CountermeasureMode::WddlDualRail => {
                // Every bit b_i -> (b_i, !b_i) has exact popcount 1 after precharge (0,0):
                // 16 bytes * 8 bits = 128 constant rising transitions regardless of key or plaintext!
                let mut hw = 0u32;
                for b in 0..16 {
                    let sbox_out = AES_SBOX[(pt[b] ^ config.secret_key[b]) as usize];
                    let dual_true = sbox_out;
                    let dual_false = !sbox_out;
                    hw += dual_true.count_ones() + dual_false.count_ones();
                }
                hw
            }
            CountermeasureMode::BooleanMasked => {
                let m_lo = mask_rng.next_u64().to_le_bytes();
                let m_hi = mask_rng.next_u64().to_le_bytes();
                let mut hw = 0u32;
                for b in 0..16 {
                    let mask = if b < 8 { m_lo[b] } else { m_hi[b - 8] };
                    let sbox_out = AES_SBOX[(pt[b] ^ config.secret_key[b]) as usize];
                    let share_a = sbox_out ^ mask;
                    let share_b = mask;
                    hw += share_a.count_ones() + share_b.count_ones();
                }
                hw
            }
        };

        let dyn_pj = (switched_bits as f64) * e_bit_pj;
        let noise_pj = noise_rng.next_gaussian() * config.noise_sigma_pj.max(0.0);
        let measured_pj = (static_base_pj + dyn_pj + noise_pj).max(0.01);

        // Coupled 5nm PDN V_dd droop estimate over 238 ps clock cycle (R_eff ~ 1.5 mOhm, L_eff ~ 18 pH)
        let i_avg_a = (measured_pj * 1.0e-12) / (238.095e-12 * vdd);
        let droop_mv = (i_avg_a * 0.0015 + (i_avg_a / 238.095e-12) * 18.0e-12) * 1000.0;

        sum_energy_pj += measured_pj;
        sum_droop_mv += droop_mv;
        plaintexts.push(pt);
        trace_energy_pj.push(measured_pj);
    }

    // Run 256-hypothesis Pearson CPA on every byte 0..16
    let mut all_bytes = Vec::with_capacity(16);
    let mut recovered_key = [0u8; 16];
    let mut target_hypothesis_abs_r = [0.0_f64; 256];

    for b in 0..16 {
        let (res, spectrum) = analyze_byte_cpa(
            b,
            config.secret_key[b],
            &plaintexts,
            &trace_energy_pj,
            num_traces,
        );
        recovered_key[b] = res.recovered_byte;
        if b == target_byte {
            target_hypothesis_abs_r = spectrum;
        }
        all_bytes.push(res);
    }

    let bytes_recovered_correctly = all_bytes.iter().filter(|r| r.recovered_correctly).count();
    let target_byte_result = all_bytes[target_byte].clone();

    // Build Measurements-to-Disclosure (MTD) curve for `target_byte`
    let step = ((num_traces as f64) / 24.0).ceil().max(4.0) as usize;
    let mut checkpoints: Vec<usize> = (10..num_traces).step_by(step).collect();
    if checkpoints.last().copied() != Some(num_traces) {
        checkpoints.push(num_traces);
    }
    let mut mtd_curve = Vec::with_capacity(checkpoints.len());
    for &n in &checkpoints {
        let (r, _) = analyze_byte_cpa(
            target_byte,
            config.secret_key[target_byte],
            &plaintexts,
            &trace_energy_pj,
            n,
        );
        mtd_curve.push(MtdPoint {
            trace_count: n,
            true_key_abs_r: r.true_key_abs_r,
            max_wrong_abs_r: r.max_wrong_abs_r,
            recovered_correctly: r.recovered_correctly,
        });
    }

    // Determine exact MTD: smallest checkpoint after which true key stays strictly #1 to the end
    let mut target_mtd_traces = None;
    if mtd_curve.last().is_some_and(|p| p.recovered_correctly) {
        let mut first_stable = mtd_curve.len() - 1;
        while first_stable > 0 && mtd_curve[first_stable - 1].recovered_correctly {
            first_stable -= 1;
        }
        target_mtd_traces = Some(mtd_curve[first_stable].trace_count);
    }

    SideChannelCpaReport {
        mode: config.mode,
        num_traces,
        target_byte,
        true_key_hex: format_key_hex(&config.secret_key),
        recovered_key_hex: format_key_hex(&recovered_key),
        bytes_recovered_correctly,
        avg_energy_pj_per_enc: sum_energy_pj / (num_traces as f64),
        avg_vdd_droop_mv: sum_droop_mv / (num_traces as f64),
        target_byte_result,
        target_mtd_traces,
        all_bytes,
        target_hypothesis_abs_r,
        mtd_curve,
    }
}

/// Run a head-to-head 3-way CPA security & energy comparison across Unprotected CMOS,
/// WDDL Dual-Rail Precharge, and 1st-Order Boolean Masking.
pub fn run_three_way_cpa_comparison(base_config: &SideChannelConfig) -> ThreeWaySideChannelReport {
    let mut c_unp = base_config.clone();
    c_unp.mode = CountermeasureMode::UnprotectedCmos;
    let unprotected = run_sidechannel_cpa(&c_unp);

    let mut c_wddl = base_config.clone();
    c_wddl.mode = CountermeasureMode::WddlDualRail;
    let wddl = run_sidechannel_cpa(&c_wddl);

    let mut c_mask = base_config.clone();
    c_mask.mode = CountermeasureMode::BooleanMasked;
    let masked = run_sidechannel_cpa(&c_mask);

    let base_e = unprotected.avg_energy_pj_per_enc.max(1.0e-9);
    let wddl_energy_overhead_ratio = wddl.avg_energy_pj_per_enc / base_e;
    let masked_energy_overhead_ratio = masked.avg_energy_pj_per_enc / base_e;

    ThreeWaySideChannelReport {
        unprotected,
        wddl,
        masked,
        wddl_energy_overhead_ratio,
        masked_energy_overhead_ratio,
    }
}

fn analyze_byte_cpa(
    byte_index: usize,
    true_key: u8,
    plaintexts: &[[u8; 16]],
    traces: &[f64],
    count: usize,
) -> (ByteCpaResult, [f64; 256]) {
    let n = count.min(plaintexts.len()).min(traces.len());
    let n_f = n as f64;

    let mean_p = traces[..n].iter().sum::<f64>() / n_f;
    let mut var_p = 0.0_f64;
    for &p in &traces[..n] {
        let dp = p - mean_p;
        var_p += dp * dp;
    }

    let mut spectrum = [0.0_f64; 256];
    let mut best_guess = 0u8;
    let mut best_r = -1.0_f64;
    let mut max_wrong_r = 0.0_f64;

    for guess in 0u16..256u16 {
        let g = guess as u8;
        let mut sum_h = 0.0_f64;
        for pt in &plaintexts[..n] {
            sum_h += AES_SBOX[(pt[byte_index] ^ g) as usize].count_ones() as f64;
        }
        let mean_h = sum_h / n_f;

        let mut cov = 0.0_f64;
        let mut var_h = 0.0_f64;
        for t in 0..n {
            let dh =
                (AES_SBOX[(plaintexts[t][byte_index] ^ g) as usize].count_ones() as f64) - mean_h;
            let dp = traces[t] - mean_p;
            cov += dh * dp;
            var_h += dh * dh;
        }

        let denom = (var_h * var_p).sqrt();
        let abs_r = if denom > 1.0e-18 {
            (cov / denom).abs()
        } else {
            0.0
        };
        spectrum[g as usize] = abs_r;

        if abs_r > best_r {
            best_r = abs_r;
            best_guess = g;
        }
        if g != true_key && abs_r > max_wrong_r {
            max_wrong_r = abs_r;
        }
    }

    let true_r = spectrum[true_key as usize];
    let true_rank = 1 + spectrum
        .iter()
        .enumerate()
        .filter(|&(idx, &r)| idx != true_key as usize && r > true_r)
        .count();

    (
        ByteCpaResult {
            byte_index,
            true_key_byte: true_key,
            recovered_byte: best_guess,
            recovered_correctly: best_guess == true_key && true_r > max_wrong_r,
            true_key_rank: true_rank,
            true_key_abs_r: true_r,
            max_wrong_abs_r: max_wrong_r,
            margin: true_r - max_wrong_r,
        },
        spectrum,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aes_sbox_is_bijective_and_matches_fips197_reference() {
        assert_eq!(AES_SBOX[0x00], 0x63);
        assert_eq!(AES_SBOX[0x53], 0xED);
        assert_eq!(AES_SBOX[0xFF], 0x16);

        let mut seen = [false; 256];
        for &v in &AES_SBOX {
            assert!(!seen[v as usize], "Duplicate S-Box output 0x{:02X}", v);
            seen[v as usize] = true;
        }
    }

    #[test]
    fn test_three_way_cpa_recovers_full_aes128_on_unprotected_and_fails_on_wddl_and_masked() {
        let cfg = SideChannelConfig {
            secret_key: DEFAULT_AES128_KEY,
            num_traces: 800,
            target_byte: 0,
            noise_sigma_pj: 0.04,
            ..SideChannelConfig::default()
        };

        let cmp = run_three_way_cpa_comparison(&cfg);

        // 1. Unprotected 5nm CMOS leaks the ENTIRE 128-bit AES key (16/16 bytes)!
        assert_eq!(
            cmp.unprotected.bytes_recovered_correctly, 16,
            "Expected CPA to recover all 16/16 AES-128 key bytes on Unprotected 5nm CMOS (got {}/16)",
            cmp.unprotected.bytes_recovered_correctly
        );
        assert_eq!(
            cmp.unprotected.recovered_key_hex,
            "2b7e151628aed2a6abf7158809cf4f3c"
        );
        assert!(cmp.unprotected.target_byte_result.margin > 0.05);
        assert!(cmp.unprotected.target_mtd_traces.is_some());

        // 2. WDDL Dual-Rail Precharge collapses CPA correlation completely (0/16 bytes!)
        assert!(
            cmp.wddl.bytes_recovered_correctly <= 1,
            "WDDL Dual-Rail must defeat 1st-order CPA (got {}/16 recovered)",
            cmp.wddl.bytes_recovered_correctly
        );
        assert!(
            cmp.wddl.target_byte_result.true_key_abs_r
                < cmp.unprotected.target_byte_result.true_key_abs_r,
            "WDDL correlation must drop sharply vs unprotected"
        );

        // 3. 1st-Order Boolean Masking defeats 1st-order CPA (random guessing ~1/256 per byte)
        assert!(
            cmp.masked.bytes_recovered_correctly <= 1,
            "1st-Order Boolean Masking must defeat 1st-order CPA (got {}/16 recovered)",
            cmp.masked.bytes_recovered_correctly
        );
        // Both countermeasures honestly pay ~1.7x-2.0x dynamic switching energy overhead!
        assert!(cmp.wddl_energy_overhead_ratio > 1.5);
        assert!(cmp.masked_energy_overhead_ratio > 1.5);
    }
}
