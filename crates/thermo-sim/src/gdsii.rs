//! Zero-Dependency Binary GDSII Stream (v6.0) Tapeout Writer & Round-Trip Validator (`gdsii`)
//!
//! Emits authentic IEEE/Calma GDSII Stream binary `.gds` files (big-endian records + genuine
//! IBM Excess-64 floating-point `UNITS` encoding) openable directly in **KLayout** and **Magic**:
//!
//! | GDS Layer | Datatype | Contents                                 |
//! |-----------|----------|------------------------------------------|
//! | 0         | 0        | Silicon Die Boundary (`DIEAREA`)         |
//! | 1         | 0        | Legalized 5nm Standard Cells / Macros + `TEXT` labels |
//! | 11        | 0        | Metal 1 (Horizontal) `PATH` wires        |
//! | 12        | 0        | Metal 2 (Horizontal) `PATH` wires        |
//! | 13        | 0        | Metal 3 (Vertical) `PATH` wires          |
//! | 14        | 0        | Metal 4 (Vertical) `PATH` wires          |
//! | 21        | 0        | Via12 square contact cuts                |
//! | 22        | 0        | Via23 square contact cuts                |
//! | 23        | 0        | Via34 square contact cuts                |
//!
//! Database unit = `1 nm` (`user_unit = 1e-3 um`, `meters_per_dbu = 1e-9 m`).

use crate::manhattan_router::RoutingReport;
use crate::physical_layout::LayoutReport;
use std::collections::BTreeMap;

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
    let mut buf = Vec::with_capacity(4096 + layout.cells.len() * 96 + routing.segments.len() * 64);
    let top_name = sanitize_gds_name(&layout.design_name);

    // 1. GDSII v6.0 Header & Library Metadata (DBU = 1 nm)
    push_record_i16(&mut buf, REC_HEADER, &[600]); // GDSII v6.0
    // BGNLIB timestamps: mod + acc (YYYY, MM, DD, hh, mm, ss)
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
        let x1 = (c.x_um * 1000.0).round() as i32;
        let y1 = (c.y_um * 1000.0).round() as i32;
        let x2 = ((c.x_um + c.width_um) * 1000.0).round() as i32;
        let y2 = ((c.y_um + c.height_um) * 1000.0).round() as i32;
        push_boundary_rect(&mut buf, 1, x1, y1, x2, y2);
        push_text_label(&mut buf, 1, (x1 + x2) / 2, (y1 + y2) / 2, &c.name);
    }

    // Layers 11..14: Orthogonal M1-M4 Metal Wires (5nm wire width = 40 nm M1/M2, 64 nm M3/M4)
    for seg in &routing.segments {
        let gds_layer = 10 + (seg.layer as i16);
        let width_nm = if seg.layer <= 2 { 40 } else { 64 };
        let x1 = (seg.x1_um * 1000.0).round() as i32;
        let y1 = (seg.y1_um * 1000.0).round() as i32;
        let x2 = (seg.x2_um * 1000.0).round() as i32;
        let y2 = (seg.y2_um * 1000.0).round() as i32;
        push_metal_path(&mut buf, gds_layer, width_nm, x1, y1, x2, y2);
    }

    // Layers 21..23: Square Via12 / Via23 / Via34 Contact Cuts (50 nm x 50 nm)
    for via in &routing.vias {
        let gds_layer = 20 + (via.lower_layer as i16);
        let cx = (via.x_um * 1000.0).round() as i32;
        let cy = (via.y_um * 1000.0).round() as i32;
        push_boundary_rect(&mut buf, gds_layer, cx - 25, cy - 25, cx + 25, cy + 25);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manhattan_router::route_manhattan_m1_m4;
    use crate::physical_layout::{
        BuiltinLayoutDesign, PlacementObjective, build_builtin_layout_netlist,
        place_and_analyze_layout,
    };

    #[test]
    fn test_ibm_excess64_real8_encoding_known_gds_units() {
        // 1e-3 in IBM Excess-64: 1e-3 = 0.001 = 0.001 * 16^3 * 16^-3 = 4.096/16 * 16^-2 -> exp = -2 -> biased = 62 = 0x3E
        let r_user = f64_to_gds_real8(1.0e-3);
        assert_eq!(r_user[0], 0x3E);
        // 1e-9 in IBM Excess-64: 16^-7 = 3.725e-9 > 1e-9 > 16^-8 = 2.328e-10 -> exp = -7 -> biased = 57 = 0x39
        let r_phys = f64_to_gds_real8(1.0e-9);
        assert_eq!(r_phys[0], 0x39);
    }

    #[test]
    fn test_binary_gdsii_roundtrip_verification_thermo_core() {
        let nl = build_builtin_layout_netlist(BuiltinLayoutDesign::ThermoCorePipeline, 300.15);
        let layout = place_and_analyze_layout(
            &nl,
            PlacementObjective::ThermalAware {
                thermal_weight: 0.65,
            },
        );
        let routing = route_manhattan_m1_m4(&layout);
        let gds_bytes = export_layout_gdsii(&layout, &routing);

        // Standard GDSII v6.0 binary magic header: [0x00, 0x06, 0x00, 0x02, 0x02, 0x58]
        assert_eq!(&gds_bytes[0..6], &[0x00, 0x06, 0x00, 0x02, 0x02, 0x58]);

        let summary = verify_gdsii_stream(&gds_bytes).expect("GDSII roundtrip parse");
        assert_eq!(summary.version, 600);
        assert_eq!(summary.lib_name, "THERMO_SIM_5NM_LIB");
        assert_eq!(summary.cell_name, "thermo_core_5nm");
        assert_eq!(summary.path_count, routing.segments.len());
        assert_eq!(
            summary.boundary_count,
            1 + layout.cells.len() + routing.vias.len()
        );
        assert_eq!(summary.text_count, layout.cells.len());
        assert!(summary.layer_element_counts.contains_key(&0));
        assert!(summary.layer_element_counts.contains_key(&1));
        assert!(
            summary.layer_element_counts.contains_key(&11)
                || summary.layer_element_counts.contains_key(&12)
        );
    }
}
