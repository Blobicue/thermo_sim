//! Real Hardware Lab Trace Ingestion & Side-Channel Verification Engine (`v3.4.0`).
//!
//! Zero-dependency binary/text parsers for real oscilloscope & ChipWhisperer captures:
//! - **NumPy `.npy`** (v1.0 & v2.0; `<f4`, `>f4`, `<f8`, `>f8`, `<i2`, `>i2`, `|i1`, `|u1`, C & Fortran order)
//! - **Riscure Inspector `.trs`** binary TLV trace sets (`0x41`..`0x5F`, `i8`/`i16`/`i32`/`f32` + crypto data)
//! - **`.csv`** numeric power/EM trace tables (optional header, optional label/hex-plaintext columns)
//!
//! Statistical Side-Channel Analyzers (100% zero-mock, `wasm32-unknown-unknown` compatible):
//! - **1st-Order Welch's t-Test TVLA** (FIPS 140-3 / ISO 17825 `|t| < 4.5`)
//! - **2nd-Order Univariate & 2D Bivariate Centered-Product TVLA**
//! - **Mangard SNR & Normalized Inter-Class Variance (NICV)** leakage localization
//! - **256-Hypothesis AES S-Box / XOR Hamming-Weight Pearson CPA**
//! - Unified **SARIF v2.1.0**, **HMAC-SHA256 sealed HTML**, and **JSON** exporters.

use crate::engine::proof_certificate::{current_utc_iso8601, hmac_sha256, resolve_signing_key};
use crate::json_util::escape_json_string;
use crate::sidechannel::AES_SBOX;
use crate::vcd_tvla::TVLA_THRESHOLD;
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceFormat {
    Npy,
    Trs,
    Csv,
}

impl TraceFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            TraceFormat::Npy => "npy",
            TraceFormat::Trs => "trs",
            TraceFormat::Csv => "csv",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TraceDataset {
    pub format: TraceFormat,
    pub sample_dtype: String,
    pub num_traces: usize,
    pub num_samples: usize,
    pub traces: Vec<Vec<f64>>,
    /// Per-trace TVLA class: `0` = Fixed, `1` = Random. Empty if not provided.
    pub labels: Vec<u8>,
    /// Optional per-trace cryptographic metadata (plaintext / ciphertext bytes).
    pub plaintexts: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpaModel {
    AesSboxHw,
    XorHw,
}

impl CpaModel {
    pub fn as_str(&self) -> &'static str {
        match self {
            CpaModel::AesSboxHw => "aes-sbox-hw",
            CpaModel::XorHw => "xor-hw",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TraceCpaSummary {
    pub model: String,
    pub target_byte: usize,
    pub best_key_byte: u8,
    pub best_abs_r: f64,
    pub second_best_abs_r: f64,
    pub margin_ratio: f64,
    pub peak_sample: usize,
    pub key_recovered_hint: Option<bool>,
    pub corr_trace: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct TraceAuditReport {
    pub tool_version: String,
    pub source_name: String,
    pub format: TraceFormat,
    pub sample_dtype: String,
    pub num_traces: usize,
    pub fixed_traces: usize,
    pub random_traces: usize,
    pub num_samples: usize,
    pub max_abs_t1: f64,
    pub peak_t1_sample: usize,
    pub order1_pass: bool,
    pub t1_trace: Vec<f64>,
    pub max_abs_t2_uni: f64,
    pub max_abs_t2_biv: f64,
    pub peak_t2_pair: (usize, usize),
    pub order2_pass: bool,
    pub t2_uni_trace: Vec<f64>,
    pub t2_biv_bins: usize,
    pub t2_biv_matrix: Vec<Vec<f64>>,
    pub max_snr: f64,
    pub peak_snr_sample: usize,
    pub snr_trace: Vec<f64>,
    pub max_nicv: f64,
    pub peak_nicv_sample: usize,
    pub nicv_trace: Vec<f64>,
    pub cpa: Option<TraceCpaSummary>,
    pub overall_pass: bool,
    pub timestamp_utc: String,
    pub signing_key_source: String,
    pub hmac_sha256_seal: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabFixtureKind {
    /// Unprotected 5nm AES SubBytes encoded as real NumPy `.npy` (`<f4`): leaks TVLA, SNR/NICV & CPA!
    UnprotectedAesNpy,
    /// 2-share DOM (`d=1`) encoded as real Riscure `.trs` (`f32`): passes 1st-order TVLA, leaks 2nd-order bivariate!
    MaskedDom1Trs,
    /// 3-share DOM (`d=2`) encoded as real Riscure `.trs` (`f32`): passes 1st & 2nd-order TVLA, SNR≈0, CPA fails!
    HardenedDom2Trs,
}

impl LabFixtureKind {
    pub fn from_code(code: u32) -> Self {
        match code {
            0 => LabFixtureKind::UnprotectedAesNpy,
            1 => LabFixtureKind::MaskedDom1Trs,
            _ => LabFixtureKind::HardenedDom2Trs,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            LabFixtureKind::UnprotectedAesNpy => "ChipWhisperer AES-128 Unprotected (.npy <f4)",
            LabFixtureKind::MaskedDom1Trs => "Riscure 2-Share DOM d=1 Gadget (.trs f32)",
            LabFixtureKind::HardenedDom2Trs => "Riscure 3-Share DOM d=2 Hardened (.trs f32)",
        }
    }

    pub fn filename(&self) -> &'static str {
        match self {
            LabFixtureKind::UnprotectedAesNpy => "cw_aes128_unprotected.npy",
            LabFixtureKind::MaskedDom1Trs => "riscure_dom_d1_masked.trs",
            LabFixtureKind::HardenedDom2Trs => "riscure_dom_d2_hardened.trs",
        }
    }
}

/// Extract a single-quoted or double-quoted value after a key inside a NumPy `.npy` Python dict header.
fn extract_npy_field(header: &str, key: &str) -> Option<String> {
    let idx = header.find(key)?;
    let rest = &header[idx + key.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if let Some(stripped) = after.strip_prefix('\'') {
        let end = stripped.find('\'')?;
        Some(stripped[..end].to_string())
    } else if let Some(stripped) = after.strip_prefix('"') {
        let end = stripped.find('"')?;
        Some(stripped[..end].to_string())
    } else if let Some(stripped) = after.strip_prefix('(') {
        let end = stripped.find(')')?;
        Some(stripped[..end].to_string())
    } else {
        let end = after.find([',', '}']).unwrap_or(after.len());
        Some(after[..end].trim().to_string())
    }
}

/// Parse a real NumPy `.npy` v1.0 / v2.0 2D (or 1D) trace array with zero external crates.
pub fn parse_npy_traces(bytes: &[u8]) -> Result<TraceDataset, String> {
    if bytes.len() < 10 || &bytes[0..6] != b"\x93NUMPY" {
        return Err("Invalid .npy file: missing \\x93NUMPY magic header".to_string());
    }
    let major = bytes[6];
    let (header_len, header_start) = match major {
        1 => (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10usize),
        2 => {
            if bytes.len() < 12 {
                return Err("Truncated .npy v2.0 header".to_string());
            }
            (
                u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize,
                12usize,
            )
        }
        other => return Err(format!("Unsupported .npy format major version: {other}")),
    };
    let data_start = header_start
        .checked_add(header_len)
        .ok_or_else(|| "Overflow in .npy header length".to_string())?;
    if data_start > bytes.len() {
        return Err("Truncated .npy header dictionary".to_string());
    }
    let header = std::str::from_utf8(&bytes[header_start..data_start])
        .map_err(|_| "Non-UTF8 .npy header dictionary".to_string())?;

    let descr = extract_npy_field(header, "'descr'")
        .or_else(|| extract_npy_field(header, "\"descr\""))
        .ok_or_else(|| "Missing 'descr' in .npy header".to_string())?;
    let fortran_str = extract_npy_field(header, "'fortran_order'")
        .or_else(|| extract_npy_field(header, "\"fortran_order\""))
        .unwrap_or_else(|| "False".to_string());
    let fortran_order = fortran_str.eq_ignore_ascii_case("true");
    let shape_str = extract_npy_field(header, "'shape'")
        .or_else(|| extract_npy_field(header, "\"shape\""))
        .ok_or_else(|| "Missing 'shape' in .npy header".to_string())?;

    let dims: Vec<usize> = shape_str
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.parse::<usize>()
                .map_err(|_| format!("Invalid .npy shape dimension '{s}'"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let (num_traces, num_samples) = match dims.as_slice() {
        [n, t] => (*n, *t),
        [n] => (1, *n),
        _ => {
            return Err(format!(
                "Expected 1D or 2D .npy trace array, found shape ({shape_str})"
            ));
        }
    };
    if num_traces == 0 || num_samples == 0 {
        return Err("Empty .npy trace matrix (zero rows or zero samples)".to_string());
    }

    let elem_size: usize = match descr.as_str() {
        "<f4" | ">f4" | "=f4" | "f4" | "<i4" | ">i4" => 4,
        "<f8" | ">f8" | "=f8" | "f8" => 8,
        "<i2" | ">i2" | "=i2" | "i2" | "<u2" | ">u2" => 2,
        "|i1" | "i1" | "|u1" | "u1" => 1,
        other => return Err(format!("Unsupported .npy dtype '{other}'")),
    };

    let total_elems = num_traces
        .checked_mul(num_samples)
        .ok_or_else(|| "Overflow in .npy element count".to_string())?;
    let expected_bytes = total_elems
        .checked_mul(elem_size)
        .ok_or_else(|| "Overflow in .npy byte size".to_string())?;
    let payload = &bytes[data_start..];
    if payload.len() < expected_bytes {
        return Err(format!(
            "Truncated .npy payload: expected {expected_bytes} bytes, got {}",
            payload.len()
        ));
    }

    let read_val = |idx: usize| -> f64 {
        let off = idx * elem_size;
        match descr.as_str() {
            "<f4" | "=f4" | "f4" => f32::from_le_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]) as f64,
            ">f4" => f32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]) as f64,
            "<f8" | "=f8" | "f8" => f64::from_le_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
                payload[off + 4],
                payload[off + 5],
                payload[off + 6],
                payload[off + 7],
            ]),
            ">f8" => f64::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
                payload[off + 4],
                payload[off + 5],
                payload[off + 6],
                payload[off + 7],
            ]),
            "<i2" | "=i2" | "i2" => i16::from_le_bytes([payload[off], payload[off + 1]]) as f64,
            ">i2" => i16::from_be_bytes([payload[off], payload[off + 1]]) as f64,
            "<u2" => u16::from_le_bytes([payload[off], payload[off + 1]]) as f64,
            ">u2" => u16::from_be_bytes([payload[off], payload[off + 1]]) as f64,
            "<i4" => i32::from_le_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]) as f64,
            ">i4" => i32::from_be_bytes([
                payload[off],
                payload[off + 1],
                payload[off + 2],
                payload[off + 3],
            ]) as f64,
            "|i1" | "i1" => (payload[off] as i8) as f64,
            "|u1" | "u1" => payload[off] as f64,
            _ => 0.0,
        }
    };

    let mut traces = vec![vec![0.0f64; num_samples]; num_traces];
    if fortran_order {
        for (s, _) in (0..num_samples).enumerate() {
            for (r, row) in traces.iter_mut().enumerate() {
                row[s] = read_val(s * num_traces + r);
            }
        }
    } else {
        for (r, row) in traces.iter_mut().enumerate() {
            let base = r * num_samples;
            for (s, val) in row.iter_mut().enumerate() {
                *val = read_val(base + s);
            }
        }
    }

    Ok(TraceDataset {
        format: TraceFormat::Npy,
        sample_dtype: descr,
        num_traces,
        num_samples,
        traces,
        labels: Vec::new(),
        plaintexts: Vec::new(),
    })
}

