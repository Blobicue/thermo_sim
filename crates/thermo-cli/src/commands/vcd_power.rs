//! Standalone VCD Toggle-Activity Power & 2x4 CCD Thermal Coupling CLI (`vcd-power`)
//!
//! Usage:
//!   thermo vcd-power <file.vcd> [--gate-level | --rtl] [--freq-ghz 2.50] [--vdd 0.75]
//!                    [--liberty artifacts/pdk/thermo_cmos5.lib] [--trace-csv <out.csv>] [--json]

use std::fs;
use thermo_sim::vcd_power::{VcdNetlistKind, VcdPowerConfig, analyze_vcd_power};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let vcd_path = match args.get(1) {
        Some(p) if !p.starts_with('-') => p.as_str(),
        _ => {
            println!("Usage: thermo vcd-power <file.vcd> [OPTIONS]");
            println!();
            println!("OPTIONS:");
            println!("  --gate-level           Use 1:1 5nm gate-level cell-pin capacitance model");
            println!("  --rtl                  Use behavioral RTL net capacitance model (default)");
            println!("  --freq-ghz <GHz>       Clock frequency in GHz (default: 2.50)");
            println!("  --vdd <V>              Supply voltage V_dd in Volts (default: 0.75)");
            println!("  --liberty <file.lib>   Calibrate pin capacitance from a Liberty .lib file");
            println!(
                "  --trace-csv <path>     Export VCD-coupled thermal CSV for trace_viewer.html"
            );
            println!("  --json                 Print summary report as JSON");
            return Ok(());
        }
    };

    let mut kind = VcdNetlistKind::RtlBehavioral;
    let mut freq_ghz = 2.50_f64;
    let mut vdd_volts = 0.75_f64;
    let mut liberty_path: Option<String> = None;
    let mut trace_csv: Option<String> = None;
    let mut json_mode = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--gate-level" => {
                kind = VcdNetlistKind::GateLevel5nm;
                i += 1;
            }
            "--rtl" => {
                kind = VcdNetlistKind::RtlBehavioral;
                i += 1;
            }
            "--freq-ghz" => {
                freq_ghz = args
                    .get(i + 1)
                    .ok_or("--freq-ghz requires a value")?
                    .parse::<f64>()?;
                i += 2;
            }
            "--vdd" => {
                vdd_volts = args
                    .get(i + 1)
                    .ok_or("--vdd requires a value")?
                    .parse::<f64>()?;
                i += 2;
            }
            "--liberty" => {
                liberty_path = Some(
                    args.get(i + 1)
                        .ok_or("--liberty requires a file path")?
                        .clone(),
                );
                i += 2;
            }
            "--trace-csv" => {
                trace_csv = Some(
                    args.get(i + 1)
                        .ok_or("--trace-csv requires a file path")?
                        .clone(),
                );
                i += 2;
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            other => {
                return Err(format!("Unknown option '{}' for `thermo vcd-power`", other).into());
            }
        }
    }

    let vcd_text = fs::read_to_string(vcd_path)?;
    let lib_text = match liberty_path {
        Some(ref p) => Some(fs::read_to_string(p)?),
        None => fs::read_to_string("artifacts/pdk/thermo_cmos5.lib").ok(),
    };

    let cfg = VcdPowerConfig::from_liberty(lib_text.as_deref(), kind, freq_ghz, vdd_volts);
    let report = analyze_vcd_power(&vcd_text, vcd_path, &cfg)?;

    if let Some(ref csv_out) = trace_csv {
        fs::write(csv_out, report.to_trace_csv())?;
    }

    if json_mode {
        println!("{}", report.to_summary_json());
        return Ok(());
    }

    let mode_label = match kind {
        VcdNetlistKind::GateLevel5nm => "5nm Post-Synthesis Gate-Level Netlist",
        VcdNetlistKind::RtlBehavioral => "Behavioral RTL Waveform",
    };

    println!("===============================================================================");
    println!("  THERMO_SIM VCD TOGGLE-ACTIVITY POWER & 2x4 CCD THERMAL COUPLING");
    println!("  Source: {} ({})", vcd_path, mode_label);
    println!("===============================================================================");
    println!(
        "  Tracked Nets / Bits:   {} unique nets ({} total bits)",
        report.unique_nets, report.total_tracked_bits
    );
    println!(
        "  Clock Cycles / Edges:  {} cycles | {} total bit toggles ({:.2} toggles/cycle)",
        report.total_cycles, report.total_bit_toggles, report.mean_toggles_per_cycle
    );
    println!(
        "  Liberty Calibration:   C_eff = {:.3} fF/bit | f = {:.2} GHz | V_dd = {:.3} V",
        report.cap_per_bit_ff, report.clock_freq_ghz, report.vdd_volts
    );
    println!(
        "  Dynamic Energy / Pwr:  {:.4} pJ | Avg {:.4} mW | Peak {:.4} mW",
        report.total_dynamic_energy_joules * 1.0e12,
        report.avg_dynamic_power_watts * 1.0e3,
        report.peak_dynamic_power_watts * 1.0e3
    );
    println!(
        "  Coupled Thermal/PDN:   Peak Core {:.4} K | Peak 3D V-Cache {:.4} K | Min V_dd {:.4} V",
        report.peak_core_temp_k, report.peak_vcache_temp_k, report.min_vdd_volts
    );
    if let Some(ref csv_out) = trace_csv {
        println!(
            "  [+] Exported VCD-coupled thermal CSV trace to {}",
            csv_out
        );
    }
    println!("===============================================================================");
    Ok(())
}
