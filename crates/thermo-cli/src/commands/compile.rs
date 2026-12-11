//! `thermo compile` CLI Subcommand — High-Level `.th` Compiler & Thermodynamic DAG Scheduler
//!
//! Compiles high-level `.th` source programs to `.thermo` assembly with optional:
//!   - `-o <out.thermo>`     Write emitted `.thermo` assembly to file
//!   - `--no-schedule`       Disable Thermodynamic DAG Instruction Scheduler
//!   - `--compare`           Run honest A/B comparison (Unscheduled vs. Thermo-Scheduled)
//!   - `--run`               Execute compiled program on `ClockCycleEngine`
//!   - `--cosim`             Co-simulate compiled program on synthesizable `ThermoCore` Verilog RTL
//!   - `--json`              Emit structured JSON summary

use std::fs;
use std::path::Path;
use thermo_formal::formal::thermo_core_rtl::run_thermo_core_cosim;
use thermo_sim::compiler::{
    CompileOptions, CompilerComparisonReport, compile_and_compare_th, compile_thermo_lang,
};
use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::hls_synth::{synthesize_th_to_hls, write_hls_artifacts};
use thermo_sim::json_util::escape_json_string;

fn print_usage() {
    println!("USAGE:");
    println!("  thermo compile <program.th> [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("  -o <file.thermo>   Write emitted `.thermo` assembly to disk");
    println!("  --no-schedule      Disable Thermodynamic DAG instruction scheduling");
    println!(
        "  --spectre-shield   Automatically insert LFENCE speculation barriers after every `if` branch"
    );
    println!(
        "  --compare          Run A/B comparison: Unscheduled vs. Thermo-Scheduled on 5nm engine"
    );
    println!("  --run              Execute compiled program on ClockCycleEngine");
    println!(
        "  --cosim            Co-simulate compiled program on synthesizable ThermoCore RTL (iverilog + vvp)"
    );
    println!(
        "  --hls              Synthesize custom 5nm pipelined Verilog accelerator + Auto-SAT miter & CPU vs HLS benchmark"
    );
    println!(
        "  --emit-hls <dir>   Write synthesized HLS .v, _tb.v, and miter_.v artifacts to <dir>"
    );
    println!("  --json             Emit structured JSON report");
    println!();
    println!("EXAMPLES:");
    println!("  thermo compile examples/lang/parallel_energy_schedule.th --compare");
    println!("  thermo compile examples/lang/chacha20_quarter_round.th --cosim");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut input_path: Option<String> = None;
    let mut output_path: Option<String> = None;
    let mut enable_schedule = true;
    let mut spectre_shield = false;
    let mut compare_mode = false;
    let mut run_sim = false;
    let mut cosim_mode = false;
    let mut hls_mode = false;
    let mut hls_emit_dir: Option<String> = None;
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                print_usage();
                return Ok(());
            }
            "-o" | "--output" => {
                i += 1;
                output_path = Some(args.get(i).ok_or("Missing file path for -o")?.clone());
            }
            "--no-schedule" => enable_schedule = false,
            "--spectre-shield" => spectre_shield = true,
            "--compare" => compare_mode = true,
            "--run" => run_sim = true,
            "--cosim" => cosim_mode = true,
            "--hls" => hls_mode = true,
            "--emit-hls" => {
                i += 1;
                hls_mode = true;
                hls_emit_dir = Some(args.get(i).ok_or("Missing dir after --emit-hls")?.clone());
            }
            "--json" => json_mode = true,
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag for `thermo compile`: {}", other).into());
            }
            path => input_path = Some(path.to_string()),
        }
        i += 1;
    }

    let Some(path) = input_path else {
        print_usage();
        return Err("Provide a `.th` source file to compile.".into());
    };

    let src = fs::read_to_string(&path).map_err(|e| format!("Failed to read '{}': {}", path, e))?;

    if hls_mode {
        let rep = synthesize_th_to_hls(&src, None)?;
        if let Some(dir) = &hls_emit_dir {
            write_hls_artifacts(&rep, Path::new(dir))?;
        }
        if json_mode {
            println!("{}", rep.to_json());
        } else {
            println!(
                "================================================================================"
            );
            println!(
                "  THERMO_SIM v2.2.0 — VERIFIED HIGH-LEVEL SYNTHESIS (.th -> 5nm VERILOG + SAT)"
            );
            println!(
                "================================================================================"
            );
            println!(
                "  Kernel: {} | Module: {} | SSA Nodes: {} ({} add32, {} bitwise)",
                rep.program_name,
                rep.module_name,
                rep.ssa_node_count,
                rep.adder32_count,
                rep.bitwise_count
            );
            println!(
                "  Pipeline: {} ASAP stages, II = {} | Rust Bit-Exact Parity: {}",
                rep.pipeline_stages,
                rep.initiation_interval,
                if rep.bit_exact_rust_parity {
                    "PASS"
                } else {
                    "FAIL"
                }
            );
            println!(
                "--------------------------------------------------------------------------------"
            );
            println!(
                "  ThermoCore CPU : {:>5} cycles | {:>8.2} pJ",
                rep.cpu_cycles, rep.cpu_energy_pj
            );
            println!(
                "  Custom 5nm HLS : {:>5} cy lat (II=1) | {:>8.2} pJ | ~{} cells ({:.1} um^2 @ {:.2} GHz)",
                rep.hls_latency_cycles,
                rep.hls_energy_pj,
                rep.estimated_5nm_cells,
                rep.estimated_5nm_area_um2,
                rep.estimated_5nm_fmax_ghz
            );
            println!(
                "  HLS Advantage  : {:.2}x latency speedup | {:.1}x streaming throughput | {:.1}x greener",
                rep.latency_speedup_x, rep.streaming_throughput_speedup_x, rep.energy_reduction_x
            );
            if let Some(dir) = &hls_emit_dir {
                println!(
                    "  [+] Exported {}.v, {}_tb.v, miter_{}.v -> {}",
                    rep.module_name, rep.module_name, rep.module_name, dir
                );
            }
            println!(
                "================================================================================"
            );
        }
        if !rep.bit_exact_rust_parity {
            return Err(
                "HLS verification FAILED: SSA outputs did not match ClockCycleEngine!".into(),
            );
        }
        return Ok(());
    }

    if compare_mode {
        let cmp = compile_and_compare_th(&src)?;
        if let Some(out) = &output_path {
            if let Some(parent) = Path::new(out).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(out, &cmp.scheduled.assembly_source)?;
        }
        if json_mode {
            println!("{}", format_compare_json(&cmp));
        } else {
            print_compare_report(&cmp, output_path.as_deref());
        }
        if !cmp.bit_exact_parity {
            return Err(
                "Compiler A/B verification FAILED: unscheduled vs. scheduled mismatch!".into(),
            );
        }
        if cosim_mode {
            run_rtl_cosim(&cmp.scheduled.assembled)?;
        }
        return Ok(());
    }

    let opts = CompileOptions {
        enable_thermo_scheduler: enable_schedule,
        enable_spectre_shield: spectre_shield,
        ..CompileOptions::default()
    };
    let compiled = compile_thermo_lang(&src, &opts)?;

    if let Some(out) = &output_path {
        if let Some(parent) = Path::new(out).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(out, &compiled.assembly_source)?;
    }

    if json_mode {
        println!(
            "{{\"program_name\":\"{}\",\"instructions\":{},\"constant_folds\":{},\"dead_writes_eliminated\":{},\"dag_reorderings\":{},\"l1_spills\":{},\"const_pool_entries\":{},\"bus_hamming\":{}}}",
            escape_json_string(&compiled.assembled.program.name),
            compiled.stats.instruction_count,
            compiled.stats.constant_folds,
            compiled.stats.dead_writes_eliminated,
            compiled.stats.dag_reorderings,
            compiled.stats.l1_spills_used,
            compiled.stats.const_pool_entries,
            compiled.stats.estimated_bus_hamming_transitions
        );
    } else {
        println!("=========================================================================");
        println!(
            "THERMO_LANG COMPILER [{}] ({})",
            compiled.assembled.program.name,
            if enable_schedule {
                "Thermo DAG Scheduled"
            } else {
                "Unscheduled"
            }
        );
        println!("=========================================================================");
        println!(
            "Instructions: {} | Const Folds: {} | Dead Writes Elim: {} | DAG Reorderings: {}",
            compiled.stats.instruction_count,
            compiled.stats.constant_folds,
            compiled.stats.dead_writes_eliminated,
            compiled.stats.dag_reorderings
        );
        println!(
            "Const Pool  : {} lines | L1 Spills: {} | Est Bus Hamming: {} bit-flips",
            compiled.stats.const_pool_entries,
            compiled.stats.l1_spills_used,
            compiled.stats.estimated_bus_hamming_transitions
        );
        if let Some(out) = &output_path {
            println!("Written to  : {}", out);
        } else if !run_sim && !cosim_mode {
            println!("-------------------------------------------------------------------------");
            print!("{}", compiled.assembly_source);
        }
    }

    if run_sim {
        let mut engine = ClockCycleEngine::new();
        compiled.assembled.apply_seeds_to_engine(&mut engine)?;
        let report = engine.run_program(&compiled.assembled.program)?;
        println!("-------------------------------------------------------------------------");
        println!(
            "ClockCycleEngine: {} cycles ({:.2} ns) | {:.4} pJ total | min V_dd {:.4} V",
            report.total_executed_cycles,
            report.total_elapsed_time_ns,
            report.total_energy_joules * 1.0e12,
            report.min_vdd_supply_volts
        );
    }

    if cosim_mode {
        run_rtl_cosim(&compiled.assembled)?;
    }

    Ok(())
}

