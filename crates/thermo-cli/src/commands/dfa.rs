//! `thermo dfa` — Active Physical Fault-Injection Lab: 5nm Vdd-Glitch AES-128 DFA CLI
//!
//! Usage:
//!   thermo dfa [--key 2b7e151628aed2a6abf7158809cf4f3c]
//!              [--glitch-vdd-mv 155]
//!              [--mode compare|unprotected|tmr|dual_rail]
//!              [--json]

use std::error::Error;
use thermo_sim::fault_injection::{
    DfaModeReport, DfaThreeWayReport, FIPS197_TEST_PLAINTEXT, FaultDefenseMode,
    evaluate_vdd_glitch_physics, run_dfa_campaign, run_dfa_three_way,
};
use thermo_sim::json_util::escape_json_string;
use thermo_sim::sidechannel::parse_aes128_key_hex;

fn print_help() {
    println!(
        "thermo dfa — 5nm Vdd-Glitch AES-128 Piret-Quisquater DFA & TMR/Dual-Rail Defense Lab"
    );
    println!();
    println!("USAGE:");
    println!("  thermo dfa [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!(
        "  --key <32-hex>           128-bit AES secret key (default: 2b7e151628aed2a6abf7158809cf4f3c)"
    );
    println!(
        "  --glitch-vdd-mv <mV>     5nm Vdd droop glitch amplitude [0..340] (default: 155 mV)"
    );
    println!("  --mode <mode>            compare (default), unprotected, tmr, or dual_rail");
    println!("  --json                   Emit machine-readable JSON summary");
    println!("  -h, --help               Show this help");
}

fn print_mode(r: &DfaModeReport) {
    println!("  Mode                 : {}", r.mode.label());
    println!(
        "  Master Key Recovered : {} / 16 bytes -> {}",
        r.bytes_recovered, r.recovered_key_hex
    );
    println!(
        "  Fault Telemetry      : {} injected | {} masked by TMR | {} alarms | {} zeroized",
        r.faults_injected, r.faults_masked_by_tmr, r.fault_alarms_raised, r.zeroized_outputs
    );
    println!(
        "  Area/Energy Cost     : {:.2}x baseline 5nm AES-128",
        r.area_energy_overhead_ratio
    );
    for c in &r.columns {
        println!(
            "    Col {}: 2^32 -> {:>4} (Fault 1) -> {:>4} (Fault 2) [{}]",
            c.col,
            c.candidates_after_fault1,
            c.candidates_after_fault2,
            if c.unique_subkey_recovered {
                "UNIQUE K10 RECOVERED"
            } else {
                "SHIELDED / NO RECOVERY"
            }
        );
    }
}

fn serialize_mode_json(r: &DfaModeReport) -> String {
    let cols: Vec<String> = r
        .columns
        .iter()
        .map(|c| {
            format!(
                "{{\"col\":{},\"cands1\":{},\"cands2\":{},\"unique\":{}}}",
                c.col,
                c.candidates_after_fault1,
                c.candidates_after_fault2,
                c.unique_subkey_recovered
            )
        })
        .collect();
    format!(
        "{{\"mode\":\"{}\",\"label\":\"{}\",\"bytes_recovered\":{},\"recovered_key_hex\":\"{}\",\"faults_injected\":{},\"faults_masked_by_tmr\":{},\"fault_alarms_raised\":{},\"zeroized_outputs\":{},\"area_energy_overhead_ratio\":{:.2},\"columns\":[{}]}}",
        r.mode.slug(),
        escape_json_string(r.mode.label()),
        r.bytes_recovered,
        r.recovered_key_hex,
        r.faults_injected,
        r.faults_masked_by_tmr,
        r.fault_alarms_raised,
        r.zeroized_outputs,
        r.area_energy_overhead_ratio,
        cols.join(",")
    )
}

