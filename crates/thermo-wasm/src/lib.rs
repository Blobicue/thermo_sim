//! Zero-Dependency Raw WebAssembly Bindings for `thermo_sim`
//!
//! Compiles directly to `wasm32-unknown-unknown` with ZERO external `crates.io` dependencies
//! (no `wasm-bindgen`, no `js-sys`, no `serde`), exposing a minimal linear-memory UTF-8 JSON ABI:
//! - `wasm_alloc(len)` / `wasm_free(ptr, len)`
//! - `wasm_result_ptr()` / `wasm_result_len()`
//! - `run_thermo_program_json(ptr, len, ambient_k, thermal_stress_w)`
//! - `run_cluster_json(ptr, len, ambient_k, thermal_stress_w, enable_migration, run_ab_compare)`

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use thermo_formal::formal::probe_verifier::{
    probing_report_to_json, probing_report_to_sarif, sample_5nm_liberty_netlist,
    verify_verilog_probing_security,
};
use thermo_physics::types::units::{Hertz, Seconds};
use thermo_sim::clock_tree::synthesize_clock_tree;
use thermo_sim::compiler::compile_and_compare_th;
use thermo_sim::dom_masking::{DomConfig, run_dom_masking_campaign};
use thermo_sim::engine::clock_stepper::{ClockCycleEngine, CycleExecutionTelemetry};
use thermo_sim::engine::isa::ThermoOpcode;
use thermo_sim::engine::mesi_bus::{mesi_state_code, run_dual_core_mesi_soc};
use thermo_sim::engine::multi_core_scheduler::{
    ClusterComparisonReport, ClusterConfig, ClusterCycleTelemetry, ClusterExecutionReport,
    ClusterTaskSpec, MigrationPolicy, MultiCoreScheduler,
};
use thermo_sim::engine::thermo_asm::{bits512_to_u64, parse_thermo_assembly};
use thermo_sim::fault_injection::{DfaModeReport, run_dfa_three_way};
use thermo_sim::gdsii::{export_layout_gdsii_with_cts, verify_gdsii_drc_lvs, verify_gdsii_stream};
use thermo_sim::hls_synth::synthesize_th_to_hls;
use thermo_sim::json_util::escape_json_string;
use thermo_sim::llm_inference::{
    LlmConfig, LlmModelPreset, LlmParallelism, LlmPrecision, llm_report_to_json, run_llm_inference,
};
use thermo_sim::manhattan_router::route_manhattan_m1_m4;
use thermo_sim::ml_kem_ntt::{KyberSlashModeReport, run_ml_kem_pqc_campaign};
use thermo_sim::noc_mesh::{NocConfig, NocWorkload, run_noc_mesh_simulation};
use thermo_sim::physical_layout::{
    BuiltinLayoutDesign, LayoutReport, build_builtin_layout_netlist, compare_hpwl_vs_thermal_aware,
    export_layout_def, export_routed_layout_svg,
};
use thermo_sim::pqc_hash::{
    HashFoundryAlgo, HashFoundryConfig, hash_foundry_report_to_json, run_pqc_hash_foundry,
    sha3_256, sha3_256_dom_masked,
};
use thermo_sim::sec_audit::{
    export_sec_audit_html, export_sec_audit_json, export_sec_audit_sarif, run_security_audit_sdk,
};
use thermo_sim::sidechannel::{
    CountermeasureMode, SideChannelConfig, SideChannelCpaReport, parse_aes128_key_hex,
    run_three_way_cpa_comparison,
};
use thermo_sim::soc_tapeout::{PdkNode, SocScenario, SocTapeoutConfig, run_soc_tapeout_signoff};
use thermo_sim::speculative_ooo::{SpectreConfig, SpectreModeReport, run_spectre_v1_three_way};
use thermo_sim::spice_char::{run_spice_cell_characterization, spice_char_report_to_json};
use thermo_sim::systolic_array::{SystolicConfig, SystolicWorkload, run_systolic_simulation};
use thermo_sim::ternary_zvs::{
    TernaryZvsConfig, run_ternary_zvs_simulation, ternary_zvs_report_to_json,
};
use thermo_sim::trace_export::{export_cluster_trace_csv, export_trace_csv};
use thermo_sim::trace_ingest::{
    CpaModel, LabFixtureKind, analyze_trace_dataset, auto_parse_traces, generate_lab_trace_fixture,
    trace_audit_to_html, trace_audit_to_json, trace_audit_to_sarif,
};
use thermo_sim::vcd_tvla::{
    VcdTvlaConfig, analyze_vcd_tvla, synthesize_delay_glitch_vcd_sample, vcd_tvla_report_to_json,
};

/// Delimiter separating multiple `.thermo` task programs in `run_cluster_json` input payloads.
pub const CLUSTER_TASK_DELIMITER: &str = "\n---THERMO_TASK---\n";

thread_local! {
    static LAST_RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LAST_BINARY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn store_result(json: String) {
    LAST_RESULT.with(|cell| {
        *cell.borrow_mut() = json.into_bytes();
    });
}

fn store_binary(bytes: Vec<u8>) {
    LAST_BINARY.with(|cell| {
        *cell.borrow_mut() = bytes;
    });
}

/// Allocate `len` bytes in WASM linear memory for host-to-guest UTF-8 input transfer.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let mut buf = vec![0u8; len.max(1)];
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free a buffer previously allocated by `wasm_alloc`.
///
/// # Safety
/// `ptr` must have been returned by `wasm_alloc(len)` and not already freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let cap = len.max(1);
    // SAFETY: Caller passes exact pointer and length originally allocated via `wasm_alloc`.
    let _ = unsafe { Vec::from_raw_parts(ptr, cap, cap) };
}

/// Pointer to the UTF-8 JSON bytes produced by the most recent simulation call.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_result_ptr() -> *const u8 {
    LAST_RESULT.with(|cell| cell.borrow().as_ptr())
}

/// Byte length of the UTF-8 JSON bytes produced by the most recent simulation call.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_result_len() -> usize {
    LAST_RESULT.with(|cell| cell.borrow().len())
}

/// Pointer to raw binary payload bytes (e.g. binary GDSII v6.0 `.gds` tapeout) from the last call.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_binary_ptr() -> *const u8 {
    LAST_BINARY.with(|cell| cell.borrow().as_ptr())
}

/// Byte length of the raw binary payload produced by the most recent layout call.
#[unsafe(no_mangle)]
pub extern "C" fn wasm_binary_len() -> usize {
    LAST_BINARY.with(|cell| cell.borrow().len())
}

