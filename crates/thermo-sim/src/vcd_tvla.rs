//! External Gate-Level Delay-Annotated Glitch VCD TVLA SDK (`v3.0.0`).
//!
//! Ingests any real IEEE 1364 `.vcd` file (e.g., from `iverilog + vvp` simulating Yosys+ABC
//! synthesized 5nm gate netlists with `artifacts/pdk/thermo_cmos5_sim_delay.v`) along with a
//! per-cycle Fixed (`0`) vs. Random (`1`) label stream, extracts fine sub-cycle gate-toggle
//! power waveforms, and executes genuine **FIPS 140-3 Welch's t-Test TVLA (`±4.5` threshold)**.
//!
//! Also provides a deterministic sub-cycle gate-glitch benchmark (`run_gate_glitch_comparison`)
//! matching the exact 5nm unequal-delay gate physics (`AND2_X1=16ps`, `XOR2_X1=25ps`, `DFFR_X1=15ps`)
//! for browser WASM inspection & interactive user VCD pasting.
//!
//! Zero external `crates.io` dependencies.

use crate::json_util::escape_json_string;
use std::collections::HashMap;
use std::fmt::Write as _;

/// FIPS 140-3 / ISO 17825 Welch |t| leakage pass/fail threshold.
pub const TVLA_THRESHOLD: f64 = 4.5;

#[derive(Debug, Clone)]
pub struct VcdTvlaConfig {
    /// Clock period in VCD time units (for `timescale 1ns/1ps`, `10_000` = `10 ns`).
    pub period_units: u64,
    /// Optional start offset in VCD time units (skip reset cycles).
    pub start_offset_units: u64,
    /// Number of sub-cycle time bins per clock period for glitch waveform resolution.
    pub bins_per_cycle: usize,
    /// Optional hierarchical scope prefix filter (e.g., `"dut"`). Empty = include all non-clk/rst nets.
    pub scope_filter: Option<String>,
}

impl Default for VcdTvlaConfig {
    fn default() -> Self {
        Self {
            period_units: 10_000,
            start_offset_units: 0,
            bins_per_cycle: 16,
            scope_filter: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VcdTvlaReport {
    pub num_cycles: usize,
    pub fixed_cycles: usize,
    pub random_cycles: usize,
    pub signals_tracked: usize,
    pub total_toggles: u64,
    pub glitch_toggles: u64,
    pub bins_per_cycle: usize,
    pub max_abs_t: f64,
    pub peak_bin: usize,
    pub fips_pass: bool,
    pub t_trace: Vec<f64>,
    pub mean_fixed_trace: Vec<f64>,
    pub mean_random_trace: Vec<f64>,
}

/// Parse a label stream (`0` = Fixed, `1` = Random, whitespace/newline/comma separated).
pub fn parse_tvla_labels(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for tok in text.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        match tok.trim() {
            "0" | "F" | "f" | "fixed" | "FIXED" => out.push(0),
            "1" | "R" | "r" | "random" | "RANDOM" => out.push(1),
            _ => {}
        }
    }
    out
}

/// Compute exact Hamming distance between two bit-strings (handling scalar `0/1` and vectors).
fn bit_diff(prev: &str, next: &str) -> u64 {
    if prev.is_empty() {
        return 0;
    }
    let pb = prev.as_bytes();
    let nb = next.as_bytes();
    let max_len = pb.len().max(nb.len());
    let mut diff = 0u64;
    for i in 0..max_len {
        let a = if i < pb.len() {
            pb[pb.len() - 1 - i]
        } else {
            b'0'
        };
        let b = if i < nb.len() {
            nb[nb.len() - 1 - i]
        } else {
            b'0'
        };
        if (a == b'0' || a == b'1') && (b == b'0' || b == b'1') && a != b {
            diff += 1;
        }
    }
    diff
}

/// Analyze any real IEEE 1364 `.vcd` string against per-cycle Fixed (`0`) / Random (`1`) labels
/// using Welch's two-sample t-test across sub-cycle glitch bins.
pub fn analyze_vcd_tvla(
    vcd_text: &str,
    labels: &[u8],
    cfg: &VcdTvlaConfig,
) -> Result<VcdTvlaReport, String> {
    if labels.len() < 4 {
        return Err("need at least 4 Fixed/Random cycle labels for TVLA".into());
    }
    let period = cfg.period_units.max(1);
    let bins = cfg.bins_per_cycle.clamp(1, 64);
    let num_cycles = labels.len();

    // Pass 1: Parse VCD header ($scope / $upscope / $var / $enddefinitions)
    let mut scope_stack: Vec<String> = Vec::new();
    let mut tracked_ids: HashMap<String, String> = HashMap::new();
    let mut lines = vcd_text.lines();

    for raw in lines.by_ref() {
        let line = raw.trim();
        if line.starts_with("$enddefinitions") {
            break;
        }
        if line.starts_with("$scope") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                scope_stack.push(parts[2].to_string());
            }
        } else if line.starts_with("$upscope") {
            scope_stack.pop();
        } else if line.starts_with("$var") {
            // $var wire 1 ! sig_name $end
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 5 {
                let id = parts[3];
                let name = parts[4];
                let lower = name.to_ascii_lowercase();
                if lower == "clk" || lower == "rst_n" || lower == "rst" || lower == "reset" {
                    continue;
                }
                let full_scope = scope_stack.join(".");
                let scope_ok = match &cfg.scope_filter {
                    Some(f) if !f.is_empty() => full_scope.contains(f.as_str()),
                    _ => true,
                };
                if scope_ok {
                    tracked_ids.insert(id.to_string(), format!("{}.{}", full_scope, name));
                }
            }
        }
    }

