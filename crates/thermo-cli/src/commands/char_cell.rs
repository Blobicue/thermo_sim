//! `thermo char-cell` — Transistor-Level MOSFET CMOS Standard-Cell Characterization CLI (`v3.0.0`).

use thermo_sim::spice_char::{run_spice_cell_characterization, spice_char_report_to_json};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut verify_ngspice = false;
    let mut json_out = false;
    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "--verify-ngspice" | "--ngspice" => verify_ngspice = true,
            "--json" => json_out = true,
            "--help" | "-h" => {
                println!("Usage: thermo char-cell [--verify-ngspice] [--json]");
                return Ok(());
            }
            _ => {}
        }
    }

    let rep = run_spice_cell_characterization(verify_ngspice)?;
    if json_out {
        println!("{}", spice_char_report_to_json(&rep));
        return Ok(());
    }

    println!(
        "=========================================================================================="
    );
    println!(
        "  THERMO_SIM v3.0.0 — TRANSISTOR-LEVEL CMOS STANDARD-CELL CHARACTERIZATION (36 POINTS)"
    );
    println!(
        "=========================================================================================="
    );
    println!(
        "  Engine: {} | Load Monotonicity: {} | Node Scaling Monotonicity: {}",
        if rep.ngspice_executed {
            format!(
                "LIVE ngspice -b ({}/36 .MEASURE TRAN verified)",
                rep.ngspice_points_verified
            )
        } else {
            "Analytical RC-MOSFET Model (pass --verify-ngspice for live SPICE)".to_string()
        },
        if rep.load_monotonicity_pass {
            "PASS"
        } else {
            "FAIL"
        },
        if rep.node_scaling_monotonicity_pass {
            "PASS"
        } else {
            "FAIL"
        }
    );
    println!(
        "------------------------------------------------------------------------------------------"
    );
    println!(
        "  {:<8} | {:<10} | {:>7} | {:>10} | {:>10} | {:>10}",
        "PDK", "Cell", "Cload", "t_pd (ps)", "Energy(fJ)", "5nm .lib"
    );
    for p in &rep.points {
        println!(
            "  {:<8} | {:<10} | {:>5.1}fF | {:>10.2} | {:>10.3} | {:>8.1}ps",
            p.pdk.as_str(),
            p.cell.name(),
            p.c_load_ff,
            p.ngspice_tpd_ps.unwrap_or(p.analytical_tpd_ps),
            p.ngspice_energy_fj.unwrap_or(p.analytical_energy_fj),
            p.cell.liberty_5nm_ref_ps()
        );
    }
    println!(
        "=========================================================================================="
    );
    if !rep.load_monotonicity_pass || !rep.node_scaling_monotonicity_pass {
        return Err("FAIL-CLOSED: CMOS standard-cell monotonicity invariant failed!".into());
    }
    Ok(())
}
