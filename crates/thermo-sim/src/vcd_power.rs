//! IEEE 1364 VCD Toggle-Activity Parser & 5nm Liberty Dynamic Power / Thermal Coupling (`vcd_power`)
//!
//! Closes the RTL-to-physics loop with zero external dependencies:
//! 1. Parses real IEEE 1364 Value Change Dump (`.vcd`) files emitted by `iverilog`/`vvp`
//!    (both RTL-level and Yosys-synthesized 5nm gate-level netlists).
//! 2. Counts exact per-cycle bit-level transitions (`0->1` and `1->0` Hamming distance) across
//!    every unique VCD net identifier (deduplicating aliases cleanly).
//! 3. Extracts real 5nm standard-cell pin capacitance from `thermo_cmos5.lib` and computes
//!    switching energy `E_dyn = sum(0.5 * C_eff * V_dd^2 * toggles)` and instantaneous power.
//! 4. Couples the real VCD switching power profile into `CoolingSystemModel::step_2d_ccd_thermal_mesh`
//!    and `PowerDeliveryNetwork::evaluate_dynamic_droop`, exporting traces directly viewable in
//!    `artifacts/dag/trace_viewer.html`.

use crate::json_util::escape_json_string;
use crate::physics::cooling::CoolingSystemModel;
use crate::physics::pdn::PowerDeliveryNetwork;
use crate::types::units::{Hertz, Kelvin, Seconds, Volts, Watts};
use std::collections::HashMap;

/// Analysis mode distinguishing RTL-level behavioral VCDs from post-synthesis gate-level netlist VCDs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VcdNetlistKind {
    /// Behavioral RTL VCD (`thermo_core.v`): each RTL signal represents ~4 fanout gate-equivalents
    RtlBehavioral,
    /// Post-synthesis 5nm standard-cell gate netlist VCD (`thermo_cmos5_sim.v`): 1:1 cell-pin nets
    GateLevel5nm,
}

/// Configuration for VCD toggle-activity power & thermal coupling
#[derive(Debug, Clone)]
pub struct VcdPowerConfig {
    pub clock_freq_ghz: f64,
    pub vdd_volts: f64,
    pub ambient_temp_k: f64,
    /// Effective capacitance per toggling bit-net in Femtofarads (fF)
    pub cap_per_bit_ff: f64,
    pub netlist_kind: VcdNetlistKind,
}

impl VcdPowerConfig {
    /// Construct a config calibrated from a Liberty `.lib` text (or 5nm FinFET defaults)
    pub fn from_liberty(
        liberty_text: Option<&str>,
        netlist_kind: VcdNetlistKind,
        clock_freq_ghz: f64,
        vdd_volts: f64,
    ) -> Self {
        let avg_pin_cap_ff = liberty_text
            .and_then(parse_liberty_mean_pin_cap_ff)
            .unwrap_or(0.80);
        // Gate-level net: average fanout (~2.2 pins) + local M1/M2 wire cap (~0.8 fF)
        // RTL behavioral signal: macro-level bus/register bit (~4.0x fanout + wire load)
        let cap_per_bit_ff = match netlist_kind {
            VcdNetlistKind::GateLevel5nm => avg_pin_cap_ff * 2.2 + 0.80,
            VcdNetlistKind::RtlBehavioral => avg_pin_cap_ff * 6.0 + 3.20,
        };
        Self {
            clock_freq_ghz,
            vdd_volts,
            ambient_temp_k: 300.15,
            cap_per_bit_ff,
            netlist_kind,
        }
    }
}

/// Parse mean input pin capacitance (in fF) directly from a Liberty `.lib` file
pub fn parse_liberty_mean_pin_cap_ff(liberty_text: &str) -> Option<f64> {
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    for line in liberty_text.lines() {
        if let Some(pos) = line.find("capacitance") {
            let rest = &line[pos + "capacitance".len()..];
            if let Some(colon) = rest.find(':') {
                let val_part = rest[colon + 1..].trim();
                let num_str: String = val_part
                    .chars()
                    .take_while(|c| {
                        c.is_ascii_digit()
                            || *c == '.'
                            || *c == 'e'
                            || *c == 'E'
                            || *c == '-'
                            || *c == '+'
                    })
                    .collect();
                if let Ok(v) = num_str.parse::<f64>()
                    && v.is_finite()
                    && v > 0.0
                    && v < 1000.0
                {
                    sum += v;
                    count += 1;
                }
            }
        }
    }
    if count > 0 {
        Some(sum / (count as f64))
    } else {
        None
    }
}

