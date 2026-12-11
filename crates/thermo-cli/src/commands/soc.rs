//! `thermo soc` — Multi-Macro 5nm Heterogeneous AI+PQC SoC Tape-Out & EMIR/SPICE/GDSII CLI.

use std::fs;
use thermo_sim::soc_tapeout::{SocScenario, SocTapeoutConfig, run_soc_tapeout_signoff};

fn print_usage() {
    println!("Usage: thermo soc [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("  --scenario <burst|ai-heavy|crypto-island>  Operating workload (default: burst)");
    println!("  --bump-pitch <20..48>                      C4 bump pitch in um (default: 30)");
    println!(
        "  --unshielded                               Disable M3/M4 coplanar ground shielding"
    );
    println!(
        "  --export-spice <FILE.cir>                  Write SPICE .cir EMIR + crosstalk netlist"
    );
    println!("  --export-def <FILE.def>                    Write DEF 5.8 multi-macro floorplan");
    println!("  --export-gds <FILE.gds>                    Write binary GDSII v6.0 stream");
    println!("  --json                                     Emit machine-readable JSON report");
    println!("  -h, --help                                 Print this help message");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = SocTapeoutConfig::default();
    let mut json_mode = false;
    let mut spice_path: Option<String> = None;
    let mut def_path: Option<String> = None;
    let mut gds_path: Option<String> = None;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(());
            }
            "--json" => json_mode = true,
            "--unshielded" => cfg.ground_shielding = false,
            "--scenario" => {
                i += 1;
                let val = args.get(i).ok_or("Missing value after --scenario")?;
                cfg.scenario = SocScenario::parse_str(val);
            }
            "--bump-pitch" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("Missing value after --bump-pitch")?
                    .parse::<f64>()?;
                cfg.bump_pitch_um = val;
            }
            "--export-spice" => {
                i += 1;
                spice_path = Some(
                    args.get(i)
                        .ok_or("Missing path after --export-spice")?
                        .clone(),
                );
            }
            "--export-def" => {
                i += 1;
                def_path = Some(
                    args.get(i)
                        .ok_or("Missing path after --export-def")?
                        .clone(),
                );
            }
            "--export-gds" => {
                i += 1;
                gds_path = Some(
                    args.get(i)
                        .ok_or("Missing path after --export-gds")?
                        .clone(),
                );
            }
            other => return Err(format!("Unknown option for `thermo soc`: '{}'", other).into()),
        }
        i += 1;
    }

    let rep = run_soc_tapeout_signoff(&cfg);

    if let Some(p) = &spice_path {
        fs::write(p, &rep.spice_netlist)?;
    }
    if let Some(p) = &def_path {
        fs::write(p, &rep.def_text)?;
    }
    if let Some(p) = &gds_path {
        fs::write(p, &rep.gds_bytes)?;
    }

    if json_mode {
        println!("{}", rep.to_json());
        return Ok(());
    }

    println!("================================================================================");
    println!("  THERMO_SIM v2.0.0 — 5nm HETEROGENEOUS AI+PQC SoC TAPE-OUT SIGN-OFF");
    println!("================================================================================");
    println!(
        "  Scenario : {} | Die: {:.0}x{:.0} um | Cells: {} | C4 Bumps: {} ({:.0} um)",
        rep.config.scenario.label(),
        rep.die_width_um,
        rep.die_height_um,
        rep.total_std_cells,
        rep.bumps.len(),
        rep.config.bump_pitch_um
    );
    println!("--------------------------------------------------------------------------------");
    println!(
        "  EMIR Peak IR Drop : {:>6.2} mV  (Min Vdd {:.4} V, limit <= 45.0 mV) [{}]",
        rep.peak_ir_drop_mv,
        rep.min_vdd_volts,
        if rep.emir_pass { "PASS" } else { "FAIL" }
    );
    println!(
        "  Peak Silicon Temp : {:>6.2} C   (Total P = {:.1} mW, limit <= 95.0 C) [{}]",
        rep.peak_temp_c,
        rep.total_active_power_mw,
        if rep.thermal_pass { "PASS" } else { "FAIL" }
    );
    println!(
        "  Worst Crosstalk   : {:>6.2} mV  (Elmore {:.1} ps, shield={}) [{}]",
        rep.worst_xtalk_mv,
        rep.worst_bus_elmore_ps,
        if rep.config.ground_shielding {
            "GND"
        } else {
            "NONE"
        },
        if rep.crosstalk_pass { "PASS" } else { "FAIL" }
    );
    println!(
        "  Binary GDSII v6.0 : {:>6} B   ({} boundaries, {} paths) [{}]",
        rep.gds_byte_len,
        rep.gds_summary.boundary_count,
        rep.gds_summary.path_count,
        if rep.gds_clean { "CLEAN" } else { "FAIL" }
    );
    println!("--------------------------------------------------------------------------------");
    println!(
        "  Macro                    |  Cells | Fmax(GHz) |  P(mW) | IR(mV) | Temp(C) | Proofs"
    );
    for m in &rep.macros {
        println!(
            "  {:<24} | {:>6} | {:>9.2} | {:>6.1} | {:>6.2} | {:>7.1} | {}",
            m.name,
            m.std_cells,
            m.fmax_ghz,
            m.active_power_mw,
            m.peak_ir_drop_mv,
            m.peak_temp_c,
            m.sat_proof_ref
        );
    }
    if let Some(p) = spice_path {
        println!("  [+] Exported SPICE .cir netlist -> {}", p);
    }
    if let Some(p) = def_path {
        println!("  [+] Exported DEF 5.8 floorplan  -> {}", p);
    }
    if let Some(p) = gds_path {
        println!("  [+] Exported Binary GDSII v6.0  -> {}", p);
    }
    println!(
        "  OVERALL TAPE-OUT SIGN-OFF: {}",
        if rep.signoff_all_pass {
            "PASS (ALL GATES GREEN)"
        } else {
            "VIOLATION DETECTED"
        }
    );
    println!("================================================================================");
    Ok(())
}