/// Execute a single-core `.thermo` program in `ClockCycleEngine` and store JSON result in `LAST_RESULT`.
/// Returns `0` on success, `1` on assembly or physical simulation error.
///
/// # Safety
/// `src_ptr` must point to `src_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_thermo_program_json(
    src_ptr: *const u8,
    src_len: usize,
    ambient_k: f64,
    thermal_stress_w: f64,
) -> i32 {
    let bytes = if src_ptr.is_null() || src_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(src_ptr, src_len) }
    };

    let Ok(src) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Input bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    match execute_single_core_json(src, ambient_k, thermal_stress_w) {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Execute 1–8 `.thermo` workloads (separated by `CLUSTER_TASK_DELIMITER`) on the 8-core 2x4 CCD.
/// Returns `0` on success, `1` on error.
///
/// # Safety
/// `payload_ptr` must point to `payload_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_cluster_json(
    payload_ptr: *const u8,
    payload_len: usize,
    ambient_k: f64,
    thermal_stress_w: f64,
    enable_migration: i32,
    run_ab_compare: i32,
) -> i32 {
    let bytes = if payload_ptr.is_null() || payload_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(payload_ptr, payload_len) }
    };

    let Ok(payload) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Input bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    match execute_cluster_json(
        payload,
        ambient_k,
        thermal_stress_w,
        enable_migration != 0,
        run_ab_compare != 0,
    ) {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Execute a dual-core shared-memory `.thermo` pair (separated by `CLUSTER_TASK_DELIMITER`)
/// on the hardware-faithful MESI snooping coherence SoC model. Returns `0` on success, `1` on error.
///
/// # Safety
/// `payload_ptr` must point to `payload_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_mesi_soc_json(payload_ptr: *const u8, payload_len: usize) -> i32 {
    let bytes = if payload_ptr.is_null() || payload_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(payload_ptr, payload_len) }
    };

    let Ok(payload) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Input bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    match execute_mesi_soc_json(payload) {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Pure-Rust dual-core hardware MESI coherence execution returning structured JSON.
pub fn execute_mesi_soc_json(payload: &str) -> Result<String, String> {
    let parts: Vec<&str> = payload
        .split(CLUSTER_TASK_DELIMITER)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() != 2 {
        return Err(format!(
            "Dual-core MESI SoC requires exactly 2 `.thermo` programs (Core 0 and Core 1); got {}.",
            parts.len()
        ));
    }
    let p0 =
        parse_thermo_assembly(parts[0]).map_err(|e| format!("Core 0 assembly error: {}", e))?;
    let p1 =
        parse_thermo_assembly(parts[1]).map_err(|e| format!("Core 1 assembly error: {}", e))?;

    let report = run_dual_core_mesi_soc(&p0, &p1, &BTreeMap::new(), 50_000)
        .map_err(|e| format!("MESI SoC simulation error: {}", e))?;

    let lines_json: Vec<String> = report
        .coherent_lines
        .iter()
        .map(|l| {
            format!(
                "{{\"line\":{},\"c0_state\":\"{}\",\"c1_state\":\"{}\",\"c0_hex\":\"0x{:08X}\",\"c1_hex\":\"0x{:08X}\",\"l2_hex\":\"0x{:08X}\",\"swmr_ok\":{}}}",
                l.line_addr,
                mesi_state_code(l.c0_state),
                mesi_state_code(l.c1_state),
                l.c0_data_u64,
                l.c1_data_u64,
                l.l2_data_u64,
                l.swmr_ok
            )
        })
        .collect();

    let events_json: Vec<String> = report
        .events
        .iter()
        .map(|ev| {
            format!(
                "{{\"cycle\":{},\"core_id\":{},\"line\":{},\"action\":\"{}\",\"prev_c0\":\"{}\",\"prev_c1\":\"{}\",\"next_c0\":\"{}\",\"next_c1\":\"{}\",\"data_hex\":\"0x{:08X}\",\"invalidation\":{},\"intervention\":{},\"swmr_ok\":{}}}",
                ev.cycle,
                ev.core_id,
                ev.line_addr,
                escape_json_string(&ev.action),
                mesi_state_code(ev.prev_c0),
                mesi_state_code(ev.prev_c1),
                mesi_state_code(ev.next_c0),
                mesi_state_code(ev.next_c1),
                ev.data_u64,
                ev.invalidation,
                ev.intervention,
                ev.swmr_ok
            )
        })
        .collect();

    let c0_regs: Vec<String> = report
        .core0_final_regs
        .iter()
        .map(|v| format!("\"0x{:016X}\"", v))
        .collect();
    let c1_regs: Vec<String> = report
        .core1_final_regs
        .iter()
        .map(|v| format!("\"0x{:016X}\"", v))
        .collect();

    Ok(format!(
        "{{\"ok\":true,\"mode\":\"mesi_soc\",\"total_cycles\":{},\"core0_retired\":{},\"core1_retired\":{},\"core0_mem_stalls\":{},\"core1_mem_stalls\":{},\"mesi_bus_txns\":{},\"mesi_invalidations\":{},\"mesi_interventions\":{},\"swmr_violations\":{},\"core0_final_regs\":[{}],\"core1_final_regs\":[{}],\"coherent_lines\":[{}],\"events\":[{}]}}",
        report.total_cycles,
        report.core0_retired,
        report.core1_retired,
        report.core0_mem_stalls,
        report.core1_mem_stalls,
        report.mesi_bus_txns,
        report.mesi_invalidations,
        report.mesi_interventions,
        report.swmr_violations,
        c0_regs.join(","),
        c1_regs.join(","),
        lines_json.join(","),
        events_json.join(",")
    ))
}

/// Execute a 3-way 5nm AES-128 Side-Channel CPA campaign (Unprotected CMOS vs. WDDL Dual-Rail
/// vs. 1st-Order Boolean Masking) and store structured JSON in `LAST_RESULT`.
/// `focus_mode`: `0` = Unprotected, `1` = WDDL Dual-Rail, `2` = 1st-Order Boolean Masked.
/// Returns `0` on success, `1` on key parse error.
///
/// # Safety
/// `key_ptr` must point to `key_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_sidechannel_cpa_json(
    key_ptr: *const u8,
    key_len: usize,
    num_traces: usize,
    noise_sigma_pj: f64,
    target_byte: usize,
    focus_mode: i32,
) -> i32 {
    let bytes = if key_ptr.is_null() || key_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(key_ptr, key_len) }
    };

    let Ok(key_hex) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Key bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    match execute_sidechannel_cpa_json(key_hex, num_traces, noise_sigma_pj, target_byte, focus_mode)
    {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Pure-Rust 3-way 5nm AES-128 CPA JSON serializer (shared by WASM ABI and native tests).
pub fn execute_sidechannel_cpa_json(
    key_hex: &str,
    num_traces: usize,
    noise_sigma_pj: f64,
    target_byte: usize,
    focus_mode: i32,
) -> Result<String, String> {
    let secret_key = parse_aes128_key_hex(key_hex)?;
    let cfg = SideChannelConfig {
        secret_key,
        num_traces: num_traces.clamp(24, 1600),
        target_byte: target_byte.min(15),
        noise_sigma_pj: noise_sigma_pj.clamp(0.0, 2.0),
        ..SideChannelConfig::default()
    };

    let cmp = run_three_way_cpa_comparison(&cfg);
    let focus: &SideChannelCpaReport = match focus_mode {
        1 => &cmp.wddl,
        2 => &cmp.masked,
        _ => &cmp.unprotected,
    };

    let serialize_summary = |r: &SideChannelCpaReport| -> String {
        let bytes_arr: Vec<String> = r
            .all_bytes
            .iter()
            .map(|b| {
                format!(
                    "{{\"idx\":{},\"true_hex\":\"{:02x}\",\"rec_hex\":\"{:02x}\",\"ok\":{},\"rank\":{},\"true_r\":{:.4},\"max_wrong_r\":{:.4}}}",
                    b.byte_index,
                    b.true_key_byte,
                    b.recovered_byte,
                    b.recovered_correctly,
                    b.true_key_rank,
                    b.true_key_abs_r,
                    b.max_wrong_abs_r
                )
            })
            .collect();
        let mtd_str = match r.target_mtd_traces {
            Some(n) => n.to_string(),
            None => "null".to_string(),
        };
        format!(
            "{{\"mode\":\"{}\",\"label\":\"{}\",\"bytes_recovered\":{},\"recovered_key_hex\":\"{}\",\"avg_energy_pj\":{:.4},\"avg_vdd_droop_mv\":{:.4},\"target_true_r\":{:.5},\"target_max_wrong_r\":{:.5},\"target_rank\":{},\"target_mtd\":{},\"bytes\":[{}]}}",
            r.mode.slug(),
            escape_json_string(r.mode.label()),
            r.bytes_recovered_correctly,
            r.recovered_key_hex,
            r.avg_energy_pj_per_enc,
            r.avg_vdd_droop_mv,
            r.target_byte_result.true_key_abs_r,
            r.target_byte_result.max_wrong_abs_r,
            r.target_byte_result.true_key_rank,
            mtd_str,
            bytes_arr.join(",")
        )
    };

    let spectrum_json: Vec<String> = focus
        .target_hypothesis_abs_r
        .iter()
        .map(|v| format!("{:.5}", v))
        .collect();
    let mtd_json: Vec<String> = focus
        .mtd_curve
        .iter()
        .map(|p| {
            format!(
                "{{\"n\":{},\"true_r\":{:.5},\"wrong_r\":{:.5},\"ok\":{}}}",
                p.trace_count, p.true_key_abs_r, p.max_wrong_abs_r, p.recovered_correctly
            )
        })
        .collect();

    let focus_slug = match focus.mode {
        CountermeasureMode::UnprotectedCmos => "unprotected",
        CountermeasureMode::WddlDualRail => "wddl",
        CountermeasureMode::BooleanMasked => "masked",
    };

    Ok(format!(
        "{{\"ok\":true,\"mode\":\"sidechannel\",\"num_traces\":{},\"target_byte\":{},\"target_true_byte_hex\":\"{:02x}\",\"true_key_hex\":\"{}\",\"focus_mode\":\"{}\",\"wddl_energy_overhead_ratio\":{:.4},\"masked_energy_overhead_ratio\":{:.4},\"unprotected\":{},\"wddl\":{},\"masked\":{},\"focus_spectrum\":[{}],\"focus_mtd\":[{}]}}",
        cfg.num_traces,
        cfg.target_byte,
        cfg.secret_key[cfg.target_byte],
        cmp.unprotected.true_key_hex,
        focus_slug,
        cmp.wddl_energy_overhead_ratio,
        cmp.masked_energy_overhead_ratio,
        serialize_summary(&cmp.unprotected),
        serialize_summary(&cmp.wddl),
        serialize_summary(&cmp.masked),
        spectrum_json.join(","),
        mtd_json.join(",")
    ))
}

/// Compile a high-level ThermoLang (`.th`) program, run an honest head-to-head A/B comparison
/// of Unscheduled vs. Thermodynamic DAG-Scheduled code on `ClockCycleEngine`, and store JSON in
/// `LAST_RESULT`. Returns `0` on success, `1` on compile or simulation error.
///
/// # Safety
/// `src_ptr` must point to `src_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn compile_and_run_th_json(
    src_ptr: *const u8,
    src_len: usize,
    enable_schedule: i32,
) -> i32 {
    let bytes = if src_ptr.is_null() || src_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(src_ptr, src_len) }
    };

    let Ok(src) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Input bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    match execute_compile_and_run_th_json(src, enable_schedule != 0) {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Pure-Rust high-level `.th` compiler + A/B scheduler comparison returning structured JSON.
pub fn execute_compile_and_run_th_json(src: &str, enable_schedule: bool) -> Result<String, String> {
    let cmp = compile_and_compare_th(src).map_err(|e| format!("Compile error: {}", e))?;
    let active_compiled = if enable_schedule {
        &cmp.scheduled
    } else {
        &cmp.unscheduled
    };
    let active_report = if enable_schedule {
        &cmp.scheduled_report
    } else {
        &cmp.unscheduled_report
    };

    let regs_hex: Vec<String> = cmp
        .final_registers_u64
        .iter()
        .map(|v| format!("\"0x{:016X}\"", v))
        .collect();
    let l1_entries: Vec<String> = cmp
        .final_l1_lines
        .iter()
        .map(|(line, val)| format!("{{\"line\":{},\"hex\":\"0x{:08X}\"}}", line, val))
        .collect();

    Ok(format!(
        "{{\"ok\":true,\"mode\":\"compiler\",\"program_name\":\"{}\",\"scheduler_enabled\":{},\"assembly_source\":\"{}\",\"bit_exact_parity\":{},\"constant_folds\":{},\"dead_writes_eliminated\":{},\"dag_reorderings\":{},\"l1_spills_used\":{},\"const_pool_entries\":{},\"instruction_count\":{},\"unscheduled_cycles\":{},\"scheduled_cycles\":{},\"cycle_reduction\":{},\"unscheduled_energy_pj\":{:.4},\"scheduled_energy_pj\":{:.4},\"energy_saved_pct\":{:.4},\"unscheduled_bus_hamming\":{},\"scheduled_bus_hamming\":{},\"bus_hamming_reduction\":{},\"min_vdd_volts\":{:.4},\"total_cycles\":{},\"final_registers_hex\":[{}],\"final_l1_lines\":[{}]}}",
        escape_json_string(&cmp.program_name),
        enable_schedule,
        escape_json_string(&active_compiled.assembly_source),
        cmp.bit_exact_parity,
        cmp.scheduled.stats.constant_folds,
        cmp.scheduled.stats.dead_writes_eliminated,
        cmp.scheduled.stats.dag_reorderings,
        cmp.scheduled.stats.l1_spills_used,
        cmp.scheduled.stats.const_pool_entries,
        active_compiled.stats.instruction_count,
        cmp.unscheduled_report.total_executed_cycles,
        cmp.scheduled_report.total_executed_cycles,
        cmp.cycle_reduction,
        cmp.unscheduled_report.total_energy_joules * 1e12,
        cmp.scheduled_report.total_energy_joules * 1e12,
        cmp.energy_saved_pct,
        cmp.unscheduled.stats.estimated_bus_hamming_transitions,
        cmp.scheduled.stats.estimated_bus_hamming_transitions,
        cmp.bus_hamming_reduction,
        active_report.min_vdd_supply_volts,
        active_report.total_executed_cycles,
        regs_hex.join(","),
        l1_entries.join(",")
    ))
}

/// Run 5nm 2D physical silicon placement (Wirelength-Only HPWL vs. Thermal-Aware A/B),
/// Abacus row legalization, BEOL Elmore wire-RC STA & 16x16 2D silicon thermal solving,
/// storing structured JSON (plus DEF 5.8 & SVG exports) in `LAST_RESULT`.
/// Returns `0` on success, `1` on error.
///
/// # Safety
/// `design_ptr` must point to `design_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_physical_layout_json(
    design_ptr: *const u8,
    design_len: usize,
    ambient_k: f64,
    thermal_weight: f64,
    show_thermal_aware: i32,
) -> i32 {
    let bytes = if design_ptr.is_null() || design_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(design_ptr, design_len) }
    };

    let Ok(design_slug) = std::str::from_utf8(bytes) else {
        store_result(
            "{\"ok\":false,\"error\":\"Design name bytes are not valid UTF-8\"}".to_string(),
        );
        return 1;
    };

    match execute_physical_layout_json(
        design_slug,
        ambient_k,
        thermal_weight,
        show_thermal_aware != 0,
    ) {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Pure-Rust 5nm 2D physical layout A/B JSON serializer (shared by WASM ABI and native tests).
pub fn execute_physical_layout_json(
    design_slug: &str,
    ambient_k: f64,
    thermal_weight: f64,
    show_thermal_aware: bool,
) -> Result<String, String> {
    let design = BuiltinLayoutDesign::parse_slug(design_slug).ok_or_else(|| {
        format!(
            "Unknown layout design '{}'. Choose thermo_core, mesi_soc, or wddl_aes.",
            design_slug
        )
    })?;
    let netlist = build_builtin_layout_netlist(design, ambient_k.clamp(250.0, 350.0));
    let cmp = compare_hpwl_vs_thermal_aware(&netlist, thermal_weight.clamp(0.05, 0.95));
    let active: &LayoutReport = if show_thermal_aware {
        &cmp.thermal_aware
    } else {
        &cmp.hpwl_only
    };

    let ser_summary = |r: &LayoutReport| -> String {
        format!(
            "{{\"objective\":\"{}\",\"total_hpwl_um\":{:.2},\"max_net_hpwl_um\":{:.2},\"total_wire_cap_ff\":{:.2},\"wire_energy_pj\":{:.4},\"gate_delay_ps\":{:.2},\"wire_elmore_ps\":{:.2},\"total_delay_ps\":{:.2},\"pre_fmax_ghz\":{:.2},\"post_fmax_ghz\":{:.2},\"wire_derate_pct\":{:.2},\"peak_temp_k\":{:.2},\"avg_temp_k\":{:.2},\"min_temp_k\":{:.2},\"gradient_k\":{:.2},\"overlaps\":{},\"oob\":{}}}",
            escape_json_string(&r.objective_label),
            r.total_hpwl_um,
            r.max_net_hpwl_um,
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
            r.min_temp_k,
            r.thermal_gradient_k,
            r.overlap_count,
            r.out_of_bounds_count
        )
    };

    let cells_json: Vec<String> = active
        .cells
        .iter()
        .map(|c| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"type\":\"{}\",\"domain\":\"{}\",\"color\":\"{}\",\"x\":{:.3},\"y\":{:.3},\"w\":{:.3},\"h\":{:.3},\"row\":{},\"power_mw\":{:.2},\"temp_k\":{:.2}}}",
                c.id,
                escape_json_string(&c.name),
                escape_json_string(&c.cell_type),
                escape_json_string(c.domain.label()),
                c.domain.color_hex(),
                c.x_um,
                c.y_um,
                c.width_um,
                c.height_um,
                c.row_index,
                c.power_mw,
                c.local_temp_k
            )
        })
        .collect();

    let nets_json: Vec<String> = active
        .nets
        .iter()
        .map(|n| {
            let sinks: Vec<String> = n.sink_cells.iter().map(|s| s.to_string()).collect();
            format!(
                "{{\"name\":\"{}\",\"drv\":{},\"sinks\":[{}],\"hpwl\":{:.2},\"layer\":\"{}\",\"elmore_ps\":{:.2},\"cap_ff\":{:.2}}}",
                escape_json_string(&n.name),
                n.driver_cell,
                sinks.join(","),
                n.hpwl_um,
                n.metal_layer,
                n.elmore_delay_ps,
                n.wire_cap_ff
            )
        })
        .collect();

    let grid_rows: Vec<String> = active
        .thermal_grid_k
        .iter()
        .map(|row| {
            let vals: Vec<String> = row.iter().map(|t| format!("{:.2}", t)).collect();
            format!("[{}]", vals.join(","))
        })
        .collect();

    let routing = route_manhattan_m1_m4(active);
    let cts = synthesize_clock_tree(&netlist, active, &routing);
    let gds_bytes = export_layout_gdsii_with_cts(active, &routing, Some(&cts));
    let gds_summary = verify_gdsii_stream(&gds_bytes)
        .map_err(|e| format!("GDSII v6.0 self-verification error: {}", e))?;
    let signoff = verify_gdsii_drc_lvs(&gds_bytes, &netlist)
        .map_err(|e| format!("GDSII DRC/LVS error: {}", e))?;
    let gds_byte_len = gds_bytes.len();
    store_binary(gds_bytes);

    let cts_segs_json: Vec<String> = cts
        .segments
        .iter()
        .map(|s| {
            format!(
                "{{\"l\":{},\"x1\":{:.2},\"y1\":{:.2},\"x2\":{:.2},\"y2\":{:.2}}}",
                s.layer, s.x1_um, s.y1_um, s.x2_um, s.y2_um
            )
        })
        .collect();
    let cts_bufs_json: Vec<String> = cts
        .buffers
        .iter()
        .map(|b| {
            format!(
                "{{\"name\":\"{}\",\"root\":{},\"x\":{:.2},\"y\":{:.2},\"arr\":{:.2}}}",
                escape_json_string(&b.name),
                b.is_root_icg,
                b.x_um,
                b.y_um,
                b.arrival_ps
            )
        })
        .collect();
    let cts_json = format!(
        "{{\"sink_count\":{},\"buffer_count\":{},\"tree_depth\":{},\"total_clock_wire_um\":{:.2},\"via45\":{},\"via56\":{},\"min_delay_ps\":{:.2},\"max_delay_ps\":{:.2},\"clock_skew_ps\":{:.2},\"clock_power_mw\":{:.4},\"signoff_fmax_ghz\":{:.2},\"setup_slack_ps\":{:.2},\"setup_pass\":{},\"hold_slack_ps\":{:.2},\"hold_buffers\":{},\"hold_pass\":{},\"buffers\":[{}],\"segments\":[{}]}}",
        cts.sink_count,
        cts.buffer_count,
        cts.tree_depth,
        cts.total_clock_wire_um,
        cts.via45_count,
        cts.via56_count,
        cts.min_insertion_delay_ps,
        cts.max_insertion_delay_ps,
        cts.clock_skew_ps,
        cts.clock_power_mw,
        cts.sta.signoff_fmax_ghz,
        cts.sta.setup_slack_ps,
        cts.sta.setup_pass,
        cts.sta.post_fix_hold_slack_ps,
        cts.sta.hold_buffers_inserted,
        cts.sta.hold_pass,
        cts_bufs_json.join(","),
        cts_segs_json.join(",")
    );
    let signoff_json = format!(
        "{{\"drc_clean\":{},\"drc_total\":{},\"die_err\":{},\"cell_err\":{},\"width_err\":{},\"space_err\":{},\"via_err\":{},\"lvs_clean\":{},\"devices_ext\":{},\"devices_sch\":{},\"open_nets\":{},\"shorted_nets\":{},\"clk_sinks_conn\":{},\"clk_sinks_exp\":{},\"tapeout_signoff_pass\":{}}}",
        signoff.drc_clean,
        signoff.drc_total_violations,
        signoff.drc_die_enclosure_violations,
        signoff.drc_cell_overlap_violations,
        signoff.drc_min_width_violations,
        signoff.drc_min_spacing_violations,
        signoff.drc_via_enclosure_violations,
        signoff.lvs_clean,
        signoff.lvs_extracted_devices,
        signoff.lvs_schematic_devices,
        signoff.lvs_open_nets,
        signoff.lvs_shorted_nets,
        signoff.lvs_connected_clock_sinks,
        signoff.lvs_expected_clock_sinks,
        signoff.tapeout_signoff_pass
    );

    let segs_json: Vec<String> = routing
        .segments
        .iter()
        .map(|s| {
            format!(
                "{{\"l\":{},\"x1\":{:.2},\"y1\":{:.2},\"x2\":{:.2},\"y2\":{:.2}}}",
                s.layer, s.x1_um, s.y1_um, s.x2_um, s.y2_um
            )
        })
        .collect();
    let vias_json: Vec<String> = routing
        .vias
        .iter()
        .map(|v| {
            format!(
                "{{\"lo\":{},\"x\":{:.2},\"y\":{:.2}}}",
                v.lower_layer, v.x_um, v.y_um
            )
        })
        .collect();
    let cong_rows: Vec<String> = routing
        .congestion_grid_pct
        .iter()
        .map(|row| {
            let vals: Vec<String> = row.iter().map(|c| format!("{:.1}", c)).collect();
            format!("[{}]", vals.join(","))
        })
        .collect();

    let routing_json = format!(
        "{{\"routed_nets\":{},\"unrouted_nets\":{},\"ripup_passes\":{},\"total_routed_len_um\":{:.2},\"detour_ratio\":{:.3},\"total_vias\":{},\"via12\":{},\"via23\":{},\"via34\":{},\"drc_short_count\":{},\"max_congestion_pct\":{:.1},\"avg_congestion_pct\":{:.1},\"post_route_wire_elmore_ps\":{:.2},\"post_route_fmax_ghz\":{:.2},\"post_route_wire_energy_pj\":{:.4},\"gds_byte_len\":{},\"gds_boundaries\":{},\"gds_paths\":{},\"congestion_grid_pct\":[{}],\"segments\":[{}],\"vias\":[{}]}}",
        routing.routed_net_count,
        routing.unrouted_net_count,
        routing.ripup_reroute_passes,
        routing.total_routed_len_um,
        routing.detour_ratio,
        routing.total_vias,
        routing.via12_count,
        routing.via23_count,
        routing.via34_count,
        routing.drc_short_count,
        routing.max_congestion_pct,
        routing.avg_congestion_pct,
        routing.post_route_wire_elmore_ps,
        routing.post_route_fmax_ghz,
        routing.post_route_wire_energy_pj,
        gds_byte_len,
        gds_summary.boundary_count,
        gds_summary.path_count,
        cong_rows.join(","),
        segs_json.join(","),
        vias_json.join(",")
    );

    let def_text = export_layout_def(active);
    let svg_text = export_routed_layout_svg(active, &routing);

    Ok(format!(
        "{{\"ok\":true,\"mode\":\"layout\",\"design_slug\":\"{}\",\"design_name\":\"{}\",\"design_title\":\"{}\",\"active_view\":\"{}\",\"die_width_um\":{:.2},\"die_height_um\":{:.2},\"row_height_um\":{:.2},\"row_count\":{},\"placed_cell_count\":{},\"net_count\":{},\"die_utilization_pct\":{:.2},\"both_legal_zero_overlaps\":{},\"peak_temp_reduction_k\":{:.2},\"thermal_gradient_reduction_k\":{:.2},\"hpwl_delta_pct\":{:.2},\"wire_energy_delta_pct\":{:.2},\"post_layout_fmax_delta_ghz\":{:.2},\"hpwl_only\":{},\"thermal_aware\":{},\"active\":{},\"routing\":{},\"cts\":{},\"drc_lvs\":{},\"thermal_grid_k\":[{}],\"cells\":[{}],\"nets\":[{}],\"def_text\":\"{}\",\"svg_text\":\"{}\"}}",
        design.slug(),
        escape_json_string(&active.design_name),
        escape_json_string(design.title()),
        if show_thermal_aware {
            "thermal_aware"
        } else {
            "hpwl_only"
        },
        active.die_width_um,
        active.die_height_um,
        active.row_height_um,
        active.row_count,
        active.placed_cell_count,
        active.net_count,
        active.die_utilization_pct,
        cmp.both_legal_zero_overlaps,
        cmp.peak_temp_reduction_k,
        cmp.thermal_gradient_reduction_k,
        cmp.hpwl_delta_pct,
        cmp.wire_energy_delta_pct,
        cmp.post_layout_fmax_delta_ghz,
        ser_summary(&cmp.hpwl_only),
        ser_summary(&cmp.thermal_aware),
        ser_summary(active),
        routing_json,
        cts_json,
        signoff_json,
        grid_rows.join(","),
        cells_json.join(","),
        nets_json.join(","),
        escape_json_string(&def_text),
        escape_json_string(&svg_text)
    ))
}

