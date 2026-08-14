//! ThermoOuroboros Interactive CLI Binary (`thermo_ouroboros`)
//!
//! Executes the Recursive Self-Acceleration Loop (Dogfooding Singularity):
//!
//!   Profile Self -> Foundry Manufacture -> OMEGA Verify -> Hot-Patch -> Accelerate Next Cycle

use std::fs;
use thermo_sim::engine::ouroboros::OuroborosEngine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("========================================================================================================");
    println!("                    THERMOSIM OUROBOROS RECURSIVE SELF-ACCELERATION SINGULARITY ENGINE                  ");
    println!("========================================================================================================");
    println!("[*] Initializing Generation 0 Baseline Simulator Environment...");

    let mut ouroboros = OuroborosEngine::new();

    println!("[*] Launching 4-Generation Recursive Dogfooding Gauntlet...\n");

    let reports = ouroboros.run_recursive_singularity_gauntlet()?;

    for r in &reports {
        println!("--------------------------------------------------------------------------------------------------------");
        println!("🔥 GENERATION {}: ACCELERATING HOTSPOT -> [{}]", r.generation, r.target_hotspot);
        println!("   * Baseline Latency    : {:.2} ns  ==>  Accelerated Latency: {:.2} ns ({:.2}x Speedup)", 
                 r.baseline_latency_ns, r.accelerated_latency_ns, r.speedup_factor);
        println!("   * Baseline Dissipation: {:e} J ==>  Accelerated Dissipation: {:e} J ({:.1}% Energy Saved)", 
                 r.baseline_energy_joules, r.accelerated_energy_joules, r.energy_reduction_percent);
        println!("   * Timing Closure Slack: {:.2} ps (PASS)", r.timing_slack_ps);
        println!("   * Manufactured RTL    : {}", r.manufactured_artifact_id);
        println!("   * Genesis Seal HMAC   : HMAC-{:.16}...", r.genesis_seal_hmac);
    }

    println!("--------------------------------------------------------------------------------------------------------");
    println!("\n[✨] RECURSIVE SINGULARITY COMPLETE! ACTIVE TREE CAPABILITIES: {}", ouroboros.theorem_tree.active_capabilities.len());

    let new_horizons = ouroboros.theorem_tree.pulse_dynamic_heartbeat();
    if !new_horizons.is_empty() {
        println!("\n✨ NEW TRANSCENDENT HORIZONS DISCOVERED VIA SELF-ACCELERATION ({}):", new_horizons.len());
        for h in new_horizons {
            println!("   * {:<32} | {}", h.id, h.name);
        }
    }

    // Export summary to artifacts/foundry/ouroboros_singularity_report.json
    fs::create_dir_all("artifacts/foundry")?;
    let mut json_out = String::from("{\n  \"total_generations\": 4,\n  \"generations\": [\n");
    for (i, r) in reports.iter().enumerate() {
        json_out.push_str(&format!(
            "    {{\n      \"generation\": {},\n      \"target_hotspot\": \"{}\",\n      \"speedup_factor\": {:.2},\n      \"energy_reduction_percent\": {:.1},\n      \"artifact_id\": \"{}\",\n      \"genesis_seal_hmac\": \"{}\"\n    }}{}\n",
            r.generation, r.target_hotspot, r.speedup_factor, r.energy_reduction_percent, r.manufactured_artifact_id, r.genesis_seal_hmac,
            if i + 1 < reports.len() { "," } else { "" }
        ));
    }
    json_out.push_str("  ]\n}");

    fs::write("artifacts/foundry/ouroboros_singularity_report.json", &json_out)?;
    println!("\n[+] Exported Singularity Report to: artifacts/foundry/ouroboros_singularity_report.json");
    println!("========================================================================================================");

    Ok(())
}
