//! Grounded 5nm Weight-Stationary Systolic AI / Tensor Core Engine (`v1.6.0`).
//!
//! Simulates a cycle-accurate `N x N` Weight-Stationary INT8xINT8->INT32 saturating
//! systolic array with skewed wavefront propagation, on-chip SRAM tiling vs. naive
//! DRAM-streaming A/B Roofline comparison, FlashAttention-style tiled Transformer
//! attention (`Q * K^T * V`), 5nm PDN `V_dd` droop, and 2D per-PE thermal diffusion.
//!
//! Zero external crates.io dependencies. Bit-exact against independent schoolbook
//! INT32 reference GEMM and untiled attention (`max_abs_error == 0`).

use std::fmt::Write as _;

/// Nominal 5nm supply voltage (V) matching `thermo_cmos5.lib`.
pub const SYSTOLIC_VDD_NOMINAL_V: f64 = 0.75;
/// Target 5nm clock frequency (4.20 GHz, period 238.1 ps).
pub const SYSTOLIC_CLOCK_HZ: f64 = 4.20e9;
/// 5nm INT8xINT8->INT32 MAC dynamic switching energy (pJ/MAC).
pub const ENERGY_5NM_MAC_PJ: f64 = 0.065;
/// On-chip 5nm SRAM access energy (pJ/byte).
pub const ENERGY_5NM_SRAM_PJ_PER_BYTE: f64 = 0.45;
/// Off-chip HBM3 / DRAM access energy (pJ/byte).
pub const ENERGY_DRAM_PJ_PER_BYTE: f64 = 14.0;
/// Effective per-slice HBM/DRAM bandwidth for Roofline modeling (GB/s).
pub const DRAM_BANDWIDTH_GBPS: f64 = 128.0;
/// Ambient heat-sink base temperature (°C).
pub const AMBIENT_TEMP_C: f64 = 35.0;

/// Supported systolic accelerator workloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystolicWorkload {
    /// Quantized INT8xINT8->INT32 GEMM (`C = A * B`) A/B (Tiled SRAM vs. Naive DRAM).
    CompareGemm,
    /// Quantized INT8xINT8->INT32 GEMM only (Tiled WS Systolic focus).
    Gemm,
    /// FlashAttention-style tiled integer Transformer attention (`O = Attn(Q * K^T) * V`).
    TiledAttention,
}

impl SystolicWorkload {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CompareGemm => "compare",
            Self::Gemm => "gemm",
            Self::TiledAttention => "attention",
        }
    }

    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "gemm" => Self::Gemm,
            "attention" | "attn" | "flash" | "transformer" => Self::TiledAttention,
            _ => Self::CompareGemm,
        }
    }
}

/// Configuration for a 5nm Systolic AI simulation run.
#[derive(Debug, Clone)]
pub struct SystolicConfig {
    pub workload: SystolicWorkload,
    /// Systolic array edge dimension `N` (`4`, `8`, or `16`).
    pub array_dim: usize,
    /// Square matrix / sequence dimension (`16..=64`, rounded up to a multiple of `array_dim`).
    pub matrix_dim: usize,
    /// On-chip SRAM capacity budget in KB.
    pub sram_kb: usize,
    /// Deterministic PRNG seed for quantized INT8 weights/activations.
    pub seed: u64,
}

impl Default for SystolicConfig {
    fn default() -> Self {
        Self {
            workload: SystolicWorkload::CompareGemm,
            array_dim: 8,
            matrix_dim: 32,
            sram_kb: 256,
            seed: 0x5157_011C_0001_0600,
        }
    }
}

impl SystolicConfig {
    /// Normalize configuration into safe, valid hardware dimensions.
    pub fn sanitized(&self) -> Self {
        let array_dim = match self.array_dim {
            0..=5 => 4,
            6..=11 => 8,
            _ => 16,
        };
        let clamped_m = self.matrix_dim.clamp(array_dim, 64);
        let matrix_dim = clamped_m.div_ceil(array_dim) * array_dim;
        let sram_kb = self.sram_kb.clamp(16, 4096);
        Self {
            workload: self.workload,
            array_dim,
            matrix_dim,
            sram_kb,
            seed: self.seed,
        }
    }
}

/// Exact saturating INT32 clamp matching Lean 4 `satInt32` and Verilog `systolic_mac_pe.v`.
#[inline]
pub fn sat_i32(x: i64) -> i32 {
    if x > i32::MAX as i64 {
        i32::MAX
    } else if x < i32::MIN as i64 {
        i32::MIN
    } else {
        x as i32
    }
}

/// Single Weight-Stationary PE MAC operation matching Lean 4 `systolicMacStep`.
#[inline]
pub fn systolic_mac_step(act: i8, weight: i8, psum: i32) -> i32 {
    let prod = (act as i64) * (weight as i64);
    sat_i32((psum as i64) + prod)
}

/// Per-cycle wavefront, PDN voltage droop, and 2D per-PE thermal snapshot.
#[derive(Debug, Clone)]
pub struct SystolicWavefrontFrame {
    pub cycle: usize,
    pub phase: &'static str,
    pub active_pes: usize,
    pub zero_gated_pes: usize,
    pub utilization_pct: f64,
    pub vdd_volts: f64,
    pub power_watts: f64,
    pub peak_temp_c: f64,
    /// Flat `array_dim * array_dim` activity map: 0=idle, 1=zero-gated/load, 2=active MAC.
    pub pe_state: Vec<u8>,
    /// Flat `array_dim * array_dim` PE temperatures (°C).
    pub pe_temp_c: Vec<f64>,
    /// Flat `array_dim * array_dim` live partial sums flowing South.
    pub pe_psum: Vec<i32>,
}