/// Run a 3-way Out-of-Order Spectre-v1 Flush+Reload campaign (Unprotected OoO vs. LFENCE Barrier
/// vs. InvisiSpec Shadow Buffer) and store structured JSON in `LAST_RESULT`.
/// `focus_mode`: `0` = Unprotected OoO, `1` = LFENCE Barrier, `2` = InvisiSpec Shadow Buffer.
/// Returns `0` on success, `1` on UTF-8 error.
///
/// # Safety
/// `secret_ptr` must point to `secret_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_spectre_v1_json(
    secret_ptr: *const u8,
    secret_len: usize,
    btb_train_iters: usize,
    focus_byte_idx: usize,
    focus_mode: i32,
) -> i32 {
    let bytes = if secret_ptr.is_null() || secret_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(secret_ptr, secret_len) }
    };

    let Ok(secret) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Secret bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    let json = execute_spectre_v1_json(secret, btb_train_iters, focus_byte_idx, focus_mode);
    store_result(json);
    0
}

/// Pure-Rust 3-way Spectre-v1 OoO Flush+Reload JSON serializer (shared by WASM ABI and native tests).
pub fn execute_spectre_v1_json(
    secret: &str,
    btb_train_iters: usize,
    focus_byte_idx: usize,
    focus_mode: i32,
) -> String {
    let cfg = SpectreConfig {
        secret: secret.to_string(),
        btb_train_iters: btb_train_iters.clamp(1, 16),
        focus_byte_idx,
    };
    let cmp = run_spectre_v1_three_way(&cfg);
    let focus: &SpectreModeReport = match focus_mode {
        1 => &cmp.lfence,
        2 => &cmp.invisispec,
        _ => &cmp.unprotected,
    };

    let ser_mode = |r: &SpectreModeReport| -> String {
        let bytes_arr: Vec<String> = r
            .byte_results
            .iter()
            .map(|b| {
                let rec_hex = match b.recovered_byte {
                    Some(v) => format!("\"0x{:02X}\"", v),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"idx\":{},\"true_hex\":\"0x{:02X}\",\"true_char\":\"{}\",\"rec_hex\":{},\"leaked\":{},\"true_lat\":{},\"other_lat\":{},\"l1_polluted\":{},\"shadow_flushed\":{}}}",
                    b.index,
                    b.true_byte,
                    escape_json_string(&if b.true_byte.is_ascii_graphic() || b.true_byte == b' ' {
                        (b.true_byte as char).to_string()
                    } else {
                        ".".to_string()
                    }),
                    rec_hex,
                    b.leaked_correctly,
                    b.true_slot_latency_cyc,
                    b.min_other_latency_cyc,
                    b.l1_polluted,
                    b.shadow_flushed
                )
            })
            .collect();
        format!(
            "{{\"mode\":\"{}\",\"label\":\"{}\",\"bytes_leaked\":{},\"secret_len\":{},\"recovered_string\":\"{}\",\"total_victim_cycles\":{},\"benign_train_cycles\":{},\"rob_squashes\":{},\"transient_loads\":{},\"l1_pollutions\":{},\"shadow_flushes\":{},\"arch_violations\":{},\"bytes\":[{}]}}",
            r.mode.slug(),
            escape_json_string(r.mode.label()),
            r.bytes_leaked,
            r.secret_len,
            escape_json_string(&r.recovered_string),
            r.total_victim_cycles,
            r.benign_train_cycles,
            r.rob_mispredict_squashes,
            r.transient_loads_executed,
            r.l1_pollutions_leaked,
            r.shadow_flushes_contained,
            r.architectural_memory_violations,
            bytes_arr.join(",")
        )
    };

    let probes: Vec<String> = focus
        .focus_probe_latencies
        .iter()
        .map(|v| v.to_string())
        .collect();
    let timeline: Vec<String> = focus
        .rob_timeline
        .iter()
        .map(|ev| {
            format!(
                "{{\"cycle\":{},\"stage\":\"{}\",\"detail\":\"{}\",\"speculative\":{},\"leaked\":{}}}",
                ev.cycle,
                escape_json_string(&ev.stage),
                escape_json_string(&ev.detail),
                ev.speculative,
                ev.leaked_to_l1
            )
        })
        .collect();

    format!(
        "{{\"ok\":true,\"mode\":\"spectre\",\"secret\":\"{}\",\"btb_train_iters\":{},\"focus_byte_idx\":{},\"focus_true_byte\":{},\"focus_mode\":\"{}\",\"lfence_overhead_pct\":{:.2},\"invisispec_overhead_pct\":{:.2},\"unprotected\":{},\"lfence\":{},\"invisispec\":{},\"focus_probe_latencies\":[{}],\"focus_timeline\":[{}]}}",
        escape_json_string(&cmp.secret),
        cmp.btb_train_iters,
        cmp.focus_byte_idx,
        focus.focus_true_byte,
        focus.mode.slug(),
        cmp.lfence_overhead_pct,
        cmp.invisispec_overhead_pct,
        ser_mode(&cmp.unprotected),
        ser_mode(&cmp.lfence),
        ser_mode(&cmp.invisispec),
        probes.join(","),
        timeline.join(",")
    )
}

/// Execute a 3-way 5nm Active Fault-Injection AES-128 Round-9 DFA campaign
/// (Unprotected AES-128 vs. TMR Majority Voter vs. Dual-Rail Fault Trap) and store JSON in `LAST_RESULT`.
/// `focus_mode`: `0` = Unprotected, `1` = TMR Majority Voter, `2` = Dual-Rail Fault Trap.
/// Returns `0` on success, `1` on key parse error.
///
/// # Safety
/// `key_ptr` must point to `key_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_fault_dfa_json(
    key_ptr: *const u8,
    key_len: usize,
    glitch_droop_mv: f64,
    focus_mode: i32,
) -> i32 {
    let bytes = if key_ptr.is_null() || key_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(key_ptr, key_len) }
    };

    let Ok(key_hex) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Key bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    match execute_fault_dfa_json(key_hex, glitch_droop_mv, focus_mode) {
        Ok(json) => {
            store_result(json);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Pure-Rust 3-way 5nm Active Fault-Injection AES-128 DFA JSON serializer.
pub fn execute_fault_dfa_json(
    key_hex: &str,
    glitch_droop_mv: f64,
    focus_mode: i32,
) -> Result<String, String> {
    let cmp = run_dfa_three_way(key_hex, glitch_droop_mv)?;
    let focus: &DfaModeReport = match focus_mode {
        1 => &cmp.tmr,
        2 => &cmp.dual_rail,
        _ => &cmp.unprotected,
    };

    let ser_mode = |r: &DfaModeReport| -> String {
        let cols: Vec<String> = r
            .columns
            .iter()
            .map(|c| {
                format!(
                    "{{\"col\":{},\"cands1\":{},\"cands2\":{},\"unique\":{},\"ct_idx\":[{},{},{},{}],\"true_k10\":[\"{:02x}\",\"{:02x}\",\"{:02x}\",\"{:02x}\"]}}",
                    c.col,
                    c.candidates_after_fault1,
                    c.candidates_after_fault2,
                    c.unique_subkey_recovered,
                    c.ct_indices[0],
                    c.ct_indices[1],
                    c.ct_indices[2],
                    c.ct_indices[3],
                    c.true_k10_bytes[0],
                    c.true_k10_bytes[1],
                    c.true_k10_bytes[2],
                    c.true_k10_bytes[3]
                )
            })
            .collect();
        let diff_arr: Vec<String> = r
            .sample_diff_mask
            .iter()
            .map(|b| format!("\"{:02x}\"", b))
            .collect();
        format!(
            "{{\"mode\":\"{}\",\"label\":\"{}\",\"bytes_recovered\":{},\"recovered_key_hex\":\"{}\",\"faults_injected\":{},\"faults_masked\":{},\"alarms\":{},\"zeroized\":{},\"area_overhead\":{:.2},\"faulty_ct_hex\":\"{}\",\"diff_mask\":[{}],\"columns\":[{}]}}",
            r.mode.slug(),
            escape_json_string(r.mode.label()),
            r.bytes_recovered,
            r.recovered_key_hex,
            r.faults_injected,
            r.faults_masked_by_tmr,
            r.fault_alarms_raised,
            r.zeroized_outputs,
            r.area_energy_overhead_ratio,
            r.sample_faulty_ciphertext_hex,
            diff_arr.join(","),
            cols.join(",")
        )
    };

    Ok(format!(
        "{{\"ok\":true,\"mode\":\"dfa\",\"true_key_hex\":\"{}\",\"plaintext_hex\":\"{}\",\"clean_ct_hex\":\"{}\",\"focus_mode\":\"{}\",\"glitch\":{{\"droop_mv\":{:.1},\"vdd_eff_v\":{:.3},\"crit_path_ps\":{:.1},\"clock_period_ps\":{:.1},\"setup_slack_ps\":{:.1},\"regime\":\"{}\",\"regime_label\":\"{}\"}},\"unprotected\":{},\"tmr\":{},\"dual_rail\":{}}}",
        cmp.true_key_hex,
        cmp.plaintext_hex,
        cmp.clean_ciphertext_hex,
        focus.mode.slug(),
        cmp.glitch.glitch_droop_mv,
        cmp.glitch.effective_vdd_v,
        cmp.glitch.glitched_crit_path_ps,
        cmp.glitch.clock_period_ps,
        cmp.glitch.setup_slack_ps,
        cmp.glitch.regime.slug(),
        escape_json_string(cmp.glitch.regime.label()),
        ser_mode(&cmp.unprotected),
        ser_mode(&cmp.tmr),
        ser_mode(&cmp.dual_rail)
    ))
}

/// Execute the NIST FIPS 203 ML-KEM (Kyber, q=3329) Constant-Time NTT, Module-LWE Round-Trip
/// & KyberSlash Timing Side-Channel A/B Lab and store JSON in `LAST_RESULT`.
/// Returns `0` on success, `1` on UTF-8 error.
///
/// # Safety
/// `msg_ptr` must point to `msg_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_ml_kem_pqc_json(
    msg_ptr: *const u8,
    msg_len: usize,
    samples: usize,
) -> i32 {
    let bytes = if msg_ptr.is_null() || msg_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(msg_ptr, msg_len) }
    };

    let Ok(msg) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Message bytes are not valid UTF-8\"}".to_string());
        return 1;
    };

    store_result(execute_ml_kem_pqc_json(msg, samples));
    0
}

/// Run the 5nm Weight-Stationary Systolic AI / Tensor Core & Tiled Transformer Attention lab
/// and store structured JSON in `LAST_RESULT`.
/// `workload_code`: `0` = Compare GEMM (SRAM vs DRAM), `1` = GEMM only, `2` = Tiled Attention (`Q*K^T*V`).
/// Returns `0` on success.
#[unsafe(no_mangle)]
pub extern "C" fn run_systolic_ai_json(
    workload_code: i32,
    array_dim: usize,
    matrix_dim: usize,
    sram_kb: usize,
) -> i32 {
    store_result(execute_systolic_ai_json(
        workload_code,
        array_dim,
        matrix_dim,
        sram_kb,
    ));
    0
}

