//! `thermo spectre` — Out-of-Order Speculative Execution & Spectre-v1 Flush+Reload Lab CLI
//!
//! Usage:
//!   thermo spectre [--secret "THERMO_SECRET_5NM!"]
//!                  [--mode compare|unprotected|lfence|invisispec]
//!                  [--train-iters <1..16>]
//!                  [--focus-byte <idx>]
//!                  [--json]

use std::error::Error;
use thermo_sim::json_util::escape_json_string;
use thermo_sim::speculative_ooo::{
    DEFAULT_SPECTRE_SECRET, SpecDefenseMode, SpectreConfig, SpectreModeReport,
    SpectreThreeWayReport, run_spectre_v1_campaign, run_spectre_v1_three_way,
};

fn print_help() {
    println!("thermo spectre — Out-of-Order Speculative Execution & Spectre-v1 Flush+Reload Lab");
    println!();
    println!("USAGE:");
    println!("  thermo spectre [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!(
        "  --secret <text>          Secret string to attack (default: \"{}\")",
        DEFAULT_SPECTRE_SECRET
    );
    println!("  --mode <mode>            compare (default), unprotected, lfence, or invisispec");
    println!(
        "  --train-iters <N>        In-bounds BTB training calls per byte [1..16] (default: 6)"
    );
    println!("  --focus-byte <idx>       Byte index for ROB timeline detail (default: 0)");
    println!("  --json                   Emit machine-readable JSON summary");
    println!("  -h, --help               Show this help");
}

fn print_mode_report(r: &SpectreModeReport) {
    println!("  Mode                    : {}", r.mode.label());
    println!(
        "  Secret Leaked           : {} / {} bytes -> \"{}\"",
        r.bytes_leaked, r.secret_len, r.recovered_string
    );
    println!(
        "  Arch Memory Violations  : {} (bounds-check OOB read NEVER commits!)",
        r.architectural_memory_violations
    );
    println!(
        "  Speculative Telemetry   : {} ROB squashes | {} transient loads | {} L1 pollutions | {} shadow flushes",
        r.rob_mispredict_squashes,
        r.transient_loads_executed,
        r.l1_pollutions_leaked,
        r.shadow_flushes_contained
    );
    println!(
        "  Execution Cost          : {} total cycles ({} benign training cycles)",
        r.total_victim_cycles, r.benign_train_cycles
    );
}

fn serialize_mode_json(r: &SpectreModeReport) -> String {
    format!(
        "{{\"mode\":\"{}\",\"label\":\"{}\",\"bytes_leaked\":{},\"secret_len\":{},\"recovered_string\":\"{}\",\"total_victim_cycles\":{},\"benign_train_cycles\":{},\"rob_mispredict_squashes\":{},\"transient_loads_executed\":{},\"l1_pollutions_leaked\":{},\"shadow_flushes_contained\":{},\"architectural_memory_violations\":{}}}",
        r.mode.slug(),
        escape_json_string(r.mode.label()),
        r.bytes_leaked,
        r.secret_len,
        escape_json_string(&r.recovered_string),
        r.total_victim_cycles,
        r.benign_train_cycles,
        r.rob_mispredict_squashes,
        r.transient_loads_executed,
        r.l1_pollutions_leaked,
        r.shadow_flushes_contained,
        r.architectural_memory_violations
    )
}

fn print_three_way(cmp: &SpectreThreeWayReport) {
    println!("================================================================================");
    println!(" THERMO_SIM v1.1.0 — SPECTRE-v1 OoO TRANSIENT EXECUTION & DEFENSE LAB (3-WAY)");
    println!("================================================================================");
    println!(
        " Ground-Truth Secret : \"{}\" ({} bytes) | BTB Train Iters: {}",
        cmp.secret, cmp.unprotected.secret_len, cmp.btb_train_iters
    );
    println!();
    println!("--- [1] Unprotected OoO Speculation (VULNERABLE) ---");
    print_mode_report(&cmp.unprotected);
    println!();
    println!("--- [2] Hardware/Compiler LFENCE Barrier (SHIELDED) ---");
    print_mode_report(&cmp.lfence);
    println!(
        "  Benign Cycle Overhead   : {:+.1}% vs. Unprotected OoO (ROB serialization drain)",
        cmp.lfence_overhead_pct
    );
    println!();
    println!("--- [3] InvisiSpec Shadow Buffer (SHIELDED, HIGH IPC) ---");
    print_mode_report(&cmp.invisispec);
    println!(
        "  Benign Cycle Overhead   : {:+.1}% vs. Unprotected OoO (preserves speculative IPC!)",
        cmp.invisispec_overhead_pct
    );
    println!("================================================================================");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut cfg = SpectreConfig::default();
    let mut mode_str = "compare".to_string();
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--secret" => {
                i += 1;
                cfg.secret = args.get(i).ok_or("--secret requires a string")?.clone();
            }
            "--mode" => {
                i += 1;
                mode_str = args.get(i).ok_or("--mode requires a value")?.clone();
            }
            "--train-iters" => {
                i += 1;
                cfg.btb_train_iters = args
                    .get(i)
                    .ok_or("--train-iters requires an integer")?
                    .parse::<usize>()?;
            }
            "--focus-byte" => {
                i += 1;
                cfg.focus_byte_idx = args
                    .get(i)
                    .ok_or("--focus-byte requires an integer")?
                    .parse::<usize>()?;
            }
            "--json" => json_mode = true,
            other => {
                return Err(
                    format!("Unknown argument '{}'. Try `thermo spectre --help`.", other).into(),
                );
            }
        }
        i += 1;
    }

    if mode_str.eq_ignore_ascii_case("compare") {
        let cmp = run_spectre_v1_three_way(&cfg);
        if json_mode {
            println!(
                "{{\"ok\":true,\"mode\":\"spectre_compare\",\"secret\":\"{}\",\"lfence_overhead_pct\":{:.2},\"invisispec_overhead_pct\":{:.2},\"unprotected\":{},\"lfence\":{},\"invisispec\":{}}}",
                escape_json_string(&cmp.secret),
                cmp.lfence_overhead_pct,
                cmp.invisispec_overhead_pct,
                serialize_mode_json(&cmp.unprotected),
                serialize_mode_json(&cmp.lfence),
                serialize_mode_json(&cmp.invisispec)
            );
        } else {
            print_three_way(&cmp);
        }
    } else {
        let mode = SpecDefenseMode::parse_slug(&mode_str).ok_or_else(|| {
            format!(
                "Unknown mode '{}'. Choose compare, unprotected, lfence, or invisispec.",
                mode_str
            )
        })?;
        let rep = run_spectre_v1_campaign(&cfg, mode);
        if json_mode {
            println!(
                "{{\"ok\":true,\"mode\":\"spectre_single\",\"report\":{}}}",
                serialize_mode_json(&rep)
            );
        } else {
            println!(
                "================================================================================"
            );
            println!(" THERMO_SIM v1.1.0 — SPECTRE-v1 OoO TRANSIENT EXECUTION REPORT");
            println!(
                "================================================================================"
            );
            print_mode_report(&rep);
            println!(
                "================================================================================"
            );
        }
    }

    Ok(())
}
