//! Deterministic Zero-Dependency Property & Fuzz Invariant Suite (`thermo-sim`)
//!
//! Uses a reproducible SplitMix64 PRNG to hammer:
//! 1. `ClockCycleEngine` across 200 random vector/memory programs (energy non-negativity,
//!    finite thermal & PDN voltages, monotonic cycle traces, CSV/JSON/VCD trace exports).
//! 2. `json_util` RFC 8259 string escaping, unescaping, and field extraction across 500
//!    adversarial random strings containing control characters, quotes, slashes, and Unicode.

use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use thermo_sim::json_util::{escape_json_string, extract_json_string, unescape_json_string};
use thermo_sim::trace_export::{export_trace_chrome_json, export_trace_csv, export_trace_vcd};
use thermo_sim::types::units::Joules;

struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }
}

#[test]
fn property_clock_cycle_engine_200_random_programs_physical_invariants() {
    let mut prng = SplitMix64::new(0x7468_6572_6d6f_0001);

    for trial in 0..200 {
        let mut engine = ClockCycleEngine::new();
        // Seed L1 & L2 lines with random 512-bit payloads
        for line in 0..4 {
            let mut bits = [false; 512];
            for chunk in 0..8 {
                let w = prng.next_u64();
                for b in 0..64 {
                    bits[chunk * 64 + b] = ((w >> b) & 1) == 1;
                }
            }
            engine.processor.cores[0]
                .memory
                .l1
                .write_line(line, bits, Joules(1.0e-12))
                .unwrap();
            engine.processor.cores[0].memory.l2.write_line(line, bits);
        }

        let len = 3 + prng.range(24);
        let mut instrs = Vec::with_capacity(len + 1);
        for _ in 0..len {
            let dest = prng.range(8);
            let s1 = prng.range(8);
            let s2 = prng.range(8);
            let op = match prng.range(8) {
                0 => ThermoOpcode::LoadL1 {
                    dest_reg: dest,
                    cache_line_idx: prng.range(4),
                },
                1 => ThermoOpcode::LoadL2 {
                    dest_reg: dest,
                    cache_line_idx: prng.range(4),
                },
                2 => ThermoOpcode::VecXor {
                    dest_reg: dest,
                    src1_reg: s1,
                    src2_reg: s2,
                },
                3 => ThermoOpcode::VecAnd {
                    dest_reg: dest,
                    src1_reg: s1,
                    src2_reg: s2,
                },
                4 => ThermoOpcode::VecOr {
                    dest_reg: dest,
                    src1_reg: s1,
                    src2_reg: s2,
                },
                5 => ThermoOpcode::VecSll {
                    dest_reg: dest,
                    src_reg: s1,
                    shift_bits: 1 + prng.range(16),
                },
                6 => ThermoOpcode::VecFma {
                    dest_reg: dest,
                    src1_reg: s1,
                    src2_reg: s2,
                    src3_reg: prng.range(8),
                },
                _ => ThermoOpcode::StoreL1 {
                    src_reg: s1,
                    cache_line_idx: prng.range(4),
                },
            };
            instrs.push(ThermoInstruction::new(op));
        }
        instrs.push(ThermoInstruction::new(ThermoOpcode::Halt));

        let prog = ThermoProgram::new(&format!("prop_trial_{}", trial), instrs);
        let report = engine
            .run_program(&prog)
            .unwrap_or_else(|e| panic!("Trial {} unexpectedly failed: {:?}", trial, e));

        // Global physical invariants (no NaNs, no Inf, no negative energy/power/voltage/temp)
        assert!(report.total_energy_joules.is_finite() && report.total_energy_joules >= 0.0);
        assert!(report.total_elapsed_time_ns.is_finite() && report.total_elapsed_time_ns > 0.0);
        assert!(report.peak_power_watts.is_finite() && report.peak_power_watts >= 0.0);
        assert!(report.min_vdd_supply_volts.is_finite() && report.min_vdd_supply_volts > 0.0);
        assert!(report.peak_temperature_k.is_finite() && report.peak_temperature_k >= 290.0);
        assert!(
            report.max_oxide_field_v_per_cm.is_finite() && report.max_oxide_field_v_per_cm >= 0.0
        );
        assert!(
            report.landauer_entropy_margin_joules.is_finite()
                && report.landauer_entropy_margin_joules >= 0.0
        );
        assert_eq!(report.executed_instructions_count, len);
        assert!(!report.cycle_trace.is_empty());

        // Per-cycle invariants
        let mut prev_cycle = 0u64;
        for step in &report.cycle_trace {
            assert!(step.current_cycle >= prev_cycle);
            prev_cycle = step.current_cycle;
            assert!(step.cycle_energy_joules.is_finite() && step.cycle_energy_joules >= 0.0);
            assert!(step.current_power_watts.is_finite() && step.current_power_watts >= 0.0);
            assert!(step.vdd_effective_volts.is_finite() && step.vdd_effective_volts > 0.0);
            assert!(step.core_temperature_k.is_finite() && step.core_temperature_k >= 290.0);
        }

        // Spot-check trace exporters on every 20th random program
        if trial % 20 == 0 {
            let csv = export_trace_csv(&report);
            assert_eq!(csv.lines().count(), report.cycle_trace.len() + 1);
            let chrome = export_trace_chrome_json(&report);
            assert!(chrome.contains("\"traceEvents\""));
            let vcd = export_trace_vcd(&report);
            assert!(vcd.contains("$enddefinitions $end"));
        }
    }
}

#[test]
fn property_json_util_500_random_strings_lossless_roundtrip() {
    let mut prng = SplitMix64::new(0x6a73_6f6e_5f66_757a);
    let alphabet: &[char] = &[
        'a', 'Z', '0', '9', ' ', '"', '\\', '/', '\n', '\r', '\t', '\x08', '\x0c', '\x00', '\x1f',
        '{', '}', '[', ']', ':', ',', '\'', 'λ', 'Ω', 'Δ', '∑',
    ];

    for trial in 0..500 {
        let len = prng.range(64);
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            let ch = alphabet[prng.range(alphabet.len())];
            s.push(ch);
        }

        let escaped = escape_json_string(&s);
        // Must never contain raw unescaped control chars (< 0x20)
        assert!(
            !escaped.chars().any(|c| (c as u32) < 0x20),
            "Trial {} escaped string leaked raw control char: {:?}",
            trial,
            escaped
        );

        let roundtripped = unescape_json_string(&escaped)
            .unwrap_or_else(|e| panic!("Trial {} failed unescape: {:?}", trial, e));
        assert_eq!(roundtripped, s, "Lossy JSON round-trip on trial {}", trial);

        // Also test full JSON object field extraction
        let doc = format!(
            "{{\"prefix\": \"ok\", \"payload\": \"{}\", \"count\": {}}}",
            escaped, trial
        );
        let extracted = extract_json_string(&doc, "payload")
            .unwrap_or_else(|| panic!("Trial {} failed field extraction on {}", trial, doc));
        assert_eq!(extracted, s);
    }
}