/// Pure-Rust 5nm Systolic AI & Tiled Attention JSON serializer (shared by WASM ABI & tests).
pub fn execute_systolic_ai_json(
    workload_code: i32,
    array_dim: usize,
    matrix_dim: usize,
    sram_kb: usize,
) -> String {
    let workload = match workload_code {
        1 => SystolicWorkload::Gemm,
        2 => SystolicWorkload::TiledAttention,
        _ => SystolicWorkload::CompareGemm,
    };
    let cfg = SystolicConfig {
        workload,
        array_dim,
        matrix_dim,
        sram_kb,
        ..SystolicConfig::default()
    };
    let report = run_systolic_simulation(&cfg);
    let inner = report.to_json();
    let trimmed = inner.strip_prefix('{').unwrap_or(&inner);
    format!("{{\"ok\":true,\"mode\":\"systolic\",{}", trimmed)
}

/// Run the v2.0.0 Multi-Macro 5nm Heterogeneous SoC Tape-Out Sign-Off (EMIR, Thermal, Crosstalk,
/// SPICE `.cir`, DEF 5.8, and Binary GDSII v6.0) and store structured JSON in `LAST_RESULT`
/// and raw Binary GDSII v6.0 bytes in `LAST_BINARY`.
/// `scenario_code`: `0` = Simultaneous Burst, `1` = AI-Heavy, `2` = Crypto Island (AI Power-Gated).
/// Returns `0` on success.
#[unsafe(no_mangle)]
pub extern "C" fn run_soc_tapeout_json(
    scenario_code: i32,
    bump_pitch_um: f64,
    ground_shielding: i32,
) -> i32 {
    run_soc_multinode_json(0, scenario_code, bump_pitch_um, ground_shielding)
}

/// Run the v2.1.0 Multi-Node (`5nm` / `7nm` / `130nm`) Heterogeneous SoC Tape-Out Sign-Off
/// (EMIR, Thermal, Crosstalk, 3-Node Scaling Comparison, 1-to-1 SPICE `.cir`, DEF 5.8,
/// and Binary GDSII v6.0).
#[unsafe(no_mangle)]
pub extern "C" fn run_soc_multinode_json(
    pdk_code: i32,
    scenario_code: i32,
    bump_pitch_um: f64,
    ground_shielding: i32,
) -> i32 {
    let cfg = SocTapeoutConfig {
        pdk: PdkNode::from_code(pdk_code),
        scenario: SocScenario::from_code(scenario_code),
        bump_pitch_um,
        ground_shielding: ground_shielding != 0,
    };
    let rep = run_soc_tapeout_signoff(&cfg);
    store_binary(rep.gds_bytes.clone());
    let inner = rep.to_json();
    let trimmed = inner.strip_prefix('{').unwrap_or(&inner);
    store_result(format!(
        "{{\"ok\":true,\"mode\":\"soc_tapeout\",{}",
        trimmed
    ));
    0
}

/// Run the v2.2.0 4x4 2D Mesh NoC & 2.5D UCIe Chiplet Interconnect A/B Lab.
/// `workload_code`: `0` = AllReduce, `1` = Systolic Halo, `2` = Adversarial Transpose.
#[unsafe(no_mangle)]
pub extern "C" fn run_noc_mesh_json(workload_code: i32, packets_per_tile: usize) -> i32 {
    let cfg = NocConfig {
        workload: NocWorkload::from_code(workload_code),
        packets_per_tile,
        ..NocConfig::default()
    };
    let rep = run_noc_mesh_simulation(&cfg);
    let inner = rep.to_json();
    let trimmed = inner.strip_prefix('{').unwrap_or(&inner);
    store_result(format!("{{\"ok\":true,\"mode\":\"noc\",{}", trimmed));
    0
}

/// Run the v2.2.0 Glitch-Resistant Domain-Oriented Masking (DOM) & 3-Way Welch t-Test TVLA Lab.
#[unsafe(no_mangle)]
pub extern "C" fn run_dom_masking_json(num_traces: usize) -> i32 {
    let cfg = DomConfig {
        num_traces,
        ..DomConfig::default()
    };
    let rep = run_dom_masking_campaign(&cfg);
    let inner = rep.to_json();
    let trimmed = inner.strip_prefix('{').unwrap_or(&inner);
    store_result(format!("{{\"ok\":true,\"mode\":\"dom\",{}", trimmed));
    0
}

/// Run the v2.3.0 Multi-Chiplet Quantized LLM Inference Engine (W4A8/W8A8/FP16, KV-Cache, MoE, UCIe).
#[unsafe(no_mangle)]
pub extern "C" fn run_llm_inference_json(
    model_code: i32,
    precision_code: i32,
    parallel_code: i32,
    context_len: usize,
    batch_size: usize,
    pdk_code: i32,
) -> i32 {
    let cfg = LlmConfig {
        model: LlmModelPreset::from_code(model_code),
        precision: LlmPrecision::from_code(precision_code),
        parallelism: LlmParallelism::from_code(parallel_code),
        context_len,
        batch_size,
        pdk: PdkNode::from_code(pdk_code),
    };
    let rep = run_llm_inference(&cfg);
    store_result(llm_report_to_json(&rep));
    0
}

/// Run the v3.2.0 1.58-Bit Balanced-Ternary CNTFET/ZVS Accelerator & 3-Way Security-vs-Energy TVLA Lab.
#[unsafe(no_mangle)]
pub extern "C" fn run_ternary_zvs_json(
    sparsity_pct: f64,
    lc_q_factor: f64,
    batch_reuse: usize,
    vmid_drift_mv: f64,
    tvla_traces: usize,
    seed: u32,
) -> i32 {
    let cfg = TernaryZvsConfig {
        sparsity_pct,
        lc_q_factor,
        batch_reuse,
        vmid_drift_mv,
        tvla_traces,
        seed: if seed == 0 { 0xB17E_7391 } else { seed as u64 },
    };
    let rep = run_ternary_zvs_simulation(&cfg);
    store_result(ternary_zvs_report_to_json(&rep));
    0
}

/// Run the v3.0.0 Silicon Shuttle, 36-Point CMOS Transistor SPICE Characterization & Gate-Level Glitch VCD TVLA Lab.
#[unsafe(no_mangle)]
pub extern "C" fn run_shuttle_spice_json(glitch_cycles: usize) -> i32 {
    let sp = match run_spice_cell_characterization(false) {
        Ok(r) => r,
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            return 1;
        }
    };
    let n = glitch_cycles.clamp(128, 1200);
    let (v_naive, lbls_n) = synthesize_delay_glitch_vcd_sample(false, n, 42);
    let (v_dom, lbls_d) = synthesize_delay_glitch_vcd_sample(true, n, 42);
    let cfg = VcdTvlaConfig {
        period_units: 1000,
        start_offset_units: 0,
        bins_per_cycle: 16,
        scope_filter: Some("dut".into()),
    };
    let rn = analyze_vcd_tvla(&v_naive, &lbls_n, &cfg).unwrap();
    let rd = analyze_vcd_tvla(&v_dom, &lbls_d, &cfg).unwrap();

    // Small illustrative snippet of real generated VCD for custom-paste preview
    let sample_vcd: String = v_naive.lines().take(34).collect::<Vec<_>>().join("\n");

    let json = format!(
        "{{\"ok\":true,\"mode\":\"shuttle\",\"spice\":{},\"glitch_naive\":{},\"glitch_dom\":{},\
         \"sample_vcd\":\"{}\",\"shuttle\":{{\"top_module\":\"tt_um_thermo_sec_ai\",\"tiles\":\"2x2\",\
         \"clock_mhz\":50,\"pdk_targets\":[\"SkyWater sky130A\",\"IHP SG13G2\"],\
         \"modes\":[\
           {{\"id\":0,\"name\":\"DOM-indep Masked AND\",\"module\":\"dom_and_gadget\",\"sat\":\"SAT-18 (2^40 t-SNI)\",\"fmax_5nm\":\"83.54 GHz\",\"cells\":114}},\
           {{\"id\":1,\"name\":\"W4A8 INT4-Dequant MAC\",\"module\":\"w4a8_dequant_mac\",\"sat\":\"SAT-20 (2^48 INT32 Sat)\",\"fmax_5nm\":\"5.56 GHz\",\"cells\":1088}},\
           {{\"id\":2,\"name\":\"Top-2 of 4 MoE Router\",\"module\":\"moe_top2_router\",\"sat\":\"SAT-21 (2^32 Optimal)\",\"fmax_5nm\":\"10.80 GHz\",\"cells\":335}},\
           {{\"id\":3,\"name\":\"2D Mesh XY NoC Router\",\"module\":\"noc_xy_router\",\"sat\":\"SAT-17 (Turn Acyclic)\",\"fmax_5nm\":\"23.71 GHz\",\"cells\":108}}\
         ]}}}}",
        spice_char_report_to_json(&sp),
        vcd_tvla_report_to_json(&rn, "Naive Unreg Masked (5nm Gate Glitch)"),
        vcd_tvla_report_to_json(&rd, "DOM-Registered (5nm Barrier)"),
        escape_json_string(&sample_vcd)
    );
    store_result(json);
    0
}

/// Analyze any user-pasted IEEE 1364 `.vcd` text in the browser with Welch's t-test TVLA
/// (assumes alternating Fixed/Random cycles across `period_units`).
///
/// # Safety
/// `ptr` must point to `len` readable UTF-8 bytes in WASM linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_vcd_tvla_custom_json(
    ptr: *const u8,
    len: usize,
    period_units: u32,
    bins: usize,
) -> i32 {
    let bytes = if ptr.is_null() || len == 0 {
        &[][..]
    } else {
        // SAFETY: caller allocates valid UTF-8 linear-memory buffer via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let text = match std::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"Invalid UTF-8 VCD: {}\"}}",
                escape_json_string(&e.to_string())
            ));
            return 1;
        }
    };
    let period = (period_units as u64).max(1);
    let max_t = text
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix('#')
                .and_then(|r| r.trim().parse::<u64>().ok())
        })
        .max()
        .unwrap_or(0);
    let est_cycles = ((max_t / period) as usize + 1).clamp(4, 4096);
    let labels: Vec<u8> = (0..est_cycles).map(|i| (i & 1) as u8).collect();
    let cfg = VcdTvlaConfig {
        period_units: period,
        start_offset_units: 0,
        bins_per_cycle: bins.clamp(1, 32),
        scope_filter: None,
    };
    match analyze_vcd_tvla(text, &labels, &cfg) {
        Ok(rep) => {
            store_result(vcd_tvla_report_to_json(&rep, "Custom Pasted VCD"));
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Run the v3.1.0 Hardware Security Verification SDK (1st & 2nd-Order Multivariate VCD TVLA,
/// Combined DOM+TMR Fault Injection Campaign, and live SARIF v2.1.0 + HTML + JSON Certificate export)
/// and store structured JSON in `LAST_RESULT`.
/// `tier_idx`: `0` = Naive 2-share, `1` = 2-share DOM (`d=1`), `2` = 3-share DOM (`d=2`).
#[unsafe(no_mangle)]
pub extern "C" fn run_sec_audit_sdk_json(
    tier_idx: usize,
    tvla_order: u32,
    num_cycles: usize,
    fi_injections: usize,
) -> i32 {
    match run_security_audit_sdk(
        tier_idx.min(2),
        (tvla_order as u8).clamp(1, 2),
        num_cycles.clamp(128, 2000),
        fi_injections.clamp(64, 1024),
    ) {
        Ok(cert) => {
            let inner = export_sec_audit_json(&cert);
            let sarif = export_sec_audit_sarif(&cert);
            let html = export_sec_audit_html(&cert);
            let trimmed = inner
                .strip_prefix('{')
                .and_then(|s| s.strip_suffix('}'))
                .unwrap_or(&inner);
            let out = format!(
                "{{\"mode\":\"sec_audit\",{},\"sarif_text\":\"{}\",\"html_text\":\"{}\"}}",
                trimmed,
                escape_json_string(&sarif),
                escape_json_string(&html)
            );
            store_result(out);
            0
        }
        Err(msg) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&msg)
            ));
            1
        }
    }
}

/// Run the v3.2.0 Masked PQC Silicon Suite & Parametric Hash Foundry (FIPS 202 DOM-Keccak,
/// NIST ASCON-p, ThermoSponge-256, Custom ARX+Chi + FIPS 204 ML-DSA q=8380417 NTT) and store
/// structured JSON in `LAST_RESULT`.
///
/// # Safety
/// `msg_ptr` must point to `msg_len` readable UTF-8 bytes in WASM linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_pqc_hash_foundry_json(
    msg_ptr: *const u8,
    msg_len: usize,
    algo_code: usize,
    rounds: usize,
    rot0: u32,
    rot1: u32,
    rot2: u32,
) -> i32 {
    let bytes = if msg_ptr.is_null() || msg_len == 0 {
        &[][..]
    } else {
        // SAFETY: caller allocates valid UTF-8 linear-memory buffer via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(msg_ptr, msg_len) }
    };
    let msg = std::str::from_utf8(bytes).unwrap_or("abc");
    let algo = HashFoundryAlgo::from_code(algo_code);
    let max_r = if algo == HashFoundryAlgo::AsconP12 {
        12
    } else {
        24
    };
    let cfg = HashFoundryConfig {
        algo,
        rounds: rounds.clamp(1, max_r),
        rot0,
        rot1,
        rot2,
        message: msg.to_string(),
        tvla_cycles: 400,
    };
    match run_pqc_hash_foundry(&cfg) {
        Ok(rep) => {
            store_result(hash_foundry_report_to_json(&rep));
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run the v2.2.0 Verified High-Level Synthesis (`.th` -> Custom 5nm Pipelined Verilog + Auto-SAT).
///
/// # Safety
/// `ptr` must point to `len` readable UTF-8 bytes in WASM linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_hls_compile_json(ptr: *const u8, len: usize) -> i32 {
    let bytes = if ptr.is_null() || len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller passes valid linear memory slice allocated via `wasm_alloc`.
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let Ok(src) = std::str::from_utf8(bytes) else {
        store_result("{\"ok\":false,\"error\":\"Source is not valid UTF-8\"}".to_string());
        return 1;
    };
    match synthesize_th_to_hls(src, None) {
        Ok(rep) => {
            let inner = rep.to_json();
            let trimmed = inner.strip_prefix('{').unwrap_or(&inner);
            store_result(format!("{{\"ok\":true,\"mode\":\"hls\",{}", trimmed));
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e.to_string())
            ));
            1
        }
    }
}

