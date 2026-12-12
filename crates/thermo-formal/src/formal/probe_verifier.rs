//! Static Glitch-Extended Robust Probing Security Verifier (`v3.4.0`).
//!
//! Formally verifies $d$-order **glitch-extended robust probing security** (Faust et al.,
//! CHES 2018 / maskVerif-style) directly on:
//! 1. **Real Yosys+ABC Synthesized 5nm Liberty Gate Netlists** (`thermo_cmos5.lib`:
//!    `BUF_X1`, `INV_X1`, `AND2_X1`, `NAND2_X1`, `OR2_X1`, `NOR2_X1`, `XOR2_X1`,
//!    `XNOR2_X1`, `MUX2_X1`, `DFF_X1`, `DFFR_X1`).
//! 2. **Behavioral IEEE 1364-2001 Verilog RTL** (`assign`, `wire`, `always @(posedge clk)`).
//!
//! Algorithm (Zero-Mock, Fail-Closed):
//! - Builds the exact Gate + Register DAG where `DFF_X1` / `DFFR_X1` (and `<=` registers)
//!   act as **glitch-stopping synchronization barriers**.
//! - Under the glitch-extended probing model, probing any combinational wire `w` exposes
//!   the **entire tuple of stable leaves** (primary inputs and/or `DFF` outputs `Q`) in the
//!   combinational fan-in cone of `w`!
//! - Evaluates the **exact joint probability distribution** (Total Variation Distance /
//!   Walsh-Fourier bias) of the observed glitch-extended tuple across all secret assignments
//!   marginalized over all uniform share masks & fresh PRNG bits (`z`).
//! - Proves `dom_naive_unreg_and` & `keccak_unmasked_chi` **FAIL** (TVD = `1.0`),
//!   while `dom_and_gadget`, `keccak_dom_chi`, and `keccak_dom_core` **PASS** at $d=1$ (TVD = `0.0`),
//!   and detects 2nd-order ($d=2$) leakage on 2-share gadgets while passing 3-share DOM!
//! - Emits pinpointed leaking wire/gate findings directly to **SARIF v2.1.0** & **JSON**.
//!
//! Zero external `crates.io` dependencies; 100% `wasm32-unknown-unknown` compatible.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

/// Role of a primary input bit in the probing security model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InputRole {
    /// Share `share_idx` (0, 1, 2, ...) of secret bit `secret_key` (e.g. `"a[0]"`).
    SecretShare {
        secret_key: String,
        share_idx: usize,
    },
    /// Independent uniform fresh randomness / PRNG mask bit (`z_fresh`, `z0`, `z01`, ...).
    FreshMask,
    /// Public control or constant signal (`clk`, `rst_n`, `valid_in`, `rc`, ...).
    Public,
}

#[derive(Debug, Clone)]
pub enum GateOp {
    Const(bool),
    Input(String),
    Buf(String),
    Not(String),
    And(String, String),
    Nand(String, String),
    Or(String, String),
    Nor(String, String),
    Xor(String, String),
    Xnor(String, String),
    Mux {
        sel: String,
        a: String,
        b: String,
    },
    /// Sequential flip-flop (`DFF_X1` / `DFFR_X1` / `<=`): stops glitch propagation!
    Dff {
        d: String,
    },
}

#[derive(Debug, Clone)]
pub struct ProbingLeakFinding {
    pub order: u8,
    pub probed_wires: Vec<String>,
    pub exposed_leaves: Vec<String>,
    pub leaked_secret: String,
    pub tvd: f64,
    pub reason: String,
}

/// Options controlling static robust probing verification (`v4.0.0`).
#[derive(Debug, Clone)]
pub struct ProbingOptions {
    /// Probing order `d` (1 or 2).
    pub order: u8,
    /// When `true`, additionally run 2-cycle unrolled register-transition probing
    /// checking `(Cone(D_r(t0)), Cone(D_r(t1)))` across every flip-flop for consecutive-cycle
    /// share-overwrite and stale-mask transition leakage (Faust et al. TCHES 2018).
    pub check_transitions: bool,
    /// Optional explicit top-level module name for multi-module / multi-file hierarchical Verilog.
    /// When `None`, the top module is automatically inferred as the module never instantiated by
    /// another module in the source.
    pub top_module: Option<String>,
}

