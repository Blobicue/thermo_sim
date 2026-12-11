//! `thermo dom` — Glitch-Resistant Domain-Oriented Masking (DOM) & 3-Way TVLA CLI (`v2.2.0`).

use thermo_sim::dom_masking::{DomConfig, run_dom_masking_campaign};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = DomConfig::default();
    let mut json_mode = false;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("Usage: thermo dom [--traces <1000..8000>] [--json]");
                return Ok(());
            }
            "--json" => json_mode = true,
            "--traces" => {
                i += 1;
                cfg.num_traces = args.get(i).ok_or("Missing value after --traces")?.parse()?;
            }
            other => return Err(format!("Unknown option for `thermo dom`: '{}'", other).into()),
        }
        i += 1;
    }

    let rep = run_dom_masking_campaign(&cfg);
    if json_mode {
        println!("{}", rep.to_json());
        return Ok(());
    }

    println!("================================================================================");
    println!("  THERMO_SIM v2.2.0 — GLITCH-RESISTANT DOMAIN-ORIENTED MASKING (DOM) TVLA LAB");
    println!("================================================================================");
    println!(
        "  2-Share Masked AES-128 S-Box : {}/256 exact ({})",
        rep.aes_sbox_exact_count,
        if rep.aes_sbox_bit_exact {
            "BIT-EXACT PASS"
        } else {
            "FAIL"
        }
    );
    println!(
        "  2-Share Masked ML-KEM B2A    : {}/256 exact ({})",
        rep.mlkem_b2a_exact_count,
        if rep.mlkem_b2a_bit_exact {
            "BIT-EXACT PASS"
        } else {
            "FAIL"
        }
    );
    println!("--------------------------------------------------------------------------------");
    println!(
        "  Architecture                             | Max |t| | Limit | Latency | Area  | Verdict"
    );
    for m in [&rep.unmasked, &rep.naive_masked_glitch, &rep.dom_registered] {
        println!(
            "  {:<40} | {:>7.2} |  4.50 | {:>5} cy | {:>4.2}x | {}",
            m.label,
            m.max_abs_t,
            m.latency_cycles,
            m.area_overhead_x,
            if m.leak_detected {
                "LEAK (FAIL)"
            } else {
                "SAFE (PASS)"
            }
        );
    }
    println!("================================================================================");
    Ok(())
}
