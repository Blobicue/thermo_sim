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

#[derive(Debug, Clone)]
pub struct ProbingVerificationReport {
    pub module_name: String,
    pub parser_mode: String, // "yosys-liberty-5nm" | "behavioral-verilog"
    pub order_checked: u8,
    pub total_signals: usize,
    pub total_gates: usize,
    pub total_registers: usize,
    pub secret_variables: usize,
    pub fresh_mask_bits: usize,
    pub cones_checked: usize,
    pub pairs_checked: usize,
    pub max_tvd: f64,
    pub probing_secure: bool,
    pub findings: Vec<ProbingLeakFinding>,
}

#[derive(Debug, Default)]
struct CircuitNetlist {
    module_name: String,
    parser_mode: String,
    inputs: BTreeMap<String, InputRole>,
    outputs: BTreeSet<String>,
    nodes: BTreeMap<String, GateOp>,
    /// Secret key -> sorted set of share indices observed in primary inputs.
    secret_shares: BTreeMap<String, BTreeSet<usize>>,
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
fn strip_verilog_comments(src: &str) -> String {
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
            | "mode"
            | "rc"
            | "round_rc"
    ) || lower.starts_with("rc_")
        || lower.starts_with("ctrl_")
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
}

/// Parse Yosys 5nm Liberty standard-cell instances (`AND2_X1`, `XOR2_X1`, `DFFR_X1`, etc.) and `assign` aliases.
fn try_parse_yosys_liberty(clean: &str, nl: &mut CircuitNetlist) -> usize {
    let cells = [
        "BUF_X1", "INV_X1", "AND2_X1", "NAND2_X1", "OR2_X1", "NOR2_X1", "XOR2_X1", "XNOR2_X1",
        "MUX2_X1", "DFF_X1", "DFFR_X1",
    ];
    let mut cell_count = 0usize;

    // Split by `;` statements
    for stmt_raw in clean.split(';') {
        let stmt = stmt_raw.trim();
        if stmt.is_empty() {
            continue;
        }
        // Handle `assign lhs = rhs`
        if let Some(after_asg) = stmt.strip_prefix("assign ") {
            if let Some((lhs_raw, rhs_raw)) = after_asg.split_once('=') {
                let lhs = norm_wire(lhs_raw);
                let rhs = norm_wire(rhs_raw);
                if !lhs.is_empty() && !rhs.is_empty() && !lhs.contains('{') && !rhs.contains('{') {
                    if let Some(c) = parse_const_bit(&rhs) {
                        nl.nodes.insert(lhs, GateOp::Const(c));
                    } else if !rhs.contains('&')
                        && !rhs.contains('^')
                        && !rhs.contains('|')
                        && !rhs.contains('~')
                    {
                        nl.nodes.insert(lhs, GateOp::Buf(rhs));
                    }
                }
            }
            continue;
        }

        // Check if statement begins with a known 5nm Liberty cell name
        let first_tok = stmt.split_whitespace().next().unwrap_or("");
        if !cells.contains(&first_tok) {
            continue;
        }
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

        let ensure_const = |w: &str, nl: &mut CircuitNetlist| -> String {
            if let Some(cv) = parse_const_bit(w) {
                let cname = if cv { "__CONST_1" } else { "__CONST_0" }.to_string();
                nl.nodes.insert(cname.clone(), GateOp::Const(cv));
                cname
            } else {
                w.to_string()
            }
        };

        match first_tok {
            "BUF_X1" => {
                if let (Some(a), Some(y)) = (pins.get("A"), pins.get("Y")) {
                    let a = ensure_const(a, nl);
                    nl.nodes.insert(y.clone(), GateOp::Buf(a));
                    cell_count += 1;
                }
            }
            "INV_X1" => {
                if let (Some(a), Some(y)) = (pins.get("A"), pins.get("Y")) {
                    let a = ensure_const(a, nl);
                    nl.nodes.insert(y.clone(), GateOp::Not(a));
                    cell_count += 1;
                }
            }
            "AND2_X1" | "NAND2_X1" | "OR2_X1" | "NOR2_X1" | "XOR2_X1" | "XNOR2_X1" => {
                if let (Some(a), Some(b_w), Some(y)) = (pins.get("A"), pins.get("B"), pins.get("Y"))
                {
                    let a = ensure_const(a, nl);
                    let b_w = ensure_const(b_w, nl);
                    let op = match first_tok {
                        "AND2_X1" => GateOp::And(a, b_w),
                        "NAND2_X1" => GateOp::Nand(a, b_w),
                        "OR2_X1" => GateOp::Or(a, b_w),
                        "NOR2_X1" => GateOp::Nor(a, b_w),
                        "XOR2_X1" => GateOp::Xor(a, b_w),
                        _ => GateOp::Xnor(a, b_w),
                    };
                    nl.nodes.insert(y.clone(), op);
                    cell_count += 1;
                }
            }
            "MUX2_X1" => {
                if let (Some(a), Some(b_w), Some(s), Some(y)) =
                    (pins.get("A"), pins.get("B"), pins.get("S"), pins.get("Y"))
                {
                    let a = ensure_const(a, nl);
                    let b_w = ensure_const(b_w, nl);
                    let s = ensure_const(s, nl);
                    nl.nodes
                        .insert(y.clone(), GateOp::Mux { sel: s, a, b: b_w });
                    cell_count += 1;
                }
            }
            "DFF_X1" | "DFFR_X1" => {
                if let (Some(d), Some(q)) = (pins.get("D"), pins.get("Q")) {
                    let d = ensure_const(d, nl);
                    nl.nodes.insert(q.clone(), GateOp::Dff { d });
                    cell_count += 1;
                }
            }
            _ => {}
        }
    }
    cell_count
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

/// Parse behavioral Verilog (`wire ... = ...`, `assign ... = ...`, and `always @(posedge clk)` `<=`)
/// on bit-slice 0 (representing every uniform bit-lane of vector gadgets!).
fn parse_behavioral_verilog(clean: &str, nl: &mut CircuitNetlist) {
    let mut tmp_id = 0usize;
    let mut in_reset_branch = false;
    let mut brace_depth_reset = 0i32;

    // Extract active-clock statements (skip reset `if (!rst_n) begin ... end` assignments)
    for raw_line in clean.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains("if (!rst_n)") || line.contains("if (rst)") {
            in_reset_branch = true;
            brace_depth_reset = 0;
        }
        if in_reset_branch {
            if line.contains("begin") {
                brace_depth_reset += 1;
            }
            if line.contains("end else") || line.contains("else begin") {
                in_reset_branch = false;
                continue;
            }
            if line.contains("end") && brace_depth_reset > 0 {
                brace_depth_reset -= 1;
                if brace_depth_reset == 0 {
                    in_reset_branch = false;
                }
            }
            continue;
        }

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
                let lhs_vec = format!("{lhs_base}[0]");
                let lhs = if nl.outputs.contains(&lhs_vec) || nl.nodes.contains_key(&lhs_vec) {
                    lhs_vec
                } else {
                    format!("{lhs_base}[0]")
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
                let lhs = if lhs_tok.contains('[') {
                    lhs_tok
                } else {
                    format!("{lhs_tok}[0]")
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
fn collect_glitch_cone_leaves(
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
fn is_exact_otp_masked_by(
    nl: &CircuitNetlist,
    leaf: &str,
    leaf_primaries: &BTreeSet<String>,
    mask_wire: &str,
) -> bool {
    let other_primaries: Vec<String> = leaf_primaries
        .iter()
        .filter(|p| p.as_str() != mask_wire)
        .cloned()
        .collect();

    // Exact exhaustive semantic verification when leaf has <= 12 primary inputs (<= 2^11 = 2048 pairs).
    // Works regardless of how Yosys/ABC synthesized the XOR (XOR2_X1, XNOR2_X1, MUX2_X1, NAND tree, etc.)!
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
                return false;
            }
        }
        return true;
    }

    // Structural exact fallback for wide (> 12 input) cones: verify `mask_wire` reaches `leaf`
    // along an unbranched linear chain (Buf / Not / Xor / Xnor / Dff) with the sibling branch
    // completely independent of `mask_wire`.
    fn linear_path_check(nl: &CircuitNetlist, cur: &str, mask_wire: &str, depth: usize) -> bool {
        if depth > 64 {
            return false;
        }
        if cur == mask_wire {
            return true;
        }
        match nl.nodes.get(cur) {
            Some(GateOp::Buf(a) | GateOp::Not(a) | GateOp::Dff { d: a }) => {
                linear_path_check(nl, a, mask_wire, depth + 1)
            }
            Some(GateOp::Xor(a, b) | GateOp::Xnor(a, b)) => {
                let mut vis_a = BTreeSet::new();
                let mut sup_a = BTreeSet::new();
                collect_primary_support(nl, a, &mut vis_a, &mut sup_a);
                let mut vis_b = BTreeSet::new();
                let mut sup_b = BTreeSet::new();
                collect_primary_support(nl, b, &mut vis_b, &mut sup_b);
                let in_a = sup_a.contains(mask_wire);
                let in_b = sup_b.contains(mask_wire);
                if in_a && !in_b {
                    linear_path_check(nl, a, mask_wire, depth + 1)
                } else if in_b && !in_a {
                    linear_path_check(nl, b, mask_wire, depth + 1)
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    linear_path_check(nl, leaf, mask_wire, 0)
}

fn reduce_otp_masked_leaves(nl: &CircuitNetlist, obs_leaves: &[String]) -> Vec<String> {
    let mut active: Vec<(String, BTreeSet<String>)> = obs_leaves
        .iter()
        .map(|leaf| {
            let mut vis = BTreeSet::new();
            let mut sup = BTreeSet::new();
            collect_primary_support(nl, leaf, &mut vis, &mut sup);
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
                    && is_exact_otp_masked_by(nl, leaf, sup, p)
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
        } else {
            break;
        }
    }

    active.into_iter().map(|(leaf, _)| leaf).collect()
}

/// Evaluate exact **Total Variation Distance** (`TVD ∈ [0, 1]`) of the observed glitch-extended
/// tuple `obs_leaves` across ALL secret assignments marginalized over ALL random shares & fresh masks!
///
/// Returns `(max_tvd, leaked_secret_description)` — `0.0` proves exact statistical independence!
fn evaluate_tuple_probing_tvd(nl: &CircuitNetlist, obs_leaves: &[String]) -> (f64, String) {
    if obs_leaves.is_empty() {
        return (0.0, String::new());
    }
    // Step 1: Exact Semantic One-Time-Pad Leaf Reduction (sound across arbitrary bit-widths & Yosys/ABC netlists)
    let reduced_leaves = reduce_otp_masked_leaves(nl, obs_leaves);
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
        let mut vis = BTreeSet::new();
        collect_primary_support(nl, leaf, &mut vis, &mut primaries);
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

    // Fail-closed structural fallback when cone exceeds 12 Boolean variables:
    // If all shares of a secret enter the same combinational cone without fresh masking, report TVD = 1.0.
    (1.0, complete_secrets.join(", "))
}

/// Run static glitch-extended robust probing verification (`order = 1` or `2`) on Verilog source
/// (supports both Yosys+ABC 5nm Liberty netlists and behavioral Verilog RTL).
pub fn verify_verilog_probing_security(
    verilog_src: &str,
    order: u8,
) -> Result<ProbingVerificationReport, String> {
    let order = order.clamp(1, 2);
    let clean = strip_verilog_comments(verilog_src);
    let mut nl = CircuitNetlist::default();
    parse_ports_and_module_name(&clean, &mut nl);

    let cell_count = try_parse_yosys_liberty(&clean, &mut nl);
    if cell_count > 0 {
        nl.parser_mode = "yosys-liberty-5nm".to_string();
    } else {
        nl.parser_mode = "behavioral-verilog".to_string();
        parse_behavioral_verilog(&clean, &mut nl);
    }

    if nl.nodes.is_empty() {
        return Err("No gates, registers, or assignments parsed from Verilog input".to_string());
    }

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

    // Compute glitch-extended leaf cone for every probe target wire.
    // Note: probing a DFF output `Q` directly exposes only `{Q}` (registered);
    // probing a combinational wire `w` exposes all leaves in its combinational cone!
    let mut wire_cones: Vec<(String, Vec<String>)> = Vec::new();
    let mut seen_cones: BTreeSet<Vec<String>> = BTreeSet::new();
    let mut findings: Vec<ProbingLeakFinding> = Vec::new();
    let mut max_tvd = 0.0f64;

    for w in &probe_targets {
        let mut vis = BTreeSet::new();
        let mut leaves_set = BTreeSet::new();
        match nl.nodes.get(w) {
            Some(GateOp::Dff { d }) => {
                // Also check the combinational cone feeding `D` (since a probe on the wire `D`
                // sees glitches before the flip-flop captures it!)
                collect_glitch_cone_leaves(&nl, d, &mut vis, &mut leaves_set);
            }
            _ => {
                collect_glitch_cone_leaves(&nl, w, &mut vis, &mut leaves_set);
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

    // 1st-Order Glitch-Extended Probing Check (every unique combinational glitch cone)
    let cones_checked = wire_cones.len();
    for (wire, leaves) in &wire_cones {
        let (tvd, leaked) = evaluate_tuple_probing_tvd(&nl, leaves);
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

    // 2nd-Order Glitch-Extended Probing Check (pairs of wires/outputs when order >= 2)
    let mut pairs_checked = 0usize;
    if order >= 2 && findings.is_empty() {
        // Focus on outputs & registered/combinational cones (bounded cleanly for fast verification)
        let mut d2_candidates: Vec<(String, Vec<String>)> = Vec::new();
        for out in &nl.outputs {
            if nl.nodes.contains_key(out) {
                let mut vis = BTreeSet::new();
                let mut ls = BTreeSet::new();
                collect_glitch_cone_leaves(&nl, out, &mut vis, &mut ls);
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
                let (tvd, leaked) = evaluate_tuple_probing_tvd(&nl, &union_leaves);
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

    let probing_secure = findings.is_empty() && max_tvd <= 1e-6;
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
        let rule = if f.order == 1 {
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
        "{{\"module_name\":\"{}\",\"parser_mode\":\"{}\",\"order_checked\":{},\"total_signals\":{},\"total_gates\":{},\"total_registers\":{},\"secret_variables\":{},\"fresh_mask_bits\":{},\"cones_checked\":{},\"pairs_checked\":{},\"max_tvd\":{:.4},\"probing_secure\":{},\"findings\":{}}}",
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
        _ => (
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
}
