//! `thermo trace-audit` & `thermo probe-verify` CLIs (`v3.4.0`).
//!
//! - `thermo trace-audit <file.npy|.trs|.csv> [--demo unprotected|dom1|dom2] [--labels <file>]
//!     [--cpa aes|xor] [--byte <0..15>] [--sarif <out>] [--html <out>] [--json <out>] [--fips-gate]`
//! - `thermo probe-verify <netlist.v> [--demo naive|dom|keccak-unmasked|keccak-dom] [--order 1|2]
//!     [--sarif <out>] [--json <out>] [--expect-pass|--expect-fail]`

use std::fs;
use std::process::Command;
use thermo_formal::formal::probe_fixer::{
    ProbeFixOptions, TransitionFixMode, auto_fix_verilog_with_options, probe_fix_report_to_json,
};
use thermo_formal::formal::probe_verifier::{
    ProbingOptions, probing_report_to_json, probing_report_to_sarif, sample_5nm_liberty_netlist,
    verify_verilog_probing_security_with_options,
};
use thermo_formal::formal::synth_audit::{
    SynthVendor, SynthesisAuditOptions, run_synthesis_sabotage_audit, sample_synthesis_audit_pair,
    synthesis_audit_to_json, synthesis_audit_to_markdown, synthesis_audit_to_sarif,
};
use thermo_sim::trace_ingest::{
    CpaModel, LabFixtureKind, analyze_trace_dataset, auto_parse_traces, generate_lab_trace_fixture,
    trace_audit_to_html, trace_audit_to_json, trace_audit_to_sarif,
};
use thermo_sim::vcd_tvla::parse_tvla_labels;

