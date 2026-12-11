//! `thermo noc` — 4x4 2D Mesh NoC & 2.5D UCIe Chiplet Interconnect CLI (`v2.2.0`).

use thermo_sim::noc_mesh::{NocConfig, NocWorkload, run_noc_mesh_simulation};

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = NocConfig::default();
    let mut json_mode = false;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!(
                    "Usage: thermo noc [--workload allreduce|halo|transpose] [--packets <4..24>] [--json]"
                );
                return Ok(());
            }
            "--json" => json_mode = true,
            "--workload" => {
                i += 1;
                let v = args.get(i).ok_or("Missing value after --workload")?;
                cfg.workload = NocWorkload::parse_str(v);
            }
            "--packets" => {
                i += 1;
                cfg.packets_per_tile = args
                    .get(i)
                    .ok_or("Missing value after --packets")?
                    .parse()?;
            }
            other => return Err(format!("Unknown option for `thermo noc`: '{}'", other).into()),
        }
        i += 1;
    }

    let rep = run_noc_mesh_simulation(&cfg);
    if json_mode {
        println!("{}", rep.to_json());
        return Ok(());
    }

    let a = &rep.adaptive_deadlock_prone;
    let x = &rep.xy_deadlock_free;
    println!("================================================================================");
    println!("  THERMO_SIM v2.2.0 — 4x4 2D MESH NoC & 2.5D UCIe CHIPLET INTERCONNECT LAB");
    println!("================================================================================");
    println!(
        "  Workload: {} | 16 Routers (4 Chiplets) | {} flits injected",
        rep.config.workload.label(),
        x.total_flits_injected
    );
    println!("--------------------------------------------------------------------------------");
    println!(
        "  Policy                          | Delivered | Stalled | Deadlock | Avg Lat | UCIe Hops | pJ/bit"
    );
    println!(
        "  {:<31} | {:>9} | {:>7} | {:>8} | {:>6.1}c | {:>9} | {:>6.3}",
        a.policy,
        a.total_flits_delivered,
        a.stalled_flits,
        if a.deadlock_detected {
            "DEADLOCK"
        } else {
            "NO"
        },
        a.avg_latency_cycles,
        a.ucie_hops,
        a.avg_pj_per_bit
    );
    println!(
        "  {:<31} | {:>9} | {:>7} | {:>8} | {:>6.1}c | {:>9} | {:>6.3}",
        x.policy,
        x.total_flits_delivered,
        x.stalled_flits,
        if x.deadlock_detected {
            "DEADLOCK"
        } else {
            "0 (SAFE)"
        },
        x.avg_latency_cycles,
        x.ucie_hops,
        x.avg_pj_per_bit
    );
    println!("================================================================================");
    Ok(())
}