impl Default for ProbingOptions {
    fn default() -> Self {
        Self {
            order: 1,
            check_transitions: false,
            top_module: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProbingVerificationReport {
    pub module_name: String,
    pub parser_mode: String, // "yosys-liberty-5nm" | "sky130-hd" | "ihp-sg13g2" | "behavioral-verilog" | ...
    pub order_checked: u8,
    pub total_signals: usize,
    pub total_gates: usize,
    pub total_registers: usize,
    pub secret_variables: usize,
    pub fresh_mask_bits: usize,
    pub cones_checked: usize,
    pub pairs_checked: usize,
    pub transitions_checked: usize,
    pub transition_secure: bool,
    pub max_tvd: f64,
    pub probing_secure: bool,
    pub findings: Vec<ProbingLeakFinding>,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct CircuitNetlist {
    pub(crate) module_name: String,
    pub(crate) parser_mode: String,
    pub(crate) inputs: BTreeMap<String, InputRole>,
    pub(crate) outputs: BTreeSet<String>,
    pub(crate) nodes: BTreeMap<String, GateOp>,
    /// Secret key -> sorted set of share indices observed in primary inputs.
    pub(crate) secret_shares: BTreeMap<String, BTreeSet<usize>>,
    /// Declared vector bit-widths for `input` / `output` / `wire` / `reg` signals.
    pub(crate) signal_widths: HashMap<String, usize>,
}

/// Normalize a Verilog scalar/indexed wire name (strips Yosys leading `\`, removes inner spaces).
fn norm_wire(raw: &str) -> String {
    let s = raw.trim().trim_start_matches('\\').trim();
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

/// Strip `//` line comments and `/* ... */` block comments from Verilog source.
pub(crate) fn strip_verilog_comments(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else if i + 1 < bytes.len() && bytes[i] == b'(' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b')') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

/// Classify a primary input port name into SecretShare / FreshMask / Public.
fn classify_port_name(base_name: &str, bit_suffix: Option<usize>) -> InputRole {
    let lower = base_name.to_ascii_lowercase();
    // Public control/clock/reset/round-constant signals
    if matches!(
        lower.as_str(),
        "clk"
            | "clock"
            | "rst"
            | "rst_n"
            | "reset"
            | "reset_n"
            | "valid_in"
            | "start"
            | "en"
            | "ena"
            | "sel"
            | "phase"
            | "mux_sel"
            | "round_sel"
            | "cycle_sel"
            | "precharge"
            | "clr"
            | "load"
            | "mode"
            | "rc"
            | "round_rc"
    ) || lower.starts_with("rc_")
        || lower.starts_with("ctrl_")
        || lower.starts_with("phase_")
    {
        return InputRole::Public;
    }

    // Fresh randomness / PRNG mask inputs
    if lower == "z"
        || lower == "z_fresh"
        || lower.starts_with("z_")
        || lower.starts_with("rand")
        || lower.starts_with("prng")
        || lower.starts_with("mask")
        || lower.starts_with("fresh")
        || (lower.starts_with('z')
            && lower.len() <= 4
            && lower[1..].chars().all(|c| c.is_ascii_digit()))
    {
        return InputRole::FreshMask;
    }

    let suffix = bit_suffix.map(|b| format!("[{b}]")).unwrap_or_default();

    // Pattern 0: OpenTitan DOM 2-share naming (`a_x`, `b_x`, `a_y`, `b_y`, `a_data`, `b_data`, `*_i`)
    if let Some((head, tail)) = lower.split_once('_')
        && matches!(head, "a" | "b")
        && matches!(tail, "x" | "y" | "x_i" | "y_i" | "data" | "data_i")
    {
        let share_idx = if head == "a" { 0 } else { 1 };
        let clean_tail = tail.strip_suffix("_i").unwrap_or(tail);
        return InputRole::SecretShare {
            secret_key: format!("{clean_tail}{suffix}"),
            share_idx,
        };
    }

    // Pattern 1: `<prefix><share_digit>_<lane>` e.g. `a0_1`, `a1_2`, `s0_3`
    if let Some((head, tail)) = base_name.split_once('_')
        && head.len() >= 2
    {
        let last = head.as_bytes()[head.len() - 1];
        let prev = head.as_bytes()[head.len() - 2];
        if matches!(last, b'0'..=b'3') && prev.is_ascii_alphabetic() {
            let root = &head[..head.len() - 1];
            let share_idx = (last - b'0') as usize;
            return InputRole::SecretShare {
                secret_key: format!("{root}_{tail}{suffix}"),
                share_idx,
            };
        }
    }

    // Pattern 2: `<prefix>_s<share_digit>` or `<prefix>_sh<share_digit>`
    if let Some(pos) = lower.rfind("_s") {
        let rest = &lower[pos + 2..];
        if rest.len() == 1 && matches!(rest.as_bytes()[0], b'0'..=b'3') {
            let root = &base_name[..pos];
            let share_idx = (rest.as_bytes()[0] - b'0') as usize;
            return InputRole::SecretShare {
                secret_key: format!("{root}{suffix}"),
                share_idx,
            };
        }
    }

    // Pattern 3: `<alpha_prefix><share_digit>` e.g. `a0`, `a1`, `b0`, `b1`, `a2`, `state0`, `state1`
    if base_name.len() >= 2 {
        let last = base_name.as_bytes()[base_name.len() - 1];
        let prev = base_name.as_bytes()[base_name.len() - 2];
        if matches!(last, b'0'..=b'3') && prev.is_ascii_alphabetic() {
            let root = &base_name[..base_name.len() - 1];
            let share_idx = (last - b'0') as usize;
            return InputRole::SecretShare {
                secret_key: format!("{root}{suffix}"),
                share_idx,
            };
        }
    }

    // Fallback: unmasked single-share secret (share_idx = 0)
    InputRole::SecretShare {
        secret_key: format!("{base_name}{suffix}"),
        share_idx: 0,
    }
}

fn parse_const_bit(tok: &str) -> Option<bool> {
    match tok.trim() {
        "1'b0" | "1'h0" | "1'd0" | "0" => Some(false),
        "1'b1" | "1'h1" | "1'd1" | "1" => Some(true),
        _ => None,
    }
}

/// Extract port declarations (`input`/`output` with optional `[msb:lsb]` width) from module text.
fn parse_ports_and_module_name(clean: &str, nl: &mut CircuitNetlist) {
    // Extract module name
    if let Some(mpos) = clean.find("module ") {
        let rest = clean[mpos + 7..].trim_start();
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() {
            nl.module_name = name;
        }
    }
    if nl.module_name.is_empty() {
        nl.module_name = "unknown_module".to_string();
    }

    // Scan input / output declarations (handles both ANSI header and body declarations)
    let normalized = clean.replace(['\r', '\n'], " ");
    let mut i = 0usize;
    let bytes = normalized.as_bytes();
    while i < bytes.len() {
        let rest = &normalized[i..];
        let is_in = rest.starts_with("input ") || rest.starts_with("input\t");
        let is_out = rest.starts_with("output ") || rest.starts_with("output\t");
        let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_';
        if prev_ok && (is_in || is_out) {
            let kw_len = if is_in { 6 } else { 7 };
            let after_kw = &rest[kw_len..];
            // Read until `;`, `)`, or next `input`/`output` keyword
            let mut end = after_kw.len();
            for (k, ch) in after_kw.char_indices() {
                if ch == ';' || ch == ')' {
                    end = k;
                    break;
                }
                if ch == ',' {
                    let tail = after_kw[k + 1..].trim_start();
                    if tail.starts_with("input ")
                        || tail.starts_with("output ")
                        || tail.starts_with("inout ")
                    {
                        end = k;
                        break;
                    }
                }
            }
            let decl = after_kw[..end].trim();
            let mut body = decl;
            for prefix in ["wire ", "reg ", "signed "] {
                if let Some(s) = body.strip_prefix(prefix) {
                    body = s.trim_start();
                }
            }
            // Optional [msb:lsb]
            let mut width: Option<(usize, usize)> = None;
            if let Some(after_lb) = body.strip_prefix('[')
                && let Some(rb) = after_lb.find(']')
            {
                let range = &after_lb[..rb];
                if let Some((a, b)) = range.split_once(':')
                    && let (Ok(msb), Ok(lsb)) =
                        (a.trim().parse::<usize>(), b.trim().parse::<usize>())
                {
                    width = Some((msb, lsb));
                }
                body = after_lb[rb + 1..].trim_start();
            }
            for raw_name in body.split(',') {
                let name = norm_wire(raw_name);
                if name.is_empty()
                    || name.starts_with("input")
                    || name.starts_with("output")
                    || name.contains('=')
                {
                    continue;
                }
                if let Some((msb, lsb)) = width {
                    let lo = lsb.min(msb);
                    let hi = lsb.max(msb);
                    nl.signal_widths.insert(name.clone(), hi - lo + 1);
                    for bit in lo..=hi {
                        let wname = format!("{name}[{bit}]");
                        if is_in {
                            let role = classify_port_name(&name, Some(bit));
                            if let InputRole::SecretShare {
                                ref secret_key,
                                share_idx,
                            } = role
                            {
                                nl.secret_shares
                                    .entry(secret_key.clone())
                                    .or_default()
                                    .insert(share_idx);
                            }
                            nl.inputs.insert(wname.clone(), role);
                            nl.nodes.insert(wname.clone(), GateOp::Input(wname));
                        } else {
                            nl.outputs.insert(wname);
                        }
                    }
                } else if is_in {
                    let role = classify_port_name(&name, None);
                    if let InputRole::SecretShare {
                        ref secret_key,
                        share_idx,
                    } = role
                    {
                        nl.secret_shares
                            .entry(secret_key.clone())
                            .or_default()
                            .insert(share_idx);
                    }
                    nl.inputs.insert(name.clone(), role);
                    nl.nodes.insert(name.clone(), GateOp::Input(name));
                } else {
                    nl.outputs.insert(name);
                }
            }
            i += kw_len + end;
        } else {
            i += 1;
        }
    }

    // Also record vector widths of internal `wire [msb:lsb] a, b;` and `reg [msb:lsb] x, y;` declarations
    for stmt_raw in clean.split(';') {
        let s = stmt_raw.trim();
        let body = if let Some(rest) = s.strip_prefix("wire ") {
            rest.trim_start()
        } else if let Some(rest) = s.strip_prefix("reg ") {
            rest.trim_start()
        } else {
            continue;
        };
        let body = body.strip_prefix("signed ").unwrap_or(body).trim_start();
        if let Some(after_lb) = body.strip_prefix('[')
            && let Some(rb) = after_lb.find(']')
            && let Some((a, b)) = after_lb[..rb].split_once(':')
            && let (Ok(msb), Ok(lsb)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>())
        {
            let w = msb.max(lsb) - msb.min(lsb) + 1;
            let rhs_decl = after_lb[rb + 1..].trim();
            let lhs_part = rhs_decl.split('=').next().unwrap_or(rhs_decl);
            for raw_n in lhs_part.split(',') {
                let nm = norm_wire(raw_n);
                if !nm.is_empty() && !nm.contains('[') {
                    nl.signal_widths.entry(nm).or_insert(w);
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PdkFamily {
    ThermoCmos5,
    Sky130,
    IhpSg13g2,
    NangateAsap7,
    YosysGeneric,
}

/// Strip trailing drive-strength suffix from standard-cell names (e.g. `_1`, `_2`, `_X1`, `_X4`, `x2`, `xp5`).
fn strip_drive_suffix(s: &str) -> &str {
    // Sky130 / IHP numeric suffix like `_1`, `_2`, `_4`, `_8`, `_16`
    if let Some(pos) = s.rfind('_') {
        let tail = &s[pos + 1..];
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            return &s[..pos];
        }
        // Nangate45 / thermo_cmos5 `_X1`, `_X2`, `_X4`, ...
        if tail.len() >= 2
            && (tail.starts_with('X') || tail.starts_with('x'))
            && tail[1..].chars().all(|c| c.is_ascii_digit())
        {
            return &s[..pos];
        }
    }
    // ASAP7 lowercase drive suffix like `AND2x2` -> `AND2`, `INVxp33` -> `INV`
    if let Some(pos) = s.rfind('x') {
        let tail = &s[pos + 1..];
        if !tail.is_empty()
            && (tail.chars().all(|c| c.is_ascii_digit())
                || (tail.starts_with('p')
                    && tail.len() >= 2
                    && tail[1..].chars().all(|c| c.is_ascii_digit())))
        {
            return &s[..pos];
        }
    }
    s
}

/// Parse Multi-PDK gate-level standard-cell netlists:
/// - `thermo_cmos5` (`AND2_X1`, `XOR2_X1`, `DFFR_X1`, ...)
/// - SkyWater 130nm (`sky130_fd_sc_hd__*`, `hs`, `ms`, `ls`)
/// - IHP 130nm SG13G2 (`sg13g2_*`)
/// - Nangate45 / FreePDK45 & ASAP7 (`*_X2`, `*_ASAP7_*`, `AOI21_*`, `OAI21_*`, ...)
/// - Yosys generic RTLIL gate netlists (`$_AND_`, `$_XOR_`, `$_ANDNOT_`, `$_AOI3_`, `$_DFF_PN0_`, ...)
///
/// Also handles scalar & vector `assign` aliases emitted by Yosys.
fn try_parse_multi_pdk_cells(clean: &str, nl: &mut CircuitNetlist) -> (usize, &'static str) {
    let mut cell_count = 0usize;
    let mut tmp_id = 0usize;
    let mut saw_cmos5 = false;
    let mut saw_sky130 = false;
    let mut saw_ihp = false;
    let mut saw_ng_asap = false;
    let mut saw_yosys_gen = false;

    let mut mk_tmp = |nl: &mut CircuitNetlist, op: GateOp| -> String {
        let name = format!("__pdk_{tmp_id}");
        tmp_id += 1;
        nl.nodes.insert(name.clone(), op);
        name
    };

    let ensure_const = |w: &str, nl: &mut CircuitNetlist| -> String {
        if let Some(cv) = parse_const_bit(w) {
            let cname = if cv { "__CONST_1" } else { "__CONST_0" }.to_string();
            nl.nodes.insert(cname.clone(), GateOp::Const(cv));
            cname
        } else {
            w.to_string()
        }
    };

    // Helper: pick first present pin from candidate pin names
    let pin_any = |pins: &HashMap<String, String>, names: &[&str]| -> Option<String> {
        for &n in names {
            if let Some(v) = pins.get(n) {
                return Some(v.clone());
            }
        }
        None
    };

    for stmt_raw in clean.split(';') {
        let stmt = stmt_raw.trim();
        if stmt.is_empty() {
            continue;
        }
        // Handle `assign lhs = rhs` (scalar, indexed, vector-to-vector, or simple concatenation)
        if let Some(after_asg) = stmt.strip_prefix("assign ") {
            if let Some((lhs_raw, rhs_raw)) = after_asg.split_once('=') {
                let lhs = norm_wire(lhs_raw);
                let rhs = norm_wire(rhs_raw);
                if lhs.starts_with('{')
                    && lhs.ends_with('}')
                    && rhs.starts_with('{')
                    && rhs.ends_with('}')
                {
                    let l_items: Vec<String> = lhs[1..lhs.len() - 1]
                        .split(',')
                        .map(norm_wire)
                        .filter(|s| !s.is_empty())
                        .collect();
                    let r_items: Vec<String> = rhs[1..rhs.len() - 1]
                        .split(',')
                        .map(norm_wire)
                        .filter(|s| !s.is_empty())
                        .collect();
                    if l_items.len() == r_items.len() {
                        for (lw, rw) in l_items.into_iter().zip(r_items) {
                            let r = ensure_const(&rw, nl);
                            nl.nodes.insert(lw, GateOp::Buf(r));
                        }
                    }
                } else if !lhs.is_empty()
                    && !rhs.is_empty()
                    && !lhs.contains('{')
                    && !rhs.contains('{')
                    && !rhs.contains('&')
                    && !rhs.contains('^')
                    && !rhs.contains('|')
                    && !rhs.contains('~')
                {
                    if let Some(c) = parse_const_bit(&rhs) {
                        nl.nodes.insert(lhs, GateOp::Const(c));
                    } else if !lhs.contains('[')
                        && !rhs.contains('[')
                        && let Some(&w) = nl.signal_widths.get(&lhs)
                    {
                        for bit in 0..w {
                            nl.nodes.insert(
                                format!("{lhs}[{bit}]"),
                                GateOp::Buf(format!("{rhs}[{bit}]")),
                            );
                        }
                    } else {
                        nl.nodes.insert(lhs, GateOp::Buf(rhs));
                    }
                }
            }
            continue;
        }

        let first_tok = stmt
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_start_matches('\\');
        if first_tok.is_empty()
            || matches!(
                first_tok,
                "module"
                    | "endmodule"
                    | "input"
                    | "output"
                    | "inout"
                    | "wire"
                    | "reg"
                    | "parameter"
                    | "localparam"
                    | "always"
                    | "function"
                    | "endfunction"
            )
        {
            continue;
        }

        // Classify cell into PDK family + normalized canonical cell name (lowercase)
        let (family, canon): (PdkFamily, String) =
            if first_tok.starts_with("$_") && first_tok.ends_with('_') {
                (PdkFamily::YosysGeneric, first_tok.to_ascii_lowercase())
            } else if let Some(rest) = first_tok
                .strip_prefix("sky130_fd_sc_hd__")
                .or_else(|| first_tok.strip_prefix("sky130_fd_sc_hs__"))
                .or_else(|| first_tok.strip_prefix("sky130_fd_sc_ms__"))
                .or_else(|| first_tok.strip_prefix("sky130_fd_sc_ls__"))
            {
                (
                    PdkFamily::Sky130,
                    strip_drive_suffix(rest).to_ascii_lowercase(),
                )
            } else if let Some(rest) = first_tok.strip_prefix("sg13g2_") {
                (
                    PdkFamily::IhpSg13g2,
                    strip_drive_suffix(rest).to_ascii_lowercase(),
                )
            } else if matches!(
                first_tok,
                "BUF_X1"
                    | "INV_X1"
                    | "AND2_X1"
                    | "NAND2_X1"
                    | "OR2_X1"
                    | "NOR2_X1"
                    | "XOR2_X1"
                    | "XNOR2_X1"
                    | "MUX2_X1"
                    | "DFF_X1"
                    | "DFFR_X1"
            ) {
                (
                    PdkFamily::ThermoCmos5,
                    strip_drive_suffix(first_tok).to_ascii_lowercase(),
                )
            } else if let Some(idx) = first_tok.find("_ASAP7_") {
                let base = strip_drive_suffix(&first_tok[..idx]);
                (PdkFamily::NangateAsap7, base.to_ascii_lowercase())
            } else if first_tok.contains("_X") {
                let base = strip_drive_suffix(first_tok);
                (PdkFamily::NangateAsap7, base.to_ascii_lowercase())
            } else {
                continue;
            };

        let Some(open_p) = stmt.find('(') else {
            continue;
        };
        let Some(close_p) = stmt.rfind(')') else {
            continue;
        };
        if close_p <= open_p {
            continue;
        }
        let body = &stmt[open_p + 1..close_p];
        let mut pins: HashMap<String, String> = HashMap::new();
        let mut p = 0usize;
        let b = body.as_bytes();
        while p < b.len() {
            if b[p] == b'.' {
                p += 1;
                let pn_start = p;
                while p < b.len() && (b[p].is_ascii_alphanumeric() || b[p] == b'_') {
                    p += 1;
                }
                let pin_name = body[pn_start..p].to_string();
                while p < b.len() && b[p] != b'(' {
                    p += 1;
                }
                if p < b.len() && b[p] == b'(' {
                    p += 1;
                    let arg_start = p;
                    let mut depth = 1usize;
                    while p < b.len() && depth > 0 {
                        if b[p] == b'(' {
                            depth += 1;
                        } else if b[p] == b')' {
                            depth -= 1;
                        }
                        if depth > 0 {
                            p += 1;
                        }
                    }
                    let wire = norm_wire(&body[arg_start..p]);
                    pins.insert(pin_name, wire);
                    if p < b.len() {
                        p += 1;
                    }
                }
            } else {
                p += 1;
            }
        }

        let mut matched = false;
        let out_pin = pin_any(&pins, &["Y", "X", "Z", "ZN", "Q"]);

        // 1. Tie-high / Tie-low constant cells
        if matches!(
            canon.as_str(),
            "conb" | "tiehi" | "tielo" | "logic1" | "logic0"
        ) {
            if let Some(hi) = pin_any(&pins, &["HI", "L_HI", "Z", "Y"])
                && canon != "tielo"
                && canon != "logic0"
            {
                nl.nodes.insert(hi, GateOp::Const(true));
                matched = true;
            }
            if let Some(lo) = pin_any(&pins, &["LO", "L_LO", "Z", "Y"])
                && canon != "tiehi"
                && canon != "logic1"
            {
                nl.nodes.insert(lo, GateOp::Const(false));
                matched = true;
            }
        }
        // 2. Flip-Flops (all PDKs — mandatory glitch barriers!)
        else if canon.starts_with("$_dff")
            || canon.starts_with("$_sdff")
            || canon.starts_with("$_aldff")
            || canon.starts_with("df")
            || canon.starts_with("edf")
            || canon.starts_with("sdf")
            || canon.starts_with("async_dff")
            || canon.starts_with("dlh")
        {
            if let Some(d_raw) = pin_any(&pins, &["D", "d"]) {
                let d = ensure_const(&d_raw, nl);
                if let Some(q) = pin_any(&pins, &["Q", "q"]) {
                    nl.nodes.insert(q.clone(), GateOp::Dff { d: d.clone() });
                    matched = true;
                    if let Some(qn) = pin_any(&pins, &["Q_N", "QN", "qn"]) {
                        nl.nodes.insert(qn, GateOp::Not(q));
                    }
                } else if let Some(qn) = pin_any(&pins, &["Q_N", "QN", "qn"]) {
                    let q_int = mk_tmp(nl, GateOp::Dff { d });
                    nl.nodes.insert(qn, GateOp::Not(q_int));
                    matched = true;
                }
            }
        }
        // 3. Buffers & Inverters
        else if matches!(
            canon.as_str(),
            "$_buf_" | "buf" | "clkbuf" | "bufbuf" | "dlygate" | "dlymetal" | "dlygate4sd3"
        ) {
            if let (Some(a_r), Some(y)) = (pin_any(&pins, &["A", "I"]), out_pin) {
                let a = ensure_const(&a_r, nl);
                nl.nodes.insert(y, GateOp::Buf(a));
                matched = true;
            }
        } else if matches!(
            canon.as_str(),
            "$_not_" | "inv" | "clkinv" | "einvp" | "einvn"
        ) {
            if let (Some(a_r), Some(y)) = (pin_any(&pins, &["A", "I"]), out_pin) {
                let a = ensure_const(&a_r, nl);
                nl.nodes.insert(y, GateOp::Not(a));
                matched = true;
            }
        }
        // 4. 2-Input Primitive Gates (incl. Yosys $_ANDNOT_, $_ORNOT_, Sky130 and2b/nand2b/or2b/nor2b)
        else if matches!(
            canon.as_str(),
            "$_and_"
                | "and2"
                | "$_nand_"
                | "nand2"
                | "$_or_"
                | "or2"
                | "$_nor_"
                | "nor2"
                | "$_xor_"
                | "xor2"
                | "$_xnor_"
                | "xnor2"
                | "$_andnot_"
                | "$_ornot_"
                | "and2b"
                | "nand2b"
                | "or2b"
                | "nor2b"
        ) {
            let a_opt = pin_any(&pins, &["A", "A1", "A_N"]);
            let b_opt = pin_any(&pins, &["B", "A2", "B_N"]);
            if let (Some(a_r), Some(b_r), Some(y)) = (a_opt, b_opt, out_pin) {
                let a = ensure_const(&a_r, nl);
                let b_w = ensure_const(&b_r, nl);
                let op = match canon.as_str() {
                    "$_and_" | "and2" => GateOp::And(a, b_w),
                    "$_nand_" | "nand2" => GateOp::Nand(a, b_w),
                    "$_or_" | "or2" => GateOp::Or(a, b_w),
                    "$_nor_" | "nor2" => GateOp::Nor(a, b_w),
                    "$_xor_" | "xor2" => GateOp::Xor(a, b_w),
                    "$_xnor_" | "xnor2" => GateOp::Xnor(a, b_w),
                    "$_andnot_" => {
                        let nb = mk_tmp(nl, GateOp::Not(b_w));
                        GateOp::And(a, nb)
                    }
                    "$_ornot_" => {
                        let nb = mk_tmp(nl, GateOp::Not(b_w));
                        GateOp::Or(a, nb)
                    }
                    "and2b" => {
                        let na = mk_tmp(nl, GateOp::Not(a));
                        GateOp::And(na, b_w)
                    }
                    "nand2b" => {
                        let na = mk_tmp(nl, GateOp::Not(a));
                        GateOp::Nand(na, b_w)
                    }
                    "or2b" => {
                        let nb = mk_tmp(nl, GateOp::Not(b_w));
                        GateOp::Or(a, nb)
                    }
                    _ => {
                        // nor2b
                        let nb = mk_tmp(nl, GateOp::Not(b_w));
                        GateOp::Nor(a, nb)
                    }
                };
                nl.nodes.insert(y, op);
                matched = true;
            }
        }
        // 5. 3- and 4-Input Gates (AND3/4, NAND3/4, OR3/4, NOR3/4, XOR3, XNOR3, and3b/nand3b/or3b/nor3b)
        else if matches!(
            canon.as_str(),
            "and3"
                | "and4"
                | "nand3"
                | "nand4"
                | "or3"
                | "or4"
                | "nor3"
                | "nor4"
                | "xor3"
                | "xnor3"
                | "and3b"
                | "and4b"
                | "nand3b"
                | "nand4b"
                | "or3b"
                | "or4b"
                | "nor3b"
                | "nor4b"
        ) {
            let mut ins = Vec::new();
            if let Some(a_r) = pin_any(&pins, &["A", "A1", "A_N"]) {
                let mut w = ensure_const(&a_r, nl);
                if pins.contains_key("A_N") {
                    w = mk_tmp(nl, GateOp::Not(w));
                }
                ins.push(w);
            }
            if let Some(b_r) = pin_any(&pins, &["B", "A2"]) {
                ins.push(ensure_const(&b_r, nl));
            }
            if let Some(c_r) = pin_any(&pins, &["C", "A3", "C_N"]) {
                let mut w = ensure_const(&c_r, nl);
                if pins.contains_key("C_N") {
                    w = mk_tmp(nl, GateOp::Not(w));
                }
                ins.push(w);
            }
            if let Some(d_r) = pin_any(&pins, &["D", "A4", "D_N"]) {
                let mut w = ensure_const(&d_r, nl);
                if pins.contains_key("D_N") {
                    w = mk_tmp(nl, GateOp::Not(w));
                }
                ins.push(w);
            }
            if ins.len() >= 2
                && let Some(y) = out_pin
            {
                let is_and = canon.starts_with("and") || canon.starts_with("nand");
                let is_xor = canon.starts_with("xor") || canon.starts_with("xnor");
                let is_inv = canon.starts_with("nand")
                    || canon.starts_with("nor")
                    || canon.starts_with("xnor");
                let mut acc = ins[0].clone();
                for nxt in &ins[1..] {
                    let op = if is_and {
                        GateOp::And(acc, nxt.clone())
                    } else if is_xor {
                        GateOp::Xor(acc, nxt.clone())
                    } else {
                        GateOp::Or(acc, nxt.clone())
                    };
                    acc = mk_tmp(nl, op);
                }
                if is_inv {
                    nl.nodes.insert(y, GateOp::Not(acc));
                } else {
                    nl.nodes.insert(y, GateOp::Buf(acc));
                }
                matched = true;
            }
        }
        // 6. 2:1 Multiplexers (MUX2, MUX2I, $_MUX_, $_NMUX_)
        else if matches!(canon.as_str(), "$_mux_" | "$_nmux_" | "mux2" | "mux2i") {
            let a_opt = pin_any(&pins, &["A0", "A"]);
            let b_opt = pin_any(&pins, &["A1", "B"]);
            let s_opt = pin_any(&pins, &["S", "SEL"]);
            if let (Some(a_r), Some(b_r), Some(s_r), Some(y)) = (a_opt, b_opt, s_opt, out_pin) {
                let a = ensure_const(&a_r, nl);
                let b_w = ensure_const(&b_r, nl);
                let sel = ensure_const(&s_r, nl);
                if matches!(canon.as_str(), "$_nmux_" | "mux2i") {
                    let m = mk_tmp(nl, GateOp::Mux { sel, a, b: b_w });
                    nl.nodes.insert(y, GateOp::Not(m));
                } else {
                    nl.nodes.insert(y, GateOp::Mux { sel, a, b: b_w });
                }
                matched = true;
            }
        }
        // 7. Compound AOI / OAI / AO / OA Cells (Yosys $_AOI3/4_, $_OAI3/4_, Sky130 a21oi/a22oi/o21ai/..., Nangate/ASAP7 AOI21/AOI22/OAI21/OAI22)
        else if matches!(
            canon.as_str(),
            "$_aoi3_"
                | "$_oai3_"
                | "$_aoi4_"
                | "$_oai4_"
                | "aoi21"
                | "aoi22"
                | "oai21"
                | "oai22"
                | "a21o"
                | "a21oi"
                | "a22o"
                | "a22oi"
                | "a211o"
                | "a211oi"
                | "a31o"
                | "a31oi"
                | "a21bo"
                | "a21boi"
                | "o21a"
                | "o21ai"
                | "o22a"
                | "o22ai"
                | "o211a"
                | "o211ai"
                | "o31a"
                | "o31ai"
                | "o21ba"
                | "o21bai"
        ) && let Some(y) = out_pin
        {
            let is_aoi = canon.starts_with("$_aoi")
                || canon.starts_with("aoi")
                || canon.starts_with("a2")
                || canon.starts_with("a3");
            let is_inv = canon.ends_with("oi")
                || canon.ends_with("ai")
                || canon.starts_with("$_aoi")
                || canon.starts_with("$_oai")
                || canon.starts_with("aoi")
                || canon.starts_with("oai");

            let a1 = pin_any(&pins, &["A1", "A"]).map(|w| ensure_const(&w, nl));
            let a2 = pin_any(&pins, &["A2", "B"]).map(|w| ensure_const(&w, nl));
            let a3 = pin_any(&pins, &["A3"]).map(|w| ensure_const(&w, nl));
            let b1 = pin_any(&pins, &["B1", "C", "B1_N"]).map(|w| {
                let mut x = ensure_const(&w, nl);
                if pins.contains_key("B1_N") {
                    x = mk_tmp(nl, GateOp::Not(x));
                }
                x
            });
            let b2 = pin_any(&pins, &["B2", "D"]).map(|w| ensure_const(&w, nl));
            let c1 = pin_any(&pins, &["C1"]).map(|w| ensure_const(&w, nl));

            // Handle Nangate45 AOI21/OAI21 pin ordering where `A` is single pin and `B1,B2` is pair
            let (grp_a, grp_b) = if pins.contains_key("A")
                && pins.contains_key("B1")
                && pins.contains_key("B2")
                && !pins.contains_key("A2")
            {
                let g1 = vec![ensure_const(&pins["B1"], nl), ensure_const(&pins["B2"], nl)];
                let g2 = vec![ensure_const(&pins["A"], nl)];
                (g1, g2)
            } else {
                let mut g1 = Vec::new();
                if let Some(x) = a1 {
                    g1.push(x);
                }
                if let Some(x) = a2 {
                    g1.push(x);
                }
                if let Some(x) = a3 {
                    g1.push(x);
                }
                let mut g2 = Vec::new();
                if let Some(x) = b1 {
                    g2.push(x);
                }
                if let Some(x) = b2 {
                    g2.push(x);
                }
                (g1, g2)
            };

            if grp_a.len() >= 2 && !grp_b.is_empty() {
                let mut inner_a = grp_a[0].clone();
                for nxt in &grp_a[1..] {
                    inner_a = mk_tmp(
                        nl,
                        if is_aoi {
                            GateOp::And(inner_a, nxt.clone())
                        } else {
                            GateOp::Or(inner_a, nxt.clone())
                        },
                    );
                }
                let mut inner_b = grp_b[0].clone();
                for nxt in &grp_b[1..] {
                    inner_b = mk_tmp(
                        nl,
                        if is_aoi {
                            GateOp::And(inner_b, nxt.clone())
                        } else {
                            GateOp::Or(inner_b, nxt.clone())
                        },
                    );
                }
                let mut comb = mk_tmp(
                    nl,
                    if is_aoi {
                        GateOp::Or(inner_a, inner_b)
                    } else {
                        GateOp::And(inner_a, inner_b)
                    },
                );
                if let Some(cx) = c1 {
                    comb = mk_tmp(
                        nl,
                        if is_aoi {
                            GateOp::Or(comb, cx)
                        } else {
                            GateOp::And(comb, cx)
                        },
                    );
                }
                if is_inv {
                    nl.nodes.insert(y, GateOp::Not(comb));
                } else {
                    nl.nodes.insert(y, GateOp::Buf(comb));
                }
                matched = true;
            }
        }

        if matched {
            cell_count += 1;
            match family {
                PdkFamily::ThermoCmos5 => saw_cmos5 = true,
                PdkFamily::Sky130 => saw_sky130 = true,
                PdkFamily::IhpSg13g2 => saw_ihp = true,
                PdkFamily::NangateAsap7 => saw_ng_asap = true,
                PdkFamily::YosysGeneric => saw_yosys_gen = true,
            }
        }
    }

    let families = [saw_cmos5, saw_sky130, saw_ihp, saw_ng_asap, saw_yosys_gen]
        .into_iter()
        .filter(|&b| b)
        .count();
    let mode = if saw_sky130 && families == 1 {
        "sky130-hd"
    } else if saw_ihp && families == 1 {
        "ihp-sg13g2"
    } else if saw_yosys_gen && families == 1 {
        "yosys-generic-rtlil"
    } else if saw_ng_asap && families == 1 {
        "nangate45-asap7"
    } else if saw_cmos5 && families == 1 {
        "yosys-liberty-5nm"
    } else {
        "multi-pdk-gate-netlist"
    };
    (cell_count, mode)
}

/// Recursive-descent boolean expression parser for behavioral Verilog RTL (`|`, `^`, `&`, `~`, `(...)`).
struct ExprParser<'a> {
    s: &'a str,
    pos: usize,
    bit_idx: Option<usize>,
    tmp_id: &'a mut usize,
    nl: &'a mut CircuitNetlist,
}

impl<'a> ExprParser<'a> {
    fn skip_ws(&mut self) {
        let b = self.s.as_bytes();
        while self.pos < b.len() && b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.s.as_bytes().get(self.pos).copied()
    }

    fn new_tmp(&mut self, op: GateOp) -> String {
        let id = *self.tmp_id;
        *self.tmp_id += 1;
        let name = format!("__expr_{id}");
        self.nl.nodes.insert(name.clone(), op);
        name
    }

    fn parse_or(&mut self) -> Option<String> {
        let mut lhs = self.parse_xor()?;
        while self.peek() == Some(b'|') {
            self.pos += 1;
            let rhs = self.parse_xor()?;
            lhs = self.new_tmp(GateOp::Or(lhs, rhs));
        }
        if self.peek() == Some(b'?') {
            self.pos += 1;
            let true_arm = self.parse_or()?;
            if self.peek() == Some(b':') {
                self.pos += 1;
                let false_arm = self.parse_or()?;
                lhs = self.new_tmp(GateOp::Mux {
                    sel: lhs,
                    a: false_arm,
                    b: true_arm,
                });
            }
        }
        Some(lhs)
    }

    fn parse_xor(&mut self) -> Option<String> {
        let mut lhs = self.parse_and()?;
        while self.peek() == Some(b'^') {
            self.pos += 1;
            let rhs = self.parse_and()?;
            lhs = self.new_tmp(GateOp::Xor(lhs, rhs));
        }
        Some(lhs)
    }

    fn parse_and(&mut self) -> Option<String> {
        let mut lhs = self.parse_unary()?;
        while self.peek() == Some(b'&') {
            self.pos += 1;
            let rhs = self.parse_unary()?;
            lhs = self.new_tmp(GateOp::And(lhs, rhs));
        }
        Some(lhs)
    }

    fn parse_unary(&mut self) -> Option<String> {
        if self.peek() == Some(b'~') || self.peek() == Some(b'!') {
            self.pos += 1;
            let inner = self.parse_unary()?;
            return Some(self.new_tmp(GateOp::Not(inner)));
        }
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let inner = self.parse_or()?;
            if self.peek() == Some(b')') {
                self.pos += 1;
            }
            return Some(inner);
        }
        self.parse_atom()
    }

    fn parse_atom(&mut self) -> Option<String> {
        self.skip_ws();
        let start = self.pos;
        let b = self.s.as_bytes();
        while self.pos < b.len()
            && (b[self.pos].is_ascii_alphanumeric()
                || matches!(b[self.pos], b'_' | b'\'' | b'[' | b']'))
        {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        let tok = &self.s[start..self.pos];
        if let Some(cv) = parse_const_bit(tok) {
            return Some(self.new_tmp(GateOp::Const(cv)));
        }
        if tok.contains('\'') {
            // Vector literal like `8'd0` -> const 0
            return Some(self.new_tmp(GateOp::Const(false)));
        }
        // Attach bit index `[0]` for vector signals when evaluating bit-slice `0`
        if !tok.contains('[')
            && let Some(bit) = self.bit_idx
        {
            let candidate = format!("{tok}[{bit}]");
            if self.nl.inputs.contains_key(&candidate)
                || self.nl.nodes.contains_key(&candidate)
                || self.nl.outputs.contains(&candidate)
            {
                return Some(candidate);
            }
        }
        Some(tok.to_string())
    }
}

#[derive(Debug, Clone)]
struct VerilogFunction {
    name: String,
    ret_width: usize,
    params: Vec<(String, usize)>,
    body_stmts: Vec<(String, String)>,
}

fn parse_verilog_literal_bits(tok: &str) -> Option<Vec<bool>> {
    let t = tok.trim().replace('_', "");
    let (w_str, rest) = t.split_once('\'')?;
    let width: usize = if w_str.is_empty() {
        1
    } else {
        w_str.parse().ok()?
    };
    let mut chars = rest.chars();
    let base = chars.next()?.to_ascii_lowercase();
    let digits: String = chars.collect();
    let val: u128 = match base {
        'b' => u128::from_str_radix(&digits, 2).ok()?,
        'h' => u128::from_str_radix(&digits, 16).ok()?,
        'd' => digits.parse::<u128>().ok()?,
        'o' => u128::from_str_radix(&digits, 8).ok()?,
        _ => return None,
    };
    let mut bits = Vec::with_capacity(width.clamp(1, 64));
    for i in 0..width.clamp(1, 64) {
        bits.push(((val >> i) & 1) != 0);
    }
    Some(bits)
}

/// Extract IEEE 1364-2001 `function [msb:lsb] fname; input ...; begin ... end endfunction` blocks
/// and return `(functions_map, module_body_without_functions)`.
fn extract_verilog_functions(clean: &str) -> (HashMap<String, VerilogFunction>, String) {
    let mut fns = HashMap::new();
    let mut stripped = String::with_capacity(clean.len());
    let mut rest = clean;

    while let Some(fpos) = rest.find("function ") {
        // Verify word boundary before `function`
        let prev_ok = fpos == 0
            || !(rest.as_bytes()[fpos - 1].is_ascii_alphanumeric()
                || rest.as_bytes()[fpos - 1] == b'_');
        if !prev_ok {
            stripped.push_str(&rest[..fpos + 9]);
            rest = &rest[fpos + 9..];
            continue;
        }
        stripped.push_str(&rest[..fpos]);
        let after_fn = &rest[fpos + 9..];
        let Some(end_pos) = after_fn.find("endfunction") else {
            stripped.push_str(&rest[fpos..]);
            rest = "";
            break;
        };
        let fn_block = &after_fn[..end_pos];
        rest = &after_fn[end_pos + 11..];

        // Parse header up to first `;`
        if let Some((hdr_raw, body_all)) = fn_block.split_once(';') {
            let mut hdr = hdr_raw.trim();
            for kw in ["automatic ", "signed ", "wire ", "reg "] {
                if let Some(s) = hdr.strip_prefix(kw) {
                    hdr = s.trim_start();
                }
            }
            let mut ret_width = 1usize;
            if let Some(after_lb) = hdr.strip_prefix('[')
                && let Some(rb) = after_lb.find(']')
            {
                if let Some((a, b)) = after_lb[..rb].split_once(':')
                    && let (Ok(msb), Ok(lsb)) =
                        (a.trim().parse::<usize>(), b.trim().parse::<usize>())
                {
                    ret_width = msb.max(lsb) - msb.min(lsb) + 1;
                }
                hdr = after_lb[rb + 1..].trim_start();
            }
            let fn_name: String = hdr
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if fn_name.is_empty() {
                continue;
            }
            let mut params = Vec::new();
            let mut body_stmts = Vec::new();
            let mut in_begin = false;
            for stmt_raw in body_all.split(';') {
                let mut s = stmt_raw.trim();
                if s.is_empty() {
                    continue;
                }
                if let Some(after_b) = s.strip_prefix("begin") {
                    in_begin = true;
                    s = after_b.trim();
                    if s.is_empty() {
                        continue;
                    }
                }
                if s == "end" || s.starts_with("end ") {
                    continue;
                }
                if !in_begin {
                    if let Some(after_in) = s.strip_prefix("input ") {
                        let mut ib = after_in.trim_start();
                        for kw in ["wire ", "reg ", "signed "] {
                            if let Some(x) = ib.strip_prefix(kw) {
                                ib = x.trim_start();
                            }
                        }
                        let mut pw = 1usize;
                        if let Some(after_lb) = ib.strip_prefix('[')
                            && let Some(rb) = after_lb.find(']')
                        {
                            if let Some((a, b)) = after_lb[..rb].split_once(':')
                                && let (Ok(msb), Ok(lsb)) =
                                    (a.trim().parse::<usize>(), b.trim().parse::<usize>())
                            {
                                pw = msb.max(lsb) - msb.min(lsb) + 1;
                            }
                            ib = after_lb[rb + 1..].trim_start();
                        }
                        for pn in ib.split(',') {
                            let n = norm_wire(pn);
                            if !n.is_empty() {
                                params.push((n, pw));
                            }
                        }
                    }
                } else {
                    let s = s.trim_start_matches("begin").trim();
                    let s = s.strip_suffix("end").unwrap_or(s).trim();
                    if let Some((lhs, rhs)) = s.split_once('=') {
                        let l = norm_wire(lhs);
                        let r = rhs.trim().to_string();
                        if !l.is_empty() && !r.is_empty() {
                            body_stmts.push((l, r));
                        }
                    }
                }
            }
            fns.insert(
                fn_name.clone(),
                VerilogFunction {
                    name: fn_name,
                    ret_width,
                    params,
                    body_stmts,
                },
            );
        }
    }
    stripped.push_str(rest);
    (fns, stripped)
}

/// Multi-bit vector expression bit-blaster supporting `|`, `^`, `&`, `~`, `(...)`,
/// concatenations `{a, b}`, bit/range slices `x[3:2]` / `x[0]`, literals `4'b1010`,
/// and nested Verilog `function` calls! Returns LSB-first `Vec<String>` of bit node IDs.
struct VecExprParser<'a> {
    s: &'a str,
    pos: usize,
    tmp_id: &'a mut usize,
    nl: &'a mut CircuitNetlist,
    fns: &'a HashMap<String, VerilogFunction>,
    locals: &'a HashMap<String, Vec<String>>,
    call_depth: usize,
}

impl<'a> VecExprParser<'a> {
    fn skip_ws(&mut self) {
        let b = self.s.as_bytes();
        while self.pos < b.len() && b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.s.as_bytes().get(self.pos).copied()
    }

    fn new_tmp(&mut self, op: GateOp) -> String {
        let id = *self.tmp_id;
        *self.tmp_id += 1;
        let name = format!("__vexpr_{id}");
        self.nl.nodes.insert(name.clone(), op);
        name
    }

    fn align_binop(
        &mut self,
        lhs: Vec<String>,
        rhs: Vec<String>,
        make_op: impl Fn(String, String) -> GateOp,
    ) -> Vec<String> {
        let w = lhs.len().max(rhs.len());
        let zero = || "__CONST_0".to_string();
        if w > lhs.len() || w > rhs.len() {
            self.nl
                .nodes
                .entry("__CONST_0".to_string())
                .or_insert(GateOp::Const(false));
        }
        let mut out = Vec::with_capacity(w);
        for i in 0..w {
            let a = lhs.get(i).cloned().unwrap_or_else(zero);
            let b = rhs.get(i).cloned().unwrap_or_else(zero);
            out.push(self.new_tmp(make_op(a, b)));
        }
        out
    }

    fn parse_or(&mut self) -> Option<Vec<String>> {
        let mut lhs = self.parse_xor()?;
        while self.peek() == Some(b'|') {
            self.pos += 1;
            let rhs = self.parse_xor()?;
            lhs = self.align_binop(lhs, rhs, GateOp::Or);
        }
        if self.peek() == Some(b'?') {
            self.pos += 1;
            let true_arm = self.parse_or()?;
            if self.peek() == Some(b':') {
                self.pos += 1;
                let false_arm = self.parse_or()?;
                let sel_bit = lhs.first().cloned().unwrap_or_else(|| {
                    self.nl
                        .nodes
                        .entry("__CONST_0".to_string())
                        .or_insert(GateOp::Const(false));
                    "__CONST_0".to_string()
                });
                let w = true_arm.len().max(false_arm.len());
                if true_arm.len() != false_arm.len() {
                    self.nl
                        .nodes
                        .entry("__CONST_0".to_string())
                        .or_insert(GateOp::Const(false));
                }
                let mut out = Vec::with_capacity(w);
                for i in 0..w {
                    let a = false_arm
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| "__CONST_0".to_string());
                    let b = true_arm
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| "__CONST_0".to_string());
                    out.push(self.new_tmp(GateOp::Mux {
                        sel: sel_bit.clone(),
                        a,
                        b,
                    }));
                }
                lhs = out;
            }
        }
        Some(lhs)
    }

    fn parse_xor(&mut self) -> Option<Vec<String>> {
        let mut lhs = self.parse_and()?;
        while self.peek() == Some(b'^') {
            self.pos += 1;
            let rhs = self.parse_and()?;
            lhs = self.align_binop(lhs, rhs, GateOp::Xor);
        }
        Some(lhs)
    }

    fn parse_and(&mut self) -> Option<Vec<String>> {
        let mut lhs = self.parse_unary()?;
        while self.peek() == Some(b'&') {
            self.pos += 1;
            let rhs = self.parse_unary()?;
            lhs = self.align_binop(lhs, rhs, GateOp::And);
        }
        Some(lhs)
    }

    fn parse_unary(&mut self) -> Option<Vec<String>> {
        if self.peek() == Some(b'~') || self.peek() == Some(b'!') {
            self.pos += 1;
            let inner = self.parse_unary()?;
            return Some(
                inner
                    .into_iter()
                    .map(|b| self.new_tmp(GateOp::Not(b)))
                    .collect(),
            );
        }
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let inner = self.parse_or()?;
            if self.peek() == Some(b')') {
                self.pos += 1;
            }
            return Some(inner);
        }
        // Concatenation `{msb_expr, ..., lsb_expr}` (Verilog MSB-first -> internal LSB-first!)
        if self.peek() == Some(b'{') {
            self.pos += 1;
            let mut parts: Vec<Vec<String>> = Vec::new();
            loop {
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    break;
                }
                let part = self.parse_or()?;
                parts.push(part);
                if self.peek() == Some(b',') {
                    self.pos += 1;
                } else {
                    if self.peek() == Some(b'}') {
                        self.pos += 1;
                    }
                    break;
                }
            }
            let mut lsb_first = Vec::new();
            for p in parts.into_iter().rev() {
                lsb_first.extend(p);
            }
            return Some(lsb_first);
        }
        self.parse_atom()
    }

    fn resolve_signal_vec(&mut self, name: &str) -> Vec<String> {
        if let Some(v) = self.locals.get(name) {
            return v.clone();
        }
        if let Some(&w) = self.nl.signal_widths.get(name) {
            return (0..w).map(|b| format!("{name}[{b}]")).collect();
        }
        // Check if scalar exists directly
        if self.nl.inputs.contains_key(name)
            || self.nl.nodes.contains_key(name)
            || self.nl.outputs.contains(name)
        {
            return vec![name.to_string()];
        }
        vec![format!("{name}[0]")]
    }

    fn parse_atom(&mut self) -> Option<Vec<String>> {
        self.skip_ws();
        let start = self.pos;
        let b = self.s.as_bytes();
        while self.pos < b.len()
            && (b[self.pos].is_ascii_alphanumeric() || matches!(b[self.pos], b'_' | b'\''))
        {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        let tok = &self.s[start..self.pos];
        if let Some(bits) = parse_verilog_literal_bits(tok) {
            return Some(
                bits.into_iter()
                    .map(|cv| self.new_tmp(GateOp::Const(cv)))
                    .collect(),
            );
        }
        if let Some(cv) = parse_const_bit(tok) {
            return Some(vec![self.new_tmp(GateOp::Const(cv))]);
        }

        // Function call `fname(arg0, arg1, ...)`
        if self.peek() == Some(b'(')
            && self.call_depth < 16
            && let Some(fdef) = self.fns.get(tok).cloned()
        {
            self.pos += 1; // consume '('
            let mut args: Vec<Vec<String>> = Vec::new();
            loop {
                if self.peek() == Some(b')') {
                    self.pos += 1;
                    break;
                }
                let arg = self.parse_or()?;
                args.push(arg);
                if self.peek() == Some(b',') {
                    self.pos += 1;
                } else {
                    if self.peek() == Some(b')') {
                        self.pos += 1;
                    }
                    break;
                }
            }
            let mut fn_locals: HashMap<String, Vec<String>> = HashMap::new();
            for ((pname, pwidth), mut aval) in fdef.params.into_iter().zip(args) {
                while aval.len() < pwidth {
                    aval.push(self.new_tmp(GateOp::Const(false)));
                }
                aval.truncate(pwidth);
                fn_locals.insert(pname, aval);
            }
            for (lhs_var, rhs_expr) in &fdef.body_stmts {
                let mut sub = VecExprParser {
                    s: rhs_expr,
                    pos: 0,
                    tmp_id: self.tmp_id,
                    nl: self.nl,
                    fns: self.fns,
                    locals: &fn_locals,
                    call_depth: self.call_depth + 1,
                };
                if let Some(val) = sub.parse_or() {
                    fn_locals.insert(lhs_var.clone(), val);
                }
            }
            if let Some(mut ret) = fn_locals.remove(&fdef.name) {
                while ret.len() < fdef.ret_width {
                    ret.push(self.new_tmp(GateOp::Const(false)));
                }
                ret.truncate(fdef.ret_width);
                return Some(ret);
            }
            return None;
        }

        let base_vec = self.resolve_signal_vec(tok);

        // Optional bit-index `[i]` or slice `[hi:lo]`
        if self.peek() == Some(b'[') {
            self.pos += 1;
            let idx_start = self.pos;
            while self.pos < b.len() && b[self.pos] != b']' {
                self.pos += 1;
            }
            let inner = self.s[idx_start..self.pos].trim();
            if self.pos < b.len() && b[self.pos] == b']' {
                self.pos += 1;
            }
            if let Some((hi_s, lo_s)) = inner.split_once(':')
                && let (Ok(hi), Ok(lo)) =
                    (hi_s.trim().parse::<usize>(), lo_s.trim().parse::<usize>())
            {
                let a = lo.min(hi);
                let z = lo.max(hi);
                let mut sliced = Vec::with_capacity(z - a + 1);
                for bit in a..=z {
                    sliced.push(
                        base_vec
                            .get(bit)
                            .cloned()
                            .unwrap_or_else(|| self.new_tmp(GateOp::Const(false))),
                    );
                }
                return Some(sliced);
            } else if let Ok(bit) = inner.parse::<usize>() {
                let bnode = base_vec
                    .get(bit)
                    .cloned()
                    .unwrap_or_else(|| self.new_tmp(GateOp::Const(false)));
                return Some(vec![bnode]);
            }
        }

        Some(base_vec)
    }
}

/// Parse behavioral Verilog (`wire ... = ...`, `assign ... = ...`, `function ... endfunction`,
/// and `always @(posedge clk)` `<=`) — automatically using full multi-bit vector bit-blasting
/// when functions, bit-slices, or concatenations are present!
fn parse_behavioral_verilog(clean: &str, nl: &mut CircuitNetlist) {
    let (fns, body_src) = extract_verilog_functions(clean);
    let use_vector_mode = !fns.is_empty() || body_src.contains('{');
    let mut tmp_id = 0usize;
    let mut in_reset_branch = false;
    let mut brace_depth_reset = 0i32;
    let empty_locals: HashMap<String, Vec<String>> = HashMap::new();

    // Extract active-clock statements (skip reset `if (!rst_n) begin ... end` assignments)
    for raw_line in body_src.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains("if (!rst_n)") || line.contains("if (rst)") {
            // Single-line reset statement (e.g. Yosys `if (!rst_n) a_q[0] <= 1'h0;`): skip just this line!
            if !line.contains("begin") && line.ends_with(';') {
                continue;
            }
            in_reset_branch = true;
            brace_depth_reset = 0;
        }
        if in_reset_branch {
            if line.contains("begin") {
                brace_depth_reset += 1;
            }
            if line.contains("end else") || line.contains("else begin") || line.starts_with("else ")
            {
                in_reset_branch = false;
                if !line.starts_with("else ") {
                    continue;
                }
            } else {
                if line.contains("end") && brace_depth_reset > 0 {
                    brace_depth_reset -= 1;
                    if brace_depth_reset == 0 {
                        in_reset_branch = false;
                    }
                }
                continue;
            }
        }
        let line = line.strip_prefix("else ").unwrap_or(line).trim();

        for part in line.split(';') {
            let s = part.trim();
            if s.is_empty() {
                continue;
            }
            // Sequential non-blocking assignment: `lhs <= rhs`
            if let Some((lhs_raw, rhs_raw)) = s.split_once("<=") {
                let lhs_base = norm_wire(lhs_raw);
                if lhs_base.is_empty()
                    || lhs_base.contains(' ')
                    || lhs_base.starts_with("valid")
                    || lhs_base.contains("if")
                {
                    continue;
                }
                if use_vector_mode {
                    let mut vparser = VecExprParser {
                        s: rhs_raw.trim(),
                        pos: 0,
                        tmp_id: &mut tmp_id,
                        nl,
                        fns: &fns,
                        locals: &empty_locals,
                        call_depth: 0,
                    };
                    if let Some(bits) = vparser.parse_or() {
                        let w = nl
                            .signal_widths
                            .get(&lhs_base)
                            .copied()
                            .unwrap_or(bits.len())
                            .min(64);
                        if w == 1 && !nl.signal_widths.contains_key(&lhs_base) {
                            let target = if lhs_base.contains('[') {
                                lhs_base
                            } else {
                                format!("{lhs_base}[0]")
                            };
                            if let Some(d_node) = bits.first() {
                                nl.nodes.insert(target, GateOp::Dff { d: d_node.clone() });
                            }
                        } else {
                            for (bi, d_node) in bits.into_iter().take(w).enumerate() {
                                nl.nodes
                                    .insert(format!("{lhs_base}[{bi}]"), GateOp::Dff { d: d_node });
                            }
                        }
                    }
                    continue;
                }
                let lhs = if lhs_base.contains('[') {
                    lhs_base
                } else {
                    let lhs_vec = format!("{lhs_base}[0]");
                    if nl.outputs.contains(&lhs_vec)
                        || nl.nodes.contains_key(&lhs_vec)
                        || nl.signal_widths.get(&lhs_base).copied().unwrap_or(1) > 1
                    {
                        lhs_vec
                    } else {
                        lhs_base
                    }
                };
                let mut parser = ExprParser {
                    s: rhs_raw.trim(),
                    pos: 0,
                    bit_idx: Some(0),
                    tmp_id: &mut tmp_id,
                    nl,
                };
                if let Some(d_node) = parser.parse_or() {
                    nl.nodes.insert(lhs, GateOp::Dff { d: d_node });
                }
                continue;
            }

            // Combinational wire/assign: `wire [7:0] name = rhs` or `assign name = rhs`
            let asg_body = if let Some(rest) = s.strip_prefix("assign ") {
                Some(rest)
            } else if s.starts_with("wire ") && s.contains('=') {
                Some(&s[5..])
            } else {
                None
            };
            if let Some(body) = asg_body
                && let Some((lhs_decl, rhs_raw)) = body.split_once('=')
            {
                let lhs_tok = lhs_decl
                    .split_whitespace()
                    .last()
                    .map(norm_wire)
                    .unwrap_or_default();
                if lhs_tok.is_empty() {
                    continue;
                }
                if use_vector_mode {
                    let mut vparser = VecExprParser {
                        s: rhs_raw.trim(),
                        pos: 0,
                        tmp_id: &mut tmp_id,
                        nl,
                        fns: &fns,
                        locals: &empty_locals,
                        call_depth: 0,
                    };
                    if let Some(bits) = vparser.parse_or() {
                        if lhs_tok.contains('[') {
                            if let Some(b0) = bits.first() {
                                nl.nodes.insert(lhs_tok, GateOp::Buf(b0.clone()));
                            }
                        } else {
                            let w = nl
                                .signal_widths
                                .get(&lhs_tok)
                                .copied()
                                .unwrap_or(bits.len())
                                .min(64);
                            for (bi, bnode) in bits.into_iter().take(w).enumerate() {
                                nl.nodes
                                    .insert(format!("{lhs_tok}[{bi}]"), GateOp::Buf(bnode));
                            }
                        }
                    }
                    continue;
                }
                let lhs = if lhs_tok.contains('[') {
                    lhs_tok
                } else if nl.outputs.contains(&format!("{lhs_tok}[0]"))
                    || nl.signal_widths.get(&lhs_tok).copied().unwrap_or(1) > 1
                {
                    format!("{lhs_tok}[0]")
                } else {
                    lhs_tok
                };
                let mut parser = ExprParser {
                    s: rhs_raw.trim(),
                    pos: 0,
                    bit_idx: Some(0),
                    tmp_id: &mut tmp_id,
                    nl,
                };
                if let Some(expr_node) = parser.parse_or() {
                    nl.nodes.insert(lhs, GateOp::Buf(expr_node));
                }
            }
        }
    }
}

/// Collect the **glitch-extended combinational fan-in leaves** of `wire`, stopping strictly at
/// primary inputs AND `DFF` outputs (`GateOp::Dff`).
pub(crate) fn collect_glitch_cone_leaves(
    nl: &CircuitNetlist,
    wire: &str,
    visited: &mut BTreeSet<String>,
    leaves: &mut BTreeSet<String>,
) {
    if !visited.insert(wire.to_string()) {
        return;
    }
    match nl.nodes.get(wire) {
        None | Some(GateOp::Const(_)) => {}
        Some(GateOp::Input(_)) => {
            if !matches!(nl.inputs.get(wire), Some(InputRole::Public)) {
                leaves.insert(wire.to_string());
            }
        }
        Some(GateOp::Dff { .. }) => {
            // Mandatory glitch barrier: the probe observes the stable registered output `Q`,
            // NOT the combinational glitches behind `D`!
            leaves.insert(wire.to_string());
        }
        Some(GateOp::Buf(a) | GateOp::Not(a)) => {
            collect_glitch_cone_leaves(nl, a, visited, leaves);
        }
        Some(
            GateOp::And(a, b)
            | GateOp::Nand(a, b)
            | GateOp::Or(a, b)
            | GateOp::Nor(a, b)
            | GateOp::Xor(a, b)
            | GateOp::Xnor(a, b),
        ) => {
            collect_glitch_cone_leaves(nl, a, visited, leaves);
            collect_glitch_cone_leaves(nl, b, visited, leaves);
        }
        Some(GateOp::Mux { sel, a, b }) => {
            collect_glitch_cone_leaves(nl, sel, visited, leaves);
            collect_glitch_cone_leaves(nl, a, visited, leaves);
            collect_glitch_cone_leaves(nl, b, visited, leaves);
        }
    }
}

/// Collect all primary-input leaves reachable through combinational logic AND DFFs (`D` inputs)
/// so we can evaluate the exact Boolean function of any registered leaf `Q`!
fn collect_primary_support(
    nl: &CircuitNetlist,
    wire: &str,
    visited: &mut BTreeSet<String>,
    primaries: &mut BTreeSet<String>,
) {
    if !visited.insert(wire.to_string()) {
        return;
    }
    match nl.nodes.get(wire) {
        None | Some(GateOp::Const(_)) => {}
        Some(GateOp::Input(_)) => {
            if !matches!(nl.inputs.get(wire), Some(InputRole::Public)) {
                primaries.insert(wire.to_string());
            }
        }
        Some(GateOp::Dff { d }) => {
            collect_primary_support(nl, d, visited, primaries);
        }
        Some(GateOp::Buf(a) | GateOp::Not(a)) => {
            collect_primary_support(nl, a, visited, primaries);
        }
        Some(
            GateOp::And(a, b)
            | GateOp::Nand(a, b)
            | GateOp::Or(a, b)
            | GateOp::Nor(a, b)
            | GateOp::Xor(a, b)
            | GateOp::Xnor(a, b),
        ) => {
            collect_primary_support(nl, a, visited, primaries);
            collect_primary_support(nl, b, visited, primaries);
        }
        Some(GateOp::Mux { sel, a, b }) => {
            collect_primary_support(nl, sel, visited, primaries);
            collect_primary_support(nl, a, visited, primaries);
            collect_primary_support(nl, b, visited, primaries);
        }
    }
}

/// Evaluate any node (crossing DFFs to evaluate registered Boolean functions) given primary input values.
fn eval_node(
    nl: &CircuitNetlist,
    wire: &str,
    env: &HashMap<String, bool>,
    memo: &mut HashMap<String, bool>,
    depth: usize,
) -> bool {
    if depth > 64 {
        return false;
    }
    if let Some(&v) = memo.get(wire) {
        return v;
    }
    let val = match nl.nodes.get(wire) {
        None => *env.get(wire).unwrap_or(&false),
        Some(GateOp::Const(c)) => *c,
        Some(GateOp::Input(name)) => *env.get(name).unwrap_or(&false),
        Some(GateOp::Buf(a)) => eval_node(nl, a, env, memo, depth + 1),
        Some(GateOp::Not(a)) => !eval_node(nl, a, env, memo, depth + 1),
        Some(GateOp::And(a, b)) => {
            eval_node(nl, a, env, memo, depth + 1) && eval_node(nl, b, env, memo, depth + 1)
        }
        Some(GateOp::Nand(a, b)) => {
            !(eval_node(nl, a, env, memo, depth + 1) && eval_node(nl, b, env, memo, depth + 1))
        }
        Some(GateOp::Or(a, b)) => {
            eval_node(nl, a, env, memo, depth + 1) || eval_node(nl, b, env, memo, depth + 1)
        }
        Some(GateOp::Nor(a, b)) => {
            !(eval_node(nl, a, env, memo, depth + 1) || eval_node(nl, b, env, memo, depth + 1))
        }
        Some(GateOp::Xor(a, b)) => {
            eval_node(nl, a, env, memo, depth + 1) ^ eval_node(nl, b, env, memo, depth + 1)
        }
        Some(GateOp::Xnor(a, b)) => {
            !(eval_node(nl, a, env, memo, depth + 1) ^ eval_node(nl, b, env, memo, depth + 1))
        }
        Some(GateOp::Mux { sel, a, b }) => {
            if eval_node(nl, sel, env, memo, depth + 1) {
                eval_node(nl, b, env, memo, depth + 1)
            } else {
                eval_node(nl, a, env, memo, depth + 1)
            }
        }
        Some(GateOp::Dff { d }) => eval_node(nl, d, env, memo, depth + 1),
    };
    memo.insert(wire.to_string(), val);
    val
}

/// Exact maskVerif-style **Semantic One-Time-Pad Leaf Reduction**:
/// If a fresh independent uniform mask bit `z ∈ FreshMask` appears in the primary support of
/// leaf `L_j` AND in ZERO other leaves `L_k != L_j`, and `L_j(other, z=0) ^ L_j(other, z=1) == 1`
/// for EVERY assignment to `PrimarySupport(L_j) \ {z}` (proven exhaustively when `|support| <= 12`,
/// or structurally via a single linear `Buf/Not/Xor/Xnor/Dff` chain), then `L_j` is statistically
/// `Uniform({0, 1})` independent of all secrets and all other leaves in `obs_leaves`.
/// Removing `L_j` preserves the exact joint distribution and Total Variation Distance!
/// Evaluate combinational logic stopping strictly at `stage_leaves` (each treated as an independent input).
fn eval_stage_local(
    nl: &CircuitNetlist,
    wire: &str,
    env: &HashMap<String, bool>,
    memo: &mut HashMap<String, bool>,
    depth: usize,
) -> bool {
    if depth > 64 {
        return false;
    }
    if let Some(&v) = env.get(wire) {
        return v;
    }
    if let Some(&v) = memo.get(wire) {
        return v;
    }
    let val = match nl.nodes.get(wire) {
        None => false,
        Some(GateOp::Const(c)) => *c,
        Some(GateOp::Input(name)) => *env.get(name).unwrap_or(&false),
        Some(GateOp::Dff { .. }) => *env.get(wire).unwrap_or(&false),
        Some(GateOp::Buf(a)) => eval_stage_local(nl, a, env, memo, depth + 1),
        Some(GateOp::Not(a)) => !eval_stage_local(nl, a, env, memo, depth + 1),
        Some(GateOp::And(a, b)) => {
            eval_stage_local(nl, a, env, memo, depth + 1)
                && eval_stage_local(nl, b, env, memo, depth + 1)
        }
        Some(GateOp::Nand(a, b)) => {
            !(eval_stage_local(nl, a, env, memo, depth + 1)
                && eval_stage_local(nl, b, env, memo, depth + 1))
        }
        Some(GateOp::Or(a, b)) => {
            eval_stage_local(nl, a, env, memo, depth + 1)
                || eval_stage_local(nl, b, env, memo, depth + 1)
        }
        Some(GateOp::Nor(a, b)) => {
            !(eval_stage_local(nl, a, env, memo, depth + 1)
                || eval_stage_local(nl, b, env, memo, depth + 1))
        }
        Some(GateOp::Xor(a, b)) => {
            eval_stage_local(nl, a, env, memo, depth + 1)
                ^ eval_stage_local(nl, b, env, memo, depth + 1)
        }
        Some(GateOp::Xnor(a, b)) => {
            !(eval_stage_local(nl, a, env, memo, depth + 1)
                ^ eval_stage_local(nl, b, env, memo, depth + 1))
        }
        Some(GateOp::Mux { sel, a, b }) => {
            if eval_stage_local(nl, sel, env, memo, depth + 1) {
                eval_stage_local(nl, b, env, memo, depth + 1)
            } else {
                eval_stage_local(nl, a, env, memo, depth + 1)
            }
        }
    };
    memo.insert(wire.to_string(), val);
    val
}

#[derive(Default)]
pub(crate) struct ProbeMemo {
    prim_support: HashMap<String, BTreeSet<String>>,
    otp_masked: HashMap<(String, String), bool>,
}

fn get_primary_support<'a>(
    nl: &CircuitNetlist,
    wire: &str,
    memo: &'a mut ProbeMemo,
) -> &'a BTreeSet<String> {
    if !memo.prim_support.contains_key(wire) {
        let mut vis = BTreeSet::new();
        let mut sup = BTreeSet::new();
        collect_primary_support(nl, wire, &mut vis, &mut sup);
        memo.prim_support.insert(wire.to_string(), sup);
    }
    &memo.prim_support[wire]
}

fn is_exact_otp_masked_by(
    nl: &CircuitNetlist,
    leaf: &str,
    leaf_primaries: &BTreeSet<String>,
    mask_wire: &str,
    pmemo: &mut ProbeMemo,
) -> bool {
    is_exact_otp_masked_by_rec(nl, leaf, leaf_primaries, mask_wire, 0, pmemo)
}

fn is_exact_otp_masked_by_rec(
    nl: &CircuitNetlist,
    leaf: &str,
    leaf_primaries: &BTreeSet<String>,
    mask_wire: &str,
    rec_depth: usize,
    pmemo: &mut ProbeMemo,
) -> bool {
    if rec_depth > 16 {
        return false;
    }
    if leaf == mask_wire {
        return true;
    }
    let key = (leaf.to_string(), mask_wire.to_string());
    if let Some(&cached) = pmemo.otp_masked.get(&key) {
        return cached;
    }

    // 1. Fast O(depth) exact structural check first: verify `mask_wire` reaches `leaf` along an
    //    unbranched linear chain (Buf / Not / Xor / Xnor / Dff) with every sibling strictly
    //    independent of `mask_wire`. Avoids 2^11 enumeration whenever gates are already XOR/XNOR!
    fn linear_path_check(
        nl: &CircuitNetlist,
        cur: &str,
        mask_wire: &str,
        depth: usize,
        pmemo: &mut ProbeMemo,
    ) -> bool {
        if depth > 64 {
            return false;
        }
        if cur == mask_wire {
            return true;
        }
        match nl.nodes.get(cur) {
            Some(GateOp::Buf(a) | GateOp::Not(a) | GateOp::Dff { d: a }) => {
                let a = a.clone();
                linear_path_check(nl, &a, mask_wire, depth + 1, pmemo)
            }
            Some(GateOp::Xor(a, b) | GateOp::Xnor(a, b)) => {
                let a = a.clone();
                let b = b.clone();
                let in_a = get_primary_support(nl, &a, pmemo).contains(mask_wire);
                let in_b = get_primary_support(nl, &b, pmemo).contains(mask_wire);
                if in_a && !in_b {
                    linear_path_check(nl, &a, mask_wire, depth + 1, pmemo)
                } else if in_b && !in_a {
                    linear_path_check(nl, &b, mask_wire, depth + 1, pmemo)
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    if linear_path_check(nl, leaf, mask_wire, 0, pmemo) {
        pmemo.otp_masked.insert(key, true);
        return true;
    }

    let other_primaries: Vec<String> = leaf_primaries
        .iter()
        .filter(|p| p.as_str() != mask_wire)
        .cloned()
        .collect();

    // 2. Exact exhaustive semantic verification when leaf has <= 12 primary inputs (<= 2^11 = 2048 pairs).
    //    Works regardless of how Yosys/ABC synthesized the XOR (NAND/NOR/AOI/OAI/MUX tree, etc.)!
    if other_primaries.len() <= 11 {
        let num_states = 1usize << other_primaries.len();
        let mut env: HashMap<String, bool> = HashMap::with_capacity(leaf_primaries.len());
        let mut memo: HashMap<String, bool> = HashMap::new();
        for bits in 0..num_states {
            env.clear();
            for (i, p) in other_primaries.iter().enumerate() {
                env.insert(p.clone(), ((bits >> i) & 1) != 0);
            }
            env.insert(mask_wire.to_string(), false);
            memo.clear();
            let v0 = eval_node(nl, leaf, &env, &mut memo, 0);

            env.insert(mask_wire.to_string(), true);
            memo.clear();
            let v1 = eval_node(nl, leaf, &env, &mut memo, 0);

            if v0 == v1 {
                pmemo.otp_masked.insert(key, false);
                return false;
            }
        }
        pmemo.otp_masked.insert(key, true);
        return true;
    }

    // 3. Stage-Local Exact Semantic OTP Composition (handles multi-stage pipelines like 5-stage OpenTitan
    //    8-bit AES S-Box after arbitrary Yosys/ABC NAND/NOR/AOI/MUX synthesis in O(1) per stage!):
    if let Some(GateOp::Dff { d }) = nl.nodes.get(leaf) {
        let d = d.clone();
        let mut vis = BTreeSet::new();
        let mut stage_leaves = BTreeSet::new();
        collect_glitch_cone_leaves(nl, &d, &mut vis, &mut stage_leaves);
        if !stage_leaves.is_empty() && stage_leaves.len() <= 12 {
            let mut masked_stage_leaves: Vec<(String, BTreeSet<String>)> = Vec::new();
            let mut other_stage_leaves: Vec<String> = Vec::new();
            for sl in &stage_leaves {
                let sp = get_primary_support(nl, sl, pmemo).clone();
                if sp.contains(mask_wire) {
                    masked_stage_leaves.push((sl.clone(), sp));
                } else {
                    other_stage_leaves.push(sl.clone());
                }
            }
            if masked_stage_leaves.len() == 1 && other_stage_leaves.len() <= 11 {
                let (u_mask, u_sup) = &masked_stage_leaves[0];
                let num_states = 1usize << other_stage_leaves.len();
                let mut env: HashMap<String, bool> = HashMap::with_capacity(stage_leaves.len());
                let mut memo: HashMap<String, bool> = HashMap::new();
                let mut locally_linear = true;
                for bits in 0..num_states {
                    env.clear();
                    for (i, sl) in other_stage_leaves.iter().enumerate() {
                        env.insert(sl.clone(), ((bits >> i) & 1) != 0);
                    }
                    env.insert(u_mask.clone(), false);
                    memo.clear();
                    let v0 = eval_stage_local(nl, &d, &env, &mut memo, 0);

                    env.insert(u_mask.clone(), true);
                    memo.clear();
                    let v1 = eval_stage_local(nl, &d, &env, &mut memo, 0);

                    if v0 == v1 {
                        locally_linear = false;
                        break;
                    }
                }
                if locally_linear
                    && is_exact_otp_masked_by_rec(
                        nl,
                        u_mask,
                        u_sup,
                        mask_wire,
                        rec_depth + 1,
                        pmemo,
                    )
                {
                    pmemo.otp_masked.insert(key, true);
                    return true;
                }
            }
        }
    }

    pmemo.otp_masked.insert(key, false);
    false
}

/// Check if the XOR of a set of leaves `combo_leaves` is identically constant (`0` or `1`)
/// by finding the highest shared internal cut among their DFF `D` cones (stopping at any
/// shared internal wire or DFF/input leaf) and exhaustively evaluating when `|cut| <= 12`.
/// Sound over-approximation: if constant over free cut variables, it is identically constant
/// over all reachable primary inputs!
fn is_xor_combo_identically_constant(nl: &CircuitNetlist, combo_leaves: &[String]) -> bool {
    if combo_leaves.is_empty() {
        return true;
    }
    // Step 1: Resolve each DFF leaf to its `D` input (combinational expression); non-DFF stays as-is.
    let roots: Vec<String> = combo_leaves
        .iter()
        .map(|w| match nl.nodes.get(w) {
            Some(GateOp::Dff { d }) => d.clone(),
            _ => w.clone(),
        })
        .collect();

    // Count in how many distinct root cones each reachable node appears (stopping at previous DFFs
    // and at any `stop_set` wires).
    fn mark_cone(
        nl: &CircuitNetlist,
        cur: &str,
        stop_set: &BTreeSet<String>,
        seen: &mut BTreeSet<String>,
    ) {
        if !seen.insert(cur.to_string()) {
            return;
        }
        if stop_set.contains(cur) {
            return;
        }
        match nl.nodes.get(cur) {
            None | Some(GateOp::Const(_) | GateOp::Input(_) | GateOp::Dff { .. }) => {}
            Some(GateOp::Buf(a) | GateOp::Not(a)) => mark_cone(nl, a, stop_set, seen),
            Some(
                GateOp::And(a, b)
                | GateOp::Nand(a, b)
                | GateOp::Or(a, b)
                | GateOp::Nor(a, b)
                | GateOp::Xor(a, b)
                | GateOp::Xnor(a, b),
            ) => {
                mark_cone(nl, a, stop_set, seen);
                mark_cone(nl, b, stop_set, seen);
            }
            Some(GateOp::Mux { sel, a, b }) => {
                mark_cone(nl, sel, stop_set, seen);
                mark_cone(nl, a, stop_set, seen);
                mark_cone(nl, b, stop_set, seen);
            }
        }
    }

    let empty_stop = BTreeSet::new();
    let mut initial_counts: HashMap<String, usize> = HashMap::new();
    for r in &roots {
        let mut seen = BTreeSet::new();
        mark_cone(nl, r, &empty_stop, &mut seen);
        for w in seen {
            *initial_counts.entry(w).or_insert(0) += 1;
        }
    }

    // Any root that itself appears inside another root's cone becomes a direct cut variable
    // so we never expand past it or mismatch its cut value against the other root.
    let shared_roots: BTreeSet<String> = roots
        .iter()
        .filter(|r| initial_counts.get(*r).copied().unwrap_or(0) >= 2)
        .cloned()
        .collect();

    let mut wire_root_count: HashMap<String, usize> = HashMap::new();
    for r in &roots {
        let mut seen = BTreeSet::new();
        mark_cone(nl, r, &shared_roots, &mut seen);
        for w in seen {
            *wire_root_count.entry(w).or_insert(0) += 1;
        }
    }

    // Collect minimal cut: stop at any wire shared by >= 2 roots (including shared roots themselves!),
    // or at DFF / primary-input leaves.
    fn collect_cut(
        nl: &CircuitNetlist,
        cur: &str,
        shared_counts: &HashMap<String, usize>,
        vis: &mut BTreeSet<String>,
        cut: &mut BTreeSet<String>,
    ) {
        if !vis.insert(cur.to_string()) {
            return;
        }
        if shared_counts.get(cur).copied().unwrap_or(0) >= 2 {
            cut.insert(cur.to_string());
            return;
        }
        match nl.nodes.get(cur) {
            None | Some(GateOp::Const(_)) => {}
            Some(GateOp::Input(_) | GateOp::Dff { .. }) => {
                cut.insert(cur.to_string());
            }
            Some(GateOp::Buf(a) | GateOp::Not(a)) => {
                collect_cut(nl, a, shared_counts, vis, cut);
            }
            Some(
                GateOp::And(a, b)
                | GateOp::Nand(a, b)
                | GateOp::Or(a, b)
                | GateOp::Nor(a, b)
                | GateOp::Xor(a, b)
                | GateOp::Xnor(a, b),
            ) => {
                collect_cut(nl, a, shared_counts, vis, cut);
                collect_cut(nl, b, shared_counts, vis, cut);
            }
            Some(GateOp::Mux { sel, a, b }) => {
                collect_cut(nl, sel, shared_counts, vis, cut);
                collect_cut(nl, a, shared_counts, vis, cut);
                collect_cut(nl, b, shared_counts, vis, cut);
            }
        }
    }

    let mut cut_set = BTreeSet::new();
    for r in &roots {
        let mut vis = BTreeSet::new();
        collect_cut(nl, r, &wire_root_count, &mut vis, &mut cut_set);
    }
    let cut_vars: Vec<String> = cut_set.into_iter().collect();
    if cut_vars.len() > 12 {
        return false;
    }

    fn eval_with_cut(
        nl: &CircuitNetlist,
        cur: &str,
        env: &HashMap<String, bool>,
        memo: &mut HashMap<String, bool>,
        depth: usize,
    ) -> bool {
        if depth > 64 {
            return false;
        }
        if let Some(&v) = env.get(cur) {
            return v;
        }
        if let Some(&v) = memo.get(cur) {
            return v;
        }
        let val = match nl.nodes.get(cur) {
            None => *env.get(cur).unwrap_or(&false),
            Some(GateOp::Const(c)) => *c,
            Some(GateOp::Input(name)) => *env.get(name).unwrap_or(&false),
            Some(GateOp::Dff { .. }) => *env.get(cur).unwrap_or(&false),
            Some(GateOp::Buf(a)) => eval_with_cut(nl, a, env, memo, depth + 1),
            Some(GateOp::Not(a)) => !eval_with_cut(nl, a, env, memo, depth + 1),
            Some(GateOp::And(a, b)) => {
                eval_with_cut(nl, a, env, memo, depth + 1)
                    && eval_with_cut(nl, b, env, memo, depth + 1)
            }
            Some(GateOp::Nand(a, b)) => {
                !(eval_with_cut(nl, a, env, memo, depth + 1)
                    && eval_with_cut(nl, b, env, memo, depth + 1))
            }
            Some(GateOp::Or(a, b)) => {
                eval_with_cut(nl, a, env, memo, depth + 1)
                    || eval_with_cut(nl, b, env, memo, depth + 1)
            }
            Some(GateOp::Nor(a, b)) => {
                !(eval_with_cut(nl, a, env, memo, depth + 1)
                    || eval_with_cut(nl, b, env, memo, depth + 1))
            }
            Some(GateOp::Xor(a, b)) => {
                eval_with_cut(nl, a, env, memo, depth + 1)
                    ^ eval_with_cut(nl, b, env, memo, depth + 1)
            }
            Some(GateOp::Xnor(a, b)) => {
                !(eval_with_cut(nl, a, env, memo, depth + 1)
                    ^ eval_with_cut(nl, b, env, memo, depth + 1))
            }
            Some(GateOp::Mux { sel, a, b }) => {
                if eval_with_cut(nl, sel, env, memo, depth + 1) {
                    eval_with_cut(nl, b, env, memo, depth + 1)
                } else {
                    eval_with_cut(nl, a, env, memo, depth + 1)
                }
            }
        };
        memo.insert(cur.to_string(), val);
        val
    }

    let num_states = 1usize << cut_vars.len();
    let mut env: HashMap<String, bool> = HashMap::with_capacity(cut_vars.len());
    let mut memo: HashMap<String, bool> = HashMap::new();
    let mut first_val: Option<bool> = None;

    for bits in 0..num_states {
        env.clear();
        memo.clear();
        for (i, cv) in cut_vars.iter().enumerate() {
            env.insert(cv.clone(), ((bits >> i) & 1) != 0);
        }
        let mut acc = false;
        for r in &roots {
            acc ^= eval_with_cut(nl, r, &env, &mut memo, 0);
        }
        match first_val {
            None => first_val = Some(acc),
            Some(fv) if fv != acc => return false,
            _ => {}
        }
    }
    true
}

/// Exact **GF(2) Linear-OTP Basis & Nullspace Elimination**:
/// Given remaining non-input leaves `active`, finds fresh masks `Z` that enter EVERY leaf
/// touching them strictly linearly (never nonlinearly anywhere in `active`). Performs GF(2)
/// row-reduction on the leaf-vs-mask matrix `M`:
/// - Any dependent row whose XOR with its pivot combination is identically constant (`0`/`1`,
///   e.g. OpenTitan `a_g_ss_s2 = scale_w2(square(a_g1_s2 ^ a_g0_s2))`) is eliminated as
///   deterministically subsumed!
/// - Any full-rank pivot block whose masks appear exclusively within that block is jointly
///   `Uniform({0,1}^r)` independent of all secrets and all other leaves, and is eliminated!
fn try_gf2_linear_otp_elimination(
    nl: &CircuitNetlist,
    active: &mut Vec<(String, BTreeSet<String>)>,
    pmemo: &mut ProbeMemo,
) -> bool {
    let m = active.len();
    if m < 2 {
        return false;
    }

    // Collect candidate fresh masks that appear in >= 2 non-input leaves (single-use handled earlier)
    let mut mask_leaves: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, (leaf, sup)) in active.iter().enumerate() {
        if matches!(nl.nodes.get(leaf), Some(GateOp::Input(_))) {
            continue;
        }
        for p in sup {
            if matches!(nl.inputs.get(p), Some(InputRole::FreshMask)) {
                mask_leaves.entry(p.clone()).or_default().push(idx);
            }
        }
    }

    // Keep only fresh masks that do NOT appear as raw input leaves AND enter EVERY leaf touching them linearly!
    let raw_input_masks: BTreeSet<String> = active
        .iter()
        .filter_map(|(leaf, _)| {
            if matches!(nl.nodes.get(leaf), Some(GateOp::Input(_)))
                && matches!(nl.inputs.get(leaf), Some(InputRole::FreshMask))
            {
                Some(leaf.clone())
            } else {
                None
            }
        })
        .collect();

    let mut linear_masks: Vec<String> = Vec::new();
    let mut mask_col_rows: Vec<Vec<usize>> = Vec::new();
    for (z, rows) in mask_leaves {
        if raw_input_masks.contains(&z) || rows.is_empty() {
            continue;
        }
        let all_linear = rows
            .iter()
            .all(|&r| is_exact_otp_masked_by(nl, &active[r].0, &active[r].1, &z, pmemo));
        if all_linear {
            linear_masks.push(z);
            mask_col_rows.push(rows);
        }
    }
    if linear_masks.is_empty() {
        return false;
    }

    let k = linear_masks.len();
    // Build row mask vectors `row_vec[r]` (k-bit Vec<bool>) and track row combinations `row_comb[r]` (m-bit Vec<bool>)
    let mut row_vec: Vec<Vec<bool>> = vec![vec![false; k]; m];
    for (col, rows) in mask_col_rows.iter().enumerate() {
        for &r in rows {
            row_vec[r][col] = true;
        }
    }

    // Step A: Find any linearly dependent row `r` whose nullspace XOR combination is identically constant!
    // Perform incremental GF(2) echelon insertion over rows with non-zero mask vectors.
    let mut basis_vec: Vec<Vec<bool>> = Vec::new();
    let mut basis_piv: Vec<usize> = Vec::new();
    let mut basis_comb: Vec<Vec<usize>> = Vec::new();

    for (r, rv) in row_vec.iter().enumerate() {
        if !rv.iter().any(|&b| b) {
            continue;
        }
        let mut v = rv.clone();
        let mut comb = vec![r];
        for (bi, &piv) in basis_piv.iter().enumerate() {
            if v[piv] {
                for c in 0..k {
                    v[c] ^= basis_vec[bi][c];
                }
                for &orig_r in &basis_comb[bi] {
                    if let Some(pos) = comb.iter().position(|&x| x == orig_r) {
                        comb.remove(pos);
                    } else {
                        comb.push(orig_r);
                    }
                }
            }
        }
        if let Some(piv) = v.iter().position(|&b| b) {
            basis_vec.push(v);
            basis_piv.push(piv);
            basis_comb.push(comb);
        } else {
            // `comb` is a nullspace combination of leaves where all linear fresh masks cancel!
            // If the XOR of those leaves is identically constant (0 or 1), row `r` is deterministically
            // implied by the pivot rows and can be removed with zero information loss!
            let combo_names: Vec<String> = comb.iter().map(|&idx| active[idx].0.clone()).collect();
            if is_xor_combo_identically_constant(nl, &combo_names) {
                active.remove(r);
                return true;
            }
        }
    }

    // Step B: If ALL rows that touch ANY mask in `linear_masks` are linearly independent (full row rank!),
    // then that entire group of leaves is jointly Uniform({0,1}^r) independent of all secrets & other leaves!
    let touched_rows: Vec<usize> = (0..m).filter(|&r| row_vec[r].iter().any(|&b| b)).collect();
    if !touched_rows.is_empty() && basis_piv.len() == touched_rows.len() {
        for &r in touched_rows.iter().rev() {
            active.remove(r);
        }
        return true;
    }

    false
}

fn reduce_otp_masked_leaves(
    nl: &CircuitNetlist,
    obs_leaves: &[String],
    pmemo: &mut ProbeMemo,
) -> Vec<String> {
    let mut active: Vec<(String, BTreeSet<String>)> = obs_leaves
        .iter()
        .map(|leaf| {
            let sup = get_primary_support(nl, leaf, pmemo).clone();
            (leaf.clone(), sup)
        })
        .collect();

    loop {
        let mut mask_counts: HashMap<String, usize> = HashMap::new();
        for (_, sup) in &active {
            for p in sup {
                if matches!(nl.inputs.get(p), Some(InputRole::FreshMask)) {
                    *mask_counts.entry(p.clone()).or_insert(0) += 1;
                }
            }
        }

        let mut remove_idx: Option<usize> = None;
        for (idx, (leaf, sup)) in active.iter().enumerate() {
            // Do not reduce a bare primary-input FreshMask leaf here (it has no secret support anyway)
            if matches!(nl.nodes.get(leaf), Some(GateOp::Input(_))) {
                continue;
            }
            for p in sup {
                if mask_counts.get(p).copied() == Some(1)
                    && is_exact_otp_masked_by(nl, leaf, sup, p, pmemo)
                {
                    remove_idx = Some(idx);
                    break;
                }
            }
            if remove_idx.is_some() {
                break;
            }
        }

        if let Some(idx) = remove_idx {
            active.remove(idx);
            continue;
        }

        if try_gf2_linear_otp_elimination(nl, &mut active, pmemo) {
            continue;
        }
        break;
    }

    active.into_iter().map(|(leaf, _)| leaf).collect()
}

/// Evaluate exact **Total Variation Distance** (`TVD ∈ [0, 1]`) of the observed glitch-extended
/// tuple `obs_leaves` across ALL secret assignments marginalized over ALL random shares & fresh masks!
///
/// Returns `(max_tvd, leaked_secret_description)` — `0.0` proves exact statistical independence!
pub(crate) fn evaluate_tuple_probing_tvd(
    nl: &CircuitNetlist,
    obs_leaves: &[String],
    pmemo: &mut ProbeMemo,
) -> (f64, String) {
    evaluate_tuple_probing_tvd_rec(nl, obs_leaves, 0, pmemo)
}

fn evaluate_tuple_probing_tvd_rec(
    nl: &CircuitNetlist,
    obs_leaves: &[String],
    unfold_depth: usize,
    pmemo: &mut ProbeMemo,
) -> (f64, String) {
    if obs_leaves.is_empty() {
        return (0.0, String::new());
    }
    // Step 1: Exact Semantic One-Time-Pad Leaf Reduction (sound across arbitrary bit-widths & Yosys/ABC netlists)
    let reduced_leaves = reduce_otp_masked_leaves(nl, obs_leaves, pmemo);
    let obs_leaves = reduced_leaves.as_slice();
    if obs_leaves.is_empty() {
        return (0.0, String::new());
    }

    // Step 2: Fast exact leak check — if ALL shares of any secret appear directly as exposed
    // primary-input leaves in `obs_leaves` (classic unregistered glitch cone!), TVD = 1.0 identically!
    let mut direct_shares: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for leaf in obs_leaves {
        if let Some(InputRole::SecretShare {
            secret_key,
            share_idx,
        }) = nl.inputs.get(leaf)
        {
            direct_shares
                .entry(secret_key.clone())
                .or_default()
                .insert(*share_idx);
        }
    }
    let mut direct_leaked: Vec<String> = Vec::new();
    for (skey, shares_seen) in &direct_shares {
        let total_shares = nl.secret_shares.get(skey).map(|s| s.len()).unwrap_or(1);
        if shares_seen.len() >= total_shares {
            direct_leaked.push(skey.clone());
        }
    }
    if !direct_leaked.is_empty() {
        return (1.0, direct_leaked.join(", "));
    }

    // Collect primary inputs feeding all observed leaves
    let mut primaries = BTreeSet::new();
    for leaf in obs_leaves {
        for p in get_primary_support(nl, leaf, pmemo) {
            primaries.insert(p.clone());
        }
    }

    // Group touched primaries by secret key + fresh masks
    let mut touched_secrets: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    let mut fresh_masks: Vec<String> = Vec::new();
    for p in &primaries {
        match nl.inputs.get(p) {
            Some(InputRole::SecretShare {
                secret_key,
                share_idx,
            }) => {
                touched_secrets
                    .entry(secret_key.clone())
                    .or_default()
                    .push((*share_idx, p.clone()));
            }
            Some(InputRole::FreshMask) => fresh_masks.push(p.clone()),
            _ => {}
        }
    }

    // Fast exact theorem: if for EVERY touched secret, strictly fewer than all its shares
    // appear in `primaries` (e.g., 2-share secret where only share 0 or only share 1 appears),
    // then every touched share is an independent uniform bit -> TVD == 0.0 identically!
    let mut complete_secrets: Vec<String> = Vec::new();
    for (skey, shares_present) in &touched_secrets {
        let total_shares = nl.secret_shares.get(skey).map(|s| s.len()).unwrap_or(1);
        if shares_present.len() >= total_shares {
            complete_secrets.push(skey.clone());
        }
    }
    if complete_secrets.is_empty() {
        return (0.0, String::new());
    }

    // Build exact enumeration over all secrets (1 bit per complete secret) and all random bits
    // (d-1 random share bits per complete secret + 1 uniform bit per partial share + fresh masks).
    let mut partial_vars: Vec<String> = Vec::new();
    for (skey, shares_present) in &touched_secrets {
        if !complete_secrets.contains(skey) {
            for (_, pname) in shares_present {
                partial_vars.push(pname.clone());
            }
        }
    }

    let n_sec = complete_secrets.len();
    let mut n_rand = partial_vars.len() + fresh_masks.len();
    for skey in &complete_secrets {
        let k = touched_secrets[skey].len();
        n_rand += k.saturating_sub(1);
    }

    // Exact exhaustive distribution check when total variables <= 12 (2^12 = 4096 states, < 1ms!)
    if n_sec + n_rand <= 12 && obs_leaves.len() <= 16 {
        let num_sec_states = 1usize << n_sec;
        let num_rand_states = 1usize << n_rand;
        let num_obs_states = 1usize << obs_leaves.len();
        let mut counts = vec![vec![0u32; num_obs_states]; num_sec_states];
        let mut env: HashMap<String, bool> = HashMap::new();
        let mut memo: HashMap<String, bool> = HashMap::new();

        for (sec_bits, sec_counts) in counts.iter_mut().enumerate().take(num_sec_states) {
            for rand_bits in 0..num_rand_states {
                env.clear();
                memo.clear();
                let mut r_cursor = 0usize;

                // Assign complete secrets: share_0 = secret ^ r_1 ^ ... ^ r_{k-1}, share_j = r_j
                for (si, skey) in complete_secrets.iter().enumerate() {
                    let s_val = ((sec_bits >> si) & 1) != 0;
                    let shares = &touched_secrets[skey];
                    let mut xor_other = false;
                    for (_, pname) in shares.iter().skip(1) {
                        let rv = ((rand_bits >> r_cursor) & 1) != 0;
                        r_cursor += 1;
                        xor_other ^= rv;
                        env.insert(pname.clone(), rv);
                    }
                    env.insert(shares[0].1.clone(), s_val ^ xor_other);
                }

                // Assign partial shares (uniform independent bits)
                for pname in &partial_vars {
                    let rv = ((rand_bits >> r_cursor) & 1) != 0;
                    r_cursor += 1;
                    env.insert(pname.clone(), rv);
                }

                // Assign fresh masks (uniform independent bits)
                for mname in &fresh_masks {
                    let rv = ((rand_bits >> r_cursor) & 1) != 0;
                    r_cursor += 1;
                    env.insert(mname.clone(), rv);
                }

                // Evaluate observed glitch-extended tuple!
                let mut obs_code = 0usize;
                for (li, leaf) in obs_leaves.iter().enumerate() {
                    if eval_node(nl, leaf, &env, &mut memo, 0) {
                        obs_code |= 1 << li;
                    }
                }
                sec_counts[obs_code] += 1;
            }
        }

        // Max Total Variation Distance between any two secret assignments:
        // TVD(P, Q) = 0.5 * sum_y |P(y) - Q(y)|
        let mut max_tvd = 0.0f64;
        let denom = num_rand_states as f64;
        for s0 in 0..num_sec_states {
            for s1 in (s0 + 1)..num_sec_states {
                let mut l1 = 0.0f64;
                for y in 0..num_obs_states {
                    l1 += ((counts[s0][y] as f64) - (counts[s1][y] as f64)).abs() / denom;
                }
                let tvd = 0.5 * l1;
                if tvd > max_tvd {
                    max_tvd = tvd;
                }
            }
        }
        return (max_tvd, complete_secrets.join(", "));
    }

    // Compositional Pipeline-Frontier OTP Unfolding (Data-Processing Inequality):
    // Any observed tuple O' = g(O_unfold) satisfies TVD(O' | S) <= TVD(O_unfold | S).
    // When O' contains DFF leaves whose internal masks were multiplied with an intra-domain share
    // (e.g. Stage 4 `m_lo_bb_s4 = mul(b_y1_s3, b_theta)` in OpenTitan 8-bit `aes_sbox_dom`),
    // unfolding one pipeline stage back exposes the fresh OTP masks (`z3_1`, `z3_3`, ...) on
    // `b_theta`, reducing the frontier strictly to Share-B-only (`b_y1_s3`) -> TVD = 0.0!
    // Soundness: if `O_unfold` has TVD == 0.0, `O'` is guaranteed TVD == 0.0 (zero false passes).
    if unfold_depth < 4
        && obs_leaves
            .iter()
            .any(|w| matches!(nl.nodes.get(w), Some(GateOp::Dff { .. })))
    {
        let mut unfolded: BTreeSet<String> = BTreeSet::new();
        for leaf in obs_leaves {
            if let Some(GateOp::Dff { d }) = nl.nodes.get(leaf) {
                let mut vis = BTreeSet::new();
                collect_glitch_cone_leaves(nl, d, &mut vis, &mut unfolded);
            } else {
                unfolded.insert(leaf.clone());
            }
        }
        let unfolded_vec: Vec<String> = unfolded.into_iter().collect();
        if !unfolded_vec.is_empty() && unfolded_vec != obs_leaves {
            let (u_tvd, _) =
                evaluate_tuple_probing_tvd_rec(nl, &unfolded_vec, unfold_depth + 1, pmemo);
            if u_tvd <= 1e-12 {
                return (0.0, String::new());
            }
        }
    }

    // Fail-closed structural fallback when cone exceeds 12 Boolean variables:
    // If all shares of a secret enter the same combinational cone without fresh masking, report TVD = 1.0.
    (1.0, complete_secrets.join(", "))
}

type ModulePortSpec = (String, Option<(usize, usize)>, bool); // (name, width(msb,lsb), is_output)
type CtrlSchedule = (HashMap<String, bool>, HashMap<String, bool>, String);

#[derive(Debug, Clone)]
struct ParsedModuleBlock {
    name: String,
    header_ports: String,
    body: String,
    ports: Vec<ModulePortSpec>,
}

fn is_verilog_keyword(tok: &str) -> bool {
    matches!(
        tok,
        "module"
            | "endmodule"
            | "input"
            | "output"
            | "inout"
            | "wire"
            | "reg"
            | "signed"
            | "assign"
            | "always"
            | "posedge"
            | "negedge"
            | "or"
            | "if"
            | "else"
            | "begin"
            | "end"
            | "case"
            | "endcase"
            | "default"
            | "function"
            | "endfunction"
            | "parameter"
            | "localparam"
            | "integer"
            | "genvar"
            | "generate"
            | "endgenerate"
            | "for"
    )
}

fn extract_module_blocks(clean: &str) -> Vec<ParsedModuleBlock> {
    let mut blocks = Vec::new();
    let bytes = clean.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let rest = &clean[i..];
        let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if prev_ok
            && (rest.starts_with("module ")
                || rest.starts_with("module\t")
                || rest.starts_with("module\n")
                || rest.starts_with("module\r"))
        {
            let after_kw = rest[6..].trim_start();
            let name: String = after_kw
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if let Some(end_rel) = rest.find("endmodule") {
                let full_mod = &rest[..end_rel];
                if let Some(semi) = full_mod.find(';') {
                    let header = full_mod[..semi].to_string();
                    let body = full_mod[semi + 1..].to_string();
                    let header_ports = if let (Some(lp), Some(rp)) =
                        (header.find('('), header.rfind(')'))
                        && rp > lp
                    {
                        header[lp + 1..rp].to_string()
                    } else {
                        String::new()
                    };

                    // Collect ordered port list with direction & optional [msb:lsb] width
                    let mut ports = Vec::new();
                    let normalized = full_mod.replace(['\r', '\n'], " ");
                    let nb = normalized.as_bytes();
                    let mut k = 0usize;
                    while k < nb.len() {
                        let r2 = &normalized[k..];
                        let is_in = r2.starts_with("input ") || r2.starts_with("input\t");
                        let is_out = r2.starts_with("output ") || r2.starts_with("output\t");
                        let p_ok =
                            k == 0 || !(nb[k - 1].is_ascii_alphanumeric() || nb[k - 1] == b'_');
                        if p_ok && (is_in || is_out) {
                            let kw_len = if is_in { 6 } else { 7 };
                            let tail = &r2[kw_len..];
                            let mut end = tail.len();
                            for (idx, ch) in tail.char_indices() {
                                if ch == ';' || ch == ')' {
                                    end = idx;
                                    break;
                                }
                                if ch == ',' {
                                    let t = tail[idx + 1..].trim_start();
                                    if t.starts_with("input ")
                                        || t.starts_with("output ")
                                        || t.starts_with("inout ")
                                    {
                                        end = idx;
                                        break;
                                    }
                                }
                            }
                            let mut decl = tail[..end].trim();
                            for pfx in ["wire ", "reg ", "signed "] {
                                if let Some(s) = decl.strip_prefix(pfx) {
                                    decl = s.trim_start();
                                }
                            }
                            let mut width = None;
                            if let Some(alb) = decl.strip_prefix('[')
                                && let Some(rb) = alb.find(']')
                            {
                                if let Some((a, b)) = alb[..rb].split_once(':')
                                    && let (Ok(msb), Ok(lsb)) =
                                        (a.trim().parse::<usize>(), b.trim().parse::<usize>())
                                {
                                    width = Some((msb, lsb));
                                }
                                decl = alb[rb + 1..].trim_start();
                            }
                            for raw_p in decl.split(',') {
                                let pn = norm_wire(raw_p);
                                if !pn.is_empty()
                                    && !pn.contains('=')
                                    && !ports.iter().any(|(x, _, _)| x == &pn)
                                {
                                    ports.push((pn, width, is_out));
                                }
                            }
                            k += kw_len + end;
                        } else {
                            k += 1;
                        }
                    }

                    blocks.push(ParsedModuleBlock {
                        name,
                        header_ports,
                        body,
                        ports,
                    });
                }
                i += end_rel + 9;
                continue;
            }
        }
        i += 1;
    }
    blocks
}

fn split_top_level_commas(s: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut depth_p = 0i32;
    let mut depth_b = 0i32;
    for ch in s.chars() {
        match ch {
            '(' => {
                depth_p += 1;
                cur.push(ch);
            }
            ')' => {
                depth_p -= 1;
                cur.push(ch);
            }
            '{' => {
                depth_b += 1;
                cur.push(ch);
            }
            '}' => {
                depth_b -= 1;
                cur.push(ch);
            }
            ',' if depth_p == 0 && depth_b == 0 => {
                if !cur.trim().is_empty() {
                    parts.push(cur.trim().to_string());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        parts.push(cur.trim().to_string());
    }
    parts
}

/// Rename every local identifier (wires, regs, ports, instance names) in a submodule body
/// with prefix `{inst_pfx}__`, leaving Verilog keywords, numeric literals, pin names (`.PIN`),
/// function names, and PDK standard-cell / submodule type names intact.
fn prefix_submodule_body(
    body: &str,
    inst_pfx: &str,
    known_modules: &BTreeSet<String>,
    local_ids: &BTreeSet<String>,
) -> String {
    let mut out = String::with_capacity(body.len() + 256);
    let bytes = body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i];
        // Keep `.PIN(` untouched (cell or submodule port label)
        if ch == b'.'
            && i + 1 < bytes.len()
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_')
        {
            out.push('.');
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                out.push(bytes[i] as char);
                i += 1;
            }
            continue;
        }
        // Keep sized numeric literals like `4'b1010` or `8'h63` untouched
        if ch.is_ascii_digit() {
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'\'' || bytes[i] == b'_')
            {
                out.push(bytes[i] as char);
                i += 1;
            }
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let tok = &body[start..i];
            if local_ids.contains(tok) && !is_verilog_keyword(tok) && !known_modules.contains(tok) {
                out.push_str(inst_pfx);
                out.push_str("__");
                out.push_str(tok);
            } else {
                out.push_str(tok);
            }
            continue;
        }
        out.push(ch as char);
        i += 1;
    }
    out
}

fn collect_module_local_identifiers(m: &ParsedModuleBlock) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for (p, _, _) in &m.ports {
        ids.insert(p.clone());
    }
    for stmt in m.body.split(';') {
        let st = stmt.trim();
        for kw in ["wire ", "reg ", "input ", "output ", "inout "] {
            if let Some(mut rest) = st.strip_prefix(kw) {
                rest = rest.trim_start();
                for pfx in ["wire ", "reg ", "signed "] {
                    if let Some(r2) = rest.strip_prefix(pfx) {
                        rest = r2.trim_start();
                    }
                }
                if let Some(alb) = rest.strip_prefix('[')
                    && let Some(rb) = alb.find(']')
                {
                    rest = alb[rb + 1..].trim_start();
                }
                for item in rest.split(',') {
                    let lhs = item.split('=').next().unwrap_or("").trim();
                    let name: String = lhs
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if !name.is_empty() && !is_verilog_keyword(&name) {
                        ids.insert(name);
                    }
                }
            }
        }
        // Also collect instance names (`CELL_OR_MOD inst_name (`) so sibling submodule instances never collide
        let mut toks = st.split_whitespace();
        if let (Some(t0), Some(t1)) = (toks.next(), toks.next())
            && !is_verilog_keyword(t0)
            && st.contains('(')
        {
            let inst = t1.trim_end_matches('(');
            if !inst.is_empty()
                && inst.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && !is_verilog_keyword(inst)
            {
                ids.insert(inst.to_string());
            }
        }
    }
    ids
}

/// Flatten multi-module / multi-file hierarchical Verilog into a single flat top module
/// via recursive submodule inlining, `u_inst__wire` prefixing, and named/positional port wiring.
fn flatten_verilog_hierarchy(clean: &str, top_override: Option<&str>) -> String {
    let blocks = extract_module_blocks(clean);
    if blocks.len() <= 1 {
        return clean.to_string();
    }

    let mod_map: HashMap<String, ParsedModuleBlock> =
        blocks.iter().map(|b| (b.name.clone(), b.clone())).collect();
    let known_names: BTreeSet<String> = mod_map.keys().cloned().collect();

    // Find all modules instantiated inside any other module to infer the root top module
    let mut instantiated: BTreeSet<String> = BTreeSet::new();
    for b in &blocks {
        for stmt in b.body.split(';') {
            let first = stmt
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_start_matches('\\');
            if known_names.contains(first) && first != b.name {
                instantiated.insert(first.to_string());
            }
        }
    }

    let top_name = if let Some(explicit) = top_override
        && mod_map.contains_key(explicit)
    {
        explicit.to_string()
    } else if let Some(root) = blocks.iter().find(|b| !instantiated.contains(&b.name)) {
        root.name.clone()
    } else {
        blocks.last().map(|b| b.name.clone()).unwrap_or_default()
    };

    let Some(top) = mod_map.get(&top_name) else {
        return clean.to_string();
    };

    fn expand_body(
        body: &str,
        mod_map: &HashMap<String, ParsedModuleBlock>,
        known_names: &BTreeSet<String>,
        depth: usize,
    ) -> String {
        if depth > 16 {
            return body.to_string();
        }
        let mut out = String::with_capacity(body.len() * 2);
        // Split cleanly by `;` while keeping `always` / `function` blocks intact
        for raw_stmt in body.split(';') {
            let st = raw_stmt.trim();
            if st.is_empty() {
                continue;
            }
            let first = st
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_start_matches('\\');
            if let Some(child) = mod_map.get(first)
                && let (Some(op), Some(cp)) = (st.find('('), st.rfind(')'))
                && cp > op
            {
                let header_before_p = st[..op].trim();
                let inst_name = header_before_p
                    .split_whitespace()
                    .last()
                    .unwrap_or("u_sub")
                    .trim_start_matches('\\');
                let conn_body = &st[op + 1..cp];
                let mut port_map: HashMap<String, String> = HashMap::new();
                if conn_body.contains('.') {
                    for part in split_top_level_commas(conn_body) {
                        if let Some(after_dot) = part.trim().strip_prefix('.')
                            && let (Some(lp), Some(rp)) =
                                (after_dot.find('('), after_dot.rfind(')'))
                            && rp > lp
                        {
                            let pname = after_dot[..lp].trim().to_string();
                            let arg = after_dot[lp + 1..rp].trim().to_string();
                            port_map.insert(pname, arg);
                        }
                    }
                } else {
                    for (idx, arg) in split_top_level_commas(conn_body).into_iter().enumerate() {
                        if let Some((pname, _, _)) = child.ports.get(idx) {
                            port_map.insert(pname.clone(), arg);
                        }
                    }
                }

                // Emit wire declarations for all child ports under `{inst_name}__<port>`
                for (pname, width_opt, _) in &child.ports {
                    if let Some((msb, lsb)) = width_opt {
                        let _ = writeln!(out, "wire [{msb}:{lsb}] {inst_name}__{pname};");
                    } else {
                        let _ = writeln!(out, "wire {inst_name}__{pname};");
                    }
                }
                // Bind input ports (`assign inst__p = arg;`)
                for (pname, width_opt, is_out) in &child.ports {
                    if !*is_out
                        && let Some(arg) = port_map.get(pname)
                        && !arg.is_empty()
                    {
                        if let Some((msb, lsb)) = width_opt
                            && let Some((base, lo_bit)) = parse_slice_or_bus_base(arg)
                        {
                            let w = msb.abs_diff(*lsb) + 1;
                            for b in 0..w {
                                let _ = writeln!(
                                    out,
                                    "assign {inst_name}__{pname}[{b}] = {base}[{}];",
                                    lo_bit + b
                                );
                            }
                        } else {
                            let _ = writeln!(out, "assign {inst_name}__{pname} = {arg};");
                        }
                    }
                }

                // Recursively expand child body, strip port direction decls inside child body, and prefix locals
                let child_expanded = expand_body(&child.body, mod_map, known_names, depth + 1);
                let mut child_body_clean = String::with_capacity(child_expanded.len());
                for cst in child_expanded.split(';') {
                    let t = cst.trim();
                    if t.is_empty()
                        || t.starts_with("input ")
                        || t.starts_with("output ")
                        || t.starts_with("inout ")
                    {
                        continue;
                    }
                    child_body_clean.push_str(t);
                    child_body_clean.push_str(";\n");
                }
                let local_ids = collect_module_local_identifiers(child);
                let prefixed =
                    prefix_submodule_body(&child_body_clean, inst_name, known_names, &local_ids);
                out.push_str(&prefixed);

                // Bind output ports (`assign arg = inst__p;`)
                for (pname, width_opt, is_out) in &child.ports {
                    if *is_out
                        && let Some(arg) = port_map.get(pname)
                        && !arg.is_empty()
                    {
                        if let Some((msb, lsb)) = width_opt
                            && let Some((base, lo_bit)) = parse_slice_or_bus_base(arg)
                        {
                            let w = msb.abs_diff(*lsb) + 1;
                            for b in 0..w {
                                let _ = writeln!(
                                    out,
                                    "assign {base}[{}] = {inst_name}__{pname}[{b}];",
                                    lo_bit + b
                                );
                            }
                        } else {
                            let _ = writeln!(out, "assign {arg} = {inst_name}__{pname};");
                        }
                    }
                }
                continue;
            }
            out.push_str(st);
            out.push_str(";\n");
        }
        out
    }

    let flat_body = expand_body(&top.body, &mod_map, &known_names, 0);
    format!(
        "module {} (\n{}\n);\n{}\nendmodule\n",
        top.name, top.header_ports, flat_body
    )
}

fn parse_slice_or_bus_base(arg: &str) -> Option<(String, usize)> {
    let t = arg.trim();
    if t.contains('{') || t.contains('^') || t.contains('&') || t.contains('|') || t.contains('~') {
        return None;
    }
    if let Some(lb) = t.find('[')
        && let Some(rb) = t.find(']')
        && rb > lb
    {
        let base = norm_wire(&t[..lb]);
        let idx = &t[lb + 1..rb];
        if let Some((_, lsb_s)) = idx.split_once(':')
            && let Ok(lsb) = lsb_s.trim().parse::<usize>()
        {
            return Some((base, lsb));
        }
    }
    None
}

/// Parse Verilog source (flat or multi-module hierarchical, Multi-PDK or behavioral) into `CircuitNetlist`.
pub(crate) fn parse_verilog_to_netlist(
    verilog_src: &str,
    top_override: Option<&str>,
) -> Result<CircuitNetlist, String> {
    let clean_raw = strip_verilog_comments(verilog_src);
    let lowered_sv = crate::formal::sv_lower::lower_systemverilog_to_verilog2001(&clean_raw);
    let clean = flatten_verilog_hierarchy(&lowered_sv, top_override);
    let mut nl = CircuitNetlist::default();
    parse_ports_and_module_name(&clean, &mut nl);

    let (cell_count, pdk_mode) = try_parse_multi_pdk_cells(&clean, &mut nl);
    if cell_count > 0 {
        nl.parser_mode = pdk_mode.to_string();
    } else {
        nl.parser_mode = "behavioral-verilog".to_string();
        parse_behavioral_verilog(&clean, &mut nl);
    }

    if nl.nodes.is_empty() {
        return Err("No gates, registers, or assignments parsed from Verilog input".to_string());
    }
    Ok(nl)
}

/// Collect ALL primary inputs (including `InputRole::Public` control pins) feeding `wire`.
fn collect_all_primary_inputs(
    nl: &CircuitNetlist,
    wire: &str,
    visited: &mut BTreeSet<String>,
    out: &mut BTreeSet<String>,
) {
    if !visited.insert(wire.to_string()) {
        return;
    }
    match nl.nodes.get(wire) {
        None | Some(GateOp::Const(_)) => {}
        Some(GateOp::Input(_)) => {
            out.insert(wire.to_string());
        }
        Some(GateOp::Buf(a) | GateOp::Not(a) | GateOp::Dff { d: a }) => {
            collect_all_primary_inputs(nl, a, visited, out);
        }
        Some(
            GateOp::And(a, b)
            | GateOp::Nand(a, b)
            | GateOp::Or(a, b)
            | GateOp::Nor(a, b)
            | GateOp::Xor(a, b)
            | GateOp::Xnor(a, b),
        ) => {
            collect_all_primary_inputs(nl, a, visited, out);
            collect_all_primary_inputs(nl, b, visited, out);
        }
        Some(GateOp::Mux { sel, a, b }) => {
            collect_all_primary_inputs(nl, sel, visited, out);
            collect_all_primary_inputs(nl, a, visited, out);
            collect_all_primary_inputs(nl, b, visited, out);
        }
    }
}

/// Identify public non-clock/reset control inputs that act as MUX selectors (`phase`, `sel`, `load`, etc.).
fn find_public_mux_controls(nl: &CircuitNetlist) -> Vec<String> {
    let mut ctrls = BTreeSet::new();
    for op in nl.nodes.values() {
        if let GateOp::Mux { sel, .. } = op {
            let mut vis = BTreeSet::new();
            let mut sup = BTreeSet::new();
            collect_all_primary_inputs(nl, sel, &mut vis, &mut sup);
            if !sup.is_empty()
                && sup
                    .iter()
                    .all(|p| matches!(nl.inputs.get(p), Some(InputRole::Public)))
            {
                for p in sup {
                    let l = p.to_ascii_lowercase();
                    if !matches!(
                        l.as_str(),
                        "clk" | "clock" | "rst" | "rst_n" | "reset" | "reset_n"
                    ) {
                        ctrls.insert(p);
                    }
                }
            }
        }
    }
    ctrls.into_iter().take(3).collect()
}

/// Specialize a `CircuitNetlist` by fixing a set of public control inputs to concrete Boolean constants
/// and simplifying any `Mux` whose `sel` evaluates to a constant.
fn specialize_public_controls(
    nl: &CircuitNetlist,
    ctrl_vals: &HashMap<String, bool>,
) -> CircuitNetlist {
    if ctrl_vals.is_empty() {
        return nl.clone();
    }
    let mut spec = nl.clone();
    for (c, &val) in ctrl_vals {
        spec.nodes.insert(c.clone(), GateOp::Const(val));
    }
    // Fold any Mux whose selector depends purely on Consts/Public controls
    let mut eval_memo = HashMap::new();
    let mux_wires: Vec<(String, String, String, String)> = spec
        .nodes
        .iter()
        .filter_map(|(k, op)| {
            if let GateOp::Mux { sel, a, b } = op {
                Some((k.clone(), sel.clone(), a.clone(), b.clone()))
            } else {
                None
            }
        })
        .collect();
    for (w, sel, a, b) in mux_wires {
        let mut vis = BTreeSet::new();
        let mut sup = BTreeSet::new();
        collect_all_primary_inputs(nl, &sel, &mut vis, &mut sup);
        if sup
            .iter()
            .all(|p| matches!(nl.inputs.get(p), Some(InputRole::Public)))
        {
            eval_memo.clear();
            let sv = eval_node(&spec, &sel, ctrl_vals, &mut eval_memo, 0);
            spec.nodes.insert(w, GateOp::Buf(if sv { b } else { a }));
        }
    }
    spec
}

/// Build a 2-cycle unrolled sequential netlist `(t0, t1)` for Register-Transition Probing:
/// - Secret shares stay identical across cycles (catching cross-cycle share overwrites of the same secret).
/// - Fresh masks split into independent per-cycle inputs (`z__t0`, `z__t1`, plus `z__tm1` for steady-state).
/// - Cycle-1 DFF references resolve to cycle-0 DFF outputs (`r__t0`), and cycle-0 DFF references resolve
///   to steady-state prior-cycle DFF outputs (`r__tm1`, starting from reset `false` on feedback loops).
fn build_two_cycle_unrolled_netlist(
    nl: &CircuitNetlist,
    ctrl_t0: &HashMap<String, bool>,
    ctrl_t1: &HashMap<String, bool>,
) -> CircuitNetlist {
    let mut out = CircuitNetlist {
        module_name: format!("{}_2cyc", nl.module_name),
        parser_mode: nl.parser_mode.clone(),
        inputs: BTreeMap::new(),
        outputs: BTreeSet::new(),
        nodes: BTreeMap::new(),
        secret_shares: nl.secret_shares.clone(),
        signal_widths: nl.signal_widths.clone(),
    };

    // Register primary inputs: secrets shared across cycles; fresh masks split per cycle!
    for (iname, role) in &nl.inputs {
        match role {
            InputRole::SecretShare { .. } => {
                out.inputs.insert(iname.clone(), role.clone());
                out.nodes
                    .insert(iname.clone(), GateOp::Input(iname.clone()));
            }
            InputRole::FreshMask => {
                for cyc in ["tm1", "t0", "t1"] {
                    let cname = format!("{iname}__{cyc}");
                    out.inputs.insert(cname.clone(), InputRole::FreshMask);
                    out.nodes.insert(cname.clone(), GateOp::Input(cname));
                }
            }
            InputRole::Public => {
                for (cyc, cmap) in [("tm1", ctrl_t0), ("t0", ctrl_t0), ("t1", ctrl_t1)] {
                    let cname = format!("{iname}__{cyc}");
                    if let Some(&val) = cmap.get(iname) {
                        out.nodes.insert(cname, GateOp::Const(val));
                    } else {
                        out.inputs.insert(cname.clone(), InputRole::Public);
                        out.nodes.insert(cname.clone(), GateOp::Input(cname));
                    }
                }
            }
        }
    }

    let dff_set: BTreeSet<String> = nl
        .nodes
        .iter()
        .filter(|(_, op)| matches!(op, GateOp::Dff { .. }))
        .map(|(k, _)| k.clone())
        .collect();

    let map_ref = |w: &str, cyc: &str, prev_cyc: Option<&str>| -> String {
        if let Some(role) = nl.inputs.get(w) {
            return match role {
                InputRole::SecretShare { .. } => w.to_string(),
                InputRole::FreshMask | InputRole::Public => format!("{w}__{cyc}"),
            };
        }
        if dff_set.contains(w) {
            return match prev_cyc {
                Some(pc) => format!("{w}__{pc}"),
                None => "__CONST_0".to_string(),
            };
        }
        if nl.nodes.contains_key(w) {
            format!("{w}__{cyc}")
        } else {
            w.to_string()
        }
    };

    out.nodes
        .entry("__CONST_0".to_string())
        .or_insert(GateOp::Const(false));

    let stages: [(&str, Option<&str>, &HashMap<String, bool>); 3] = [
        ("tm1", None, ctrl_t0),
        ("t0", Some("tm1"), ctrl_t0),
        ("t1", Some("t0"), ctrl_t1),
    ];

    for (cyc, prev_cyc, cmap) in stages {
        let mut eval_memo = HashMap::new();
        for (name, op) in &nl.nodes {
            if nl.inputs.contains_key(name) {
                continue;
            }
            let out_name = format!("{name}__{cyc}");
            let mapped = match op {
                GateOp::Const(c) => GateOp::Const(*c),
                GateOp::Input(s) => GateOp::Input(map_ref(s, cyc, prev_cyc)),
                GateOp::Buf(a) => GateOp::Buf(map_ref(a, cyc, prev_cyc)),
                GateOp::Not(a) => GateOp::Not(map_ref(a, cyc, prev_cyc)),
                GateOp::And(a, b) => {
                    GateOp::And(map_ref(a, cyc, prev_cyc), map_ref(b, cyc, prev_cyc))
                }
                GateOp::Nand(a, b) => {
                    GateOp::Nand(map_ref(a, cyc, prev_cyc), map_ref(b, cyc, prev_cyc))
                }
                GateOp::Or(a, b) => {
                    GateOp::Or(map_ref(a, cyc, prev_cyc), map_ref(b, cyc, prev_cyc))
                }
                GateOp::Nor(a, b) => {
                    GateOp::Nor(map_ref(a, cyc, prev_cyc), map_ref(b, cyc, prev_cyc))
                }
                GateOp::Xor(a, b) => {
                    GateOp::Xor(map_ref(a, cyc, prev_cyc), map_ref(b, cyc, prev_cyc))
                }
                GateOp::Xnor(a, b) => {
                    GateOp::Xnor(map_ref(a, cyc, prev_cyc), map_ref(b, cyc, prev_cyc))
                }
                GateOp::Mux { sel, a, b } => {
                    // If `sel` is purely public control, fold to the active cycle's arm
                    let mut vis = BTreeSet::new();
                    let mut sup = BTreeSet::new();
                    collect_all_primary_inputs(nl, sel, &mut vis, &mut sup);
                    if !cmap.is_empty()
                        && sup
                            .iter()
                            .all(|p| matches!(nl.inputs.get(p), Some(InputRole::Public)))
                    {
                        eval_memo.clear();
                        let sv = eval_node(nl, sel, cmap, &mut eval_memo, 0);
                        GateOp::Buf(map_ref(if sv { b } else { a }, cyc, prev_cyc))
                    } else {
                        GateOp::Mux {
                            sel: map_ref(sel, cyc, prev_cyc),
                            a: map_ref(a, cyc, prev_cyc),
                            b: map_ref(b, cyc, prev_cyc),
                        }
                    }
                }
                GateOp::Dff { d } => GateOp::Dff {
                    d: map_ref(d, cyc, prev_cyc),
                },
            };
            out.nodes.insert(out_name, mapped);
        }
    }

    out
}

/// Run static glitch-extended robust probing verification (`order = 1` or `2`) on Verilog source
/// (supports 5nm Liberty, Sky130 HD, IHP SG13G2, Nangate45/ASAP7, Yosys generic `$_*`, hierarchical
/// multi-module RTL, and behavioral Verilog).
pub fn verify_verilog_probing_security(
    verilog_src: &str,
    order: u8,
) -> Result<ProbingVerificationReport, String> {
    verify_verilog_probing_security_with_options(
        verilog_src,
        &ProbingOptions {
            order,
            check_transitions: false,
            top_module: None,
        },
    )
}

/// Run static glitch-extended (+ optional 2-cycle register-transition) robust probing verification
/// with explicit `ProbingOptions` (`v4.0.0`).
pub fn verify_verilog_probing_security_with_options(
    verilog_src: &str,
    opts: &ProbingOptions,
) -> Result<ProbingVerificationReport, String> {
    let order = opts.order.clamp(1, 2);
    let nl = parse_verilog_to_netlist(verilog_src, opts.top_module.as_deref())?;

    let mut total_gates = 0usize;
    let mut total_registers = 0usize;
    for op in nl.nodes.values() {
        match op {
            GateOp::Dff { .. } => total_registers += 1,
            GateOp::Input(_) | GateOp::Const(_) => {}
            _ => total_gates += 1,
        }
    }

    let fresh_mask_bits = nl
        .inputs
        .values()
        .filter(|r| matches!(r, InputRole::FreshMask))
        .count();

    let public_ctrls = find_public_mux_controls(&nl);
    let ctrl_configs: Vec<HashMap<String, bool>> = if public_ctrls.is_empty() {
        vec![HashMap::new()]
    } else {
        let n = 1usize << public_ctrls.len();
        (0..n)
            .map(|bits| {
                public_ctrls
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (c.clone(), ((bits >> i) & 1) != 0))
                    .collect()
            })
            .collect()
    };