    if tracked_ids.is_empty() {
        return Err("no matching signals found in VCD header".into());
    }

    // Pass 2: Stream value changes & bucket toggle activity by (cycle, sub_bin)
    // Also track per-(cycle, id) transitions so we can count physical multi-toggle glitches!
    let mut prev_val: HashMap<String, String> = HashMap::with_capacity(tracked_ids.len());
    let mut cycle_bin_toggles: Vec<Vec<f64>> = vec![vec![0.0; bins]; num_cycles];
    let mut per_cycle_id_hits: HashMap<(usize, String), u32> = HashMap::new();
    let mut cur_time: u64 = 0;
    let mut total_toggles: u64 = 0;

    for raw in lines {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('$') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('#') {
            if let Ok(t) = rest.trim().parse::<u64>() {
                cur_time = t;
            }
            continue;
        }

        let (val_str, id_str) = if line.starts_with('b') || line.starts_with('B') {
            let mut it = line[1..].split_whitespace();
            let Some(bits) = it.next() else { continue };
            let Some(id) = it.next() else { continue };
            (bits, id)
        } else if let Some(first) = line.chars().next() {
            if matches!(first, '0' | '1' | 'x' | 'X' | 'z' | 'Z') && line.len() >= 2 {
                (&line[..1], &line[1..])
            } else {
                continue;
            }
        } else {
            continue;
        };

        if !tracked_ids.contains_key(id_str) {
            continue;
        }

        let delta = if let Some(prev) = prev_val.get(id_str) {
            let d = bit_diff(prev, val_str);
            if d > 0 {
                prev_val.insert(id_str.to_string(), val_str.to_string());
            }
            d
        } else {
            prev_val.insert(id_str.to_string(), val_str.to_string());
            0
        };

        if delta > 0 && cur_time >= cfg.start_offset_units {
            let rel = cur_time - cfg.start_offset_units;
            let cyc = (rel / period) as usize;
            if cyc < num_cycles {
                let rem = rel % period;
                let bin = (((rem as u128) * (bins as u128)) / (period as u128)) as usize;
                let bin = bin.min(bins - 1);
                cycle_bin_toggles[cyc][bin] += delta as f64;
                total_toggles += delta;
                *per_cycle_id_hits
                    .entry((cyc, id_str.to_string()))
                    .or_insert(0) += 1;
            }
        }
    }

    let glitch_toggles: u64 = per_cycle_id_hits
        .values()
        .filter(|&&c| c > 1)
        .map(|&c| (c - 1) as u64)
        .sum();

    // Pass 3: Exact Welch's t-test across Fixed (0) vs. Random (1) cycles per sub-cycle bin
    let mut fixed_cycles = 0usize;
    let mut random_cycles = 0usize;
    for &lbl in labels {
        if lbl == 0 {
            fixed_cycles += 1;
        } else {
            random_cycles += 1;
        }
    }
    if fixed_cycles < 2 || random_cycles < 2 {
        return Err("TVLA requires at least 2 Fixed and 2 Random cycles".into());
    }

