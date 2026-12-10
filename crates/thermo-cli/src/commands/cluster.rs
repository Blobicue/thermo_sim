//! `thermo cluster` CLI Subcommand — Concurrent 8-Core Thermal-Aware Scheduler & A/B Comparison
//!
//! Runs 1–8 `.thermo` workloads concurrently on the 2x4 CCD `MultiCoreProcessor7800X3D`,
//! supporting side-by-side `StaticPinned` vs. `ThermalAware` migration A/B comparisons,
//! CSV trace export (compatible with `artifacts/dag/trace_viewer.html`), and JSON output.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use thermo_formal::formal::thermo_cluster_soc_rtl::{
    DualCoreSocCoSimReport, run_dual_core_independent_cosim, run_dual_core_soc_cosim_custom,
};
use thermo_sim::engine::multi_core_scheduler::{
    ClusterComparisonReport, ClusterConfig, ClusterExecutionReport, ClusterTaskSpec,
    DEFAULT_CONTEXT_TRANSFER_CYCLES, DEFAULT_MIGRATION_THRESHOLD_K, MigrationPolicy,
    MultiCoreScheduler,
};
use thermo_sim::engine::thermo_asm::parse_thermo_assembly;
use thermo_sim::json_util::escape_json_string;
use thermo_sim::physics::constants::ROOM_TEMP_KELVIN;
use thermo_sim::trace_export::export_cluster_trace_csv;

