//! `thermo llm` — Multi-Chiplet Quantized LLM Inference Engine CLI (`v2.3.0`).

use thermo_sim::llm_inference::{
    LlmConfig, LlmModelPreset, LlmParallelism, LlmPrecision, llm_report_to_json, run_llm_inference,
};
use thermo_sim::soc_tapeout::PdkNode;

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = LlmConfig::default();
    let mut json_out = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--model" if i + 1 < args.len() => {
                cfg.model = LlmModelPreset::parse_str(&args[i + 1]);
                i += 2;
            }
            "--precision" if i + 1 < args.len() => {
                cfg.precision = LlmPrecision::parse_str(&args[i + 1]);
                i += 2;
            }
            "--parallel" if i + 1 < args.len() => {
                cfg.parallelism = LlmParallelism::parse_str(&args[i + 1]);
                i += 2;
            }
            "--ctx" | "--context" if i + 1 < args.len() => {
                cfg.context_len = args[i + 1].parse().unwrap_or(4096);
                i += 2;
            }
            "--batch" if i + 1 < args.len() => {
                cfg.batch_size = args[i + 1].parse().unwrap_or(8);
                i += 2;
            }
            "--pdk" if i + 1 < args.len() => {
                cfg.pdk = PdkNode::parse_str(&args[i + 1]);
                i += 2;
            }
            "--json" => {
                json_out = true;
                i += 1;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: thermo llm [--model llama8b|mixtral|llama70b] [--precision w4a8|w8a8|fp16] [--parallel tp|moe] [--ctx 512..32768] [--batch 1..64] [--pdk 5nm|7nm|130nm] [--json]"
                );
                return Ok(());
            }
            _ => {
                i += 1;
            }
        }
    }

    let r = run_llm_inference(&cfg);
    if json_out {
        println!("{}", llm_report_to_json(&r));
        return Ok(());
    }

    println!(
        "=========================================================================================="
    );
    println!(
        "  THERMO_SIM v2.3.0 — MULTI-CHIPLET QUANTIZED LLM INFERENCE ENGINE (4x4 UCIe + SYSTOLIC)"
    );
    println!(
        "=========================================================================================="
    );
    println!(
        "  Model       : {} ({:.2}B total / {:.2}B active)",
        r.model_spec.label, r.model_spec.total_params_b, r.model_spec.active_params_b
    );
    println!(
        "  Config      : {} | PDK={} | Ctx={} | Batch={}",
        r.config.parallelism.label(),
        r.pdk_label,
        r.config.context_len,
        r.config.batch_size
    );
    println!(
        "  Micro-Audit : W4A8={} | W8A8={} | KV-Attn={} | Ring-AllReduce={} | Top2-MoE={} ({} MACs, {})",
        if r.micro_audit.w4a8_mac_exact {
            "EXACT"
        } else {
            "FAIL"
        },
        if r.micro_audit.w8a8_mac_exact {
            "EXACT"
        } else {
            "FAIL"
        },
        if r.micro_audit.attention_kv_exact {
            "EXACT"
        } else {
            "FAIL"
        },
        if r.micro_audit.ring_allreduce_exact {
            "EXACT"
        } else {
            "FAIL"
        },
        if r.micro_audit.moe_top2_optimal_exact {
            "EXACT"
        } else {
            "FAIL"
        },
        r.micro_audit.total_macs_checked,
        r.micro_audit.output_checksum_hex,
    );
    println!(
        "  Coupled NoC : {}/{} XY flits delivered (0 deadlocks) | {} UCIe hops | avg {:.1}c | {:.3} pJ/bit",
        r.noc_xy_delivered,
        r.noc_xy_injected,
        r.noc_ucie_hops,
        r.noc_avg_latency_cyc,
        r.noc_pj_per_bit
    );
    println!(
        "------------------------------------------------------------------------------------------"
    );
    println!(
        "  {:<8} | {:>7} | {:>8} | {:>10} | {:>10} | {:>8} | {:>6} | {:>9} | {:>8}",
        "Prec", "Wts(GB)", "KV(MB)", "Prefill", "Decode", "TPOT", "Temp", "tok/s/W", "mJ/tok"
    );
    for b in &r.benchmarks {
        println!(
            "  {:<8} | {:>7.2} | {:>6.1}{:<2} | {:>8.0}/s | {:>8.1}/s | {:>6.2}ms | {:>5.1}C | {:>9.2} | {:>8.2}",
            b.precision.slug().to_uppercase(),
            b.weight_footprint_gb,
            b.kv_cache_mb,
            if b.kv_fits_in_sram { "*" } else { "" },
            b.prefill_tok_per_s,
            b.decode_sustained_tok_per_s,
            b.decode_tpot_ms,
            b.peak_temp_c,
            b.tok_per_s_per_w,
            b.total_energy_mj
        );
    }
    println!(
        "------------------------------------------------------------------------------------------"
    );
    println!(
        "  W4A8 Advantage : {:.2}x decode speedup vs FP16 ({:.2}x vs W8A8) | {:.2}x lower energy/token (* = SRAM KV-Cache hit)",
        r.w4a8_vs_fp16_decode_speedup,
        r.w4a8_vs_w8a8_decode_speedup,
        r.w4a8_vs_fp16_energy_saving_x
    );
    println!(
        "=========================================================================================="
    );
    Ok(())
}
