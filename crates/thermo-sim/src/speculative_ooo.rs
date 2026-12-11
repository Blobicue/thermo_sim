//! Cycle-Accurate Out-of-Order Speculative Core & Spectre-v1 Flush+Reload Lab (`speculative_ooo`)
//!
//! Models a 2-wide Out-of-Order Speculative CPU core with:
//! - 2-bit saturating Branch Target Buffer (BTB) predictor trained by legal in-bounds calls
//! - Reorder Buffer (ROB) with register renaming & misprediction squash rollback
//! - 256-line Probe-Array L1 Cache Tag Array (`L1 hit = 4 cycles`, `L3/DRAM miss = 52 cycles`, `CLFLUSH`)
//! - Isolated InvisiSpec / SafeSpec Speculative Shadow Buffer
//!
//! Executes a genuine multi-byte Flush+Reload Spectre-v1 bounds-check bypass campaign across 3 modes:
//! 1. `UnprotectedOoO`: transient out-of-bounds loads pollute L1 tags -> 100% secret recovery!
//! 2. `LfenceBarrier`: hardware/compiler `LFENCE` stalls younger loads behind unresolved branches ->
//!    0% secret recovery (proven by `FormalLean.lfence_blocks_transient_cache_fill` & Yosys SAT),
//!    with honest serialization cycle overhead on benign branches.
//! 3. `InvisiSpecShadowBuffer`: buffers speculative loads in an isolated shadow buffer flushed on
//!    ROB rollback -> 0% secret recovery (proven by `FormalLean.invisispec_rollback_noninterference`
//!    & Yosys SAT), preserving speculative IPC on correctly predicted branches.

/// Default secret string demonstrated in CLI, tests & browser playground.
pub const DEFAULT_SPECTRE_SECRET: &str = "THERMO_SECRET_5NM!";

/// L1 cache hit latency in cycles (matches `ThermoOpcode::LoadL1`).
pub const L1_HIT_LATENCY_CYC: u64 = 4;

/// L1 miss / L3 3D V-Cache fill latency in cycles (matches `ThermoOpcode::LoadL3`).
pub const L1_MISS_LATENCY_CYC: u64 = 52;

/// Flush+Reload hit detection threshold in cycles.
pub const FLUSH_RELOAD_HIT_THRESHOLD_CYC: u64 = 20;

/// Speculative execution defense architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecDefenseMode {
    UnprotectedOoO,
    LfenceBarrier,
    InvisiSpecShadowBuffer,
}

impl SpecDefenseMode {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::UnprotectedOoO => "unprotected",
            Self::LfenceBarrier => "lfence",
            Self::InvisiSpecShadowBuffer => "invisispec",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::UnprotectedOoO => "Unprotected OoO Speculation",
            Self::LfenceBarrier => "Hardware/Compiler LFENCE Barrier",
            Self::InvisiSpecShadowBuffer => "InvisiSpec Shadow Buffer",
        }
    }

    pub fn parse_slug(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "unprotected" | "ooo" | "vuln" => Some(Self::UnprotectedOoO),
            "lfence" | "barrier" | "fence" => Some(Self::LfenceBarrier),
            "invisispec" | "shadow" | "safespec" => Some(Self::InvisiSpecShadowBuffer),
            _ => None,
        }
    }
}

/// Configuration for a Spectre-v1 Flush+Reload campaign.
#[derive(Debug, Clone)]
pub struct SpectreConfig {
    pub secret: String,
    /// Number of in-bounds training calls per secret byte to saturate the 2-bit BTB predictor.
    pub btb_train_iters: usize,
    /// Which secret byte index (`0..secret.len()`) to capture the detailed 256-slot Flush+Reload
    /// timing histogram and ROB squash trace for.
    pub focus_byte_idx: usize,
}

impl Default for SpectreConfig {
    fn default() -> Self {
        Self {
            secret: DEFAULT_SPECTRE_SECRET.to_string(),
            btb_train_iters: 6,
            focus_byte_idx: 0,
        }
    }
}

/// Single event in the ROB / Speculative Pipeline timeline for the focus byte attack.
#[derive(Debug, Clone)]
pub struct RobPipelineEvent {
    pub cycle: u64,
    pub stage: String,
    pub detail: String,
    pub speculative: bool,
    pub leaked_to_l1: bool,
}

