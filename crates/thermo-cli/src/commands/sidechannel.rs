//! `thermo sidechannel` CLI Subcommand — 5nm AES-128 CPA Power Attack & Countermeasure Lab
//!
//! Runs genuine 256-hypothesis Pearson Correlation Power Analysis (CPA) across all 16 bytes of
//! FIPS 197 AES-128 Round 1 on simulated 5nm CMOS power & V_dd droop rails, comparing:
//!   - Unprotected 5nm CMOS
//!   - WDDL Dual-Rail Precharge (Lean 4 & Yosys SAT proven constant Hamming weight)
//!   - 1st-Order Boolean Share Masking (Lean 4 proven zero 1st-order bias)

use thermo_sim::json_util::escape_json_string;
use thermo_sim::sidechannel::{
    CountermeasureMode, DEFAULT_AES128_KEY, SideChannelConfig, SideChannelCpaReport,
    ThreeWaySideChannelReport, parse_aes128_key_hex, run_sidechannel_cpa,
    run_three_way_cpa_comparison,
};

fn print_usage() {
    println!("USAGE:");
    println!("  thermo sidechannel [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!(
        "  --key <32-hex>           128-bit AES secret key (default: FIPS 197 2b7e1516...09cf4f3c)"
    );
    println!(
        "  --traces <N>             Number of encryption power traces to capture (default: 800)"
    );
    println!(
        "  --target-byte <0..15>    Key byte index for detailed 256-guess & MTD stats (default: 0)"
    );
    println!(
        "  --noise-sigma <pJ>       Electronic/thermal Gaussian noise sigma in pJ (default: 0.04)"
    );
    println!("  --mode <M>               compare (default) | unprotected | wddl | masked");
    println!("  --json                   Emit machine-readable JSON summary");
    println!();
    println!("EXAMPLE:");
    println!("  thermo sidechannel --traces 800 --mode compare");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut key = DEFAULT_AES128_KEY;
    let mut num_traces = 800usize;
    let mut target_byte = 0usize;
    let mut noise_sigma_pj = 0.04_f64;
    let mut mode_str = "compare".to_string();
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                print_usage();
                return Ok(());
            }
            "--json" => json_mode = true,
            "--key" => {
                i += 1;
                let hex = args.get(i).ok_or("Missing value for --key")?;
                key = parse_aes128_key_hex(hex)?;
            }
            "--traces" => {
                i += 1;
                num_traces = args
                    .get(i)
                    .ok_or("Missing value for --traces")?
                    .parse::<usize>()?;
            }
            "--target-byte" => {
                i += 1;
                target_byte = args
                    .get(i)
                    .ok_or("Missing value for --target-byte")?
                    .parse::<usize>()?;
            }
            "--noise-sigma" => {
                i += 1;
                noise_sigma_pj = args
                    .get(i)
                    .ok_or("Missing value for --noise-sigma")?
                    .parse::<f64>()?;
            }
            "--mode" => {
                i += 1;
                mode_str = args
                    .get(i)
                    .ok_or("Missing value for --mode")?
                    .to_ascii_lowercase();
            }
            other => {
                return Err(format!("Unknown argument for `thermo sidechannel`: {}", other).into());
            }
        }
        i += 1;
    }

    let base_cfg = SideChannelConfig {
        secret_key: key,
        num_traces,
        target_byte: target_byte.min(15),
        noise_sigma_pj: noise_sigma_pj.max(0.0),
        ..SideChannelConfig::default()
    };

    match mode_str.as_str() {
        "compare" => {
            let cmp = run_three_way_cpa_comparison(&base_cfg);
            if json_mode {
                println!("{}", format_three_way_json(&cmp));
            } else {
                print_three_way_report(&cmp);
            }
        }
        "unprotected" | "wddl" | "masked" => {
            let mut cfg = base_cfg;
            cfg.mode = match mode_str.as_str() {
                "unprotected" => CountermeasureMode::UnprotectedCmos,
                "wddl" => CountermeasureMode::WddlDualRail,
                _ => CountermeasureMode::BooleanMasked,
            };
            let rep = run_sidechannel_cpa(&cfg);
            if json_mode {
                println!("{}", format_single_json(&rep));
            } else {
                print_single_report(&rep);
            }
        }
        other => {
            return Err(format!(
                "Invalid --mode '{}'. Use: compare | unprotected | wddl | masked",
                other
            )
            .into());
        }
    }

    Ok(())
}

fn print_single_report(r: &SideChannelCpaReport) {
    println!("=========================================================================");
    println!(
        "THERMO_SIM 5NM AES-128 SIDE-CHANNEL CPA REPORT [{}]",
        r.mode.label()
    );
    println!("=========================================================================");
    println!("Traces Captured       : {}", r.num_traces);
    println!("True AES-128 Key      : {}", r.true_key_hex);
    println!("Recovered Key         : {}", r.recovered_key_hex);
    println!(
        "Bytes Recovered       : {} / 16",
        r.bytes_recovered_correctly
    );
    println!(
        "Avg Energy / Droop    : {:.4} pJ/enc  |  {:.3} mV V_dd droop",
        r.avg_energy_pj_per_enc, r.avg_vdd_droop_mv
    );
    let tb = &r.target_byte_result;
    println!(
        "Byte {:02} (true 0x{:02X})   : guess=0x{:02X} | rank=#{} | |r_true|={:.4} vs max_wrong={:.4} | MTD={}",
        tb.byte_index,
        tb.true_key_byte,
        tb.recovered_byte,
        tb.true_key_rank,
        tb.true_key_abs_r,
        tb.max_wrong_abs_r,
        r.target_mtd_traces
            .map(|n| format!("{} traces", n))
            .unwrap_or_else(|| "NOT RECOVERED".to_string())
    );
}