    let mut t_trace = vec![0.0f64; bins];
    let mut mean_fixed_trace = vec![0.0f64; bins];
    let mut mean_random_trace = vec![0.0f64; bins];
    let mut max_abs_t = 0.0f64;
    let mut peak_bin = 0usize;

    for b in 0..bins {
        let mut sum_f = 0.0f64;
        let mut sum_r = 0.0f64;
        for (c, &lbl) in labels.iter().enumerate() {
            let v = cycle_bin_toggles[c][b];
            if lbl == 0 {
                sum_f += v;
            } else {
                sum_r += v;
            }
        }
        let mf = sum_f / (fixed_cycles as f64);
        let mr = sum_r / (random_cycles as f64);
        mean_fixed_trace[b] = mf;
        mean_random_trace[b] = mr;

        let mut vf = 0.0f64;
        let mut vr = 0.0f64;
        for (c, &lbl) in labels.iter().enumerate() {
            let v = cycle_bin_toggles[c][b];
            if lbl == 0 {
                vf += (v - mf) * (v - mf);
            } else {
                vr += (v - mr) * (v - mr);
            }
        }
        vf /= (fixed_cycles - 1) as f64;
        vr /= (random_cycles - 1) as f64;

        let denom = (vf / (fixed_cycles as f64) + vr / (random_cycles as f64)).sqrt();
        let t_val = if denom > 1e-12 {
            (mf - mr) / denom
        } else {
            0.0
        };
        t_trace[b] = t_val;
        if t_val.abs() > max_abs_t {
            max_abs_t = t_val.abs();
            peak_bin = b;
        }
    }

    Ok(VcdTvlaReport {
        num_cycles,
        fixed_cycles,
        random_cycles,
        signals_tracked: tracked_ids.len(),
        total_toggles,
        glitch_toggles,
        bins_per_cycle: bins,
        max_abs_t,
        peak_bin,
        fips_pass: max_abs_t < TVLA_THRESHOLD,
        t_trace,
        mean_fixed_trace,
        mean_random_trace,
    })
}

/// Generate a compact, valid IEEE 1364 `.vcd` + labels trace simulating exact 5nm unequal-delay
/// gates (`AND2_X1=16ps`, `XOR2_X1=25ps`, `DFFR_X1=15ps`) for Naive Unregistered Masked vs.
/// DOM-Registered AND so both browser WASM and Rust tests can run the exact same VCD TVLA parser!
pub fn synthesize_delay_glitch_vcd_sample(
    dom_registered: bool,
    num_cycles: usize,
    seed: u64,
) -> (String, Vec<u8>) {
    let n = num_cycles.clamp(32, 2000);
    let mut vcd = String::with_capacity(n * 80);
    vcd.push_str("$timescale 1ps $end\n$scope module dut $end\n");
    vcd.push_str("$var wire 8 ! d00 $end\n$var wire 8 \" t01 $end\n$var wire 8 # c0 $end\n");
    vcd.push_str("$var wire 8 $ d11 $end\n$var wire 8 % t10 $end\n$var wire 8 & c1 $end\n");
    vcd.push_str("$upscope $end\n$enddefinitions $end\n#0\nb00000000 !\nb00000000 \"\nb00000000 #\nb00000000 $\nb00000000 %\nb00000000 &\n");

    let mut labels = Vec::with_capacity(n);
    let mut rng = seed ^ 0xD0A7_3000_0001;
    let mut next_byte = || -> u8 {
        rng = rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) & 0xFF) as u8
    };

    for cyc in 0..n {
        let is_rand = (cyc & 1) as u8;
        labels.push(is_rand);
        let (a_sec, b_sec) = if is_rand == 0 {
            (0x00u8, 0x00u8) // Fixed class
        } else {
            (next_byte(), next_byte())
        };
        let a0 = next_byte();
        let b0 = next_byte();
        let a1 = a_sec ^ a0;
        let b1 = b_sec ^ b0;
        let z = next_byte();

        let d00 = a0 & b0;
        let d01 = a0 & b1;
        let d11 = a1 & b1;
        let d10 = a1 & b0;
        let cross0 = d00 ^ d01; // Unmasked glitch recombination: a0 & (b0 ^ b1) = a0 & b_secret!
        let cross1 = d11 ^ d10; // Unmasked glitch recombination: a1 & (b1 ^ b0) = a1 & b_secret!
        let t01 = d01 ^ z;
        let t10 = d10 ^ z;
        let c0 = d00 ^ t01;
        let c1 = d11 ^ t10;

        let base = (cyc as u64) * 1000;
        if !dom_registered {
            // Unregistered masked AND: precharge at +2ps -> partial products d00/d11 arrive at +16ps
            // -> cross0=(a0&b0)^(a0&b1)=a0&b_secret glitches onto c0/c1 at +41ps BEFORE fresh mask z
            // settles c0=cross0^z at +66ps (classic 1st-order CHES CMOS glitch recombination leak!).
            let _ = write!(
                vcd,
                "#{}\nb00000000 !\nb00000000 \"\nb00000000 #\nb00000000 $\nb00000000 %\nb00000000 &\n",
                base + 2
            );
            let _ = write!(vcd, "#{}\nb{:08b} !\nb{:08b} $\n", base + 16, d00, d11);
            let _ = write!(
                vcd,
                "#{}\nb{:08b} \"\nb{:08b} %\nb{:08b} #\nb{:08b} &\n",
                base + 41,
                cross0,
                cross1,
                cross0,
                cross1
            );
            let _ = write!(vcd, "#{}\nb{:08b} #\nb{:08b} &\n", base + 66, c0, c1);
        } else {
            // DOM-Registered: Stage-1 DFFR_X1 captures d00, d11, t01, t10 synchronously at +15ps;
            // Stage-2 XOR2_X1 computes c0, c1 cleanly once at +40ps with ZERO unequal-path glitch!
            let _ = write!(
                vcd,
                "#{}\nb{:08b} !\nb{:08b} \"\nb{:08b} $\nb{:08b} %\n",
                base + 15,
                d00,
                t01,
                d11,
                t10
            );
            let _ = write!(vcd, "#{}\nb{:08b} #\nb{:08b} &\n", base + 40, c0, c1);
        }
    }
    (vcd, labels)
}

