//! `thermo layout` — 2D Physical Silicon Placement, 5nm BEOL Elmore Wire-RC,
//! Legalization & 16x16 2D Thermal Solver CLI
//!
//! Usage:
//!   thermo layout [--design thermo_core|mesi_soc|wddl_aes]
//!                 [--netlist <yosys_synth.v>]
//!                 [--compare]
//!                 [--thermal-weight <0.05..0.95>]
//!                 [--ambient-k <K>]
//!                 [--export-def <out.def>]
//!                 [--export-svg <out.svg>]
//!                 [--json]

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use thermo_sim::clock_tree::{ClockTreeReport, synthesize_clock_tree};
use thermo_sim::gdsii::{
    GdsDrcLvsReport, export_layout_gdsii_with_cts, verify_gdsii_drc_lvs, verify_gdsii_stream,
};
use thermo_sim::json_util::escape_json_string;
use thermo_sim::manhattan_router::{RoutingReport, route_manhattan_m1_m4};
use thermo_sim::physical_layout::{
    BuiltinLayoutDesign, LayoutComparisonReport, LayoutReport, PlacementObjective,
    build_builtin_layout_netlist, compare_hpwl_vs_thermal_aware, export_layout_def,
    export_routed_layout_svg, parse_yosys_gate_netlist, place_and_analyze_layout,
};

fn print_help() {
    println!("thermo layout — 5nm 2D Physical Silicon Placement, BEOL Wire-RC & 2D Thermal Solver");
    println!();
    println!("USAGE:");
    println!("  thermo layout [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!(
        "  --design <name>          Built-in 5nm design: thermo_core (default), mesi_soc, wddl_aes"
    );
    println!(
        "  --netlist <file.v>       Parse a real Yosys-synthesized 5nm structural Verilog netlist"
    );
    println!(
        "  --compare                Run head-to-head A/B: Wirelength-Only (HPWL) vs. Thermal-Aware"
    );
    println!(
        "  --thermal-weight <w>     Thermal weight in [0.05..0.95] for Thermal-Aware mode (default 0.65)"
    );
    println!("  --ambient-k <K>          Ambient heat-sink temperature in Kelvin (default 300.15)");
    println!(
        "  --export-def <file.def>  Export legalized placement in IEEE/OpenROAD DEF 5.8 format"
    );
    println!(
        "  --export-svg <file.svg>  Export standalone 2D silicon die, thermal & M1-M4 routed SVG"
    );
    println!(
        "  --export-gds <file.gds>  Export authentic binary GDSII Stream v6.0 (.gds) + round-trip check"
    );
    println!("  --json                   Emit machine-readable JSON summary");
    println!("  -h, --help               Show this help");
}

fn print_single_report(r: &LayoutReport) {
    println!(
        "  Design           : {} ({})",
        r.design_name, r.source_label
    );
    println!("  Objective        : {}", r.objective_label);
    println!(
        "  Die & Rows       : {:.2} um x {:.2} um ({} rows @ {:.2} um) | Utilization: {:.1}%",
        r.die_width_um, r.die_height_um, r.row_count, r.row_height_um, r.die_utilization_pct
    );
    println!(
        "  Cells / Nets     : {} raw gates -> {} placed cells | {} signal nets",
        r.raw_gate_count, r.placed_cell_count, r.net_count
    );
    println!(
        "  Legalization DRC : {} overlaps | {} out-of-bounds [{}]",
        r.overlap_count,
        r.out_of_bounds_count,
        if r.overlap_count == 0 && r.out_of_bounds_count == 0 {
            "PASS"
        } else {
            "FAIL"
        }
    );
    println!(
        "  Wirelength (HPWL): {:.2} um total (max net {:.2} um) | C_wire = {:.2} fF | E_wire = {:.4} pJ/cyc",
        r.total_hpwl_um, r.max_net_hpwl_um, r.total_wire_cap_ff, r.total_wire_energy_pj_per_cycle
    );
    println!(
        "  Post-Layout STA  : Gate {:.2} ps + Elmore WireRC {:.2} ps = {:.2} ps | Fmax {:.2} -> {:.2} GHz (-{:.1}% wire derate)",
        r.pre_layout_gate_delay_ps,
        r.critical_wire_elmore_ps,
        r.post_layout_total_delay_ps,
        r.pre_layout_fmax_ghz,
        r.post_layout_fmax_ghz,
        r.wire_delay_derating_pct
    );
    println!(
        "  2D Silicon Temp  : Peak {:.2} K ({:.2} C) | Avg {:.2} K | Gradient {:.2} K (Ambient {:.2} K)",
        r.peak_temp_k,
        r.peak_temp_k - 273.15,
        r.avg_temp_k,
        r.thermal_gradient_k,
        r.ambient_temp_k
    );
}