/// Encode a 2D trace matrix into a valid NumPy `.npy` v1.0 binary (`<f4`, 64-byte aligned header).
pub fn encode_npy_f32(traces: &[Vec<f64>]) -> Vec<u8> {
    let n = traces.len();
    let t = traces.first().map(|r| r.len()).unwrap_or(0);
    let mut dict = format!("{{'descr': '<f4', 'fortran_order': False, 'shape': ({n}, {t}), }}");
    // Pad with spaces + newline so (10 + header_len) % 64 == 0
    let rem = (10 + dict.len() + 1) % 64;
    if rem != 0 {
        for _ in 0..(64 - rem) {
            dict.push(' ');
        }
    }
    dict.push('\n');

    let mut out = Vec::with_capacity(10 + dict.len() + n * t * 4);
    out.extend_from_slice(b"\x93NUMPY");
    out.push(1);
    out.push(0);
    out.extend_from_slice(&(dict.len() as u16).to_le_bytes());
    out.extend_from_slice(dict.as_bytes());
    for row in traces {
        for &v in row {
            out.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    out
}

/// Parse a real Riscure Inspector `.trs` binary trace set (TLV header + interleaved crypto data & samples).
pub fn parse_trs_traces(bytes: &[u8]) -> Result<TraceDataset, String> {
    let mut pos = 0usize;
    let mut num_traces: Option<usize> = None;
    let mut num_samples: Option<usize> = None;
    let mut sample_coding: Option<u8> = None;
    let mut data_len: usize = 0;
    let mut found_tb = false;

    while pos + 2 <= bytes.len() {
        let tag = bytes[pos];
        let mut len = bytes[pos + 1] as usize;
        pos += 2;
        if (len & 0x80) != 0 {
            let n_len_bytes = len & 0x7F;
            if pos + n_len_bytes > bytes.len() || n_len_bytes > 4 {
                return Err("Invalid multi-byte TLV length in .trs header".to_string());
            }
            len = 0;
            for i in 0..n_len_bytes {
                len |= (bytes[pos + i] as usize) << (8 * i);
            }
            pos += n_len_bytes;
        }
        if tag == 0x5F {
            found_tb = true;
            break;
        }
        if pos + len > bytes.len() {
            return Err(format!("Truncated .trs TLV tag 0x{tag:02X}"));
        }
        let val = &bytes[pos..pos + len];
        match tag {
            0x41 if len == 4 => {
                num_traces = Some(u32::from_le_bytes([val[0], val[1], val[2], val[3]]) as usize);
            }
            0x42 if len == 4 => {
                num_samples = Some(u32::from_le_bytes([val[0], val[1], val[2], val[3]]) as usize);
            }
            0x43 if len == 1 => {
                sample_coding = Some(val[0]);
            }
            0x44 if len == 2 => {
                data_len = u16::from_le_bytes([val[0], val[1]]) as usize;
            }
            _ => {}
        }
        pos += len;
    }

    if !found_tb {
        return Err("Invalid .trs file: missing trace-block marker tag 0x5F".to_string());
    }
    let nt = num_traces.ok_or_else(|| "Missing NT (0x41) tag in .trs header".to_string())?;
    let ns = num_samples.ok_or_else(|| "Missing NS (0x42) tag in .trs header".to_string())?;
    let sc = sample_coding.ok_or_else(|| "Missing SC (0x43) tag in .trs header".to_string())?;
    if nt == 0 || ns == 0 {
        return Err("Empty .trs file (NT=0 or NS=0)".to_string());
    }

    let is_float = (sc & 0x10) != 0;
    let bps = (sc & 0x0F) as usize;
    let dtype_label = match (is_float, bps) {
        (true, 4) => "trs-f32",
        (false, 1) => "trs-i8",
        (false, 2) => "trs-i16",
        (false, 4) => "trs-i32",
        _ => return Err(format!("Unsupported .trs sample coding byte 0x{sc:02X}")),
    };

    let trace_stride = data_len
        .checked_add(
            ns.checked_mul(bps)
                .ok_or_else(|| "Overflow in .trs sample stride".to_string())?,
        )
        .ok_or_else(|| "Overflow in .trs trace stride".to_string())?;
    let needed = nt
        .checked_mul(trace_stride)
        .ok_or_else(|| "Overflow in .trs payload length".to_string())?;
    if pos + needed > bytes.len() {
        return Err(format!(
            "Truncated .trs payload: need {needed} bytes after header, found {}",
            bytes.len().saturating_sub(pos)
        ));
    }

    let mut traces = Vec::with_capacity(nt);
    let mut plaintexts = Vec::with_capacity(if data_len > 0 { nt } else { 0 });
    let mut labels = Vec::with_capacity(if data_len > 0 { nt } else { 0 });

    for _ in 0..nt {
        if data_len > 0 {
            let meta = bytes[pos..pos + data_len].to_vec();
            // Convention: if crypto data has >=1 byte, derive Fixed/Random label when byte 0 is 0 or 1,
            // or from last byte if 17 bytes (16-byte plaintext + 1-byte TVLA label).
            let lbl = if data_len >= 17 && (meta[16] == 0 || meta[16] == 1) {
                meta[16]
            } else {
                meta[0] & 1
            };
            labels.push(lbl);
            plaintexts.push(meta);
            pos += data_len;
        }
        let mut row = Vec::with_capacity(ns);
        for _ in 0..ns {
            let v = match (is_float, bps) {
                (true, 4) => {
                    f32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                        as f64
                }
                (false, 1) => (bytes[pos] as i8) as f64,
                (false, 2) => i16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as f64,
                (false, 4) => {
                    i32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                        as f64
                }
                _ => 0.0,
            };
            row.push(v);
            pos += bps;
        }
        traces.push(row);
    }

    Ok(TraceDataset {
        format: TraceFormat::Trs,
        sample_dtype: dtype_label.to_string(),
        num_traces: nt,
        num_samples: ns,
        traces,
        labels,
        plaintexts,
    })
}

/// Encode traces + per-trace crypto metadata into a valid Riscure Inspector `.trs` (`f32`) binary.
pub fn encode_trs_f32(traces: &[Vec<f64>], crypto_data: &[Vec<u8>]) -> Vec<u8> {
    let nt = traces.len() as u32;
    let ns = traces.first().map(|r| r.len()).unwrap_or(0) as u32;
    let ds = crypto_data.first().map(|d| d.len()).unwrap_or(0) as u16;

    let mut out = Vec::with_capacity(24 + (nt as usize) * (ds as usize + (ns as usize) * 4));
    // Tag 0x41: NT (u32 LE)
    out.extend_from_slice(&[0x41, 0x04]);
    out.extend_from_slice(&nt.to_le_bytes());
    // Tag 0x42: NS (u32 LE)
    out.extend_from_slice(&[0x42, 0x04]);
    out.extend_from_slice(&ns.to_le_bytes());
    // Tag 0x43: SC = 0x14 (float32, 4 bytes)
    out.extend_from_slice(&[0x43, 0x01, 0x14]);
    // Tag 0x44: DS (u16 LE)
    out.extend_from_slice(&[0x44, 0x02]);
    out.extend_from_slice(&ds.to_le_bytes());
    // Tag 0x5F: Trace block start
    out.extend_from_slice(&[0x5F, 0x00]);

    for (i, row) in traces.iter().enumerate() {
        if ds > 0 {
            if let Some(meta) = crypto_data.get(i) {
                for b_idx in 0..(ds as usize) {
                    out.push(*meta.get(b_idx).unwrap_or(&0));
                }
            } else {
                out.extend(std::iter::repeat_n(0u8, ds as usize));
            }
        }
        for &v in row {
            out.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    out
}

fn parse_hex_bytes(s: &str) -> Option<Vec<u8>> {
    let clean = s
        .trim()
        .strip_prefix("0x")
        .or_else(|| s.trim().strip_prefix("0X"))?;
    if clean.is_empty() || !clean.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 2);
    for i in (0..clean.len()).step_by(2) {
        let byte = u8::from_str_radix(&clean[i..i + 2], 16).ok()?;
        out.push(byte);
    }
    Some(out)
}

/// Parse a `.csv` power/EM trace table.
///
/// Supported row formats:
/// - `s0,s1,s2,...` (pure numeric samples)
/// - `label,s0,s1,s2,...` where `label` is `0`/`1`/`F`/`R` (when header starts with `label`)
/// - `label,0xPT,s0,s1,s2,...` (label + hex plaintext + samples)
pub fn parse_csv_traces(text: &str) -> Result<TraceDataset, String> {
    let mut traces: Vec<Vec<f64>> = Vec::new();
    let mut labels: Vec<u8> = Vec::new();
    let mut plaintexts: Vec<Vec<u8>> = Vec::new();
    let mut has_label_col = false;
    let mut has_pt_col = false;
    let mut expected_samples: Option<usize> = None;

    for (line_idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line
            .split([',', ';'])
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .collect();
        if cols.is_empty() {
            continue;
        }

        // Header detection
        if traces.is_empty() && cols[0].chars().any(|c| c.is_ascii_alphabetic()) {
            let c0 = cols[0].to_ascii_lowercase();
            if c0 == "label" || c0 == "class" || c0 == "tvla" {
                has_label_col = true;
            }
            if cols.len() > 1 {
                let c1 = cols[1].to_ascii_lowercase();
                if c1.contains("pt")
                    || c1.contains("plain")
                    || c1.contains("data")
                    || c1.contains("hex")
                {
                    has_pt_col = true;
                }
            }
            if c0 != "f" && c0 != "r" && c0 != "fixed" && c0 != "random" && !c0.starts_with("0x") {
                continue;
            }
        }

        let mut col_idx = 0usize;
        if has_label_col
            || matches!(
                cols[0],
                "F" | "f" | "R" | "r" | "fixed" | "FIXED" | "random" | "RANDOM"
            )
        {
            let lbl = match cols[0] {
                "0" | "F" | "f" | "fixed" | "FIXED" => 0u8,
                "1" | "R" | "r" | "random" | "RANDOM" => 1u8,
                other => {
                    return Err(format!(
                        "Invalid TVLA label '{other}' on CSV line {}",
                        line_idx + 1
                    ));
                }
            };
            labels.push(lbl);
            col_idx += 1;
        }
        if col_idx < cols.len()
            && (has_pt_col || cols[col_idx].starts_with("0x") || cols[col_idx].starts_with("0X"))
            && let Some(pt) = parse_hex_bytes(cols[col_idx])
        {
            plaintexts.push(pt);
            col_idx += 1;
        }

        let mut row = Vec::with_capacity(cols.len().saturating_sub(col_idx));
        for &tok in &cols[col_idx..] {
            let v = tok
                .parse::<f64>()
                .map_err(|_| format!("Invalid float '{tok}' on CSV line {}", line_idx + 1))?;
            row.push(v);
        }
        if row.is_empty() {
            continue;
        }
        if let Some(exp) = expected_samples {
            if row.len() != exp {
                return Err(format!(
                    "Inconsistent CSV sample count on line {}: expected {exp}, got {}",
                    line_idx + 1,
                    row.len()
                ));
            }
        } else {
            expected_samples = Some(row.len());
        }
        traces.push(row);
    }

    if traces.is_empty() {
        return Err("No valid trace rows found in CSV input".to_string());
    }
    let num_traces = traces.len();
    let num_samples = expected_samples.unwrap_or(0);
    Ok(TraceDataset {
        format: TraceFormat::Csv,
        sample_dtype: "csv-f64".to_string(),
        num_traces,
        num_samples,
        traces,
        labels,
        plaintexts,
    })
}

/// Auto-detect `.npy`, `.trs`, or `.csv` from magic bytes / filename hint and attach optional external labels/plaintexts.
pub fn auto_parse_traces(
    bytes: &[u8],
    source_name: &str,
    external_labels: Option<&[u8]>,
    external_plaintexts: Option<&[Vec<u8>]>,
) -> Result<TraceDataset, String> {
    let lower = source_name.to_ascii_lowercase();
    let mut ds = if bytes.len() >= 6 && &bytes[0..6] == b"\x93NUMPY" {
        parse_npy_traces(bytes)?
    } else if lower.ends_with(".trs") || (bytes.len() >= 8 && bytes[0] == 0x41 && bytes[1] == 0x04)
    {
        parse_trs_traces(bytes)?
    } else {
        let txt = std::str::from_utf8(bytes).map_err(|_| {
            "Unrecognized binary trace file (expected .npy, .trs, or UTF-8 .csv)".to_string()
        })?;
        parse_csv_traces(txt)?
    };

    if let Some(ext_lbl) = external_labels
        && !ext_lbl.is_empty()
    {
        ds.labels = ext_lbl.iter().take(ds.num_traces).copied().collect();
    }
    if let Some(ext_pt) = external_plaintexts
        && !ext_pt.is_empty()
    {
        ds.plaintexts = ext_pt.iter().take(ds.num_traces).cloned().collect();
    }
    Ok(ds)
}

fn welch_t(vals_a: &[f64], vals_b: &[f64]) -> f64 {
    let na = vals_a.len() as f64;
    let nb = vals_b.len() as f64;
    if na < 2.0 || nb < 2.0 {
        return 0.0;
    }
    let mean_a = vals_a.iter().sum::<f64>() / na;
    let mean_b = vals_b.iter().sum::<f64>() / nb;
    let var_a = vals_a.iter().map(|&x| (x - mean_a).powi(2)).sum::<f64>() / (na - 1.0);
    let var_b = vals_b.iter().map(|&x| (x - mean_b).powi(2)).sum::<f64>() / (nb - 1.0);
    let denom = (var_a / na + var_b / nb).sqrt();
    if denom > 1e-12 {
        (mean_a - mean_b) / denom
    } else if (mean_a - mean_b).abs() > 1e-12 {
        (mean_a - mean_b).signum() * 100.0
    } else {
        0.0
    }
}

/// Execute full real-trace side-channel verification:
/// 1st-order Welch TVLA + 2nd-order univariate/bivariate TVLA + SNR + NICV + optional 256-key Pearson CPA.
pub fn analyze_trace_dataset(
    ds: &TraceDataset,
    source_name: &str,
    cpa_model: Option<CpaModel>,
    target_byte: usize,
    known_key_byte: Option<u8>,
) -> Result<TraceAuditReport, String> {
    if ds.num_traces < 16 || ds.num_samples == 0 {
        return Err(format!(
            "Need at least 16 traces and >=1 sample (got {} traces x {} samples)",
            ds.num_traces, ds.num_samples
        ));
    }

    // Resolve Fixed(0) vs Random(1) labels (fallback: alternating 0/1 only if none attached)
    let labels: Vec<u8> = if ds.labels.len() >= ds.num_traces {
        ds.labels[..ds.num_traces].to_vec()
    } else if ds.plaintexts.len() >= ds.num_traces && !ds.plaintexts[0].is_empty() {
        // Infer fixed vs random by comparing byte 0 to trace 0
        let first_pt = &ds.plaintexts[0];
        let same_count = ds.plaintexts.iter().filter(|p| *p == first_pt).count();
        if same_count >= 4 && same_count <= ds.num_traces.saturating_sub(4) {
            ds.plaintexts
                .iter()
                .map(|p| if p == first_pt { 0 } else { 1 })
                .collect()
        } else {
            (0..ds.num_traces).map(|i| (i & 1) as u8).collect()
        }
    } else {
        (0..ds.num_traces).map(|i| (i & 1) as u8).collect()
    };

    let fixed_idx: Vec<usize> = labels
        .iter()
        .enumerate()
        .filter_map(|(i, &l)| if l == 0 { Some(i) } else { None })
        .collect();
    let rand_idx: Vec<usize> = labels
        .iter()
        .enumerate()
        .filter_map(|(i, &l)| if l != 0 { Some(i) } else { None })
        .collect();
    if fixed_idx.len() < 4 || rand_idx.len() < 4 {
        return Err(format!(
            "TVLA requires >=4 Fixed and >=4 Random traces (got {} fixed, {} random)",
            fixed_idx.len(),
            rand_idx.len()
        ));
    }

    let ns = ds.num_samples;
    let mut t1_trace = vec![0.0f64; ns];
    let mut t2_uni_trace = vec![0.0f64; ns];
    let mut max_abs_t1 = 0.0f64;
    let mut peak_t1_sample = 0usize;
    let mut max_abs_t2_uni = 0.0f64;

    let mut mean_f = vec![0.0f64; ns];
    let mut mean_r = vec![0.0f64; ns];

    for s in 0..ns {
        let vf: Vec<f64> = fixed_idx.iter().map(|&i| ds.traces[i][s]).collect();
        let vr: Vec<f64> = rand_idx.iter().map(|&i| ds.traces[i][s]).collect();
        let mf = vf.iter().sum::<f64>() / vf.len() as f64;
        let mr = vr.iter().sum::<f64>() / vr.len() as f64;
        mean_f[s] = mf;
        mean_r[s] = mr;

        let t1 = welch_t(&vf, &vr);
        t1_trace[s] = t1;
        if t1.abs() > max_abs_t1 {
            max_abs_t1 = t1.abs();
            peak_t1_sample = s;
        }

        // 2nd-order univariate centered squared product
        let vf2: Vec<f64> = vf.iter().map(|&x| (x - mf).powi(2)).collect();
        let vr2: Vec<f64> = vr.iter().map(|&x| (x - mr).powi(2)).collect();
        let t2u = welch_t(&vf2, &vr2);
        t2_uni_trace[s] = t2u;
        if t2u.abs() > max_abs_t2_uni {
            max_abs_t2_uni = t2u.abs();
        }
    }

    // 2nd-order bivariate matrix (bin-averaged cleanly to <= 16 bins so O(B^2 * N) is instant even for 5000-sample captures)
    let biv_bins = ns.min(16);
    let mut binned_traces = vec![vec![0.0f64; biv_bins]; ds.num_traces];
    for (ti, row) in ds.traces.iter().enumerate() {
        for (b, slot) in binned_traces[ti].iter_mut().enumerate().take(biv_bins) {
            let lo = b * ns / biv_bins;
            let hi = ((b + 1) * ns / biv_bins).max(lo + 1).min(ns);
            let sum: f64 = row[lo..hi].iter().sum();
            *slot = sum / (hi - lo) as f64;
        }
    }
    let mut b_mf = vec![0.0f64; biv_bins];
    let mut b_mr = vec![0.0f64; biv_bins];
    for b in 0..biv_bins {
        b_mf[b] =
            fixed_idx.iter().map(|&i| binned_traces[i][b]).sum::<f64>() / fixed_idx.len() as f64;
        b_mr[b] =
            rand_idx.iter().map(|&i| binned_traces[i][b]).sum::<f64>() / rand_idx.len() as f64;
    }

    let mut t2_biv_matrix = vec![vec![0.0f64; biv_bins]; biv_bins];
    let mut max_abs_t2_biv = 0.0f64;
    let mut peak_t2_pair = (0usize, 0usize);
    for b1 in 0..biv_bins {
        for b2 in b1..biv_bins {
            let pf: Vec<f64> = fixed_idx
                .iter()
                .map(|&i| (binned_traces[i][b1] - b_mf[b1]) * (binned_traces[i][b2] - b_mf[b2]))
                .collect();
            let pr: Vec<f64> = rand_idx
                .iter()
                .map(|&i| (binned_traces[i][b1] - b_mr[b1]) * (binned_traces[i][b2] - b_mr[b2]))
                .collect();
            let t2 = welch_t(&pf, &pr);
            t2_biv_matrix[b1][b2] = t2;
            t2_biv_matrix[b2][b1] = t2;
            if t2.abs() > max_abs_t2_biv {
                max_abs_t2_biv = t2.abs();
                peak_t2_pair = (b1, b2);
            }
        }
    }

    // Mangard SNR & NICV leakage localization
    // Use 16-class nibble partition on plaintexts[i][target_byte] when present and diverse; else Fixed/Random binary class.
    let mut class_ids = vec![0usize; ds.num_traces];
    let mut num_classes = 2usize;
    if ds.plaintexts.len() >= ds.num_traces && ds.plaintexts.iter().all(|p| target_byte < p.len()) {
        let mut seen = [false; 16];
        for (i, pt) in ds.plaintexts.iter().take(ds.num_traces).enumerate() {
            let c = (pt[target_byte] & 0x0F) as usize;
            class_ids[i] = c;
            seen[c] = true;
        }
        let populated = seen.iter().filter(|&&b| b).count();
        if populated >= 4 {
            num_classes = 16;
        } else {
            for (i, &l) in labels.iter().enumerate() {
                class_ids[i] = usize::from(l != 0);
            }
            num_classes = 2;
        }
    } else {
        for (i, &l) in labels.iter().enumerate() {
            class_ids[i] = usize::from(l != 0);
        }
    }

    let mut snr_trace = vec![0.0f64; ns];
    let mut nicv_trace = vec![0.0f64; ns];
    let mut max_snr = 0.0f64;
    let mut peak_snr_sample = 0usize;
    let mut max_nicv = 0.0f64;
    let mut peak_nicv_sample = 0usize;

    for s in 0..ns {
        let mut c_sum = vec![0.0f64; num_classes];
        let mut c_cnt = vec![0usize; num_classes];
        let mut g_sum = 0.0f64;
        for (i, &cid) in class_ids.iter().enumerate() {
            let v = ds.traces[i][s];
            c_sum[cid] += v;
            c_cnt[cid] += 1;
            g_sum += v;
        }
        let g_mean = g_sum / ds.num_traces as f64;
        let total_var = ds
            .traces
            .iter()
            .map(|r| (r[s] - g_mean).powi(2))
            .sum::<f64>()
            / ds.num_traces as f64;

        let mut active_means = Vec::new();
        let mut c_means = vec![0.0f64; num_classes];
        for c in 0..num_classes {
            if c_cnt[c] >= 2 {
                c_means[c] = c_sum[c] / c_cnt[c] as f64;
                active_means.push(c_means[c]);
            }
        }
        if active_means.len() >= 2 {
            let m_of_m = active_means.iter().sum::<f64>() / active_means.len() as f64;
            let signal_var = active_means
                .iter()
                .map(|&m| (m - m_of_m).powi(2))
                .sum::<f64>()
                / active_means.len() as f64;

            let mut noise_vars = Vec::new();
            for c in 0..num_classes {
                if c_cnt[c] >= 2 {
                    let cm = c_means[c];
                    let nv: f64 = ds
                        .traces
                        .iter()
                        .enumerate()
                        .filter(|&(i, _)| class_ids[i] == c)
                        .map(|(_, r)| (r[s] - cm).powi(2))
                        .sum::<f64>()
                        / (c_cnt[c] as f64);
                    noise_vars.push(nv);
                }
            }
            let noise_mean = if !noise_vars.is_empty() {
                noise_vars.iter().sum::<f64>() / noise_vars.len() as f64
            } else {
                0.0
            };

            let snr = if noise_mean > 1e-12 {
                signal_var / noise_mean
            } else {
                0.0
            };
            let nicv = if total_var > 1e-12 {
                (signal_var / total_var).clamp(0.0, 1.0)
            } else {
                0.0
            };
            snr_trace[s] = snr;
            nicv_trace[s] = nicv;
            if snr > max_snr {
                max_snr = snr;
                peak_snr_sample = s;
            }
            if nicv > max_nicv {
                max_nicv = nicv;
                peak_nicv_sample = s;
            }
        }
    }

    // Optional 256-key Pearson CPA (when plaintexts are present)
    let cpa = if let Some(model) = cpa_model {
        if ds.plaintexts.len() >= ds.num_traces
            && ds.plaintexts.iter().all(|p| target_byte < p.len())
        {
            Some(run_trace_cpa(ds, model, target_byte, known_key_byte))
        } else {
            None
        }
    } else {
        None
    };

    let order1_pass = max_abs_t1 < TVLA_THRESHOLD;
    let order2_pass = max_abs_t2_uni < TVLA_THRESHOLD && max_abs_t2_biv < TVLA_THRESHOLD;
    let overall_pass = order1_pass && order2_pass;

    let timestamp_utc = current_utc_iso8601();
    let (key, signing_key_source) = resolve_signing_key();
    let payload = format!(
        "v3.4.0|trace_audit|{}|{}|{}x{}|t1={:.4}|t2u={:.4}|t2b={:.4}|snr={:.4}|nicv={:.4}|pass={}|{}",
        source_name,
        ds.format.as_str(),
        ds.num_traces,
        ds.num_samples,
        max_abs_t1,
        max_abs_t2_uni,
        max_abs_t2_biv,
        max_snr,
        max_nicv,
        overall_pass,
        timestamp_utc
    );
    let hmac_sha256_seal = hmac_sha256(&key, payload.as_bytes());

    Ok(TraceAuditReport {
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        source_name: source_name.to_string(),
        format: ds.format,
        sample_dtype: ds.sample_dtype.clone(),
        num_traces: ds.num_traces,
        fixed_traces: fixed_idx.len(),
        random_traces: rand_idx.len(),
        num_samples: ns,
        max_abs_t1,
        peak_t1_sample,
        order1_pass,
        t1_trace,
        max_abs_t2_uni,
        max_abs_t2_biv,
        peak_t2_pair,
        order2_pass,
        t2_uni_trace,
        t2_biv_bins: biv_bins,
        t2_biv_matrix,
        max_snr,
        peak_snr_sample,
        snr_trace,
        max_nicv,
        peak_nicv_sample,
        nicv_trace,
        cpa,
        overall_pass,
        timestamp_utc,
        signing_key_source,
        hmac_sha256_seal,
    })
}

fn run_trace_cpa(
    ds: &TraceDataset,
    model: CpaModel,
    target_byte: usize,
    known_key_byte: Option<u8>,
) -> TraceCpaSummary {
    let n = ds.num_traces;
    let ns = ds.num_samples;

    // Precompute trace column means & stddevs
    let mut t_mean = vec![0.0f64; ns];
    let mut t_norm = vec![0.0f64; ns];
    for s in 0..ns {
        let m = ds.traces.iter().map(|r| r[s]).sum::<f64>() / n as f64;
        t_mean[s] = m;
        let ss = ds.traces.iter().map(|r| (r[s] - m).powi(2)).sum::<f64>();
        t_norm[s] = ss.sqrt();
    }

    let mut best_k = 0u8;
    let mut best_r = -1.0f64;
    let mut second_r = -1.0f64;
    let mut best_sample = 0usize;
    let mut best_trace = vec![0.0f64; ns];

    let mut hyp = vec![0.0f64; n];
    let mut cur_trace = vec![0.0f64; ns];

    for k in 0u16..256 {
        let kb = k as u8;
        let mut h_sum = 0.0f64;
        for (i, pt) in ds.plaintexts.iter().take(n).enumerate() {
            let x = pt[target_byte] ^ kb;
            let hw = match model {
                CpaModel::AesSboxHw => AES_SBOX[x as usize].count_ones() as f64,
                CpaModel::XorHw => x.count_ones() as f64,
            };
            hyp[i] = hw;
            h_sum += hw;
        }
        let h_mean = h_sum / n as f64;
        let h_norm = hyp
            .iter()
            .map(|&h| (h - h_mean).powi(2))
            .sum::<f64>()
            .sqrt();
        if h_norm < 1e-12 {
            continue;
        }

        let mut k_max_r = 0.0f64;
        let mut k_peak_s = 0usize;
        for s in 0..ns {
            let r = if t_norm[s] > 1e-12 {
                let cov: f64 = ds
                    .traces
                    .iter()
                    .enumerate()
                    .map(|(i, row)| (hyp[i] - h_mean) * (row[s] - t_mean[s]))
                    .sum();
                cov / (h_norm * t_norm[s])
            } else {
                0.0
            };
            cur_trace[s] = r;
            if r.abs() > k_max_r {
                k_max_r = r.abs();
                k_peak_s = s;
            }
        }

        if k_max_r > best_r {
            second_r = best_r;
            best_r = k_max_r;
            best_k = kb;
            best_sample = k_peak_s;
            best_trace.copy_from_slice(&cur_trace);
        } else if k_max_r > second_r {
            second_r = k_max_r;
        }
    }

    let margin_ratio = if second_r > 1e-9 {
        best_r / second_r
    } else {
        best_r
    };
    TraceCpaSummary {
        model: model.as_str().to_string(),
        target_byte,
        best_key_byte: best_k,
        best_abs_r: best_r.max(0.0),
        second_best_abs_r: second_r.max(0.0),
        margin_ratio,
        peak_sample: best_sample,
        key_recovered_hint: known_key_byte.map(|kk| kk == best_k),
        corr_trace: best_trace,
    }
}

/// Generate a realistic deterministic binary `.npy` or `.trs` oscilloscope fixture for instant testing.
///
/// Returns `(raw_file_bytes, labels, plaintexts, known_key_byte, filename)`.
pub fn generate_lab_trace_fixture(
    kind: LabFixtureKind,
    num_traces: usize,
    num_samples: usize,
    seed: u64,
) -> (Vec<u8>, Vec<u8>, Vec<Vec<u8>>, u8, &'static str) {
    let n = num_traces.clamp(100, 4000);
    let ns = num_samples.clamp(32, 256);
    let known_key: u8 = 0x2B;
    let mut rng = seed ^ 0x5CA1_3400_CAFE;
    fn splitmix_next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn sample_noise(state: &mut u64) -> f64 {
        // Approximate zero-mean unit-variance Gaussian via sum of 6 uniforms
        let mut acc = 0.0f64;
        for _ in 0..6 {
            acc += ((splitmix_next(state) >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) - 0.5;
        }
        acc * std::f64::consts::SQRT_2
    }

    let mut traces = vec![vec![0.0f64; ns]; n];
    let mut labels = Vec::with_capacity(n);
    let mut plaintexts = Vec::with_capacity(n);
    let mut trs_meta = Vec::with_capacity(n);

    let poi_a = (ns * 3) / 10;
    let poi_b = (ns * 7) / 10;

    for (i, trace_row) in traces.iter_mut().enumerate().take(n) {
        let is_rand = (i & 1) as u8;
        labels.push(is_rand);
        let mut pt = vec![0u8; 16];
        if is_rand == 0 {
            // Fixed TVLA plaintext: 0x48 ^ 0x2B = 0x63 -> AES_SBOX[0x63] = 0xFB (HW = 7 vs random mean 4.0)
            pt[0] = 0x48;
            pt[1] = 0x43;
        } else {
            for b in &mut pt {
                *b = (splitmix_next(&mut rng) & 0xFF) as u8;
            }
        }
        plaintexts.push(pt.clone());

        let mut meta = pt.clone();
        meta.push(is_rand); // 17th byte encodes TVLA label in .trs
        trs_meta.push(meta);

        let sbox_out = AES_SBOX[(pt[0] ^ known_key) as usize];
        let secret_bit = (sbox_out & 1) as i8; // 0 or 1
        let m1 = (splitmix_next(&mut rng) & 1) as u8;
        let m2 = (splitmix_next(&mut rng) & 1) as u8;

        for (s, cell) in trace_row.iter_mut().enumerate() {
            // Realistic CMOS switching baseline + thermal measurement noise
            let clk_ripple = 12.0 + 1.8 * ((s as f64) * 0.45).sin();
            let mut val = clk_ripple + 0.85 * sample_noise(&mut rng);

            match kind {
                LabFixtureKind::UnprotectedAesNpy => {
                    // Direct 1st-order AES SubBytes Hamming-Weight leakage around poi_a
                    if s == poi_a {
                        val += 1.65 * (sbox_out.count_ones() as f64);
                    } else if s + 1 == poi_a || s == poi_a + 1 {
                        val += 0.55 * (sbox_out.count_ones() as f64);
                    }
                }
                LabFixtureKind::MaskedDom1Trs => {
                    // 2-share DOM d=1: share 0 at poi_a, share 1 at poi_b -> zero 1st-order marginal,
                    // strong 2nd-order bivariate product correlation!
                    let sh0 = ((secret_bit as u8) ^ m1) as f64;
                    let sh1 = m1 as f64;
                    if s == poi_a {
                        val += 3.2 * (sh0 - 0.5);
                    }
                    if s == poi_b {
                        val += 3.2 * (sh1 - 0.5);
                    }
                }
                LabFixtureKind::HardenedDom2Trs => {
                    // 3-share DOM d=2: any 1 or 2 shares are independent of secret_bit!
                    let sh0 = ((secret_bit as u8) ^ m1 ^ m2) as f64;
                    let sh1 = m1 as f64;
                    let sh2 = m2 as f64;
                    if s == poi_a {
                        val += 2.2 * (sh0 - 0.5);
                    }
                    if s == (poi_a + poi_b) / 2 {
                        val += 2.2 * (sh1 - 0.5);
                    }
                    if s == poi_b {
                        val += 2.2 * (sh2 - 0.5);
                    }
                }
            }
            *cell = val;
        }
    }

    let raw = match kind {
        LabFixtureKind::UnprotectedAesNpy => encode_npy_f32(&traces),
        LabFixtureKind::MaskedDom1Trs | LabFixtureKind::HardenedDom2Trs => {
            encode_trs_f32(&traces, &trs_meta)
        }
    };
    (raw, labels, plaintexts, known_key, kind.filename())
}

/// Export a real-trace audit report as SARIF v2.1.0 for GitHub Code Scanning.
pub fn trace_audit_to_sarif(report: &TraceAuditReport) -> String {
    let mut results = Vec::new();
    let uri = escape_json_string(&report.source_name);

    if !report.order1_pass {
        results.push(format!(
            "{{\"ruleId\":\"THERMO-TRACE-TVLA1\",\"level\":\"error\",\"message\":{{\"text\":\"1st-order real-trace TVLA FAILED: max |t1| = {:.2} (>= 4.5) at sample {}\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}]}}",
            report.max_abs_t1, report.peak_t1_sample, uri
        ));
    }
    if !report.order2_pass {
        results.push(format!(
            "{{\"ruleId\":\"THERMO-TRACE-TVLA2\",\"level\":\"error\",\"message\":{{\"text\":\"2nd-order real-trace TVLA FAILED: max |t2_uni| = {:.2}, max |t2_biv| = {:.2} at bin pair ({},{})\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}]}}",
            report.max_abs_t2_uni,
            report.max_abs_t2_biv,
            report.peak_t2_pair.0,
            report.peak_t2_pair.1,
            uri
        ));
    }
    if let Some(cpa) = &report.cpa
        && cpa.best_abs_r >= 0.35
        && cpa.margin_ratio >= 1.35
    {
        results.push(format!(
            "{{\"ruleId\":\"THERMO-TRACE-CPA\",\"level\":\"warning\",\"message\":{{\"text\":\"Pearson CPA detected strong key correlation: best key 0x{:02X} (|r|={:.3}, margin={:.2}x) at sample {}\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}]}}",
            cpa.best_key_byte, cpa.best_abs_r, cpa.margin_ratio, cpa.peak_sample, uri
        ));
    }
    if results.is_empty() {
        results.push(format!(
            "{{\"ruleId\":\"THERMO-TRACE-PASS\",\"level\":\"note\",\"message\":{{\"text\":\"Real-trace FIPS 140-3 TVLA PASSED: |t1|={:.2}, |t2_biv|={:.2}, SNR={:.4}, NICV={:.4} across {} traces\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}]}}",
            report.max_abs_t1,
            report.max_abs_t2_biv,
            report.max_snr,
            report.max_nicv,
            report.num_traces,
            uri
        ));
    }

    format!(
        "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\"name\":\"thermo_sim Real-Trace SCA Suite\",\"version\":\"{}\",\"informationUri\":\"https://github.com/Blobicue/thermo_sim\"}}}},\"results\":[{}]}}]}}",
        escape_json_string(&report.tool_version),
        results.join(",")
    )
}

/// Export a standalone HMAC-SHA256 sealed HTML report for real oscilloscope traces.
pub fn trace_audit_to_html(report: &TraceAuditReport) -> String {
    let status = if report.overall_pass { "PASS" } else { "FAIL" };
    let color = if report.overall_pass {
        "#10b981"
    } else {
        "#f43f5e"
    };
    let cpa_html = match &report.cpa {
        Some(c) => format!(
            "<p><strong>CPA ({})</strong>: Best Key <code>0x{:02X}</code> |r|={:.3} (2nd={:.3}, margin={:.2}x @ sample {})</p>",
            c.model,
            c.best_key_byte,
            c.best_abs_r,
            c.second_best_abs_r,
            c.margin_ratio,
            c.peak_sample
        ),
        None => "<p><strong>CPA</strong>: Not run (no plaintext bytes supplied)</p>".to_string(),
    };
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\"><title>thermo_sim Real-Trace Audit — {}</title>\
<style>body{{background:#070d1b;color:#e2e8f0;font-family:system-ui,sans-serif;max-width:920px;margin:2rem auto;padding:1rem;}}\
.card{{background:#0f172a;border:1px solid #334155;border-radius:10px;padding:1.2rem;margin-bottom:1rem;}}\
.badge{{display:inline-block;padding:0.25rem 0.65rem;border-radius:999px;font-weight:700;background:{};color:#070d1b;}}</style></head><body>\
<h1>thermo_sim v{} Real Hardware Trace Compliance Certificate</h1>\
<div class=\"card\"><span class=\"badge\">{}</span> <strong>{}</strong> ({} / {}, {} traces &times; {} samples)<br>\
<small>UTC: {} &middot; HMAC-SHA256 ({}): <code>{}</code></small></div>\
<div class=\"card\"><h3>Statistical Verification Summary</h3>\
<p><strong>1st-Order TVLA:</strong> max |t1| = {:.3} @ sample {} ({})</p>\
<p><strong>2nd-Order TVLA:</strong> max |t2_uni| = {:.3}, max |t2_biv| = {:.3} @ bin ({},{}) ({})</p>\
<p><strong>Leakage Localization:</strong> max SNR = {:.4} (@ sample {}), max NICV = {:.4} (@ sample {})</p>\
{}</div></body></html>",
        report.source_name,
        color,
        report.tool_version,
        status,
        report.source_name,
        report.format.as_str(),
        report.sample_dtype,
        report.num_traces,
        report.num_samples,
        report.timestamp_utc,
        report.signing_key_source,
        report.hmac_sha256_seal,
        report.max_abs_t1,
        report.peak_t1_sample,
        if report.order1_pass { "PASS" } else { "FAIL" },
        report.max_abs_t2_uni,
        report.max_abs_t2_biv,
        report.peak_t2_pair.0,
        report.peak_t2_pair.1,
        if report.order2_pass { "PASS" } else { "FAIL" },
        report.max_snr,
        report.peak_snr_sample,
        report.max_nicv,
        report.peak_nicv_sample,
        cpa_html
    )
}

fn fmt_f64_vec(v: &[f64]) -> String {
    let mut s = String::from("[");
    for (i, &x) in v.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let _ = write!(s, "{x:.4}");
    }
    s.push(']');
    s
}

/// Serialize a `TraceAuditReport` cleanly into JSON.
pub fn trace_audit_to_json(report: &TraceAuditReport) -> String {
    let mut biv = String::from("[");
    for (i, row) in report.t2_biv_matrix.iter().enumerate() {
        if i > 0 {
            biv.push(',');
        }
        biv.push_str(&fmt_f64_vec(row));
    }
    biv.push(']');

    let cpa_json = match &report.cpa {
        Some(c) => format!(
            "{{\"model\":\"{}\",\"target_byte\":{},\"best_key_byte\":{},\"best_key_hex\":\"0x{:02X}\",\"best_abs_r\":{:.4},\"second_best_abs_r\":{:.4},\"margin_ratio\":{:.3},\"peak_sample\":{},\"corr_trace\":{}}}",
            escape_json_string(&c.model),
            c.target_byte,
            c.best_key_byte,
            c.best_key_byte,
            c.best_abs_r,
            c.second_best_abs_r,
            c.margin_ratio,
            c.peak_sample,
            fmt_f64_vec(&c.corr_trace)
        ),
        None => "null".to_string(),
    };

    format!(
        "{{\"source_name\":\"{}\",\"format\":\"{}\",\"sample_dtype\":\"{}\",\"num_traces\":{},\"fixed_traces\":{},\"random_traces\":{},\"num_samples\":{},\"max_abs_t1\":{:.4},\"peak_t1_sample\":{},\"order1_pass\":{},\"t1_trace\":{},\"max_abs_t2_uni\":{:.4},\"max_abs_t2_biv\":{:.4},\"peak_t2_pair\":[{},{}],\"order2_pass\":{},\"t2_biv_matrix\":{},\"max_snr\":{:.5},\"peak_snr_sample\":{},\"snr_trace\":{},\"max_nicv\":{:.5},\"peak_nicv_sample\":{},\"nicv_trace\":{},\"cpa\":{},\"overall_pass\":{},\"timestamp_utc\":\"{}\",\"hmac_sha256_seal\":\"{}\"}}",
        escape_json_string(&report.source_name),
        report.format.as_str(),
        escape_json_string(&report.sample_dtype),
        report.num_traces,
        report.fixed_traces,
        report.random_traces,
        report.num_samples,
        report.max_abs_t1,
        report.peak_t1_sample,
        report.order1_pass,
        fmt_f64_vec(&report.t1_trace),
        report.max_abs_t2_uni,
        report.max_abs_t2_biv,
        report.peak_t2_pair.0,
        report.peak_t2_pair.1,
        report.order2_pass,
        biv,
        report.max_snr,
        report.peak_snr_sample,
        fmt_f64_vec(&report.snr_trace),
        report.max_nicv,
        report.peak_nicv_sample,
        fmt_f64_vec(&report.nicv_trace),
        cpa_json,
        report.overall_pass,
        escape_json_string(&report.timestamp_utc),
        escape_json_string(&report.hmac_sha256_seal)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_npy_roundtrip_and_unprotected_aes_cpa_recovery() {
        let (raw, labels, pts, true_key, fname) =
            generate_lab_trace_fixture(LabFixtureKind::UnprotectedAesNpy, 400, 48, 0x1337);
        let ds = auto_parse_traces(&raw, fname, Some(&labels), Some(&pts))
            .expect("parse generated .npy");
        assert_eq!(ds.format, TraceFormat::Npy);
        assert_eq!(ds.num_traces, 400);
        assert_eq!(ds.num_samples, 48);

        let rep = analyze_trace_dataset(&ds, fname, Some(CpaModel::AesSboxHw), 0, Some(true_key))
            .expect("analyze .npy");
        assert!(!rep.order1_pass, "unprotected AES must fail 1st-order TVLA");
        assert!(
            rep.max_abs_t1 > 10.0,
            "expected strong |t1|, got {}",
            rep.max_abs_t1
        );
        assert!(
            rep.max_snr > 0.25,
            "expected clear SNR peak, got {}",
            rep.max_snr
        );
        assert!(
            rep.max_nicv > 0.20,
            "expected clear NICV peak, got {}",
            rep.max_nicv
        );
        let cpa = rep.cpa.as_ref().expect("CPA result");
        assert_eq!(
            cpa.best_key_byte, true_key,
            "CPA must recover exact AES key byte 0x2B"
        );
        assert!(
            cpa.best_abs_r > 0.5,
            "expected high Pearson |r|, got {}",
            cpa.best_abs_r
        );

        let sarif = trace_audit_to_sarif(&rep);
        assert!(sarif.contains("THERMO-TRACE-TVLA1"));
        assert!(sarif.contains("2.1.0"));
        let html = trace_audit_to_html(&rep);
        assert!(html.contains(&rep.hmac_sha256_seal));
    }

    #[test]
    fn test_trs_roundtrip_dom_d1_vs_dom_d2_hierarchy() {
        let (raw_d1, _, _, _, fn_d1) =
            generate_lab_trace_fixture(LabFixtureKind::MaskedDom1Trs, 800, 48, 0x2026);
        let ds_d1 = auto_parse_traces(&raw_d1, fn_d1, None, None).expect("parse d=1 .trs");
        assert_eq!(ds_d1.format, TraceFormat::Trs);
        let rep_d1 = analyze_trace_dataset(&ds_d1, fn_d1, Some(CpaModel::AesSboxHw), 0, Some(0x2B))
            .expect("analyze d=1 .trs");
        assert!(
            rep_d1.order1_pass,
            "2-share DOM d=1 must pass 1st-order TVLA (got |t1|={:.2})",
            rep_d1.max_abs_t1
        );
        assert!(
            !rep_d1.order2_pass,
            "2-share DOM d=1 must FAIL 2nd-order bivariate TVLA (got |t2_biv|={:.2})",
            rep_d1.max_abs_t2_biv
        );

        let (raw_d2, _, _, _, fn_d2) =
            generate_lab_trace_fixture(LabFixtureKind::HardenedDom2Trs, 800, 48, 0x2026);
        let ds_d2 = auto_parse_traces(&raw_d2, fn_d2, None, None).expect("parse d=2 .trs");
        let rep_d2 = analyze_trace_dataset(&ds_d2, fn_d2, Some(CpaModel::AesSboxHw), 0, Some(0x2B))
            .expect("analyze d=2 .trs");
        assert!(
            rep_d2.order1_pass && rep_d2.order2_pass && rep_d2.overall_pass,
            "3-share DOM d=2 must PASS both 1st & 2nd-order TVLA (|t1|={:.2}, |t2_biv|={:.2})",
            rep_d2.max_abs_t1,
            rep_d2.max_abs_t2_biv
        );
        let sarif = trace_audit_to_sarif(&rep_d2);
        assert!(sarif.contains("THERMO-TRACE-PASS"));
    }

    #[test]
    fn test_csv_parser_with_labels_and_hex_plaintexts() {
        let mut csv = String::from("label,pt,s0,s1,s2,s3\n");
        for i in 0..40 {
            let lbl = i & 1;
            let pt = if lbl == 0 { 0x32u8 } else { (i * 19) as u8 };
            let leak = if lbl == 0 { 5.0 } else { 0.0 };
            let _ = writeln!(csv, "{lbl},0x{pt:02X},1.0,{:.2},2.0,3.0", 10.0 + leak);
        }
        let ds = parse_csv_traces(&csv).expect("parse CSV");
        assert_eq!(ds.num_traces, 40);
        assert_eq!(ds.num_samples, 4);
        assert_eq!(ds.labels.len(), 40);
        assert_eq!(ds.plaintexts.len(), 40);
        let rep = analyze_trace_dataset(&ds, "bench.csv", None, 0, None).expect("analyze CSV");
        assert!(!rep.order1_pass);
        assert_eq!(rep.peak_t1_sample, 1);
    }
}