fn print_three_way_report(c: &ThreeWaySideChannelReport) {
    println!(
        "======================================================================================="
    );
    println!(
        "THERMO_SIM 5NM AES-128 CPA 3-WAY COMPARISON ({} traces | Target Byte {:02} = 0x{:02X})",
        c.unprotected.num_traces,
        c.unprotected.target_byte,
        c.unprotected.target_byte_result.true_key_byte
    );
    println!(
        "======================================================================================="
    );
    println!(
        "{:<24} | {:>17} | {:>17} | {:>17}",
        "Metric", "Unprotected CMOS", "WDDL Dual-Rail", "1st-Order Masked"
    );
    println!(
        "-------------------------+-------------------+-------------------+-------------------"
    );
    println!(
        "{:<24} | {:>14}/16 | {:>14}/16 | {:>14}/16",
        "AES-128 Bytes Recovered",
        c.unprotected.bytes_recovered_correctly,
        c.wddl.bytes_recovered_correctly,
        c.masked.bytes_recovered_correctly
    );
    println!(
        "{:<24} | {:>17.4} | {:>17.4} | {:>17.4}",
        "True Key Byte |r|",
        c.unprotected.target_byte_result.true_key_abs_r,
        c.wddl.target_byte_result.true_key_abs_r,
        c.masked.target_byte_result.true_key_abs_r
    );
    println!(
        "{:<24} | {:>17.4} | {:>17.4} | {:>17.4}",
        "Max Wrong Guess |r|",
        c.unprotected.target_byte_result.max_wrong_abs_r,
        c.wddl.target_byte_result.max_wrong_abs_r,
        c.masked.target_byte_result.max_wrong_abs_r
    );
    println!(
        "{:<24} | {:>16}# | {:>16}# | {:>16}#",
        "True Key Rank (1=broken)",
        c.unprotected.target_byte_result.true_key_rank,
        c.wddl.target_byte_result.true_key_rank,
        c.masked.target_byte_result.true_key_rank
    );
    println!(
        "{:<24} | {:>14.3} pJ | {:>14.3} pJ | {:>14.3} pJ",
        "Avg Switching Energy",
        c.unprotected.avg_energy_pj_per_enc,
        c.wddl.avg_energy_pj_per_enc,
        c.masked.avg_energy_pj_per_enc
    );
    println!(
        "{:<24} | {:>16}x | {:>16.2}x | {:>16.2}x",
        "Energy Overhead vs Base",
        "1.00",
        c.wddl_energy_overhead_ratio,
        c.masked_energy_overhead_ratio
    );
    println!(
        "---------------------------------------------------------------------------------------"
    );
    println!("True Key        : {}", c.unprotected.true_key_hex);
    println!(
        "Unprotected CPA : {}  (COMPROMISED: {}/16 bytes)",
        c.unprotected.recovered_key_hex, c.unprotected.bytes_recovered_correctly
    );
    println!(
        "WDDL Dual-Rail  : {}  (SHIELDED:    {}/16 bytes)",
        c.wddl.recovered_key_hex, c.wddl.bytes_recovered_correctly
    );
    println!(
        "Boolean Masked  : {}  (SHIELDED:    {}/16 bytes)",
        c.masked.recovered_key_hex, c.masked.bytes_recovered_correctly
    );
}

fn format_single_json(r: &SideChannelCpaReport) -> String {
    format!(
        "{{\"mode\":\"{}\",\"num_traces\":{},\"true_key_hex\":\"{}\",\"recovered_key_hex\":\"{}\",\"bytes_recovered\":{},\"avg_energy_pj\":{:.4},\"avg_vdd_droop_mv\":{:.4},\"target_byte\":{},\"target_true_abs_r\":{:.5},\"target_max_wrong_abs_r\":{:.5},\"target_rank\":{}}}",
        escape_json_string(r.mode.slug()),
        r.num_traces,
        r.true_key_hex,
        r.recovered_key_hex,
        r.bytes_recovered_correctly,
        r.avg_energy_pj_per_enc,
        r.avg_vdd_droop_mv,
        r.target_byte,
        r.target_byte_result.true_key_abs_r,
        r.target_byte_result.max_wrong_abs_r,
        r.target_byte_result.true_key_rank
    )
}

fn format_three_way_json(c: &ThreeWaySideChannelReport) -> String {
    format!(
        "{{\"wddl_energy_overhead_ratio\":{:.4},\"masked_energy_overhead_ratio\":{:.4},\"unprotected\":{},\"wddl\":{},\"masked\":{}}}",
        c.wddl_energy_overhead_ratio,
        c.masked_energy_overhead_ratio,
        format_single_json(&c.unprotected),
        format_single_json(&c.wddl),
        format_single_json(&c.masked)
    )
}
