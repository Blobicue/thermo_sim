//! Verified Multi-PDK Auto-Barrier Insertion (`thermo probe-fix`, `v4.0.0`).
//!
//! Automatically repairs masked Verilog netlists that fail 1st-order glitch-extended probing
//! (`TVD = 1.0000`) by:
//! 1. Checking that fresh mask bits exist (refuses cleanly on completely unmasked netlists).
//! 2. Reassociating `((x ^ y) ^ z_mask)` trees into `x ^ (y ^ z_mask)` when a fresh mask was
//!    applied after domain recombination (e.g., `dom_naive_unreg_and`).
//! 3. Computing the minimal cross-domain cut: every individually safe wire (`TVD == 0.0`) feeding
//!    a leaking recombination gate (`TVD > 0.0`).
//! 4. Inserting native PDK glitch-barrier flip-flops (`DFFR_X1`, `sky130_fd_sc_hd__dfrtp_1`,
//!    `sg13g2_dfrbp_1`, `$_DFF_PN0_`, or behavioral `always @(posedge clk or negedge rst_n)`)
//!    plus cycle-balancing registers on sibling 0-DFF output paths.
//! 5. Self-certifying the repaired Verilog via `verify_verilog_probing_security(&fixed, 1)`
//!    (requiring `TVD == 0.0000`) and emitting a Yosys SAT Equivalence Miter (`miter_probe_fix_equiv`)
//!    proving bit-exact functional preservation!
//!
//! Zero external dependencies; 100% `wasm32-unknown-unknown` compatible.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use crate::formal::probe_verifier::{
    CircuitNetlist, GateOp, InputRole, ProbeMemo, collect_glitch_cone_leaves,
    evaluate_tuple_probing_tvd, parse_verilog_to_netlist, verify_verilog_probing_security,
};

#[derive(Debug, Clone)]
pub struct ProbeFixReport {
    pub module_name: String,
    pub parser_mode: String,
    pub before_max_tvd: f64,
    pub after_max_tvd: f64,
    pub before_leaking_wires: usize,
    pub after_leaking_wires: usize,
    pub inserted_barriers: usize,
    pub balanced_delay_dffs: usize,
    pub reassociated_mask_xors: usize,
    pub fixed_verilog: String,
    pub sat_miter_verilog: String,
    pub certified_secure: bool,
}

fn sanitize_ident(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else if ch == '[' {
            out.push_str("_b");
        } else if ch == ']' {
            // omit closing bracket
        } else {
            out.push('_');
        }
    }
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        format!("w_{out}")
    } else {
        out
    }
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

/// Reassociate any `out = Xor(mid, z_mask)` where `mid = Xor(x, y)` and `z_mask` is a `FreshMask`
/// into `t_masked = Xor(y, z_mask); out = Xor(x, t_masked)` so `t_masked` is individually OTP-safe
/// before inserting a glitch-barrier flip-flop cut.
fn reassociate_post_recomb_masks(nl: &mut CircuitNetlist) -> usize {
    let mut reassociated = 0usize;
    let keys: Vec<String> = nl.nodes.keys().cloned().collect();
    let mut tmp_idx = 0usize;

    for w in keys {
        let Some(GateOp::Xor(lhs, rhs)) = nl.nodes.get(&w).cloned() else {
            continue;
        };
        let (mid_w, mask_w) = if matches!(nl.inputs.get(&rhs), Some(InputRole::FreshMask)) {
            (lhs, rhs)
        } else if matches!(nl.inputs.get(&lhs), Some(InputRole::FreshMask)) {
            (rhs, lhs)
        } else {
            continue;
        };

        let Some(GateOp::Xor(x, y)) = nl.nodes.get(&mid_w).cloned() else {
            continue;
        };

        // Check if `mid_w` currently leaks while `x` and `y` are individually safe
        let mut pmemo = ProbeMemo::default();
        let mut v_mid = BTreeSet::new();
        let mut l_mid = BTreeSet::new();
        collect_glitch_cone_leaves(nl, &mid_w, &mut v_mid, &mut l_mid);
        let lv_mid: Vec<String> = l_mid.into_iter().collect();
        let (tvd_mid, _) = evaluate_tuple_probing_tvd(nl, &lv_mid, &mut pmemo);
        if tvd_mid <= 1e-6 {
            continue;
        }

        let mut vx = BTreeSet::new();
        let mut lx = BTreeSet::new();
        collect_glitch_cone_leaves(nl, &x, &mut vx, &mut lx);
        let (tvd_x, _) =
            evaluate_tuple_probing_tvd(nl, &lx.into_iter().collect::<Vec<_>>(), &mut pmemo);

        let mut vy = BTreeSet::new();
        let mut ly = BTreeSet::new();
        collect_glitch_cone_leaves(nl, &y, &mut vy, &mut ly);
        let (tvd_y, _) =
            evaluate_tuple_probing_tvd(nl, &ly.into_iter().collect::<Vec<_>>(), &mut pmemo);

        if tvd_x <= 1e-6 && tvd_y <= 1e-6 {
            let t_name = format!("__tfix_m_{tmp_idx}");
            tmp_idx += 1;
            nl.nodes.insert(t_name.clone(), GateOp::Xor(y, mask_w));
            nl.nodes.insert(w.clone(), GateOp::Xor(x, t_name));
            // Drop unused leaky intermediate `mid_w` if it is not an output
            if !nl.outputs.contains(&mid_w) {
                nl.nodes.remove(&mid_w);
            }
            reassociated += 1;
        }
    }
    reassociated
}