fn print_usage() {
    println!("USAGE:");
    println!("  thermo cluster <prog1.thermo> [prog2.thermo ... up to 8] [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!(
        "  --compare                Run A/B comparison: StaticPinned vs. ThermalAware migration"
    );
    println!("  --static                 Use StaticPinned policy (default: ThermalAware)");
    println!(
        "  --thermal-stress <W>     Sustained thermal stress per active core in Watts (default: 0.0)"
    );
    println!("  --ambient-k <K>          Ambient temperature in Kelvin (default: 300.15)");
    println!(
        "  --threshold-k <K>        Migration & DVFS thermal knee in Kelvin (default: 358.15)"
    );
    println!(
        "  --transfer-cycles <N>    L3/Infinity-Fabric migration transfer stall cycles (default: 16)"
    );
    println!(
        "  --trace-csv <path>       Export multi-core cycle trace CSV (33 columns, viewer-ready)"
    );
    println!(
        "  --cosim                  Co-simulate 2 workloads on dual-core thermo_cluster_soc.v (iverilog + vvp)"
    );
    println!(
        "  --cosim-vcd-power        Also capture dual-core VCD toggle activity & 2x4 CCD thermal power"
    );
    println!(
        "  --cosim-mesi-demo        Co-simulate shared-memory MESI Producer-Consumer spin-lock on RTL SoC"
    );
    println!("  --json                   Emit machine-readable JSON summary");
    println!();
    println!("EXAMPLE:");
    println!(
        "  thermo cluster examples/sha256_full_abc.thermo examples/chacha20_full_block.thermo --thermal-stress 150 --compare"
    );
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut program_paths: Vec<String> = Vec::new();
    let mut compare_mode = false;
    let mut static_only = false;
    let mut thermal_stress_w = 0.0_f64;
    let mut ambient_k = ROOM_TEMP_KELVIN;
    let mut threshold_k = DEFAULT_MIGRATION_THRESHOLD_K;
    let mut transfer_cycles = DEFAULT_CONTEXT_TRANSFER_CYCLES;
    let mut trace_csv_path: Option<String> = None;
    let mut cosim_mode = false;
    let mut cosim_vcd_power = false;
    let mut cosim_mesi_demo = false;
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                print_usage();
                return Ok(());
            }
            "--compare" => compare_mode = true,
            "--static" => static_only = true,
            "--cosim" => cosim_mode = true,
            "--cosim-vcd-power" => {
                cosim_mode = true;
                cosim_vcd_power = true;
            }
            "--cosim-mesi-demo" => {
                cosim_mode = true;
                cosim_mesi_demo = true;
            }
            "--json" => json_mode = true,
            "--thermal-stress" => {
                i += 1;
                thermal_stress_w = args
                    .get(i)
                    .ok_or("Missing value for --thermal-stress")?
                    .parse::<f64>()?;
            }
            "--ambient-k" => {
                i += 1;
                ambient_k = args
                    .get(i)
                    .ok_or("Missing value for --ambient-k")?
                    .parse::<f64>()?;
            }
            "--threshold-k" => {
                i += 1;
                threshold_k = args
                    .get(i)
                    .ok_or("Missing value for --threshold-k")?
                    .parse::<f64>()?;
            }
            "--transfer-cycles" => {
                i += 1;
                transfer_cycles = args
                    .get(i)
                    .ok_or("Missing value for --transfer-cycles")?
                    .parse::<u64>()?;
            }
            "--trace-csv" => {
                i += 1;
                trace_csv_path = Some(args.get(i).ok_or("Missing path for --trace-csv")?.clone());
            }
            other if other.starts_with('-') => {
                return Err(format!("Unknown flag for `thermo cluster`: {}", other).into());
            }
            path => program_paths.push(path.to_string()),
        }
        i += 1;
    }

    if cosim_mesi_demo {
        let p0_src = fs::read_to_string("examples/mesi_producer_core0.thermo")
            .map_err(|e| format!("Failed to read examples/mesi_producer_core0.thermo: {}", e))?;
        let p1_src = fs::read_to_string("examples/mesi_consumer_core1.thermo")
            .map_err(|e| format!("Failed to read examples/mesi_consumer_core1.thermo: {}", e))?;
        let p0 = parse_thermo_assembly(&p0_src)?;
        let p1 = parse_thermo_assembly(&p1_src)?;

        let mut exp_c1_l1 = BTreeMap::new();
        exp_c1_l1.insert(100, 0xFD3E_F201);
        let mut exp_l2 = BTreeMap::new();
        exp_l2.insert(0, 0x1357_9BDF);
        exp_l2.insert(1, 0x2468_ACE0);
        exp_l2.insert(2, 0x37C0_48BF);
        exp_l2.insert(3, 0xFD3E_F201);
        exp_l2.insert(31, 0x0000_0001);

        let work_dir =
            std::env::temp_dir().join(format!("thermo_soc_mesi_demo_{}", std::process::id()));
        let report = run_dual_core_soc_cosim_custom(
            &p0,
            &p1,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &exp_c1_l1,
            &exp_l2,
            1,
            5,
            &work_dir,
            cosim_vcd_power,
        )?;
        let _ = fs::remove_dir_all(&work_dir);
        print_soc_cosim_report("MESI Shared-Memory Producer-Consumer", &report);
        if !report.passed {
            return Err(format!(
                "Dual-Core MESI SoC co-simulation failed:\n{}",
                report.stdout
            )
            .into());
        }
        return Ok(());
    }

    if program_paths.is_empty() {
        print_usage();
        return Err("Provide 1 to 8 `.thermo` program files to schedule on the 8-core CCD.".into());
    }
    if program_paths.len() > 8 {
        return Err(format!(
            "Maximum 8 concurrent workloads supported on 8-core CCD (received {}).",
            program_paths.len()
        )
        .into());
    }

    let mut specs = Vec::with_capacity(program_paths.len());
    for (idx, p) in program_paths.iter().enumerate() {
        let src = fs::read_to_string(p).map_err(|e| format!("Failed to read '{}': {}", p, e))?;
        let asm = parse_thermo_assembly(&src)
            .map_err(|e| format!("Failed to assemble '{}': {}", p, e))?;
        let stem = Path::new(p)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&asm.program.name)
            .to_string();
        specs.push(ClusterTaskSpec {
            name: stem,
            program: asm,
            initial_core: Some(idx),
        });
    }

    if cosim_mode {
        if specs.len() != 2 {
            return Err(format!(
                "`thermo cluster --cosim` requires exactly 2 `.thermo` workloads for dual-core thermo_cluster_soc.v (received {}).",
                specs.len()
            )
            .into());
        }
        let work_dir =
            std::env::temp_dir().join(format!("thermo_soc_cosim_{}", std::process::id()));
        let report = run_dual_core_independent_cosim(
            &specs[0].program,
            &specs[1].program,
            &work_dir,
            cosim_vcd_power,
        )?;
        let _ = fs::remove_dir_all(&work_dir);
        print_soc_cosim_report(&format!("{} + {}", specs[0].name, specs[1].name), &report);
        if !report.passed {
            return Err(format!("Dual-Core SoC co-simulation failed:\n{}", report.stdout).into());
        }
        return Ok(());
    }

    let policy = if static_only {
        MigrationPolicy::StaticPinned
    } else {
        MigrationPolicy::ThermalAware {
            threshold_k,
            min_delta_k: 2.0,
            cooldown_cycles: 8,
            context_transfer_cycles: transfer_cycles,
        }
    };

    let config = ClusterConfig {
        policy,
        ambient_temp_k: ambient_k,
        thermal_stress_watts_per_active_core: thermal_stress_w.max(0.0),
        dvfs_throttle_threshold_k: threshold_k,
        ..ClusterConfig::default()
    };

    if compare_mode {
        let cmp = MultiCoreScheduler::compare_static_vs_thermal_aware(&specs, config)?;
        if let Some(csv_path) = &trace_csv_path {
            if let Some(parent) = Path::new(csv_path).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(csv_path, export_cluster_trace_csv(&cmp.thermal_aware))?;
        }

        if json_mode {
            println!("{}", format_comparison_json(&cmp));
        } else {
            print_comparison_report(&cmp, trace_csv_path.as_deref());
        }
    } else {
        let mut sched = MultiCoreScheduler::new(config);
        let report = sched.run_cluster(&specs)?;
        if let Some(csv_path) = &trace_csv_path {
            if let Some(parent) = Path::new(csv_path).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(csv_path, export_cluster_trace_csv(&report))?;
        }

        if json_mode {
            println!("{}", format_report_json(&report));
        } else {
            print_single_report(&report, trace_csv_path.as_deref());
        }
    }

    Ok(())
}