fn print_routing_summary(rt: &RoutingReport) {
    println!(
        "  M1-M4 Routing    : {}/{} nets routed ({} rip-up passes) | Routed {:.2} um ({:.2}x HPWL detour)",
        rt.routed_net_count,
        rt.routed_net_count + rt.unrouted_net_count,
        rt.ripup_reroute_passes,
        rt.total_routed_len_um,
        rt.detour_ratio
    );
    println!(
        "  Vias & DRC       : {} vias (V12={}, V23={}, V34={}) | Max Cong {:.1}% | DRC Shorts: {} [{}]",
        rt.total_vias,
        rt.via12_count,
        rt.via23_count,
        rt.via34_count,
        rt.max_congestion_pct,
        rt.drc_short_count,
        if rt.drc_short_count == 0 {
            "PASS"
        } else {
            "FAIL"
        }
    );
    println!(
        "  Post-Route STA   : Via-Aware WireRC {:.2} ps | Total {:.2} ps | Fmax {:.2} GHz | E_wire {:.4} pJ/cyc",
        rt.post_route_wire_elmore_ps,
        rt.post_route_total_delay_ps,
        rt.post_route_fmax_ghz,
        rt.post_route_wire_energy_pj
    );
}

fn print_cts_and_signoff_summary(cts: &ClockTreeReport, signoff: &GdsDrcLvsReport) {
    println!("--- [D] M5/M6 Balanced DME H-Tree CTS & Skew-Aware Setup/Hold STA ---");
    println!(
        "  Clock H-Tree     : {} seq sinks | {} buffers (ICG + CLKBUF_X4) | depth {} | Wire {:.2} um (V45={}, V56={})",
        cts.sink_count,
        cts.buffer_count,
        cts.tree_depth,
        cts.total_clock_wire_um,
        cts.via45_count,
        cts.via56_count
    );
    println!(
        "  Insertion & Skew : Min {:.2} ps | Max {:.2} ps | Clock Skew = {:.2} ps | P_clk = {:.4} mW",
        cts.min_insertion_delay_ps,
        cts.max_insertion_delay_ps,
        cts.clock_skew_ps,
        cts.clock_power_mw
    );
    println!(
        "  Setup & Hold STA : Signoff Fmax {:.2} GHz (Setup Slack {:+.2} ps [{}]) | Hold Slack {:+.2} ps ({} BUF_X1 fixes) [{}]",
        cts.sta.signoff_fmax_ghz,
        cts.sta.setup_slack_ps,
        if cts.sta.setup_pass { "PASS" } else { "WARN" },
        cts.sta.post_fix_hold_slack_ps,
        cts.sta.hold_buffers_inserted,
        if cts.sta.hold_pass { "PASS" } else { "FAIL" }
    );
    println!("--- [E] Independent Fail-Closed Binary GDSII v6.0 DRC & Polygon LVS ---");
    println!(
        "  Physical DRC     : DIE.1={} | CELL.1={} | MET.W={} | MET.S={} | VIA.E={} | Total={} [{}]",
        signoff.drc_die_enclosure_violations,
        signoff.drc_cell_overlap_violations,
        signoff.drc_min_width_violations,
        signoff.drc_min_spacing_violations,
        signoff.drc_via_enclosure_violations,
        signoff.drc_total_violations,
        if signoff.drc_clean {
            "DRC CLEAN"
        } else {
            "DRC FAIL"
        }
    );
    println!(
        "  Polygon LVS      : Devices {}/{} | Opens={} | Shorts={} | Clock Sinks {}/{} [{}]",
        signoff.lvs_extracted_devices,
        signoff.lvs_schematic_devices,
        signoff.lvs_open_nets,
        signoff.lvs_shorted_nets,
        signoff.lvs_connected_clock_sinks,
        signoff.lvs_expected_clock_sinks,
        if signoff.lvs_clean {
            "LVS CLEAN"
        } else {
            "LVS FAIL"
        }
    );
}

