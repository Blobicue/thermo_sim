//! Zero-Dependency Binary GDSII Stream (v6.0) Tapeout Writer, Round-Trip Parser
//! & Independent Fail-Closed Physical DRC / LVS Sign-Off Engine (`gdsii`)
//!
//! Emits authentic IEEE/Calma GDSII Stream binary `.gds` files (big-endian records + genuine
//! IBM Excess-64 floating-point `UNITS` encoding) openable directly in **KLayout** and **Magic**:
//!
//! | GDS Layer | Datatype | Contents                                                   |
//! |-----------|----------|------------------------------------------------------------|
//! | 0         | 0        | Silicon Die Boundary (`DIEAREA`)                           |
//! | 1         | 0        | Legalized 5nm Standard Cells / Macros + `TEXT` labels      |
//! | 2         | 0        | Clock Tree `CLK_ROOT_ICG` & `CLKBUF_X4` buffers + `TEXT`   |
//! | 10        | 0        | M1 Pin Contact Pads (`M1.PIN`) + `PIN:<nid>:<cell>` ports  |
//! | 11        | 0        | Metal 1 (Horizontal, 20 nm) signal `PATH` wires            |
//! | 12        | 0        | Metal 2 (Horizontal, 20 nm) signal `PATH` wires            |
//! | 13        | 0        | Metal 3 (Vertical, 24 nm) signal `PATH` wires              |
//! | 14        | 0        | Metal 4 (Vertical, 24 nm) signal `PATH` wires              |
//! | 15        | 0        | Metal 5 (Horizontal, 48 nm) Clock H-Tree `PATH` wires      |
//! | 16        | 0        | Metal 6 (Vertical, 48 nm) Clock H-Tree `PATH` wires        |
//! | 21        | 0        | Via12 square contact cuts (20 nm x 20 nm)                  |
//! | 22        | 0        | Via23 square contact cuts (20 nm x 20 nm)                  |
//! | 23        | 0        | Via34 square contact cuts (20 nm x 20 nm)                  |
//! | 24        | 0        | Via45 clock drop cuts (24 nm x 24 nm)                      |
//! | 25        | 0        | Via56 clock H-Tree via cuts (24 nm x 24 nm)                |
//!
//! Database unit = `1 nm` (`user_unit = 1e-3 um`, `meters_per_dbu = 1e-9 m`).

use crate::clock_tree::ClockTreeReport;
use crate::manhattan_router::RoutingReport;
use crate::physical_layout::{LayoutNetlist, LayoutReport};
use std::collections::{BTreeMap, BTreeSet};

// Standard Calma / IEEE GDSII v6.0 Record Type Codes
const REC_HEADER: u16 = 0x0002;
const REC_BGNLIB: u16 = 0x0102;
const REC_LIBNAME: u16 = 0x0206;
const REC_UNITS: u16 = 0x0305;
const REC_ENDLIB: u16 = 0x0400;
const REC_BGNSTR: u16 = 0x0502;
const REC_STRNAME: u16 = 0x0606;
const REC_ENDSTR: u16 = 0x0700;
const REC_BOUNDARY: u16 = 0x0800;
const REC_PATH: u16 = 0x0900;
const REC_TEXT: u16 = 0x0C00;
const REC_LAYER: u16 = 0x0D02;
const REC_DATATYPE: u16 = 0x0E02;
const REC_WIDTH: u16 = 0x0F03;
const REC_XY: u16 = 0x1003;
const REC_ENDEL: u16 = 0x1100;
const REC_TEXTTYPE: u16 = 0x1602;
const REC_STRING: u16 = 0x1906;

/// 5nm FinFET PDK Foundry DRC Rules (nm).
pub const DRC_MIN_WIDTH_M1_M2_NM: i32 = 20;
pub const DRC_MIN_WIDTH_M3_M4_NM: i32 = 24;
pub const DRC_MIN_WIDTH_M5_M6_NM: i32 = 48;
pub const DRC_MIN_SPACE_M1_M4_NM: i32 = 20;
pub const DRC_MIN_SPACE_M5_M6_NM: i32 = 48;

/// Summary extracted by our zero-dep binary GDSII round-trip parser (`verify_gdsii_stream`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdsVerificationSummary {
    pub version: u16,
    pub lib_name: String,
    pub cell_name: String,
    pub total_records: usize,
    pub boundary_count: usize,
    pub path_count: usize,
    pub text_count: usize,
    pub layer_element_counts: BTreeMap<i16, usize>,
    pub byte_len: usize,
}

/// Complete independent, fail-closed Binary GDSII Physical DRC + Polygon-Extracted LVS Report.
/// Produced strictly from raw `.gds` bytes and the schematic `LayoutNetlist` (zero trust in router).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdsDrcLvsReport {
    /// DRC rule counts (all must be `0` for `drc_clean == true`).
    pub drc_die_enclosure_violations: usize,
    pub drc_cell_overlap_violations: usize,
    pub drc_min_width_violations: usize,
    pub drc_min_spacing_violations: usize,
    pub drc_via_enclosure_violations: usize,
    pub drc_total_violations: usize,
    pub drc_clean: bool,
    /// LVS netlist extraction counts (must match schematic with 0 opens and 0 shorts).
    pub lvs_schematic_devices: usize,
    pub lvs_extracted_devices: usize,
    pub lvs_missing_devices: usize,
    pub lvs_schematic_nets: usize,
    pub lvs_extracted_signal_components: usize,
    pub lvs_open_nets: usize,
    pub lvs_shorted_nets: usize,
    pub lvs_expected_clock_sinks: usize,
    pub lvs_connected_clock_sinks: usize,
    pub lvs_clock_opens: usize,
    pub lvs_clean: bool,
    /// True iff BOTH physical DRC and polygon-extracted LVS are 100% clean.
    pub tapeout_signoff_pass: bool,
    /// First few human-readable violation diagnostics (empty when clean).
    pub diagnostics: Vec<String>,
}