fn print_single_report(report: &ClusterExecutionReport, csv_path: Option<&str>) {
    println!("==================================================================");
    println!(
        "THERMO_SIM 8-CORE CCD CLUSTER REPORT [{}]",
        report.policy_label
    );
    println!("==================================================================");
    println!(
        "Total Global Cycles : {} ({:.2} ns)",
        report.total_cycles, report.total_elapsed_time_ns
    );
    println!(
        "Total Energy / Avg P: {:.4e} J  ({:.2} W avg / {:.2} W peak)",
        report.total_energy_joules, report.average_power_watts, report.peak_power_watts
    );
    println!(
        "Peak Die Hotspot    : {:.2} K ({:.2} C)  |  Peak 3D V-Cache: {:.2} K",
        report.peak_temperature_k,
        report.peak_temperature_k - 273.15,
        report.peak_vcache_temp_k
    );
    println!(
        "Min V_dd / Min Freq : {:.4} V  |  {:.3} GHz",
        report.min_vdd_supply_volts, report.min_freq_ghz
    );
    println!(
        "Migrations / Stalls : {} migrations ({} transfer cycles)  |  MESI Invalidations: {}",
        report.total_migrations,
        report.total_migration_stall_cycles,
        report.mesi_invalidations_broadcast
    );
    println!(
        "DVFS Throttle Events: {}",
        report.total_dvfs_throttle_events
    );
    println!("------------------------------------------------------------------");
    println!("TASKS:");
    for t in &report.tasks {
        println!(
            "  [T{}] {:<26} Core {} -> {} | retired={:<5} | done@cyc {:<5} | hops={} | r0=0x{:08X}",
            t.task_id,
            t.task_name,
            t.initial_core,
            t.final_core,
            t.retired_instructions,
            t.completed_cycle,
            t.migrations_count,
            t.final_registers_u64[0]
        );
    }
    if !report.migrations.is_empty() {
        println!("------------------------------------------------------------------");
        println!(
            "MIGRATION LOG (showing up to first 12 of {}):",
            report.migrations.len()
        );
        for m in report.migrations.iter().take(12) {
            println!(
                "  cyc {:>5}: T{} ({}) Core {} ({:.2} K) -> Core {} ({:.2} K) [stall={} cyc]",
                m.cycle,
                m.task_id,
                m.task_name,
                m.from_core,
                m.source_temp_k,
                m.to_core,
                m.dest_temp_k,
                m.transfer_penalty_cycles
            );
        }
    }
    if let Some(p) = csv_path {
        println!("------------------------------------------------------------------");
        println!("Trace CSV written to: {}", p);
    }
}

fn print_comparison_report(cmp: &ClusterComparisonReport, csv_path: Option<&str>) {
    let s = &cmp.static_pinned;
    let t = &cmp.thermal_aware;
    println!("=========================================================================");
    println!("THERMO_SIM 8-CORE CCD A/B COMPARISON: StaticPinned vs. ThermalAware");
    println!("=========================================================================");
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Metric", "StaticPinned", "ThermalAware"
    );
    println!("---------------------------+--------------------+--------------------");
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Global Cycles", s.total_cycles, t.total_cycles
    );
    println!(
        "{:<26} | {:>15.2} ns | {:>15.2} ns",
        "Elapsed Time", s.total_elapsed_time_ns, t.total_elapsed_time_ns
    );
    println!(
        "{:<26} | {:>16.2} K | {:>16.2} K",
        "Peak Die Hotspot", s.peak_temperature_k, t.peak_temperature_k
    );
    println!(
        "{:<26} | {:>16.2} K | {:>16.2} K",
        "Peak 3D V-Cache Temp", s.peak_vcache_temp_k, t.peak_vcache_temp_k
    );
    println!(
        "{:<26} | {:>14.3} GHz | {:>14.3} GHz",
        "Min Core Frequency", s.min_freq_ghz, t.min_freq_ghz
    );
    println!(
        "{:<26} | {:>18} | {:>18}",
        "DVFS Throttle Events", s.total_dvfs_throttle_events, t.total_dvfs_throttle_events
    );
    println!(
        "{:<26} | {:>18} | {:>18}",
        "Thread Migrations", s.total_migrations, t.total_migrations
    );
    println!(
        "{:<26} | {:>18} | {:>18}",
        "MESI Invalidations", s.mesi_invalidations_broadcast, t.mesi_invalidations_broadcast
    );
    println!("-------------------------------------------------------------------------");
    println!(
        "Peak Hotspot Reduction     : {:+.2} K ({:.2} C cooler)",
        cmp.peak_temp_reduction_k, cmp.peak_temp_reduction_k
    );
    println!(
        "DVFS Throttles Avoided     : {:+}",
        cmp.dvfs_throttle_reduction
    );
    println!(
        "Bit-Exact Register/L1 Parity: {}",
        if cmp.bit_exact_architectural_parity {
            "PASS (100% identical architectural state across migrations)"
        } else {
            "FAIL (mismatch detected!)"
        }
    );
    if let Some(p) = csv_path {
        println!("ThermalAware Trace CSV     : {}", p);
    }
}