/// Roofline, memory traffic, and 5nm thermodynamic metrics for a single dataflow strategy.
#[derive(Debug, Clone)]
pub struct SystolicDataflowMetrics {
    pub label: String,
    pub total_macs: u64,
    pub total_ops: u64,
    pub total_cycles: u64,
    pub dram_bytes: u64,
    pub sram_bytes: u64,
    pub arithmetic_intensity_ops_per_byte: f64,
    pub peak_tops: f64,
    pub effective_tops: f64,
    pub roofline_ceiling_tops: f64,
    pub roofline_regime: &'static str,
    pub compute_pj_per_mac: f64,
    pub sram_pj_per_mac: f64,
    pub dram_pj_per_mac: f64,
    pub total_pj_per_mac: f64,
    pub total_energy_uj: f64,
    pub avg_power_watts: f64,
    pub peak_power_watts: f64,
    pub tops_per_watt: f64,
    pub min_vdd_volts: f64,
    pub peak_temp_c: f64,
}

/// Bit-exact verification summary for GEMM and Tiled Transformer Attention.
#[derive(Debug, Clone)]
pub struct SystolicVerificationSummary {
    pub gemm_exact_elements: usize,
    pub gemm_total_elements: usize,
    pub gemm_max_abs_error: i64,
    pub gemm_bit_exact: bool,
    pub gemm_sample_checksum: i64,
    pub attention_executed: bool,
    pub attention_exact_elements: usize,
    pub attention_total_elements: usize,
    pub attention_max_abs_error: i64,
    pub attention_bit_exact: bool,
    pub attention_sram_score_bytes_saved: u64,
    pub attention_dram_reduction_factor: f64,
}

/// Complete report returned by `run_systolic_simulation`.
#[derive(Debug, Clone)]
pub struct SystolicSimulationReport {
    pub config: SystolicConfig,
    pub tiled_sram: SystolicDataflowMetrics,
    pub naive_dram: SystolicDataflowMetrics,
    pub dram_reduction_factor: f64,
    pub energy_reduction_factor: f64,
    pub speedup_factor: f64,
    pub zero_skip_savings_pct: f64,
    pub verification: SystolicVerificationSummary,
    pub wavefront_frames: Vec<SystolicWavefrontFrame>,
}

/// Deterministic XorShift64* PRNG for reproducible INT8 tensors.
struct DetRng {
    state: u64,
}

impl DetRng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Generate quantized INT8 value in `[-64, 63]` with ~25% structural sparsity (zeros).
    fn next_quant_i8(&mut self) -> i8 {
        let r = self.next_u64();
        if (r & 0x3) == 0 {
            0
        } else {
            let v = ((r >> 8) & 0x7F) as i32 - 64;
            v as i8
        }
    }
}

/// Independent golden $O(M \cdot N \cdot K)$ schoolbook saturating INT32 GEMM.
pub fn schoolbook_gemm_i8_to_i32(a: &[i8], b: &[i8], m: usize, k: usize, n: usize) -> Vec<i32> {
    let mut c = vec![0i32; m * n];
    for i in 0..m {
        for j in 0..n {
            let mut acc: i32 = 0;
            for p in 0..k {
                acc = systolic_mac_step(a[i * k + p], b[p * n + j], acc);
            }
            c[i * n + j] = acc;
        }
    }
    c
}