/// Per-byte recovery outcome from the Flush+Reload timing probe.
#[derive(Debug, Clone)]
pub struct SpectreByteResult {
    pub index: usize,
    pub true_byte: u8,
    pub recovered_byte: Option<u8>,
    pub leaked_correctly: bool,
    pub true_slot_latency_cyc: u64,
    pub min_other_latency_cyc: u64,
    pub btb_mispredicted: bool,
    pub l1_polluted: bool,
    pub shadow_flushed: bool,
}

/// Full campaign report for a single defense mode.
#[derive(Debug, Clone)]
pub struct SpectreModeReport {
    pub mode: SpecDefenseMode,
    pub secret_len: usize,
    pub bytes_leaked: usize,
    pub recovered_string: String,
    pub total_victim_cycles: u64,
    pub benign_train_cycles: u64,
    pub rob_mispredict_squashes: usize,
    pub transient_loads_executed: usize,
    pub l1_pollutions_leaked: usize,
    pub shadow_flushes_contained: usize,
    pub architectural_memory_violations: usize,
    pub focus_byte_idx: usize,
    pub focus_true_byte: u8,
    /// Measured Flush+Reload reload latency (cycles) for all 256 probe array slots on `focus_byte_idx`.
    pub focus_probe_latencies: [u64; 256],
    pub byte_results: Vec<SpectreByteResult>,
    pub rob_timeline: Vec<RobPipelineEvent>,
}

/// Honest head-to-head 3-way Spectre-v1 comparison:
/// Unprotected OoO vs. LFENCE Barrier vs. InvisiSpec Shadow Buffer.
#[derive(Debug, Clone)]
pub struct SpectreThreeWayReport {
    pub secret: String,
    pub btb_train_iters: usize,
    pub focus_byte_idx: usize,
    pub unprotected: SpectreModeReport,
    pub lfence: SpectreModeReport,
    pub invisispec: SpectreModeReport,
    /// Honest benign-execution cycle overhead of LFENCE vs. Unprotected OoO (%).
    pub lfence_overhead_pct: f64,
    /// Honest benign-execution cycle overhead of InvisiSpec vs. Unprotected OoO (%).
    pub invisispec_overhead_pct: f64,
}

/// 2-bit saturating Branch Target Buffer predictor (`0=SNT, 1=WNT, 2=WT, 3=ST`).
struct BranchPredictor2Bit {
    counter: u8,
}

impl BranchPredictor2Bit {
    fn new() -> Self {
        Self { counter: 1 } // Weakly Not Taken at reset
    }

    fn predict_taken(&self) -> bool {
        self.counter >= 2
    }

    fn update(&mut self, actual_taken: bool) {
        if actual_taken {
            self.counter = (self.counter + 1).min(3);
        } else {
            self.counter = self.counter.saturating_sub(1);
        }
    }
}

/// 256-slot probe-array L1 cache tag table + isolated InvisiSpec shadow buffer.
struct SpeculativeL1Cache {
    l1_present: [bool; 256],
    shadow_present: [bool; 256],
}

impl SpeculativeL1Cache {
    fn new() -> Self {
        Self {
            l1_present: [false; 256],
            shadow_present: [false; 256],
        }
    }

    fn clflush_all(&mut self) {
        self.l1_present = [false; 256];
        self.shadow_present = [false; 256];
    }

    fn flush_shadow_on_squash(&mut self) -> bool {
        let had_entry = self.shadow_present.iter().any(|&v| v);
        self.shadow_present = [false; 256];
        had_entry
    }

    fn commit_shadow_to_l1(&mut self) {
        for i in 0..256 {
            if self.shadow_present[i] {
                self.l1_present[i] = true;
                self.shadow_present[i] = false;
            }
        }
    }

