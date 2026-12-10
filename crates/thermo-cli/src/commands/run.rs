//! `.thermo` Assembly Program Runner & Multi-Cycle `ThermoCore` Co-Simulation CLI (`run`)
//!
//! Usage:
//!   thermo run <file.thermo> [--cosim] [--cosim-compare] [--no-forwarding]
//!              [--ambient-k <K>] [--thermal-stress <W>] [--calibration <profile.json>]
//!              [--emit-rtl <dir>] [--trace-csv <path>] [--trace-json <path>] [--trace-vcd <path>]

use std::fs;
use std::path::{Path, PathBuf};
use thermo_formal::formal::thermo_core_rtl::{
    capture_golden_retirement_trace, emit_thermo_core_verilog, generate_thermo_core_testbench_full,
    generate_thermo_core_testbench_with_forwarding, run_thermo_core_cosim_with_forwarding,
    run_thermo_core_cosim_with_options,
};
use thermo_sim::dag::graph::PhysicsDag;
use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::engine::host_telemetry::CalibrationProfile;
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
                "  --cosim                     Run iverilog + vvp per-retirement co-simulation on ThermoCore RTL"
            );
            println!(
                "  --cosim-compare             Run A/B co-simulation comparing ENABLE_FORWARDING=1 vs 0"
            );
            println!(
                "  --no-forwarding             Set ENABLE_FORWARDING=0 for --cosim / --emit-rtl"
            );
            println!(
                "  --ambient-k <K>             Set initial/ambient temperature in Kelvin (default: 300.15)"
            );
            println!(
                "  --thermal-stress <W>        Inject sustained thermal stress load in Watts to exercise DVFS"
            );
            println!(
                "  --calibration <file.json>   Load a saved `thermo calibrate --save` profile for host ETA"
            );
            println!(
                "  --vcd-power                 Dump RTL VCD during --cosim & couple toggle power into thermal mesh"
            );
            println!(
                "  --vcd-trace-csv <path>      Export VCD-coupled thermal CSV (implies --vcd-power)"
            );
            println!(
                "  --emit-gate-tb <file.v>     Emit parameterless 5nm gate-level co-sim testbench (IMEM=64, L1=16)"
            );
            println!(
                "  --dump-vcd <file.vcd>       Include $dumpfile/$dumpvars in --emit-gate-tb testbench"
            );
            println!(
                "  --emit-rtl <dir>            Write thermo_core.v and self-checking tb_thermo_core.v to <dir>"
            );
            println!("  --trace-csv <path>          Export per-cycle CSV telemetry trace");
            println!("  --trace-json <path>         Export Chrome Trace Event JSON");
            println!("  --trace-vcd <path>          Export IEEE 1364 VCD waveform");
            return Ok(());
        }
    };

    let mut do_cosim = false;
    let mut do_cosim_compare = false;
    let mut do_vcd_power = false;
    let mut vcd_trace_csv: Option<String> = None;
    let mut emit_gate_tb: Option<String> = None;
    let mut dump_vcd_path: Option<String> = None;
    let mut enable_forwarding = true;
    let mut ambient_k: Option<f64> = None;
    let mut thermal_stress_w: Option<f64> = None;
    let mut calibration_path: Option<String> = None;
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
            "--cosim-compare" => {
                do_cosim_compare = true;
                i += 1;
            }
            "--no-forwarding" => {
                enable_forwarding = false;
                i += 1;
            }
            "--vcd-power" => {
                do_cosim = true;
                do_vcd_power = true;
                i += 1;
            }
            "--vcd-trace-csv" => {
                do_cosim = true;
                do_vcd_power = true;
                vcd_trace_csv = args.get(i + 1).cloned();
                i += 2;
            }
            "--emit-gate-tb" => {
                emit_gate_tb = args.get(i + 1).cloned();
                i += 2;
            }
            "--dump-vcd" => {
                dump_vcd_path = args.get(i + 1).cloned();
                i += 2;
            }
            "--ambient-k" => {
                let raw = args
                    .get(i + 1)
                    .ok_or("--ambient-k requires a Kelvin value")?;
                ambient_k = Some(raw.parse::<f64>()?);
                i += 2;
            }
            "--thermal-stress" => {
                let raw = args
                    .get(i + 1)
                    .ok_or("--thermal-stress requires a Watts value")?;
                thermal_stress_w = Some(raw.parse::<f64>()?);
                i += 2;
            }
            "--calibration" => {
                calibration_path = Some(
                    args.get(i + 1)
                        .ok_or("--calibration requires a JSON profile path")?
                        .clone(),
                );
                i += 2;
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
    if let Some(amb) = ambient_k {
        engine.ambient_temp_k = amb;
        engine.cooling.coolant_temp.0 = amb;
        engine.cooling.ihs_spreader_temp.0 = amb;
        engine.cooling.die_heatmap.vcache_temperature.0 = amb;
        for core_t in &mut engine.cooling.die_heatmap.core_temperatures {
            core_t.0 = amb;
        }
    }
    if let Some(stress_w) = thermal_stress_w {
        engine.thermal_stress_watts = stress_w.max(0.0);
    }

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
        "  Simulated Cycles:      {} cycles ({:.3} ns | Min Freq: {:.2} GHz | DVFS Throttles: {})",
        report.total_executed_cycles,
        report.total_elapsed_time_ns,
        report.min_freq_ghz,
        report.dvfs_throttle_events
    );
    println!(
        "  Total Energy / Peak P: {:.4} pJ | {:.4} W (Min V_DD: {:.4} V)",
        report.total_energy_joules * 1.0e12,
        report.peak_power_watts,
        report.min_vdd_supply_volts
    );
    println!(
        "  Thermal Mesh (2x4+3D): Peak Hotspot {:.3} K | Peak 3D V-Cache {:.3} K | Ambient {:.2} K",
        report.peak_temperature_k, report.peak_vcache_temp_k, engine.ambient_temp_k
    );
    if let Some(ref cal_file) = calibration_path {
        let profile = CalibrationProfile::load_from_file(Path::new(cal_file))
            .map_err(|e| format!("Failed to load calibration profile: {}", e))?;
        let pred_ns = profile.predict_host_ns(report.total_elapsed_time_ns);
        println!(
            "  Calibrated Host ETA:   {:.3} ns (profile: {}/{}, alpha={:.4}, beta={:+.4} ns, R^2={:.4})",
            pred_ns,
            profile.host_arch,
            profile.host_os,
            profile.ols_slope_alpha,
            profile.ols_intercept_beta_ns,
            profile.r_squared
        );
    }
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

    if let Some(ref gate_tb_path) = emit_gate_tb {
        let golden = capture_golden_retirement_trace(&assembled, 16_384)?;
        let tb = generate_thermo_core_testbench_full(
            "gate_5nm",
            &assembled,
            &golden,
            enable_forwarding,
            64,
            16,
            dump_vcd_path.as_deref(),
            true,
        );
        fs::write(gate_tb_path, tb)?;
        println!(
            "  [+] Emitted 5nm Gate-Level Self-Checking Testbench ({} retirements) to {}",
            golden.retirements.len(),
            gate_tb_path
        );
    }

    if let Some(ref out_dir) = emit_rtl_dir {
        let dir = PathBuf::from(out_dir);
        fs::create_dir_all(&dir)?;
        let golden = capture_golden_retirement_trace(&assembled, 16_384)?;
        let rtl_path = dir.join("thermo_core.v");
        let tb_path = dir.join("tb_thermo_core.v");
        fs::write(&rtl_path, emit_thermo_core_verilog(64))?;
        fs::write(
            &tb_path,
            generate_thermo_core_testbench_with_forwarding(
                "emitted",
                &assembled,
                &golden,
                enable_forwarding,
            ),
        )?;
        println!("  [+] Emitted ThermoCore RTL to {}", rtl_path.display());
        println!(
            "  [+] Emitted Self-Checking Testbench ({} retirements, ENABLE_FORWARDING={}) to {}",
            golden.retirements.len(),
            u8::from(enable_forwarding),
            tb_path.display()
        );
    }

    if do_cosim_compare {
        let tmp_base =
            std::env::temp_dir().join(format!("thermo_run_cosim_ab_{}", std::process::id()));
        let (golden, fwd) =
            run_thermo_core_cosim_with_forwarding(&assembled, &tmp_base.join("fwd"), true)?;
        let (_, nofwd) =
            run_thermo_core_cosim_with_forwarding(&assembled, &tmp_base.join("nofwd"), false)?;
        let _ = fs::remove_dir_all(&tmp_base);

        println!("-------------------------------------------------------------------------------");
        println!("  THERMOCORE RTL A/B FORWARDING CO-SIMULATION (iverilog + vvp)");
        if !fwd.passed || !nofwd.passed {
            eprintln!("FWD stdout:\n{}\nFWD stderr:\n{}", fwd.stdout, fwd.stderr);
            eprintln!(
                "NOFWD stdout:\n{}\nNOFWD stderr:\n{}",
                nofwd.stdout, nofwd.stderr
            );
            return Err("ThermoCore RTL A/B co-simulation FAILED!".into());
        }
        let saved = nofwd.rtl_cycles.saturating_sub(fwd.rtl_cycles);
        let speedup = if fwd.rtl_cycles > 0 {
            (nofwd.rtl_cycles as f64) / (fwd.rtl_cycles as f64)
        } else {
            1.0
        };
        println!(
            "  ENABLE_FORWARDING=0:   PASS ({}/{} retired) | {} cycles ({} RAW stalls)",
            nofwd.retired_checked, nofwd.expected_retired, nofwd.rtl_cycles, nofwd.rtl_stalls
        );
        println!(
            "  ENABLE_FORWARDING=1:   PASS ({}/{} retired) | {} cycles ({} RAW stalls)",
            fwd.retired_checked, fwd.expected_retired, fwd.rtl_cycles, fwd.rtl_stalls
        );
        println!(
            "  Bypass Speedup:        {:.2}x ({} cycles saved, {} stalls eliminated) | ClockCycleEngine = {} cycles",
            speedup,
            saved,
            nofwd.rtl_stalls.saturating_sub(fwd.rtl_stalls),
            golden.sim_cycles
        );
    } else if do_cosim {
        let tmp_dir = std::env::temp_dir().join(format!("thermo_run_cosim_{}", std::process::id()));
        let lib_text = fs::read_to_string("artifacts/pdk/thermo_cmos5.lib").ok();
        let (golden, cosim) = run_thermo_core_cosim_with_options(
            &assembled,
            &tmp_dir,
            enable_forwarding,
            do_vcd_power,
            lib_text.as_deref(),
        )?;
        let _ = fs::remove_dir_all(&tmp_dir);

        println!("-------------------------------------------------------------------------------");
        println!(
            "  THERMOCORE RTL PER-RETIREMENT CO-SIMULATION (iverilog + vvp, ENABLE_FORWARDING={})",
            u8::from(enable_forwarding)
        );
        if !cosim.passed {
            eprintln!("{}", cosim.stdout);
            eprintln!("{}", cosim.stderr);
            return Err("ThermoCore RTL co-simulation FAILED!".into());
        }
        let cycle_delta = (cosim.rtl_cycles as i64) - (golden.sim_cycles as i64);
        println!(
            "  Status:                PASS ({}/{} retired instructions + all 8 regs + all 128 L1 lines bit-exact)",
            cosim.retired_checked, cosim.expected_retired
        );
        println!(
            "  Honest Cycle Delta:    RTL = {} cycles ({} RAW stalls) vs ClockCycleEngine = {} cycles ({:+} cycles)",
            cosim.rtl_cycles, cosim.rtl_stalls, golden.sim_cycles, cycle_delta
        );
        if let Some(ref vcd) = cosim.vcd_power {
            println!(
                "-------------------------------------------------------------------------------"
            );
            println!(
                "  VCD TOGGLE-ACTIVITY POWER COUPLING (5nm Liberty C_eff = {:.3} fF/bit)",
                vcd.cap_per_bit_ff
            );
            println!(
                "  Tracked RTL Activity:  {} nets ({} bits) | {} total toggles ({:.1} toggles/cycle)",
                vcd.unique_nets,
                vcd.total_tracked_bits,
                vcd.total_bit_toggles,
                vcd.mean_toggles_per_cycle
            );
            println!(
                "  VCD vs Analytical E:   RTL VCD = {:.4} pJ ({:.4} mW avg) vs ClockCycleEngine = {:.4} pJ",
                vcd.total_dynamic_energy_joules * 1.0e12,
                vcd.avg_dynamic_power_watts * 1.0e3,
                report.total_energy_joules * 1.0e12
            );
            println!(
                "  Coupled 2x4 CCD Temp:  Peak Core {:.4} K | Peak 3D V-Cache {:.4} K | Min V_dd {:.4} V",
                vcd.peak_core_temp_k, vcd.peak_vcache_temp_k, vcd.min_vdd_volts
            );
            if let Some(ref out_csv) = vcd_trace_csv {
                fs::write(out_csv, vcd.to_trace_csv())?;
                println!("  [+] Exported VCD-coupled thermal CSV to {}", out_csv);
            }
        }
    }

    println!("===============================================================================");
    Ok(())
}