pub fn run_trace_audit(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut input_path: Option<String> = None;
    let mut demo_kind: Option<LabFixtureKind> = None;
    let mut labels_path: Option<String> = None;
    let mut cpa_model: Option<CpaModel> = Some(CpaModel::AesSboxHw);
    let mut target_byte: usize = 0;
    let mut sarif_out: Option<String> = None;
    let mut html_out: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut fips_gate = false;
    let mut expect_fail = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => {
                let kind_str = args.get(i + 1).map(|s| s.as_str()).unwrap_or("dom2");
                demo_kind = Some(match kind_str {
                    "unprotected" | "aes" | "0" => LabFixtureKind::UnprotectedAesNpy,
                    "dom1" | "d1" | "1" => LabFixtureKind::MaskedDom1Trs,
                    _ => LabFixtureKind::HardenedDom2Trs,
                });
                i += 2;
            }
            "--labels" => {
                labels_path = args.get(i + 1).cloned();
                i += 2;
            }
            "--cpa" => {
                let m = args.get(i + 1).map(|s| s.as_str()).unwrap_or("aes");
                cpa_model = match m {
                    "none" | "off" => None,
                    "xor" => Some(CpaModel::XorHw),
                    _ => Some(CpaModel::AesSboxHw),
                };
                i += 2;
            }
            "--byte" => {
                if let Some(v) = args.get(i + 1) {
                    target_byte = v.parse::<usize>().unwrap_or(0);
                }
                i += 2;
            }
            "--sarif" => {
                sarif_out = args.get(i + 1).cloned();
                i += 2;
            }
            "--html" => {
                html_out = args.get(i + 1).cloned();
                i += 2;
            }
            "--json" => {
                json_out = args.get(i + 1).cloned();
                i += 2;
            }
            "--fips-gate" => {
                fips_gate = true;
                i += 1;
            }
            "--expect-fail" => {
                expect_fail = true;
                i += 1;
            }
            other if !other.starts_with('-') && input_path.is_none() => {
                input_path = Some(other.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let (ds, source_name, known_key) = if let Some(path) = input_path {
        let raw = fs::read(&path)?;
        let ext_labels = if let Some(lp) = &labels_path {
            Some(parse_tvla_labels(&fs::read_to_string(lp)?))
        } else {
            None
        };
        let ds = auto_parse_traces(&raw, &path, ext_labels.as_deref(), None)?;
        (ds, path, None)
    } else {
        let kind = demo_kind.unwrap_or(LabFixtureKind::HardenedDom2Trs);
        let (raw, labels, pts, key, fname) = generate_lab_trace_fixture(kind, 600, 48, 0x3400);
        let ds = auto_parse_traces(&raw, fname, Some(&labels), Some(&pts))?;
        (ds, fname.to_string(), Some(key))
    };

    let rep = analyze_trace_dataset(&ds, &source_name, cpa_model, target_byte, known_key)?;
    println!("================================================================================");
    println!(
        " thermo_sim v{} Real Hardware Trace Side-Channel Audit ({})",
        rep.tool_version,
        rep.format.as_str().to_uppercase()
    );
    println!("================================================================================");
    println!(
        "  Source        : {} ({}, {} traces [{}F/{}R] x {} samples)",
        rep.source_name,
        rep.sample_dtype,
        rep.num_traces,
        rep.fixed_traces,
        rep.random_traces,
        rep.num_samples
    );
    println!(
        "  1st-Order TVLA: max |t1| = {:.3} @ sample {} -> {}",
        rep.max_abs_t1,
        rep.peak_t1_sample,
        if rep.order1_pass {
            "PASS (< 4.5)"
        } else {
            "FAIL (>= 4.5)"
        }
    );
    println!(
        "  2nd-Order TVLA: max |t2_uni| = {:.3}, max |t2_biv| = {:.3} @ bin ({},{}) -> {}",
        rep.max_abs_t2_uni,
        rep.max_abs_t2_biv,
        rep.peak_t2_pair.0,
        rep.peak_t2_pair.1,
        if rep.order2_pass {
            "PASS (< 4.5)"
        } else {
            "FAIL (>= 4.5)"
        }
    );
    println!(
        "  Leakage Peak  : max SNR = {:.4} (@ s={}) | max NICV = {:.4} (@ s={})",
        rep.max_snr, rep.peak_snr_sample, rep.max_nicv, rep.peak_nicv_sample
    );
    if let Some(cpa) = &rep.cpa {
        println!(
            "  Pearson CPA   : model={} best_key=0x{:02X} |r|={:.4} (2nd={:.4}, margin={:.2}x @ s={})",
            cpa.model,
            cpa.best_key_byte,
            cpa.best_abs_r,
            cpa.second_best_abs_r,
            cpa.margin_ratio,
            cpa.peak_sample
        );
    }
    println!(
        "  Overall Gate  : {} | HMAC-SHA256={}",
        if rep.overall_pass { "PASS" } else { "FAIL" },
        &rep.hmac_sha256_seal[..16]
    );

    if let Some(p) = sarif_out {
        fs::write(&p, trace_audit_to_sarif(&rep))?;
        println!("  [+] Wrote SARIF v2.1.0 report to {p}");
    }
    if let Some(p) = html_out {
        fs::write(&p, trace_audit_to_html(&rep))?;
        println!("  [+] Wrote HTML compliance certificate to {p}");
    }
    if let Some(p) = json_out {
        fs::write(&p, trace_audit_to_json(&rep))?;
        println!("  [+] Wrote JSON report to {p}");
    }

    if fips_gate && !rep.overall_pass {
        return Err(format!(
            "FIPS 140-3 real-trace gate FAILED on {} (|t1|={:.2}, |t2_biv|={:.2})",
            rep.source_name, rep.max_abs_t1, rep.max_abs_t2_biv
        )
        .into());
    }
    if expect_fail && rep.overall_pass {
        return Err(format!(
            "Expected leakage failure on {}, but trace passed TVLA",
            rep.source_name
        )
        .into());
    }
    Ok(())
}

fn elaborate_with_yosys(
    paths: &[String],
    top: Option<&str>,
) -> Result<String, Box<dyn std::error::Error>> {
    let tmp_out = std::env::temp_dir().join(format!("thermo_yosys_elab_{}.v", std::process::id()));
    let mut script = String::new();
    for p in paths {
        let norm = p.replace('\\', "/");
        script.push_str(&format!("read_verilog -sv {norm}; "));
    }
    if let Some(t) = top {
        script.push_str(&format!("synth -top {t} -flatten; "));
    } else {
        script.push_str("hierarchy -auto-top; synth -flatten; ");
    }
    let out_norm = tmp_out.to_string_lossy().replace('\\', "/");
    script.push_str(&format!(
        "opt_clean -purge; write_verilog -noattr -noexpr {out_norm}"
    ));
    let output = Command::new("yosys").args(["-q", "-p", &script]).output();
    let out = match output {
        Ok(o) => o,
        Err(e) => {
            return Err(format!(
                "--yosys requested, but failed to execute `yosys` in PATH ({e}). Install OSS CAD Suite / Yosys or omit --yosys to use the built-in zero-dep SV/Verilog parser."
            )
            .into());
        }
    };
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(format!("Yosys elaboration failed:\n{stdout}\n{stderr}").into());
    }
    let elab = fs::read_to_string(&tmp_out)?;
    let _ = fs::remove_file(&tmp_out);
    Ok(elab)
}

pub fn run_probe_verify(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut netlist_paths: Vec<String> = Vec::new();
    let mut demo_preset: u32 = 1; // dom_5nm_synth.v
    let mut order: u8 = 1;
    let mut check_transitions = false;
    let mut use_yosys = false;
    let mut top_module: Option<String> = None;
    let mut sarif_out: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut expect_pass = false;
    let mut expect_fail = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => {
                let d = args.get(i + 1).map(|s| s.as_str()).unwrap_or("dom");
                demo_preset = match d {
                    "naive" | "0" => 0,
                    "dom" | "1" => 1,
                    "keccak-unmasked" | "2" => 2,
                    "keccak-dom" | "3" => 3,
                    "transition-leak" | "4" => 4,
                    "transition-safe" | "5" => 5,
                    "hier" | "opentitan-hier" | "6" => 6,
                    "sky130" | "sky130-unreg" | "7" => 7,
                    "sv-dom" | "8" => 8,
                    "sv-unreg" | "9" => 9,
                    _ => 3,
                };
                i += 2;
            }
            "--order" => {
                if let Some(v) = args.get(i + 1) {
                    order = v.parse::<u8>().unwrap_or(1).clamp(1, 2);
                }
                i += 2;
            }
            "--transitions" => {
                check_transitions = true;
                i += 1;
            }
            "--yosys" => {
                use_yosys = true;
                i += 1;
            }
            "--top" => {
                top_module = args.get(i + 1).cloned();
                i += 2;
            }
            "--sarif" => {
                sarif_out = args.get(i + 1).cloned();
                i += 2;
            }
            "--json" => {
                json_out = args.get(i + 1).cloned();
                i += 2;
            }
            "--expect-pass" => {
                expect_pass = true;
                i += 1;
            }
            "--expect-fail" => {
                expect_fail = true;
                i += 1;
            }
            other if !other.starts_with('-') => {
                netlist_paths.push(other.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let (src, label) = if !netlist_paths.is_empty() {
        if use_yosys {
            (
                elaborate_with_yosys(&netlist_paths, top_module.as_deref())?,
                format!("{} (yosys -sv elaborated)", netlist_paths.join(" + ")),
            )
        } else {
            let mut combined = String::new();
            for p in &netlist_paths {
                combined.push_str(&fs::read_to_string(p)?);
                combined.push('\n');
            }
            (combined, netlist_paths.join(" + "))
        }
    } else {
        let (fname, sample) = sample_5nm_liberty_netlist(demo_preset);
        (sample.to_string(), fname.to_string())
    };

    let rep = verify_verilog_probing_security_with_options(
        &src,
        &ProbingOptions {
            order,
            check_transitions,
            top_module: if use_yosys { None } else { top_module },
        },
    )?;
    println!("================================================================================");
    println!(
        " thermo_sim v{} Static Glitch{} Robust Probing Verifier (d={})",
        env!("CARGO_PKG_VERSION"),
        if check_transitions {
            " + 2-Cycle Transition"
        } else {
            "-Extended"
        },
        rep.order_checked
    );
    println!("================================================================================");
    println!(
        "  Netlist       : {} (module={}, parser={})",
        label, rep.module_name, rep.parser_mode
    );
    println!(
        "  Circuit Stats : {} gates | {} DFF barriers | {} secrets | {} fresh mask bits",
        rep.total_gates, rep.total_registers, rep.secret_variables, rep.fresh_mask_bits
    );
    println!(
        "  Probes Checked: {} unique glitch cones | {} d=2 pairs | {} 2-cycle transitions | max TVD = {:.4}",
        rep.cones_checked, rep.pairs_checked, rep.transitions_checked, rep.max_tvd
    );
    println!(
        "  Verdict       : {}",
        if rep.probing_secure {
            "PROVEN ROBUST PROBING SECURE (PASS)"
        } else {
            "GLITCH / TRANSITION PROBING LEAKAGE DETECTED (FAIL)"
        }
    );
    for f in rep.findings.iter().take(6) {
        println!("    [LEAK d={}] {}", f.order, f.reason);
    }

    if let Some(p) = sarif_out {
        fs::write(&p, probing_report_to_sarif(&rep, &label))?;
        println!("  [+] Wrote SARIF v2.1.0 probing report to {p}");
    }
    if let Some(p) = json_out {
        fs::write(&p, probing_report_to_json(&rep))?;
        println!("  [+] Wrote JSON probing report to {p}");
    }

    if expect_pass && !rep.probing_secure {
        return Err(format!(
            "Static d={} probing verification FAILED on {} (max TVD={:.3})",
            rep.order_checked, label, rep.max_tvd
        )
        .into());
    }
    if expect_fail && rep.probing_secure {
        return Err(format!(
            "Expected static d={} probing failure on {}, but circuit passed!",
            rep.order_checked, label
        )
        .into());
    }
    Ok(())
}

pub fn run_probe_fix(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut netlist_paths: Vec<String> = Vec::new();
    let mut demo_kind = "naive";
    let mut top_module: Option<String> = None;
    let mut out_verilog: Option<String> = None;
    let mut out_miter: Option<String> = None;
    let mut out_diff: Option<String> = None;
    let mut out_json: Option<String> = None;
    let mut fix_transitions = false;
    let mut use_yosys = false;
    let mut trans_mode = TransitionFixMode::Split;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => {
                demo_kind = args.get(i + 1).map(|s| s.as_str()).unwrap_or("naive");
                i += 2;
            }
            "--top" => {
                top_module = args.get(i + 1).cloned();
                i += 2;
            }
            "--transitions" => {
                fix_transitions = true;
                i += 1;
            }
            "--trans-mode" => {
                let m = args.get(i + 1).map(|s| s.as_str()).unwrap_or("split");
                trans_mode = match m {
                    "remask" | "prng" => TransitionFixMode::Remask,
                    _ => TransitionFixMode::Split,
                };
                fix_transitions = true;
                i += 2;
            }
            "--yosys" => {
                use_yosys = true;
                i += 1;
            }
            "--out" | "-o" => {
                out_verilog = args.get(i + 1).cloned();
                i += 2;
            }
            "--emit-miter" => {
                out_miter = args.get(i + 1).cloned();
                i += 2;
            }
            "--diff" | "--patch" => {
                out_diff = args.get(i + 1).cloned();
                i += 2;
            }
            "--json" => {
                out_json = args.get(i + 1).cloned();
                i += 2;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: thermo probe-fix <leaky.v|.sv> [sub.v ...] [--transitions] [--trans-mode split|remask] [--yosys] [--top <mod>] [--out <fixed.v>] [--emit-miter <sat.v>] [--diff <fix.patch>] [--json <rep.json>] [--demo naive|sky130|opentitan|transition-leak|sv-unreg]"
                );
                return Ok(());
            }
            other if !other.starts_with('-') => {
                netlist_paths.push(other.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let (src, label) = if !netlist_paths.is_empty() {
        if use_yosys {
            (
                elaborate_with_yosys(&netlist_paths, top_module.as_deref())?,
                format!("{} (yosys -sv elaborated)", netlist_paths.join(" + ")),
            )
        } else {
            let mut combined = String::new();
            for p in &netlist_paths {
                combined.push_str(&fs::read_to_string(p)?);
                combined.push('\n');
            }
            (combined, netlist_paths.join(" + "))
        }
    } else {
        match demo_kind {
            "sky130" => {
                let (f, s) = sample_5nm_liberty_netlist(7);
                (s.to_string(), f.to_string())
            }
            "transition-leak" => {
                fix_transitions = true;
                let (f, s) = sample_5nm_liberty_netlist(4);
                (s.to_string(), f.to_string())
            }
            "sv-unreg" => {
                let (f, s) = sample_5nm_liberty_netlist(9);
                (s.to_string(), f.to_string())
            }
            "opentitan" => (
                thermo_formal::formal::opentitan_aes_dom_rtl::emit_opentitan_aes_dom_gf2p4_unreg_verilog(),
                "opentitan_aes_dom_gf2p4_unreg.v".to_string(),
            ),
            _ => {
                let (f, s) = sample_5nm_liberty_netlist(0);
                (s.to_string(), f.to_string())
            }
        }
    };

    let rep = auto_fix_verilog_with_options(
        &src,
        &ProbeFixOptions {
            fix_transitions,
            trans_mode,
        },
    )?;
    println!("================================================================================");
    println!(
        " thermo_sim v{} Verified Multi-PDK Auto-Barrier & Transition Repair (`probe-fix`)",
        env!("CARGO_PKG_VERSION")
    );
    println!("================================================================================");
    println!(
        "  Input Netlist  : {} (module={}, PDK={})",
        label, rep.module_name, rep.parser_mode
    );
    println!(
        "  Before Repair  : max TVD = {:.4} ({} leaky wires)",
        rep.before_max_tvd, rep.before_leaking_wires
    );
    println!(
        "  Barriers Added : {} glitch barrier(s) + {} balance DFF(s) ({} reassociated mask XORs)",
        rep.inserted_barriers, rep.balanced_delay_dffs, rep.reassociated_mask_xors
    );
    if fix_transitions {
        println!(
            "  Transitions Fix: {} DFF(s) repaired (mode={})",
            rep.transition_dffs_repaired, rep.transition_mode
        );
    }
    println!(
        "  After Repair   : max TVD = {:.4} ({} leaky wires) | Certified Secure = {}",
        rep.after_max_tvd,
        rep.after_leaking_wires,
        if rep.certified_secure { "PASS" } else { "FAIL" }
    );

    if let Some(p) = out_verilog {
        if let Some(parent) = std::path::Path::new(&p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&p, &rep.fixed_verilog)?;
        println!("  [+] Wrote repaired Verilog to {p}");
    }
    if let Some(p) = out_miter {
        if let Some(parent) = std::path::Path::new(&p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&p, &rep.sat_miter_verilog)?;
        println!("  [+] Wrote Yosys SAT equivalence miter to {p}");
    }
    if let Some(p) = out_diff {
        if let Some(parent) = std::path::Path::new(&p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&p, &rep.unified_diff)?;
        println!(
            "  [+] Wrote unified diff patch ({} bytes) to {p}",
            rep.unified_diff.len()
        );
    }
    if let Some(p) = out_json {
        if let Some(parent) = std::path::Path::new(&p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&p, probe_fix_report_to_json(&rep))?;
        println!("  [+] Wrote JSON repair report to {p}");
    }
    if !rep.certified_secure {
        return Err(format!(
            "probe-fix could not certify TVD=0 on {} (after_max_tvd={:.4})",
            label, rep.after_max_tvd
        )
        .into());
    }
    Ok(())
}

pub fn run_synthesis_audit(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut positional: Vec<String> = Vec::new();
    let mut demo_preset: u32 = 0;
    let mut order: u8 = 1;
    let mut check_transitions = false;
    let mut fix_keep = false;
    let mut vendor = SynthVendor::YosysVivado;
    let mut top_module: Option<String> = None;
    let mut out_kept: Option<String> = None;
    let mut out_diff: Option<String> = None;
    let mut out_tcl: Option<String> = None;
    let mut out_sarif: Option<String> = None;
    let mut out_json: Option<String> = None;
    let mut out_md: Option<String> = None;
    let mut expect_pass = false;
    let mut expect_sabotage = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => {
                let d = args.get(i + 1).map(|s| s.as_str()).unwrap_or("sabotage");
                demo_preset = match d {
                    "sabotage" | "0" => 0,
                    "kept" | "pass" | "1" => 1,
                    "sky130" | "2" => 2,
                    _ => 0,
                };
                i += 2;
            }
            "--order" => {
                if let Some(v) = args.get(i + 1) {
                    order = v.parse::<u8>().unwrap_or(1).clamp(1, 2);
                }
                i += 2;
            }
            "--transitions" => {
                check_transitions = true;
                i += 1;
            }
            "--fix-keep" => {
                fix_keep = true;
                i += 1;
            }
            "--vendor" => {
                if let Some(v) = args.get(i + 1) {
                    vendor = SynthVendor::from_slug(v);
                }
                i += 2;
            }
            "--top" => {
                top_module = args.get(i + 1).cloned();
                i += 2;
            }
            "--out" | "-o" => {
                out_kept = args.get(i + 1).cloned();
                fix_keep = true;
                i += 2;
            }
            "--diff" | "--patch" => {
                out_diff = args.get(i + 1).cloned();
                fix_keep = true;
                i += 2;
            }
            "--tcl" => {
                out_tcl = args.get(i + 1).cloned();
                fix_keep = true;
                i += 2;
            }
            "--sarif" => {
                out_sarif = args.get(i + 1).cloned();
                i += 2;
            }
            "--json" => {
                out_json = args.get(i + 1).cloned();
                i += 2;
            }
            "--markdown" | "--md" => {
                out_md = args.get(i + 1).cloned();
                i += 2;
            }
            "--expect-pass" => {
                expect_pass = true;
                i += 1;
            }
            "--expect-sabotage" => {
                expect_sabotage = true;
                i += 1;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: thermo synthesis-audit <rtl.v|.sv> <post_synth.v> [--transitions] [--order 1|2] [--top <mod>] [--fix-keep] [--vendor yosys|vivado|quartus|all] [--out <kept.v>] [--diff <keep.patch>] [--tcl <keep.tcl>] [--sarif <out.sarif>] [--json <out.json>] [--markdown <out.md>] [--demo sabotage|kept|sky130] [--expect-pass|--expect-sabotage]"
                );
                return Ok(());
            }
            other if !other.starts_with('-') => {
                positional.push(other.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let (rtl_src, synth_src, rtl_label, synth_label) = if positional.len() >= 2 {
        (
            fs::read_to_string(&positional[0])?,
            fs::read_to_string(&positional[1])?,
            positional[0].clone(),
            positional[1].clone(),
        )
    } else {
        let (lbl, rtl, synth) = sample_synthesis_audit_pair(demo_preset);
        (
            rtl.to_string(),
            synth.to_string(),
            format!("demo_rtl ({lbl})"),
            format!("demo_post_synth ({lbl})"),
        )
    };

    let rep = run_synthesis_sabotage_audit(
        &rtl_src,
        &synth_src,
        &SynthesisAuditOptions {
            order,
            check_transitions,
            vendor,
            generate_fix_keep: fix_keep,
            top_module,
        },
    )?;

    println!("================================================================================");
    println!(
        " thermo_sim v{} Post-Synthesis Optimizer-Sabotage Auditor (`synthesis-audit`)",
        env!("CARGO_PKG_VERSION")
    );
    println!("================================================================================");
    println!(
        "  RTL Input     : {} (module={}, {} gates, {} DFFs, max TVD={:.4} -> {})",
        rtl_label,
        rep.module_name,
        rep.rtl_gates,
        rep.rtl_registers,
        rep.rtl_max_tvd,
        if rep.rtl_secure { "PASS" } else { "FAIL" }
    );
    println!(
        "  Post-Synth    : {} (parser={}, {} gates, {} DFFs, max TVD={:.4} -> {})",
        synth_label,
        rep.synth_parser_mode,
        rep.synth_gates,
        rep.synth_registers,
        rep.synth_max_tvd,
        if rep.synth_secure { "PASS" } else { "FAIL" }
    );
    println!("  Diagnosis     : {}", rep.root_cause_summary);
    for c in &rep.sabotage_classes {
        println!("    [SABOTAGE {}] {}", c.code(), c.description());
    }
    for f in rep.synth_findings.iter().take(6) {
        println!("    [LEAK d={}] {}", f.order, f.reason);
    }

    let write_with_dir = |path: &str, content: &str| -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = std::path::Path::new(path).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)?;
        Ok(())
    };

    if let Some(p) = out_kept {
        write_with_dir(&p, &rep.hardened_rtl)?;
        println!(
            "  [+] Wrote `(* keep_hierarchy *)` hardened RTL ({} protected barriers/wires, vendor={}) to {p}",
            rep.protected_barriers_count, rep.vendor
        );
    }
    if let Some(p) = out_diff {
        write_with_dir(&p, &rep.unified_diff)?;
        println!(
            "  [+] Wrote unified diff patch ({} bytes) to {p}",
            rep.unified_diff.len()
        );
    }
    if let Some(p) = out_tcl {
        write_with_dir(&p, &rep.tcl_constraints)?;
        println!("  [+] Wrote EDA Tcl constraints ({}) to {p}", rep.vendor);
    }
    if let Some(p) = out_sarif {
        write_with_dir(
            &p,
            &synthesis_audit_to_sarif(&rep, &rtl_label, &synth_label),
        )?;
        println!("  [+] Wrote SARIF v2.1.0 synthesis-audit report to {p}");
    }
    if let Some(p) = out_json {
        write_with_dir(&p, &synthesis_audit_to_json(&rep))?;
        println!("  [+] Wrote JSON synthesis-audit report to {p}");
    }
    if let Some(p) = out_md {
        write_with_dir(&p, &synthesis_audit_to_markdown(&rep))?;
        println!("  [+] Wrote Markdown synthesis-audit report to {p}");
    }

    if expect_pass && !rep.audit_pass {
        return Err(format!("Synthesis audit FAILED: {}", rep.root_cause_summary).into());
    }
    if expect_sabotage && !rep.sabotage_detected {
        return Err(format!(
            "Expected post-synthesis sabotage on {}, but none was detected!",
            synth_label
        )
        .into());
    }
    Ok(())
}
