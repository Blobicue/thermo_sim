//! `thermo sec-audit` & `thermo fault-inject` CLI commands (`v3.1.0`):
//! - 1st & 2nd-Order Multivariate VCD TVLA
//! - Gate-Level Fault Injection Campaign (bit-exact & post-synthesis `iverilog` log verification)
//! - SARIF v2.1.0, Standalone HTML Compliance Certificate, JSON & GitHub Actions outputs.

use std::fs;
use thermo_sim::sec_audit::{
    audit_external_vcd_and_fi, export_sec_audit_html, export_sec_audit_json,
    export_sec_audit_sarif, parse_gate_fi_log, run_fault_injection_campaign,
    run_security_audit_sdk,
};
use thermo_sim::vcd_tvla::{VcdTvlaConfig, parse_tvla_labels};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut vcd_path: Option<String> = None;
    let mut labels_path: Option<String> = None;
    let mut scope: Option<String> = None;
    let mut rtl_file = "artifacts/foundry/dom_tmr_sec_and.v".to_string();
    let mut target_name = "dom_tmr_sec_and".to_string();
    let mut period_ps: u64 = 10_000;
    let mut offset_ps: u64 = 0;
    let mut bins: usize = 8;
    let mut order: u8 = 2;
    let mut tier: usize = 2;
    let mut cycles: usize = 800;
    let mut fi_injections: usize = 256;
    let mut fi_log_path: Option<String> = None;
    let mut sarif_out: Option<String> = None;
    let mut html_out: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut gh_output: Option<String> = None;
    let mut fips_gate = false;
    let mut print_json = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => i += 1,
            "--fips-gate" => {
                fips_gate = true;
                i += 1;
            }
            "--print-json" => {
                print_json = true;
                i += 1;
            }
            "--vcd" if i + 1 < args.len() => {
                vcd_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--labels" if i + 1 < args.len() => {
                labels_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--scope" if i + 1 < args.len() => {
                scope = Some(args[i + 1].clone());
                i += 2;
            }
            "--rtl" if i + 1 < args.len() => {
                rtl_file = args[i + 1].clone();
                i += 2;
            }
            "--target" if i + 1 < args.len() => {
                target_name = args[i + 1].clone();
                i += 2;
            }
            "--period-ps" if i + 1 < args.len() => {
                period_ps = args[i + 1].parse().unwrap_or(10_000);
                i += 2;
            }
            "--offset-ps" if i + 1 < args.len() => {
                offset_ps = args[i + 1].parse().unwrap_or(0);
                i += 2;
            }
            "--bins" if i + 1 < args.len() => {
                bins = args[i + 1].parse().unwrap_or(8);
                i += 2;
            }
            "--order" if i + 1 < args.len() => {
                order = args[i + 1].parse().unwrap_or(2);
                i += 2;
            }
            "--tier" if i + 1 < args.len() => {
                tier = args[i + 1].parse().unwrap_or(2);
                i += 2;
            }
            "--cycles" if i + 1 < args.len() => {
                cycles = args[i + 1].parse().unwrap_or(800);
                i += 2;
            }
            "--fi-injections" if i + 1 < args.len() => {
                fi_injections = args[i + 1].parse().unwrap_or(256);
                i += 2;
            }
            "--fi-log" if i + 1 < args.len() => {
                fi_log_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--sarif" if i + 1 < args.len() => {
                sarif_out = Some(args[i + 1].clone());
                i += 2;
            }
            "--html" if i + 1 < args.len() => {
                html_out = Some(args[i + 1].clone());
                i += 2;
            }
            "--json" if i + 1 < args.len() => {
                json_out = Some(args[i + 1].clone());
                i += 2;
            }
            "--github-output" if i + 1 < args.len() => {
                gh_output = Some(args[i + 1].clone());
                i += 2;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: thermo sec-audit [--demo | --vcd <file> --labels <file>] [--order 1|2] [--tier 0|1|2] [--fi-log <log>] [--sarif <out.sarif>] [--html <out.html>] [--json <out.json>] [--fips-gate]"
                );
                return Ok(());
            }
            other => {
                return Err(format!("Unknown sec-audit flag: {}", other).into());
            }
        }
    }

    let external_fi = if let Some(ref lp) = fi_log_path {
        let log = fs::read_to_string(lp)?;
        let parsed = parse_gate_fi_log(&log);
        if parsed.len() >= 2 {
            Some((parsed[0].clone(), parsed[1].clone()))
        } else {
            return Err(format!("Expected >= 2 GATE_FI_RESULT entries in {}", lp).into());
        }
    } else {
        None
    };

    let cert = if let Some(ref vp) = vcd_path {
        let lp = labels_path
            .as_ref()
            .ok_or("--labels <path> is required when --vcd <path> is provided")?;
        let vcd_text = fs::read_to_string(vp)?;
        let lbl_text = fs::read_to_string(lp)?;
        let labels = parse_tvla_labels(&lbl_text);
        let cfg = VcdTvlaConfig {
            period_units: period_ps,
            start_offset_units: offset_ps,
            bins_per_cycle: bins,
            scope_filter: scope,
        };
        audit_external_vcd_and_fi(
            &target_name,
            &rtl_file,
            &vcd_text,
            &labels,
            &cfg,
            order,
            external_fi,
        )?
    } else {
        let mut c = run_security_audit_sdk(tier, order, cycles, fi_injections)?;
        if let Some((u, h)) = external_fi {
            c.fi_unshielded = u;
            c.fi_hardened = h;
        }
        c
    };

    if let Some(ref p) = sarif_out {
        if let Some(parent) = std::path::Path::new(p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(p, export_sec_audit_sarif(&cert))?;
    }
    if let Some(ref p) = html_out {
        if let Some(parent) = std::path::Path::new(p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(p, export_sec_audit_html(&cert))?;
    }
    if let Some(ref p) = json_out {
        if let Some(parent) = std::path::Path::new(p).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(p, export_sec_audit_json(&cert))?;
    }
    if let Some(ref p) = gh_output {
        use std::io::Write as _;
        let mut f = fs::OpenOptions::new().create(true).append(true).open(p)?;
        writeln!(f, "pass={}", cert.overall_pass)?;
        writeln!(f, "max-t1={:.3}", cert.tvla_order1.max_abs_t)?;
        writeln!(f, "max-t2={:.3}", cert.tvla_order2.max_abs_t2_biv)?;
        writeln!(f, "fi-sdc-rate={:.2}", cert.fi_hardened.sdc_rate_pct)?;
        writeln!(f, "fi-fdr-rate={:.2}", cert.fi_hardened.fdr_pct)?;
        if let Some(ref sp) = sarif_out {
            writeln!(f, "sarif-path={}", sp)?;
        }
        if let Some(ref hp) = html_out {
            writeln!(f, "html-path={}", hp)?;
        }
        if let Some(ref jp) = json_out {
            writeln!(f, "json-path={}", jp)?;
        }
    }

    if print_json {
        println!("{}", export_sec_audit_json(&cert));
    } else {
        println!(
            "========================================================================================"
        );
        println!(
            "  THERMO_SIM v{} — HARDWARE SECURITY VERIFICATION SDK (1st+2nd TVLA + Gate-FI + SARIF)",
            cert.tool_version
        );
        println!(
            "========================================================================================"
        );
        println!(
            "  Target : {} ({}) | Order: {} | Verdict: {}",
            cert.target_name,
            cert.rtl_file,
            cert.tvla_order_checked,
            if cert.overall_pass {
                "PASS (FIPS 140-3)"
            } else {
                "FAIL (LEAK/FAULT)"
            }
        );
        println!(
            "  TVLA-1 : max |t1| = {:6.2} (limit 4.5, bin {}) | glitches = {} | {}",
            cert.tvla_order1.max_abs_t,
            cert.tvla_order1.peak_bin,
            cert.tvla_order1.glitch_toggles,
            if cert.tvla_order1.fips_pass {
                "PASS"
            } else {
                "FAIL"
            }
        );
        println!(
            "  TVLA-2 : max |t2| = {:6.2} biv @ ({},{}) | uni = {:5.2} | {}",
            cert.tvla_order2.max_abs_t2_biv,
            cert.tvla_order2.peak_pair.0,
            cert.tvla_order2.peak_pair.1,
            cert.tvla_order2.max_abs_t2_uni,
            if cert.tvla_order2.fips_order2_pass {
                "PASS"
            } else {
                "FAIL"
            }
        );
        for t in &cert.three_tier_tvla {
            println!(
                "    - {:<48} | |t1|={:5.2} ({}) | |t2|={:5.2} ({})",
                t.tier_label,
                t.max_abs_t1,
                if t.order1_pass { "PASS" } else { "FAIL" },
                t.max_abs_t2_biv,
                if t.order2_pass { "PASS" } else { "FAIL" },
            );
        }
        println!(
            "  FI Unsh: {} -> SDC={}/{} ({:.1}%), FDR={:.1}% [FAIL]",
            cert.fi_unshielded.design_name,
            cert.fi_unshielded.silent_data_corruptions,
            cert.fi_unshielded.total_faults,
            cert.fi_unshielded.sdc_rate_pct,
            cert.fi_unshielded.fdr_pct
        );
        println!(
            "  FI Hard: {} -> SDC={}/{} ({:.1}%), FDR={:.1}% [{}]",
            cert.fi_hardened.design_name,
            cert.fi_hardened.silent_data_corruptions,
            cert.fi_hardened.total_faults,
            cert.fi_hardened.sdc_rate_pct,
            cert.fi_hardened.fdr_pct,
            if cert.fi_hardened.fips_fi_pass {
                "PASS"
            } else {
                "FAIL"
            }
        );
        println!(
            "  HMAC   : {} ({})",
            cert.hmac_sha256_seal, cert.signing_key_source
        );
        if let Some(ref p) = sarif_out {
            println!("  SARIF  : wrote {}", p);
        }
        if let Some(ref p) = html_out {
            println!("  HTML   : wrote {}", p);
        }
        if let Some(ref p) = json_out {
            println!("  JSON   : wrote {}", p);
        }
        println!(
            "========================================================================================"
        );
    }

    if fips_gate && !cert.overall_pass {
        return Err(format!(
            "FIPS 140-3 security gate FAILED for {} (|t1|={:.2}, |t2|={:.2}, FI SDC={})",
            cert.target_name,
            cert.tvla_order1.max_abs_t,
            cert.tvla_order2.max_abs_t2_biv,
            cert.fi_hardened.silent_data_corruptions
        )
        .into());
    }
    Ok(())
}

pub fn run_fault_inject(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut parse_log: Option<String> = None;
    let mut count: usize = 512;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo" => i += 1,
            "--parse-log" if i + 1 < args.len() => {
                parse_log = Some(args[i + 1].clone());
                i += 2;
            }
            "--injections" if i + 1 < args.len() => {
                count = args[i + 1].parse().unwrap_or(512);
                i += 2;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: thermo fault-inject [--demo [--injections N] | --parse-log <iverilog_fi.log>]"
                );
                return Ok(());
            }
            other => {
                return Err(format!("Unknown fault-inject flag: {}", other).into());
            }
        }
    }

    let (unsh, hard) = if let Some(ref lp) = parse_log {
        let log = fs::read_to_string(lp)?;
        let res = parse_gate_fi_log(&log);
        if res.len() < 2 {
            return Err(format!("Expected >= 2 GATE_FI_RESULT lines in {}", lp).into());
        }
        (res[0].clone(), res[1].clone())
    } else {
        run_fault_injection_campaign(count, 3100)
    };

    println!(
        "========================================================================================"
    );
    println!("  THERMO_SIM v3.1.0 — GATE-LEVEL FAULT INJECTION CAMPAIGN (Unshielded vs DOM+TMR)");
    println!(
        "========================================================================================"
    );
    println!(
        "  Unshielded : {:<34} | faults={:4} | SDC={:4} ({:5.1}%) | FDR={:5.1}% | FAIL",
        unsh.design_name,
        unsh.total_faults,
        unsh.silent_data_corruptions,
        unsh.sdc_rate_pct,
        unsh.fdr_pct
    );
    println!(
        "  Hardened   : {:<34} | faults={:4} | SDC={:4} ({:5.1}%) | FDR={:5.1}% | {}",
        hard.design_name,
        hard.total_faults,
        hard.silent_data_corruptions,
        hard.sdc_rate_pct,
        hard.fdr_pct,
        if hard.fips_fi_pass { "PASS" } else { "FAIL" }
    );
    println!(
        "========================================================================================"
    );

    if !hard.fips_fi_pass {
        return Err("Hardened DOM+TMR design failed fault-injection campaign".into());
    }
    Ok(())
}