fn print_three_way(cmp: &DfaThreeWayReport) {
    println!("================================================================================");
    println!(" THERMO_SIM v1.3.0 — 5nm ACTIVE FAULT-INJECTION (AES-128 ROUND-9 DFA) 3-WAY LAB");
    println!("================================================================================");
    println!(
        " Glitch Physics  : Vdd {:.3} V -> {:.3} V (-{:.0} mV) | Crit Path {:.1} -> {:.1} ps | Slack {:+.1} ps",
        cmp.glitch.nominal_vdd_v,
        cmp.glitch.effective_vdd_v,
        cmp.glitch.glitch_droop_mv,
        cmp.glitch.nominal_crit_path_ps,
        cmp.glitch.glitched_crit_path_ps,
        cmp.glitch.setup_slack_ps
    );
    println!(" Regime          : {}", cmp.glitch.regime.label());
    println!(" Ground-Truth Key: {}", cmp.true_key_hex);
    println!(" Clean FIPS CT   : {}", cmp.clean_ciphertext_hex);
    println!();
    println!("--- [1] Unprotected 5nm AES-128 ---");
    print_mode(&cmp.unprotected);
    println!();
    println!("--- [2] TMR Majority Voter (3-Way) ---");
    print_mode(&cmp.tmr);
    println!();
    println!("--- [3] Dual-Rail Fault Trap (Zeroize) ---");
    print_mode(&cmp.dual_rail);
    println!("================================================================================");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut key_hex = "2b7e151628aed2a6abf7158809cf4f3c".to_string();
    let mut glitch_mv = 155.0f64;
    let mut mode_str = "compare".to_string();
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--key" => {
                i += 1;
                key_hex = args.get(i).ok_or("--key requires 32 hex chars")?.clone();
            }
            "--glitch-vdd-mv" => {
                i += 1;
                glitch_mv = args
                    .get(i)
                    .ok_or("--glitch-vdd-mv requires a number")?
                    .parse::<f64>()?;
            }
            "--mode" => {
                i += 1;
                mode_str = args.get(i).ok_or("--mode requires a mode")?.clone();
            }
            "--json" => json_mode = true,
            other => {
                return Err(
                    format!("Unknown argument '{}'. Try `thermo dfa --help`.", other).into(),
                );
            }
        }
        i += 1;
    }

    if mode_str.eq_ignore_ascii_case("compare") {
        let cmp = run_dfa_three_way(&key_hex, glitch_mv)?;
        if json_mode {
            println!(
                "{{\"ok\":true,\"mode\":\"dfa_compare\",\"glitch_droop_mv\":{:.1},\"setup_slack_ps\":{:.2},\"regime\":\"{}\",\"true_key_hex\":\"{}\",\"unprotected\":{},\"tmr\":{},\"dual_rail\":{}}}",
                cmp.glitch.glitch_droop_mv,
                cmp.glitch.setup_slack_ps,
                cmp.glitch.regime.slug(),
                cmp.true_key_hex,
                serialize_mode_json(&cmp.unprotected),
                serialize_mode_json(&cmp.tmr),
                serialize_mode_json(&cmp.dual_rail)
            );
        } else {
            print_three_way(&cmp);
        }
    } else {
        let mode = FaultDefenseMode::parse_slug(&mode_str).ok_or_else(|| {
            format!(
                "Unknown mode '{}'. Choose compare, unprotected, tmr, or dual_rail.",
                mode_str
            )
        })?;
        let master_key = parse_aes128_key_hex(&key_hex)?;
        let glitch = evaluate_vdd_glitch_physics(glitch_mv);
        let rep = run_dfa_campaign(&master_key, &FIPS197_TEST_PLAINTEXT, &glitch, mode);
        if json_mode {
            println!(
                "{{\"ok\":true,\"mode\":\"dfa_single\",\"report\":{}}}",
                serialize_mode_json(&rep)
            );
        } else {
            println!(
                "================================================================================"
            );
            println!(" THERMO_SIM v1.3.0 — 5nm ACTIVE FAULT-INJECTION DFA REPORT");
            println!(
                "================================================================================"
            );
            print_mode(&rep);
            println!(
                "================================================================================"
            );
        }
    }

    Ok(())
}