/// Cycle-accurate `array_dim x array_dim` Weight-Stationary Systolic Tile execution.
///
/// Streams activations East and partial sums South with exact hardware skew,
/// returning the `array_dim x array_dim` output tile, active/zero-gated MAC counts,
/// and optional per-cycle wavefront + 5nm thermal/PDN frames.
#[allow(clippy::too_many_arguments)]
fn execute_ws_systolic_tile(
    a_mat: &[i8],
    b_mat: &[i8],
    c_mat: &mut [i32],
    m_dim: usize,
    k_dim: usize,
    n_dim: usize,
    m0: usize,
    n0: usize,
    k0: usize,
    arr: usize,
    record_frames: bool,
    pe_temps: &mut [f64],
    prev_active_pes: &mut usize,
    min_vdd: &mut f64,
    peak_power: &mut f64,
    peak_temp: &mut f64,
    frames_out: &mut Vec<SystolicWavefrontFrame>,
) -> (u64, u64, u64) {
    // 1. Load stationary weights W[r][c] = B[k0 + r][n0 + c] into the N x N array.
    let mut weights = vec![0i8; arr * arr];
    for r in 0..arr {
        for c in 0..arr {
            weights[r * arr + c] = b_mat[(k0 + r) * n_dim + (n0 + c)];
        }
    }

    // Weight preload takes `arr` cycles (streaming rows into stationary weight latches).
    let mut total_cycles: u64 = 0;
    let mut active_macs: u64 = 0;
    let mut zero_gated_macs: u64 = 0;

    let pe_count = arr * arr;
    let pe_dyn_power_w = ENERGY_5NM_MAC_PJ * 1e-12 * SYSTOLIC_CLOCK_HZ; // W per active MAC PE
    let base_leak_per_pe_w = 0.00018; // 0.18 mW at 35°C

    // Helper to step thermal & PDN model by one cycle.
    let mut step_physics = |cycle_idx: usize,
                            phase: &'static str,
                            active_now: usize,
                            zgated_now: usize,
                            pe_state: Vec<u8>,
                            pe_psum: Vec<i32>| {
        // Dynamic + temperature-dependent leakage power
        let mut total_p_w = 0.0f64;
        let mut next_temps = pe_temps.to_vec();

        for r in 0..arr {
            for c in 0..arr {
                let idx = r * arr + c;
                let t_c = pe_temps[idx];
                let leak_w = base_leak_per_pe_w * (0.032 * (t_c - AMBIENT_TEMP_C)).exp();
                let dyn_w = match pe_state[idx] {
                    2 => pe_dyn_power_w * 3.8,  // MAC + local latch + clock tree
                    1 => pe_dyn_power_w * 0.45, // weight latch or clock-gated
                    _ => pe_dyn_power_w * 0.08, // idle clock spine
                };
                let pe_p = dyn_w + leak_w;
                total_p_w += pe_p;

                // 2D lateral heat diffusion + vertical sink dissipation (scaled for visible steady-state delta)
                let mut neigh_sum = 0.0f64;
                let mut neigh_cnt = 0.0f64;
                if r > 0 {
                    neigh_sum += pe_temps[(r - 1) * arr + c];
                    neigh_cnt += 1.0;
                }
                if r + 1 < arr {
                    neigh_sum += pe_temps[(r + 1) * arr + c];
                    neigh_cnt += 1.0;
                }
                if c > 0 {
                    neigh_sum += pe_temps[r * arr + (c - 1)];
                    neigh_cnt += 1.0;
                }
                if c + 1 < arr {
                    neigh_sum += pe_temps[r * arr + (c + 1)];
                    neigh_cnt += 1.0;
                }
                let avg_neigh = if neigh_cnt > 0.0 {
                    neigh_sum / neigh_cnt
                } else {
                    t_c
                };
                // Thermal rise scaled to represent sustained burst thermal equilibrium (~42-78°C on 5nm die)
                let r_th_eff = 2400.0; // °C/W per micro-PE thermal cell
                let t_target = AMBIENT_TEMP_C + pe_p * r_th_eff;
                let alpha_sink = 0.14;
                let alpha_lat = 0.22;
                let t_new = t_c + alpha_sink * (t_target - t_c) + alpha_lat * (avg_neigh - t_c);
                next_temps[idx] = t_new;
                if t_new > *peak_temp {
                    *peak_temp = t_new;
                }
            }
        }
        pe_temps.copy_from_slice(&next_temps);

        // 5nm PDN IR + L*di/dt voltage droop
        let i_load = total_p_w / SYSTOLIC_VDD_NOMINAL_V;
        let di = (active_now as f64 - *prev_active_pes as f64).abs()
            * (pe_dyn_power_w * 3.8 / SYSTOLIC_VDD_NOMINAL_V);
        let r_pdn_ohm = 0.018 / ((arr as f64 / 4.0).sqrt());
        let l_eff_ohm = 0.032; // effective L / dt transient impedance
        let droop_v = (i_load * r_pdn_ohm + di * l_eff_ohm).min(0.085);
        let vdd = (SYSTOLIC_VDD_NOMINAL_V - droop_v).max(0.65);

        if vdd < *min_vdd {
            *min_vdd = vdd;
        }
        if total_p_w > *peak_power {
            *peak_power = total_p_w;
        }
        *prev_active_pes = active_now;

        if record_frames {
            let max_t = pe_temps.iter().copied().fold(AMBIENT_TEMP_C, f64::max);
            frames_out.push(SystolicWavefrontFrame {
                cycle: cycle_idx,
                phase,
                active_pes: active_now,
                zero_gated_pes: zgated_now,
                utilization_pct: 100.0 * (active_now as f64) / (pe_count as f64),
                vdd_volts: vdd,
                power_watts: total_p_w,
                peak_temp_c: max_t,
                pe_state,
                pe_temp_c: pe_temps.to_vec(),
                pe_psum,
            });
        }
    };

    // Weight-load phase (`arr` cycles)
    for w_cyc in 0..arr {
        let mut st = vec![0u8; pe_count];
        for c in 0..arr {
            st[w_cyc * arr + c] = 1;
        }
        step_physics(
            total_cycles as usize,
            "WEIGHT_LOAD",
            0,
            arr,
            st,
            vec![0i32; pe_count],
        );
        total_cycles += 1;
    }

    // Skewed systolic wavefront propagation:
    // At wavefront cycle `t` (0 .. 3*arr - 2):
    // PE(r, c) processes batch row `m = t - r - c` when `0 <= m < arr`.
    // Activation A[m0 + m][k0 + r] arrives at PE(r, c) from the West at cycle `t = m + r + c`.
    // Partial sum for (m, c) enters top row r=0 at `t = m + c` with 0,
    // propagates South one row per cycle, and exits bottom row r = arr - 1 at `t = m + (arr - 1) + c`!
    let mut act_reg = vec![0i8; pe_count];
    let mut psum_reg = vec![0i32; pe_count];
    let mut valid_reg = vec![false; pe_count];

    let wave_cycles = 3 * arr - 2;
    for t in 0..wave_cycles {
        let mut next_act = vec![0i8; pe_count];
        let mut next_psum = vec![0i32; pe_count];
        let mut next_valid = vec![false; pe_count];
        let mut pe_state = vec![0u8; pe_count];
        let mut active_now = 0usize;
        let mut zgated_now = 0usize;

        for r in 0..arr {
            for c in 0..arr {
                let idx = r * arr + c;

                // Activation enters from West edge (c == 0) skewed by row `r`, else from left PE (r, c-1)
                let (act_in, a_valid) = if c == 0 {
                    if t >= r && (t - r) < arr {
                        let m_local = t - r;
                        (a_mat[(m0 + m_local) * k_dim + (k0 + r)], true)
                    } else {
                        (0i8, false)
                    }
                } else {
                    let left = r * arr + (c - 1);
                    (act_reg[left], valid_reg[left])
                };

                // Partial sum enters from North edge (r == 0) as 0, else from upper PE (r-1, c)
                let psum_in = if r == 0 {
                    0i32
                } else {
                    psum_reg[(r - 1) * arr + c]
                };

                let w = weights[idx];
                if a_valid {
                    let out_p = systolic_mac_step(act_in, w, psum_in);
                    next_act[idx] = act_in;
                    next_psum[idx] = out_p;
                    next_valid[idx] = true;

                    if act_in == 0 || w == 0 {
                        pe_state[idx] = 1; // zero-gated!
                        zgated_now += 1;
                        zero_gated_macs += 1;
                    } else {
                        pe_state[idx] = 2; // active switching MAC
                        active_now += 1;
                        active_macs += 1;
                    }

                    // Bottom row drains completed partial dot product for (m_local, c)
                    if r == arr - 1 {
                        let m_local = t - r - c;
                        let out_idx = (m0 + m_local) * n_dim + (n0 + c);
                        c_mat[out_idx] = sat_i32((c_mat[out_idx] as i64) + (out_p as i64));
                    }
                }
            }
        }

        act_reg = next_act;
        psum_reg = next_psum;
        valid_reg = next_valid;

        step_physics(
            total_cycles as usize,
            "WAVEFRONT_MAC",
            active_now,
            zgated_now,
            pe_state,
            psum_reg.clone(),
        );
        total_cycles += 1;
    }

    // 2-cycle hardware pipeline drain matching `systolic_mac_pe.v` 2-stage pipeline
    for _ in 0..2 {
        step_physics(
            total_cycles as usize,
            "PIPELINE_DRAIN",
            0,
            0,
            vec![0u8; pe_count],
            vec![0i32; pe_count],
        );
        total_cycles += 1;
    }

    let _ = m_dim; // used via m0 bounds
    (total_cycles, active_macs, zero_gated_macs)
}