/// Per-cycle real switching activity and coupled thermal/PDN telemetry from a VCD file
#[derive(Debug, Clone)]
pub struct VcdCycleTelemetry {
    pub cycle: u64,
    pub vcd_timestamp: u64,
    pub elapsed_time_ps: f64,
    pub bit_toggles: u64,
    pub switching_energy_joules: f64,
    pub total_energy_joules: f64,
    pub dynamic_power_watts: f64,
    pub vdd_effective_volts: f64,
    pub core_temp_k: f64,
    pub vcache_temp_k: f64,
    pub coolant_temp_k: f64,
    pub core_temperatures_k: [f64; 8],
}

/// Full VCD Toggle-Activity Power & Thermal Report
#[derive(Debug, Clone)]
pub struct VcdPowerReport {
    pub source_label: String,
    pub netlist_kind: VcdNetlistKind,
    pub unique_nets: usize,
    pub total_tracked_bits: usize,
    pub total_cycles: u64,
    pub total_bit_toggles: u64,
    pub mean_toggles_per_cycle: f64,
    pub cap_per_bit_ff: f64,
    pub clock_freq_ghz: f64,
    pub vdd_volts: f64,
    pub total_dynamic_energy_joules: f64,
    pub avg_dynamic_power_watts: f64,
    pub peak_dynamic_power_watts: f64,
    pub min_vdd_volts: f64,
    pub peak_core_temp_k: f64,
    pub peak_vcache_temp_k: f64,
    pub cycles: Vec<VcdCycleTelemetry>,
}

impl VcdPowerReport {
    /// Export the VCD-coupled thermal & PDN telemetry as RFC 4180 CSV directly loadable
    /// in `artifacts/dag/trace_viewer.html`.
    pub fn to_trace_csv(&self) -> String {
        let mut out = String::with_capacity(self.cycles.len() * 240 + 260);
        out.push_str(
            "cycle,elapsed_time_ps,pc,state,active_instruction,cycle_energy_j,total_energy_j,power_w,vdd_v,oxide_field_v_cm,landauer_margin_j,core_temp_k,coolant_temp_k,freq_ghz,dvfs_throttled,vcache_temp_k,core0_k,core1_k,core2_k,core3_k,core4_k,core5_k,core6_k,core7_k\n",
        );
        let tox_cm = 1.2e-7_f64; // 1.2 nm SiO2/HfO2 effective oxide thickness
        for row in &self.cycles {
            let e_ox = row.vdd_effective_volts / tox_cm;
            let landauer_floor = (self.total_tracked_bits.max(1) as f64)
                * 1.380649e-23
                * row.core_temp_k
                * std::f64::consts::LN_2;
            let margin = (row.switching_energy_joules - landauer_floor).max(0.0);
            let label = format!("VCD_TOGGLES({})", row.bit_toggles);
            let c = &row.core_temperatures_k;
            out.push_str(&format!(
                "{},{:.3},0,EXEC,{},{:.12e},{:.12e},{:.6},{:.6},{:.6e},{:.12e},{:.6},{:.6},{:.4},0,{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
                row.cycle,
                row.elapsed_time_ps,
                label,
                row.switching_energy_joules,
                row.total_energy_joules,
                row.dynamic_power_watts,
                row.vdd_effective_volts,
                e_ox,
                margin,
                row.core_temp_k,
                row.coolant_temp_k,
                self.clock_freq_ghz,
                row.vcache_temp_k,
                c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]
            ));
        }
        out
    }

    /// Export summary metrics as RFC 8259 JSON
    pub fn to_summary_json(&self) -> String {
        let kind_str = match self.netlist_kind {
            VcdNetlistKind::RtlBehavioral => "rtl_behavioral",
            VcdNetlistKind::GateLevel5nm => "gate_level_5nm",
        };
        format!(
            "{{\n  \"source\": \"{}\",\n  \"netlist_kind\": \"{}\",\n  \"unique_nets\": {},\n  \"total_tracked_bits\": {},\n  \"total_cycles\": {},\n  \"total_bit_toggles\": {},\n  \"mean_toggles_per_cycle\": {:.4},\n  \"cap_per_bit_ff\": {:.4},\n  \"clock_freq_ghz\": {:.4},\n  \"vdd_volts\": {:.4},\n  \"total_dynamic_energy_pj\": {:.6},\n  \"avg_dynamic_power_mw\": {:.6},\n  \"peak_dynamic_power_mw\": {:.6},\n  \"min_vdd_volts\": {:.6},\n  \"peak_core_temp_k\": {:.6},\n  \"peak_vcache_temp_k\": {:.6}\n}}\n",
            escape_json_string(&self.source_label),
            kind_str,
            self.unique_nets,
            self.total_tracked_bits,
            self.total_cycles,
            self.total_bit_toggles,
            self.mean_toggles_per_cycle,
            self.cap_per_bit_ff,
            self.clock_freq_ghz,
            self.vdd_volts,
            self.total_dynamic_energy_joules * 1.0e12,
            self.avg_dynamic_power_watts * 1.0e3,
            self.peak_dynamic_power_watts * 1.0e3,
            self.min_vdd_volts,
            self.peak_core_temp_k,
            self.peak_vcache_temp_k
        )
    }
}

