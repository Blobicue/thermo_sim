//! `thermo benchmark` CLI subcommand (`v3.5.0`)
//!
//! Runs the live Public Open-Source Silicon Leakage Benchmark (6 masked/unmasked cores:
//! OpenTitan AES S-Box, NIST SP 800-232 Ascon-128a S-Box, NIST FIPS 202 Keccak-f[1600] Chi)
//! through static glitch-extended probing + 5nm glitch VCD TVLA, exports Markdown/JSON/HTML
//! leaderboards, and optionally emits `ascon_dom_chi.v` + `SAT-28` RTL artifacts.

use std::fs;
use std::path::Path;

use thermo_formal::formal::ascon_dom_chi_rtl::{
    emit_ascon_dom_chi_tb_verilog, emit_ascon_dom_chi_verilog,
    emit_ascon_dom_glitch_vcd_tb_verilog, emit_ascon_dom_sat_verilog,
    emit_ascon_unmasked_chi_verilog,
};
use thermo_formal::formal::caliptra_kmac_dom_rtl::{
    emit_caliptra_kmac_dom_keccak_tb_verilog, emit_caliptra_kmac_dom_keccak_verilog,
    emit_caliptra_kmac_dom_sat_verilog, emit_caliptra_kmac_unmasked_keccak_verilog,
};
use thermo_formal::formal::opentitan_aes_dom_rtl::{
    emit_opentitan_aes_dom_gf2p4_sat_verilog, emit_opentitan_aes_dom_gf2p4_tb_verilog,
    emit_opentitan_aes_dom_gf2p4_unreg_verilog, emit_opentitan_aes_dom_gf2p4_verilog,
};
use thermo_formal::formal::opentitan_aes_sbox_dom_8bit_rtl::{
    emit_opentitan_aes_sbox_dom_8bit_sat_verilog, emit_opentitan_aes_sbox_dom_8bit_tb_verilog,
    emit_opentitan_aes_sbox_dom_8bit_unreg_verilog, emit_opentitan_aes_sbox_dom_8bit_verilog,
};
use thermo_formal::formal::silicon_benchmark::{
    benchmark_report_to_html, benchmark_report_to_json, benchmark_report_to_markdown,
    run_open_source_silicon_benchmark,
};
use thermo_formal::formal::sv_dom_rtl::{
    emit_dom_vec_sv, emit_dom_vec_sv_sat, emit_dom_vec_sv_tb, emit_dom_vec_unreg_sv,
};
use thermo_formal::formal::synth_audit_rtl::{
    emit_dom_synth_sabotage_sat_verilog, emit_dom_synth_sabotage_tb_verilog,
    emit_dom_synth_sabotage_verilog,
};
use thermo_formal::formal::transition_dom_rtl::{
    emit_dom_transition_leak_reg_verilog, emit_dom_transition_reg_tb_verilog,
    emit_dom_transition_safe_reg_verilog, emit_dom_transition_sat_verilog,
    emit_opentitan_gf2p4_hier_verilog,
};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut traces: usize = 600;
    let mut fmt = "table";
    let mut out_path: Option<String> = None;
    let mut emit_rtl_dir: Option<String> = None;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--traces" if i + 1 < args.len() => {
                traces = args[i + 1].parse().unwrap_or(600);
                i += 2;
            }
            "--markdown" => {
                fmt = "markdown";
                i += 1;
            }
            "--json" => {
                fmt = "json";
                i += 1;
            }
            "--html" => {
                fmt = "html";
                i += 1;
            }
            "--out" if i + 1 < args.len() => {
                out_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--emit-rtl" if i + 1 < args.len() => {
                emit_rtl_dir = Some(args[i + 1].clone());
                i += 2;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: thermo benchmark [--traces N] [--markdown|--json|--html] [--out <file>] [--emit-rtl <dir>]"
                );
                return Ok(());
            }
            _ => {
                i += 1;
            }
        }
    }

    if let Some(dir) = emit_rtl_dir {
        let p = Path::new(&dir);
        fs::create_dir_all(p.join("tb"))?;
        fs::create_dir_all(p.join("sat"))?;
        fs::write(
            p.join("ascon_unmasked_chi.v"),
            emit_ascon_unmasked_chi_verilog(),
        )?;
        fs::write(p.join("ascon_dom_chi.v"), emit_ascon_dom_chi_verilog())?;
        fs::write(
            p.join("tb").join("ascon_dom_chi_tb.v"),
            emit_ascon_dom_chi_tb_verilog(),
        )?;
        fs::write(
            p.join("tb").join("ascon_dom_glitch_vcd_tb.v"),
            emit_ascon_dom_glitch_vcd_tb_verilog(),
        )?;
        fs::write(
            p.join("sat").join("thermo_ascon_dom_sat.v"),
            emit_ascon_dom_sat_verilog(),
        )?;
        fs::write(
            p.join("opentitan_aes_dom_gf2p4_unreg.v"),
            emit_opentitan_aes_dom_gf2p4_unreg_verilog(),
        )?;
        fs::write(
            p.join("opentitan_aes_dom_gf2p4.v"),
            emit_opentitan_aes_dom_gf2p4_verilog(),
        )?;
        fs::write(
            p.join("tb").join("opentitan_aes_dom_gf2p4_tb.v"),
            emit_opentitan_aes_dom_gf2p4_tb_verilog(),
        )?;
        fs::write(
            p.join("sat").join("thermo_opentitan_aes_dom_sat.v"),
            emit_opentitan_aes_dom_gf2p4_sat_verilog(),
        )?;
        fs::write(
            p.join("opentitan_aes_sbox_dom_8bit_unreg.v"),
            emit_opentitan_aes_sbox_dom_8bit_unreg_verilog(),
        )?;
        fs::write(
            p.join("opentitan_aes_sbox_dom_8bit.v"),
            emit_opentitan_aes_sbox_dom_8bit_verilog(),
        )?;
        fs::write(
            p.join("tb").join("opentitan_aes_sbox_dom_8bit_tb.v"),
            emit_opentitan_aes_sbox_dom_8bit_tb_verilog(),
        )?;
        fs::write(
            p.join("sat")
                .join("thermo_opentitan_aes_sbox_dom_8bit_sat.v"),
            emit_opentitan_aes_sbox_dom_8bit_sat_verilog(),
        )?;
        fs::write(
            p.join("caliptra_kmac_unmasked_keccak.v"),
            emit_caliptra_kmac_unmasked_keccak_verilog(),
        )?;
        fs::write(
            p.join("caliptra_kmac_dom_keccak.v"),
            emit_caliptra_kmac_dom_keccak_verilog(),
        )?;
        fs::write(
            p.join("tb").join("caliptra_kmac_dom_keccak_tb.v"),
            emit_caliptra_kmac_dom_keccak_tb_verilog(),
        )?;
        fs::write(
            p.join("sat").join("thermo_caliptra_kmac_dom_sat.v"),
            emit_caliptra_kmac_dom_sat_verilog(),
        )?;
        fs::write(
            p.join("dom_transition_leak_reg.v"),
            emit_dom_transition_leak_reg_verilog(),
        )?;
        fs::write(
            p.join("dom_transition_safe_reg.v"),
            emit_dom_transition_safe_reg_verilog(),
        )?;
        fs::write(
            p.join("tb").join("dom_transition_reg_tb.v"),
            emit_dom_transition_reg_tb_verilog(),
        )?;
        fs::write(
            p.join("sat").join("thermo_dom_transition_sat.v"),
            emit_dom_transition_sat_verilog(),
        )?;
        fs::write(
            p.join("opentitan_gf2p4_hier.v"),
            emit_opentitan_gf2p4_hier_verilog(),
        )?;
        fs::write(p.join("dom_vec_sv.sv"), emit_dom_vec_sv())?;
        fs::write(p.join("dom_vec_unreg_sv.sv"), emit_dom_vec_unreg_sv())?;
        fs::write(p.join("tb").join("dom_vec_sv_tb.sv"), emit_dom_vec_sv_tb())?;
        fs::write(
            p.join("sat").join("thermo_dom_vec_sv_sat.v"),
            emit_dom_vec_sv_sat(),
        )?;
        fs::write(
            p.join("dom_synth_sabotage.v"),
            emit_dom_synth_sabotage_verilog(),
        )?;
        fs::write(
            p.join("tb").join("dom_synth_sabotage_tb.v"),
            emit_dom_synth_sabotage_tb_verilog(),
        )?;
        fs::write(
            p.join("sat").join("thermo_dom_synth_sabotage_sat.v"),
            emit_dom_synth_sabotage_sat_verilog(),
        )?;
        println!(
            "[+] Emitted 29 Ascon-128a (SAT-28) .. SystemVerilog DOM (SAT-33) & Synthesis-Sabotage Showcase (SAT-34) artifacts into {}",
            dir
        );
    }

    let report = run_open_source_silicon_benchmark(traces);
    let rendered = match fmt {
        "json" => benchmark_report_to_json(&report),
        "html" => benchmark_report_to_html(&report),
        _ => benchmark_report_to_markdown(&report),
    };

    if let Some(path) = out_path {
        if let Some(parent) = Path::new(&path).parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, &rendered)?;
        println!(
            "[+] Wrote Open-Source Silicon Leakage Benchmark ({}) to {} ({}/{} vulnerable caught, {}/{} DOM verified)",
            fmt,
            path,
            report.vulnerable_caught,
            report.cores.iter().filter(|c| !c.expected_secure).count(),
            report.hardened_verified,
            report.cores.iter().filter(|c| c.expected_secure).count()
        );
    } else {
        println!("{}", rendered);
    }

    if !report.all_expectations_met {
        return Err(
            "FAIL-CLOSED: Open-Source Silicon Leakage Benchmark expectation mismatch!".into(),
        );
    }
    Ok(())
}