/// Run tiled Weight-Stationary Systolic GEMM (`C = A * B`), returning output matrix
/// plus exact cycle/MAC/thermal/PDN statistics and optional wavefront frames.
#[allow(clippy::too_many_arguments)]
fn run_ws_systolic_gemm(
    a_mat: &[i8],
    b_mat: &[i8],
    m: usize,
    k: usize,
    n: usize,
    arr: usize,
    capture_first_tile_frames: bool,
) -> (
    Vec<i32>,
    u64,
    u64,
    u64,
    f64,
    f64,
    f64,
    Vec<SystolicWavefrontFrame>,
) {
    let mut c_mat = vec![0i32; m * n];
    let mut total_cycles = 0u64;
    let mut active_macs = 0u64;
    let mut zero_gated_macs = 0u64;
    let mut pe_temps = vec![AMBIENT_TEMP_C; arr * arr];
    let mut prev_active = 0usize;
    let mut min_vdd = SYSTOLIC_VDD_NOMINAL_V;
    let mut peak_power = 0.0f64;
    let mut peak_temp = AMBIENT_TEMP_C;
    let mut frames = Vec::new();
    let mut first_tile = true;

    for m0 in (0..m).step_by(arr) {
        for n0 in (0..n).step_by(arr) {
            for k0 in (0..k).step_by(arr) {
                let record = capture_first_tile_frames && first_tile;
                let (cyc, act, zg) = execute_ws_systolic_tile(
                    a_mat,
                    b_mat,
                    &mut c_mat,
                    m,
                    k,
                    n,
                    m0,
                    n0,
                    k0,
                    arr,
                    record,
                    &mut pe_temps,
                    &mut prev_active,
                    &mut min_vdd,
                    &mut peak_power,
                    &mut peak_temp,
                    &mut frames,
                );
                total_cycles += cyc;
                active_macs += act;
                zero_gated_macs += zg;
                first_tile = false;
            }
        }
    }

    (
        c_mat,
        total_cycles,
        active_macs,
        zero_gated_macs,
        min_vdd,
        peak_power,
        peak_temp,
        frames,
    )
}

/// Integer quantized scaled attention score activation (`S -> P in [0, 127]`).
#[inline]
fn quant_attention_prob(score_i32: i32) -> i8 {
    // Deterministic monotonic scaled ReLU-exp surrogate keeping INT8 dynamic range cleanly bounded
    let shifted = (score_i32 >> 7) + 16;
    shifted.clamp(0, 127) as i8
}

/// Transpose an `r x c` row-major INT8 matrix into `c x r`.
fn transpose_i8(src: &[i8], rows: usize, cols: usize) -> Vec<i8> {
    let mut out = vec![0i8; rows * cols];
    for r in 0..rows {
        for c in 0..cols {
            out[c * rows + r] = src[r * cols + c];
        }
    }
    out
}