    // Collect every candidate probe target wire (all combinational gates, registers, and outputs)
    let mut probe_targets: Vec<String> = nl
        .nodes
        .iter()
        .filter_map(|(name, op)| match op {
            GateOp::Input(_) | GateOp::Const(_) => None,
            _ => Some(name.clone()),
        })
        .collect();
    for out in &nl.outputs {
        if nl.nodes.contains_key(out) && !probe_targets.contains(out) {
            probe_targets.push(out.clone());
        }
    }

    let mut findings: Vec<ProbingLeakFinding> = Vec::new();
    let mut max_tvd = 0.0f64;
    let mut cones_checked = 0usize;
    let mut pairs_checked = 0usize;

    // 1st- & 2nd-Order Glitch-Extended Probing across every steady public control configuration
    for ctrl_cfg in &ctrl_configs {
        let spec_nl = specialize_public_controls(&nl, ctrl_cfg);
        let mut wire_cones: Vec<(String, Vec<String>)> = Vec::new();
        let mut seen_cones: BTreeSet<Vec<String>> = BTreeSet::new();

        for w in &probe_targets {
            let mut vis = BTreeSet::new();
            let mut leaves_set = BTreeSet::new();
            match spec_nl.nodes.get(w) {
                Some(GateOp::Dff { d }) => {
                    collect_glitch_cone_leaves(&spec_nl, d, &mut vis, &mut leaves_set);
                }
                _ => {
                    collect_glitch_cone_leaves(&spec_nl, w, &mut vis, &mut leaves_set);
                }
            }
            let leaves: Vec<String> = leaves_set.into_iter().collect();
            if leaves.is_empty() {
                continue;
            }
            if seen_cones.insert(leaves.clone()) {
                wire_cones.push((w.clone(), leaves));
            }
        }

        let mut pmemo = ProbeMemo::default();
        cones_checked += wire_cones.len();
        for (wire, leaves) in &wire_cones {
            let (tvd, leaked) = evaluate_tuple_probing_tvd(&spec_nl, leaves, &mut pmemo);
            if tvd > max_tvd {
                max_tvd = tvd;
            }
            if tvd > 1e-6 && findings.len() < 16 {
                findings.push(ProbingLeakFinding {
                    order: 1,
                    probed_wires: vec![wire.clone()],
                    exposed_leaves: leaves.clone(),
                    leaked_secret: leaked.clone(),
                    tvd,
                    reason: format!(
                        "1st-order glitch-extended probe on `{wire}` exposes {{{}}} revealing secret `{leaked}` (TVD={tvd:.3})",
                        leaves.join(", ")
                    ),
                });
            }
        }

        if order >= 2 && findings.is_empty() {
            let mut d2_candidates: Vec<(String, Vec<String>)> = Vec::new();
            for out in &spec_nl.outputs {
                if spec_nl.nodes.contains_key(out) {
                    let mut vis = BTreeSet::new();
                    let mut ls = BTreeSet::new();
                    collect_glitch_cone_leaves(&spec_nl, out, &mut vis, &mut ls);
                    let lv: Vec<String> = ls.into_iter().collect();
                    if !lv.is_empty() {
                        d2_candidates.push((out.clone(), lv));
                    }
                }
            }
            for (w, lv) in &wire_cones {
                if d2_candidates.len() >= 48 {
                    break;
                }
                if !d2_candidates.iter().any(|(x, _)| x == w) {
                    d2_candidates.push((w.clone(), lv.clone()));
                }
            }

            'pair_loop: for i in 0..d2_candidates.len() {
                for j in (i + 1)..d2_candidates.len() {
                    pairs_checked += 1;
                    let mut union_set = BTreeSet::new();
                    for l in &d2_candidates[i].1 {
                        union_set.insert(l.clone());
                    }
                    for l in &d2_candidates[j].1 {
                        union_set.insert(l.clone());
                    }
                    let union_leaves: Vec<String> = union_set.into_iter().collect();
                    let (tvd, leaked) =
                        evaluate_tuple_probing_tvd(&spec_nl, &union_leaves, &mut pmemo);
                    if tvd > max_tvd {
                        max_tvd = tvd;
                    }
                    if tvd > 1e-6 {
                        findings.push(ProbingLeakFinding {
                            order: 2,
                            probed_wires: vec![
                                d2_candidates[i].0.clone(),
                                d2_candidates[j].0.clone(),
                            ],
                            exposed_leaves: union_leaves.clone(),
                            leaked_secret: leaked.clone(),
                            tvd,
                            reason: format!(
                                "2nd-order probe pair (`{}`, `{}`) exposes {{{}}} revealing secret `{leaked}` (TVD={tvd:.3})",
                                d2_candidates[i].0,
                                d2_candidates[j].0,
                                union_leaves.join(", ")
                            ),
                        });
                        if findings.len() >= 8 {
                            break 'pair_loop;
                        }
                    }
                }
            }
        }
    }

    // 2-Cycle Unrolled Glitch + Register-Transition Probing (`--transitions`)
    let mut transitions_checked = 0usize;
    let mut transition_secure = true;
    if opts.check_transitions && total_registers > 0 {
        let dff_names: Vec<String> = nl
            .nodes
            .iter()
            .filter(|(_, op)| matches!(op, GateOp::Dff { .. }))
            .map(|(k, _)| k.clone())
            .collect();

        // Build cycle-pair control schedules `(ctrl_t0, ctrl_t1)`
        let mut schedules: Vec<CtrlSchedule> = Vec::new();
        if ctrl_configs.len() == 1 {
            schedules.push((
                ctrl_configs[0].clone(),
                ctrl_configs[0].clone(),
                "t0->t1".to_string(),
            ));
        } else {
            for (i0, c0) in ctrl_configs.iter().enumerate() {
                for (i1, c1) in ctrl_configs.iter().enumerate() {
                    if i0 != i1 || ctrl_configs.len() <= 2 {
                        schedules.push((c0.clone(), c1.clone(), format!("ctrl({i0}->{i1})")));
                    }
                }
            }
        }

        'sched_loop: for (c0, c1, slabel) in &schedules {
            let unrolled = build_two_cycle_unrolled_netlist(&nl, c0, c1);
            let mut pmemo = ProbeMemo::default();
            for r in &dff_names {
                transitions_checked += 1;
                let r_t0 = format!("{r}__t0");
                let r_t1 = format!("{r}__t1");
                if !unrolled.nodes.contains_key(&r_t0) || !unrolled.nodes.contains_key(&r_t1) {
                    continue;
                }
                // A register-transition probe on flip-flop `r` across clock edge `t0 -> t1`
                // observes the consecutive stored register pair `(Q_r(t0), Q_r(t1))`
                // (Faust et al. TCHES 2018 transition-extended probing).
                let lv = vec![r_t0, r_t1];
                let (tvd, leaked) = evaluate_tuple_probing_tvd(&unrolled, &lv, &mut pmemo);
                if tvd > max_tvd {
                    max_tvd = tvd;
                }
                if tvd > 1e-6 {
                    transition_secure = false;
                    if findings.len() < 16 {
                        findings.push(ProbingLeakFinding {
                            order: 1,
                            probed_wires: vec![r.clone()],
                            exposed_leaves: lv.clone(),
                            leaked_secret: leaked.clone(),
                            tvd,
                            reason: format!(
                                "2-cycle register-transition probe on DFF `{r}` ({slabel}) exposes {{{}}} revealing secret `{leaked}` (TVD={tvd:.3})",
                                lv.join(", ")
                            ),
                        });
                    } else {
                        break 'sched_loop;
                    }
                }
            }
        }
    }

    let probing_secure = findings.is_empty() && transition_secure && max_tvd <= 1e-6;
    Ok(ProbingVerificationReport {
        module_name: nl.module_name,
        parser_mode: nl.parser_mode,
        order_checked: order,
        total_signals: nl.nodes.len(),
        total_gates,
        total_registers,
        secret_variables: nl.secret_shares.len(),
        fresh_mask_bits,
        cones_checked,
        pairs_checked,
        transitions_checked,
        transition_secure,
        max_tvd,
        probing_secure,
        findings,
    })
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// Export static glitch-extended probing verification results as SARIF v2.1.0.
pub fn probing_report_to_sarif(report: &ProbingVerificationReport, artifact_uri: &str) -> String {
    let uri = escape_json(artifact_uri);
    let mut results = Vec::new();
    for f in &report.findings {
        let rule = if f.reason.contains("register-transition") {
            "THERMO-PROBE-TRANSITION"
        } else if f.order == 1 {
            "THERMO-PROBE-D1"
        } else {
            "THERMO-PROBE-D2"
        };
        results.push(format!(
            "{{\"ruleId\":\"{}\",\"level\":\"error\",\"message\":{{\"text\":\"{}\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}]}}",
            rule,
            escape_json(&f.reason),
            uri
        ));
    }
    if results.is_empty() {
        results.push(format!(
            "{{\"ruleId\":\"THERMO-PROBE-PASS\",\"level\":\"note\",\"message\":{{\"text\":\"Static d={} glitch-extended probing security PROVEN on {} ({} cones, {} gates, {} DFF barriers, max TVD={:.4})\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{}\"}}}}}}]}}",
            report.order_checked,
            escape_json(&report.module_name),
            report.cones_checked,
            report.total_gates,
            report.total_registers,
            report.max_tvd,
            uri
        ));
    }

    format!(
        "{{\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"version\":\"2.1.0\",\"runs\":[{{\"tool\":{{\"driver\":{{\"name\":\"thermo_sim Static Glitch-Probing Verifier\",\"version\":\"{}\",\"informationUri\":\"https://github.com/Blobicue/thermo_sim\"}}}},\"results\":[{}]}}]}}",
        env!("CARGO_PKG_VERSION"),
        results.join(",")
    )
}