#[derive(Debug, Clone)]
struct VcdSignalState {
    width: usize,
    bits: Vec<u8>, // 0 = '0', 1 = '1', 2 = unknown ('x'/'z')
}

impl VcdSignalState {
    fn new(width: usize) -> Self {
        Self {
            width: width.max(1),
            bits: vec![2u8; width.max(1)],
        }
    }

    /// Update signal value and return the number of definite `0<->1` bit toggles
    fn update_from_str(&mut self, val_str: &str, count_toggles: bool) -> u64 {
        let mut next = vec![0u8; self.width];
        let bytes = val_str.as_bytes();
        // Per IEEE 1364-2001: left-extend with '0' if MSB is '0'/'1', else with MSB ('x'/'z')
        let fill = match bytes.first().copied().unwrap_or(b'0') {
            b'x' | b'X' | b'z' | b'Z' => 2u8,
            _ => 0u8,
        };
        for slot in &mut next {
            *slot = fill;
        }
        let len = bytes.len();
        for (i, &ch) in bytes.iter().enumerate() {
            let bit_idx = len - 1 - i;
            if bit_idx < self.width {
                next[bit_idx] = match ch {
                    b'0' => 0u8,
                    b'1' => 1u8,
                    _ => 2u8,
                };
            }
        }
        let mut toggles = 0u64;
        if count_toggles {
            for (old, new) in self.bits.iter().zip(next.iter()) {
                if (*old == 0 && *new == 1) || (*old == 1 && *new == 0) {
                    toggles += 1;
                }
            }
        }
        self.bits = next;
        toggles
    }
}