/// Pure-Rust FIPS 203 ML-KEM-512 PQC & KyberSlash A/B JSON serializer.
pub fn execute_ml_kem_pqc_json(msg: &str, samples: usize) -> String {
    let rep = run_ml_kem_pqc_campaign(msg, samples);
    let ser_ks = |m: &KyberSlashModeReport| -> String {
        let cyc: Vec<String> = m.cycle_samples.iter().map(|v| v.to_string()).collect();
        let nrm: Vec<String> = m.secret_norms.iter().map(|v| v.to_string()).collect();
        format!(
            "{{\"mode\":\"{}\",\"label\":\"{}\",\"samples\":{},\"min_cyc\":{},\"max_cyc\":{},\"mean_cyc\":{:.1},\"stddev_cyc\":{:.2},\"pearson_r\":{:.3},\"welch_t\":{:.2},\"leak_detected\":{},\"energy_nj\":{:.2},\"cycles\":[{}],\"norms\":[{}]}}",
            m.mode_slug,
            escape_json_string(&m.label),
            m.sample_count,
            m.min_cycles,
            m.max_cycles,
            m.mean_cycles,
            m.stddev_cycles,
            m.pearson_r_secret,
            m.welch_t_statistic,
            m.timing_leak_detected,
            m.energy_nj_per_op,
            cyc.join(","),
            nrm.join(",")
        )
    };
    let spec_arr: Vec<String> = rep
        .ntt_parity
        .ntt_spectrum_preview
        .iter()
        .map(|v| v.to_string())
        .collect();
    let prod_arr: Vec<String> = rep
        .ntt_parity
        .poly_product_preview
        .iter()
        .map(|v| v.to_string())
        .collect();

    format!(
        "{{\"ok\":true,\"mode\":\"pqc\",\"q\":{},\"n\":{},\"k\":{},\"timing_variance_eliminated\":{},\"ntt\":{{\"matching\":{},\"total\":{},\"bit_exact\":{},\"schoolbook_muls\":{},\"ntt_muls\":{},\"speedup_x\":{:.2},\"spectrum\":[{}],\"product\":[{}]}},\"kem\":{{\"input_hex\":\"{}\",\"recovered_hex\":\"{}\",\"recovered_ascii\":\"{}\",\"bytes_matched\":{},\"exact\":{},\"max_noise\":{},\"noise_margin\":{},\"pk_hex\":\"{}\",\"ct_hex\":\"{}\"}},\"leaky\":{},\"ct_barrett\":{}}}",
        rep.q,
        rep.n,
        rep.k,
        rep.timing_variance_eliminated,
        rep.ntt_parity.matching_coeffs,
        rep.ntt_parity.total_coeffs,
        rep.ntt_parity.bit_exact_parity,
        rep.ntt_parity.schoolbook_muls,
        rep.ntt_parity.ntt_pipeline_muls,
        rep.ntt_parity.mul_speedup_x,
        spec_arr.join(","),
        prod_arr.join(","),
        rep.kem_roundtrip.input_message_hex,
        rep.kem_roundtrip.recovered_message_hex,
        escape_json_string(&rep.kem_roundtrip.recovered_ascii),
        rep.kem_roundtrip.bytes_matched,
        rep.kem_roundtrip.exact_recovery,
        rep.kem_roundtrip.max_lwe_noise_coeff,
        rep.kem_roundtrip.noise_safety_margin,
        rep.kem_roundtrip.pk_preview_hex,
        rep.kem_roundtrip.ct_preview_hex,
        ser_ks(&rep.leaky_branch_div),
        ser_ks(&rep.ct_barrett_silicon)
    )
}

/// Pure-Rust single-core execution returning structured JSON (shared by WASM ABI and native tests).
pub fn execute_single_core_json(
    src: &str,
    ambient_k: f64,
    thermal_stress_w: f64,
) -> Result<String, String> {
    let asm = parse_thermo_assembly(src).map_err(|e| format!("Assembly error: {}", e))?;

    let mut engine = ClockCycleEngine::new();
    engine.ambient_temp_k = ambient_k.clamp(250.0, 350.0);
    engine.thermal_stress_watts = thermal_stress_w.clamp(0.0, 220.0);
    asm.apply_seeds_to_engine(&mut engine)
        .map_err(|e| format!("Seed error: {}", e))?;

    let report = engine
        .run_program(&asm.program)
        .map_err(|e| format!("Simulation error: {}", e))?;

    // Collect final 64-bit register lanes
    let mut final_regs = [0u64; 8];
    for (r, slot) in final_regs.iter_mut().enumerate() {
        *slot = bits512_to_u64(&engine.processor.cores[0].zmm_registers[r].bits);
    }

    // Collect all seeded or stored L1 cache lines (plus output slots 0..128 if non-zero)
    let mut interesting_l1: BTreeSet<usize> = asm.seeds.l1_lines.keys().copied().collect();
    for instr in &asm.program.instructions {
        if let ThermoOpcode::StoreL1 { cache_line_idx, .. } = instr.opcode {
            interesting_l1.insert(cache_line_idx);
        }
    }
    for idx in 0..128usize {
        if let Ok((bits, _)) =
            engine.processor.cores[0]
                .memory
                .l1
                .read_line(idx, Seconds(1.0e-8), Hertz(4.2e9))
            && bits512_to_u64(&bits) != 0
        {
            interesting_l1.insert(idx);
        }
    }

    let mut l1_entries = Vec::with_capacity(interesting_l1.len());
    for idx in interesting_l1 {
        if let Ok((bits, _)) =
            engine.processor.cores[0]
                .memory
                .l1
                .read_line(idx, Seconds(1.0e-8), Hertz(4.2e9))
        {
            let val = bits512_to_u64(&bits);
            l1_entries.push(format!("{{\"line\":{},\"hex\":\"0x{:08X}\"}}", idx, val));
        }
    }

    let sampled = downsample_single_trace(&report.cycle_trace, 320);
    let trace_json: Vec<String> = sampled
        .iter()
        .map(|row| {
            let c = &row.core_temperatures_k;
            format!(
                "{{\"cycle\":{},\"elapsed_time_ps\":{:.3},\"pc\":{},\"stalled\":{},\"instr\":\"{}\",\"power_w\":{:.4},\"vdd_v\":{:.4},\"freq_ghz\":{:.4},\"dvfs\":{},\"core_temp_k\":{:.3},\"vcache_temp_k\":{:.3},\"coolant_temp_k\":{:.3},\"core_temps_k\":[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}]}}",
                row.current_cycle,
                row.elapsed_time_ps,
                row.current_pc,
                row.is_stalled,
                escape_json_string(&row.active_instruction),
                row.current_power_watts,
                row.vdd_effective_volts,
                row.active_freq_ghz,
                row.dvfs_throttled,
                row.core_temperature_k,
                row.vcache_temperature_k,
                row.coolant_temperature_k,
                c[0],
                c[1],
                c[2],
                c[3],
                c[4],
                c[5],
                c[6],
                c[7],
            )
        })
        .collect();

    let regs_hex: Vec<String> = final_regs
        .iter()
        .map(|v| format!("\"0x{:016X}\"", v))
        .collect();
    let csv = export_trace_csv(&report);

    Ok(format!(
        "{{\"ok\":true,\"mode\":\"single\",\"program_name\":\"{}\",\"total_cycles\":{},\"total_elapsed_time_ns\":{:.4},\"total_energy_joules\":{:.6e},\"average_power_watts\":{:.4},\"peak_power_watts\":{:.4},\"peak_temperature_k\":{:.4},\"peak_vcache_temp_k\":{:.4},\"min_vdd_supply_volts\":{:.4},\"min_freq_ghz\":{:.4},\"dvfs_throttle_events\":{},\"executed_instructions\":{},\"final_registers_hex\":[{}],\"final_l1_lines\":[{}],\"cycle_trace\":[{}],\"csv_trace\":\"{}\"}}",
        escape_json_string(&report.program_name),
        report.total_executed_cycles,
        report.total_elapsed_time_ns,
        report.total_energy_joules,
        report.average_power_watts,
        report.peak_power_watts,
        report.peak_temperature_k,
        report.peak_vcache_temp_k,
        report.min_vdd_supply_volts,
        report.min_freq_ghz,
        report.dvfs_throttle_events,
        report.executed_instructions_count,
        regs_hex.join(","),
        l1_entries.join(","),
        trace_json.join(","),
        escape_json_string(&csv),
    ))
}

/// Pure-Rust 8-core cluster execution returning structured JSON (shared by WASM ABI and native tests).
pub fn execute_cluster_json(
    payload: &str,
    ambient_k: f64,
    thermal_stress_w: f64,
    enable_migration: bool,
    run_ab_compare: bool,
) -> Result<String, String> {
    let raw_tasks: Vec<&str> = payload
        .split(CLUSTER_TASK_DELIMITER)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    if raw_tasks.is_empty() || raw_tasks.len() > 8 {
        return Err(format!(
            "Provide 1..=8 `.thermo` workloads (received {}).",
            raw_tasks.len()
        ));
    }

    let mut specs = Vec::with_capacity(raw_tasks.len());
    for (idx, src) in raw_tasks.iter().enumerate() {
        let asm = parse_thermo_assembly(src)
            .map_err(|e| format!("Task {} assembly error: {}", idx, e))?;
        let name = if asm.program.name.trim().is_empty() {
            format!("Task_{}", idx)
        } else {
            asm.program.name.clone()
        };
        specs.push(ClusterTaskSpec {
            name,
            program: asm,
            initial_core: Some(idx),
        });
    }

    let policy = if enable_migration {
        MigrationPolicy::default_thermal_aware()
    } else {
        MigrationPolicy::StaticPinned
    };

    let config = ClusterConfig {
        policy,
        ambient_temp_k: ambient_k.clamp(250.0, 350.0),
        thermal_stress_watts_per_active_core: thermal_stress_w.clamp(0.0, 220.0),
        ..ClusterConfig::default()
    };

    if run_ab_compare {
        let cmp = MultiCoreScheduler::compare_static_vs_thermal_aware(&specs, config)
            .map_err(|e| format!("Cluster simulation error: {}", e))?;
        let primary = if enable_migration {
            &cmp.thermal_aware
        } else {
            &cmp.static_pinned
        };
        Ok(serialize_cluster_json(primary, Some(&cmp)))
    } else {
        let mut sched = MultiCoreScheduler::new(config);
        let report = sched
            .run_cluster(&specs)
            .map_err(|e| format!("Cluster simulation error: {}", e))?;
        Ok(serialize_cluster_json(&report, None))
    }
}

fn serialize_cluster_json(
    report: &ClusterExecutionReport,
    cmp: Option<&ClusterComparisonReport>,
) -> String {
    let tasks_json: Vec<String> = report
        .tasks
        .iter()
        .map(|t| {
            let regs_hex: Vec<String> = t
                .final_registers_u64
                .iter()
                .map(|v| format!("\"0x{:016X}\"", v))
                .collect();
            let l1_json: Vec<String> = t
                .final_l1_lines_u64
                .iter()
                .filter(|(_, val)| **val != 0)
                .take(48)
                .map(|(line, val)| format!("{{\"line\":{},\"hex\":\"0x{:08X}\"}}", line, val))
                .collect();
            format!(
                "{{\"task_id\":{},\"name\":\"{}\",\"initial_core\":{},\"final_core\":{},\"retired_instructions\":{},\"completed_cycle\":{},\"migrations\":{},\"final_registers_hex\":[{}],\"final_l1_lines\":[{}]}}",
                t.task_id,
                escape_json_string(&t.task_name),
                t.initial_core,
                t.final_core,
                t.retired_instructions,
                t.completed_cycle,
                t.migrations_count,
                regs_hex.join(","),
                l1_json.join(",")
            )
        })
        .collect();

    let migrations_json: Vec<String> = report
        .migrations
        .iter()
        .take(200)
        .map(|m| {
            format!(
                "{{\"cycle\":{},\"task_id\":{},\"task_name\":\"{}\",\"from_core\":{},\"to_core\":{},\"source_temp_k\":{:.3},\"dest_temp_k\":{:.3},\"transfer_penalty_cycles\":{}}}",
                m.cycle,
                m.task_id,
                escape_json_string(&m.task_name),
                m.from_core,
                m.to_core,
                m.source_temp_k,
                m.dest_temp_k,
                m.transfer_penalty_cycles
            )
        })
        .collect();

    let sampled = downsample_cluster_trace(&report.cycle_trace, 320);
    let trace_json: Vec<String> = sampled
        .iter()
        .map(|row| {
            let c = &row.core_temperatures_k;
            let f = &row.core_freqs_ghz;
            let assigns: Vec<String> = row
                .core_assignments
                .iter()
                .map(|slot| match slot {
                    Some(tid) => tid.to_string(),
                    None => "null".to_string(),
                })
                .collect();
            format!(
                "{{\"cycle\":{},\"elapsed_time_ps\":{:.3},\"active_task_count\":{},\"core_assignments\":[{}],\"core_temps_k\":[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}],\"core_freqs_ghz\":[{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}],\"vcache_temp_k\":{:.3},\"coolant_temp_k\":{:.3},\"peak_temp_k\":{:.3},\"power_w\":{:.4},\"vdd_v\":{:.4},\"dvfs_mask\":{},\"migrations\":{}}}",
                row.cycle,
                row.elapsed_time_ps,
                row.active_task_count,
                assigns.join(","),
                c[0],
                c[1],
                c[2],
                c[3],
                c[4],
                c[5],
                c[6],
                c[7],
                f[0],
                f[1],
                f[2],
                f[3],
                f[4],
                f[5],
                f[6],
                f[7],
                row.vcache_temperature_k,
                row.coolant_temperature_k,
                row.peak_die_temp_k,
                row.package_power_watts,
                row.vdd_effective_volts,
                row.dvfs_throttled_cores_mask,
                row.migrations_cumulative,
            )
        })
        .collect();

    let cmp_json = match cmp {
        Some(c) => format!(
            "{{\"peak_temp_reduction_k\":{:.4},\"dvfs_throttle_reduction\":{},\"bit_exact_architectural_parity\":{},\"static_peak_temp_k\":{:.4},\"thermal_peak_temp_k\":{:.4},\"static_cycles\":{},\"thermal_cycles\":{},\"static_min_freq_ghz\":{:.4},\"thermal_min_freq_ghz\":{:.4},\"static_dvfs_events\":{},\"thermal_dvfs_events\":{},\"thermal_migrations\":{},\"thermal_mesi_invalidations\":{}}}",
            c.peak_temp_reduction_k,
            c.dvfs_throttle_reduction,
            c.bit_exact_architectural_parity,
            c.static_pinned.peak_temperature_k,
            c.thermal_aware.peak_temperature_k,
            c.static_pinned.total_cycles,
            c.thermal_aware.total_cycles,
            c.static_pinned.min_freq_ghz,
            c.thermal_aware.min_freq_ghz,
            c.static_pinned.total_dvfs_throttle_events,
            c.thermal_aware.total_dvfs_throttle_events,
            c.thermal_aware.total_migrations,
            c.thermal_aware.mesi_invalidations_broadcast,
        ),
        None => "null".to_string(),
    };

    let csv = export_cluster_trace_csv(report);

    format!(
        "{{\"ok\":true,\"mode\":\"cluster\",\"policy\":\"{}\",\"total_cycles\":{},\"total_elapsed_time_ns\":{:.4},\"total_energy_joules\":{:.6e},\"average_power_watts\":{:.4},\"peak_power_watts\":{:.4},\"peak_temperature_k\":{:.4},\"peak_vcache_temp_k\":{:.4},\"min_vdd_supply_volts\":{:.4},\"min_freq_ghz\":{:.4},\"total_migrations\":{},\"total_migration_stall_cycles\":{},\"total_dvfs_throttle_events\":{},\"mesi_invalidations_broadcast\":{},\"tasks\":[{}],\"migrations\":[{}],\"comparison\":{},\"cycle_trace\":[{}],\"csv_trace\":\"{}\"}}",
        escape_json_string(&report.policy_label),
        report.total_cycles,
        report.total_elapsed_time_ns,
        report.total_energy_joules,
        report.average_power_watts,
        report.peak_power_watts,
        report.peak_temperature_k,
        report.peak_vcache_temp_k,
        report.min_vdd_supply_volts,
        report.min_freq_ghz,
        report.total_migrations,
        report.total_migration_stall_cycles,
        report.total_dvfs_throttle_events,
        report.mesi_invalidations_broadcast,
        tasks_json.join(","),
        migrations_json.join(","),
        cmp_json,
        trace_json.join(","),
        escape_json_string(&csv),
    )
}

