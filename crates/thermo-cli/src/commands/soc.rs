//! `thermo soc` — Multi-Node (5nm / 7nm / 130nm) Heterogeneous AI+PQC SoC Tape-Out,
//! Live `ngspice` SPICE-vs-Rust Parity Verification, and SPICE/DEF/GDSII Export CLI.

use std::fs;
use thermo_sim::soc_tapeout::{
    PdkNode, SocScenario, SocTapeoutConfig, run_soc_tapeout_signoff, verify_spice_with_ngspice,
};

fn print_usage() {
    println!("Usage: thermo soc [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("  --pdk <5nm|7nm|130nm|compare>              Foundry PDK node (default: 5nm)");
    println!("  --scenario <burst|ai-heavy|crypto-island>  Operating workload (default: burst)");
    println!(
        "  --bump-pitch <20..48>                      Base 5nm C4 bump pitch um (default: 30)"
    );
    println!(
        "  --unshielded                               Disable M3/M4 coplanar ground shielding"
    );
    println!(
        "  --verify-spice                             Execute `ngspice -b` & verify <0.1mV parity"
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
    let mut compare_nodes = false;
    let mut verify_spice = false;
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
            "--verify-spice" => verify_spice = true,
            "--pdk" => {
                i += 1;
                let val = args.get(i).ok_or("Missing value after --pdk")?;
                if val.eq_ignore_ascii_case("compare") {
                    compare_nodes = true;
                } else {
                    cfg.pdk = PdkNode::parse_str(val);
                }
            }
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
    println!(
        "  THERMO_SIM v2.1.0 — MULTI-NODE HETEROGENEOUS SoC TAPE-OUT ({})",
        rep.pdk_label
    );
    println!("================================================================================");
    println!(
        "  Scenario : {} | Die: {:.0}x{:.0} um | Cells: {} | C4 Bumps: {} ({:.1} um)",
        rep.config.scenario.label(),
        rep.die_width_um,
        rep.die_height_um,
        rep.total_std_cells,
        rep.bumps.len(),
        rep.effective_bump_pitch_um
    );
    println!("--------------------------------------------------------------------------------");
    println!(
        "  EMIR Peak IR Drop : {:>6.2} mV  (Min Vdd {:.4} V, limit <= {:.1} mV) [{}]",
        rep.peak_ir_drop_mv,
        rep.min_vdd_volts,
        rep.emir_limit_mv,
        if rep.emir_pass { "PASS" } else { "FAIL" }
    );
    println!(
        "  Peak Silicon Temp : {:>6.2} C   (Total P = {:.1} mW, limit <= {:.1} C) [{}]",
        rep.peak_temp_c,
        rep.total_active_power_mw,
        rep.temp_limit_c,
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
    if compare_nodes {
        println!(
            "  3-NODE FOUNDRY SCALING COMPARISON (5nm FinFET vs. 7nm ASAP7 vs. 130nm SkyWater)"
        );
        println!(
            "  Node                    | Vdd  | Die Area(um2) | CPU GHz | Sys GHz |  P(mW) | IR(mV) | EDP vs 5nm"
        );
        for n in &rep.node_comparison {
            println!(
                "  {:<23} | {:.2} | {:>13.0} | {:>7.2} | {:>7.2} | {:>6.1} | {:>6.2} | {:>7.2}x",
                n.pdk_label,
                n.vdd_nominal_v,
                n.die_area_um2,
                n.cpu_fmax_ghz,
                n.systolic_fmax_ghz,
                n.total_power_mw,
                n.peak_ir_drop_mv,
                n.edp_relative_to_5nm
            );
        }
        println!(
            "--------------------------------------------------------------------------------"
        );
    }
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

    if verify_spice {
        println!(
            "--------------------------------------------------------------------------------"
        );
        let nodes_to_check: Vec<PdkNode> = if compare_nodes {
            PdkNode::all().to_vec()
        } else {
            vec![cfg.pdk]
        };
        for pdk in nodes_to_check {
            let sub_rep = if pdk == cfg.pdk {
                rep.clone()
            } else {
                run_soc_tapeout_signoff(&SocTapeoutConfig {
                    pdk,
                    scenario: cfg.scenario,
                    bump_pitch_um: cfg.bump_pitch_um,
                    ground_shielding: cfg.ground_shielding,
                })
            };
            let parity = verify_spice_with_ngspice(&sub_rep)
                .map_err(|e| format!("ngspice verification failed for {}: {}", pdk.as_str(), e))?;
            println!(
                "  NGSPICE_PARITY_{}: pdk={} nodes={} rust_ir={:.4}mV spice_ir={:.4}mV max_emir_err={:.5}mV | buses={} rust_xt={:.2}mV spice_xt={:.2}mV max_xt_err={:.4}mV",
                if parity.parity_pass { "PASS" } else { "FAIL" },
                parity.pdk_slug,
                parity.nodes_compared,
                parity.rust_peak_ir_mv,
                parity.spice_peak_ir_mv,
                parity.max_emir_abs_err_mv,
                parity.buses_compared,
                parity.rust_worst_xtalk_mv,
                parity.spice_worst_xtalk_mv,
                parity.max_xtalk_abs_err_mv
            );
            if !parity.parity_pass {
                return Err(format!(
                    "SPICE-vs-Rust parity violation on {}: emir_err={:.4}mV xtalk_err={:.4}mV",
                    parity.pdk_slug, parity.max_emir_abs_err_mv, parity.max_xtalk_abs_err_mv
                )
                .into());
            }
        }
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
