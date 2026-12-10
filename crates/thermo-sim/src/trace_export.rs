//! Cycle-by-Cycle Execution Trace Exporters (`trace_export`)
//!
//! Exports real `ExecutionReport::cycle_trace` telemetry from `ClockCycleEngine` into:
//! - RFC 4180 CSV (`export_trace_csv`)
//! - Chrome Trace Event JSON / Perfetto (`export_trace_chrome_json`)
//! - IEEE 1364 VCD waveform format (`export_trace_vcd`)

use crate::engine::clock_stepper::ExecutionReport;
use crate::engine::multi_core_scheduler::ClusterExecutionReport;
use crate::json_util::escape_json_string;

/// Quote a CSV field per RFC 4180 when it contains commas, quotes, or newlines.
fn escape_csv_field(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Export cycle-by-cycle power, voltage droop, 2x4 CCD + 3D V-Cache temperatures, DVFS frequency,
/// and pipeline state as RFC 4180 CSV.
pub fn export_trace_csv(report: &ExecutionReport) -> String {
    let mut out = String::with_capacity(report.cycle_trace.len() * 260 + 260);
    out.push_str(
        "cycle,elapsed_time_ps,pc,state,active_instruction,cycle_energy_j,total_energy_j,power_w,vdd_v,oxide_field_v_cm,landauer_margin_j,core_temp_k,coolant_temp_k,freq_ghz,dvfs_throttled,vcache_temp_k,core0_k,core1_k,core2_k,core3_k,core4_k,core5_k,core6_k,core7_k\n",
    );

    for row in &report.cycle_trace {
        let state = if row.is_stalled { "STALL" } else { "EXEC" };
        let c = &row.core_temperatures_k;
        out.push_str(&format!(
            "{},{:.3},{},{},{},{:.12e},{:.12e},{:.6},{:.6},{:.6e},{:.12e},{:.6},{:.6},{:.4},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
            row.current_cycle,
            row.elapsed_time_ps,
            row.current_pc,
            state,
            escape_csv_field(&row.active_instruction),
            row.cycle_energy_joules,
            row.total_energy_joules,
            row.current_power_watts,
            row.vdd_effective_volts,
            row.oxide_field_v_per_cm,
            row.landauer_margin_joules,
            row.core_temperature_k,
            row.coolant_temperature_k,
            row.active_freq_ghz,
            u8::from(row.dvfs_throttled),
            row.vcache_temperature_k,
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7],
        ));
    }

    out
}