/// Run FlashAttention-style SRAM-tiled Transformer attention (`O = Attn(Q * K^T) * V`)
/// on the Weight-Stationary Systolic Array, verified bit-exact against untiled schoolbook attention.
fn run_tiled_transformer_attention(
    seq_len: usize,
    head_dim: usize,
    arr: usize,
    seed: u64,
) -> (usize, usize, i64, u64, f64, u64, u64, u64) {
    let mut rng = DetRng::new(seed ^ 0xA77E_4710_0000_0001);
    let q: Vec<i8> = (0..seq_len * head_dim)
        .map(|_| rng.next_quant_i8())
        .collect();
    let k: Vec<i8> = (0..seq_len * head_dim)
        .map(|_| rng.next_quant_i8())
        .collect();
    let v: Vec<i8> = (0..seq_len * head_dim)
        .map(|_| rng.next_quant_i8())
        .collect();

    // 1. Untiled golden reference: materialize full S x S score matrix S = Q * K^T, quantize P, then O = P * V.
    let kt = transpose_i8(&k, seq_len, head_dim);
    let golden_scores = schoolbook_gemm_i8_to_i32(&q, &kt, seq_len, head_dim, seq_len);
    let golden_p: Vec<i8> = golden_scores
        .iter()
        .map(|&s| quant_attention_prob(s))
        .collect();
    let golden_o = schoolbook_gemm_i8_to_i32(&golden_p, &v, seq_len, seq_len, head_dim);

    // 2. FlashAttention-style block-tiled execution on the WS Systolic Array:
    // Never materializes S x S score matrix in DRAM — processes B x B score tiles directly in SRAM!
    let mut tiled_o = vec![0i32; seq_len * head_dim];
    let mut attn_cycles = 0u64;
    let mut attn_active_macs = 0u64;
    let mut attn_zg_macs = 0u64;

    let mut dummy_temps = vec![AMBIENT_TEMP_C; arr * arr];
    let mut dummy_prev = 0usize;
    let mut dummy_vdd = SYSTOLIC_VDD_NOMINAL_V;
    let mut dummy_pwr = 0.0f64;
    let mut dummy_temp = AMBIENT_TEMP_C;
    let mut dummy_frames = Vec::new();

    for q_blk in (0..seq_len).step_by(arr) {
        // Extract Q block (arr x head_dim)
        let mut q_tile = vec![0i8; arr * head_dim];
        for r in 0..arr {
            q_tile[r * head_dim..(r + 1) * head_dim]
                .copy_from_slice(&q[(q_blk + r) * head_dim..(q_blk + r + 1) * head_dim]);
        }

        for kv_blk in (0..seq_len).step_by(arr) {
            // Extract K^T block (head_dim x arr)
            let mut kt_tile = vec![0i8; head_dim * arr];
            for d in 0..head_dim {
                for c in 0..arr {
                    kt_tile[d * arr + c] = k[(kv_blk + c) * head_dim + d];
                }
            }

            // S_blk (arr x arr) = Q_tile * K^T_tile inside on-chip SRAM
            let mut s_blk = vec![0i32; arr * arr];
            for d0 in (0..head_dim).step_by(arr) {
                let (cyc, act, zg) = execute_ws_systolic_tile(
                    &q_tile,
                    &kt_tile,
                    &mut s_blk,
                    arr,
                    head_dim,
                    arr,
                    0,
                    0,
                    d0,
                    arr,
                    false,
                    &mut dummy_temps,
                    &mut dummy_prev,
                    &mut dummy_vdd,
                    &mut dummy_pwr,
                    &mut dummy_temp,
                    &mut dummy_frames,
                );
                attn_cycles += cyc;
                attn_active_macs += act;
                attn_zg_macs += zg;
            }

            // Quantize S_blk -> P_blk (arr x arr) directly in SRAM (zero DRAM write!)
            let p_blk: Vec<i8> = s_blk.iter().map(|&s| quant_attention_prob(s)).collect();

            // Accumulate O[q_blk..q_blk+arr, :] += P_blk * V[kv_blk..kv_blk+arr, :]
            let mut v_tile = vec![0i8; arr * head_dim];
            for r in 0..arr {
                v_tile[r * head_dim..(r + 1) * head_dim]
                    .copy_from_slice(&v[(kv_blk + r) * head_dim..(kv_blk + r + 1) * head_dim]);
            }

            for d0 in (0..head_dim).step_by(arr) {
                let mut o_part = vec![0i32; arr * head_dim];
                let (cyc, act, zg) = execute_ws_systolic_tile(
                    &p_blk,
                    &v_tile,
                    &mut o_part,
                    arr,
                    arr,
                    head_dim,
                    0,
                    d0,
                    0,
                    arr,
                    false,
                    &mut dummy_temps,
                    &mut dummy_prev,
                    &mut dummy_vdd,
                    &mut dummy_pwr,
                    &mut dummy_temp,
                    &mut dummy_frames,
                );
                attn_cycles += cyc;
                attn_active_macs += act;
                attn_zg_macs += zg;

                for r in 0..arr {
                    for c in 0..arr {
                        let dst = (q_blk + r) * head_dim + (d0 + c);
                        tiled_o[dst] = sat_i32(
                            (tiled_o[dst] as i64) + (o_part[r * head_dim + (d0 + c)] as i64),
                        );
                    }
                }
            }
        }
    }

    // Verify bit-exact parity against untiled attention
    let total = golden_o.len();
    let mut exact = 0usize;
    let mut max_err = 0i64;
    for (&g, &t) in golden_o.iter().zip(tiled_o.iter()) {
        let diff = (g as i64 - t as i64).abs();
        if diff == 0 {
            exact += 1;
        }
        if diff > max_err {
            max_err = diff;
        }
    }

    // Untiled DRAM: reads Q,K,V + writes/reads S (INT32) + writes/reads P (INT8) + writes O (INT32)
    let untiled_s_p_dram_bytes = (seq_len * seq_len) as u64 * (4 + 4 + 1 + 1); // write+read S(i32) & P(i8)
    let base_qkv_o_bytes = (3 * seq_len * head_dim) as u64 + (seq_len * head_dim * 4) as u64;
    let untiled_total_dram = base_qkv_o_bytes + untiled_s_p_dram_bytes;
    let tiles_q = (seq_len / arr) as u64;
    let tiled_total_dram = (seq_len * head_dim) as u64
        + tiles_q * 2 * (seq_len * head_dim) as u64
        + (seq_len * head_dim * 4) as u64;
    let attn_dram_reduction = (untiled_total_dram as f64) / (tiled_total_dram.max(1) as f64);

    (
        exact,
        total,
        max_err,
        untiled_s_p_dram_bytes,
        attn_dram_reduction,
        attn_cycles,
        attn_active_macs,
        attn_zg_macs,
    )
}

