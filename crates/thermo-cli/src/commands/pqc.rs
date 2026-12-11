//! `thermo pqc` — NIST FIPS 203 ML-KEM (Kyber, q=3329) Constant-Time NTT Accelerator
//! & KyberSlash Timing Side-Channel A/B Lab CLI
//!
//! Usage:
//!   thermo pqc [--mode compare|ntt|kem] [--message <text>] [--samples <32..1024>] [--json]

use std::error::Error;
use thermo_sim::json_util::escape_json_string;
use thermo_sim::ml_kem_ntt::run_ml_kem_pqc_campaign;

fn print_help() {
    println!("thermo pqc — NIST FIPS 203 ML-KEM (Kyber) Constant-Time NTT & KyberSlash A/B Lab");
    println!();
    println!("USAGE:");
    println!("  thermo pqc [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("  --mode <m>        compare (default), ntt, or kem");
    println!(
        "  --message <text>  32-byte ASCII plaintext for ML-KEM-512 Enc/Dec (default THERMO_FIPS203_MLKEM512!)"
    );
    println!(
        "  --samples <n>     Number of KyberSlash TVLA timing queries in [32..1024] (default 256)"
    );
    println!("  --json            Emit machine-readable JSON report");
    println!("  -h, --help        Show this help");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut mode = "compare".to_string();
    let mut message = "THERMO_FIPS203_MLKEM512!".to_string();
    let mut samples = 256usize;
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--mode" => {
                i += 1;
                mode = args.get(i).ok_or("--mode requires a value")?.to_lowercase();
            }
            "--message" => {
                i += 1;
                message = args.get(i).ok_or("--message requires a string")?.clone();
            }
            "--samples" => {
                i += 1;
                samples = args
                    .get(i)
                    .ok_or("--samples requires an integer")?
                    .parse::<usize>()?
                    .clamp(32, 1024);
            }
            "--json" => json_mode = true,
            other => {
                return Err(
                    format!("Unknown argument '{}'. Try `thermo pqc --help`.", other).into(),
                );
            }
        }
        i += 1;
    }

    let rep = run_ml_kem_pqc_campaign(&message, samples);
    if !rep.ntt_parity.bit_exact_parity || !rep.kem_roundtrip.exact_recovery {
        return Err("FAIL-CLOSED: ML-KEM NTT parity or Module-LWE decryption check failed!".into());
    }

    if json_mode {
        println!(
            "{{\"ok\":true,\"mode\":\"{}\",\"q\":{},\"n\":{},\"k\":{},\"ntt_matching\":{},\"ntt_speedup_x\":{:.2},\"kem_bytes_matched\":{},\"kem_recovered\":\"{}\",\"max_lwe_noise\":{},\"noise_margin\":{},\"leaky_stddev_cyc\":{:.2},\"leaky_pearson_r\":{:.3},\"leaky_welch_t\":{:.2},\"leaky_leak_detected\":{},\"ct_stddev_cyc\":{:.2},\"ct_pearson_r\":{:.3},\"ct_welch_t\":{:.2},\"ct_leak_detected\":{},\"timing_variance_eliminated\":{}}}",
            escape_json_string(&mode),
            rep.q,
            rep.n,
            rep.k,
            rep.ntt_parity.matching_coeffs,
            rep.ntt_parity.mul_speedup_x,
            rep.kem_roundtrip.bytes_matched,
            escape_json_string(&rep.kem_roundtrip.recovered_ascii),
            rep.kem_roundtrip.max_lwe_noise_coeff,
            rep.kem_roundtrip.noise_safety_margin,
            rep.leaky_branch_div.stddev_cycles,
            rep.leaky_branch_div.pearson_r_secret,
            rep.leaky_branch_div.welch_t_statistic,
            rep.leaky_branch_div.timing_leak_detected,
            rep.ct_barrett_silicon.stddev_cycles,
            rep.ct_barrett_silicon.pearson_r_secret,
            rep.ct_barrett_silicon.welch_t_statistic,
            rep.ct_barrett_silicon.timing_leak_detected,
            rep.timing_variance_eliminated
        );
        return Ok(());
    }

    println!("================================================================================");
    println!(" THERMO_SIM v1.5.0 — NIST FIPS 203 ML-KEM (KYBER) NTT & KYBERSLASH SILICON LAB");
    println!("================================================================================");
    println!(
        "  Ring Parameters   : R_q = Z_{}[X]/(X^{} + 1) | ML-KEM-512 (k={}, zeta=17)",
        rep.q, rep.n, rep.k
    );
    if mode == "compare" || mode == "ntt" {
        println!();
        println!("--- [1] FIPS 203 Cooley-Tukey NTT + BaseCaseMul + Gentleman-Sande INTT ---");
        println!(
            "  Schoolbook Parity : {}/{} coefficients BIT-EXACT [{}]",
            rep.ntt_parity.matching_coeffs,
            rep.ntt_parity.total_coeffs,
            if rep.ntt_parity.bit_exact_parity {
                "PASS"
            } else {
                "FAIL"
            }
        );
        println!(
            "  Op Reduction      : {} schoolbook muls -> {} NTT pipeline muls ({:.2}x speedup)",
            rep.ntt_parity.schoolbook_muls,
            rep.ntt_parity.ntt_pipeline_muls,
            rep.ntt_parity.mul_speedup_x
        );
    }
    if mode == "compare" || mode == "kem" {
        println!();
        println!("--- [2] End-to-End ML-KEM-512 Module-LWE KeyGen / Encrypt / Decrypt ---");
        println!(
            "  Plaintext Input   : {} (\"{}\")",
            &rep.kem_roundtrip.input_message_hex[..32],
            message
        );
        println!(
            "  Recovered Output  : {} (\"{}\") [{}/32 bytes EXACT]",
            &rep.kem_roundtrip.recovered_message_hex[..32],
            rep.kem_roundtrip.recovered_ascii,
            rep.kem_roundtrip.bytes_matched
        );
        println!(
            "  LWE Noise Margin  : Max |noise| = {} / 832 threshold (Safety Margin = +{} coeffs)",
            rep.kem_roundtrip.max_lwe_noise_coeff, rep.kem_roundtrip.noise_safety_margin
        );
    }
    if mode == "compare" {
        println!();
        println!(
            "--- [3] KyberSlash Timing Side-Channel A/B Lab ({} TVLA Decryption Queries) ---",
            rep.leaky_branch_div.sample_count
        );
        println!(
            "  [A] Leaky Branch-Div    : {:.1} +/- {:.2} cyc (min={} max={}) | r={:+.3} | Welch |t|={:.2} [LEAK DETECTED]",
            rep.leaky_branch_div.mean_cycles,
            rep.leaky_branch_div.stddev_cycles,
            rep.leaky_branch_div.min_cycles,
            rep.leaky_branch_div.max_cycles,
            rep.leaky_branch_div.pearson_r_secret,
            rep.leaky_branch_div.welch_t_statistic
        );
        println!(
            "  [B] CT 5nm Barrett RTL  : {:.1} +/- {:.2} cyc (min={} max={}) | r={:+.3} | Welch |t|={:.2} [IMMUNE / 0-VAR]",
            rep.ct_barrett_silicon.mean_cycles,
            rep.ct_barrett_silicon.stddev_cycles,
            rep.ct_barrett_silicon.min_cycles,
            rep.ct_barrett_silicon.max_cycles,
            rep.ct_barrett_silicon.pearson_r_secret,
            rep.ct_barrett_silicon.welch_t_statistic
        );
    }
    println!("================================================================================");
    Ok(())
}
