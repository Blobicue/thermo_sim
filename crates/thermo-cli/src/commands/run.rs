//! `.thermo` Assembly Program Runner & Multi-Cycle `ThermoCore` Co-Simulation CLI (`run`)
//!
//! Usage:
//!   thermo run <file.thermo> [--cosim] [--emit-rtl <dir>]
//!              [--trace-csv <path>] [--trace-json <path>] [--trace-vcd <path>]

use std::fs;
use std::path::PathBuf;
use thermo_formal::formal::thermo_core_rtl::{
    capture_golden_retirement_trace, emit_thermo_core_verilog, generate_thermo_core_testbench,
    run_thermo_core_cosim,
};
use thermo_sim::dag::graph::PhysicsDag;
use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::engine::proof_certificate::ProofCertificateGenerator;
use thermo_sim::engine::thermo_asm::{bits512_to_u64, parse_thermo_assembly};
use thermo_sim::trace_export::{export_trace_chrome_json, export_trace_csv, export_trace_vcd};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let file_path = match args.get(1) {
        Some(p) if !p.starts_with('-') => p.as_str(),
        _ => {
            println!("Usage: thermo run <file.thermo> [OPTIONS]");
            println!();
            println!("OPTIONS:");
            println!(
                "  --cosim               Run iverilog + vvp per-retirement co-simulation on ThermoCore RTL"
            );
            println!(
                "  --emit-rtl <dir>      Write thermo_core.v and self-checking tb_thermo_core.v to <dir>"
            );
            println!("  --trace-csv <path>    Export per-cycle CSV telemetry trace");
            println!("  --trace-json <path>   Export Chrome Trace Event JSON");
            println!("  --trace-vcd <path>    Export IEEE 1364 VCD waveform");
            return Ok(());
        }
    };

    let mut do_cosim = false;
    let mut emit_rtl_dir: Option<String> = None;
    let mut trace_csv: Option<String> = None;
    let mut trace_json: Option<String> = None;
    let mut trace_vcd: Option<String> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--cosim" => {
                do_cosim = true;
                i += 1;
            }
            "--emit-rtl" => {
                emit_rtl_dir = args.get(i + 1).cloned();
                i += 2;
            }
            "--trace-csv" => {
                trace_csv = args.get(i + 1).cloned();
                i += 2;
            }
            "--trace-json" => {
                trace_json = args.get(i + 1).cloned();
                i += 2;
            }
            "--trace-vcd" => {
                trace_vcd = args.get(i + 1).cloned();
                i += 2;
            }
            other => {
                return Err(format!("Unknown option '{}' for `thermo run`", other).into());
            }
        }
    }

    let source = fs::read_to_string(file_path)?;
    let assembled = parse_thermo_assembly(&source)?;

    let mut engine = ClockCycleEngine::new();
    let dag = PhysicsDag::new();
    assembled.apply_seeds_to_engine(&mut engine)?;
    let report = engine.run_program(&assembled.program)?;
    let cert = ProofCertificateGenerator::generate_certificate(&assembled.program, &report, &dag);

    println!("===============================================================================");
    println!("  THERMO_SIM PROGRAM EXECUTION: {}", assembled.program.name);
    println!(
        "  Source: {} ({} instructions)",
        file_path,
        assembled.program.instructions.len()
    );
    println!("===============================================================================");
    println!(
        "  Retired Instructions:  {}",
        report.executed_instructions_count
    );
    println!(
        "  Simulated Cycles:      {} cycles ({:.3} ns @ 4.20 GHz)",
        report.total_executed_cycles, report.total_elapsed_time_ns
    );
    println!(
        "  Total Energy / Peak P: {:.4} pJ | {:.4} W (Min V_DD: {:.4} V | Peak T: {:.3} K)",
        report.total_energy_joules * 1.0e12,
        report.peak_power_watts,
        report.min_vdd_supply_volts,
        report.peak_temperature_k
    );
    println!(
        "  Proof Certificate:     {} ({})",
        cert.telemetry_sha256_hash, cert.signing_key_source
    );
    println!("-------------------------------------------------------------------------------");
    println!("  Final Registers (low 64 bits):");
    for (r, reg) in engine.processor.cores[0]
        .zmm_registers
        .iter()
        .enumerate()
        .take(8)
    {
        let v = bits512_to_u64(&reg.bits);
        println!("    r{} = 0x{:016X}", r, v);
    }

    if let Some(ref p) = trace_csv {
        fs::write(p, export_trace_csv(&report))?;
        println!("  [+] Exported CSV trace to {}", p);
    }
    if let Some(ref p) = trace_json {
        fs::write(p, export_trace_chrome_json(&report))?;
        println!("  [+] Exported Chrome Trace JSON to {}", p);
    }
    if let Some(ref p) = trace_vcd {
        fs::write(p, export_trace_vcd(&report))?;
        println!("  [+] Exported VCD waveform to {}", p);
    }

    if let Some(ref out_dir) = emit_rtl_dir {
        let dir = PathBuf::from(out_dir);
        fs::create_dir_all(&dir)?;
        let golden = capture_golden_retirement_trace(&assembled, 512)?;
        let rtl_path = dir.join("thermo_core.v");
        let tb_path = dir.join("tb_thermo_core.v");
        fs::write(&rtl_path, emit_thermo_core_verilog(64))?;
        fs::write(
            &tb_path,
            generate_thermo_core_testbench("emitted", &assembled, &golden),
        )?;
        println!("  [+] Emitted ThermoCore RTL to {}", rtl_path.display());
        println!(
            "  [+] Emitted Self-Checking Testbench ({} retirements) to {}",
            golden.retirements.len(),
            tb_path.display()
        );
    }

    if do_cosim {
        let tmp_dir = std::env::temp_dir().join(format!("thermo_run_cosim_{}", std::process::id()));
        let (golden, cosim) = run_thermo_core_cosim(&assembled, &tmp_dir)?;
        let _ = fs::remove_dir_all(&tmp_dir);

        println!("-------------------------------------------------------------------------------");
        println!("  THERMOCORE RTL PER-RETIREMENT CO-SIMULATION (iverilog + vvp)");
        if !cosim.passed {
            eprintln!("{}", cosim.stdout);
            eprintln!("{}", cosim.stderr);
            return Err("ThermoCore RTL co-simulation FAILED!".into());
        }
        let cycle_delta = (cosim.rtl_cycles as i64) - (golden.sim_cycles as i64);
        println!(
            "  Status:                PASS ({}/{} retired instructions + all 8 regs + all 16 L1 lines bit-exact)",
            cosim.retired_checked, cosim.expected_retired
        );
        println!(
            "  Honest Cycle Delta:    RTL = {} cycles ({} RAW stalls) vs ClockCycleEngine = {} cycles ({:+} cycles)",
            cosim.rtl_cycles, cosim.rtl_stalls, golden.sim_cycles, cycle_delta
        );
    }

    println!("===============================================================================");
    Ok(())
}