/// Build grounded Roofline + 5nm energy metrics for a dataflow strategy.
#[allow(clippy::too_many_arguments)]
fn build_dataflow_metrics(
    label: &str,
    arr: usize,
    total_macs: u64,
    active_macs: u64,
    compute_cycles: u64,
    dram_bytes: u64,
    sram_bytes: u64,
    min_vdd_volts: f64,
    peak_power_watts: f64,
    peak_temp_c: f64,
) -> SystolicDataflowMetrics {
    let total_ops = total_macs * 2; // 1 mul + 1 add per MAC
    let peak_tops = (2.0 * (arr * arr) as f64 * SYSTOLIC_CLOCK_HZ) / 1e12;
    let ai = (total_ops as f64) / (dram_bytes.max(1) as f64);
    let mem_ceiling_tops = (ai * DRAM_BANDWIDTH_GBPS) / 1000.0; // (OP/B) * (GB/s) = GOPS -> /1000 = TOPS
    let roofline_ceiling_tops = peak_tops.min(mem_ceiling_tops);
    let roofline_regime = if mem_ceiling_tops < peak_tops {
        "Memory-Bound"
    } else {
        "Compute-Bound"
    };

    // Total execution time is bounded by max(compute_time, dram_transfer_time)
    let compute_time_s = (compute_cycles as f64) / SYSTOLIC_CLOCK_HZ;
    let dram_time_s = (dram_bytes as f64) / (DRAM_BANDWIDTH_GBPS * 1e9);
    let total_time_s = compute_time_s.max(dram_time_s);
    let total_cycles = (total_time_s * SYSTOLIC_CLOCK_HZ).ceil() as u64;
    let effective_tops = (total_ops as f64) / (total_time_s * 1e12);

    // Energy breakdown (pJ/MAC)
    // Zero-gated MACs pay only 12% latch overhead; active MACs pay full 5nm MAC energy.
    let zero_macs = total_macs.saturating_sub(active_macs);
    let compute_energy_pj =
        (active_macs as f64) * ENERGY_5NM_MAC_PJ + (zero_macs as f64) * (ENERGY_5NM_MAC_PJ * 0.12);
    let sram_energy_pj = (sram_bytes as f64) * ENERGY_5NM_SRAM_PJ_PER_BYTE;
    let dram_energy_pj = (dram_bytes as f64) * ENERGY_DRAM_PJ_PER_BYTE;

    let macs_f = total_macs.max(1) as f64;
    let compute_pj_per_mac = compute_energy_pj / macs_f;
    let sram_pj_per_mac = sram_energy_pj / macs_f;
    let dram_pj_per_mac = dram_energy_pj / macs_f;
    let total_pj_per_mac = compute_pj_per_mac + sram_pj_per_mac + dram_pj_per_mac;

    let total_energy_j = (compute_energy_pj + sram_energy_pj + dram_energy_pj) * 1e-12;
    let total_energy_uj = total_energy_j * 1e6;
    let avg_power_watts = total_energy_j / total_time_s.max(1e-12);
    let tops_per_watt = effective_tops / avg_power_watts.max(1e-9);

    SystolicDataflowMetrics {
        label: label.to_string(),
        total_macs,
        total_ops,
        total_cycles,
        dram_bytes,
        sram_bytes,
        arithmetic_intensity_ops_per_byte: ai,
        peak_tops,
        effective_tops,
        roofline_ceiling_tops,
        roofline_regime,
        compute_pj_per_mac,
        sram_pj_per_mac,
        dram_pj_per_mac,
        total_pj_per_mac,
        total_energy_uj,
        avg_power_watts,
        peak_power_watts: peak_power_watts.max(avg_power_watts),
        tops_per_watt,
        min_vdd_volts,
        peak_temp_c,
    }
}