fn downsample_single_trace(
    trace: &[CycleExecutionTelemetry],
    max_points: usize,
) -> Vec<&CycleExecutionTelemetry> {
    if trace.len() <= max_points {
        return trace.iter().collect();
    }
    let step = (trace.len() as f64) / ((max_points - 1) as f64);
    let mut out = Vec::with_capacity(max_points);
    for i in 0..(max_points - 1) {
        let idx = ((i as f64) * step).floor() as usize;
        if let Some(row) = trace.get(idx) {
            out.push(row);
        }
    }
    if let Some(last) = trace.last() {
        out.push(last);
    }
    out
}

fn downsample_cluster_trace(
    trace: &[ClusterCycleTelemetry],
    max_points: usize,
) -> Vec<&ClusterCycleTelemetry> {
    if trace.len() <= max_points {
        return trace.iter().collect();
    }
    let step = (trace.len() as f64) / ((max_points - 1) as f64);
    let mut out = Vec::with_capacity(max_points);
    for i in 0..(max_points - 1) {
        let idx = ((i as f64) * step).floor() as usize;
        if let Some(row) = trace.get(idx) {
            out.push(row);
        }
    }
    if let Some(last) = trace.last() {
        out.push(last);
    }
    out
}

/// Run the `v3.4.0` Probing & Real Lab Trace Verification Lab (`.npy`/`.trs` binary ingestion +
/// 1st/2nd-order TVLA/SNR/NICV/CPA + Static Glitch-Extended Probing Verifier + Multi-Cycle DOM-Keccak Core).
#[unsafe(no_mangle)]
pub extern "C" fn run_probe_trace_lab_json(
    fixture_code: u32,
    num_traces: usize,
    probe_preset: u32,
    probe_order: u8,
) -> i32 {
    let kind = LabFixtureKind::from_code(fixture_code);
    let (raw_bytes, labels, pts, true_key, fname) =
        generate_lab_trace_fixture(kind, num_traces.clamp(100, 2000), 48, 0x3400);
    store_binary(raw_bytes.clone());

    let ds = match auto_parse_traces(&raw_bytes, fname, Some(&labels), Some(&pts)) {
        Ok(d) => d,
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            return 1;
        }
    };
    let trace_rep =
        match analyze_trace_dataset(&ds, fname, Some(CpaModel::AesSboxHw), 0, Some(true_key)) {
            Ok(r) => r,
            Err(e) => {
                store_result(format!(
                    "{{\"ok\":false,\"error\":\"{}\"}}",
                    escape_json_string(&e)
                ));
                return 1;
            }
        };
    let trace_json = trace_audit_to_json(&trace_rep);
    let trace_sarif = trace_audit_to_sarif(&trace_rep);
    let trace_html = trace_audit_to_html(&trace_rep);

    let (probe_fname, probe_src) = sample_5nm_liberty_netlist(probe_preset);
    let probe_rep = match verify_verilog_probing_security(probe_src, probe_order.clamp(1, 2)) {
        Ok(r) => r,
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            return 1;
        }
    };
    let probe_json = probing_report_to_json(&probe_rep);
    let probe_sarif = probing_report_to_sarif(&probe_rep, probe_fname);

    // Live FIPS 202 Multi-Cycle 2-Share DOM-Keccak-f[1600] Core verification parity
    let ref_empty = sha3_256(b"");
    let dom_empty = sha3_256_dom_masked(b"", 0x3400_0001);
    let ref_abc = sha3_256(b"abc");
    let dom_abc = sha3_256_dom_masked(b"abc", 0x3400_0002);
    let core_exact = ref_empty == dom_empty && ref_abc == dom_abc;
    let to_hex = |b: &[u8; 32]| -> String {
        let mut s = String::with_capacity(64);
        for byte in b {
            use std::fmt::Write as _;
            let _ = write!(s, "{byte:02x}");
        }
        s
    };

    let json = format!(
        "{{\"ok\":true,\"mode\":\"probe_lab\",\"fixture_label\":\"{}\",\"fixture_file\":\"{}\",\"fixture_bytes\":{},\"trace\":{},\"trace_sarif\":\"{}\",\"trace_html\":\"{}\",\"probe_file\":\"{}\",\"probe_verilog\":\"{}\",\"probe\":{},\"probe_sarif\":\"{}\",\"keccak_core\":{{\"module\":\"keccak_dom_core\",\"lane_w\":64,\"rounds\":24,\"cycles_per_perm\":48,\"prng_mask_bits_per_round\":1600,\"sha3_empty_hex\":\"{}\",\"sha3_abc_hex\":\"{}\",\"bit_exact\":{},\"sat_id\":\"SAT-27\"}}}}",
        escape_json_string(kind.label()),
        escape_json_string(fname),
        raw_bytes.len(),
        trace_json,
        escape_json_string(&trace_sarif),
        escape_json_string(&trace_html),
        escape_json_string(probe_fname),
        escape_json_string(probe_src),
        probe_json,
        escape_json_string(&probe_sarif),
        to_hex(&dom_empty),
        to_hex(&dom_abc),
        core_exact
    );
    store_result(json);
    0
}

/// Parse & audit an arbitrary user-uploaded real `.npy`, `.trs`, or `.csv` binary trace file in WASM.
///
/// # Safety
/// `bytes_ptr`/`name_ptr` must point to readable linear memory regions of lengths `bytes_len`/`name_len`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_custom_trace_upload_json(
    bytes_ptr: *const u8,
    bytes_len: usize,
    name_ptr: *const u8,
    name_len: usize,
    cpa_mode: u32,
) -> i32 {
    let raw = if bytes_ptr.is_null() || bytes_len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(bytes_ptr, bytes_len) }
    };
    let name_bytes = if name_ptr.is_null() || name_len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(name_ptr, name_len) }
    };
    let fname = std::str::from_utf8(name_bytes).unwrap_or("uploaded_trace.csv");
    let cpa = match cpa_mode {
        0 => Some(CpaModel::AesSboxHw),
        1 => Some(CpaModel::XorHw),
        _ => None,
    };

    let ds = match auto_parse_traces(raw, fname, None, None) {
        Ok(d) => d,
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            return 1;
        }
    };
    let rep = match analyze_trace_dataset(&ds, fname, cpa, 0, None) {
        Ok(r) => r,
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            return 1;
        }
    };
    let json = format!(
        "{{\"ok\":true,\"trace\":{},\"trace_sarif\":\"{}\",\"trace_html\":\"{}\"}}",
        trace_audit_to_json(&rep),
        escape_json_string(&trace_audit_to_sarif(&rep)),
        escape_json_string(&trace_audit_to_html(&rep))
    );
    store_result(json);
    0
}