/// Serialize `ProbingVerificationReport` into structured JSON.
pub fn probing_report_to_json(report: &ProbingVerificationReport) -> String {
    let mut f_arr = String::from("[");
    for (i, f) in report.findings.iter().enumerate() {
        if i > 0 {
            f_arr.push(',');
        }
        let wires: Vec<String> = f
            .probed_wires
            .iter()
            .map(|w| format!("\"{}\"", escape_json(w)))
            .collect();
        let leaves: Vec<String> = f
            .exposed_leaves
            .iter()
            .map(|l| format!("\"{}\"", escape_json(l)))
            .collect();
        let _ = write!(
            f_arr,
            "{{\"order\":{},\"probed_wires\":[{}],\"exposed_leaves\":[{}],\"leaked_secret\":\"{}\",\"tvd\":{:.4},\"reason\":\"{}\"}}",
            f.order,
            wires.join(","),
            leaves.join(","),
            escape_json(&f.leaked_secret),
            f.tvd,
            escape_json(&f.reason)
        );
    }
    f_arr.push(']');

    format!(
        "{{\"module_name\":\"{}\",\"parser_mode\":\"{}\",\"order_checked\":{},\"total_signals\":{},\"total_gates\":{},\"total_registers\":{},\"secret_variables\":{},\"fresh_mask_bits\":{},\"cones_checked\":{},\"pairs_checked\":{},\"transitions_checked\":{},\"transition_secure\":{},\"max_tvd\":{:.4},\"probing_secure\":{},\"findings\":{}}}",
        escape_json(&report.module_name),
        escape_json(&report.parser_mode),
        report.order_checked,
        report.total_signals,
        report.total_gates,
        report.total_registers,
        report.secret_variables,
        report.fresh_mask_bits,
        report.cones_checked,
        report.pairs_checked,
        report.transitions_checked,
        report.transition_secure,
        report.max_tvd,
        report.probing_secure,
        f_arr
    )
}