/// Export cycle-by-cycle execution and hardware telemetry as Chrome Trace Event JSON
/// (compatible with `chrome://tracing` and Perfetto UI).
pub fn export_trace_chrome_json(report: &ExecutionReport) -> String {
    let mut events: Vec<String> = Vec::with_capacity(report.cycle_trace.len() * 5 + 4);

    // Process & thread metadata
    events.push(format!(
        "    {{\"name\": \"process_name\", \"ph\": \"M\", \"pid\": 1, \"tid\": 0, \"args\": {{\"name\": \"{}\"}}}}",
        escape_json_string(&report.program_name)
    ));
    events.push(
        "    {\"name\": \"thread_name\", \"ph\": \"M\", \"pid\": 1, \"tid\": 1, \"args\": {\"name\": \"Core0 Pipeline\"}}"
            .to_string(),
    );

    let default_cycle_ps = if report.total_executed_cycles > 0 {
        (report.total_elapsed_time_ns * 1000.0) / (report.total_executed_cycles as f64)
    } else {
        238.095
    };

    let mut prev_time_ps = 0.0f64;
    for row in &report.cycle_trace {
        let dur_ps = (row.elapsed_time_ps - prev_time_ps).max(default_cycle_ps * 0.1);
        let start_us = prev_time_ps * 1.0e-6;
        let dur_us = dur_ps * 1.0e-6;
        let end_us = row.elapsed_time_ps * 1.0e-6;
        prev_time_ps = row.elapsed_time_ps;

        let cat = if row.is_stalled { "stall" } else { "exec" };
        let c = &row.core_temperatures_k;
        events.push(format!(
            "    {{\"name\": \"{}\", \"cat\": \"{}\", \"ph\": \"X\", \"ts\": {:.9}, \"dur\": {:.9}, \"pid\": 1, \"tid\": 1, \"args\": {{\"cycle\": {}, \"pc\": {}, \"stalled\": {}, \"cycle_energy_j\": {:.12e}, \"vdd_v\": {:.6}, \"power_w\": {:.6}, \"freq_ghz\": {:.4}, \"dvfs_throttled\": {}, \"core_temp_k\": {:.6}, \"vcache_temp_k\": {:.6}, \"core_temps_k\": [{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}]}}}}",
            escape_json_string(&row.active_instruction),
            cat,
            start_us,
            dur_us,
            row.current_cycle,
            row.current_pc,
            row.is_stalled,
            row.cycle_energy_joules,
            row.vdd_effective_volts,
            row.current_power_watts,
            row.active_freq_ghz,
            row.dvfs_throttled,
            row.core_temperature_k,
            row.vcache_temperature_k,
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7]
        ));

        // Counter events for continuous telemetry plotting
        events.push(format!(
            "    {{\"name\": \"Power_W\", \"ph\": \"C\", \"ts\": {:.9}, \"pid\": 1, \"args\": {{\"watts\": {:.6}}}}}",
            end_us, row.current_power_watts
        ));
        events.push(format!(
            "    {{\"name\": \"Vdd_V\", \"ph\": \"C\", \"ts\": {:.9}, \"pid\": 1, \"args\": {{\"volts\": {:.6}}}}}",
            end_us, row.vdd_effective_volts
        ));
        events.push(format!(
            "    {{\"name\": \"Temperature_K\", \"ph\": \"C\", \"ts\": {:.9}, \"pid\": 1, \"args\": {{\"core_k\": {:.6}, \"vcache_k\": {:.6}, \"coolant_k\": {:.6}}}}}",
            end_us, row.core_temperature_k, row.vcache_temperature_k, row.coolant_temperature_k
        ));
        events.push(format!(
            "    {{\"name\": \"Freq_GHz\", \"ph\": \"C\", \"ts\": {:.9}, \"pid\": 1, \"args\": {{\"ghz\": {:.4}}}}}",
            end_us, row.active_freq_ghz
        ));
    }

    format!(
        "{{\n  \"displayTimeUnit\": \"ns\",\n  \"metadata\": {{\n    \"program_name\": \"{}\",\n    \"total_executed_cycles\": {},\n    \"total_elapsed_time_ns\": {:.6},\n    \"total_energy_joules\": {:.12e},\n    \"peak_power_watts\": {:.6},\n    \"min_vdd_supply_volts\": {:.6},\n    \"peak_temperature_k\": {:.6},\n    \"peak_vcache_temp_k\": {:.6},\n    \"min_freq_ghz\": {:.4},\n    \"dvfs_throttle_events\": {}\n  }},\n  \"traceEvents\": [\n{}\n  ]\n}}\n",
        escape_json_string(&report.program_name),
        report.total_executed_cycles,
        report.total_elapsed_time_ns,
        report.total_energy_joules,
        report.peak_power_watts,
        report.min_vdd_supply_volts,
        report.peak_temperature_k,
        report.peak_vcache_temp_k,
        report.min_freq_ghz,
        report.dvfs_throttle_events,
        events.join(",\n")
    )
}