/// Run static glitch-extended probing verification on a user-pasted Verilog netlist in WASM.
///
/// # Safety
/// `src_ptr` must point to `src_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_custom_probe_verify_json(
    src_ptr: *const u8,
    src_len: usize,
    order: u8,
) -> i32 {
    let raw = if src_ptr.is_null() || src_len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(src_ptr, src_len) }
    };
    let Ok(src) = std::str::from_utf8(raw) else {
        store_result("{\"ok\":false,\"error\":\"Verilog input is not valid UTF-8\"}".to_string());
        return 1;
    };
    match verify_verilog_probing_security(src, order.clamp(1, 2)) {
        Ok(rep) => {
            let sarif = probing_report_to_sarif(&rep, "custom_netlist.v");
            let json = format!(
                "{{\"ok\":true,\"probe\":{},\"probe_sarif\":\"{}\"}}",
                probing_report_to_json(&rep),
                escape_json_string(&sarif)
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run static glitch-extended (+ optional 2-cycle register-transition) robust probing verification
/// on a user-pasted hierarchical or multi-PDK Verilog netlist in WASM (`v4.0.0`).
///
/// # Safety
/// `src_ptr` must point to `src_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_custom_probe_verify_v2_json(
    src_ptr: *const u8,
    src_len: usize,
    order: u8,
    check_transitions: u8,
) -> i32 {
    let raw = if src_ptr.is_null() || src_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller allocated `src_ptr` via `wasm_alloc(src_len)`.
        unsafe { std::slice::from_raw_parts(src_ptr, src_len) }
    };
    let Ok(src) = std::str::from_utf8(raw) else {
        store_result("{\"ok\":false,\"error\":\"Verilog input is not valid UTF-8\"}".to_string());
        return 1;
    };
    let opts = thermo_formal::formal::probe_verifier::ProbingOptions {
        order: order.clamp(1, 2),
        check_transitions: check_transitions != 0,
        top_module: None,
    };
    match thermo_formal::formal::probe_verifier::verify_verilog_probing_security_with_options(
        src, &opts,
    ) {
        Ok(rep) => {
            let sarif = probing_report_to_sarif(&rep, "custom_netlist.v");
            let json = format!(
                "{{\"ok\":true,\"probe\":{},\"probe_sarif\":\"{}\"}}",
                probing_report_to_json(&rep),
                escape_json_string(&sarif)
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run Post-Synthesis Optimizer-Sabotage Audit (`thermo synthesis-audit`, `v4.2.0`) on a built-in
/// preset (`0` = Real Yosys+ABC 5nm `retime -M 1` sabotage, `1` = Hardened keep-hierarchy PASS,
/// `2` = Sky130 HD ABC re-factoring sabotage), returning RTL, Post-Synth Verilog, SARIF, `.patch`,
/// and multi-vendor Tcl constraints strictly inside WASM linear memory.
#[unsafe(no_mangle)]
pub extern "C" fn run_synthesis_audit_preset_json(
    preset: u32,
    check_transitions: u8,
    vendor_code: u8,
) -> i32 {
    let (label, rtl, synth) =
        thermo_formal::formal::synth_audit::sample_synthesis_audit_pair(preset);
    let vendor = match vendor_code {
        1 => thermo_formal::formal::synth_audit::SynthVendor::Yosys,
        2 => thermo_formal::formal::synth_audit::SynthVendor::Vivado,
        3 => thermo_formal::formal::synth_audit::SynthVendor::Quartus,
        4 => thermo_formal::formal::synth_audit::SynthVendor::All,
        _ => thermo_formal::formal::synth_audit::SynthVendor::YosysVivado,
    };
    let opts = thermo_formal::formal::synth_audit::SynthesisAuditOptions {
        order: 1,
        check_transitions: check_transitions != 0,
        vendor,
        generate_fix_keep: true,
        top_module: None,
    };
    match thermo_formal::formal::synth_audit::run_synthesis_sabotage_audit(rtl, synth, &opts) {
        Ok(rep) => {
            let sarif = thermo_formal::formal::synth_audit::synthesis_audit_to_sarif(
                &rep,
                "rtl_input.v",
                "post_synth.v",
            );
            let json = format!(
                "{{\"ok\":true,\"preset_label\":\"{}\",\"rtl_verilog\":\"{}\",\"synth_verilog\":\"{}\",\"audit\":{},\"sarif\":\"{}\"}}",
                escape_json_string(label),
                escape_json_string(rtl),
                escape_json_string(synth),
                thermo_formal::formal::synth_audit::synthesis_audit_to_json(&rep),
                escape_json_string(&sarif),
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run Post-Synthesis Optimizer-Sabotage Audit (`thermo synthesis-audit`, `v4.2.0`) on arbitrary
/// user-pasted RTL + Post-Synthesis Verilog strictly inside WASM linear memory.
///
/// # Safety
/// `rtl_ptr`/`synth_ptr` must point to readable UTF-8 slices of lengths `rtl_len`/`synth_len`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_synthesis_audit_json(
    rtl_ptr: *const u8,
    rtl_len: usize,
    synth_ptr: *const u8,
    synth_len: usize,
    check_transitions: u8,
    vendor_code: u8,
) -> i32 {
    let rtl_bytes = if rtl_ptr.is_null() || rtl_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller allocated `rtl_ptr` via `wasm_alloc(rtl_len)`.
        unsafe { std::slice::from_raw_parts(rtl_ptr, rtl_len) }
    };
    let synth_bytes = if synth_ptr.is_null() || synth_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller allocated `synth_ptr` via `wasm_alloc(synth_len)`.
        unsafe { std::slice::from_raw_parts(synth_ptr, synth_len) }
    };
    let (Ok(rtl), Ok(synth)) = (
        std::str::from_utf8(rtl_bytes),
        std::str::from_utf8(synth_bytes),
    ) else {
        store_result(
            "{\"ok\":false,\"error\":\"RTL or Post-Synth input is not valid UTF-8\"}".to_string(),
        );
        return 1;
    };
    let vendor = match vendor_code {
        1 => thermo_formal::formal::synth_audit::SynthVendor::Yosys,
        2 => thermo_formal::formal::synth_audit::SynthVendor::Vivado,
        3 => thermo_formal::formal::synth_audit::SynthVendor::Quartus,
        4 => thermo_formal::formal::synth_audit::SynthVendor::All,
        _ => thermo_formal::formal::synth_audit::SynthVendor::YosysVivado,
    };
    let opts = thermo_formal::formal::synth_audit::SynthesisAuditOptions {
        order: 1,
        check_transitions: check_transitions != 0,
        vendor,
        generate_fix_keep: true,
        top_module: None,
    };
    match thermo_formal::formal::synth_audit::run_synthesis_sabotage_audit(rtl, synth, &opts) {
        Ok(rep) => {
            let sarif = thermo_formal::formal::synth_audit::synthesis_audit_to_sarif(
                &rep,
                "custom_rtl.v",
                "custom_post_synth.v",
            );
            let json = format!(
                "{{\"ok\":true,\"audit\":{},\"sarif\":\"{}\"}}",
                thermo_formal::formal::synth_audit::synthesis_audit_to_json(&rep),
                escape_json_string(&sarif),
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run verified multi-PDK automatic glitch-barrier + optional 2-cycle transition repair
/// (`thermo probe-fix --transitions --trans-mode split|remask`) strictly inside WASM memory,
/// returning repaired Verilog + Yosys SAT equivalence miter + unified `.patch` diff (`v4.1.0`).
///
/// `trans_mode`: `0` = `split` (domain-isolated DFFs, exact ports), `1` = `remask` (fresh PRNG).
///
/// # Safety
/// `src_ptr` must point to `src_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_probe_fix_v2_json(
    src_ptr: *const u8,
    src_len: usize,
    fix_transitions: u8,
    trans_mode: u8,
) -> i32 {
    let raw = if src_ptr.is_null() || src_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller allocated `src_ptr` via `wasm_alloc(src_len)`.
        unsafe { std::slice::from_raw_parts(src_ptr, src_len) }
    };
    let Ok(src) = std::str::from_utf8(raw) else {
        store_result("{\"ok\":false,\"error\":\"Verilog input is not valid UTF-8\"}".to_string());
        return 1;
    };
    let opts = thermo_formal::formal::probe_fixer::ProbeFixOptions {
        fix_transitions: fix_transitions != 0,
        trans_mode: if trans_mode == 1 {
            thermo_formal::formal::probe_fixer::TransitionFixMode::Remask
        } else {
            thermo_formal::formal::probe_fixer::TransitionFixMode::Split
        },
    };
    match thermo_formal::formal::probe_fixer::auto_fix_verilog_with_options(src, &opts) {
        Ok(rep) => {
            let json = format!(
                "{{\"ok\":true,\"fix\":{}}}",
                thermo_formal::formal::probe_fixer::probe_fix_report_to_json(&rep)
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run verified multi-PDK automatic glitch-barrier insertion (`thermo probe-fix`) strictly inside
/// WASM linear memory, returning repaired Verilog + Yosys SAT equivalence miter + TVD=0 certificate.
///
/// # Safety
/// `src_ptr` must point to `src_len` readable UTF-8 bytes in linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_probe_fix_json(src_ptr: *const u8, src_len: usize) -> i32 {
    let raw = if src_ptr.is_null() || src_len == 0 {
        &[][..]
    } else {
        // SAFETY: Caller allocated `src_ptr` via `wasm_alloc(src_len)`.
        unsafe { std::slice::from_raw_parts(src_ptr, src_len) }
    };
    let Ok(src) = std::str::from_utf8(raw) else {
        store_result("{\"ok\":false,\"error\":\"Verilog input is not valid UTF-8\"}".to_string());
        return 1;
    };
    match thermo_formal::formal::probe_fixer::auto_fix_verilog_glitch_barriers(src) {
        Ok(rep) => {
            let json = format!(
                "{{\"ok\":true,\"fix\":{}}}",
                thermo_formal::formal::probe_fixer::probe_fix_report_to_json(&rep)
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

/// Run the live Public Open-Source Silicon Leakage Benchmark (`v3.6.0+`) across 8 masked/unmasked
/// open-source cores (Upstream OpenTitan GF(2^4), Ascon-128a, Keccak-f[1600])
/// combining static `d=1` glitch-extended probing + 5nm glitch VCD TVLA.
#[unsafe(no_mangle)]
pub extern "C" fn run_silicon_benchmark_json(traces_per_core: usize) -> i32 {
    let rep = thermo_formal::formal::silicon_benchmark::run_open_source_silicon_benchmark(
        traces_per_core,
    );
    store_result(thermo_formal::formal::silicon_benchmark::benchmark_report_to_json(&rep));
    0
}

/// Generate a 1-click Client-Ready Hardware Security Audit Pack (`v3.7.0`) strictly inside WASM
/// memory (zero uploads — used directly inside `thermo_vault` Hybrid-PQ E2EE rooms!).
///
/// `meta_ptr`/`meta_len`: UTF-8 `key=value` lines (`client_name`, `engagement_id`, `room_id`,
///   `sas`, `rtl_filename`, `trace_filename`, `probe_order`).
/// `rtl_ptr`/`rtl_len`: optional UTF-8 Verilog/Liberty netlist bytes (`len == 0` to omit).
/// `trace_ptr`/`trace_len`: optional `.npy`/`.trs`/`.csv` oscilloscope trace bytes (`len == 0` to omit).
///
/// # Safety
/// Every non-null pointer with non-zero length must refer to a valid readable buffer of that
/// exact length allocated inside WASM linear memory (e.g. via `wasm_alloc`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run_client_audit_pack_json(
    meta_ptr: *const u8,
    meta_len: usize,
    rtl_ptr: *const u8,
    rtl_len: usize,
    trace_ptr: *const u8,
    trace_len: usize,
) -> i32 {
    let meta_str = if meta_ptr.is_null() || meta_len == 0 {
        ""
    } else {
        // SAFETY: Caller allocated `meta_ptr` with `wasm_alloc(meta_len)`.
        let slice = unsafe { std::slice::from_raw_parts(meta_ptr, meta_len) };
        std::str::from_utf8(slice).unwrap_or("")
    };

    let mut inp = thermo_formal::formal::audit_pack::ClientAuditPackInput::default();
    for line in meta_str.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let val = v.trim();
            if val.is_empty() {
                continue;
            }
            match k.trim() {
                "client_name" => inp.client_name = val.to_string(),
                "engagement_id" => inp.engagement_id = val.to_string(),
                "auditor" => inp.auditor = val.to_string(),
                "room_id" => inp.room_id = Some(val.to_string()),
                "sas" => inp.safety_number_sas = Some(val.to_string()),
                "rtl_filename" => inp.rtl_filename = Some(val.to_string()),
                "trace_filename" => inp.trace_filename = Some(val.to_string()),
                "probe_order" => inp.probe_order = val.parse().unwrap_or(1).clamp(1, 2),
                _ => {}
            }
        }
    }

    let rtl_owned: Option<String> = if !rtl_ptr.is_null() && rtl_len > 0 {
        // SAFETY: Caller allocated `rtl_ptr` with `wasm_alloc(rtl_len)`.
        let slice = unsafe { std::slice::from_raw_parts(rtl_ptr, rtl_len) };
        match std::str::from_utf8(slice) {
            Ok(s) => Some(s.to_string()),
            Err(_) => {
                store_result(
                    "{\"ok\":false,\"error\":\"Invalid UTF-8 in Verilog RTL input\"}".to_string(),
                );
                return 1;
            }
        }
    } else {
        None
    };

    let trace_slice: Option<&[u8]> = if !trace_ptr.is_null() && trace_len > 0 {
        // SAFETY: Caller allocated `trace_ptr` with `wasm_alloc(trace_len)`.
        Some(unsafe { std::slice::from_raw_parts(trace_ptr, trace_len) })
    } else {
        None
    };

    inp.rtl_source = rtl_owned.as_deref();
    inp.trace_bytes = trace_slice;

    match thermo_formal::formal::audit_pack::generate_client_audit_pack(&inp) {
        Ok(out) => {
            let json = format!(
                "{{\"ok\":true,\"mode\":\"audit_pack\",\"tool_version\":\"{}\",\"client_name\":\"{}\",\"engagement_id\":\"{}\",\"overall_pass\":{},\"findings_count\":{},\"summary\":\"{}\",\"hmac_sha256_seal\":\"{}\",\"executive_dossier_html\":\"{}\",\"findings_sarif\":\"{}\",\"attestation_json\":\"{}\",\"remediation_md\":\"{}\"}}",
                escape_json_string(&out.tool_version),
                escape_json_string(&out.client_name),
                escape_json_string(&out.engagement_id),
                out.overall_pass,
                out.findings.len(),
                escape_json_string(&out.summary_line),
                escape_json_string(&out.hmac_sha256_seal),
                escape_json_string(&out.executive_dossier_html),
                escape_json_string(&out.findings_sarif),
                escape_json_string(&out.attestation_json),
                escape_json_string(&out.remediation_md),
            );
            store_result(json);
            0
        }
        Err(e) => {
            store_result(format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json_string(&e)
            ));
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wasm_single_core_abi_sha256_exact() {
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/sha256_full_abc.thermo"),
        )
        .unwrap();

        let bytes = src.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_thermo_program_json(ptr, bytes.len(), 300.15, 0.0);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("0xBA7816BF"));
        assert!(json.contains("0xF20015AD"));
    }

    #[test]
    fn test_wasm_cluster_abi_ab_comparison() {
        let chacha = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/chacha20_quarter_round.thermo"),
        )
        .unwrap();
        let sha_r0 = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/sha256_compression_round.thermo"),
        )
        .unwrap();

        let payload = format!("{}{}{}", chacha, CLUSTER_TASK_DELIMITER, sha_r0);
        let bytes = payload.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_cluster_json(ptr, bytes.len(), 300.15, 150.0, 1, 1);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"cluster\""));
        assert!(json.contains("\"bit_exact_architectural_parity\":true"));
    }

    #[test]
    fn test_wasm_abi_reports_parse_error_cleanly() {
        let bad = "INVALID_OPCODE r0, r1";
        let bytes = bad.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_thermo_program_json(ptr, bytes.len(), 300.15, 0.0);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 1);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":false"));
        assert!(json.contains("Assembly error"));
    }

    #[test]
    fn test_wasm_mesi_soc_abi_producer_consumer() {
        let prod = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/mesi_producer_core0.thermo"),
        )
        .unwrap();
        let cons = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/mesi_consumer_core1.thermo"),
        )
        .unwrap();
        let payload = format!("{}{}{}", prod, CLUSTER_TASK_DELIMITER, cons);
        let bytes = payload.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_mesi_soc_json(ptr, bytes.len());
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"mesi_soc\""));
        assert!(json.contains("\"swmr_violations\":0"));
        assert!(json.contains("0xFD3EF201"));
    }

    #[test]
    fn test_wasm_sidechannel_cpa_abi_three_way() {
        let key_hex = "2b7e151628aed2a6abf7158809cf4f3c";
        let bytes = key_hex.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_sidechannel_cpa_json(ptr, bytes.len(), 800, 0.04, 0, 0);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"sidechannel\""));
        assert!(json.contains("\"bytes_recovered\":16"));
    }

    #[test]
    fn test_wasm_compile_and_run_th_abi_chacha20() {
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/lang/chacha20_quarter_round.th"),
        )
        .unwrap();
        let bytes = src.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = compile_and_run_th_json(ptr, bytes.len(), 1);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"compiler\""));
        assert!(json.contains("\"bit_exact_parity\":true"));
        assert!(json.contains("0xEA2A92F4"));
        assert!(json.contains("0xCB1CF8CE"));
        assert!(json.contains("0x4581472E"));
        assert!(json.contains("0x5881C4BB"));
    }

    #[test]
    fn test_wasm_physical_layout_abi_thermo_core() {
        let slug = "thermo_core";
        let bytes = slug.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_physical_layout_json(ptr, bytes.len(), 300.15, 0.65, 1);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"layout\""));
        assert!(json.contains("\"both_legal_zero_overlaps\":true"));
        assert!(json.contains("\"drc_short_count\":0"));
        assert!(json.contains("\"drc_clean\":true"));
        assert!(json.contains("\"lvs_clean\":true"));
        assert!(json.contains("\"tapeout_signoff_pass\":true"));
        assert!(json.contains("\"hold_pass\":true"));
        assert!(json.contains("VERSION 5.8 ;"));

        // Verify raw binary GDSII v6.0 bytes stored in LAST_BINARY
        let gds_slice = unsafe { std::slice::from_raw_parts(wasm_binary_ptr(), wasm_binary_len()) };
        assert!(gds_slice.len() > 2000);
        assert_eq!(&gds_slice[0..6], &[0x00, 0x06, 0x00, 0x02, 0x02, 0x58]);
        assert!(verify_gdsii_stream(gds_slice).is_ok());

        // Also verify 130nm SkyWater multi-node ABI
        let st130 = run_soc_multinode_json(2, 0, 30.0, 1);
        assert_eq!(st130, 0);
        let json130 = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json130.contains("\"pdk\":\"130nm\""));
        assert!(json130.contains("\"node_comparison\":["));
    }

    #[test]
    fn test_wasm_spectre_v1_abi_three_way() {
        let secret = "THERMO_SECRET_5NM!";
        let bytes = secret.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_spectre_v1_json(ptr, bytes.len(), 6, 0, 0);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"spectre\""));
        assert!(json.contains("\"recovered_string\":\"THERMO_SECRET_5NM!\""));
        assert!(json.contains("\"bytes_leaked\":0"));
    }

    #[test]
    fn test_wasm_fault_dfa_abi_three_way() {
        let key_hex = "2b7e151628aed2a6abf7158809cf4f3c";
        let bytes = key_hex.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_fault_dfa_json(ptr, bytes.len(), 155.0, 0);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"dfa\""));
        assert!(json.contains("\"bytes_recovered\":16"));
        assert!(json.contains("\"bytes_recovered\":0"));
    }

    #[test]
    fn test_wasm_ml_kem_pqc_abi() {
        let msg = "THERMO_FIPS203_MLKEM512!";
        let bytes = msg.as_bytes();
        let ptr = wasm_alloc(bytes.len());
        // SAFETY: `ptr` was allocated with `wasm_alloc(bytes.len())`.
        let status = unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let code = run_ml_kem_pqc_json(ptr, bytes.len(), 128);
            wasm_free(ptr, bytes.len());
            code
        };
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"pqc\""));
        assert!(json.contains("\"bit_exact\":true"));
        assert!(json.contains("\"bytes_matched\":32"));
        assert!(json.contains("\"timing_variance_eliminated\":true"));
    }

    #[test]
    fn test_wasm_systolic_ai_abi() {
        let status = run_systolic_ai_json(0, 8, 32, 256);
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"systolic\""));
        assert!(json.contains("\"gemm_bit_exact\":true"));
        assert!(json.contains("\"attention_bit_exact\":true"));
        assert!(json.contains("\"wavefront_frames\":["));
    }

    #[test]
    fn test_wasm_soc_tapeout_abi() {
        let status = run_soc_tapeout_json(0, 30.0, 1);
        assert_eq!(status, 0);

        // SAFETY: `wasm_result_ptr` / `wasm_result_len` point to `LAST_RESULT` valid bytes.
        let json = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json.contains("\"ok\":true"));
        assert!(json.contains("\"mode\":\"soc_tapeout\""));
        assert!(json.contains("\"signoff_all_pass\":true"));
        assert!(json.contains("\"spice_netlist\":"));
        assert!(json.contains("VERSION 5.8 ;"));

        // Verify authentic multi-macro Binary GDSII v6.0 stored in LAST_BINARY
        let gds_slice = unsafe { std::slice::from_raw_parts(wasm_binary_ptr(), wasm_binary_len()) };
        assert!(gds_slice.len() > 1000);
        assert_eq!(&gds_slice[0..6], &[0x00, 0x06, 0x00, 0x02, 0x02, 0x58]);
        assert!(verify_gdsii_stream(gds_slice).is_ok());

        // Also verify 130nm SkyWater multi-node ABI
        let st130 = run_soc_multinode_json(2, 0, 30.0, 1);
        assert_eq!(st130, 0);
        let json130 = unsafe {
            let slice = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(slice).unwrap().to_string()
        };
        assert!(json130.contains("\"pdk\":\"130nm\""));
        assert!(json130.contains("\"node_comparison\":["));
    }

    #[test]
    fn test_wasm_noc_dom_and_hls_abis() {
        assert_eq!(run_noc_mesh_json(0, 10), 0);
        let j_noc = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_noc.contains("\"mode\":\"noc\""));
        assert!(j_noc.contains("\"deadlock_eliminated\":true"));

        assert_eq!(run_dom_masking_json(3000), 0);
        let j_dom = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_dom.contains("\"mode\":\"dom\""));
        assert!(j_dom.contains("\"glitch_leak_eliminated\":true"));

        let th = "program \"T\"; seed l1[0] = 0x11111111; seed l1[1] = 0x01020304; let a = l1[0] + l1[1]; l1[4] = rotl32(a, 7);";
        let ptr = wasm_alloc(th.len());
        let st = unsafe {
            std::ptr::copy_nonoverlapping(th.as_ptr(), ptr, th.len());
            let code = run_hls_compile_json(ptr, th.len());
            wasm_free(ptr, th.len());
            code
        };
        assert_eq!(st, 0);
        let j_hls = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_hls.contains("\"mode\":\"hls\""));
        assert!(j_hls.contains("\"bit_exact_parity\":true"));
    }

    #[test]
    fn test_wasm_llm_inference_abi() {
        assert_eq!(run_llm_inference_json(1, 0, 1, 4096, 8, 0), 0);
        let j_llm = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_llm.contains("\"mode\":\"llm_inference\""));
        assert!(j_llm.contains("\"w4a8_exact\":true"));
        assert!(j_llm.contains("\"moe_top2_exact\":true"));
        assert!(j_llm.contains("\"ring_exact\":true"));
    }

    #[test]
    fn test_wasm_shuttle_spice_and_custom_vcd_tvla_abis() {
        assert_eq!(run_shuttle_spice_json(400), 0);
        let j = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j.contains("\"mode\":\"shuttle\""));
        assert!(j.contains("\"tt_um_thermo_sec_ai\""));
        assert!(j.contains("\"load_mono\":true"));
        assert!(j.contains("\"fips_pass\":true"));
        assert!(j.contains("\"fips_pass\":false"));

        let (vcd, _) = synthesize_delay_glitch_vcd_sample(false, 40, 7);
        let ptr = wasm_alloc(vcd.len());
        let st = unsafe {
            std::ptr::copy_nonoverlapping(vcd.as_ptr(), ptr, vcd.len());
            let code = run_vcd_tvla_custom_json(ptr, vcd.len(), 1000, 16);
            wasm_free(ptr, vcd.len());
            code
        };
        assert_eq!(st, 0);
        let j2 = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j2.contains("\"ok\":true"));
        assert!(j2.contains("\"Custom Pasted VCD\""));
    }

    #[test]
    fn test_wasm_sec_audit_sdk_abi() {
        assert_eq!(run_sec_audit_sdk_json(2, 2, 600, 128), 0);
        let j = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j.contains("\"mode\":\"sec_audit\""));
        assert!(j.contains("\"overall_pass\":true"));
        assert!(j.contains("\"sarif_text\":"));
        assert!(j.contains("\"html_text\":"));
        assert!(j.contains("THERMO-CERT-PASS"));

        assert_eq!(run_sec_audit_sdk_json(1, 2, 600, 128), 0);
        let j_d1 = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_d1.contains("\"overall_pass\":false"));
        assert!(j_d1.contains("THERMO-TVLA-2"));
    }

    #[test]
    fn test_wasm_ternary_zvs_abi() {
        assert_eq!(run_ternary_zvs_json(38.0, 50.0, 16, 0.0, 2000, 0), 0);
        let j = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j.contains("\"mode\":\"ternary_zvs\""));
        assert!(j.contains("\"mac_exact_pass\":true"));
        assert!(j.contains("\"adbal_const_weight_verified\":true"));
        assert!(j.contains("\"fips_tvla_pass\":true"));
        assert!(j.contains("\"fips_tvla_pass\":false"));
    }

    #[test]
    fn test_wasm_pqc_hash_foundry_abi() {
        let msg = "abc";
        let ptr = wasm_alloc(msg.len());
        let st = unsafe {
            std::ptr::copy_nonoverlapping(msg.as_ptr(), ptr, msg.len());
            let code = run_pqc_hash_foundry_json(ptr, msg.len(), 0, 24, 13, 29, 47);
            wasm_free(ptr, msg.len());
            code
        };
        assert_eq!(st, 0);
        let j = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j.contains("\"mode\":\"hash_foundry\""));
        assert!(j.contains("\"nist_fips202_pass\":true"));
        assert!(j.contains("\"dom_keccak_bit_exact\":true"));
        assert!(j.contains("\"bit_exact\":true"));
        assert!(j.contains("3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"));
    }

    #[test]
    fn test_wasm_probe_trace_lab_and_custom_uploads() {
        // Default fixture: Unprotected AES .npy + DOM 5nm netlist (d=1)
        assert_eq!(run_probe_trace_lab_json(0, 400, 1, 1), 0);
        let j = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j.contains("\"mode\":\"probe_lab\""));
        assert!(j.contains("\"format\":\"npy\""));
        assert!(j.contains("\"probing_secure\":true"));
        assert!(j.contains("\"bit_exact\":true"));
        assert!(j.contains("\"sat_id\":\"SAT-27\""));

        // Verify custom Verilog probing upload catches naive unreg glitch leak
        let (_, naive_v) = sample_5nm_liberty_netlist(0);
        let ptr = wasm_alloc(naive_v.len());
        let st = unsafe {
            std::ptr::copy_nonoverlapping(naive_v.as_ptr(), ptr, naive_v.len());
            let code = run_custom_probe_verify_json(ptr, naive_v.len(), 1);
            wasm_free(ptr, naive_v.len());
            code
        };
        assert_eq!(st, 0);
        let j_probe = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_probe.contains("\"probing_secure\":false"));
        assert!(j_probe.contains("THERMO-PROBE-D1"));

        // Verify binary .trs upload through run_custom_trace_upload_json
        let (trs_bytes, _, _, _, fname) =
            generate_lab_trace_fixture(LabFixtureKind::HardenedDom2Trs, 300, 32, 0x99);
        let bp = wasm_alloc(trs_bytes.len());
        let np = wasm_alloc(fname.len());
        let st_up = unsafe {
            std::ptr::copy_nonoverlapping(trs_bytes.as_ptr(), bp, trs_bytes.len());
            std::ptr::copy_nonoverlapping(fname.as_ptr(), np, fname.len());
            let code = run_custom_trace_upload_json(bp, trs_bytes.len(), np, fname.len(), 0);
            wasm_free(bp, trs_bytes.len());
            wasm_free(np, fname.len());
            code
        };
        assert_eq!(st_up, 0);
        let j_up = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_up.contains("\"format\":\"trs\""));
        assert!(j_up.contains("\"overall_pass\":true"));

        // Verify v3.9.0 Public Open-Source Silicon Leakage Benchmark ABI (12 cores incl. 8-bit OpenTitan + KMAC + Sky130 + IHP)
        assert_eq!(run_silicon_benchmark_json(400), 0);
        let j_bench = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_bench.contains("\"mode\":\"silicon_benchmark\""));
        assert!(j_bench.contains("\"total_cores\":12"));
        assert!(j_bench.contains("\"vulnerable_caught\":6"));
        assert!(j_bench.contains("\"hardened_verified\":6"));
        assert!(j_bench.contains("opentitan_aes_sbox_8bit_dom"));
        assert!(j_bench.contains("caliptra_kmac_keccak_dom"));
        assert!(j_bench.contains("sky130-hd"));
        assert!(j_bench.contains("ihp-sg13g2"));
        assert!(j_bench.contains("\"all_expectations_met\":true"));

        // Verify v3.7.0 Client Audit Pack WASM ABI (used directly in thermo_vault E2EE rooms)
        let meta = "client_name=Acme Hardware\nengagement_id=DIAG-VAULT-1\nroom_id=tv-e2ee9999\nsas=amber · cedar · quartz\nrtl_filename=acme_unreg.v\nprobe_order=1\n";
        let specs = thermo_formal::formal::silicon_benchmark::open_source_benchmark_specs();
        let leak_v = &specs[0].verilog_netlist;
        let mp = wasm_alloc(meta.len());
        let rp = wasm_alloc(leak_v.len());
        let rc_ap = unsafe {
            std::ptr::copy_nonoverlapping(meta.as_ptr(), mp, meta.len());
            std::ptr::copy_nonoverlapping(leak_v.as_ptr(), rp, leak_v.len());
            let code =
                run_client_audit_pack_json(mp, meta.len(), rp, leak_v.len(), std::ptr::null(), 0);
            wasm_free(mp, meta.len());
            wasm_free(rp, leak_v.len());
            code
        };
        assert_eq!(rc_ap, 0);
        let j_ap = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_ap.contains("\"mode\":\"audit_pack\""));
        assert!(j_ap.contains("\"overall_pass\":false"));
        assert!(j_ap.contains("Acme Hardware"));
        assert!(j_ap.contains("THERMO-PROBE-D1"));
        assert!(j_ap.contains("executive_dossier_html"));

        // Verify v4.0.0 2-Cycle Transition Probing + Multi-PDK Auto-Barrier Fix WASM ABIs
        let (_, leak_tr) = sample_5nm_liberty_netlist(4);
        let tp = wasm_alloc(leak_tr.len());
        let (st_g, st_t) = unsafe {
            std::ptr::copy_nonoverlapping(leak_tr.as_ptr(), tp, leak_tr.len());
            let cg = run_custom_probe_verify_v2_json(tp, leak_tr.len(), 1, 0);
            let ct = run_custom_probe_verify_v2_json(tp, leak_tr.len(), 1, 1);
            wasm_free(tp, leak_tr.len());
            (cg, ct)
        };
        assert_eq!(st_g, 0);
        assert_eq!(st_t, 0);
        let j_tr = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_tr.contains("\"probing_secure\":false"));
        assert!(j_tr.contains("\"transition_secure\":false"));
        assert!(j_tr.contains("THERMO-PROBE-TRANSITION"));

        let (_, sky_v) = sample_5nm_liberty_netlist(7);
        let sp = wasm_alloc(sky_v.len());
        let st_fix = unsafe {
            std::ptr::copy_nonoverlapping(sky_v.as_ptr(), sp, sky_v.len());
            let cf = run_probe_fix_json(sp, sky_v.len());
            wasm_free(sp, sky_v.len());
            cf
        };
        assert_eq!(st_fix, 0);
        let j_fix = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_fix.contains("\"ok\":true"));
        assert!(j_fix.contains("\"certified_secure\":true"));
        assert!(j_fix.contains("\"after_max_tvd\":0.0000"));
        assert!(j_fix.contains("sky130_fd_sc_hd__dfrtp_1"));
        assert!(j_fix.contains("\"unified_diff\":"));

        // Verify v4.1.0 SystemVerilog `generate for` preset (#8) + transition auto-repair (`split` & `remask`)
        let (_, sv_dom) = sample_5nm_liberty_netlist(8);
        let svp = wasm_alloc(sv_dom.len());
        let st_sv = unsafe {
            std::ptr::copy_nonoverlapping(sv_dom.as_ptr(), svp, sv_dom.len());
            let c = run_custom_probe_verify_v2_json(svp, sv_dom.len(), 1, 1);
            wasm_free(svp, sv_dom.len());
            c
        };
        assert_eq!(st_sv, 0);
        let j_sv = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_sv.contains("\"probing_secure\":true"));
        assert!(j_sv.contains("\"transition_secure\":true"));

        let trp = wasm_alloc(leak_tr.len());
        let st_trfix = unsafe {
            std::ptr::copy_nonoverlapping(leak_tr.as_ptr(), trp, leak_tr.len());
            let c = run_probe_fix_v2_json(trp, leak_tr.len(), 1, 0);
            wasm_free(trp, leak_tr.len());
            c
        };
        assert_eq!(st_trfix, 0);
        let j_trfix = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_trfix.contains("\"certified_secure\":true"));
        assert!(j_trfix.contains("\"transition_mode\":\"split\""));
        assert!(j_trfix.contains("r_shared__dom0"));
        assert!(j_trfix.contains("@@ -"));

        // Verify v4.2.0 Post-Synthesis Optimizer-Sabotage Auditor WASM ABIs (preset + custom)
        assert_eq!(run_synthesis_audit_preset_json(0, 0, 0), 0);
        let j_sab = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_sab.contains("\"sabotage_detected\":true"));
        assert!(j_sab.contains("DFF_BARRIER_REMOVED"));
        assert!(j_sab.contains("MASK_OPT_RECOMB"));
        assert!(j_sab.contains("thermo_keep_dff"));
        assert!(j_sab.contains("THERMO-SYNTH-DFF-RETIME"));

        let (_, rtl_p, synth_p) =
            thermo_formal::formal::synth_audit::sample_synthesis_audit_pair(1);
        let rp2 = wasm_alloc(rtl_p.len());
        let sp2 = wasm_alloc(synth_p.len());
        let st_ok = unsafe {
            std::ptr::copy_nonoverlapping(rtl_p.as_ptr(), rp2, rtl_p.len());
            std::ptr::copy_nonoverlapping(synth_p.as_ptr(), sp2, synth_p.len());
            let c = run_synthesis_audit_json(rp2, rtl_p.len(), sp2, synth_p.len(), 0, 0);
            wasm_free(rp2, rtl_p.len());
            wasm_free(sp2, synth_p.len());
            c
        };
        assert_eq!(st_ok, 0);
        let j_ok = unsafe {
            let s = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(j_ok.contains("\"audit_pass\":true"));
        assert!(j_ok.contains("\"sabotage_detected\":false"));
    }
}