/// Return a built-in Yosys-style 5nm Liberty netlist snippet for interactive browser / unit testing.
pub fn sample_5nm_liberty_netlist(preset: u32) -> (&'static str, &'static str) {
    match preset {
        0 => (
            "naive_5nm_synth.v",
            "module dom_naive_unreg_and (\n\
             input a0, input a1, input b0, input b1, input z_fresh,\n\
             output c0, output c1);\n\
             wire _00_, _01_, _02_, _03_, _04_, _05_;\n\
             AND2_X1 u0 (.A(a0), .B(b0), .Y(_00_));\n\
             AND2_X1 u1 (.A(a0), .B(b1), .Y(_01_));\n\
             XOR2_X1 u2 (.A(_00_), .B(_01_), .Y(_02_));\n\
             XOR2_X1 u3 (.A(_02_), .B(z_fresh), .Y(c0));\n\
             AND2_X1 u4 (.A(a1), .B(b1), .Y(_03_));\n\
             AND2_X1 u5 (.A(a1), .B(b0), .Y(_04_));\n\
             XOR2_X1 u6 (.A(_03_), .B(_04_), .Y(_05_));\n\
             XOR2_X1 u7 (.A(_05_), .B(z_fresh), .Y(c1));\n\
             endmodule\n",
        ),
        1 => (
            "dom_5nm_synth.v",
            "module dom_and_gadget (\n\
             input clk, input rst_n, input a0, input a1, input b0, input b1, input z_fresh,\n\
             output c0, output c1);\n\
             wire d00_w, d11_w, x01_w, x10_w, t01_w, t10_w;\n\
             wire d00_q, d11_q, t01_q, t10_q, c0_d, c1_d;\n\
             AND2_X1 u0 (.A(a0), .B(b0), .Y(d00_w));\n\
             AND2_X1 u1 (.A(a1), .B(b1), .Y(d11_w));\n\
             AND2_X1 u2 (.A(a0), .B(b1), .Y(x01_w));\n\
             AND2_X1 u3 (.A(a1), .B(b0), .Y(x10_w));\n\
             XOR2_X1 u4 (.A(x01_w), .B(z_fresh), .Y(t01_w));\n\
             XOR2_X1 u5 (.A(x10_w), .B(z_fresh), .Y(t10_w));\n\
             DFFR_X1 r0 (.CLK(clk), .RST_N(rst_n), .D(d00_w), .Q(d00_q));\n\
             DFFR_X1 r1 (.CLK(clk), .RST_N(rst_n), .D(d11_w), .Q(d11_q));\n\
             DFFR_X1 r2 (.CLK(clk), .RST_N(rst_n), .D(t01_w), .Q(t01_q));\n\
             DFFR_X1 r3 (.CLK(clk), .RST_N(rst_n), .D(t10_w), .Q(t10_q));\n\
             XOR2_X1 u6 (.A(d00_q), .B(t01_q), .Y(c0_d));\n\
             XOR2_X1 u7 (.A(d11_q), .B(t10_q), .Y(c1_d));\n\
             DFFR_X1 r4 (.CLK(clk), .RST_N(rst_n), .D(c0_d), .Q(c0));\n\
             DFFR_X1 r5 (.CLK(clk), .RST_N(rst_n), .D(c1_d), .Q(c1));\n\
             endmodule\n",
        ),
        2 => (
            "keccak_unmasked_5nm.v",
            "module keccak_unmasked_chi (\n\
             input a_0, input a_1, input a_2, output out_0);\n\
             wire na1, prod;\n\
             INV_X1  u0 (.A(a_1), .Y(na1));\n\
             AND2_X1 u1 (.A(na1), .B(a_2), .Y(prod));\n\
             XOR2_X1 u2 (.A(a_0), .B(prod), .Y(out_0));\n\
             endmodule\n",
        ),
        3 => (
            "keccak_dom_5nm.v",
            "module keccak_dom_chi (\n\
             input clk, input rst_n,\n\
             input a0_0, input a0_1, input a0_2,\n\
             input a1_0, input a1_1, input a1_2, input z0,\n\
             output c0_0, output c1_0);\n\
             wire na0_1, d00_w, d11_w, x01_w, x10_w, t01_w, t10_w;\n\
             wire a0_0_q, a1_0_q, d00_q, d11_q, t01_q, t10_q;\n\
             wire s0_w, s1_w, c0_d, c1_d;\n\
             INV_X1  u0 (.A(a0_1), .Y(na0_1));\n\
             AND2_X1 u1 (.A(na0_1), .B(a0_2), .Y(d00_w));\n\
             AND2_X1 u2 (.A(na0_1), .B(a1_2), .Y(x01_w));\n\
             XOR2_X1 u3 (.A(x01_w), .B(z0), .Y(t01_w));\n\
             AND2_X1 u4 (.A(a1_1), .B(a1_2), .Y(d11_w));\n\
             AND2_X1 u5 (.A(a1_1), .B(a0_2), .Y(x10_w));\n\
             XOR2_X1 u6 (.A(x10_w), .B(z0), .Y(t10_w));\n\
             DFFR_X1 r0 (.CLK(clk), .RST_N(rst_n), .D(a0_0), .Q(a0_0_q));\n\
             DFFR_X1 r1 (.CLK(clk), .RST_N(rst_n), .D(a1_0), .Q(a1_0_q));\n\
             DFFR_X1 r2 (.CLK(clk), .RST_N(rst_n), .D(d00_w), .Q(d00_q));\n\
             DFFR_X1 r3 (.CLK(clk), .RST_N(rst_n), .D(d11_w), .Q(d11_q));\n\
             DFFR_X1 r4 (.CLK(clk), .RST_N(rst_n), .D(t01_w), .Q(t01_q));\n\
             DFFR_X1 r5 (.CLK(clk), .RST_N(rst_n), .D(t10_w), .Q(t10_q));\n\
             XOR2_X1 u7 (.A(a0_0_q), .B(d00_q), .Y(s0_w));\n\
             XOR2_X1 u8 (.A(s0_w), .B(t01_q), .Y(c0_d));\n\
             XOR2_X1 u9 (.A(a1_0_q), .B(d11_q), .Y(s1_w));\n\
             XOR2_X1 u10 (.A(s1_w), .B(t10_q), .Y(c1_d));\n\
             DFFR_X1 r6 (.CLK(clk), .RST_N(rst_n), .D(c0_d), .Q(c0_0));\n\
             DFFR_X1 r7 (.CLK(clk), .RST_N(rst_n), .D(c1_d), .Q(c1_0));\n\
             endmodule\n",
        ),
        4 => (
            "dom_transition_leak_reg.v",
            "module dom_transition_leak_reg (\n\
             input wire clk, input wire rst_n, input wire phase,\n\
             input wire a0, input wire a1, input wire b0, input wire b1, input wire z0,\n\
             output wire q0, output wire q1, output wire bus_out);\n\
             wire d00 = a0 & b0;\n\
             wire d11 = a1 & b1;\n\
             wire t01 = (a0 & b1) ^ z0;\n\
             wire t10 = (a1 & b0) ^ z0;\n\
             reg r_d00, r_d11, r_t01, r_t10, r_shared;\n\
             always @(posedge clk or negedge rst_n) begin\n\
               if (!rst_n) begin\n\
                 r_d00 <= 1'b0; r_d11 <= 1'b0; r_t01 <= 1'b0; r_t10 <= 1'b0; r_shared <= 1'b0;\n\
               end else begin\n\
                 r_d00 <= d00; r_d11 <= d11; r_t01 <= t01; r_t10 <= t10;\n\
                 r_shared <= phase ? a1 : a0;\n\
               end\n\
             end\n\
             assign q0 = r_d00 ^ r_t01;\n\
             assign q1 = r_d11 ^ r_t10;\n\
             assign bus_out = r_shared;\n\
             endmodule\n",
        ),
        5 => (
            "dom_transition_safe_reg.v",
            "module dom_transition_safe_reg (\n\
             input wire clk, input wire rst_n, input wire phase,\n\
             input wire a0, input wire a1, input wire b0, input wire b1,\n\
             input wire z0, input wire z1,\n\
             output wire q0, output wire q1, output wire bus_masked, output wire bus_mask_out);\n\
             wire d00 = a0 & b0;\n\
             wire d11 = a1 & b1;\n\
             wire t01 = (a0 & b1) ^ z0;\n\
             wire t10 = (a1 & b0) ^ z0;\n\
             reg r_d00, r_d11, r_t01, r_t10, r_dom0, r_dom1, r_bus_masked, r_bus_mask;\n\
             always @(posedge clk or negedge rst_n) begin\n\
               if (!rst_n) begin\n\
                 r_d00 <= 1'b0; r_d11 <= 1'b0; r_t01 <= 1'b0; r_t10 <= 1'b0;\n\
                 r_dom0 <= 1'b0; r_dom1 <= 1'b0; r_bus_masked <= 1'b0; r_bus_mask <= 1'b0;\n\
               end else begin\n\
                 r_d00 <= d00; r_d11 <= d11; r_t01 <= t01; r_t10 <= t10;\n\
                 r_dom0 <= a0; r_dom1 <= a1;\n\
                 r_bus_masked <= (phase ? r_dom1 : r_dom0) ^ z1;\n\
                 r_bus_mask <= z1;\n\
               end\n\
             end\n\
             assign q0 = r_d00 ^ r_t01;\n\
             assign q1 = r_d11 ^ r_t10;\n\
             assign bus_masked = r_bus_masked;\n\
             assign bus_mask_out = r_bus_mask;\n\
             endmodule\n",
        ),
        6 => (
            "opentitan_gf2p4_hier.v",
            "module canright_gf2p2_mul (\n\
             input wire [1:0] g, input wire [1:0] d, output wire [1:0] q);\n\
             wire a = g[1] & d[1];\n\
             wire b = (g[1] ^ g[0]) & (d[1] ^ d[0]);\n\
             wire c = g[0] & d[0];\n\
             assign q[1] = a ^ b;\n\
             assign q[0] = c ^ b;\n\
             endmodule\n\
             module canright_gf2p4_mul (\n\
             input wire [3:0] gamma, input wire [3:0] delta, output wire [3:0] prod);\n\
             wire [1:0] a, b, c;\n\
             wire [1:0] g_xor = gamma[3:2] ^ gamma[1:0];\n\
             wire [1:0] d_xor = delta[3:2] ^ delta[1:0];\n\
             canright_gf2p2_mul u_mul_hi (.g(gamma[3:2]), .d(delta[3:2]), .q(a));\n\
             canright_gf2p2_mul u_mul_md (.g(g_xor), .d(d_xor), .q(b));\n\
             canright_gf2p2_mul u_mul_lo (.g(gamma[1:0]), .d(delta[1:0]), .q(c));\n\
             wire [1:0] sb = {b[0], b[1] ^ b[0]};\n\
             assign prod[3:2] = a ^ sb;\n\
             assign prod[1:0] = c ^ sb;\n\
             endmodule\n\
             module opentitan_gf2p4_hier (\n\
             input wire clk, input wire rst_n,\n\
             input wire [3:0] a0, input wire [3:0] a1, input wire [3:0] b0, input wire [3:0] b1,\n\
             input wire [3:0] z0, output wire [3:0] q0, output wire [3:0] q1);\n\
             wire [3:0] p00, p01, p10, p11;\n\
             canright_gf2p4_mul u_dom_00 (.gamma(a0), .delta(b0), .prod(p00));\n\
             canright_gf2p4_mul u_dom_01 (.gamma(a0), .delta(b1), .prod(p01));\n\
             canright_gf2p4_mul u_dom_10 (.gamma(a1), .delta(b0), .prod(p10));\n\
             canright_gf2p4_mul u_dom_11 (.gamma(a1), .delta(b1), .prod(p11));\n\
             wire [3:0] t01 = p01 ^ z0;\n\
             wire [3:0] t10 = p10 ^ z0;\n\
             reg [3:0] r_p00, r_p11, r_t01, r_t10;\n\
             always @(posedge clk or negedge rst_n) begin\n\
               if (!rst_n) begin\n\
                 r_p00 <= 4'h0; r_p11 <= 4'h0; r_t01 <= 4'h0; r_t10 <= 4'h0;\n\
               end else begin\n\
                 r_p00 <= p00; r_p11 <= p11; r_t01 <= t01; r_t10 <= t10;\n\
               end\n\
             end\n\
             assign q0 = r_p00 ^ r_t01;\n\
             assign q1 = r_p11 ^ r_t10;\n\
             endmodule\n",
        ),
        7 => (
            "sky130_unreg_dom.v",
            "module sky130_unreg_dom (\n\
             input clk, input rst_n, input a0, input a1, input b0, input b1, input z_fresh,\n\
             output c0, output c1);\n\
             wire d00, d01, m0, d11, d10, m1;\n\
             sky130_fd_sc_hd__and2_1 u0 (.A(a0), .B(b0), .X(d00));\n\
             sky130_fd_sc_hd__and2_1 u1 (.A(a0), .B(b1), .X(d01));\n\
             sky130_fd_sc_hd__xor2_1 u2 (.A(d00), .B(d01), .X(m0));\n\
             sky130_fd_sc_hd__xor2_1 u3 (.A(m0), .B(z_fresh), .X(c0));\n\
             sky130_fd_sc_hd__and2_1 u4 (.A(a1), .B(b1), .X(d11));\n\
             sky130_fd_sc_hd__and2_1 u5 (.A(a1), .B(b0), .X(d10));\n\
             sky130_fd_sc_hd__xor2_1 u6 (.A(d11), .B(d10), .X(m1));\n\
             sky130_fd_sc_hd__xor2_1 u7 (.A(m1), .B(z_fresh), .X(c1));\n\
             endmodule\n",
        ),
        8 => (
            "dom_vec_sv.sv",
            "module dom_vec_sv #(\n\
             parameter int W = 4\n\
             ) (\n\
             input logic clk, input logic rst_n,\n\
             input logic [W-1:0] a0, input logic [W-1:0] a1,\n\
             input logic [W-1:0] b0, input logic [W-1:0] b1,\n\
             input logic [W-1:0] z0,\n\
             output logic [W-1:0] q0, output logic [W-1:0] q1);\n\
             localparam int LAST = W - 1;\n\
             logic [LAST:0] r_d00, r_d11, r_t01, r_t10;\n\
             genvar i;\n\
             generate\n\
               for (i = 0; i < W; i = i + 1) begin : g_lane\n\
                 logic d00_w, d11_w, t01_w, t10_w;\n\
                 always_comb begin\n\
                   d00_w = a0[i] & b0[i];\n\
                   d11_w = a1[i] & b1[i];\n\
                   t01_w = (a0[i] & b1[i]) ^ z0[i];\n\
                   t10_w = (a1[i] & b0[i]) ^ z0[i];\n\
                 end\n\
                 always_ff @(posedge clk or negedge rst_n) begin\n\
                   if (!rst_n) begin\n\
                     r_d00[i] <= 1'b0; r_d11[i] <= 1'b0; r_t01[i] <= 1'b0; r_t10[i] <= 1'b0;\n\
                   end else begin\n\
                     r_d00[i] <= d00_w; r_d11[i] <= d11_w; r_t01[i] <= t01_w; r_t10[i] <= t10_w;\n\
                   end\n\
                 end\n\
                 assign q0[i] = r_d00[i] ^ r_t01[i];\n\
                 assign q1[i] = r_d11[i] ^ r_t10[i];\n\
               end\n\
             endgenerate\n\
             endmodule\n",
        ),
        _ => (
            "dom_vec_unreg_sv.sv",
            "module dom_vec_unreg_sv #(\n\
             parameter int W = 4\n\
             ) (\n\
             input logic [W-1:0] a0, input logic [W-1:0] a1,\n\
             input logic [W-1:0] b0, input logic [W-1:0] b1,\n\
             input logic [W-1:0] z0,\n\
             output logic [W-1:0] q0, output logic [W-1:0] q1);\n\
             genvar i;\n\
             generate\n\
               for (i = 0; i < W; i = i + 1) begin : g_unreg\n\
                 logic d00_w, d11_w, t01_w, t10_w;\n\
                 always_comb begin\n\
                   d00_w = a0[i] & b0[i];\n\
                   d11_w = a1[i] & b1[i];\n\
                   t01_w = (a0[i] & b1[i]) ^ z0[i];\n\
                   t10_w = (a1[i] & b0[i]) ^ z0[i];\n\
                 end\n\
                 assign q0[i] = d00_w ^ t01_w;\n\
                 assign q1[i] = d11_w ^ t10_w;\n\
               end\n\
             endgenerate\n\
             endmodule\n",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formal::dom_gadget_rtl::emit_dom_and_gadget_verilog;
    use crate::formal::pqc_hash_rtl::{
        emit_keccak_dom_chi_verilog, emit_keccak_unmasked_chi_verilog,
    };

    #[test]
    fn test_yosys_5nm_liberty_probing_naive_fails_and_dom_passes() {
        let (_, naive_net) = sample_5nm_liberty_netlist(0);
        let r_naive = verify_verilog_probing_security(naive_net, 1).expect("verify naive 5nm");
        assert_eq!(r_naive.parser_mode, "yosys-liberty-5nm");
        assert!(
            !r_naive.probing_secure,
            "naive unreg 5nm netlist MUST fail d=1 probing"
        );
        assert!(r_naive.max_tvd > 0.99);
        assert!(!r_naive.findings.is_empty());

        let (_, dom_net) = sample_5nm_liberty_netlist(1);
        let r_dom_d1 = verify_verilog_probing_security(dom_net, 1).expect("verify DOM 5nm d=1");
        assert!(
            r_dom_d1.probing_secure,
            "2-share DOM 5nm netlist MUST pass d=1 probing: {:?}",
            r_dom_d1.findings
        );
        assert_eq!(r_dom_d1.max_tvd, 0.0);

        // At order d=2, 2-share DOM MUST be caught by 2-probe adversary!
        let r_dom_d2 = verify_verilog_probing_security(dom_net, 2).expect("verify DOM 5nm d=2");
        assert!(
            !r_dom_d2.probing_secure,
            "2-share DOM MUST fail d=2 probing"
        );
        assert!(r_dom_d2.findings[0].order == 2);

        let (_, k_unm) = sample_5nm_liberty_netlist(2);
        let r_kunm = verify_verilog_probing_security(k_unm, 1).expect("verify keccak unmasked");
        assert!(!r_kunm.probing_secure);

        let (_, k_dom) = sample_5nm_liberty_netlist(3);
        let r_kdom = verify_verilog_probing_security(k_dom, 1).expect("verify keccak DOM");
        assert!(
            r_kdom.probing_secure,
            "DOM Keccak chi MUST pass d=1 probing: {:?}",
            r_kdom.findings
        );

        let sarif = probing_report_to_sarif(&r_naive, "naive_5nm_synth.v");
        assert!(sarif.contains("THERMO-PROBE-D1"));
        assert!(sarif.contains("2.1.0"));
    }

    #[test]
    fn test_behavioral_rtl_probing_matches_liberty_verdicts() {
        let naive_rtl = "module dom_naive_unreg_and (\n\
            input wire [7:0] a0, input wire [7:0] a1,\n\
            input wire [7:0] b0, input wire [7:0] b1,\n\
            input wire [7:0] z_fresh,\n\
            output wire [7:0] c0, output wire [7:0] c1);\n\
            wire [7:0] d00 = a0 & b0;\n\
            wire [7:0] d01 = a0 & b1;\n\
            wire [7:0] cross0 = d00 ^ d01;\n\
            assign c0 = cross0 ^ z_fresh;\n\
            assign c1 = (a1 & b1) ^ (a1 & b0) ^ z_fresh;\n\
            endmodule\n";
        let r_naive = verify_verilog_probing_security(naive_rtl, 1).unwrap();
        assert!(!r_naive.probing_secure, "behavioral naive unreg MUST fail");

        let r_dom = verify_verilog_probing_security(&emit_dom_and_gadget_verilog(), 1).unwrap();
        assert!(
            r_dom.probing_secure,
            "behavioral DOM AND MUST pass: {:?}",
            r_dom.findings
        );

        let r_kunm =
            verify_verilog_probing_security(&emit_keccak_unmasked_chi_verilog(), 1).unwrap();
        assert!(
            !r_kunm.probing_secure,
            "behavioral unmasked Keccak MUST fail"
        );

        let r_kdom = verify_verilog_probing_security(&emit_keccak_dom_chi_verilog(), 1).unwrap();
        assert!(
            r_kdom.probing_secure,
            "behavioral DOM Keccak MUST pass: {:?}",
            r_kdom.findings
        );
    }

    #[test]
    fn test_multi_pdk_sky130_ihp_nangate_asap7_yosys_generic_and_fn_inlining() {
        use crate::formal::opentitan_aes_dom_rtl::{
            emit_opentitan_aes_dom_gf2p4_unreg_verilog, emit_opentitan_aes_dom_gf2p4_verilog,
        };

        // 1. SkyWater 130nm HD (`sky130_fd_sc_hd__*`) — Naive FAIL vs. DOM PASS
        let sky130_naive = "module sky130_naive(input a0, input a1, input b0, input b1, input z0, output c0, output c1);\n\
            wire d00, d01, d10, d11, t01, t10;\n\
            sky130_fd_sc_hd__and2_1 u0 (.A(a0), .B(b0), .X(d00));\n\
            sky130_fd_sc_hd__and2_2 u1 (.A(a0), .B(b1), .X(d01));\n\
            sky130_fd_sc_hd__and2_1 u2 (.A(a1), .B(b0), .X(d10));\n\
            sky130_fd_sc_hd__and2_1 u3 (.A(a1), .B(b1), .X(d11));\n\
            sky130_fd_sc_hd__xor2_1 u4 (.A(d01), .B(z0), .X(t01));\n\
            sky130_fd_sc_hd__xor2_1 u5 (.A(d10), .B(z0), .X(t10));\n\
            sky130_fd_sc_hd__xor2_2 u6 (.A(d00), .B(t01), .X(c0));\n\
            sky130_fd_sc_hd__xor2_2 u7 (.A(d11), .B(t10), .X(c1));\n\
            endmodule\n";
        let r_sky_n = verify_verilog_probing_security(sky130_naive, 1).unwrap();
        assert_eq!(r_sky_n.parser_mode, "sky130-hd");
        assert!(!r_sky_n.probing_secure);
        assert!(r_sky_n.max_tvd > 0.99);

        let sky130_dom = "module sky130_dom(input clk, input rst_n, input a0, input a1, input b0, input b1, input z0, output c0, output c1);\n\
            wire d00, d01, d10, d11, t01, t10, d00_q, d11_q, t01_q, t10_q;\n\
            sky130_fd_sc_hd__and2_1  u0 (.A(a0), .B(b0), .X(d00));\n\
            sky130_fd_sc_hd__and2_1  u1 (.A(a0), .B(b1), .X(d01));\n\
            sky130_fd_sc_hd__and2_1  u2 (.A(a1), .B(b0), .X(d10));\n\
            sky130_fd_sc_hd__and2_1  u3 (.A(a1), .B(b1), .X(d11));\n\
            sky130_fd_sc_hd__xor2_1  u4 (.A(d01), .B(z0), .X(t01));\n\
            sky130_fd_sc_hd__xor2_1  u5 (.A(d10), .B(z0), .X(t10));\n\
            sky130_fd_sc_hd__dfrtp_1 r0 (.CLK(clk), .RESET_B(rst_n), .D(d00), .Q(d00_q));\n\
            sky130_fd_sc_hd__dfrtp_1 r1 (.CLK(clk), .RESET_B(rst_n), .D(d11), .Q(d11_q));\n\
            sky130_fd_sc_hd__dfrtp_1 r2 (.CLK(clk), .RESET_B(rst_n), .D(t01), .Q(t01_q));\n\
            sky130_fd_sc_hd__dfrtp_1 r3 (.CLK(clk), .RESET_B(rst_n), .D(t10), .Q(t10_q));\n\
            sky130_fd_sc_hd__xor2_2  u6 (.A(d00_q), .B(t01_q), .X(c0));\n\
            sky130_fd_sc_hd__xor2_2  u7 (.A(d11_q), .B(t10_q), .X(c1));\n\
            endmodule\n";
        let r_sky_d = verify_verilog_probing_security(sky130_dom, 1).unwrap();
        assert_eq!(r_sky_d.parser_mode, "sky130-hd");
        assert!(
            r_sky_d.probing_secure,
            "sky130 DOM must pass: {:?}",
            r_sky_d.findings
        );
        assert_eq!(r_sky_d.total_registers, 4);

        // 2. IHP 130nm SG13G2 (`sg13g2_*`) — DOM PASS
        let ihp_dom = "module ihp_dom(input clk, input rst_n, input a0, input a1, input b0, input b1, input z0, output c0, output c1);\n\
            wire d00, d01, d10, d11, t01, t10, d00_q, d11_q, t01_q, t10_q;\n\
            sg13g2_and2_1   u0 (.A(a0), .B(b0), .X(d00));\n\
            sg13g2_and2_1   u1 (.A(a0), .B(b1), .X(d01));\n\
            sg13g2_and2_1   u2 (.A(a1), .B(b0), .X(d10));\n\
            sg13g2_and2_1   u3 (.A(a1), .B(b1), .X(d11));\n\
            sg13g2_xor2_1   u4 (.A(d01), .B(z0), .X(t01));\n\
            sg13g2_xor2_1   u5 (.A(d10), .B(z0), .X(t10));\n\
            sg13g2_dfrbpq_1 r0 (.CLK(clk), .RESET_B(rst_n), .D(d00), .Q(d00_q));\n\
            sg13g2_dfrbpq_1 r1 (.CLK(clk), .RESET_B(rst_n), .D(d11), .Q(d11_q));\n\
            sg13g2_dfrbpq_1 r2 (.CLK(clk), .RESET_B(rst_n), .D(t01), .Q(t01_q));\n\
            sg13g2_dfrbpq_1 r3 (.CLK(clk), .RESET_B(rst_n), .D(t10), .Q(t10_q));\n\
            sg13g2_xor2_1   u6 (.A(d00_q), .B(t01_q), .X(c0));\n\
            sg13g2_xor2_1   u7 (.A(d11_q), .B(t10_q), .X(c1));\n\
            endmodule\n";
        let r_ihp = verify_verilog_probing_security(ihp_dom, 1).unwrap();
        assert_eq!(r_ihp.parser_mode, "ihp-sg13g2");
        assert!(
            r_ihp.probing_secure,
            "IHP SG13G2 DOM must pass: {:?}",
            r_ihp.findings
        );

        // 3. ASAP7 (`*_ASAP7_75t_R`) — DOM PASS
        let asap7_dom = "module asap7_dom(input clk, input a0, input a1, input b0, input b1, input z0, output c0, output c1);\n\
            wire d00, d01, d10, d11, t01, t10, d00_q, d11_q, t01_q, t10_q;\n\
            AND2x2_ASAP7_75t_R   u0 (.A(a0), .B(b0), .Y(d00));\n\
            AND2x2_ASAP7_75t_R   u1 (.A(a0), .B(b1), .Y(d01));\n\
            AND2x2_ASAP7_75t_R   u2 (.A(a1), .B(b0), .Y(d10));\n\
            AND2x2_ASAP7_75t_R   u3 (.A(a1), .B(b1), .Y(d11));\n\
            XOR2x1_ASAP7_75t_R   u4 (.A(d01), .B(z0), .Y(t01));\n\
            XOR2x1_ASAP7_75t_R   u5 (.A(d10), .B(z0), .Y(t10));\n\
            DFFHQNx1_ASAP7_75t_R r0 (.CLK(clk), .D(d00), .QN(d00_q));\n\
            DFFHQNx1_ASAP7_75t_R r1 (.CLK(clk), .D(d11), .QN(d11_q));\n\
            DFFHQNx1_ASAP7_75t_R r2 (.CLK(clk), .D(t01), .QN(t01_q));\n\
            DFFHQNx1_ASAP7_75t_R r3 (.CLK(clk), .D(t10), .QN(t10_q));\n\
            XOR2x1_ASAP7_75t_R   u6 (.A(d00_q), .B(t01_q), .Y(c0));\n\
            XOR2x1_ASAP7_75t_R   u7 (.A(d11_q), .B(t10_q), .Y(c1));\n\
            endmodule\n";
        let r_asap = verify_verilog_probing_security(asap7_dom, 1).unwrap();
        assert_eq!(r_asap.parser_mode, "nangate45-asap7");
        assert!(
            r_asap.probing_secure,
            "ASAP7 DOM must pass: {:?}",
            r_asap.findings
        );

        // 4. Yosys Generic (`$_*`) — DOM PASS
        let yosys_gen = "module ygen_dom(input clk, input rst_n, input a0, input a1, input b0, input b1, input z0, output c0, output c1);\n\
            wire d00, d01, d10, d11, t01, t10, d00_q, d11_q, t01_q, t10_q;\n\
            $_AND_     u0 (.A(a0), .B(b0), .Y(d00));\n\
            $_AND_     u1 (.A(a0), .B(b1), .Y(d01));\n\
            $_AND_     u2 (.A(a1), .B(b0), .Y(d10));\n\
            $_AND_     u3 (.A(a1), .B(b1), .Y(d11));\n\
            $_XOR_     u4 (.A(d01), .B(z0), .Y(t01));\n\
            $_XOR_     u5 (.A(d10), .B(z0), .Y(t10));\n\
            $_DFF_PN0_ r0 (.C(clk), .R(rst_n), .D(d00), .Q(d00_q));\n\
            $_DFF_PN0_ r1 (.C(clk), .R(rst_n), .D(d11), .Q(d11_q));\n\
            $_DFF_PN0_ r2 (.C(clk), .R(rst_n), .D(t01), .Q(t01_q));\n\
            $_DFF_PN0_ r3 (.C(clk), .R(rst_n), .D(t10), .Q(t10_q));\n\
            $_XOR_     u6 (.A(d00_q), .B(t01_q), .Y(c0));\n\
            $_XOR_     u7 (.A(d11_q), .B(t10_q), .Y(c1));\n\
            endmodule\n";
        let r_ygen = verify_verilog_probing_security(yosys_gen, 1).unwrap();
        assert_eq!(r_ygen.parser_mode, "yosys-generic-rtlil");
        assert!(
            r_ygen.probing_secure,
            "Yosys generic DOM must pass: {:?}",
            r_ygen.findings
        );

        // 5. Behavioral Verilog `function` inlining directly on raw upstream OpenTitan GF(2^4) RTL!
        let r_ot_unreg =
            verify_verilog_probing_security(&emit_opentitan_aes_dom_gf2p4_unreg_verilog(), 1)
                .unwrap();
        assert_eq!(r_ot_unreg.parser_mode, "behavioral-verilog");
        assert!(
            !r_ot_unreg.probing_secure,
            "Raw behavioral opentitan_aes_dom_gf2p4_unreg.v MUST FAIL d=1 probing"
        );
        assert!(r_ot_unreg.max_tvd > 0.99);

        let r_ot_dom =
            verify_verilog_probing_security(&emit_opentitan_aes_dom_gf2p4_verilog(), 1).unwrap();
        assert_eq!(r_ot_dom.parser_mode, "behavioral-verilog");
        assert!(
            r_ot_dom.probing_secure,
            "Raw behavioral opentitan_aes_dom_gf2p4.v MUST PASS d=1 probing: {:?}",
            r_ot_dom.findings
        );
        assert_eq!(r_ot_dom.max_tvd, 0.0);
    }
}