fn print_soc_cosim_report(label: &str, r: &DualCoreSocCoSimReport) {
    println!("=========================================================================");
    println!("THERMO_CLUSTER_SOC DUAL-CORE RTL CO-SIMULATION [{}]", label);
    println!("=========================================================================");
    println!(
        "Verdict             : {}",
        if r.passed { "PASS" } else { "FAIL" }
    );
    println!(
        "Core 0 Cycles/Ret   : {} cycles | {} retired | {} MESI stalls",
        r.core0_cycles, r.core0_retired, r.core0_mem_stalls
    );
    println!(
        "Core 1 Cycles/Ret   : {} cycles | {} retired | {} MESI stalls",
        r.core1_cycles, r.core1_retired, r.core1_mem_stalls
    );
    println!(
        "Hardware MESI Bus   : {} txns | {} invalidations | {} M->S interventions",
        r.mesi_bus_txns, r.mesi_invalidations, r.mesi_interventions
    );
    println!(
        "Hardware SWMR Check : {}",
        if r.swmr_violation {
            "VIOLATION DETECTED!"
        } else {
            "PASS (0 SWMR violations across all cycles)"
        }
    );
    if let Some(vp) = &r.vcd_power {
        println!("-------------------------------------------------------------------------");
        println!(
            "Dual-Core VCD Power : {} nets | {} bit toggles | {:.3} pJ total | {:.3} mW avg / {:.3} mW peak",
            vp.unique_nets,
            vp.total_bit_toggles,
            vp.total_dynamic_energy_joules * 1.0e12,
            vp.avg_dynamic_power_watts * 1.0e3,
            vp.peak_dynamic_power_watts * 1.0e3
        );
    }
}

fn format_report_json(r: &ClusterExecutionReport) -> String {
    let tasks_json: Vec<String> = r
        .tasks
        .iter()
        .map(|t| {
            format!(
                "{{\"task_id\":{},\"name\":\"{}\",\"initial_core\":{},\"final_core\":{},\"retired_instructions\":{},\"completed_cycle\":{},\"migrations\":{}}}",
                t.task_id,
                escape_json_string(&t.task_name),
                t.initial_core,
                t.final_core,
                t.retired_instructions,
                t.completed_cycle,
                t.migrations_count
            )
        })
        .collect();

    format!(
        "{{\"policy\":\"{}\",\"total_cycles\":{},\"total_elapsed_time_ns\":{:.4},\"total_energy_joules\":{:.6e},\"peak_power_watts\":{:.4},\"peak_temperature_k\":{:.4},\"peak_vcache_temp_k\":{:.4},\"min_vdd_supply_volts\":{:.4},\"min_freq_ghz\":{:.4},\"total_migrations\":{},\"total_migration_stall_cycles\":{},\"total_dvfs_throttle_events\":{},\"mesi_invalidations_broadcast\":{},\"tasks\":[{}]}}",
        escape_json_string(&r.policy_label),
        r.total_cycles,
        r.total_elapsed_time_ns,
        r.total_energy_joules,
        r.peak_power_watts,
        r.peak_temperature_k,
        r.peak_vcache_temp_k,
        r.min_vdd_supply_volts,
        r.min_freq_ghz,
        r.total_migrations,
        r.total_migration_stall_cycles,
        r.total_dvfs_throttle_events,
        r.mesi_invalidations_broadcast,
        tasks_json.join(",")
    )
}

fn format_comparison_json(cmp: &ClusterComparisonReport) -> String {
    format!(
        "{{\"peak_temp_reduction_k\":{:.4},\"dvfs_throttle_reduction\":{},\"bit_exact_architectural_parity\":{},\"static_pinned\":{},\"thermal_aware\":{}}}",
        cmp.peak_temp_reduction_k,
        cmp.dvfs_throttle_reduction,
        cmp.bit_exact_architectural_parity,
        format_report_json(&cmp.static_pinned),
        format_report_json(&cmp.thermal_aware)
    )
}