/// Export cycle-by-cycle signals as IEEE 1364 Value Change Dump (VCD) for waveform viewers (e.g. GTKWave).
pub fn export_trace_vcd(report: &ExecutionReport) -> String {
    let mut out = String::with_capacity(report.cycle_trace.len() * 96 + 320);
    out.push_str("$version thermo_sim trace_export $end\n");
    out.push_str("$timescale 1ps $end\n");
    out.push_str("$scope module thermo_sim_core0 $end\n");
    out.push_str("$var wire 1 ! clk $end\n");
    out.push_str("$var wire 1 \" stall $end\n");
    out.push_str("$var wire 16 # pc $end\n");
    out.push_str("$var real 64 $ power_w $end\n");
    out.push_str("$var real 64 % vdd_v $end\n");
    out.push_str("$var real 64 & core_temp_k $end\n");
    out.push_str("$upscope $end\n");
    out.push_str("$enddefinitions $end\n");
    out.push_str("#0\n0!\n0\"\nb0000000000000000 #\nr0.0 $\nr1.1 %\nr300.15 &\n");

    for row in &report.cycle_trace {
        let ts_ps = row.elapsed_time_ps.round() as u64;
        let clk_bit = (row.current_cycle & 1) as u8;
        let stall_bit = u8::from(row.is_stalled);
        let pc_16 = row.current_pc as u16;
        out.push_str(&format!(
            "#{}\n{}!\n{}\"\nb{:016b} #\nr{:.6} $\nr{:.6} %\nr{:.6} &\n",
            ts_ps,
            clk_bit,
            stall_bit,
            pc_16,
            row.current_power_watts,
            row.vdd_effective_volts,
            row.core_temperature_k
        ));
    }

    out
}