/// Collect all combinational wire dependencies of a `GateOp`.
fn gate_inputs(op: &GateOp) -> Vec<String> {
    match op {
        GateOp::Const(_) | GateOp::Input(_) => Vec::new(),
        GateOp::Buf(a) | GateOp::Not(a) | GateOp::Dff { d: a } => vec![a.clone()],
        GateOp::And(a, b)
        | GateOp::Nand(a, b)
        | GateOp::Or(a, b)
        | GateOp::Nor(a, b)
        | GateOp::Xor(a, b)
        | GateOp::Xnor(a, b) => vec![a.clone(), b.clone()],
        GateOp::Mux { sel, a, b } => vec![sel.clone(), a.clone(), b.clone()],
    }
}

/// Emit a canonical `CircuitNetlist` into synthesizable Verilog matching `parser_mode`
/// (5nm `thermo_cmos5`, SkyWater 130nm HD, IHP 130nm SG13G2, Nangate45/ASAP7, Yosys generic `$_*`,
/// or pure IEEE 1364-2001 behavioral Verilog). When `bypass_dffs == true`, flip-flops are emitted
/// as combinational wires so the SAT equivalence miter can verify 100% cycle-aligned Boolean parity!
fn emit_netlist_verilog(
    nl: &CircuitNetlist,
    mod_name: &str,
    pdk_mode: &str,
    bypass_dffs: bool,
) -> String {
    let mut s = String::with_capacity(4096);
    let has_dff = !bypass_dffs && nl.nodes.values().any(|op| matches!(op, GateOp::Dff { .. }));

    // Determine flat scalar port names (grouped by original base vector or scalar)
    let mut port_decls: Vec<String> = Vec::new();
    let mut seen_bases: BTreeSet<String> = BTreeSet::new();

    if has_dff {
        if !nl.inputs.contains_key("clk") {
            port_decls.push("    input  wire clk".to_string());
            seen_bases.insert("clk".to_string());
        }
        if !nl.inputs.contains_key("rst_n") {
            port_decls.push("    input  wire rst_n".to_string());
            seen_bases.insert("rst_n".to_string());
        }
    }

    // Group vector inputs & outputs cleanly
    let mut in_vecs: BTreeMap<String, usize> = BTreeMap::new();
    let mut in_scalars: BTreeSet<String> = BTreeSet::new();
    for iname in nl.inputs.keys() {
        if let Some((base, idx_s)) = iname.split_once('[')
            && let Some(idx) = idx_s.trim_end_matches(']').parse::<usize>().ok()
        {
            let e = in_vecs.entry(base.to_string()).or_insert(0);
            if idx + 1 > *e {
                *e = idx + 1;
            }
        } else {
            in_scalars.insert(iname.clone());
        }
    }
    for (base, w) in &in_vecs {
        if seen_bases.insert(base.clone()) {
            port_decls.push(format!("    input  wire [{}:0] {base}", w - 1));
        }
    }
    for sc in &in_scalars {
        if seen_bases.insert(sc.clone()) {
            port_decls.push(format!("    input  wire {sc}"));
        }
    }

    let mut out_vecs: BTreeMap<String, usize> = BTreeMap::new();
    let mut out_scalars: BTreeSet<String> = BTreeSet::new();
    for oname in &nl.outputs {
        if let Some((base, idx_s)) = oname.split_once('[')
            && let Some(idx) = idx_s.trim_end_matches(']').parse::<usize>().ok()
        {
            let e = out_vecs.entry(base.to_string()).or_insert(0);
            if idx + 1 > *e {
                *e = idx + 1;
            }
        } else {
            out_scalars.insert(oname.clone());
        }
    }
    for (base, w) in &out_vecs {
        if seen_bases.insert(base.clone()) {
            port_decls.push(format!("    output wire [{}:0] {base}", w - 1));
        }
    }
    for sc in &out_scalars {
        if seen_bases.insert(sc.clone()) {
            port_decls.push(format!("    output wire {sc}"));
        }
    }

    let _ = writeln!(
        s,
        "// Auto-repaired by thermo_sim v{} `thermo probe-fix` (PDK mode: {pdk_mode})",
        env!("CARGO_PKG_VERSION")
    );
    let _ = writeln!(s, "module {mod_name} (");
    let _ = writeln!(s, "{}", port_decls.join(",\n"));
    let _ = writeln!(s, ");");

    // Map every internal/output signal to a valid scalar Verilog identifier
    let mut wire_ref: HashMap<String, String> = HashMap::new();
    for iname in nl.inputs.keys() {
        wire_ref.insert(iname.clone(), iname.clone());
    }
    for oname in &nl.outputs {
        wire_ref.insert(oname.clone(), oname.clone());
    }
    let mut internal_wires: BTreeSet<String> = BTreeSet::new();
    let mut dff_regs: Vec<(String, String)> = Vec::new();

    for (name, op) in &nl.nodes {
        if matches!(op, GateOp::Input(_)) || wire_ref.contains_key(name) {
            continue;
        }
        let id = sanitize_ident(name);
        wire_ref.insert(name.clone(), id.clone());
        internal_wires.insert(id);
    }

    let is_behavioral = pdk_mode == "behavioral-verilog";
    let mut dff_q_wires: BTreeSet<String> = BTreeSet::new();
    if is_behavioral && has_dff {
        for (name, op) in &nl.nodes {
            if matches!(op, GateOp::Dff { .. }) {
                let id = wire_ref
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| sanitize_ident(name));
                if !nl.outputs.contains(name) {
                    dff_q_wires.insert(id);
                }
            }
        }
    }

    for w in &internal_wires {
        if dff_q_wires.contains(w) {
            let _ = writeln!(s, "    reg  {w};");
        } else {
            let _ = writeln!(s, "    wire {w};");
        }
    }

    let wref = |raw: &str| -> String {
        wire_ref
            .get(raw)
            .cloned()
            .unwrap_or_else(|| sanitize_ident(raw))
    };

    // Emit gates in deterministic name order
    let mut gidx = 0usize;
    for (name, op) in &nl.nodes {
        if matches!(op, GateOp::Input(_)) {
            continue;
        }
        let y = wref(name);
        if is_behavioral {
            match op {
                GateOp::Const(c) => {
                    let _ = writeln!(s, "    assign {y} = 1'b{};", if *c { 1 } else { 0 });
                }
                GateOp::Buf(a) => {
                    let _ = writeln!(s, "    assign {y} = {};", wref(a));
                }
                GateOp::Not(a) => {
                    let _ = writeln!(s, "    assign {y} = ~{};", wref(a));
                }
                GateOp::And(a, b) => {
                    let _ = writeln!(s, "    assign {y} = {} & {};", wref(a), wref(b));
                }
                GateOp::Nand(a, b) => {
                    let _ = writeln!(s, "    assign {y} = ~({} & {});", wref(a), wref(b));
                }
                GateOp::Or(a, b) => {
                    let _ = writeln!(s, "    assign {y} = {} | {};", wref(a), wref(b));
                }
                GateOp::Nor(a, b) => {
                    let _ = writeln!(s, "    assign {y} = ~({} | {});", wref(a), wref(b));
                }
                GateOp::Xor(a, b) => {
                    let _ = writeln!(s, "    assign {y} = {} ^ {};", wref(a), wref(b));
                }
                GateOp::Xnor(a, b) => {
                    let _ = writeln!(s, "    assign {y} = ~({} ^ {});", wref(a), wref(b));
                }
                GateOp::Mux { sel, a, b } => {
                    let _ = writeln!(
                        s,
                        "    assign {y} = {} ? {} : {};",
                        wref(sel),
                        wref(b),
                        wref(a)
                    );
                }
                GateOp::Dff { d } => {
                    if bypass_dffs {
                        let _ = writeln!(s, "    assign {y} = {};", wref(d));
                    } else if nl.outputs.contains(name) {
                        let rq = format!("__tfix_reg_{gidx}");
                        let _ = writeln!(s, "    reg {rq};");
                        let _ = writeln!(s, "    assign {y} = {rq};");
                        dff_regs.push((rq, wref(d)));
                    } else {
                        dff_regs.push((y, wref(d)));
                    }
                }
                GateOp::Input(_) => {}
            }
            gidx += 1;
            continue;
        }

        // Standard-cell Multi-PDK emission
        let emit_cell = |out: &mut String, op: &GateOp, y: &str, idx: usize| {
            match (pdk_mode, op) {
                (_, GateOp::Const(c)) => {
                    let _ = writeln!(out, "    assign {y} = 1'b{};", if *c { 1 } else { 0 });
                }
                (_, GateOp::Buf(a)) => {
                    let _ = writeln!(out, "    assign {y} = {};", wref(a));
                }
                ("sky130-hd", GateOp::Not(a)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__inv_1 u_{idx} (.A({}), .Y({y}));",
                        wref(a)
                    );
                }
                ("sky130-hd", GateOp::And(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__and2_1 u_{idx} (.A({}), .B({}), .X({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("sky130-hd", GateOp::Nand(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__nand2_1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("sky130-hd", GateOp::Or(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__or2_1 u_{idx} (.A({}), .B({}), .X({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("sky130-hd", GateOp::Nor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__nor2_1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("sky130-hd", GateOp::Xor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__xor2_1 u_{idx} (.A({}), .B({}), .X({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("sky130-hd", GateOp::Xnor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__xnor2_1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("sky130-hd", GateOp::Mux { sel, a, b }) => {
                    let _ = writeln!(
                        out,
                        "    sky130_fd_sc_hd__mux2_1 u_{idx} (.A0({}), .A1({}), .S({}), .X({y}));",
                        wref(a),
                        wref(b),
                        wref(sel)
                    );
                }
                ("sky130-hd", GateOp::Dff { d }) => {
                    if bypass_dffs {
                        let _ = writeln!(out, "    assign {y} = {};", wref(d));
                    } else {
                        let _ = writeln!(
                            out,
                            "    sky130_fd_sc_hd__dfrtp_1 u_{idx} (.CLK(clk), .RESET_B(rst_n), .D({}), .Q({y}));",
                            wref(d)
                        );
                    }
                }
                ("ihp-sg13g2", GateOp::Not(a)) => {
                    let _ = writeln!(out, "    sg13g2_inv_1 u_{idx} (.A({}), .Y({y}));", wref(a));
                }
                ("ihp-sg13g2", GateOp::And(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_and2_1 u_{idx} (.A({}), .B({}), .X({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("ihp-sg13g2", GateOp::Nand(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_nand2_1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("ihp-sg13g2", GateOp::Or(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_or2_1 u_{idx} (.A({}), .B({}), .X({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("ihp-sg13g2", GateOp::Nor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_nor2_1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("ihp-sg13g2", GateOp::Xor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_xor2_1 u_{idx} (.A({}), .B({}), .X({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("ihp-sg13g2", GateOp::Xnor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_xnor2_1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("ihp-sg13g2", GateOp::Mux { sel, a, b }) => {
                    let _ = writeln!(
                        out,
                        "    sg13g2_mux2_1 u_{idx} (.A0({}), .A1({}), .S({}), .X({y}));",
                        wref(a),
                        wref(b),
                        wref(sel)
                    );
                }
                ("ihp-sg13g2", GateOp::Dff { d }) => {
                    if bypass_dffs {
                        let _ = writeln!(out, "    assign {y} = {};", wref(d));
                    } else {
                        let _ = writeln!(
                            out,
                            "    sg13g2_dfrbp_1 u_{idx} (.CLK(clk), .RESET_B(rst_n), .D({}), .Q({y}));",
                            wref(d)
                        );
                    }
                }
                ("yosys-generic-rtlil", GateOp::Not(a)) => {
                    let _ = writeln!(out, "    \\$_NOT_ u_{idx} (.A({}), .Y({y}));", wref(a));
                }
                ("yosys-generic-rtlil", GateOp::And(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    \\$_AND_ u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Nand(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    \\$_NAND_ u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Or(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    \\$_OR_ u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Nor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    \\$_NOR_ u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Xor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    \\$_XOR_ u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Xnor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    \\$_XNOR_ u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Mux { sel, a, b }) => {
                    let _ = writeln!(
                        out,
                        "    \\$_MUX_ u_{idx} (.A({}), .B({}), .S({}), .Y({y}));",
                        wref(a),
                        wref(b),
                        wref(sel)
                    );
                }
                ("yosys-generic-rtlil", GateOp::Dff { d }) => {
                    if bypass_dffs {
                        let _ = writeln!(out, "    assign {y} = {};", wref(d));
                    } else {
                        let _ = writeln!(
                            out,
                            "    \\$_DFF_PN0_ u_{idx} (.C(clk), .R(rst_n), .D({}), .Q({y}));",
                            wref(d)
                        );
                    }
                }
                // Default: thermo_cmos5 5nm Liberty (`AND2_X1`, `XOR2_X1`, `DFFR_X1`, ...)
                (_, GateOp::Not(a)) => {
                    let _ = writeln!(out, "    INV_X1 u_{idx} (.A({}), .Y({y}));", wref(a));
                }
                (_, GateOp::And(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    AND2_X1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                (_, GateOp::Nand(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    NAND2_X1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                (_, GateOp::Or(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    OR2_X1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                (_, GateOp::Nor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    NOR2_X1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                (_, GateOp::Xor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    XOR2_X1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                (_, GateOp::Xnor(a, b)) => {
                    let _ = writeln!(
                        out,
                        "    XNOR2_X1 u_{idx} (.A({}), .B({}), .Y({y}));",
                        wref(a),
                        wref(b)
                    );
                }
                (_, GateOp::Mux { sel, a, b }) => {
                    let _ = writeln!(
                        out,
                        "    MUX2_X1 u_{idx} (.A({}), .B({}), .SEL({}), .Y({y}));",
                        wref(a),
                        wref(b),
                        wref(sel)
                    );
                }
                (_, GateOp::Dff { d }) => {
                    if bypass_dffs {
                        let _ = writeln!(out, "    assign {y} = {};", wref(d));
                    } else {
                        let _ = writeln!(
                            out,
                            "    DFFR_X1 u_{idx} (.CLK(clk), .RST_N(rst_n), .D({}), .Q({y}));",
                            wref(d)
                        );
                    }
                }
                (_, GateOp::Input(_)) => {}
            }
        };
        emit_cell(&mut s, op, &y, gidx);
        gidx += 1;
    }

    if is_behavioral && !dff_regs.is_empty() {
        let _ = writeln!(s, "    always @(posedge clk or negedge rst_n) begin");
        let _ = writeln!(s, "        if (!rst_n) begin");
        for (rq, _) in &dff_regs {
            let _ = writeln!(s, "            {rq} <= 1'b0;");
        }
        let _ = writeln!(s, "        end else begin");
        for (rq, d) in &dff_regs {
            let _ = writeln!(s, "            {rq} <= {d};");
        }
        let _ = writeln!(s, "        end");
        let _ = writeln!(s, "    end");
    }

    let _ = writeln!(s, "endmodule");
    s
}

/// Emit a self-contained Yosys SAT Equivalence Miter (`miter_probe_fix_equiv`) comparing the
/// original circuit's combinational semantics against the repaired circuit (with newly inserted
/// 1-cycle glitch-barrier registers bypassed to wires) across ALL input combinations!
fn emit_probe_fix_sat_miter(orig: &CircuitNetlist, fixed: &CircuitNetlist) -> String {
    let mut s = String::with_capacity(4096);
    s.push_str("// ============================================================================\n");
    s.push_str("// Auto-Generated Yosys SAT Equivalence Miter (`thermo probe-fix`)\n");
    s.push_str("// Proves bit-exact functional preservation between original leaky netlist and\n");
    s.push_str("// barrier-repaired netlist across 100% of Boolean inputs & fresh mask bits.\n");
    s.push_str("// Run: yosys -q -p \"read_verilog <this.v>; synth -top miter_probe_fix_equiv -flatten; sat -prove eq_ok 1 -verify miter_probe_fix_equiv\"\n");
    s.push_str(
        "// ============================================================================\n\n",
    );

    // Emit pure behavioral clones of both original & repaired (with DFFs bypassed) so Yosys needs no external .lib
    s.push_str(&emit_netlist_verilog(
        orig,
        "orig_comb_ref",
        "behavioral-verilog",
        true,
    ));
    s.push('\n');
    s.push_str(&emit_netlist_verilog(
        fixed,
        "fixed_comb_dut",
        "behavioral-verilog",
        true,
    ));
    s.push('\n');

    let mut in_vecs: BTreeMap<String, usize> = BTreeMap::new();
    let mut in_scalars: BTreeSet<String> = BTreeSet::new();
    for iname in orig.inputs.keys() {
        if let Some((base, idx_s)) = iname.split_once('[')
            && let Ok(idx) = idx_s.trim_end_matches(']').parse::<usize>()
        {
            let e = in_vecs.entry(base.to_string()).or_insert(0);
            if idx + 1 > *e {
                *e = idx + 1;
            }
        } else {
            in_scalars.insert(iname.clone());
        }
    }

    let mut out_vecs: BTreeMap<String, usize> = BTreeMap::new();
    let mut out_scalars: BTreeSet<String> = BTreeSet::new();
    for oname in &orig.outputs {
        if let Some((base, idx_s)) = oname.split_once('[')
            && let Ok(idx) = idx_s.trim_end_matches(']').parse::<usize>()
        {
            let e = out_vecs.entry(base.to_string()).or_insert(0);
            if idx + 1 > *e {
                *e = idx + 1;
            }
        } else {
            out_scalars.insert(oname.clone());
        }
    }

    let mut mports: Vec<String> = Vec::new();
    let mut in_conns: Vec<String> = Vec::new();
    for (base, w) in &in_vecs {
        mports.push(format!("    input  wire [{}:0] {base}", w - 1));
        in_conns.push(format!(".{base}({base})"));
    }
    for sc in &in_scalars {
        mports.push(format!("    input  wire {sc}"));
        in_conns.push(format!(".{sc}({sc})"));
    }
    mports.push("    output wire eq_ok".to_string());

    let _ = writeln!(s, "module miter_probe_fix_equiv (");
    let _ = writeln!(s, "{}", mports.join(",\n"));
    let _ = writeln!(s, ");");

    let mut orig_conns = in_conns.clone();
    let mut fixed_conns = in_conns;
    let mut eq_terms: Vec<String> = Vec::new();

    for (base, w) in &out_vecs {
        let _ = writeln!(s, "    wire [{}:0] o_ref_{base}, o_fix_{base};", w - 1);
        orig_conns.push(format!(".{base}(o_ref_{base})"));
        fixed_conns.push(format!(".{base}(o_fix_{base})"));
        eq_terms.push(format!("(o_ref_{base} === o_fix_{base})"));
    }
    for sc in &out_scalars {
        let _ = writeln!(s, "    wire o_ref_{sc}, o_fix_{sc};");
        orig_conns.push(format!(".{sc}(o_ref_{sc})"));
        fixed_conns.push(format!(".{sc}(o_fix_{sc})"));
        eq_terms.push(format!("(o_ref_{sc} === o_fix_{sc})"));
    }

    let _ = writeln!(s, "    orig_comb_ref u_ref ({});", orig_conns.join(", "));
    let _ = writeln!(s, "    fixed_comb_dut u_fix ({});", fixed_conns.join(", "));
    let _ = writeln!(
        s,
        "    assign eq_ok = {};",
        if eq_terms.is_empty() {
            "1'b1".to_string()
        } else {
            eq_terms.join(" & ")
        }
    );
    let _ = writeln!(s, "endmodule");
    s
}

/// Automatically repair 1st-order glitch-probing leaks in a masked Verilog netlist by inserting
/// minimal native PDK flip-flop barriers, balancing sibling output latencies, self-certifying
/// `TVD == 0.0000`, and emitting a Yosys SAT equivalence miter.
pub fn auto_fix_verilog_glitch_barriers(verilog_src: &str) -> Result<ProbeFixReport, String> {
    let before = verify_verilog_probing_security(verilog_src, 1)?;
    let orig_nl = parse_verilog_to_netlist(verilog_src, None)?;
    if before.probing_secure {
        let sat = emit_probe_fix_sat_miter(&orig_nl, &orig_nl);
        return Ok(ProbeFixReport {
            module_name: before.module_name,
            parser_mode: before.parser_mode,
            before_max_tvd: before.max_tvd,
            after_max_tvd: before.max_tvd,
            before_leaking_wires: 0,
            after_leaking_wires: 0,
            inserted_barriers: 0,
            balanced_delay_dffs: 0,
            reassociated_mask_xors: 0,
            fixed_verilog: verilog_src.to_string(),
            sat_miter_verilog: sat,
            certified_secure: true,
        });
    }

    if before.fresh_mask_bits == 0 {
        return Err(format!(
            "Cannot auto-insert glitch barriers on unmasked module `{}` (0 fresh mask bits detected). Apply 2-share DOM Boolean masking with fresh randomness first.",
            before.module_name
        ));
    }

    let mut nl = orig_nl.clone();
    // Pass 1: Reassociate any `(x ^ y) ^ z_mask` into `x ^ (y ^ z_mask)` so masks protect cross-terms before DFF cuts
    let reassociated_mask_xors = reassociate_post_recomb_masks(&mut nl);

    // Pass 2: Iteratively insert DFF glitch barriers on minimal cross-domain cut wires (up to 4 passes)
    let mut inserted_barriers = 0usize;
    let mut cut_id = 0usize;
    for _pass in 0..4 {
        let mut pmemo = ProbeMemo::default();
        let mut wire_tvd: HashMap<String, f64> = HashMap::new();
        for (w, op) in &nl.nodes {
            if matches!(op, GateOp::Input(_) | GateOp::Const(_)) {
                wire_tvd.insert(w.clone(), 0.0);
                continue;
            }
            let mut vis = BTreeSet::new();
            let mut leaves = BTreeSet::new();
            match op {
                GateOp::Dff { d } => collect_glitch_cone_leaves(&nl, d, &mut vis, &mut leaves),
                _ => collect_glitch_cone_leaves(&nl, w, &mut vis, &mut leaves),
            }
            let lv: Vec<String> = leaves.into_iter().collect();
            let (tvd, _) = evaluate_tuple_probing_tvd(&nl, &lv, &mut pmemo);
            wire_tvd.insert(w.clone(), tvd);
        }

        // Find minimal boundary wires: individually safe (`tvd == 0.0`) gates feeding a leaking gate (`tvd > 0.0`)
        let mut cut_wires: BTreeSet<String> = BTreeSet::new();
        for (w, &tvd) in &wire_tvd {
            if tvd <= 1e-6 {
                continue;
            }
            let Some(op) = nl.nodes.get(w) else {
                continue;
            };
            for inp in gate_inputs(op) {
                let is_already_dff = matches!(nl.nodes.get(&inp), Some(GateOp::Dff { .. }));
                let is_raw_mask = matches!(nl.inputs.get(&inp), Some(InputRole::FreshMask));
                let is_const = matches!(nl.nodes.get(&inp), Some(GateOp::Const(_)));
                let inp_tvd = wire_tvd.get(&inp).copied().unwrap_or(0.0);
                if !is_already_dff && !is_raw_mask && !is_const && inp_tvd <= 1e-6 {
                    cut_wires.insert(inp);
                }
            }
        }

        if cut_wires.is_empty() {
            break;
        }

        for cw in cut_wires {
            let Some(orig_op) = nl.nodes.get(&cw).cloned() else {
                continue;
            };
            if matches!(orig_op, GateOp::Input(_)) {
                // Create a registered copy of primary input `cw` and rewrite leaking consumers
                let reg_name = format!("__tfix_in_q_{cut_id}");
                cut_id += 1;
                nl.nodes
                    .insert(reg_name.clone(), GateOp::Dff { d: cw.clone() });
                for (w, &tvd) in &wire_tvd {
                    if tvd > 1e-6
                        && let Some(op) = nl.nodes.get_mut(w)
                    {
                        rewrite_gate_input(op, &cw, &reg_name);
                    }
                }
            } else {
                // Rename original gate output to `{cw}__pre_bar` and place DFF at `{cw}`
                let pre_name = format!("__tfix_pre_{cut_id}");
                cut_id += 1;
                nl.nodes.insert(pre_name.clone(), orig_op);
                nl.nodes.insert(cw.clone(), GateOp::Dff { d: pre_name });
            }
            inserted_barriers += 1;
        }
    }

    // Pass 3: Delay-balance any output whose combinational depth to inputs has 0 DFFs while siblings have >= 1
    let mut balanced_delay_dffs = 0usize;
    if inserted_barriers > 0 {
        let has_dff_on_path = |nl: &CircuitNetlist, root: &str| -> bool {
            fn dfs(nl: &CircuitNetlist, cur: &str, vis: &mut BTreeSet<String>) -> bool {
                if !vis.insert(cur.to_string()) {
                    return false;
                }
                match nl.nodes.get(cur) {
                    Some(GateOp::Dff { .. }) => true,
                    Some(op) => gate_inputs(op).iter().any(|i| dfs(nl, i, vis)),
                    None => false,
                }
            }
            dfs(nl, root, &mut BTreeSet::new())
        };
        let outs: Vec<String> = nl.outputs.iter().cloned().collect();
        for o in outs {
            if !has_dff_on_path(&nl, &o)
                && let Some(orig_op) = nl.nodes.get(&o).cloned()
            {
                let pre_name = format!("__tfix_bal_{cut_id}");
                cut_id += 1;
                nl.nodes.insert(pre_name.clone(), orig_op);
                nl.nodes.insert(o, GateOp::Dff { d: pre_name });
                balanced_delay_dffs += 1;
            }
        }
    }

    let pdk_mode = nl.parser_mode.clone();
    let mod_name = format!("{}_fixed", nl.module_name);
    let fixed_verilog = emit_netlist_verilog(&nl, &mod_name, &pdk_mode, false);
    let sat_miter_verilog = emit_probe_fix_sat_miter(&orig_nl, &nl);

    // Closed-loop self-certification!
    let after = verify_verilog_probing_security(&fixed_verilog, 1)?;
    let certified_secure = after.probing_secure && after.max_tvd <= 1e-6;

    Ok(ProbeFixReport {
        module_name: mod_name,
        parser_mode: after.parser_mode,
        before_max_tvd: before.max_tvd,
        after_max_tvd: after.max_tvd,
        before_leaking_wires: before.findings.len(),
        after_leaking_wires: after.findings.len(),
        inserted_barriers,
        balanced_delay_dffs,
        reassociated_mask_xors,
        fixed_verilog,
        sat_miter_verilog,
        certified_secure,
    })
}

fn rewrite_gate_input(op: &mut GateOp, from: &str, to: &str) {
    let repl = |s: &mut String| {
        if s == from {
            *s = to.to_string();
        }
    };
    match op {
        GateOp::Const(_) | GateOp::Input(_) => {}
        GateOp::Buf(a) | GateOp::Not(a) | GateOp::Dff { d: a } => repl(a),
        GateOp::And(a, b)
        | GateOp::Nand(a, b)
        | GateOp::Or(a, b)
        | GateOp::Nor(a, b)
        | GateOp::Xor(a, b)
        | GateOp::Xnor(a, b) => {
            repl(a);
            repl(b);
        }
        GateOp::Mux { sel, a, b } => {
            repl(sel);
            repl(a);
            repl(b);
        }
    }
}

/// Serialize `ProbeFixReport` to zero-dependency JSON (for CLI & WASM).
pub fn probe_fix_report_to_json(rep: &ProbeFixReport) -> String {
    format!(
        "{{\"ok\":true,\"module_name\":\"{}\",\"parser_mode\":\"{}\",\"before_max_tvd\":{:.4},\"after_max_tvd\":{:.4},\"before_leaking_wires\":{},\"after_leaking_wires\":{},\"inserted_barriers\":{},\"balanced_delay_dffs\":{},\"reassociated_mask_xors\":{},\"certified_secure\":{},\"fixed_verilog\":\"{}\",\"sat_miter_verilog\":\"{}\"}}",
        escape_json(&rep.module_name),
        escape_json(&rep.parser_mode),
        rep.before_max_tvd,
        rep.after_max_tvd,
        rep.before_leaking_wires,
        rep.after_leaking_wires,
        rep.inserted_barriers,
        rep.balanced_delay_dffs,
        rep.reassociated_mask_xors,
        rep.certified_secure,
        escape_json(&rep.fixed_verilog),
        escape_json(&rep.sat_miter_verilog),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formal::probe_verifier::sample_5nm_liberty_netlist;
    use crate::formal::silicon_benchmark::open_source_benchmark_specs;

    #[test]
    fn auto_fix_repairs_5nm_naive_sky130_and_opentitan_gf2p4_to_zero_tvd() {
        // 1. 5nm naive unregistered DOM AND (requires XOR mask reassociation + 4 DFFR_X1 barriers!)
        let (_, naive_5nm) = sample_5nm_liberty_netlist(0);
        let r5 = auto_fix_verilog_glitch_barriers(naive_5nm).expect("5nm auto-fix must succeed");
        assert!(r5.before_max_tvd > 0.99);
        assert!(
            r5.certified_secure,
            "5nm repaired netlist must certify TVD=0"
        );
        assert!(r5.after_max_tvd <= 1e-6);
        assert!(r5.inserted_barriers >= 4);
        assert!(r5.fixed_verilog.contains("DFFR_X1"));
        assert!(r5.sat_miter_verilog.contains("miter_probe_fix_equiv"));

        // 2. SkyWater 130nm HD unregistered OpenTitan stage -> inserts `sky130_fd_sc_hd__dfrtp_1`!
        let specs = open_source_benchmark_specs();
        let sky_unreg = specs
            .iter()
            .find(|s| s.id == "opentitan_aes_sbox_unreg")
            .expect("sky130 unreg preset");
        let r_sky = auto_fix_verilog_glitch_barriers(&sky_unreg.verilog_netlist)
            .expect("Sky130 HD auto-fix must succeed");
        assert!(r_sky.certified_secure);
        assert!(r_sky.fixed_verilog.contains("sky130_fd_sc_hd__dfrtp_1"));

        // 3. 136-gate 5nm OpenTitan Canright GF(2^4) unregistered multiplier -> inserts 16 DFFR_X1!
        let ot4_unreg = specs
            .iter()
            .find(|s| s.id == "opentitan_gf2p4_dom_unreg")
            .expect("opentitan gf2p4 unreg preset");
        let r_ot4 = auto_fix_verilog_glitch_barriers(&ot4_unreg.verilog_netlist)
            .expect("OpenTitan GF(2^4) auto-fix must succeed");
        assert!(r_ot4.certified_secure);
        assert!(r_ot4.inserted_barriers >= 16);

        // 4. Completely unmasked netlist -> refuses cleanly with actionable error!
        let (_, unmasked) = sample_5nm_liberty_netlist(2);
        let err = auto_fix_verilog_glitch_barriers(unmasked).unwrap_err();
        assert!(err.contains("unmasked"));
    }
}