fn run_rtl_cosim(
    assembled: &thermo_sim::engine::thermo_asm::AssembledThermoProgram,
) -> Result<(), Box<dyn std::error::Error>> {
    let work_dir =
        std::env::temp_dir().join(format!("thermo_compile_cosim_{}", std::process::id()));
    let (_golden, report) = run_thermo_core_cosim(assembled, &work_dir)?;
    let _ = fs::remove_dir_all(&work_dir);
    println!("-------------------------------------------------------------------------");
    println!(
        "ThermoCore RTL Co-Sim: {} | retired={}/{} | RTL cycles={} | stalls={}",
        if report.passed { "PASS" } else { "FAIL" },
        report.retired_checked,
        report.expected_retired,
        report.rtl_cycles,
        report.rtl_stalls
    );
    if !report.passed {
        return Err(format!(
            "Compiled program failed ThermoCore RTL co-sim:\n{}",
            report.stdout
        )
        .into());
    }
    Ok(())
}

fn print_compare_report(c: &CompilerComparisonReport, out_path: Option<&str>) {
    let u = &c.unscheduled_report;
    let s = &c.scheduled_report;
    println!("=========================================================================");
    println!("THERMO_LANG COMPILER A/B COMPARISON [{}]", c.program_name);
    println!("=========================================================================");
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Metric", "Unscheduled", "Thermo-Scheduled"
    );
    println!("---------------------------+--------------------+--------------------");
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Emitted Instructions",
        c.unscheduled.stats.instruction_count,
        c.scheduled.stats.instruction_count
    );
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Executed Cycles", u.total_executed_cycles, s.total_executed_cycles
    );
    println!(
        "{:<26} | {:>15.3} pJ | {:>15.3} pJ",
        "Total Switching Energy",
        u.total_energy_joules * 1.0e12,
        s.total_energy_joules * 1.0e12
    );
    println!(
        "{:<26} | {:>15.4} V  | {:>15.4} V ",
        "Min Effective V_dd", u.min_vdd_supply_volts, s.min_vdd_supply_volts
    );
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Instr-Bus Hamming Flips",
        c.unscheduled.stats.estimated_bus_hamming_transitions,
        c.scheduled.stats.estimated_bus_hamming_transitions
    );
    println!(
        "{:<26} | {:>18} | {:>18}",
        "DAG Reorderings", 0, c.scheduled.stats.dag_reorderings
    );
    println!("-------------------------------------------------------------------------");
    println!(
        "Cycle Delta               : {:+} cycles",
        -c.cycle_reduction
    );
    println!("Energy Delta              : {:+.2}%", -c.energy_saved_pct);
    println!(
        "Bus Hamming Delta         : {:+} bit-flips",
        -c.bus_hamming_reduction
    );
    println!(
        "Bit-Exact Register/L1     : {}",
        if c.bit_exact_parity {
            "PASS (100% identical)"
        } else {
            "FAIL"
        }
    );
    if !c.final_l1_lines.is_empty() {
        let preview: Vec<String> = c
            .final_l1_lines
            .iter()
            .take(8)
            .map(|(k, v)| format!("L1[{}]=0x{:08X}", k, v))
            .collect();
        println!("Final L1 Outputs          : {}", preview.join("  "));
    }
    if let Some(p) = out_path {
        println!("Scheduled Assembly Path   : {}", p);
    }
}

fn format_compare_json(c: &CompilerComparisonReport) -> String {
    format!(
        "{{\"program_name\":\"{}\",\"bit_exact_parity\":{},\"unscheduled_cycles\":{},\"scheduled_cycles\":{},\"cycle_reduction\":{},\"energy_saved_pct\":{:.4},\"bus_hamming_reduction\":{},\"dag_reorderings\":{},\"constant_folds\":{},\"dead_writes_eliminated\":{}}}",
        escape_json_string(&c.program_name),
        c.bit_exact_parity,
        c.unscheduled_report.total_executed_cycles,
        c.scheduled_report.total_executed_cycles,
        c.cycle_reduction,
        c.energy_saved_pct,
        c.bus_hamming_reduction,
        c.scheduled.stats.dag_reorderings,
        c.scheduled.stats.constant_folds,
        c.scheduled.stats.dead_writes_eliminated
    )
}