/// Execute the full 5nm Systolic AI / Tensor Core simulation and verification suite.
pub fn run_systolic_simulation(raw_config: &SystolicConfig) -> SystolicSimulationReport {
    let cfg = raw_config.sanitized();
    let arr = cfg.array_dim;
    let n = cfg.matrix_dim;
    let tiles = (n / arr) as u64;

    let mut rng = DetRng::new(cfg.seed);
    let a_mat: Vec<i8> = (0..n * n).map(|_| rng.next_quant_i8()).collect();
    let b_mat: Vec<i8> = (0..n * n).map(|_| rng.next_quant_i8()).collect();

    // 1. Run cycle-accurate Weight-Stationary Systolic GEMM + capture first tile wavefront frames
    let (
        systolic_c,
        gemm_cycles,
        active_macs,
        zero_gated_macs,
        min_vdd,
        peak_power,
        peak_temp,
        wavefront_frames,
    ) = run_ws_systolic_gemm(&a_mat, &b_mat, n, n, n, arr, true);

    // 2. Independent schoolbook golden reference verification
    let golden_c = schoolbook_gemm_i8_to_i32(&a_mat, &b_mat, n, n, n);
    let mut exact_elems = 0usize;
    let mut max_err = 0i64;
    let mut checksum = 0i64;
    for (&g, &s) in golden_c.iter().zip(systolic_c.iter()) {
        let diff = (g as i64 - s as i64).abs();
        if diff == 0 {
            exact_elems += 1;
        }
        if diff > max_err {
            max_err = diff;
        }
        checksum = checksum.wrapping_add(s as i64);
    }

    // 3. Optional / full Tiled Transformer Attention (Q * K^T * V)
    let run_attn = matches!(
        cfg.workload,
        SystolicWorkload::TiledAttention | SystolicWorkload::CompareGemm
    );
    let (
        attn_exact,
        attn_total,
        attn_max_err,
        attn_sram_saved,
        attn_dram_red,
        attn_cycles,
        attn_active,
        attn_zg,
    ) = if run_attn {
        run_tiled_transformer_attention(n, n, arr, cfg.seed)
    } else {
        (0, 0, 0, 0, 1.0, 0, 0, 0)
    };

    // 4. Compute exact A/B memory traffic (matching Lean 4 Section 17 `tiledDramInputBytes` vs `naiveDramInputBytes`)
    let n_u64 = n as u64;
    let (
        total_macs,
        used_active,
        used_zg,
        used_cycles,
        tiled_dram_bytes,
        naive_dram_bytes,
        tiled_sram_bytes,
        naive_sram_bytes,
    ) = if cfg.workload == SystolicWorkload::TiledAttention {
        // Attention performs 2 * S^2 * D MACs (Q*K^T and P*V)
        let macs = 2 * n_u64 * n_u64 * n_u64;
        let qkv_o_bytes = 3 * n_u64 * n_u64 + 4 * n_u64 * n_u64;
        let tiled_dram = n_u64 * n_u64 + tiles * 2 * n_u64 * n_u64 + 4 * n_u64 * n_u64;
        // Naive untiled attention streams every tile from DRAM + materializes S (i32) & P (i8)
        let naive_dram = 2 * (2 * n_u64 * n_u64 * n_u64) + 10 * n_u64 * n_u64 + qkv_o_bytes;
        let tiled_sram = 2 * tiles * n_u64 * n_u64 + 8 * n_u64 * n_u64;
        let naive_sram = 2 * n_u64 * n_u64;
        (
            macs,
            attn_active,
            attn_zg,
            attn_cycles,
            tiled_dram,
            naive_dram,
            tiled_sram,
            naive_sram,
        )
    } else {
        // GEMM: N^3 MACs
        let macs = n_u64 * n_u64 * n_u64;
        // Exact Lean 4 Theorem 17 input fetch bytes + INT32 output writeback (4 * N^2)
        let tiled_in_dram = 2 * tiles * n_u64 * n_u64;
        let naive_in_dram = 2 * n_u64 * n_u64 * n_u64;
        let out_dram = 4 * n_u64 * n_u64;
        let tiled_dram = tiled_in_dram + out_dram;
        let naive_dram = naive_in_dram + out_dram;
        // On-chip SRAM reuse serves the remaining (arr - 1) tile re-reads + local psum accumulation
        let tiled_sram = 2 * tiles * n_u64 * n_u64 * (arr as u64) + 4 * tiles * n_u64 * n_u64;
        let naive_sram = 4 * n_u64 * n_u64;
        (
            macs,
            active_macs,
            zero_gated_macs,
            gemm_cycles,
            tiled_dram,
            naive_dram,
            tiled_sram,
            naive_sram,
        )
    };

    let tiled_sram = build_dataflow_metrics(
        &format!("Tiled WS Systolic ({arr}x{arr} SRAM Reuse)"),
        arr,
        total_macs,
        used_active,
        used_cycles,
        tiled_dram_bytes,
        tiled_sram_bytes,
        min_vdd,
        peak_power,
        peak_temp,
    );

    // Naive DRAM-streaming stalls on HBM fetches and cannot exploit zero-weight stationary gating
    let naive_dram = build_dataflow_metrics(
        "Naive DRAM-Streaming GEMM (No SRAM Tiling)",
        arr,
        total_macs,
        total_macs,
        used_cycles,
        naive_dram_bytes,
        naive_sram_bytes,
        (min_vdd + 0.012).min(SYSTOLIC_VDD_NOMINAL_V),
        peak_power * 1.15,
        peak_temp + 4.2,
    );

    let dram_reduction_factor =
        (naive_dram.dram_bytes as f64) / (tiled_sram.dram_bytes.max(1) as f64);
    let energy_reduction_factor =
        naive_dram.total_pj_per_mac / tiled_sram.total_pj_per_mac.max(1e-9);
    let speedup_factor = (naive_dram.total_cycles as f64) / (tiled_sram.total_cycles.max(1) as f64);
    let zero_skip_savings_pct = 100.0 * (used_zg as f64) / ((used_active + used_zg).max(1) as f64);

    SystolicSimulationReport {
        config: cfg,
        tiled_sram,
        naive_dram,
        dram_reduction_factor,
        energy_reduction_factor,
        speedup_factor,
        zero_skip_savings_pct,
        verification: SystolicVerificationSummary {
            gemm_exact_elements: exact_elems,
            gemm_total_elements: golden_c.len(),
            gemm_max_abs_error: max_err,
            gemm_bit_exact: max_err == 0 && exact_elems == golden_c.len(),
            gemm_sample_checksum: checksum,
            attention_executed: run_attn,
            attention_exact_elements: attn_exact,
            attention_total_elements: attn_total,
            attention_max_abs_error: attn_max_err,
            attention_bit_exact: !run_attn || (attn_max_err == 0 && attn_exact == attn_total),
            attention_sram_score_bytes_saved: attn_sram_saved,
            attention_dram_reduction_factor: attn_dram_red,
        },
        wavefront_frames,
    }
}

fn push_dataflow_json(out: &mut String, m: &SystolicDataflowMetrics) {
    let _ = write!(
        out,
        "{{\"label\":\"{}\",\"total_macs\":{},\"total_ops\":{},\"total_cycles\":{},\"dram_bytes\":{},\"sram_bytes\":{},\"arithmetic_intensity_ops_per_byte\":{:.4},\"peak_tops\":{:.4},\"effective_tops\":{:.4},\"roofline_ceiling_tops\":{:.4},\"roofline_regime\":\"{}\",\"compute_pj_per_mac\":{:.4},\"sram_pj_per_mac\":{:.4},\"dram_pj_per_mac\":{:.4},\"total_pj_per_mac\":{:.4},\"total_energy_uj\":{:.4},\"avg_power_watts\":{:.4},\"peak_power_watts\":{:.4},\"tops_per_watt\":{:.4},\"min_vdd_volts\":{:.4},\"peak_temp_c\":{:.2}}}",
        m.label,
        m.total_macs,
        m.total_ops,
        m.total_cycles,
        m.dram_bytes,
        m.sram_bytes,
        m.arithmetic_intensity_ops_per_byte,
        m.peak_tops,
        m.effective_tops,
        m.roofline_ceiling_tops,
        m.roofline_regime,
        m.compute_pj_per_mac,
        m.sram_pj_per_mac,
        m.dram_pj_per_mac,
        m.total_pj_per_mac,
        m.total_energy_uj,
        m.avg_power_watts,
        m.peak_power_watts,
        m.tops_per_watt,
        m.min_vdd_volts,
        m.peak_temp_c
    );
}