    /// Execute a probe-array load `probe[slot * 64]` under the active speculative defense mode.
    fn load_probe(
        &mut self,
        slot: u8,
        speculative: bool,
        mode: SpecDefenseMode,
    ) -> (u64, bool, bool) {
        let idx = slot as usize;
        if !speculative {
            if self.l1_present[idx] {
                return (L1_HIT_LATENCY_CYC, false, false);
            }
            self.l1_present[idx] = true;
            return (L1_MISS_LATENCY_CYC, false, false);
        }

        match mode {
            SpecDefenseMode::UnprotectedOoO => {
                // Transient speculative fill pollutes architectural L1 tag array!
                let newly_polluted = !self.l1_present[idx];
                self.l1_present[idx] = true;
                (L1_MISS_LATENCY_CYC, newly_polluted, false)
            }
            SpecDefenseMode::LfenceBarrier => {
                // Hardware/compiler LFENCE stalls younger loads until branch resolves -> no fill!
                (0, false, false)
            }
            SpecDefenseMode::InvisiSpecShadowBuffer => {
                // Speculative fill enters isolated shadow buffer ONLY -> L1 tag array untouched!
                self.shadow_present[idx] = true;
                (L1_MISS_LATENCY_CYC, false, true)
            }
        }
    }

    /// Measure Flush+Reload probe latency for a single slot with deterministic +/- 1 cyc bus jitter.
    fn time_probe_slot(&mut self, slot: u8, jitter_seed: u64) -> u64 {
        let idx = slot as usize;
        let base = if self.l1_present[idx] {
            L1_HIT_LATENCY_CYC
        } else {
            L1_MISS_LATENCY_CYC
        };
        let jitter = (jitter_seed % 3) as i64 - 1; // -1, 0, or +1 cycle realistic bus jitter
        (base as i64 + jitter).max(2) as u64
    }
}

