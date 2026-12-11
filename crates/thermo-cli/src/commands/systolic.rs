//! `thermo systolic` — 5nm Weight-Stationary Systolic AI / Tensor Core & Tiled Attention CLI.

use thermo_sim::systolic_array::{SystolicConfig, SystolicWorkload, run_systolic_simulation};

fn print_usage() {
    println!("Usage: thermo systolic [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("  --workload <compare|gemm|attention>  Workload mode (default: compare)");
    println!("  --array-dim <4|8|16>                 Systolic array dimension N x N (default: 8)");
    println!("  --matrix-dim <16..64>                Square matrix / sequence dim (default: 32)");
    println!("  --sram-kb <16..4096>                 On-chip SRAM budget in KB (default: 256)");
    println!("  --seed <u64>                         Deterministic PRNG seed");
    println!("  --json                               Emit machine-readable JSON report");
    println!("  -h, --help                           Print this help message");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = SystolicConfig::default();
    let mut json_mode = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(());
            }
            "--json" => {
                json_mode = true;
            }
            "--workload" => {
                i += 1;
                if let Some(val) = args.get(i) {
                    cfg.workload = SystolicWorkload::parse_str(val);
                } else {
                    return Err("Missing value after --workload".into());
                }
            }
            "--array-dim" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("Missing value after --array-dim")?
                    .parse::<usize>()?;
                cfg.array_dim = val;
            }
            "--matrix-dim" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("Missing value after --matrix-dim")?
                    .parse::<usize>()?;
                cfg.matrix_dim = val;
            }
            "--sram-kb" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("Missing value after --sram-kb")?
                    .parse::<usize>()?;
                cfg.sram_kb = val;
            }
            "--seed" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("Missing value after --seed")?
                    .parse::<u64>()?;
                cfg.seed = val;
            }
            other => {
                return Err(format!("Unknown option for `thermo systolic`: '{}'", other).into());
            }
        }
        i += 1;
    }

    let report = run_systolic_simulation(&cfg);
    if json_mode {
        println!("{}", report.to_json());
        return Ok(());
    }

    let c = &report.config;
    let t = &report.tiled_sram;
    let n = &report.naive_dram;
    let v = &report.verification;

    println!("================================================================================");
    println!("  THERMO_SIM v1.6.0 — 5nm WEIGHT-STATIONARY SYSTOLIC AI / TENSOR CORE LAB");
    println!("================================================================================");
    println!(
        "  Workload: {:<10} | Array: {}x{} ({} PEs @ 4.20 GHz) | Matrix/Seq: {}x{} | SRAM: {} KB",
        c.workload.as_str(),
        c.array_dim,
        c.array_dim,
        c.array_dim * c.array_dim,
        c.matrix_dim,
        c.matrix_dim,
        c.sram_kb
    );
    println!("--------------------------------------------------------------------------------");
    println!("  [1] BIT-EXACT MATHEMATICAL VERIFICATION (vs. Golden Schoolbook INT32)");
    println!(
        "      GEMM INT8xINT8->INT32 : {}/{} exact (max_err = {}, status = {})",
        v.gemm_exact_elements,
        v.gemm_total_elements,
        v.gemm_max_abs_error,
        if v.gemm_bit_exact {
            "BIT-EXACT PASS"
        } else {
            "FAIL"
        }
    );
    if v.attention_executed {
        println!(
            "      Tiled Attn (Q*K^T*V)  : {}/{} exact (max_err = {}, SRAM score saved = {} B, {:.2}x DRAM cut)",
            v.attention_exact_elements,
            v.attention_total_elements,
            v.attention_max_abs_error,
            v.attention_sram_score_bytes_saved,
            v.attention_dram_reduction_factor
        );
    }
    println!("--------------------------------------------------------------------------------");
    println!("  [2] A/B ROOFLINE & 5nm THERMODYNAMIC COMPARISON");
    println!(
        "      Metric                   | Tiled WS SRAM ({}x{}) | Naive DRAM-Stream | Advantage",
        c.array_dim, c.array_dim
    );
    println!(
        "      -------------------------+----------------------+-------------------+----------"
    );
    println!(
        "      Off-Chip DRAM Traffic    | {:>16} B   | {:>13} B   | {:.2}x less",
        t.dram_bytes, n.dram_bytes, report.dram_reduction_factor
    );
    println!(
        "      Arithmetic Intensity     | {:>13.2} OP/B   | {:>10.2} OP/B   | {}",
        t.arithmetic_intensity_ops_per_byte, n.arithmetic_intensity_ops_per_byte, t.roofline_regime
    );
    println!(
        "      Effective Throughput     | {:>13.3} TOPS   | {:>10.3} TOPS   | {:.2}x faster",
        t.effective_tops, n.effective_tops, report.speedup_factor
    );
    println!(
        "      Total Energy / MAC       | {:>12.3} pJ/MAC  | {:>9.3} pJ/MAC  | {:.2}x greener",
        t.total_pj_per_mac, n.total_pj_per_mac, report.energy_reduction_factor
    );
    println!(
        "        Compute / SRAM / DRAM  | {:.3} / {:.3} / {:.3} | {:.3} / {:.3} / {:.3} | pJ/MAC",
        t.compute_pj_per_mac,
        t.sram_pj_per_mac,
        t.dram_pj_per_mac,
        n.compute_pj_per_mac,
        n.sram_pj_per_mac,
        n.dram_pj_per_mac
    );
    println!(
        "      Efficiency (TOPS/W)      | {:>11.2} TOPS/W   | {:>8.2} TOPS/W   | zero-gate {:.1}%",
        t.tops_per_watt, n.tops_per_watt, report.zero_skip_savings_pct
    );
    println!(
        "      5nm PDN Min Vdd / Peak T | {:.4} V / {:>5.1} C   | {:.4} V / {:>5.1} C | {} frames",
        t.min_vdd_volts,
        t.peak_temp_c,
        n.min_vdd_volts,
        n.peak_temp_c,
        report.wavefront_frames.len()
    );
    println!("================================================================================");

    Ok(())
}