/// Parse an IEEE 1364 VCD waveform and compute real per-cycle switching activity,
/// dynamic power, PDN voltage droop, and 2x4 CCD + 3D V-Cache thermal response.
pub fn analyze_vcd_power(
    vcd_text: &str,
    source_label: &str,
    config: &VcdPowerConfig,
) -> Result<VcdPowerReport, String> {
    let mut signals: HashMap<String, VcdSignalState> = HashMap::new();
    let mut clk_id: Option<String> = None;

    // Pass 1: Parse header ($var ... $enddefinitions)
    let mut lines = vcd_text.lines().peekable();
    let mut in_defs = true;
    while let Some(raw) = lines.next() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("$var") {
            // Format: $var wire 64 ! signal_name [63:0] $end
            let toks: Vec<&str> = line.split_whitespace().collect();
            if toks.len() >= 5 {
                let width = toks[2].parse::<usize>().unwrap_or(1);
                let id_code = toks[3].to_string();
                let sig_name = toks[4];
                if clk_id.is_none()
                    && width == 1
                    && (sig_name == "clk" || sig_name.ends_with(".clk"))
                {
                    clk_id = Some(id_code.clone());
                }
                signals
                    .entry(id_code)
                    .or_insert_with(|| VcdSignalState::new(width));
            }
        } else if line.contains("$enddefinitions") {
            in_defs = false;
            break;
        }
    }

    if in_defs || signals.is_empty() {
        return Err("VCD file missing valid $var definitions or $enddefinitions".to_string());
    }

    let unique_nets = signals.len();
    let total_tracked_bits: usize = signals.values().map(|s| s.width).sum();

    // Pass 2: Stream value changes & accumulate bit toggles per clock cycle
    let mut current_ts: u64 = 0;
    let mut in_dumpvars = false;
    let mut cycle_buckets: Vec<(u64, u64)> = Vec::new(); // (timestamp, toggles)
    let mut current_bucket_toggles: u64 = 0;
    let mut seen_first_clk_edge = false;

    for raw in lines {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("$dumpvars") {
            in_dumpvars = true;
            continue;
        }
        if line.starts_with("$end") {
            in_dumpvars = false;
            continue;
        }
        if line.starts_with('$') {
            continue;
        }
        if let Some(ts_str) = line.strip_prefix('#') {
            if let Ok(ts) = ts_str.trim().parse::<u64>() {
                // If there is no `clk` signal, flush a bucket on every timestamp step > 0
                if clk_id.is_none() && ts > current_ts && current_ts > 0 {
                    cycle_buckets.push((current_ts, current_bucket_toggles));
                    current_bucket_toggles = 0;
                }
                current_ts = ts;
            }
            continue;
        }

        let count_toggles = !in_dumpvars && current_ts > 0;
        let first = line.as_bytes()[0];
        match first {
            b'0' | b'1' | b'x' | b'X' | b'z' | b'Z' => {
                let val_ch = &line[..1];
                let id = line[1..].trim();
                let is_clk = clk_id.as_deref() == Some(id);
                if let Some(sig) = signals.get_mut(id) {
                    let prev_clk_low = is_clk && sig.bits.first().copied() == Some(0);
                    let toggles = sig.update_from_str(val_ch, count_toggles);
                    if is_clk {
                        let now_clk_high = sig.bits.first().copied() == Some(1);
                        if count_toggles && prev_clk_low && now_clk_high {
                            if seen_first_clk_edge {
                                cycle_buckets.push((current_ts, current_bucket_toggles));
                            }
                            seen_first_clk_edge = true;
                            current_bucket_toggles = 0;
                        }
                    } else {
                        current_bucket_toggles += toggles;
                    }
                }
            }
            b'b' | b'B' => {
                let mut parts = line[1..].split_whitespace();
                if let (Some(bits_str), Some(id)) = (parts.next(), parts.next())
                    && let Some(sig) = signals.get_mut(id)
                {
                    current_bucket_toggles += sig.update_from_str(bits_str, count_toggles);
                }
            }
            b'r' | b'R' => {
                // Skip real-valued VCD signals
            }
            _ => {}
        }
    }

    // Flush final active cycle bucket if non-empty or if no buckets were flushed yet
    if current_bucket_toggles > 0 || cycle_buckets.is_empty() {
        cycle_buckets.push((current_ts, current_bucket_toggles));
    }

    // Pass 3: Convert bit toggles -> switching energy/power and couple into PDN + 2x4 CCD thermal mesh
    let f_hz = Hertz(config.clock_freq_ghz.max(0.1) * 1.0e9);
    let dt = Seconds(1.0 / f_hz.0);
    let cycle_ps = dt.0 * 1.0e12;
    let c_farads = config.cap_per_bit_ff * 1.0e-15;
    let e_per_toggle_j = 0.5 * c_farads * config.vdd_volts * config.vdd_volts;

    let mut cooling = CoolingSystemModel::new_aio_360();
    cooling.coolant_temp = Kelvin(config.ambient_temp_k);
    cooling.ihs_spreader_temp = Kelvin(config.ambient_temp_k);
    cooling.die_heatmap.vcache_temperature = Kelvin(config.ambient_temp_k);
    for t in &mut cooling.die_heatmap.core_temperatures {
        *t = Kelvin(config.ambient_temp_k);
    }
    let mut pdn = PowerDeliveryNetwork::new(Volts(config.vdd_volts));
    pdn.last_current_draw = 0.0;

    let mut total_energy_j = 0.0_f64;
    let mut total_toggles = 0u64;
    let mut peak_power_w = 0.0_f64;
    let mut min_vdd_v = config.vdd_volts;
    let mut peak_core_temp_k = config.ambient_temp_k;
    let mut peak_vcache_temp_k = config.ambient_temp_k;
    let mut cycles_out = Vec::with_capacity(cycle_buckets.len());

    for (idx, &(vcd_ts, toggles)) in cycle_buckets.iter().enumerate() {
        let cyc_num = (idx + 1) as u64;
        let e_j = (toggles as f64) * e_per_toggle_j;
        let p_w = e_j * f_hz.0;
        total_energy_j += e_j;
        total_toggles += toggles;
        peak_power_w = peak_power_w.max(p_w);

        let i_draw_a = p_w / config.vdd_volts.max(0.1);
        let vdd_eff = match pdn.evaluate_voltage_droop(i_draw_a, dt) {
            Ok(v) => v,
            Err(crate::types::errors::ThermoSimError::VoltageDroopBrownout {
                v_dd_droop, ..
            }) if v_dd_droop.0 > 0.0 => v_dd_droop,
            Err(_) => Volts(config.vdd_volts),
        };
        min_vdd_v = min_vdd_v.min(vdd_eff.0);

        // Localized switching power on Core 0 + nominal 5nm leakage on Cores 1..7
        let mut core_powers = [Watts(0.0001); 8];
        core_powers[0] = Watts(p_w);
        let peak_t = cooling.step_2d_ccd_thermal_mesh(
            &core_powers,
            Watts(0.05),
            Kelvin(config.ambient_temp_k),
            dt,
        );
        let vcache_t = cooling.die_heatmap.vcache_temperature.0;
        let mut core_temps = [config.ambient_temp_k; 8];
        for (k, slot) in core_temps.iter_mut().enumerate() {
            *slot = cooling.die_heatmap.core_temperatures[k].0;
        }
        peak_core_temp_k = peak_core_temp_k.max(peak_t.0);
        peak_vcache_temp_k = peak_vcache_temp_k.max(vcache_t);

        cycles_out.push(VcdCycleTelemetry {
            cycle: cyc_num,
            vcd_timestamp: vcd_ts,
            elapsed_time_ps: (cyc_num as f64) * cycle_ps,
            bit_toggles: toggles,
            switching_energy_joules: e_j,
            total_energy_joules: total_energy_j,
            dynamic_power_watts: p_w,
            vdd_effective_volts: vdd_eff.0,
            core_temp_k: peak_t.0,
            vcache_temp_k: vcache_t,
            coolant_temp_k: cooling.coolant_temp.0,
            core_temperatures_k: core_temps,
        });
    }

    let n_cycles = cycles_out.len().max(1) as u64;
    let avg_power_w = total_energy_j / ((n_cycles as f64) * dt.0);

    Ok(VcdPowerReport {
        source_label: source_label.to_string(),
        netlist_kind: config.netlist_kind,
        unique_nets,
        total_tracked_bits,
        total_cycles: n_cycles,
        total_bit_toggles: total_toggles,
        mean_toggles_per_cycle: (total_toggles as f64) / (n_cycles as f64),
        cap_per_bit_ff: config.cap_per_bit_ff,
        clock_freq_ghz: config.clock_freq_ghz,
        vdd_volts: config.vdd_volts,
        total_dynamic_energy_joules: total_energy_j,
        avg_dynamic_power_watts: avg_power_w,
        peak_dynamic_power_watts: peak_power_w,
        min_vdd_volts: min_vdd_v,
        peak_core_temp_k,
        peak_vcache_temp_k,
        cycles: cycles_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcd_power_parser_counts_exact_bit_toggles_and_couples_thermal_mesh() {
        // Synthetic IEEE 1364 VCD with 1-bit clk (!), 8-bit bus ("), and scalar (#)
        let vcd = r#"
$timescale 1ns $end
$scope module dut $end
$var wire 1 ! clk $end
$var wire 8 " data $end
$var wire 1 # valid $end
$upscope $end
$enddefinitions $end
$dumpvars
0!
b00000000 "
0#
$end
#5
1!
b00001111 "
1#
#10
0!
#15
1!
b11110000 "
0#
#20
0!
#25
1!
b11110000 "
0#
"#;
        let cfg = VcdPowerConfig::from_liberty(None, VcdNetlistKind::GateLevel5nm, 2.50, 0.75);
        let report = analyze_vcd_power(vcd, "unit_test.vcd", &cfg).unwrap();

        assert_eq!(report.unique_nets, 3);
        assert_eq!(report.total_tracked_bits, 10);
        // Cycle 1 (#5 -> #15): data 00000000 -> 00001111 (4 toggles) + valid 0 -> 1 (1 toggle) = 5
        // Cycle 2 (#15 -> #25): data 00001111 -> 11110000 (8 toggles) + valid 1 -> 0 (1 toggle) = 9
        assert_eq!(report.total_bit_toggles, 14);
        assert_eq!(report.cycles.len(), 2);
        assert_eq!(report.cycles[0].bit_toggles, 5);
        assert_eq!(report.cycles[1].bit_toggles, 9);
        assert!(report.total_dynamic_energy_joules > 0.0);
        assert!(report.peak_dynamic_power_watts > report.avg_dynamic_power_watts);
        assert!(report.peak_core_temp_k >= 300.15);

        let csv = report.to_trace_csv();
        assert!(csv.starts_with("cycle,elapsed_time_ps,pc,state,"));
        assert_eq!(csv.lines().count(), 3);
        let json = report.to_summary_json();
        assert!(json.contains("\"total_bit_toggles\": 14"));
        assert!(json.contains("\"netlist_kind\": \"gate_level_5nm\""));
    }

    #[test]
    fn test_parse_liberty_mean_pin_cap_extracts_real_5nm_capacitance() {
        let lib = r#"
            pin(A) { direction : input; capacitance : 0.70; }
            pin(B) { direction : input; capacitance : 0.90; }
        "#;
        let mean = parse_liberty_mean_pin_cap_ff(lib).unwrap();
        assert!((mean - 0.80).abs() < 1e-9);
    }
}