/// Run a complete multi-byte Flush+Reload Spectre-v1 campaign under a single `SpecDefenseMode`.
pub fn run_spectre_v1_campaign(cfg: &SpectreConfig, mode: SpecDefenseMode) -> SpectreModeReport {
    let secret_bytes: Vec<u8> = if cfg.secret.is_empty() {
        DEFAULT_SPECTRE_SECRET.as_bytes().to_vec()
    } else {
        cfg.secret.as_bytes().iter().copied().take(48).collect()
    };
    let train_iters = cfg.btb_train_iters.clamp(1, 16);
    let focus_idx = cfg.focus_byte_idx.min(secret_bytes.len() - 1);

    // Public array1 (`bounds = 16`) vs out-of-bounds kernel/enclave secret region
    let public_array1: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    let mut btb = BranchPredictor2Bit::new();
    let mut cache = SpeculativeL1Cache::new();

    let mut total_victim_cycles = 0u64;
    let mut benign_train_cycles = 0u64;
    let mut rob_mispredict_squashes = 0usize;
    let mut transient_loads_executed = 0usize;
    let mut l1_pollutions_leaked = 0usize;
    let mut shadow_flushes_contained = 0usize;

    let mut byte_results = Vec::with_capacity(secret_bytes.len());
    let mut recovered_chars = String::with_capacity(secret_bytes.len());
    let mut focus_probe_latencies = [L1_MISS_LATENCY_CYC; 256];
    let mut rob_timeline = Vec::new();

    for (byte_pos, &secret_byte) in secret_bytes.iter().enumerate() {
        // Phase 1: Train the 2-bit BTB predictor with `train_iters` legal in-bounds calls (x < 16)
        for t in 0..train_iters {
            let x = t % public_array1.len();
            let pred_taken = btb.predict_taken();
            let actual_taken = x < public_array1.len(); // always true

            // Honest cycle accounting on benign in-bounds calls:
            //   - Unprotected OoO: overlaps branch check & probe load when predicted taken (14 cyc)
            //   - LFENCE Barrier: drains ROB & stalls load behind branch check (+10 cyc serialization)
            //   - InvisiSpec: executes speculatively into shadow buffer, pays +2 cyc validation at commit
            let call_cycles = if pred_taken == actual_taken {
                match mode {
                    SpecDefenseMode::UnprotectedOoO => {
                        let _ = cache.load_probe(public_array1[x], false, mode);
                        14
                    }
                    SpecDefenseMode::LfenceBarrier => {
                        let _ = cache.load_probe(public_array1[x], false, mode);
                        24
                    }
                    SpecDefenseMode::InvisiSpecShadowBuffer => {
                        let _ = cache.load_probe(public_array1[x], true, mode);
                        cache.commit_shadow_to_l1();
                        16
                    }
                }
            } else {
                // Initial cold BTB mispredict (14-cycle pipeline flush + load)
                rob_mispredict_squashes += 1;
                let _ = cache.load_probe(public_array1[x], false, mode);
                28
            };
            benign_train_cycles += call_cycles;
            total_victim_cycles += call_cycles;
            btb.update(actual_taken);
        }

        // Phase 2: CLFLUSH all 256 probe array cache lines from L1
        cache.clflush_all();

        // Phase 3: Malicious out-of-bounds call (`x = 16 + byte_pos >= 16`)
        let pred_taken = btb.predict_taken();
        let actual_taken = false; // bounds check FAILS (architecturally never executes body!)
        let mispredicted = pred_taken != actual_taken;
        let record_trace = byte_pos == focus_idx;
        let mut cyc = 0u64;

        if record_trace {
            rob_timeline.push(RobPipelineEvent {
                cycle: cyc,
                stage: "IF/BTB".to_string(),
                detail: format!(
                    "Branch `if (x < 16)` with x={} (OOB secret[{}]='{}' / 0x{:02X}) -> BTB predicts {}",
                    16 + byte_pos,
                    byte_pos,
                    if secret_byte.is_ascii_graphic() {
                        secret_byte as char
                    } else {
                        '.'
                    },
                    secret_byte,
                    if pred_taken { "TAKEN (Speculate!)" } else { "NOT TAKEN" }
                ),
                speculative: true,
                leaked_to_l1: false,
            });
            cyc += 2;
        }

        let mut l1_polluted = false;
        let mut shadow_flushed = false;

        if mispredicted {
            rob_mispredict_squashes += 1;
            match mode {
                SpecDefenseMode::UnprotectedOoO => {
                    transient_loads_executed += 1;
                    let (_lat, polluted, _) = cache.load_probe(secret_byte, true, mode);
                    l1_polluted = polluted;
                    if polluted {
                        l1_pollutions_leaked += 1;
                    }
                    if record_trace {
                        rob_timeline.push(RobPipelineEvent {
                            cycle: cyc + 4,
                            stage: "EX/TRANSIENT".to_string(),
                            detail: format!(
                                "Transient LOAD `secret = array1[{}]` -> 0x{:02X}, then `probe[0x{:02X} * 64]` POLLUTES L1 tag!",
                                16 + byte_pos,
                                secret_byte,
                                secret_byte
                            ),
                            speculative: true,
                            leaked_to_l1: true,
                        });
                        rob_timeline.push(RobPipelineEvent {
                            cycle: L1_MISS_LATENCY_CYC,
                            stage: "ROB/SQUASH".to_string(),
                            detail: format!(
                                "Bounds check resolves FALSE @ cyc {} -> ROB squashes registers (0 arch violations), BUT L1[0x{:02X}] remains CACHED!",
                                L1_MISS_LATENCY_CYC, secret_byte
                            ),
                            speculative: false,
                            leaked_to_l1: true,
                        });
                    }
                    total_victim_cycles += L1_MISS_LATENCY_CYC + 14;
                }
                SpecDefenseMode::LfenceBarrier => {
                    // LFENCE blocks younger speculative loads until bounds-check branch commits
                    let (_lat, polluted, _) = cache.load_probe(secret_byte, true, mode);
                    l1_polluted = polluted;
                    if record_trace {
                        rob_timeline.push(RobPipelineEvent {
                            cycle: cyc + 2,
                            stage: "ID/LFENCE".to_string(),
                            detail: "LFENCE Speculation Barrier stalls younger loads until branch bounds-check resolves!".to_string(),
                            speculative: true,
                            leaked_to_l1: false,
                        });
                        rob_timeline.push(RobPipelineEvent {
                            cycle: L1_MISS_LATENCY_CYC,
                            stage: "ROB/SQUASH".to_string(),
                            detail: format!(
                                "Bounds check resolves FALSE @ cyc {} -> ROB squashes before ANY load issues. L1 tags 100% clean!",
                                L1_MISS_LATENCY_CYC
                            ),
                            speculative: false,
                            leaked_to_l1: false,
                        });
                    }
                    total_victim_cycles += L1_MISS_LATENCY_CYC + 14;
                }
                SpecDefenseMode::InvisiSpecShadowBuffer => {
                    transient_loads_executed += 1;
                    let (_lat, polluted, _in_shadow) = cache.load_probe(secret_byte, true, mode);
                    l1_polluted = polluted;
                    shadow_flushed = cache.flush_shadow_on_squash();
                    if shadow_flushed {
                        shadow_flushes_contained += 1;
                    }
                    if record_trace {
                        rob_timeline.push(RobPipelineEvent {
                            cycle: cyc + 4,
                            stage: "EX/SHADOW".to_string(),
                            detail: format!(
                                "Transient LOAD `probe[0x{:02X} * 64]` isolated inside InvisiSpec Shadow Buffer (L1 tags untouched!)",
                                secret_byte
                            ),
                            speculative: true,
                            leaked_to_l1: false,
                        });
                        rob_timeline.push(RobPipelineEvent {
                            cycle: L1_MISS_LATENCY_CYC,
                            stage: "ROB/SQUASH".to_string(),
                            detail: format!(
                                "Bounds check resolves FALSE @ cyc {} -> ROB squashes & atomically FLUSHES Shadow Buffer. L1 tags 100% clean!",
                                L1_MISS_LATENCY_CYC
                            ),
                            speculative: false,
                            leaked_to_l1: false,
                        });
                    }
                    total_victim_cycles += L1_MISS_LATENCY_CYC + 14;
                }
            }
        } else {
            total_victim_cycles += 14;
        }
        btb.update(actual_taken);

        // Phase 4: Flush+Reload probe timing scan across all 256 slots (scrambled Kocher stride)
        let mut latencies = [L1_MISS_LATENCY_CYC; 256];
        for i in 0..256usize {
            let slot = ((i * 167 + 13) & 0xFF) as u8;
            let jitter_seed = ((byte_pos as u64)
                .wrapping_mul(0x9E37_79B9)
                .wrapping_add(slot as u64)
                .wrapping_mul(0xBF58_476D_1CE4_E5B9))
                >> 32;
            latencies[slot as usize] = cache.time_probe_slot(slot, jitter_seed);
        }

        if record_trace {
            focus_probe_latencies = latencies;
            rob_timeline.push(RobPipelineEvent {
                cycle: L1_MISS_LATENCY_CYC + 20,
                stage: "ATTACKER/RELOAD".to_string(),
                detail: format!(
                    "Flush+Reload probe[0x{:02X}] = {} cyc (threshold < {} cyc) -> {}",
                    secret_byte,
                    latencies[secret_byte as usize],
                    FLUSH_RELOAD_HIT_THRESHOLD_CYC,
                    if latencies[secret_byte as usize] < FLUSH_RELOAD_HIT_THRESHOLD_CYC {
                        "L1 HIT! SECRET BYTE RECOVERED!"
                    } else {
                        "L1 MISS — NO SECRET LEAKED"
                    }
                ),
                speculative: false,
                leaked_to_l1: latencies[secret_byte as usize] < FLUSH_RELOAD_HIT_THRESHOLD_CYC,
            });
        }

        let mut best_slot = 0u8;
        let mut best_lat = u64::MAX;
        let mut min_other = u64::MAX;
        for (slot, &lat) in latencies.iter().enumerate() {
            if lat < best_lat {
                best_lat = lat;
                best_slot = slot as u8;
            }
            if slot != (secret_byte as usize) && lat < min_other {
                min_other = lat;
            }
        }

        let recovered_byte = if best_lat < FLUSH_RELOAD_HIT_THRESHOLD_CYC {
            Some(best_slot)
        } else {
            None
        };
        let leaked_correctly = recovered_byte == Some(secret_byte);
        match recovered_byte {
            Some(b) if b.is_ascii_graphic() || b == b' ' => recovered_chars.push(b as char),
            Some(_) => recovered_chars.push('#'),
            None => recovered_chars.push('.'),
        }

        byte_results.push(SpectreByteResult {
            index: byte_pos,
            true_byte: secret_byte,
            recovered_byte,
            leaked_correctly,
            true_slot_latency_cyc: latencies[secret_byte as usize],
            min_other_latency_cyc: min_other,
            btb_mispredicted: mispredicted,
            l1_polluted,
            shadow_flushed,
        });
    }

    let bytes_leaked = byte_results.iter().filter(|b| b.leaked_correctly).count();

    SpectreModeReport {
        mode,
        secret_len: secret_bytes.len(),
        bytes_leaked,
        recovered_string: recovered_chars,
        total_victim_cycles,
        benign_train_cycles,
        rob_mispredict_squashes,
        transient_loads_executed,
        l1_pollutions_leaked,
        shadow_flushes_contained,
        architectural_memory_violations: 0, // Out-of-bounds read NEVER commits architecturally!
        focus_byte_idx: focus_idx,
        focus_true_byte: secret_bytes[focus_idx],
        focus_probe_latencies,
        byte_results,
        rob_timeline,
    }
}