fn serialize_report_json(r: &LayoutReport) -> String {
    format!(
        "{{\"design_name\":\"{}\",\"objective\":\"{}\",\"die_width_um\":{:.3},\"die_height_um\":{:.3},\"row_count\":{},\"raw_gate_count\":{},\"placed_cell_count\":{},\"net_count\":{},\"die_utilization_pct\":{:.2},\"overlap_count\":{},\"out_of_bounds_count\":{},\"total_hpwl_um\":{:.3},\"total_wire_cap_ff\":{:.3},\"total_wire_energy_pj_per_cycle\":{:.5},\"pre_layout_gate_delay_ps\":{:.3},\"critical_wire_elmore_ps\":{:.3},\"post_layout_total_delay_ps\":{:.3},\"pre_layout_fmax_ghz\":{:.3},\"post_layout_fmax_ghz\":{:.3},\"wire_delay_derating_pct\":{:.2},\"peak_temp_k\":{:.3},\"avg_temp_k\":{:.3},\"thermal_gradient_k\":{:.3}}}",
        escape_json_string(&r.design_name),
        escape_json_string(&r.objective_label),
        r.die_width_um,
        r.die_height_um,
        r.row_count,
        r.raw_gate_count,
        r.placed_cell_count,
        r.net_count,
        r.die_utilization_pct,
        r.overlap_count,
        r.out_of_bounds_count,
        r.total_hpwl_um,
        r.total_wire_cap_ff,
        r.total_wire_energy_pj_per_cycle,
        r.pre_layout_gate_delay_ps,
        r.critical_wire_elmore_ps,
        r.post_layout_total_delay_ps,
        r.pre_layout_fmax_ghz,
        r.post_layout_fmax_ghz,
        r.wire_delay_derating_pct,
        r.peak_temp_k,
        r.avg_temp_k,
        r.thermal_gradient_k
    )
}