/// Export multi-core 8-core CCD cluster telemetry as RFC 4180 CSV.
///
/// The first 24 columns are schema-compatible with `export_trace_csv` so `trace_viewer.html`
/// renders both single-core and multi-core traces seamlessly; the trailing columns append
/// per-core active task labels (`core0_task`..`core7_task`) and cumulative `migrations`.
pub fn export_cluster_trace_csv(report: &ClusterExecutionReport) -> String {
    let mut out = String::with_capacity(report.cycle_trace.len() * 320 + 320);
    out.push_str(
        "cycle,elapsed_time_ps,pc,state,active_instruction,cycle_energy_j,total_energy_j,power_w,vdd_v,oxide_field_v_cm,landauer_margin_j,core_temp_k,coolant_temp_k,freq_ghz,dvfs_throttled,vcache_temp_k,core0_k,core1_k,core2_k,core3_k,core4_k,core5_k,core6_k,core7_k,core0_task,core1_task,core2_task,core3_task,core4_task,core5_task,core6_task,core7_task,migrations\n",
    );

    let mut running_energy = 0.0_f64;
    let mut prev_ps = 0.0_f64;

    for row in &report.cycle_trace {
        let dt_s = ((row.elapsed_time_ps - prev_ps).max(238.095)) * 1.0e-12;
        prev_ps = row.elapsed_time_ps;
        let cycle_e = row.package_power_watts * dt_s;
        running_energy += cycle_e;

        let dvfs_any = u8::from(row.dvfs_throttled_cores_mask != 0);
        let min_f = row
            .core_freqs_ghz
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let c = &row.core_temperatures_k;
        let task_label = |slot: Option<usize>| -> String {
            match slot {
                Some(tid) => report
                    .tasks
                    .get(tid)
                    .map(|t| format!("T{}:{}", tid, t.task_name))
                    .unwrap_or_else(|| format!("T{}", tid)),
                None => "IDLE".to_string(),
            }
        };

        let state = if row.active_task_count > 0 {
            "ACTIVE"
        } else {
            "DONE"
        };
        let label = format!("{}({} tasks)", report.policy_label, row.active_task_count);

        out.push_str(&format!(
            "{},{:.3},0,{},{},{:.12e},{:.12e},{:.6},{:.6},0.000000e0,0.000000000000e0,{:.6},{:.6},{:.4},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{},{},{},{},{},{}\n",
            row.cycle,
            row.elapsed_time_ps,
            state,
            escape_csv_field(&label),
            cycle_e,
            running_energy,
            row.package_power_watts,
            row.vdd_effective_volts,
            row.peak_die_temp_k,
            row.coolant_temperature_k,
            min_f,
            dvfs_any,
            row.vcache_temperature_k,
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7],
            escape_csv_field(&task_label(row.core_assignments[0])),
            escape_csv_field(&task_label(row.core_assignments[1])),
            escape_csv_field(&task_label(row.core_assignments[2])),
            escape_csv_field(&task_label(row.core_assignments[3])),
            escape_csv_field(&task_label(row.core_assignments[4])),
            escape_csv_field(&task_label(row.core_assignments[5])),
            escape_csv_field(&task_label(row.core_assignments[6])),
            escape_csv_field(&task_label(row.core_assignments[7])),
            row.migrations_cumulative,
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::clock_stepper::ClockCycleEngine;
    use crate::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
    use crate::json_util::{extract_json_number, extract_json_string};

    fn sample_report() -> ExecutionReport {
        let mut engine = ClockCycleEngine::new();
        let prog = ThermoProgram::new(
            "Trace \"Demo\" Program",
            vec![
                ThermoInstruction::new(ThermoOpcode::LoadL1 {
                    dest_reg: 0,
                    cache_line_idx: 0,
                }),
                ThermoInstruction::new(ThermoOpcode::VecXor {
                    dest_reg: 1,
                    src1_reg: 0,
                    src2_reg: 0,
                }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );
        engine.run_program(&prog).unwrap()
    }

    #[test]
    fn test_export_trace_csv_structure_and_values() {
        let report = sample_report();
        let csv = export_trace_csv(&report);
        let lines: Vec<&str> = csv.lines().collect();

        assert_eq!(
            lines[0],
            "cycle,elapsed_time_ps,pc,state,active_instruction,cycle_energy_j,total_energy_j,power_w,vdd_v,oxide_field_v_cm,landauer_margin_j,core_temp_k,coolant_temp_k,freq_ghz,dvfs_throttled,vcache_temp_k,core0_k,core1_k,core2_k,core3_k,core4_k,core5_k,core6_k,core7_k"
        );
        assert_eq!(lines.len(), report.cycle_trace.len() + 1);

        // Verify first and last row cycle numbers and column count (accounting for quoted commas)
        let first_cols: Vec<&str> = lines[1].split(',').collect();
        assert_eq!(first_cols[0], "1");
        assert!(lines[1].contains("EXEC") || lines[1].contains("STALL"));

        let last_line = lines.last().unwrap();
        let last_cycle: u64 = last_line.split(',').next().unwrap().parse().unwrap();
        assert_eq!(last_cycle, report.total_executed_cycles);
    }

    #[test]
    fn test_export_trace_chrome_json_metadata_and_events() {
        let report = sample_report();
        let json = export_trace_chrome_json(&report);

        assert_eq!(
            extract_json_string(&json, "program_name").as_deref(),
            Some("Trace \"Demo\" Program")
        );
        assert_eq!(
            extract_json_number(&json, "total_executed_cycles"),
            Some(report.total_executed_cycles as f64)
        );
        assert!(json.contains("\"traceEvents\""));
        assert!(json.contains("\"name\": \"Power_W\""));
        assert!(json.contains("\"name\": \"Vdd_V\""));
        assert!(json.contains("\"name\": \"Temperature_K\""));
        assert!(json.contains("\"name\": \"Freq_GHz\""));

        // Every cycle emits 1 duration event + 4 counter events, plus 2 metadata events
        let ph_count = json.matches("\"ph\":").count();
        assert_eq!(ph_count, report.cycle_trace.len() * 5 + 2);
    }

    #[test]
    fn test_export_trace_vcd_format() {
        let report = sample_report();
        let vcd = export_trace_vcd(&report);

        assert!(vcd.contains("$timescale 1ps $end"));
        assert!(vcd.contains("$enddefinitions $end"));
        assert!(vcd.contains("#0\n"));
        // Verify final timestamp marker is present
        let last_ts = report.cycle_trace.last().unwrap().elapsed_time_ps.round() as u64;
        assert!(vcd.contains(&format!("#{}\n", last_ts)));
    }
}