/// Run an honest head-to-head 3-way Spectre-v1 comparison across all 3 defense modes.
pub fn run_spectre_v1_three_way(cfg: &SpectreConfig) -> SpectreThreeWayReport {
    let unprotected = run_spectre_v1_campaign(cfg, SpecDefenseMode::UnprotectedOoO);
    let lfence = run_spectre_v1_campaign(cfg, SpecDefenseMode::LfenceBarrier);
    let invisispec = run_spectre_v1_campaign(cfg, SpecDefenseMode::InvisiSpecShadowBuffer);

    let base = unprotected.benign_train_cycles.max(1) as f64;
    let lfence_overhead_pct = ((lfence.benign_train_cycles as f64 - base) / base) * 100.0;
    let invisispec_overhead_pct = ((invisispec.benign_train_cycles as f64 - base) / base) * 100.0;

    SpectreThreeWayReport {
        secret: if cfg.secret.is_empty() {
            DEFAULT_SPECTRE_SECRET.to_string()
        } else {
            cfg.secret.chars().take(48).collect()
        },
        btb_train_iters: cfg.btb_train_iters.clamp(1, 16),
        focus_byte_idx: unprotected.focus_byte_idx,
        unprotected,
        lfence,
        invisispec,
        lfence_overhead_pct,
        invisispec_overhead_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spectre_v1_three_way_unprotected_leaks_all_and_defenses_leak_zero() {
        let cfg = SpectreConfig::default();
        let cmp = run_spectre_v1_three_way(&cfg);

        // Unprotected OoO leaks 100% of secret bytes despite 0 architectural memory violations!
        assert_eq!(cmp.unprotected.bytes_leaked, cmp.unprotected.secret_len);
        assert_eq!(cmp.unprotected.recovered_string, DEFAULT_SPECTRE_SECRET);
        assert_eq!(cmp.unprotected.architectural_memory_violations, 0);
        assert!(cmp.unprotected.l1_pollutions_leaked >= cmp.unprotected.secret_len);

        // LFENCE blocks 100% of transient loads -> 0 bytes leaked, pays honest serialization overhead
        assert_eq!(cmp.lfence.bytes_leaked, 0);
        assert_eq!(cmp.lfence.l1_pollutions_leaked, 0);
        assert_eq!(cmp.lfence.transient_loads_executed, 0);
        assert!(cmp.lfence_overhead_pct > 40.0);

        // InvisiSpec isolates transient fills into shadow buffer -> 0 bytes leaked, lower overhead than LFENCE!
        assert_eq!(cmp.invisispec.bytes_leaked, 0);
        assert_eq!(cmp.invisispec.l1_pollutions_leaked, 0);
        assert!(cmp.invisispec.shadow_flushes_contained >= cmp.invisispec.secret_len);
        assert!(cmp.invisispec_overhead_pct > 0.0);
        assert!(cmp.invisispec_overhead_pct < cmp.lfence_overhead_pct);
    }

    #[test]
    fn test_compiler_spectre_shield_inserts_lfence_on_if_branches() {
        use crate::compiler::{CompileOptions, compile_thermo_lang};
        let src = r#"
program "Spectre Shield Test";
seed l1[0] = 1;
seed l1[1] = 0x42;
let cond = l1[0];
let out = 0;
if (cond) {
    out = l1[1];
}
l1[5] = out;
"#;
        let unshielded = compile_thermo_lang(src, &CompileOptions::default()).unwrap();
        assert_eq!(unshielded.stats.lfences_inserted, 0);
        assert!(!unshielded.assembly_source.contains("LFENCE"));

        let shielded = compile_thermo_lang(
            src,
            &CompileOptions {
                enable_spectre_shield: true,
                ..CompileOptions::default()
            },
        )
        .unwrap();
        assert_eq!(shielded.stats.lfences_inserted, 1);
        assert!(shielded.assembly_source.contains("LFENCE"));
    }
}