/// Encode a positive IEEE-754 `f64` into the 8-byte IBM System/360 Excess-64 floating-point
/// format mandated by the GDSII Stream `UNITS` record (`0x0305`).
pub fn f64_to_gds_real8(val: f64) -> [u8; 8] {
    if val == 0.0 || !val.is_finite() {
        return [0u8; 8];
    }
    let sign_bit: u8 = if val < 0.0 { 0x80 } else { 0x00 };
    let mut mant = val.abs();
    let mut exp_base16: i32 = 0;

    while mant >= 1.0 {
        mant /= 16.0;
        exp_base16 += 1;
    }
    while mant < (1.0 / 16.0) {
        mant *= 16.0;
        exp_base16 -= 1;
    }

    let biased_exp = (exp_base16 + 64).clamp(0, 127) as u8;
    // Extract 56-bit base-2 mantissa fraction in `[1/16, 1)`
    let scaled = (mant * ((1u64 << 56) as f64)).round() as u64;
    let frac = scaled & 0x00FF_FFFF_FFFF_FFFF;

    let mut out = [0u8; 8];
    out[0] = sign_bit | biased_exp;
    out[1] = ((frac >> 48) & 0xFF) as u8;
    out[2] = ((frac >> 40) & 0xFF) as u8;
    out[3] = ((frac >> 32) & 0xFF) as u8;
    out[4] = ((frac >> 24) & 0xFF) as u8;
    out[5] = ((frac >> 16) & 0xFF) as u8;
    out[6] = ((frac >> 8) & 0xFF) as u8;
    out[7] = (frac & 0xFF) as u8;
    out
}

