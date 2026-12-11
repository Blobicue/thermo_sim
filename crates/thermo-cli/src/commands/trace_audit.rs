//! `thermo trace-audit` & `thermo probe-verify` CLIs (`v3.4.0`).
//!
//! - `thermo trace-audit <file.npy|.trs|.csv> [--demo unprotected|dom1|dom2] [--labels <file>]
//!     [--cpa aes|xor] [--byte <0..15>] [--sarif <out>] [--html <out>] [--json <out>] [--fips-gate]`
//! - `thermo probe-verify <netlist.v> [--demo naive|dom|keccak-unmasked|keccak-dom] [--order 1|2]
//!     [--sarif <out>] [--json <out>] [--expect-pass|--expect-fail]`

use std::fs;
use thermo_formal::formal::probe_verifier::{
    probing_report_to_json, probing_report_to_sarif, sample_5nm_liberty_netlist,
    verify_verilog_probing_security,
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

pub fn run_probe_verify(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut netlist_path: Option<String> = None;
    let mut demo_preset: u32 = 1; // dom_5nm_synth.v
    let mut order: u8 = 1;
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
            other if !other.starts_with('-') && netlist_path.is_none() => {
                netlist_path = Some(other.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    let (src, label) = if let Some(path) = netlist_path {
        (fs::read_to_string(&path)?, path)
    } else {
        let (fname, sample) = sample_5nm_liberty_netlist(demo_preset);
        (sample.to_string(), fname.to_string())
    };

    let rep = verify_verilog_probing_security(&src, order)?;
    println!("================================================================================");
    println!(
        " thermo_sim v{} Static Glitch-Extended Robust Probing Verifier (d={})",
        env!("CARGO_PKG_VERSION"),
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
        "  Probes Checked: {} unique glitch cones | {} d=2 pairs | max TVD = {:.4}",
        rep.cones_checked, rep.pairs_checked, rep.max_tvd
    );
    println!(
        "  Verdict       : {}",
        if rep.probing_secure {
            "PROVEN ROBUST PROBING SECURE (PASS)"
        } else {
            "GLITCH PROBING LEAKAGE DETECTED (FAIL)"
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
