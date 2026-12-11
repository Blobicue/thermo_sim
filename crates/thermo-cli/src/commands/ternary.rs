//! `thermo ternary` CLI Subcommand (`v3.2.0`)
//!
//! Runs the 1.58-Bit Balanced-Ternary CNTFET/ZVS Accelerator & 3-Way Security-vs-Energy TVLA lab:
//!   thermo ternary [--sparsity 38] [--q 50] [--batch 16] [--vmid 0] [--traces 2000]
//!                  [--spice] [--vcd-tvla] [--json]

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use thermo_sim::ternary_zvs::{
    TernaryZvsConfig, run_ternary_zvs_ngspice, run_ternary_zvs_simulation,
    ternary_zvs_report_to_json,
};
use thermo_sim::vcd_tvla::{VcdTvlaConfig, analyze_vcd_tvla, parse_tvla_labels};

fn find_oss_cad_tool(name: &str) -> Option<PathBuf> {
    if Command::new(name).arg("-V").output().is_ok() {
        return Some(PathBuf::from(name));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let exe = format!("{}.exe", name);
        let p = PathBuf::from(local)
            .join("tryte-tools")
            .join("oss-cad-suite")
            .join("bin")
            .join(exe);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = TernaryZvsConfig::default();
    let mut run_spice = false;
    let mut run_vcd_tvla = false;
    let mut emit_json = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--sparsity" if i + 1 < args.len() => {
                cfg.sparsity_pct = args[i + 1].parse().unwrap_or(38.0);
                i += 2;
            }
            "--q" if i + 1 < args.len() => {
                cfg.lc_q_factor = args[i + 1].parse().unwrap_or(50.0);
                i += 2;
            }
            "--batch" if i + 1 < args.len() => {
                cfg.batch_reuse = args[i + 1].parse().unwrap_or(16);
                i += 2;
            }
            "--vmid" if i + 1 < args.len() => {
                cfg.vmid_drift_mv = args[i + 1].parse().unwrap_or(0.0);
                i += 2;
            }
            "--traces" if i + 1 < args.len() => {
                cfg.tvla_traces = args[i + 1].parse().unwrap_or(2000);
                i += 2;
            }
            "--spice" => {
                run_spice = true;
                i += 1;
            }
            "--vcd-tvla" => {
                run_vcd_tvla = true;
                i += 1;
            }
            "--json" => {
                emit_json = true;
                i += 1;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: thermo ternary [--sparsity 38] [--q 50] [--batch 16] [--vmid 0] [--traces 2000] [--spice] [--vcd-tvla] [--json]"
                );
                return Ok(());
            }
            _ => i += 1,
        }
    }

    let mut report = run_ternary_zvs_simulation(&cfg);
    if run_spice {
        report.spice_verification = Some(run_ternary_zvs_ngspice(&cfg)?);
    }

    if emit_json {
        println!("{}", ternary_zvs_report_to_json(&report));
        return Ok(());
    }

    println!("================================================================================");
    println!("  thermo_sim v3.2.0 — 1.58-Bit Ternary CNTFET/ZVS & 3-Way Security-vs-Energy TVLA");
    println!("================================================================================");
    println!(
        "Config : Sparsity={:.1}% | LC Q={:.1} | Batch Reuse B={} | V_MID Drift={:+.1} mV | Traces={}",
        report.config.sparsity_pct,
        report.config.lc_q_factor,
        report.config.batch_reuse,
        report.config.vmid_drift_mv,
        report.config.tvla_traces
    );
    println!(
        "Invariants: MAC Exact={} ({} vecs) | AD_BAL Const-10={} | Sparse Leak Witness={}",
        report.mac_exact_pass,
        report.mac_vectors_verified,
        report.adbal_const_weight_verified,
        report.sparse_leak_witness_verified
    );
    println!();
    println!(
        "{:<42} | {:>10} | {:>8} | {:>8} | FIPS 140-3 TVLA",
        "Hardware Tier", "fJ/MAC", "vs INT8", "Max |t|"
    );
    println!("{:-<96}", "");
    for tier in [
        &report.binary_cmos,
        &report.sparse_ternary_zvs,
        &report.adbal_full_zvs,
    ] {
        println!(
            "{:<42} | {:>10.2} | {:>7.2}x | {:>8.2} | {}",
            tier.label,
            tier.total_energy_fj_per_mac,
            tier.energy_win_vs_int8_x,
            tier.max_abs_t,
            tier.verdict
        );
    }
    println!();
    println!(
        "1,008-Op Transformer Block: INT8 {:.2} pJ | Sparse ZVS {:.2} pJ ({:.2}x) | AD_BAL-Full {:.2} pJ ({:.2}x, {:.2}x sec tax)",
        report.transformer_1008op_int8_pj,
        report.transformer_1008op_sparse_pj,
        report.sparse_vs_int8_win_x,
        report.transformer_1008op_adbal_pj,
        report.adbal_vs_int8_win_x,
        report.adbal_security_tax_x
    );

    if let Some(ref sp) = report.spice_verification {
        println!();
        println!(
            "[ngspice -b LIVE] Binary CMOS: {:.3} fJ | Sparse w=+1: {:.3} fJ vs w=0: {:.4} fJ (contrast {:.2}% LEAK!)",
            sp.binary_cmos_energy_fj,
            sp.sparse_w1_energy_fj,
            sp.sparse_w0_energy_fj,
            sp.sparse_leakage_contrast_pct
        );
        println!(
            "[ngspice -b LIVE] AD_BAL-Full w=+1: {:.3} fJ vs w=0: {:.3} fJ (delta {:.4}% BALANCED, {:.2}x vs Binary) -> {}",
            sp.adbal_w1_energy_fj,
            sp.adbal_w0_energy_fj,
            sp.adbal_balance_error_pct,
            sp.adbal_win_vs_binary_x,
            if sp.spice_pass { "PASS" } else { "FAIL" }
        );
    }

    if run_vcd_tvla {
        let iverilog = find_oss_cad_tool("iverilog")
            .ok_or("iverilog not found on PATH or LOCALAPPDATA\\tryte-tools\\oss-cad-suite\\bin")?;
        let vvp = find_oss_cad_tool("vvp")
            .ok_or("vvp not found on PATH or LOCALAPPDATA\\tryte-tools\\oss-cad-suite\\bin")?;

        let tmp = std::env::temp_dir().join(format!("thermo_ternary_vcd_{}", std::process::id()));
        fs::create_dir_all(&tmp)?;
        let dut_path = tmp.join("bitnet_ternary_zvs_mac.v");
        let tb_path = tmp.join("bitnet_ternary_zvs_tvla_tb.v");
        let sim_bin = tmp.join("ternary_tvla.vvp");
        fs::write(
            &dut_path,
            thermo_formal::formal::ternary_zvs_rtl::emit_ternary_zvs_mac_verilog(),
        )?;
        fs::write(
            &tb_path,
            thermo_formal::formal::ternary_zvs_rtl::emit_ternary_zvs_tvla_tb(),
        )?;

        let mut oss_path = std::env::var("PATH").unwrap_or_default();
        if let Some(parent) = iverilog.parent() {
            let lib_dir = parent.parent().map(|p| p.join("lib"));
            let mut prefix = parent.display().to_string();
            if let Some(ref l) = lib_dir
                && l.exists()
            {
                prefix = format!("{};{}", prefix, l.display());
            }
            oss_path = format!("{};{}", prefix, oss_path);
        }

        let comp = Command::new(&iverilog)
            .env("PATH", &oss_path)
            .args(["-g2001", "-Wall", "-o"])
            .arg(&sim_bin)
            .arg(&dut_path)
            .arg(&tb_path)
            .output()?;
        if !comp.status.success() {
            return Err(format!(
                "iverilog failed ({:?}): stdout={} stderr={}",
                comp.status.code(),
                String::from_utf8_lossy(&comp.stdout),
                String::from_utf8_lossy(&comp.stderr)
            )
            .into());
        }
        let run_out = Command::new(&vvp)
            .env("PATH", &oss_path)
            .arg(&sim_bin)
            .current_dir(&tmp)
            .output()?;
        if !run_out.status.success() {
            return Err(format!("vvp failed: {}", String::from_utf8_lossy(&run_out.stderr)).into());
        }

        let vcd = fs::read_to_string(tmp.join("ternary_zvs_tvla.vcd"))?;
        let labels = parse_tvla_labels(&fs::read_to_string(tmp.join("ternary_zvs_labels.txt"))?);
        let sp_rep = analyze_vcd_tvla(
            &vcd,
            &labels,
            &VcdTvlaConfig {
                period_units: 10_000,
                start_offset_units: 10_000,
                bins_per_cycle: 10,
                scope_filter: Some("u_sparse_rails".into()),
            },
        )?;
        let ab_rep = analyze_vcd_tvla(
            &vcd,
            &labels,
            &VcdTvlaConfig {
                period_units: 10_000,
                start_offset_units: 10_000,
                bins_per_cycle: 10,
                scope_filter: Some("u_adbal_rails".into()),
            },
        )?;
        let _ = fs::remove_dir_all(&tmp);

        println!();
        println!(
            "[iverilog VCD TVLA LIVE] Sparse-Gated (u_sparse_rails): max |t| = {:.2} -> {}",
            sp_rep.max_abs_t,
            if sp_rep.fips_pass {
                "PASS"
            } else {
                "FAIL (LEAK CONFIRMED)"
            }
        );
        println!(
            "[iverilog VCD TVLA LIVE] AD_BAL-Full  (u_adbal_rails) : max |t| = {:.2} -> {}",
            ab_rep.max_abs_t,
            if ab_rep.fips_pass {
                "PASS (ZERO RAIL LEAK)"
            } else {
                "FAIL"
            }
        );
    }

    Ok(())
}