fn push_record_empty(buf: &mut Vec<u8>, rec_type: u16) {
    buf.extend_from_slice(&4u16.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
}

fn push_record_i16(buf: &mut Vec<u8>, rec_type: u16, vals: &[i16]) {
    let len = (4 + vals.len() * 2) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
    for &v in vals {
        buf.extend_from_slice(&v.to_be_bytes());
    }
}

fn push_record_i32(buf: &mut Vec<u8>, rec_type: u16, vals: &[i32]) {
    let len = (4 + vals.len() * 4) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
    for &v in vals {
        buf.extend_from_slice(&v.to_be_bytes());
    }
}

fn push_record_str(buf: &mut Vec<u8>, rec_type: u16, text: &str) {
    let mut bytes = text.as_bytes().to_vec();
    if bytes.len() % 2 == 1 {
        bytes.push(0); // GDSII requires even byte lengths for ASCII records
    }
    let len = (4 + bytes.len()) as u16;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(&rec_type.to_be_bytes());
    buf.extend_from_slice(&bytes);
}

fn push_boundary_rect(
    buf: &mut Vec<u8>,
    layer: i16,
    x1_nm: i32,
    y1_nm: i32,
    x2_nm: i32,
    y2_nm: i32,
) {
    push_record_empty(buf, REC_BOUNDARY);
    push_record_i16(buf, REC_LAYER, &[layer]);
    push_record_i16(buf, REC_DATATYPE, &[0]);
    push_record_i32(
        buf,
        REC_XY,
        &[
            x1_nm, y1_nm, x2_nm, y1_nm, x2_nm, y2_nm, x1_nm, y2_nm, x1_nm, y1_nm,
        ],
    );
    push_record_empty(buf, REC_ENDEL);
}

fn push_metal_path(
    buf: &mut Vec<u8>,
    layer: i16,
    width_nm: i32,
    x1_nm: i32,
    y1_nm: i32,
    x2_nm: i32,
    y2_nm: i32,
) {
    push_record_empty(buf, REC_PATH);
    push_record_i16(buf, REC_LAYER, &[layer]);
    push_record_i16(buf, REC_DATATYPE, &[0]);
    push_record_i32(buf, REC_WIDTH, &[width_nm]);
    push_record_i32(buf, REC_XY, &[x1_nm, y1_nm, x2_nm, y2_nm]);
    push_record_empty(buf, REC_ENDEL);
}

fn push_text_label(buf: &mut Vec<u8>, layer: i16, x_nm: i32, y_nm: i32, text: &str) {
    push_record_empty(buf, REC_TEXT);
    push_record_i16(buf, REC_LAYER, &[layer]);
    push_record_i16(buf, REC_TEXTTYPE, &[0]);
    push_record_i32(buf, REC_XY, &[x_nm, y_nm]);
    push_record_str(buf, REC_STRING, text);
    push_record_empty(buf, REC_ENDEL);
}

fn sanitize_gds_name(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(32)
        .collect();
    if s.is_empty() {
        "THERMO_TOP".to_string()
    } else {
        s
    }
}

/// Export a legalized 5nm physical layout + M1-M4 Manhattan routing into an authentic binary
/// GDSII Stream v6.0 (`.gds`) byte buffer ready to open in KLayout or Magic.
pub fn export_layout_gdsii(layout: &LayoutReport, routing: &RoutingReport) -> Vec<u8> {
    export_layout_gdsii_with_cts(layout, routing, None)
}

/// Export a complete 5nm physical tapeout (Die + Cells + M1-M4 Signal Routing + Optional M5/M6
/// H-Tree Clock Network + `CLKBUF_X4` + `M1.PIN` LVS port contacts) to binary GDSII Stream v6.0.
pub fn export_layout_gdsii_with_cts(
    layout: &LayoutReport,
    routing: &RoutingReport,
    cts: Option<&ClockTreeReport>,
) -> Vec<u8> {
    let extra = cts.map_or(0, |c| c.segments.len() * 64 + c.buffers.len() * 96);
    let mut buf =
        Vec::with_capacity(4096 + layout.cells.len() * 96 + routing.segments.len() * 64 + extra);
    let top_name = sanitize_gds_name(&layout.design_name);

    // 1. GDSII v6.0 Header & Library Metadata (DBU = 1 nm)
    push_record_i16(&mut buf, REC_HEADER, &[600]); // GDSII v6.0
    push_record_i16(
        &mut buf,
        REC_BGNLIB,
        &[2026, 12, 10, 12, 0, 0, 2026, 12, 10, 12, 0, 0],
    );
    push_record_str(&mut buf, REC_LIBNAME, "THERMO_SIM_5NM_LIB");

    // UNITS: user_unit = 0.001 um (1 nm), meters_per_dbu = 1e-9 m
    buf.extend_from_slice(&20u16.to_be_bytes());
    buf.extend_from_slice(&REC_UNITS.to_be_bytes());
    buf.extend_from_slice(&f64_to_gds_real8(1.0e-3));
    buf.extend_from_slice(&f64_to_gds_real8(1.0e-9));

    // 2. Top-Level Silicon Cell Structure
    push_record_i16(
        &mut buf,
        REC_BGNSTR,
        &[2026, 12, 10, 12, 0, 0, 2026, 12, 10, 12, 0, 0],
    );
    push_record_str(&mut buf, REC_STRNAME, &top_name);

    // Layer 0: Die Boundary Rectangle
    let die_w_nm = (layout.die_width_um * 1000.0).round() as i32;
    let die_h_nm = (layout.die_height_um * 1000.0).round() as i32;
    push_boundary_rect(&mut buf, 0, 0, 0, die_w_nm, die_h_nm);

    // Layer 1: Legalized 5nm Cells / Macro Boundaries + Cell Labels
    for c in &layout.cells {
        let x1 = ((c.x_um * 1000.0).round() as i32).clamp(0, die_w_nm);
        let y1 = ((c.y_um * 1000.0).round() as i32).clamp(0, die_h_nm);
        let x2 = (((c.x_um + c.width_um) * 1000.0).round() as i32).clamp(x1 + 1, die_w_nm);
        let y2 = (((c.y_um + c.height_um) * 1000.0).round() as i32).clamp(y1 + 1, die_h_nm);
        push_boundary_rect(&mut buf, 1, x1, y1, x2, y2);
        push_text_label(&mut buf, 1, (x1 + x2) / 2, (y1 + y2) / 2, &c.name);
    }

    // Layer 10: Physical M1 Pin Contact Pads + LVS Port TEXT Labels
    for tap in &routing.pin_taps {
        let cx = ((tap.x_um * 1000.0).round() as i32).clamp(10, die_w_nm - 10);
        let cy = ((tap.y_um * 1000.0).round() as i32).clamp(10, die_h_nm - 10);
        push_boundary_rect(&mut buf, 10, cx - 10, cy - 10, cx + 10, cy + 10);
        let port_label = format!("PIN:{}:{}", tap.net_id, tap.cell_name);
        push_text_label(&mut buf, 10, cx, cy, &port_label);
    }

    // Layers 11..14: Orthogonal M1-M4 Signal Metal Wires (20 nm M1/M2, 24 nm M3/M4)
    for seg in &routing.segments {
        let gds_layer = 10 + (seg.layer as i16);
        let width_nm = if seg.layer <= 2 {
            DRC_MIN_WIDTH_M1_M2_NM
        } else {
            DRC_MIN_WIDTH_M3_M4_NM
        };
        let half = width_nm / 2;
        let x1 = ((seg.x1_um * 1000.0).round() as i32).clamp(half, die_w_nm - half);
        let y1 = ((seg.y1_um * 1000.0).round() as i32).clamp(half, die_h_nm - half);
        let x2 = ((seg.x2_um * 1000.0).round() as i32).clamp(half, die_w_nm - half);
        let y2 = ((seg.y2_um * 1000.0).round() as i32).clamp(half, die_h_nm - half);
        push_metal_path(&mut buf, gds_layer, width_nm, x1, y1, x2, y2);
    }

    // Layers 21..23: Square Via12 / Via23 / Via34 Contact Cuts (20 nm x 20 nm)
    for via in &routing.vias {
        let gds_layer = 20 + (via.lower_layer as i16);
        let cx = ((via.x_um * 1000.0).round() as i32).clamp(10, die_w_nm - 10);
        let cy = ((via.y_um * 1000.0).round() as i32).clamp(10, die_h_nm - 10);
        push_boundary_rect(&mut buf, gds_layer, cx - 10, cy - 10, cx + 10, cy + 10);
    }

    // Optional Clock-Tree Synthesis Layers: Layer 2 (CLKBUF/ICG), Layer 15/16 (M5/M6), Layer 24/25 (Via45/Via56)
    if let Some(tree) = cts {
        for b in &tree.buffers {
            let hw = ((b.width_um * 500.0).round() as i32).max(20);
            let hh = ((b.height_um * 500.0).round() as i32).max(20);
            let cx = ((b.x_um * 1000.0).round() as i32).clamp(hw, die_w_nm - hw);
            let cy = ((b.y_um * 1000.0).round() as i32).clamp(hh, die_h_nm - hh);
            push_boundary_rect(&mut buf, 2, cx - hw, cy - hh, cx + hw, cy + hh);
            push_text_label(&mut buf, 2, cx, cy, &b.name);
        }
        for seg in &tree.segments {
            let gds_layer = 10 + (seg.layer as i16); // 15 = M5, 16 = M6
            let width_nm = DRC_MIN_WIDTH_M5_M6_NM;
            let half = width_nm / 2;
            let x1 = ((seg.x1_um * 1000.0).round() as i32).clamp(half, die_w_nm - half);
            let y1 = ((seg.y1_um * 1000.0).round() as i32).clamp(half, die_h_nm - half);
            let x2 = ((seg.x2_um * 1000.0).round() as i32).clamp(half, die_w_nm - half);
            let y2 = ((seg.y2_um * 1000.0).round() as i32).clamp(half, die_h_nm - half);
            push_metal_path(&mut buf, gds_layer, width_nm, x1, y1, x2, y2);
        }
        for via in &tree.vias {
            let gds_layer = 20 + (via.lower_layer as i16); // 24 = Via45, 25 = Via56
            let cx = ((via.x_um * 1000.0).round() as i32).clamp(12, die_w_nm - 12);
            let cy = ((via.y_um * 1000.0).round() as i32).clamp(12, die_h_nm - 12);
            push_boundary_rect(&mut buf, gds_layer, cx - 12, cy - 12, cx + 12, cy + 12);
        }
    }

    push_record_empty(&mut buf, REC_ENDSTR);
    push_record_empty(&mut buf, REC_ENDLIB);
    buf
}

/// Zero-dependency binary GDSII Stream round-trip parser & structural validator.
/// Verifies big-endian record framing, HEADER v6.0, balanced BGNLIB/ENDLIB, BGNSTR/ENDSTR,
/// element closures, polygon/path XY counts, and returns per-layer element counts.
pub fn verify_gdsii_stream(bytes: &[u8]) -> Result<GdsVerificationSummary, String> {
    if bytes.len() < 4 {
        return Err("GDSII stream too short (< 4 bytes)".to_string());
    }
    let mut pos = 0usize;
    let mut version = 0u16;
    let mut lib_name = String::new();
    let mut cell_name = String::new();
    let mut total_records = 0usize;
    let mut boundary_count = 0usize;
    let mut path_count = 0usize;
    let mut text_count = 0usize;
    let mut in_lib = false;
    let mut seen_endlib = false;
    let mut in_str = false;
    let mut in_elem = false;
    let mut cur_layer: Option<i16> = None;
    let mut layer_element_counts: BTreeMap<i16, usize> = BTreeMap::new();

    while pos < bytes.len() {
        if pos + 4 > bytes.len() {
            return Err(format!("Truncated GDSII record header at byte {}", pos));
        }
        let rec_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
        let rec_type = u16::from_be_bytes([bytes[pos + 2], bytes[pos + 3]]);
        if rec_len < 4 || pos + rec_len > bytes.len() {
            return Err(format!(
                "Invalid GDSII record length {} at byte {} (file len {})",
                rec_len,
                pos,
                bytes.len()
            ));
        }
        let payload = &bytes[pos + 4..pos + rec_len];
        total_records += 1;

        match rec_type {
            REC_HEADER => {
                if payload.len() != 2 {
                    return Err("HEADER payload must be 2 bytes".to_string());
                }
                version = u16::from_be_bytes([payload[0], payload[1]]);
            }
            REC_BGNLIB => in_lib = true,
            REC_LIBNAME => {
                lib_name = String::from_utf8_lossy(payload)
                    .trim_end_matches('\0')
                    .to_string();
            }
            REC_UNITS => {
                if payload.len() != 16 {
                    return Err("UNITS payload must be 16 bytes (2x IBM real8)".to_string());
                }
            }
            REC_BGNSTR => {
                if !in_lib {
                    return Err("BGNSTR encountered outside BGNLIB".to_string());
                }
                in_str = true;
            }
            REC_STRNAME => {
                cell_name = String::from_utf8_lossy(payload)
                    .trim_end_matches('\0')
                    .to_string();
            }
            REC_BOUNDARY => {
                if !in_str || in_elem {
                    return Err("Misplaced BOUNDARY record".to_string());
                }
                in_elem = true;
                cur_layer = None;
                boundary_count += 1;
            }
            REC_PATH => {
                if !in_str || in_elem {
                    return Err("Misplaced PATH record".to_string());
                }
                in_elem = true;
                cur_layer = None;
                path_count += 1;
            }
            REC_TEXT => {
                if !in_str || in_elem {
                    return Err("Misplaced TEXT record".to_string());
                }
                in_elem = true;
                cur_layer = None;
                text_count += 1;
            }
            REC_LAYER => {
                if payload.len() != 2 {
                    return Err("LAYER payload must be 2 bytes".to_string());
                }
                cur_layer = Some(i16::from_be_bytes([payload[0], payload[1]]));
            }
            REC_XY => {
                if !payload.len().is_multiple_of(8) || payload.is_empty() {
                    return Err(
                        "XY record payload must be non-empty multiples of 8 bytes".to_string()
                    );
                }
            }
            REC_ENDEL => {
                if !in_elem {
                    return Err("ENDEL without open element".to_string());
                }
                if let Some(layer) = cur_layer {
                    *layer_element_counts.entry(layer).or_insert(0) += 1;
                }
                in_elem = false;
                cur_layer = None;
            }
            REC_ENDSTR => {
                if !in_str || in_elem {
                    return Err("Unbalanced ENDSTR".to_string());
                }
                in_str = false;
            }
            REC_ENDLIB => {
                if !in_lib || in_str || in_elem {
                    return Err("Unbalanced ENDLIB".to_string());
                }
                in_lib = false;
                seen_endlib = true;
            }
            _ => {}
        }

        pos += rec_len;
    }

    if !seen_endlib || in_lib || in_str || in_elem {
        return Err("GDSII stream did not terminate cleanly with ENDLIB".to_string());
    }
    if version != 600 {
        return Err(format!("Expected GDSII v6.0 (600), got {}", version));
    }

    Ok(GdsVerificationSummary {
        version,
        lib_name,
        cell_name,
        total_records,
        boundary_count,
        path_count,
        text_count,
        layer_element_counts,
        byte_len: bytes.len(),
    })
}

// ============================================================================
// Independent Fail-Closed Binary GDSII DRC & Union-Find Polygon LVS Engine
// ============================================================================

#[derive(Debug, Clone, Copy)]
struct RectNm {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
}

impl RectNm {
    fn from_points(pts: &[(i32, i32)]) -> Option<Self> {
        if pts.is_empty() {
            return None;
        }
        let mut x1 = i32::MAX;
        let mut y1 = i32::MAX;
        let mut x2 = i32::MIN;
        let mut y2 = i32::MIN;
        for &(x, y) in pts {
            x1 = x1.min(x);
            y1 = y1.min(y);
            x2 = x2.max(x);
            y2 = y2.max(y);
        }
        Some(Self { x1, y1, x2, y2 })
    }

    fn from_path(pts: &[(i32, i32)], width_nm: i32) -> Option<Self> {
        let mut r = Self::from_points(pts)?;
        let half = width_nm.max(0) / 2;
        r.x1 -= half;
        r.y1 -= half;
        r.x2 += half;
        r.y2 += half;
        Some(r)
    }

    #[inline]
    fn strictly_overlaps(self, other: Self) -> bool {
        self.x1 < other.x2 && other.x1 < self.x2 && self.y1 < other.y2 && other.y1 < self.y2
    }

    #[inline]
    fn touches_or_overlaps(self, other: Self) -> bool {
        self.x1 <= other.x2 && other.x1 <= self.x2 && self.y1 <= other.y2 && other.y1 <= self.y2
    }

    #[inline]
    fn contains_point(self, x: i32, y: i32) -> bool {
        x >= self.x1 && x <= self.x2 && y >= self.y1 && y <= self.y2
    }

    #[inline]
    fn is_inside(self, outer: Self) -> bool {
        self.x1 >= outer.x1 && self.y1 >= outer.y1 && self.x2 <= outer.x2 && self.y2 <= outer.y2
    }

    /// Chebyshev edge-to-edge separation in nm (`0` when touching or overlapping).
    #[inline]
    fn edge_gap_nm(self, other: Self) -> i32 {
        let dx = (self.x1 - other.x2).max(other.x1 - self.x2).max(0);
        let dy = (self.y1 - other.y2).max(other.y1 - self.y2).max(0);
        dx.max(dy)
    }
}

#[derive(Debug, Clone)]
struct ParsedShape {
    layer: i16,
    rect: RectNm,
    is_path: bool,
    width_nm: i32,
}

#[derive(Debug, Clone)]
struct ParsedText {
    layer: i16,
    x: i32,
    y: i32,
    text: String,
}

struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent[ra] = rb;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ElemKind {
    None,
    Boundary,
    Path,
    Text,
}

fn parse_gds_geometry(bytes: &[u8]) -> Result<(Vec<ParsedShape>, Vec<ParsedText>), String> {
    // Structural check first (fail-closed on corrupt binary streams)
    let _ = verify_gdsii_stream(bytes)?;

    let mut shapes = Vec::new();
    let mut texts = Vec::new();
    let mut pos = 0usize;
    let mut kind = ElemKind::None;
    let mut cur_layer: i16 = -1;
    let mut cur_width: i32 = 0;
    let mut cur_pts: Vec<(i32, i32)> = Vec::new();
    let mut cur_str = String::new();

    while pos < bytes.len() {
        let rec_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
        let rec_type = u16::from_be_bytes([bytes[pos + 2], bytes[pos + 3]]);
        let payload = &bytes[pos + 4..pos + rec_len];

        match rec_type {
            REC_BOUNDARY => {
                kind = ElemKind::Boundary;
                cur_layer = -1;
                cur_width = 0;
                cur_pts.clear();
            }
            REC_PATH => {
                kind = ElemKind::Path;
                cur_layer = -1;
                cur_width = 0;
                cur_pts.clear();
            }
            REC_TEXT => {
                kind = ElemKind::Text;
                cur_layer = -1;
                cur_pts.clear();
                cur_str.clear();
            }
            REC_LAYER => {
                cur_layer = i16::from_be_bytes([payload[0], payload[1]]);
            }
            REC_WIDTH => {
                if payload.len() == 4 {
                    cur_width =
                        i32::from_be_bytes([payload[0], payload[1], payload[2], payload[3]]);
                }
            }
            REC_XY => {
                cur_pts.clear();
                for chunk in payload.as_chunks::<8>().0 {
                    let x = i32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                    let y = i32::from_be_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
                    cur_pts.push((x, y));
                }
            }
            REC_STRING => {
                cur_str = String::from_utf8_lossy(payload)
                    .trim_end_matches('\0')
                    .to_string();
            }
            REC_ENDEL => {
                match kind {
                    ElemKind::Boundary => {
                        if let Some(rect) = RectNm::from_points(&cur_pts) {
                            shapes.push(ParsedShape {
                                layer: cur_layer,
                                rect,
                                is_path: false,
                                width_nm: 0,
                            });
                        }
                    }
                    ElemKind::Path => {
                        if let Some(rect) = RectNm::from_path(&cur_pts, cur_width) {
                            shapes.push(ParsedShape {
                                layer: cur_layer,
                                rect,
                                is_path: true,
                                width_nm: cur_width,
                            });
                        }
                    }
                    ElemKind::Text => {
                        if let Some(&(x, y)) = cur_pts.first() {
                            texts.push(ParsedText {
                                layer: cur_layer,
                                x,
                                y,
                                text: cur_str.clone(),
                            });
                        }
                    }
                    ElemKind::None => {}
                }
                kind = ElemKind::None;
            }
            _ => {}
        }
        pos += rec_len;
    }

    Ok((shapes, texts))
}

fn via_layer_pair(via_layer: i16) -> Option<(&'static [i16], &'static [i16])> {
    match via_layer {
        21 => Some((&[10, 11], &[12, 22])),
        22 => Some((&[12, 21], &[13, 23])),
        23 => Some((&[13, 22], &[14])),
        24 => Some((&[1, 14], &[15, 16, 25])),
        25 => Some((&[15, 24], &[16])),
        _ => None,
    }
}

fn push_diag(diags: &mut Vec<String>, msg: String) {
    if diags.len() < 12 {
        diags.push(msg);
    }
}

/// Independent, fail-closed Binary GDSII Physical DRC (`DIE.1`, `CELL.1`, `MET.W`, `MET.S`,
/// `VIA.E`) + Polygon-Extracted Union-Find LVS Sign-Off verifier.
///
/// Parses raw binary `.gds` bytes from scratch without inspecting `RoutingReport` or
/// `ClockTreeReport`, checking all physical foundry rules and reconstructing net connectivity
/// purely from metal/via polygons to compare against the schematic `LayoutNetlist`.
pub fn verify_gdsii_drc_lvs(
    bytes: &[u8],
    netlist: &LayoutNetlist,
) -> Result<GdsDrcLvsReport, String> {
    let (shapes, texts) = parse_gds_geometry(bytes)?;
    let mut diagnostics = Vec::new();

    // Locate Layer 0 DIEAREA boundary
    let die_rect = shapes
        .iter()
        .find(|s| s.layer == 0)
        .map(|s| s.rect)
        .ok_or_else(|| "GDSII missing Layer 0 DIEAREA boundary".to_string())?;

    // 1. DRC DIE.1: Every polygon & metal path must lie inside DIEAREA
    let mut drc_die_enclosure_violations = 0usize;
    for (idx, sh) in shapes.iter().enumerate() {
        if sh.layer == 0 {
            continue;
        }
        if !sh.rect.is_inside(die_rect) {
            drc_die_enclosure_violations += 1;
            push_diag(
                &mut diagnostics,
                format!(
                    "DIE.1 violation: shape #{} on layer {} [{},{}..{},{}] exceeds DIEAREA",
                    idx, sh.layer, sh.rect.x1, sh.rect.y1, sh.rect.x2, sh.rect.y2
                ),
            );
        }
    }

    // 2. DRC CELL.1: Zero overlaps among Layer 1 standard cells
    let cell_indices: Vec<usize> = shapes
        .iter()
        .enumerate()
        .filter_map(|(i, s)| (s.layer == 1).then_some(i))
        .collect();
    let mut drc_cell_overlap_violations = 0usize;
    for a_i in 0..cell_indices.len() {
        let ra = shapes[cell_indices[a_i]].rect;
        for &b_idx in cell_indices.iter().skip(a_i + 1) {
            let rb = shapes[b_idx].rect;
            if ra.strictly_overlaps(rb) {
                drc_cell_overlap_violations += 1;
                push_diag(
                    &mut diagnostics,
                    format!(
                        "CELL.1 violation: Layer 1 cells #{} and #{} overlap",
                        cell_indices[a_i], b_idx
                    ),
                );
            }
        }
    }

    // 3. DRC MET.W: Minimum metal path width on M1-M6
    let mut drc_min_width_violations = 0usize;
    for (idx, sh) in shapes.iter().enumerate() {
        if !sh.is_path {
            continue;
        }
        let min_w = match sh.layer {
            11 | 12 => DRC_MIN_WIDTH_M1_M2_NM,
            13 | 14 => DRC_MIN_WIDTH_M3_M4_NM,
            15 | 16 => DRC_MIN_WIDTH_M5_M6_NM,
            _ => 0,
        };
        if min_w > 0 && sh.width_nm < min_w {
            drc_min_width_violations += 1;
            push_diag(
                &mut diagnostics,
                format!(
                    "MET.W violation: path #{} on layer {} width={}nm < {}nm",
                    idx, sh.layer, sh.width_nm, min_w
                ),
            );
        }
    }

    // Index conductive geometry shapes (L10..L16, L21..L25) by layer for fast DRC + LVS extraction
    let mut by_layer: BTreeMap<i16, Vec<usize>> = BTreeMap::new();
    for (i, sh) in shapes.iter().enumerate() {
        by_layer.entry(sh.layer).or_default().push(i);
    }

    // 4. DRC VIA.E: Every Via12..Via56 must physically touch lower AND upper layers (zero floating vias)
    let mut drc_via_enclosure_violations = 0usize;
    for via_layer in 21i16..=25i16 {
        let Some(v_indices) = by_layer.get(&via_layer) else {
            continue;
        };
        let (lo_layers, hi_layers) = via_layer_pair(via_layer).unwrap();
        for &vi in v_indices {
            let vr = shapes[vi].rect;
            let has_lo = lo_layers.iter().any(|l| {
                by_layer.get(l).is_some_and(|list| {
                    list.iter().any(|&j| shapes[j].rect.touches_or_overlaps(vr))
                })
            });
            let has_hi = hi_layers.iter().any(|l| {
                by_layer.get(l).is_some_and(|list| {
                    list.iter().any(|&j| shapes[j].rect.touches_or_overlaps(vr))
                })
            });
            if !has_lo || !has_hi {
                drc_via_enclosure_violations += 1;
                push_diag(
                    &mut diagnostics,
                    format!(
                        "VIA.E violation: floating via #{} on layer {} at ({},{}) (lo={}, hi={})",
                        vi,
                        via_layer,
                        (vr.x1 + vr.x2) / 2,
                        (vr.y1 + vr.y2) / 2,
                        has_lo,
                        has_hi
                    ),
                );
            }
        }
    }

    // 5. Polygon-Based Electrical Connectivity Extraction (Union-Find over all metal/pin/via shapes)
    let mut uf = UnionFind::new(shapes.len());

    // 5a. Same-layer touching/overlapping metal polygons merge electrically
    for layer in [10i16, 11, 12, 13, 14, 15, 16] {
        let Some(list) = by_layer.get(&layer) else {
            continue;
        };
        for a_i in 0..list.len() {
            let ia = list[a_i];
            let ra = shapes[ia].rect;
            for &ib in list.iter().skip(a_i + 1) {
                if ra.touches_or_overlaps(shapes[ib].rect) {
                    uf.union(ia, ib);
                }
            }
        }
    }
    // 5b. Layer 10 (M1.PIN) connects directly to overlapping Layer 11 (M1)
    if let (Some(pins), Some(m1s)) = (by_layer.get(&10), by_layer.get(&11)) {
        for &pi in pins {
            let pr = shapes[pi].rect;
            for &mi in m1s {
                if pr.touches_or_overlaps(shapes[mi].rect) {
                    uf.union(pi, mi);
                }
            }
        }
    }
    // 5c. Inter-layer vias (Via12..Via34 signal, Via56 clock; Via45 joins M5/M6 clock only, not M4 signal)
    for (via_layer, connect_layers) in [
        (21i16, &[10i16, 11, 12, 22][..]),
        (22i16, &[12i16, 13, 21, 23][..]),
        (23i16, &[13i16, 14, 22][..]),
        (24i16, &[15i16, 16, 25][..]),
        (25i16, &[15i16, 16, 24][..]),
    ] {
        let Some(v_list) = by_layer.get(&via_layer) else {
            continue;
        };
        for &vi in v_list {
            let vr = shapes[vi].rect;
            for &cl in connect_layers {
                if let Some(c_list) = by_layer.get(&cl) {
                    for &ci in c_list {
                        if vr.touches_or_overlaps(shapes[ci].rect) {
                            uf.union(vi, ci);
                        }
                    }
                }
            }
        }
    }

    // 6. DRC MET.S: Same-layer minimum edge-to-edge spacing between DISTINCT electrical nets
    let mut drc_min_spacing_violations = 0usize;
    for (layer, min_space) in [
        (11i16, DRC_MIN_SPACE_M1_M4_NM),
        (12, DRC_MIN_SPACE_M1_M4_NM),
        (13, DRC_MIN_SPACE_M1_M4_NM),
        (14, DRC_MIN_SPACE_M1_M4_NM),
        (15, DRC_MIN_SPACE_M5_M6_NM),
        (16, DRC_MIN_SPACE_M5_M6_NM),
    ] {
        let Some(list) = by_layer.get(&layer) else {
            continue;
        };
        for a_i in 0..list.len() {
            let ia = list[a_i];
            let ra = shapes[ia].rect;
            let root_a = uf.find(ia);
            for &ib in list.iter().skip(a_i + 1) {
                if root_a == uf.find(ib) {
                    continue; // Same electrical net
                }
                let gap = ra.edge_gap_nm(shapes[ib].rect);
                if gap < min_space {
                    drc_min_spacing_violations += 1;
                    push_diag(
                        &mut diagnostics,
                        format!(
                            "MET.S violation: layer {} paths #{} & #{} gap={}nm < {}nm",
                            layer, ia, ib, gap, min_space
                        ),
                    );
                }
            }
        }
    }

    let drc_total_violations = drc_die_enclosure_violations
        + drc_cell_overlap_violations
        + drc_min_width_violations
        + drc_min_spacing_violations
        + drc_via_enclosure_violations;
    let drc_clean = drc_total_violations == 0;

    // 7. Independent LVS: Device Count + Signal Net Open/Short Extraction + Clock Reachability
    let extracted_cell_names: BTreeSet<&str> = texts
        .iter()
        .filter(|t| t.layer == 1)
        .map(|t| t.text.as_str())
        .collect();
    let mut lvs_missing_devices = 0usize;
    for c in &netlist.cells {
        if !extracted_cell_names.contains(c.name.as_str()) {
            lvs_missing_devices += 1;
            push_diag(
                &mut diagnostics,
                format!(
                    "LVS missing device: cell '{}' not found in Layer 1 GDSII",
                    c.name
                ),
            );
        }
    }
    let lvs_schematic_devices = netlist.cells.len();
    let lvs_extracted_devices = cell_indices.len();

    // Map each Layer 10 PIN:<net_id>:<cell_name> text to its overlapping Layer 10 pad's UF root
    let mut net_to_components: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut net_to_pin_cells: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    let mut component_to_nets: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    if let Some(pin_shapes) = by_layer.get(&10) {
        for t in texts.iter().filter(|t| t.layer == 10) {
            let Some(rest) = t.text.strip_prefix("PIN:") else {
                continue;
            };
            let Some((nid_str, cname)) = rest.split_once(':') else {
                continue;
            };
            let Ok(nid) = nid_str.parse::<usize>() else {
                continue;
            };
            if let Some(&pad_idx) = pin_shapes
                .iter()
                .find(|&&pi| shapes[pi].rect.contains_point(t.x, t.y))
            {
                let root = uf.find(pad_idx);
                net_to_components.entry(nid).or_default().insert(root);
                net_to_pin_cells
                    .entry(nid)
                    .or_default()
                    .insert(cname.to_string());
                component_to_nets.entry(root).or_default().insert(nid);
            }
        }
    }

    let mut lvs_open_nets = 0usize;
    for (nid, net) in netlist.nets.iter().enumerate() {
        let mut expected_cells: BTreeSet<&str> = BTreeSet::new();
        expected_cells.insert(netlist.cells[net.driver_cell].name.as_str());
        for &s in &net.sink_cells {
            expected_cells.insert(netlist.cells[s].name.as_str());
        }
        if expected_cells.len() <= 1 {
            continue;
        }
        let found_comps = net_to_components.get(&nid).map_or(0, BTreeSet::len);
        let found_cells = net_to_pin_cells.get(&nid).map_or(0, BTreeSet::len);
        if found_comps != 1 || found_cells < expected_cells.len() {
            lvs_open_nets += 1;
            push_diag(
                &mut diagnostics,
                format!(
                    "LVS OPEN net #{} '{}': {} geometric components, {}/{} pins connected",
                    nid,
                    net.name,
                    found_comps,
                    found_cells,
                    expected_cells.len()
                ),
            );
        }
    }

    let mut lvs_shorted_nets = 0usize;
    for (&comp_root, nets_in_comp) in &component_to_nets {
        if nets_in_comp.len() > 1 {
            lvs_shorted_nets += nets_in_comp.len() - 1;
            push_diag(
                &mut diagnostics,
                format!(
                    "LVS SHORT detected: component #{} bridges {} distinct schematic nets ({:?})",
                    comp_root,
                    nets_in_comp.len(),
                    nets_in_comp
                ),
            );
        }
    }

    // Clock-Tree LVS reachability check (active whenever CTS M5/M6 or Layer 2 clock root is present)
    let has_cts_layers = by_layer.contains_key(&15) || by_layer.contains_key(&2);
    let seq_cell_names: BTreeSet<&str> = netlist
        .cells
        .iter()
        .filter(|c| c.is_sequential)
        .map(|c| c.name.as_str())
        .collect();
    let lvs_expected_clock_sinks = if has_cts_layers {
        seq_cell_names.len()
    } else {
        0
    };
    let mut lvs_connected_clock_sinks = 0usize;
    let mut lvs_clock_opens = 0usize;

    if has_cts_layers && lvs_expected_clock_sinks > 0 {
        let root_clk_comp = texts
            .iter()
            .find(|t| t.layer == 2 && t.text == "U_CLK_ROOT_ICG")
            .and_then(|rt| {
                [15i16, 16, 25].iter().find_map(|l| {
                    by_layer.get(l).and_then(|list| {
                        list.iter()
                            .find(|&&si| shapes[si].rect.contains_point(rt.x, rt.y))
                            .map(|&si| uf.find(si))
                    })
                })
            });

        if let Some(clk_root) = root_clk_comp {
            // Map each Layer 1 cell rect to its Layer 1 TEXT name
            let mut connected_seq_cells: BTreeSet<&str> = BTreeSet::new();
            if let Some(v45_list) = by_layer.get(&24) {
                for &vi in v45_list {
                    if uf.find(vi) != clk_root {
                        continue;
                    }
                    let vr = shapes[vi].rect;
                    for &ci in &cell_indices {
                        if shapes[ci].rect.touches_or_overlaps(vr) {
                            let cr = shapes[ci].rect;
                            if let Some(lbl) = texts
                                .iter()
                                .find(|t| t.layer == 1 && cr.contains_point(t.x, t.y))
                                && seq_cell_names.contains(lbl.text.as_str())
                            {
                                connected_seq_cells.insert(lbl.text.as_str());
                            }
                        }
                    }
                }
            }
            lvs_connected_clock_sinks = connected_seq_cells.len();
            lvs_clock_opens = lvs_expected_clock_sinks.saturating_sub(lvs_connected_clock_sinks);
            if lvs_clock_opens > 0 {
                push_diag(
                    &mut diagnostics,
                    format!(
                        "LVS CLOCK OPEN: {}/{} sequential sinks reached by U_CLK_ROOT_ICG",
                        lvs_connected_clock_sinks, lvs_expected_clock_sinks
                    ),
                );
            }
        } else {
            lvs_clock_opens = lvs_expected_clock_sinks;
            push_diag(
                &mut diagnostics,
                "LVS CLOCK OPEN: U_CLK_ROOT_ICG not connected to M5/M6 clock mesh".to_string(),
            );
        }
    }

    let lvs_clean = lvs_extracted_devices == lvs_schematic_devices
        && lvs_missing_devices == 0
        && lvs_open_nets == 0
        && lvs_shorted_nets == 0
        && lvs_clock_opens == 0;

    Ok(GdsDrcLvsReport {
        drc_die_enclosure_violations,
        drc_cell_overlap_violations,
        drc_min_width_violations,
        drc_min_spacing_violations,
        drc_via_enclosure_violations,
        drc_total_violations,
        drc_clean,
        lvs_schematic_devices,
        lvs_extracted_devices,
        lvs_missing_devices,
        lvs_schematic_nets: netlist.nets.len(),
        lvs_extracted_signal_components: component_to_nets.len(),
        lvs_open_nets,
        lvs_shorted_nets,
        lvs_expected_clock_sinks,
        lvs_connected_clock_sinks,
        lvs_clock_opens,
        lvs_clean,
        tapeout_signoff_pass: drc_clean && lvs_clean,
        diagnostics,
    })
}

/// Inject an arbitrary raw element just before `ENDSTR + ENDLIB` (used by fail-closed DRC/LVS
/// negative tests to prove injected shorts, width violations, floating vias & overlaps are caught).
#[cfg(test)]
fn inject_before_endstr(gds: &[u8], extra_elem: &[u8]) -> Vec<u8> {
    assert!(gds.len() >= 8);
    let mut out = Vec::with_capacity(gds.len() + extra_elem.len());
    out.extend_from_slice(&gds[..gds.len() - 8]);
    out.extend_from_slice(extra_elem);
    out.extend_from_slice(&gds[gds.len() - 8..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock_tree::synthesize_clock_tree;
    use crate::manhattan_router::route_manhattan_m1_m4;
    use crate::physical_layout::{
        BuiltinLayoutDesign, PlacementObjective, build_builtin_layout_netlist,
        place_and_analyze_layout,
    };

    #[test]
    fn test_ibm_excess64_real8_encoding_known_gds_units() {
        let r_user = f64_to_gds_real8(1.0e-3);
        assert_eq!(r_user[0], 0x3E);
        let r_phys = f64_to_gds_real8(1.0e-9);
        assert_eq!(r_phys[0], 0x39);
    }

    #[test]
    fn test_binary_gdsii_roundtrip_and_full_drc_lvs_clean_all_designs() {
        for design in [
            BuiltinLayoutDesign::ThermoCorePipeline,
            BuiltinLayoutDesign::DualCoreMesiSoc,
            BuiltinLayoutDesign::WddlAesSboxShield,
        ] {
            let nl = build_builtin_layout_netlist(design, 300.15);
            let layout = place_and_analyze_layout(
                &nl,
                PlacementObjective::ThermalAware {
                    thermal_weight: 0.65,
                },
            );
            let routing = route_manhattan_m1_m4(&layout);
            let cts = synthesize_clock_tree(&nl, &layout, &routing);
            let gds_bytes = export_layout_gdsii_with_cts(&layout, &routing, Some(&cts));

            // Standard GDSII v6.0 binary magic header: [0x00, 0x06, 0x00, 0x02, 0x02, 0x58]
            assert_eq!(&gds_bytes[0..6], &[0x00, 0x06, 0x00, 0x02, 0x02, 0x58]);

            let summary = verify_gdsii_stream(&gds_bytes).expect("GDSII roundtrip parse");
            assert_eq!(summary.version, 600);
            assert_eq!(summary.lib_name, "THERMO_SIM_5NM_LIB");
            assert!(summary.layer_element_counts.contains_key(&0));
            assert!(summary.layer_element_counts.contains_key(&1));
            assert!(summary.layer_element_counts.contains_key(&15));

            let signoff = verify_gdsii_drc_lvs(&gds_bytes, &nl).expect("DRC/LVS execution");
            assert!(
                signoff.drc_clean,
                "{} DRC failed: {:?}",
                design.slug(),
                signoff.diagnostics
            );
            assert!(
                signoff.lvs_clean,
                "{} LVS failed: {:?}",
                design.slug(),
                signoff.diagnostics
            );
            assert!(signoff.tapeout_signoff_pass);
            assert_eq!(
                signoff.lvs_connected_clock_sinks,
                signoff.lvs_expected_clock_sinks
            );
        }
    }

    #[test]
    fn test_fail_closed_drc_lvs_catches_injected_shorts_opens_and_geometry_violations() {
        let nl = build_builtin_layout_netlist(BuiltinLayoutDesign::ThermoCorePipeline, 300.15);
        let layout = place_and_analyze_layout(
            &nl,
            PlacementObjective::ThermalAware {
                thermal_weight: 0.65,
            },
        );
        let routing = route_manhattan_m1_m4(&layout);
        let cts = synthesize_clock_tree(&nl, &layout, &routing);
        let clean_gds = export_layout_gdsii_with_cts(&layout, &routing, Some(&cts));

        // 1. Inject narrow M1 wire (10 nm < 20 nm) -> MET.W violation
        let mut bad_w = Vec::new();
        push_metal_path(&mut bad_w, 11, 10, 500, 500, 700, 500);
        let rep_w = verify_gdsii_drc_lvs(&inject_before_endstr(&clean_gds, &bad_w), &nl).unwrap();
        assert!(rep_w.drc_min_width_violations >= 1 && !rep_w.drc_clean);

        // 2. Inject metal wire extending outside DIEAREA -> DIE.1 violation
        let mut bad_die = Vec::new();
        push_metal_path(&mut bad_die, 11, 20, -200, 500, 500, 500);
        let rep_die =
            verify_gdsii_drc_lvs(&inject_before_endstr(&clean_gds, &bad_die), &nl).unwrap();
        assert!(rep_die.drc_die_enclosure_violations >= 1 && !rep_die.drc_clean);

        // 3. Inject floating Via23 in empty corner -> VIA.E violation
        let mut bad_via = Vec::new();
        push_boundary_rect(&mut bad_via, 22, 100, 100, 120, 120);
        let rep_via =
            verify_gdsii_drc_lvs(&inject_before_endstr(&clean_gds, &bad_via), &nl).unwrap();
        assert!(rep_via.drc_via_enclosure_violations >= 1 && !rep_via.drc_clean);

        // 4. Inject overlapping Layer 1 cell -> CELL.1 violation
        let c0 = &layout.cells[0];
        let mut bad_cell = Vec::new();
        let x1 = (c0.x_um * 1000.0).round() as i32;
        let y1 = (c0.y_um * 1000.0).round() as i32;
        push_boundary_rect(&mut bad_cell, 1, x1, y1, x1 + 200, y1 + 200);
        let rep_cell =
            verify_gdsii_drc_lvs(&inject_before_endstr(&clean_gds, &bad_cell), &nl).unwrap();
        assert!(rep_cell.drc_cell_overlap_violations >= 1 && !rep_cell.drc_clean);

        // 5. Inject M1 metal bridge between two distinct nets -> LVS SHORT detected!
        let tap_a = &routing.pin_taps[0];
        let tap_b = routing
            .pin_taps
            .iter()
            .find(|t| t.net_id != tap_a.net_id)
            .expect("at least 2 nets");
        let ax = (tap_a.x_um * 1000.0).round() as i32;
        let ay = (tap_a.y_um * 1000.0).round() as i32;
        let bx = (tap_b.x_um * 1000.0).round() as i32;
        let by = (tap_b.y_um * 1000.0).round() as i32;
        let mut short_bridge = Vec::new();
        push_metal_path(&mut short_bridge, 11, 20, ax, ay, bx, ay);
        push_metal_path(&mut short_bridge, 11, 20, bx, ay, bx, by);
        let rep_short =
            verify_gdsii_drc_lvs(&inject_before_endstr(&clean_gds, &short_bridge), &nl).unwrap();
        assert!(
            rep_short.lvs_shorted_nets >= 1 && !rep_short.lvs_clean,
            "LVS must catch injected metal short!"
        );

        // 6. Drop all signal segments -> LVS OPEN detected!
        let mut open_routing = routing.clone();
        open_routing.segments.clear();
        open_routing.vias.clear();
        let open_gds = export_layout_gdsii_with_cts(&layout, &open_routing, Some(&cts));
        let rep_open = verify_gdsii_drc_lvs(&open_gds, &nl).unwrap();
        assert!(
            rep_open.lvs_open_nets >= 1 && !rep_open.lvs_clean,
            "LVS must catch open nets!"
        );
    }
}