fn print_comparison(cmp: &LayoutComparisonReport) {
    println!("================================================================================");
    println!(" THERMO_SIM v1.0.0 — 5nm 2D PHYSICAL SILICON LAYOUT & WIRE-RC A/B REPORT");
    println!("================================================================================");
    println!("--- [A] Wirelength-Only (HPWL) Placement ---");
    print_single_report(&cmp.hpwl_only);
    println!();
    println!("--- [B] Thermal-Aware (HPWL + 16x16 2D Silicon Grid) Placement ---");
    print_single_report(&cmp.thermal_aware);
    println!();
    println!("--- Honest Head-to-Head Physical Trade-Off Delta (B vs A) ---");
    println!(
        "  Peak Hotspot Reduction     : {:+.2} K ({:.2} K -> {:.2} K)",
        cmp.peak_temp_reduction_k, cmp.hpwl_only.peak_temp_k, cmp.thermal_aware.peak_temp_k
    );
    println!(
        "  Thermal Gradient Reduction : {:+.2} K ({:.2} K -> {:.2} K)",
        cmp.thermal_gradient_reduction_k,
        cmp.hpwl_only.thermal_gradient_k,
        cmp.thermal_aware.thermal_gradient_k
    );
    println!(
        "  Manhattan HPWL Delta       : {:+.2}% ({:.2} -> {:.2} um)",
        cmp.hpwl_delta_pct, cmp.hpwl_only.total_hpwl_um, cmp.thermal_aware.total_hpwl_um
    );
    println!(
        "  BEOL Wire Energy Delta     : {:+.2}% ({:.4} -> {:.4} pJ/cyc)",
        cmp.wire_energy_delta_pct,
        cmp.hpwl_only.total_wire_energy_pj_per_cycle,
        cmp.thermal_aware.total_wire_energy_pj_per_cycle
    );
    println!(
        "  Post-Layout Fmax Delta     : {:+.2} GHz ({:.2} -> {:.2} GHz)",
        cmp.post_layout_fmax_delta_ghz,
        cmp.hpwl_only.post_layout_fmax_ghz,
        cmp.thermal_aware.post_layout_fmax_ghz
    );
    println!(
        "  Legalization Zero-Overlap  : {}",
        if cmp.both_legal_zero_overlaps {
            "PASS (0 overlaps, 0 out-of-bounds on both)"
        } else {
            "FAIL"
        }
    );
    println!("================================================================================");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut design = BuiltinLayoutDesign::ThermoCorePipeline;
    let mut netlist_path: Option<PathBuf> = None;
    let mut compare = false;
    let mut thermal_weight = 0.65f64;
    let mut ambient_k = 300.15f64;
    let mut export_def_path: Option<PathBuf> = None;
    let mut export_svg_path: Option<PathBuf> = None;
    let mut export_gds_path: Option<PathBuf> = None;
    let mut json_mode = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--design" => {
                i += 1;
                let s = args.get(i).ok_or("--design requires a value")?;
                design = BuiltinLayoutDesign::parse_slug(s).ok_or_else(|| {
                    format!(
                        "Unknown design '{}'. Choose thermo_core, mesi_soc, or wddl_aes.",
                        s
                    )
                })?;
            }
            "--netlist" => {
                i += 1;
                let s = args.get(i).ok_or("--netlist requires a path")?;
                netlist_path = Some(PathBuf::from(s));
            }
            "--compare" => compare = true,
            "--thermal-weight" => {
                i += 1;
                let s = args.get(i).ok_or("--thermal-weight requires a float")?;
                thermal_weight = s.parse::<f64>()?.clamp(0.05, 0.95);
            }
            "--ambient-k" => {
                i += 1;
                let s = args.get(i).ok_or("--ambient-k requires a float")?;
                ambient_k = s.parse::<f64>()?.clamp(250.0, 350.0);
            }
            "--export-def" => {
                i += 1;
                let s = args.get(i).ok_or("--export-def requires an output path")?;
                export_def_path = Some(PathBuf::from(s));
            }
            "--export-svg" => {
                i += 1;
                let s = args.get(i).ok_or("--export-svg requires an output path")?;
                export_svg_path = Some(PathBuf::from(s));
            }
            "--export-gds" => {
                i += 1;
                let s = args.get(i).ok_or("--export-gds requires an output path")?;
                export_gds_path = Some(PathBuf::from(s));
            }
            "--json" => json_mode = true,
            other => {
                return Err(
                    format!("Unknown argument '{}'. Try `thermo layout --help`.", other).into(),
                );
            }
        }
        i += 1;
    }

    let netlist = if let Some(path) = &netlist_path {
        let src = fs::read_to_string(path)?;
        parse_yosys_gate_netlist(&src, ambient_k)
            .map_err(|e| format!("{}: {}", path.display(), e))?
    } else {
        build_builtin_layout_netlist(design, ambient_k)
    };

    if compare {
        let cmp = compare_hpwl_vs_thermal_aware(&netlist, thermal_weight);
        if !cmp.both_legal_zero_overlaps {
            return Err("Legalization DRC violation detected!".into());
        }
        let routing = route_manhattan_m1_m4(&cmp.thermal_aware);
        if routing.drc_short_count != 0 {
            return Err(format!(
                "Routing DRC failure: {} metal short-circuits detected!",
                routing.drc_short_count
            )
            .into());
        }
        let cts = synthesize_clock_tree(&netlist, &cmp.thermal_aware, &routing);
        let gds_bytes = export_layout_gdsii_with_cts(&cmp.thermal_aware, &routing, Some(&cts));
        let verified = verify_gdsii_stream(&gds_bytes)?;
        let signoff = verify_gdsii_drc_lvs(&gds_bytes, &netlist)?;
        let strict_all_routed = netlist_path.is_none();
        let signoff_gate_ok = signoff.drc_clean
            && signoff.lvs_missing_devices == 0
            && signoff.lvs_shorted_nets == 0
            && signoff.lvs_clock_opens == 0
            && if strict_all_routed {
                signoff.lvs_open_nets == 0
            } else {
                signoff.lvs_open_nets == routing.unrouted_net_count
            };
        if !signoff_gate_ok {
            return Err(format!(
                "Independent Binary GDSII Sign-Off FAILED (DRC={}, LVS opens={}/{}, shorts={}, clk_opens={}): {:?}",
                signoff.drc_total_violations,
                signoff.lvs_open_nets,
                routing.unrouted_net_count,
                signoff.lvs_shorted_nets,
                signoff.lvs_clock_opens,
                signoff.diagnostics
            )
            .into());
        }
        if let Some(p) = &export_def_path {
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(p, export_layout_def(&cmp.thermal_aware))?;
        }
        if let Some(p) = &export_svg_path {
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(p, export_routed_layout_svg(&cmp.thermal_aware, &routing))?;
        }
        let mut gds_summary_line = None;
        if let Some(p) = &export_gds_path {
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(p, &gds_bytes)?;
            let status_tag = if signoff.tapeout_signoff_pass {
                "DRC/LVS CLEAN"
            } else {
                "DRC CLEAN, partial-grid LVS verified"
            };
            gds_summary_line = Some(format!(
                "{} ({} bytes, GDSII v6.0 {}: {} boundaries, {} M1-M6 paths, {} labels)",
                p.display(),
                verified.byte_len,
                status_tag,
                verified.boundary_count,
                verified.path_count,
                verified.text_count
            ));
        }
        if json_mode {
            println!(
                "{{\"ok\":true,\"mode\":\"layout_compare\",\"peak_temp_reduction_k\":{:.3},\"thermal_gradient_reduction_k\":{:.3},\"hpwl_delta_pct\":{:.2},\"wire_energy_delta_pct\":{:.2},\"post_layout_fmax_delta_ghz\":{:.3},\"both_legal_zero_overlaps\":{},\"routed_len_um\":{:.2},\"detour_ratio\":{:.3},\"total_vias\":{},\"drc_short_count\":{},\"post_route_fmax_ghz\":{:.3},\"clock_skew_ps\":{:.3},\"signoff_fmax_ghz\":{:.3},\"hold_pass\":{},\"drc_clean\":{},\"lvs_clean\":{},\"tapeout_signoff_pass\":{},\"hpwl_only\":{},\"thermal_aware\":{}}}",
                cmp.peak_temp_reduction_k,
                cmp.thermal_gradient_reduction_k,
                cmp.hpwl_delta_pct,
                cmp.wire_energy_delta_pct,
                cmp.post_layout_fmax_delta_ghz,
                cmp.both_legal_zero_overlaps,
                routing.total_routed_len_um,
                routing.detour_ratio,
                routing.total_vias,
                routing.drc_short_count,
                routing.post_route_fmax_ghz,
                cts.clock_skew_ps,
                cts.sta.signoff_fmax_ghz,
                cts.sta.hold_pass,
                signoff.drc_clean,
                signoff.lvs_clean,
                signoff.tapeout_signoff_pass,
                serialize_report_json(&cmp.hpwl_only),
                serialize_report_json(&cmp.thermal_aware)
            );
        } else {
            print_comparison(&cmp);
            println!("--- [C] 4-Layer M1-M4 Manhattan Routing & Post-Route Via-Aware STA ---");
            print_routing_summary(&routing);
            print_cts_and_signoff_summary(&cts, &signoff);
            if let Some(p) = &export_def_path {
                println!("  Exported DEF 5.8 : {}", p.display());
            }
            if let Some(p) = &export_svg_path {
                println!("  Exported Die SVG : {}", p.display());
            }
            if let Some(line) = gds_summary_line {
                println!("  Exported GDSII   : {}", line);
            }
        }
    } else {
        let report = place_and_analyze_layout(
            &netlist,
            PlacementObjective::ThermalAware { thermal_weight },
        );
        if report.overlap_count != 0 || report.out_of_bounds_count != 0 {
            return Err("Legalization DRC violation detected!".into());
        }
        let routing = route_manhattan_m1_m4(&report);
        if routing.drc_short_count != 0 {
            return Err(format!(
                "Routing DRC failure: {} metal short-circuits detected!",
                routing.drc_short_count
            )
            .into());
        }
        let cts = synthesize_clock_tree(&netlist, &report, &routing);
        let gds_bytes = export_layout_gdsii_with_cts(&report, &routing, Some(&cts));
        let verified = verify_gdsii_stream(&gds_bytes)?;
        let signoff = verify_gdsii_drc_lvs(&gds_bytes, &netlist)?;
        let strict_all_routed = netlist_path.is_none();
        let signoff_gate_ok = signoff.drc_clean
            && signoff.lvs_missing_devices == 0
            && signoff.lvs_shorted_nets == 0
            && signoff.lvs_clock_opens == 0
            && if strict_all_routed {
                signoff.lvs_open_nets == 0
            } else {
                signoff.lvs_open_nets == routing.unrouted_net_count
            };
        if !signoff_gate_ok {
            return Err(format!(
                "Independent Binary GDSII Sign-Off FAILED (DRC={}, LVS opens={}/{}, shorts={}, clk_opens={}): {:?}",
                signoff.drc_total_violations,
                signoff.lvs_open_nets,
                routing.unrouted_net_count,
                signoff.lvs_shorted_nets,
                signoff.lvs_clock_opens,
                signoff.diagnostics
            )
            .into());
        }
        if let Some(p) = &export_def_path {
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(p, export_layout_def(&report))?;
        }
        if let Some(p) = &export_svg_path {
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(p, export_routed_layout_svg(&report, &routing))?;
        }
        let mut gds_summary_line = None;
        if let Some(p) = &export_gds_path {
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(p, &gds_bytes)?;
            let status_tag = if signoff.tapeout_signoff_pass {
                "DRC/LVS CLEAN"
            } else {
                "DRC CLEAN, partial-grid LVS verified"
            };
            gds_summary_line = Some(format!(
                "{} ({} bytes, GDSII v6.0 {}: {} boundaries, {} M1-M6 paths, {} labels)",
                p.display(),
                verified.byte_len,
                status_tag,
                verified.boundary_count,
                verified.path_count,
                verified.text_count
            ));
        }
        if json_mode {
            println!(
                "{{\"ok\":true,\"mode\":\"layout\",\"routed_len_um\":{:.2},\"detour_ratio\":{:.3},\"total_vias\":{},\"drc_short_count\":{},\"post_route_fmax_ghz\":{:.3},\"clock_skew_ps\":{:.3},\"signoff_fmax_ghz\":{:.3},\"hold_pass\":{},\"drc_clean\":{},\"lvs_clean\":{},\"tapeout_signoff_pass\":{},\"report\":{}}}",
                routing.total_routed_len_um,
                routing.detour_ratio,
                routing.total_vias,
                routing.drc_short_count,
                routing.post_route_fmax_ghz,
                cts.clock_skew_ps,
                cts.sta.signoff_fmax_ghz,
                cts.sta.hold_pass,
                signoff.drc_clean,
                signoff.lvs_clean,
                signoff.tapeout_signoff_pass,
                serialize_report_json(&report)
            );
        } else {
            println!(
                "================================================================================"
            );
            println!(
                " THERMO_SIM v1.4.0 — 5nm RTL-TO-GDSII PLACEMENT, ROUTING, CTS & DRC/LVS SIGNOFF"
            );
            println!(
                "================================================================================"
            );
            print_single_report(&report);
            print_routing_summary(&routing);
            print_cts_and_signoff_summary(&cts, &signoff);
            if let Some(p) = &export_def_path {
                println!("  Exported DEF 5.8 : {}", p.display());
            }
            if let Some(p) = &export_svg_path {
                println!("  Exported Die SVG : {}", p.display());
            }
            if let Some(line) = gds_summary_line {
                println!("  Exported GDSII   : {}", line);
            }
            println!(
                "================================================================================"
            );
        }
    }

    Ok(())
}