pub fn vcd_tvla_report_to_json(r: &VcdTvlaReport, label: &str) -> String {
    let mut s = String::with_capacity(1024);
    let _ = write!(
        s,
        "{{\"ok\":true,\"label\":\"{}\",\"num_cycles\":{},\"fixed_cycles\":{},\"random_cycles\":{},\
         \"signals_tracked\":{},\"total_toggles\":{},\"glitch_toggles\":{},\"bins\":{},\
         \"max_abs_t\":{:.3},\"peak_bin\":{},\"fips_pass\":{},\"t_trace\":[",
        escape_json_string(label),
        r.num_cycles,
        r.fixed_cycles,
        r.random_cycles,
        r.signals_tracked,
        r.total_toggles,
        r.glitch_toggles,
        r.bins_per_cycle,
        r.max_abs_t,
        r.peak_bin,
        r.fips_pass
    );
    for (i, v) in r.t_trace.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let _ = write!(s, "{:.3}", v);
    }
    s.push_str("]}");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcd_tvla_proves_naive_glitch_leak_and_dom_register_safety() {
        let (vcd_naive, lbls) = synthesize_delay_glitch_vcd_sample(false, 600, 42);
        let (vcd_dom, lbls_dom) = synthesize_delay_glitch_vcd_sample(true, 600, 42);
        let cfg = VcdTvlaConfig {
            period_units: 1000,
            start_offset_units: 0,
            bins_per_cycle: 16,
            scope_filter: Some("dut".into()),
        };
        let r_naive = analyze_vcd_tvla(&vcd_naive, &lbls, &cfg).unwrap();
        let r_dom = analyze_vcd_tvla(&vcd_dom, &lbls_dom, &cfg).unwrap();

        assert!(
            r_naive.max_abs_t > 8.0 && !r_naive.fips_pass,
            "Naive unregistered masked VCD should exhibit strong glitch TVLA leak: |t|={:.2}",
            r_naive.max_abs_t
        );
        assert!(
            r_dom.max_abs_t < TVLA_THRESHOLD && r_dom.fips_pass,
            "DOM-registered VCD should pass FIPS 140-3 TVLA (<4.5): |t|={:.2}",
            r_dom.max_abs_t
        );
        assert!(r_naive.glitch_toggles > r_dom.glitch_toggles);
    }
}