impl SystolicSimulationReport {
    /// Deterministic zero-dependency JSON serialization for CLI and WASM playground.
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(16384);
        let _ = write!(
            out,
            "{{\"workload\":\"{}\",\"array_dim\":{},\"matrix_dim\":{},\"sram_kb\":{},\"clock_ghz\":{:.2},\"dram_bandwidth_gbps\":{:.1},\"dram_reduction_factor\":{:.3},\"energy_reduction_factor\":{:.3},\"speedup_factor\":{:.3},\"zero_skip_savings_pct\":{:.2},",
            self.config.workload.as_str(),
            self.config.array_dim,
            self.config.matrix_dim,
            self.config.sram_kb,
            SYSTOLIC_CLOCK_HZ / 1e9,
            DRAM_BANDWIDTH_GBPS,
            self.dram_reduction_factor,
            self.energy_reduction_factor,
            self.speedup_factor,
            self.zero_skip_savings_pct
        );

        out.push_str("\"tiled_sram\":");
        push_dataflow_json(&mut out, &self.tiled_sram);
        out.push_str(",\"naive_dram\":");
        push_dataflow_json(&mut out, &self.naive_dram);

        let v = &self.verification;
        let _ = write!(
            out,
            ",\"verification\":{{\"gemm_exact_elements\":{},\"gemm_total_elements\":{},\"gemm_max_abs_error\":{},\"gemm_bit_exact\":{},\"gemm_sample_checksum\":{},\"attention_executed\":{},\"attention_exact_elements\":{},\"attention_total_elements\":{},\"attention_max_abs_error\":{},\"attention_bit_exact\":{},\"attention_sram_score_bytes_saved\":{},\"attention_dram_reduction_factor\":{:.3}}}",
            v.gemm_exact_elements,
            v.gemm_total_elements,
            v.gemm_max_abs_error,
            v.gemm_bit_exact,
            v.gemm_sample_checksum,
            v.attention_executed,
            v.attention_exact_elements,
            v.attention_total_elements,
            v.attention_max_abs_error,
            v.attention_bit_exact,
            v.attention_sram_score_bytes_saved,
            v.attention_dram_reduction_factor
        );

        out.push_str(",\"wavefront_frames\":[");
        for (i, f) in self.wavefront_frames.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"cycle\":{},\"phase\":\"{}\",\"active_pes\":{},\"zero_gated_pes\":{},\"utilization_pct\":{:.2},\"vdd_volts\":{:.4},\"power_watts\":{:.4},\"peak_temp_c\":{:.2},\"pe_state\":[",
                f.cycle,
                f.phase,
                f.active_pes,
                f.zero_gated_pes,
                f.utilization_pct,
                f.vdd_volts,
                f.power_watts,
                f.peak_temp_c
            );
            for (j, s) in f.pe_state.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", s);
            }
            out.push_str("],\"pe_temp_c\":[");
            for (j, t) in f.pe_temp_c.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{:.2}", t);
            }
            out.push_str("],\"pe_psum\":[");
            for (j, p) in f.pe_psum.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", p);
            }
            out.push_str("]}");
        }
        out.push_str("]}");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sat_i32_bounds_and_zero_weight() {
        assert_eq!(systolic_mac_step(127, 127, i32::MAX - 5), i32::MAX);
        assert_eq!(systolic_mac_step(-128, 127, i32::MIN + 5), i32::MIN);
        assert_eq!(systolic_mac_step(99, 0, -123456), -123456);
    }

    #[test]
    fn test_systolic_gemm_bit_exact_across_array_sizes() {
        for &(arr, mat) in &[(4usize, 16usize), (8, 32), (16, 32)] {
            let cfg = SystolicConfig {
                workload: SystolicWorkload::CompareGemm,
                array_dim: arr,
                matrix_dim: mat,
                sram_kb: 256,
                seed: 0xBEEF + arr as u64,
            };
            let report = run_systolic_simulation(&cfg);
            assert!(
                report.verification.gemm_bit_exact,
                "GEMM mismatch for {}x{} array",
                arr, arr
            );
            assert_eq!(report.verification.gemm_max_abs_error, 0);
            assert_eq!(report.verification.gemm_exact_elements, mat * mat);
            assert!(
                report.verification.attention_bit_exact,
                "Tiled Attention mismatch for {}x{} array",
                arr, arr
            );
            assert_eq!(report.verification.attention_max_abs_error, 0);
            assert!(report.dram_reduction_factor > 2.0);
            assert!(report.energy_reduction_factor > 1.5);
            assert!(report.tiled_sram.min_vdd_volts <= SYSTOLIC_VDD_NOMINAL_V);
            assert!(report.tiled_sram.min_vdd_volts >= 0.65);
            assert!(report.tiled_sram.peak_temp_c >= AMBIENT_TEMP_C);
            assert!(!report.wavefront_frames.is_empty());
        }
    }

    #[test]
    fn test_tiled_attention_workload_and_json_export() {
        let cfg = SystolicConfig {
            workload: SystolicWorkload::TiledAttention,
            array_dim: 8,
            matrix_dim: 32,
            sram_kb: 256,
            seed: 42,
        };
        let report = run_systolic_simulation(&cfg);
        assert!(report.verification.attention_executed);
        assert!(report.verification.attention_bit_exact);
        assert!(report.verification.attention_sram_score_bytes_saved > 0);
        assert!(report.dram_reduction_factor > 3.0);

        let json = report.to_json();
        assert!(json.starts_with('{'));
        assert!(json.ends_with('}'));
        assert!(json.contains("\"gemm_bit_exact\":true"));
        assert!(json.contains("\"attention_bit_exact\":true"));
        assert!(json.contains("\"wavefront_frames\":["));
    }
}
