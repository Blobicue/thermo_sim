//! `thermo tvla-vcd` — External Gate-Level Delay-Annotated Glitch VCD TVLA CLI (`v3.0.0`).

use std::fs;
use thermo_sim::vcd_tvla::{
    TVLA_THRESHOLD, VcdTvlaConfig, analyze_vcd_tvla, parse_tvla_labels,
    synthesize_delay_glitch_vcd_sample, vcd_tvla_report_to_json,
};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut vcd_path: Option<String> = None;
    let mut labels_path: Option<String> = None;
    let mut period_units: u64 = 10_000;
    let mut offset_units: u64 = 0;
    let mut bins: usize = 16;
    let mut scope: Option<String> = None;
    let mut expect_pass = false;
    let mut expect_fail = false;
    let mut json_out = false;
    let mut demo_ab = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--labels" if i + 1 < args.len() => {
                labels_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--period-ps" | "--period" if i + 1 < args.len() => {
                period_units = args[i + 1].parse().unwrap_or(10_000);
                i += 2;
            }
            "--offset-ps" | "--offset" if i + 1 < args.len() => {
                offset_units = args[i + 1].parse().unwrap_or(0);
                i += 2;
            }
            "--bins" if i + 1 < args.len() => {
                bins = args[i + 1].parse().unwrap_or(16);
                i += 2;
            }
            "--scope" if i + 1 < args.len() => {
                scope = Some(args[i + 1].clone());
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
            "--demo" => {
                demo_ab = true;
                i += 1;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: thermo tvla-vcd [<sim.vcd> --labels <file> | --demo] [--period-ps 10000] [--offset-ps 0] [--bins 16] [--scope <dut>] [--expect-pass | --expect-fail] [--json]"
                );
                return Ok(());
            }
            s if !s.starts_with('-') && vcd_path.is_none() => {
                vcd_path = Some(s.to_string());
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    if demo_ab || vcd_path.is_none() {
        let (v_naive, lbls) = synthesize_delay_glitch_vcd_sample(false, 800, 42);
        let (v_dom, lbls2) = synthesize_delay_glitch_vcd_sample(true, 800, 42);
        let cfg = VcdTvlaConfig {
            period_units: 1000,
            start_offset_units: 0,
            bins_per_cycle: 16,
            scope_filter: Some("dut".into()),
        };
        let rn = analyze_vcd_tvla(&v_naive, &lbls, &cfg)?;
        let rd = analyze_vcd_tvla(&v_dom, &lbls2, &cfg)?;
        println!(
            "===================================================================================="
        );
        println!("  THERMO_SIM v3.0.0 — GATE-LEVEL DELAY-ANNOTATED GLITCH VCD TVLA A/B DEMO");
        println!(
            "===================================================================================="
        );
        println!(
            "  Naive Unreg Masked : max |t| = {:6.2} (limit {:.1}) | glitch toggles = {:5} | {}",
            rn.max_abs_t,
            TVLA_THRESHOLD,
            rn.glitch_toggles,
            if rn.fips_pass { "PASS" } else { "LEAK (FAIL)" }
        );
        println!(
            "  DOM-Registered 5nm : max |t| = {:6.2} (limit {:.1}) | glitch toggles = {:5} | {}",
            rd.max_abs_t,
            TVLA_THRESHOLD,
            rd.glitch_toggles,
            if rd.fips_pass {
                "SAFE (PASS)"
            } else {
                "LEAK (FAIL)"
            }
        );
        println!(
            "===================================================================================="
        );
        return Ok(());
    }

    let vcd_file = vcd_path.unwrap();
    let vcd_text = fs::read_to_string(&vcd_file)?;
    let lbl_file =
        labels_path.ok_or("missing --labels <fixed_random_labels.txt> argument for VCD TVLA")?;
    let labels = parse_tvla_labels(&fs::read_to_string(&lbl_file)?);

    let cfg = VcdTvlaConfig {
        period_units,
        start_offset_units: offset_units,
        bins_per_cycle: bins,
        scope_filter: scope.clone(),
    };
    let rep = analyze_vcd_tvla(&vcd_text, &labels, &cfg)?;

    if json_out {
        println!(
            "{}",
            vcd_tvla_report_to_json(&rep, scope.as_deref().unwrap_or(&vcd_file))
        );
    } else {
        println!(
            "TVLA-VCD [scope={}]: cycles={} ({}F/{}R) | signals={} | toggles={} (glitches={}) | max |t| = {:.2} (limit {:.1}) -> {}",
            scope.as_deref().unwrap_or("all"),
            rep.num_cycles,
            rep.fixed_cycles,
            rep.random_cycles,
            rep.signals_tracked,
            rep.total_toggles,
            rep.glitch_toggles,
            rep.max_abs_t,
            TVLA_THRESHOLD,
            if rep.fips_pass {
                "FIPS 140-3 PASS"
            } else {
                "LEAK DETECTED (FAIL)"
            }
        );
    }

    if expect_pass && !rep.fips_pass {
        return Err(format!(
            "FAIL-CLOSED: expected TVLA PASS (<4.5) on {}, got max |t| = {:.2}",
            scope.as_deref().unwrap_or(&vcd_file),
            rep.max_abs_t
        )
        .into());
    }
    if expect_fail && rep.fips_pass {
        return Err(format!(
            "FAIL-CLOSED: expected glitch TVLA LEAK (>4.5) on {}, got max |t| = {:.2}",
            scope.as_deref().unwrap_or(&vcd_file),
            rep.max_abs_t
        )
        .into());
    }
    Ok(())
}
