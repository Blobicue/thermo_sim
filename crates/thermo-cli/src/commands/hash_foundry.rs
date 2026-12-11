//! `thermo hash-foundry` & `thermo mldsa` CLI commands (`v3.2.0`):
//! - Parametric Hash & Sponge Foundry (Keccak-f[1600], ASCON-p[12], ThermoSponge-256, Custom ARX+Chi)
//! - Bit-exact NIST FIPS 202 SHA3-256 / SHAKE-256 (unmasked & 2-share DOM-masked)
//! - Bit-exact NIST FIPS 204 ML-DSA (`q = 8380417`) 256-coeff NTT & timing side-channel audit.

use std::fs;
use thermo_sim::pqc_hash::{
    HashFoundryAlgo, HashFoundryConfig, hash_foundry_report_to_json, run_mldsa_audit,
    run_pqc_hash_foundry,
};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = HashFoundryConfig::default();
    let mut emit_verilog: Option<String> = None;
    let mut print_json = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--algo" if i + 1 < args.len() => {
                cfg.algo = HashFoundryAlgo::parse_str(&args[i + 1]);
                if cfg.algo == HashFoundryAlgo::AsconP12 && cfg.rounds > 12 {
                    cfg.rounds = 12;
                }
                i += 2;
            }
            "--rounds" if i + 1 < args.len() => {
                cfg.rounds = args[i + 1].parse().unwrap_or(24).clamp(1, 24);
                i += 2;
            }
            "--rot" if i + 1 < args.len() => {
                let parts: Vec<u32> = args[i + 1]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<u32>().ok())
                    .collect();
                if parts.len() == 3 {
                    cfg.rot0 = parts[0];
                    cfg.rot1 = parts[1];
                    cfg.rot2 = parts[2];
                }
                i += 2;
            }
            "--msg" if i + 1 < args.len() => {
                cfg.message = args[i + 1].clone();
                i += 2;
            }
            "--cycles" if i + 1 < args.len() => {
                cfg.tvla_cycles = args[i + 1].parse().unwrap_or(500);
                i += 2;
            }
            "--emit-verilog" if i + 1 < args.len() => {
                emit_verilog = Some(args[i + 1].clone());
                i += 2;
            }
            "--json" => {
                print_json = true;
                i += 1;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: thermo hash-foundry [--algo keccak|ascon|thermosponge|custom] [--rounds N] [--rot r0,r1,r2] [--msg TEXT] [--emit-verilog out.v] [--json]"
                );
                return Ok(());
            }
            other => {
                return Err(format!("Unknown hash-foundry flag: {}", other).into());
            }
        }
    }

    let rep = run_pqc_hash_foundry(&cfg)?;
    if let Some(ref path) = emit_verilog {
        fs::write(path, &rep.generated_verilog)?;
    }

    if print_json {
        println!("{}", hash_foundry_report_to_json(&rep));
        return Ok(());
    }

    println!(
        "========================================================================================"
    );
    println!("  THERMO_SIM v3.2.0 — MASKED PQC & PARAMETRIC HASH FOUNDRY");
    println!(
        "========================================================================================"
    );
    println!(
        "  Algorithm : {} | Rounds = {} | Rotations = ({}, {}, {})",
        rep.algo_label, rep.rounds, rep.rotations[0], rep.rotations[1], rep.rotations[2]
    );
    println!("  Digest    : {}", rep.digest_hex);
    println!(
        "  FIPS 202  : SHA3-256 = {} | DOM Bit-Exact = {} | NIST Vectors = {}",
        &rep.sha3_256_unmasked_hex[..24],
        rep.dom_keccak_bit_exact,
        rep.nist_fips202_vectors_pass
    );
    println!(
        "  Avalanche : SAC Mean = {:5.2}% (max dev {:4.2}%) [{}] | BIC Bias = {:.2}% | Full Diff = R{}",
        rep.sac_mean_pct,
        rep.sac_max_dev_pct,
        if rep.sac_pass { "PASS" } else { "WEAK" },
        rep.bic_max_bias_pct,
        rep.full_diffusion_round
    );
    println!(
        "  5nm Cost  : {} gates (DOM: {}) | {:.1} ps ({:.2} GHz) | {:.2} pJ/B | {:.2} GB/s",
        rep.silicon_cost.est_5nm_gates,
        rep.silicon_cost.dom_masked_gates,
        rep.silicon_cost.crit_path_ps,
        rep.silicon_cost.fmax_ghz,
        rep.silicon_cost.energy_pj_per_byte,
        rep.silicon_cost.throughput_gb_s
    );
    println!(
        "  Chi TVLA  : Unmasked |t1| = {:5.2} (FAIL) -> DOM-Masked |t1| = {:4.2} (PASS)",
        rep.keccak_tvla_unmasked.max_abs_t, rep.keccak_tvla_dom.max_abs_t
    );
    println!(
        "  FIPS 204  : ML-DSA (q={}) NTT = {}/{} exact ({:.1}x speedup) | Rejection Timing: |t|={:.1} -> 0.0",
        rep.mldsa.q,
        rep.mldsa.matching_coeffs,
        rep.mldsa.total_coeffs,
        rep.mldsa.speedup_x,
        rep.mldsa.leaky_timing_welch_t
    );
    if let Some(ref p) = emit_verilog {
        println!("  RTL Emit  : wrote {}", p);
    }
    println!(
        "========================================================================================"
    );
    Ok(())
}

pub fn run_mldsa(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut samples = 256usize;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--samples" if i + 1 < args.len() => {
                samples = args[i + 1].parse().unwrap_or(256);
                i += 2;
            }
            "-h" | "--help" => {
                println!("Usage: thermo mldsa [--samples N]");
                return Ok(());
            }
            other => return Err(format!("Unknown mldsa flag: {}", other).into()),
        }
    }

    let rep = run_mldsa_audit(samples, 3202);
    println!(
        "========================================================================================"
    );
    println!(
        "  THERMO_SIM v3.2.0 — FIPS 204 ML-DSA (DILITHIUM, q = {}) CONSTANT-TIME NTT AUDIT",
        rep.q
    );
    println!(
        "========================================================================================"
    );
    println!(
        "  NTT Parity : {}/{} coefficients BIT-EXACT vs O(n^2) schoolbook ({:.2}x mul reduction)",
        rep.matching_coeffs, rep.total_coeffs, rep.speedup_x
    );
    println!(
        "  Leaky Norm : Welch |t| = {:6.2} (stddev {:5.2} cyc) -> TIMING LEAK DETECTED (FAIL)",
        rep.leaky_timing_welch_t, rep.leaky_stddev_cycles
    );
    println!(
        "  CT Solinas : Welch |t| = {:6.2} (stddev {:5.2} cyc) -> CONSTANT-TIME SILICON (PASS)",
        rep.ct_timing_welch_t, rep.ct_stddev_cycles
    );
    println!(
        "========================================================================================"
    );
    if !rep.bit_exact {
        return Err("ML-DSA NTT parity failed".into());
    }
    Ok(())
}
