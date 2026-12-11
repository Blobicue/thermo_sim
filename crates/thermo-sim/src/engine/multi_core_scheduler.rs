//! Concurrent 8-Core Thermal-Aware Scheduler (`multi_core_scheduler`)
//!
//! Schedules 1–8 `.thermo` workloads concurrently across all 8 physical cores of the
//! 2x4 CCD `MultiCoreProcessor7800X3D`, coupled cycle-by-cycle to:
//! - 2D lateral silicon RC thermal diffusion + vertical 3D V-Cache impedance (`step_2d_ccd_transient_rc`)
//! - Shared Power Delivery Network (PDN) voltage droop rail
//! - Thermal-aware thread migration (`MigrationPolicy::ThermalAware`) with cooldown hysteresis,
//!   ΔT anti-ping-pong guard, 16-cycle L3/Infinity-Fabric context-transfer stall, full architectural
//!   register + L1/L2 state migration, and MESI coherence invalidation broadcasts
//! - Per-core closed-loop DVFS throttling fallback when all 8 cores are busy or hot

use crate::engine::isa::{ThermoInstruction, ThermoOpcode};
use crate::engine::multi_core::{MultiCoreProcessor7800X3D, NUM_PHYSICAL_CORES};
use crate::engine::thermo_asm::{AssembledThermoProgram, bits512_to_u64, u64_to_bits512};
use crate::physics::constants::ROOM_TEMP_KELVIN;
use crate::physics::cooling::CoolingSystemModel;
use crate::physics::pdn::PowerDeliveryNetwork;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Default migration hotspot trigger threshold (85.0 °C = 358.15 K)
pub const DEFAULT_MIGRATION_THRESHOLD_K: f64 = 358.15;
/// Default L3 / Infinity-Fabric thread context-transfer penalty in clock cycles
pub const DEFAULT_CONTEXT_TRANSFER_CYCLES: u64 = 16;
/// Nominal boost clock frequency for Ryzen 7 7800X3D core model (4.20 GHz)
const NOMINAL_CLOCK_HZ: f64 = 4.2e9;
/// Nominal core supply voltage (1.10 V)
const NOMINAL_VDD_VOLTS: f64 = 1.10;

/// Scheduling policy governing how hot threads react to 2x4 CCD silicon hotspots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MigrationPolicy {
    /// Threads stay permanently pinned to their initial physical cores; hotspots rely strictly on DVFS.
    StaticPinned,
    /// When an active core reaches `>= threshold_k`, migrate its thread to the coolest idle core
    /// satisfying `T_src - T_dst >= min_delta_k`, paying `context_transfer_cycles` L3/IF stall.
    ThermalAware {
        threshold_k: f64,
        min_delta_k: f64,
        cooldown_cycles: u64,
        context_transfer_cycles: u64,
    },
}

impl MigrationPolicy {
    /// Standard thermal-aware migration policy (85 °C knee, 2 K ΔT hysteresis, 8-cycle cooldown, 16-cycle transfer).
    pub fn default_thermal_aware() -> Self {
        Self::ThermalAware {
            threshold_k: DEFAULT_MIGRATION_THRESHOLD_K,
            min_delta_k: 2.0,
            cooldown_cycles: 8,
            context_transfer_cycles: DEFAULT_CONTEXT_TRANSFER_CYCLES,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::StaticPinned => "StaticPinned",
            Self::ThermalAware { .. } => "ThermalAware",
        }
    }
}

/// Configuration for an 8-core `MultiCoreScheduler` simulation run.
#[derive(Debug, Clone)]
pub struct ClusterConfig {
    pub policy: MigrationPolicy,
    pub ambient_temp_k: f64,
    /// Optional sustained background thermal stress per active executing core (Watts at nominal V/f)
    pub thermal_stress_watts_per_active_core: f64,
    /// Per-core closed-loop DVFS thermal knee (default 358.15 K / 85.0 °C)
    pub dvfs_throttle_threshold_k: f64,
    /// Local per-core silicon hotspot RC thermal time constant expressed in nominal cycles
    /// (default 28.0 cycles so 100–6,000 cycle programs exhibit real RC heat accumulation & decay).
    pub core_thermal_tau_cycles: f64,
    /// Hard safety ceiling on total global clock cycles to guarantee termination on untrusted code.
    pub max_cycles: u64,
}

impl Default for ClusterConfig {
    fn default() -> Self {
        Self {
            policy: MigrationPolicy::default_thermal_aware(),
            ambient_temp_k: ROOM_TEMP_KELVIN,
            thermal_stress_watts_per_active_core: 0.0,
            dvfs_throttle_threshold_k: DEFAULT_MIGRATION_THRESHOLD_K,
            core_thermal_tau_cycles: 28.0,
            max_cycles: 200_000,
        }
    }
}

/// Specification of one `.thermo` workload to schedule on the 8-core CCD.
#[derive(Debug, Clone)]
pub struct ClusterTaskSpec {
    pub name: String,
    pub program: AssembledThermoProgram,
    /// Optional initial physical core index `0..=7`. If `None`, assigned to the first free core.
    pub initial_core: Option<usize>,
}

/// Record of one thermal-aware thread migration between physical CCD cores.
#[derive(Debug, Clone)]
pub struct MigrationEvent {
    pub cycle: u64,
    pub task_id: usize,
    pub task_name: String,
    pub from_core: usize,
    pub to_core: usize,
    pub source_temp_k: f64,
    pub dest_temp_k: f64,
    pub transfer_penalty_cycles: u64,
}

/// One cycle of cluster-wide 2x4 CCD thermal, electrical, and task-assignment telemetry.
#[derive(Debug, Clone)]
pub struct ClusterCycleTelemetry {
    pub cycle: u64,
    pub elapsed_time_ps: f64,
    pub active_task_count: usize,
    pub core_assignments: [Option<usize>; NUM_PHYSICAL_CORES],
    pub core_temperatures_k: [f64; NUM_PHYSICAL_CORES],
    pub core_freqs_ghz: [f64; NUM_PHYSICAL_CORES],
    pub vcache_temperature_k: f64,
    pub coolant_temperature_k: f64,
    pub peak_die_temp_k: f64,
    pub package_power_watts: f64,
    pub vdd_effective_volts: f64,
    pub dvfs_throttled_cores_mask: u8,
    pub migrations_cumulative: u64,
}

/// Per-task architectural completion summary (verifies bit-exact parity across migrations).
#[derive(Debug, Clone)]
pub struct TaskCompletionSummary {
    pub task_id: usize,
    pub task_name: String,
    pub initial_core: usize,
    pub final_core: usize,
    pub retired_instructions: usize,
    pub completed_cycle: u64,
    pub migrations_count: u64,
    pub final_registers_u64: [u64; 8],
    pub final_l1_lines_u64: BTreeMap<usize, u64>,
}

/// Aggregate multi-core execution report.
#[derive(Debug, Clone)]
pub struct ClusterExecutionReport {
    pub policy_label: String,
    pub total_cycles: u64,
    pub total_elapsed_time_ns: f64,
    pub total_energy_joules: f64,
    pub average_power_watts: f64,
    pub peak_power_watts: f64,
    pub peak_temperature_k: f64,
    pub peak_vcache_temp_k: f64,
    pub min_vdd_supply_volts: f64,
    pub min_freq_ghz: f64,
    pub total_migrations: u64,
    pub total_migration_stall_cycles: u64,
    pub total_dvfs_throttle_events: u64,
    pub mesi_invalidations_broadcast: u64,
    pub final_core_temps_k: [f64; NUM_PHYSICAL_CORES],
    pub tasks: Vec<TaskCompletionSummary>,
    pub migrations: Vec<MigrationEvent>,
    pub cycle_trace: Vec<ClusterCycleTelemetry>,
}

/// Side-by-side A/B comparison of `StaticPinned` vs. `ThermalAware` on identical workloads.
#[derive(Debug, Clone)]
pub struct ClusterComparisonReport {
    pub static_pinned: ClusterExecutionReport,
    pub thermal_aware: ClusterExecutionReport,
    pub peak_temp_reduction_k: f64,
    pub dvfs_throttle_reduction: i64,
    pub bit_exact_architectural_parity: bool,
}

struct TaskRuntime {
    task_id: usize,
    name: String,
    program: AssembledThermoProgram,
    initial_core: usize,
    current_core: usize,
    pc: usize,
    finished: bool,
    completed_cycle: u64,
    retired_instructions: usize,
    exec_stall_remaining: u64,
    migration_stall_remaining: u64,
    cooldown_remaining: u64,
    migrations_count: u64,
    clock_phase: f64,
    pipeline_write_window: [Option<usize>; 3],
    branch_predictor_2bit: HashMap<usize, u8>,
    touched_l1_lines: BTreeSet<usize>,
    touched_l2_lines: BTreeSet<usize>,
}

/// Concurrent 8-core 2x4 CCD thermal-aware execution scheduler.
#[derive(Debug, Clone)]
pub struct MultiCoreScheduler {
    pub processor: MultiCoreProcessor7800X3D,
    pub pdn: PowerDeliveryNetwork,
    pub cooling: CoolingSystemModel,
    pub config: ClusterConfig,
}

impl MultiCoreScheduler {
    pub fn new(config: ClusterConfig) -> Self {
        let mut cooling = CoolingSystemModel::new_aio_360();
        let amb = Kelvin(config.ambient_temp_k);
        cooling.coolant_temp = amb;
        cooling.ihs_spreader_temp = amb;
        cooling.die_heatmap.core_temperatures = [amb; NUM_PHYSICAL_CORES];
        cooling.die_heatmap.vcache_temperature = amb;

        let mut processor = MultiCoreProcessor7800X3D::new();
        for core in &mut processor.cores {
            core.temp = amb;
        }

        Self {
            processor,
            pdn: PowerDeliveryNetwork::default(),
            cooling,
            config,
        }
    }

    /// Execute 1–8 `.thermo` workloads concurrently on the 2x4 CCD under `self.config`.
    pub fn run_cluster(
        &mut self,
        specs: &[ClusterTaskSpec],
    ) -> Result<ClusterExecutionReport, ThermoSimError> {
        if specs.is_empty() || specs.len() > NUM_PHYSICAL_CORES {
            return Err(ThermoSimError::UnsupportedHardwareOperation {
                operation: "MultiCoreScheduler::run_cluster".to_string(),
                reason: format!(
                    "Expected 1..={} workloads for the 8-core CCD, received {}.",
                    NUM_PHYSICAL_CORES,
                    specs.len()
                ),
            });
        }

        // 1. Assign initial physical cores & seed registers/L1/L2 state on each core
        let mut occupied = [false; NUM_PHYSICAL_CORES];
        let mut runtimes: Vec<TaskRuntime> = Vec::with_capacity(specs.len());

        for (task_id, spec) in specs.iter().enumerate() {
            let assigned_core = match spec.initial_core {
                Some(idx) if idx < NUM_PHYSICAL_CORES && !occupied[idx] => idx,
                Some(idx) if idx >= NUM_PHYSICAL_CORES => {
                    return Err(ThermoSimError::UnsupportedHardwareOperation {
                        operation: "MultiCoreScheduler::run_cluster".to_string(),
                        reason: format!("Requested initial_core {} out of range 0..=7.", idx),
                    });
                }
                _ => (0..NUM_PHYSICAL_CORES)
                    .find(|&c| !occupied[c])
                    .ok_or_else(|| ThermoSimError::UnsupportedHardwareOperation {
                        operation: "MultiCoreScheduler::run_cluster".to_string(),
                        reason: "No free physical core available.".to_string(),
                    })?,
            };
            occupied[assigned_core] = true;

            let mut touched_l1 = BTreeSet::new();
            let mut touched_l2 = BTreeSet::new();
            {
                let core = &mut self.processor.cores[assigned_core];
                for (&line_idx, &word) in &spec.program.seeds.l1_lines {
                    core.memory
                        .l1
                        .write_line(line_idx, u64_to_bits512(word), Joules(1.0e-12))?;
                    touched_l1.insert(line_idx);
                }
                for (&line_idx, &word) in &spec.program.seeds.l2_lines {
                    core.memory.l2.write_line(line_idx, u64_to_bits512(word));
                    touched_l2.insert(line_idx);
                }
                for (&reg_idx, &word) in &spec.program.seeds.registers {
                    core.zmm_registers[reg_idx]
                        .write_bits(u64_to_bits512(word), Joules(1.0e-15))?;
                }
            }

            runtimes.push(TaskRuntime {
                task_id,
                name: spec.name.clone(),
                program: spec.program.clone(),
                initial_core: assigned_core,
                current_core: assigned_core,
                pc: 0,
                finished: false,
                completed_cycle: 0,
                retired_instructions: 0,
                exec_stall_remaining: 0,
                migration_stall_remaining: 0,
                cooldown_remaining: 0,
                migrations_count: 0,
                clock_phase: 0.0,
                pipeline_write_window: [None, None, None],
                branch_predictor_2bit: HashMap::new(),
                touched_l1_lines: touched_l1,
                touched_l2_lines: touched_l2,
            });
        }

        // 2. Global cycle-discrete simulation loop
        let nominal_tau = Seconds(1.0 / NOMINAL_CLOCK_HZ);
        let core_thermal_tau_s = self.config.core_thermal_tau_cycles / NOMINAL_CLOCK_HZ;

        let mut global_cycle = 0u64;
        let mut elapsed_time_s = 0.0_f64;
        let mut total_energy_j = 0.0_f64;
        let mut peak_power_w = 0.0_f64;
        let mut peak_temp_k = self.config.ambient_temp_k;
        let mut peak_vcache_k = self.config.ambient_temp_k;
        let mut min_vdd_v = NOMINAL_VDD_VOLTS;
        let mut min_freq_ghz = NOMINAL_CLOCK_HZ / 1.0e9;
        let mut total_migrations = 0u64;
        let mut total_migration_stall_cycles = 0u64;
        let mut total_dvfs_throttle_events = 0u64;
        let mut mesi_invalidations_broadcast = 0u64;
        let mut migrations: Vec<MigrationEvent> = Vec::new();
        let mut cycle_trace: Vec<ClusterCycleTelemetry> = Vec::new();

        while runtimes.iter().any(|t| !t.finished) {
            if global_cycle >= self.config.max_cycles {
                return Err(ThermoSimError::UnsupportedHardwareOperation {
                    operation: "MultiCoreScheduler::run_cluster".to_string(),
                    reason: format!(
                        "Cluster simulation exceeded max_cycles limit ({}).",
                        self.config.max_cycles
                    ),
                });
            }

            global_cycle += 1;
            elapsed_time_s += nominal_tau.0;

            let mut core_dynamic_energy = [0.0_f64; NUM_PHYSICAL_CORES];
            let mut core_is_actively_computing = [false; NUM_PHYSICAL_CORES];
            let mut fabric_energy_j = 0.0_f64;

            // Step each active task according to its assigned core's DVFS frequency ratio
            for task in &mut runtimes {
                if task.finished {
                    continue;
                }
                let core_idx = task.current_core;

                if task.migration_stall_remaining > 0 {
                    task.migration_stall_remaining -= 1;
                    total_migration_stall_cycles += 1;
                    // Context transfer flows over L3 / Infinity Fabric (~0.12 nJ/cycle), core ALU rests
                    fabric_energy_j += 1.2e-10;
                    continue;
                }

                core_is_actively_computing[core_idx] = true;

                // Fractional DVFS clock accumulator: throttled cores execute proportionally fewer ticks
                let freq_ratio =
                    (self.processor.cores[core_idx].f_clock.0 / NOMINAL_CLOCK_HZ).clamp(0.25, 1.0);
                task.clock_phase += freq_ratio;
                if task.clock_phase + 1.0e-12 < 1.0 {
                    continue;
                }
                task.clock_phase -= 1.0;

                if task.exec_stall_remaining > 0 {
                    task.exec_stall_remaining -= 1;
                    continue;
                }

                if task.pc >= task.program.program.instructions.len() {
                    task.finished = true;
                    task.completed_cycle = global_cycle;
                    continue;
                }

                let instr = task.program.program.instructions[task.pc].clone();
                if instr.opcode == ThermoOpcode::Halt {
                    task.finished = true;
                    task.completed_cycle = global_cycle;
                    continue;
                }

                let raw_stall = compute_raw_stall(&instr, &task.pipeline_write_window);
                let is_mispredicted = evaluate_branch_prediction(
                    &instr,
                    task.pc,
                    &self.processor.cores[core_idx],
                    &mut task.branch_predictor_2bit,
                );
                let latency =
                    instr.execution_latency_cycles_with_mispredict(is_mispredicted) + raw_stall;

                update_pipeline_window(&instr, &mut task.pipeline_write_window);

                let (instr_e, store_l1_idx) =
                    execute_instruction_on_core(&mut self.processor, core_idx, &instr)?;
                core_dynamic_energy[core_idx] += instr_e;

                if let Some(line_idx) = store_l1_idx {
                    task.touched_l1_lines.insert(line_idx);
                    mesi_invalidations_broadcast += 1;
                }

                task.exec_stall_remaining = latency.saturating_sub(1);
                task.retired_instructions += 1;

                // Advance PC
                match &instr.opcode {
                    ThermoOpcode::Jnz { reg, target_pc } => {
                        let taken = self.processor.cores[core_idx].zmm_registers[*reg]
                            .bits
                            .iter()
                            .any(|&b| b);
                        if taken {
                            task.pc = *target_pc;
                        } else {
                            task.pc += 1;
                        }
                    }
                    _ => {
                        task.pc += 1;
                    }
                }
            }

            // Compute per-core instantaneous power & aggregate package energy
            let mut core_powers = [Watts(0.0); NUM_PHYSICAL_CORES];
            let mut electrical_cpu_power_w = 0.0_f64;
            let mut package_power_w = 0.0_f64;
            let mut cycle_energy_j = fabric_energy_j;

            for i in 0..NUM_PHYSICAL_CORES {
                let static_w = self.processor.cores[i]
                    .calculate_core_static_leakage_power()
                    .0;
                let dyn_w = core_dynamic_energy[i] / nominal_tau.0;
                electrical_cpu_power_w += static_w + dyn_w;

                // Sustained thermal stress load scales physically as P = C * V^2 * f
                let stress_w = if core_is_actively_computing[i] {
                    let v_ratio = self.processor.cores[i].v_dd.0 / NOMINAL_VDD_VOLTS;
                    let f_ratio = self.processor.cores[i].f_clock.0 / NOMINAL_CLOCK_HZ;
                    (self.config.thermal_stress_watts_per_active_core * v_ratio * v_ratio * f_ratio)
                        .clamp(0.0, 220.0)
                } else {
                    0.0
                };

                let total_core_w = static_w + dyn_w + stress_w;
                core_powers[i] = Watts(total_core_w);
                package_power_w += total_core_w;
                cycle_energy_j += (static_w + stress_w) * nominal_tau.0 + core_dynamic_energy[i];
            }

            let vcache_w = Watts(
                0.8 + 0.04
                    * core_is_actively_computing.iter().filter(|&&a| a).count() as f64
                    * self.config.thermal_stress_watts_per_active_core
                    * 0.05
                    + (fabric_energy_j / nominal_tau.0).min(4.0),
            );
            package_power_w += vcache_w.0;
            cycle_energy_j += vcache_w.0 * nominal_tau.0;
            total_energy_j += cycle_energy_j;
            self.processor.aggregate_energy_joules += cycle_energy_j;
            self.processor.total_executed_cycles = global_cycle;

            // Couple PDN voltage droop rail to real electrical CPU switching + leakage current
            // (consistent with single-core ClockCycleEngine; sustained thermal_stress_watts models steady-state die heat)
            let mean_vdd = self.processor.cores.iter().map(|c| c.v_dd.0).sum::<f64>()
                / (NUM_PHYSICAL_CORES as f64);
            self.pdn.nominal_v_dd = Volts(mean_vdd);
            let target_current_a = 5.0 + (electrical_cpu_power_w / mean_vdd.max(0.1));
            let rc_alpha = (nominal_tau.0 / 20.0e-9).min(1.0);
            let filtered_current = self.pdn.last_current_draw
                + (target_current_a - self.pdn.last_current_draw) * rc_alpha;
            let vdd_effective = self
                .pdn
                .evaluate_voltage_droop(filtered_current, nominal_tau)?;

            // Step 2x4 CCD transient RC silicon thermal mesh + 3D V-Cache vertical stack
            let peak_die_k = self.cooling.step_2d_ccd_transient_rc(
                &core_powers,
                vcache_w,
                Kelvin(self.config.ambient_temp_k),
                nominal_tau,
                core_thermal_tau_s,
            );

            let mut core_temps_k = [self.config.ambient_temp_k; NUM_PHYSICAL_CORES];
            for i in 0..NUM_PHYSICAL_CORES {
                let t = self.cooling.die_heatmap.core_temperatures[i];
                self.processor.cores[i].temp = t;
                core_temps_k[i] = t.0;
            }
            let vcache_temp_k = self.cooling.die_heatmap.vcache_temperature.0;

            // Thermal-aware thread migration pass
            let mut migrated_away_this_cycle = [false; NUM_PHYSICAL_CORES];
            let mut did_migrate_this_cycle = false;
            if let MigrationPolicy::ThermalAware {
                threshold_k,
                min_delta_k,
                cooldown_cycles,
                context_transfer_cycles,
            } = self.config.policy
            {
                for task in &mut runtimes {
                    if task.cooldown_remaining > 0 {
                        task.cooldown_remaining -= 1;
                    }
                }

                // Determine hot candidate tasks (sorted hottest core first for deterministic priority)
                let mut candidates: Vec<(usize, f64)> = runtimes
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| {
                        !t.finished
                            && t.migration_stall_remaining == 0
                            && t.cooldown_remaining == 0
                            && core_temps_k[t.current_core] >= threshold_k
                    })
                    .map(|(idx, t)| (idx, core_temps_k[t.current_core]))
                    .collect();
                candidates.sort_by(|a, b| b.1.total_cmp(&a.1));

                for (rt_idx, src_temp) in candidates {
                    // Recompute currently occupied cores after any earlier migration this cycle
                    let mut busy = [false; NUM_PHYSICAL_CORES];
                    for t in &runtimes {
                        if !t.finished {
                            busy[t.current_core] = true;
                        }
                    }

                    // Select the coolest idle core on the 2x4 CCD
                    let best_idle = (0..NUM_PHYSICAL_CORES)
                        .filter(|&c| !busy[c])
                        .min_by(|&a, &b| core_temps_k[a].total_cmp(&core_temps_k[b]));

                    if let Some(dest_core) = best_idle {
                        let dest_temp = core_temps_k[dest_core];
                        if src_temp - dest_temp >= min_delta_k {
                            let from_core = runtimes[rt_idx].current_core;

                            // Transfer full architectural state: 8x512-bit ZMM registers + touched L1/L2 lines
                            transfer_architectural_state(
                                &mut self.processor,
                                from_core,
                                dest_core,
                                &runtimes[rt_idx].touched_l1_lines,
                                &runtimes[rt_idx].touched_l2_lines,
                            )?;
                            mesi_invalidations_broadcast +=
                                runtimes[rt_idx].touched_l1_lines.len() as u64;

                            // Account for L3 / Infinity-Fabric context-transfer energy (1.5 pJ / byte)
                            let transferred_bytes =
                                512 + runtimes[rt_idx].touched_l1_lines.len() * 64;
                            let transfer_energy_j = (transferred_bytes as f64) * 1.5e-12;
                            total_energy_j += transfer_energy_j;
                            self.processor.aggregate_energy_joules += transfer_energy_j;

                            runtimes[rt_idx].current_core = dest_core;
                            runtimes[rt_idx].migration_stall_remaining = context_transfer_cycles;
                            runtimes[rt_idx].cooldown_remaining = cooldown_cycles;
                            runtimes[rt_idx].migrations_count += 1;

                            total_migrations += 1;
                            migrated_away_this_cycle[from_core] = true;
                            did_migrate_this_cycle = true;

                            migrations.push(MigrationEvent {
                                cycle: global_cycle,
                                task_id: runtimes[rt_idx].task_id,
                                task_name: runtimes[rt_idx].name.clone(),
                                from_core,
                                to_core: dest_core,
                                source_temp_k: src_temp,
                                dest_temp_k: dest_temp,
                                transfer_penalty_cycles: context_transfer_cycles,
                            });
                        }
                    }
                }
            }

            // Per-core closed-loop DVFS throttling (fallback when pinned or all cores busy/hot)
            // + thermal recovery on cool cores
            let mut dvfs_mask = 0u8;
            let mut core_assignments = [None; NUM_PHYSICAL_CORES];
            for t in &runtimes {
                if !t.finished {
                    core_assignments[t.current_core] = Some(t.task_id);
                }
            }

            let mut core_freqs_ghz = [0.0_f64; NUM_PHYSICAL_CORES];
            for i in 0..NUM_PHYSICAL_CORES {
                let is_occupied = core_assignments[i].is_some();
                if is_occupied
                    && !migrated_away_this_cycle[i]
                    && core_temps_k[i] >= self.config.dvfs_throttle_threshold_k
                {
                    dvfs_mask |= 1u8 << i;
                    total_dvfs_throttle_events += 1;
                    let excess_k =
                        (core_temps_k[i] - self.config.dvfs_throttle_threshold_k).max(0.5);
                    let scale = (1.0 - 0.025 * excess_k).clamp(0.45, 0.96);
                    let new_f = Hertz((self.processor.cores[i].f_clock.0 * scale).max(1.80e9));
                    let new_v =
                        Volts((self.processor.cores[i].v_dd.0 * (0.85 + 0.15 * scale)).max(0.98));
                    self.processor.cores[i].set_dvfs(new_f, new_v);
                } else if core_temps_k[i] < self.config.dvfs_throttle_threshold_k - 4.0
                    && self.processor.cores[i].f_clock.0 < NOMINAL_CLOCK_HZ
                {
                    let rec_f =
                        Hertz((self.processor.cores[i].f_clock.0 * 1.03).min(NOMINAL_CLOCK_HZ));
                    let rec_v =
                        Volts((self.processor.cores[i].v_dd.0 * 1.01).min(NOMINAL_VDD_VOLTS));
                    self.processor.cores[i].set_dvfs(rec_f, rec_v);
                }
                let f_ghz = self.processor.cores[i].f_clock.0 / 1.0e9;
                core_freqs_ghz[i] = f_ghz;
                min_freq_ghz = min_freq_ghz.min(f_ghz);
            }

            peak_power_w = peak_power_w.max(package_power_w);
            peak_temp_k = peak_temp_k.max(peak_die_k.0);
            peak_vcache_k = peak_vcache_k.max(vcache_temp_k);
            min_vdd_v = min_vdd_v.min(vdd_effective.0);

            let active_task_count = runtimes.iter().filter(|t| !t.finished).count();
            let all_done = active_task_count == 0;
            let should_record = cycle_trace.len() < 1024
                || did_migrate_this_cycle
                || all_done
                || global_cycle.is_multiple_of(8);

            if should_record {
                cycle_trace.push(ClusterCycleTelemetry {
                    cycle: global_cycle,
                    elapsed_time_ps: elapsed_time_s * 1.0e12,
                    active_task_count,
                    core_assignments,
                    core_temperatures_k: core_temps_k,
                    core_freqs_ghz,
                    vcache_temperature_k: vcache_temp_k,
                    coolant_temperature_k: self.cooling.coolant_temp.0,
                    peak_die_temp_k: peak_die_k.0,
                    package_power_watts: package_power_w,
                    vdd_effective_volts: vdd_effective.0,
                    dvfs_throttled_cores_mask: dvfs_mask,
                    migrations_cumulative: total_migrations,
                });
            }
        }

        // 3. Collect final architectural state for each completed task
        let mut tasks_out = Vec::with_capacity(runtimes.len());
        for t in &runtimes {
            let core = &self.processor.cores[t.current_core];
            let mut final_regs = [0u64; 8];
            for (r, slot) in final_regs.iter_mut().enumerate() {
                *slot = bits512_to_u64(&core.zmm_registers[r].bits);
            }
            let mut final_l1 = BTreeMap::new();
            for &line_idx in &t.touched_l1_lines {
                if let Ok((bits, _)) =
                    core.memory
                        .l1
                        .read_line(line_idx, Seconds(1.0e-8), core.f_clock)
                {
                    final_l1.insert(line_idx, bits512_to_u64(&bits));
                }
            }
            tasks_out.push(TaskCompletionSummary {
                task_id: t.task_id,
                task_name: t.name.clone(),
                initial_core: t.initial_core,
                final_core: t.current_core,
                retired_instructions: t.retired_instructions,
                completed_cycle: t.completed_cycle,
                migrations_count: t.migrations_count,
                final_registers_u64: final_regs,
                final_l1_lines_u64: final_l1,
            });
        }

        let avg_power = if elapsed_time_s > 0.0 {
            total_energy_j / elapsed_time_s
        } else {
            0.0
        };
        let mut final_core_temps_k = [self.config.ambient_temp_k; NUM_PHYSICAL_CORES];
        for (i, slot) in final_core_temps_k.iter_mut().enumerate() {
            *slot = self.cooling.die_heatmap.core_temperatures[i].0;
        }

        Ok(ClusterExecutionReport {
            policy_label: self.config.policy.label().to_string(),
            total_cycles: global_cycle,
            total_elapsed_time_ns: elapsed_time_s * 1.0e9,
            total_energy_joules: total_energy_j,
            average_power_watts: avg_power,
            peak_power_watts: peak_power_w,
            peak_temperature_k: peak_temp_k,
            peak_vcache_temp_k: peak_vcache_k,
            min_vdd_supply_volts: min_vdd_v,
            min_freq_ghz,
            total_migrations,
            total_migration_stall_cycles,
            total_dvfs_throttle_events,
            mesi_invalidations_broadcast,
            final_core_temps_k,
            tasks: tasks_out,
            migrations,
            cycle_trace,
        })
    }

    /// Run a head-to-head A/B comparison of `StaticPinned` vs. `ThermalAware` on identical workloads
    /// and verify 100% bit-exact register & L1 cache architectural parity across both runs.
    pub fn compare_static_vs_thermal_aware(
        specs: &[ClusterTaskSpec],
        base_config: ClusterConfig,
    ) -> Result<ClusterComparisonReport, ThermoSimError> {
        let mut static_cfg = base_config.clone();
        static_cfg.policy = MigrationPolicy::StaticPinned;
        let mut static_sched = MultiCoreScheduler::new(static_cfg);
        let static_pinned = static_sched.run_cluster(specs)?;

        let mut thermal_cfg = base_config;
        if matches!(thermal_cfg.policy, MigrationPolicy::StaticPinned) {
            thermal_cfg.policy = MigrationPolicy::default_thermal_aware();
        }
        let mut thermal_sched = MultiCoreScheduler::new(thermal_cfg);
        let thermal_aware = thermal_sched.run_cluster(specs)?;

        let bit_exact = static_pinned.tasks.len() == thermal_aware.tasks.len()
            && static_pinned
                .tasks
                .iter()
                .zip(thermal_aware.tasks.iter())
                .all(|(a, b)| {
                    a.final_registers_u64 == b.final_registers_u64
                        && a.final_l1_lines_u64 == b.final_l1_lines_u64
                        && a.retired_instructions == b.retired_instructions
                });

        let peak_temp_reduction_k =
            static_pinned.peak_temperature_k - thermal_aware.peak_temperature_k;
        let dvfs_throttle_reduction = (static_pinned.total_dvfs_throttle_events as i64)
            - (thermal_aware.total_dvfs_throttle_events as i64);

        Ok(ClusterComparisonReport {
            static_pinned,
            thermal_aware,
            peak_temp_reduction_k,
            dvfs_throttle_reduction,
            bit_exact_architectural_parity: bit_exact,
        })
    }
}

fn transfer_architectural_state(
    processor: &mut MultiCoreProcessor7800X3D,
    from_core: usize,
    to_core: usize,
    touched_l1: &BTreeSet<usize>,
    touched_l2: &BTreeSet<usize>,
) -> Result<(), ThermoSimError> {
    // 1. Copy 8x 512-bit ZMM registers
    let mut regs = [[false; 512]; 8];
    for (r, slot) in regs.iter_mut().enumerate() {
        *slot = processor.cores[from_core].zmm_registers[r].bits;
    }
    for (r, bits) in regs.into_iter().enumerate() {
        processor.cores[to_core].zmm_registers[r].write_bits(bits, Joules(1.0e-15))?;
    }

    // 2. Copy active L1 cache lines via L3/Infinity-Fabric & broadcast MESI invalidation
    let src_f = processor.cores[from_core].f_clock;
    let mut l1_payloads = Vec::with_capacity(touched_l1.len());
    for &idx in touched_l1 {
        let (bits, _) =
            processor.cores[from_core]
                .memory
                .l1
                .read_line(idx, Seconds(1.0e-8), src_f)?;
        l1_payloads.push((idx, bits));
    }
    for (idx, bits) in l1_payloads {
        processor.cores[to_core]
            .memory
            .l1
            .write_line(idx, bits, Joules(1.0e-12))?;
        processor.broadcast_invalidation(to_core, idx);
    }

    // 3. Copy seeded L2 lines if any
    let mut l2_payloads = Vec::with_capacity(touched_l2.len());
    for &idx in touched_l2 {
        if let Some(&bits) = processor.cores[from_core].memory.l2.storage.get(&idx) {
            l2_payloads.push((idx, bits));
        }
    }
    for (idx, bits) in l2_payloads {
        processor.cores[to_core].memory.l2.write_line(idx, bits);
    }

    Ok(())
}

fn compute_raw_stall(instr: &ThermoInstruction, window: &[Option<usize>; 3]) -> u64 {
    match &instr.opcode {
        ThermoOpcode::VecAnd {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecXor {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecOr {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecAdd32 {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecSub32 {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::StoreL1Ind {
            src_reg: src1_reg,
            addr_reg: src2_reg,
        } => {
            let r1 = Some(*src1_reg);
            let r2 = Some(*src2_reg);
            if window[0].is_some() && (window[0] == r1 || window[0] == r2) {
                2
            } else if window[1].is_some() && (window[1] == r1 || window[1] == r2) {
                1
            } else {
                0
            }
        }
        ThermoOpcode::VecRotl32 { src_reg, .. }
        | ThermoOpcode::VecRotr32 { src_reg, .. }
        | ThermoOpcode::VecSll { src_reg, .. }
        | ThermoOpcode::VecSrl { src_reg, .. }
        | ThermoOpcode::LoadL1Ind {
            addr_reg: src_reg, ..
        }
        | ThermoOpcode::StoreL1 { src_reg, .. }
        | ThermoOpcode::Jnz { reg: src_reg, .. } => {
            let r = Some(*src_reg);
            if window[0].is_some() && window[0] == r {
                2
            } else if window[1].is_some() && window[1] == r {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

fn evaluate_branch_prediction(
    instr: &ThermoInstruction,
    current_pc: usize,
    core: &crate::engine::core_module::CoreModule7800X3D,
    btb: &mut HashMap<usize, u8>,
) -> bool {
    match &instr.opcode {
        ThermoOpcode::Jnz { reg, target_pc } => {
            let branch_taken = core.zmm_registers[*reg].bits.iter().any(|&b| b);
            let state = btb
                .entry(current_pc)
                .or_insert_with(|| if *target_pc <= current_pc { 2 } else { 1 });
            let predict_taken = *state >= 2;
            if branch_taken {
                *state = (*state + 1).min(3);
            } else {
                *state = state.saturating_sub(1);
            }
            branch_taken != predict_taken
        }
        _ => false,
    }
}

fn update_pipeline_window(instr: &ThermoInstruction, window: &mut [Option<usize>; 3]) {
    let next_dest = match &instr.opcode {
        ThermoOpcode::VecAnd { dest_reg, .. }
        | ThermoOpcode::VecXor { dest_reg, .. }
        | ThermoOpcode::VecOr { dest_reg, .. }
        | ThermoOpcode::VecAdd32 { dest_reg, .. }
        | ThermoOpcode::VecSub32 { dest_reg, .. }
        | ThermoOpcode::Movi { dest_reg, .. }
        | ThermoOpcode::VecRotl32 { dest_reg, .. }
        | ThermoOpcode::VecRotr32 { dest_reg, .. }
        | ThermoOpcode::VecSll { dest_reg, .. }
        | ThermoOpcode::VecSrl { dest_reg, .. }
        | ThermoOpcode::VecBlend { dest_reg, .. }
        | ThermoOpcode::VecFma { dest_reg, .. }
        | ThermoOpcode::LoadL1 { dest_reg, .. }
        | ThermoOpcode::LoadL1Ind { dest_reg, .. }
        | ThermoOpcode::LoadL2 { dest_reg, .. }
        | ThermoOpcode::LoadL3 { dest_reg, .. } => Some(*dest_reg),
        _ => None,
    };
    window[2] = window[1];
    window[1] = window[0];
    window[0] = next_dest;
}

/// Execute one instruction on `processor.cores[core_idx]`.
/// Returns `(dynamic_energy_joules, optional_l1_line_stored)`.
fn execute_instruction_on_core(
    processor: &mut MultiCoreProcessor7800X3D,
    core_idx: usize,
    instr: &ThermoInstruction,
) -> Result<(f64, Option<usize>), ThermoSimError> {
    let mut e_dyn = 0.0_f64;
    let mut stored_l1 = None;

    match instr.opcode.clone() {
        ThermoOpcode::VecAnd {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let (res, e, _) = core.alu.execute_vpand(&r1, &r2, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecXor {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let (res, e, _) = core.alu.execute_vpxor(&r1, &r2, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecOr {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let (res, e, _) = core.alu.execute_vpor(&r1, &r2, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecSll {
            dest_reg,
            src_reg,
            shift_bits,
        } => {
            let core = &mut processor.cores[core_idx];
            let r = core.zmm_registers[src_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpsll(&r, shift_bits, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecSrl {
            dest_reg,
            src_reg,
            shift_bits,
        } => {
            let core = &mut processor.cores[core_idx];
            let r = core.zmm_registers[src_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpsrl(&r, shift_bits, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecFma {
            dest_reg,
            src1_reg,
            src2_reg,
            src3_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let r3 = core.zmm_registers[src3_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpfma(&r1, &r2, &r3, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecBlend {
            dest_reg,
            src1_reg,
            src2_reg,
            mask_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let rm = core.zmm_registers[mask_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpblend(&r1, &r2, &rm, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecAdd32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpadd32(&r1, &r2, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecSub32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            let core = &mut processor.cores[core_idx];
            let r1 = core.zmm_registers[src1_reg].clone();
            let r2 = core.zmm_registers[src2_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpsub32(&r1, &r2, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecRotl32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => {
            let core = &mut processor.cores[core_idx];
            let r = core.zmm_registers[src_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vprol32(&r, rot_bits, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::VecRotr32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => {
            let core = &mut processor.cores[core_idx];
            let r = core.zmm_registers[src_reg].clone();
            let (res, e, _) = core
                .alu
                .execute_vpror32(&r, rot_bits, core.v_dd, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::Movi { dest_reg, imm16 } => {
            let core = &mut processor.cores[core_idx];
            let (res, e, _) = core.alu.execute_movi(imm16, core.temp, core.f_clock)?;
            core.zmm_registers[dest_reg] = res;
            e_dyn += e.0;
        }
        ThermoOpcode::LoadL1 {
            dest_reg,
            cache_line_idx,
        } => {
            let core = &mut processor.cores[core_idx];
            let f_clock = core.f_clock;
            let (data, _, e) = core.memory.fetch_line(
                cache_line_idx,
                0,
                0,
                false,
                false,
                Seconds(1.0e-8),
                f_clock,
            )?;
            let _ = core.zmm_registers[dest_reg].write_bits(data, Joules(1.0e-15));
            e_dyn += e.0 + 1.0e-15;
        }
        ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => {
            let core = &mut processor.cores[core_idx];
            let idx = (bits512_to_u64(&core.zmm_registers[addr_reg].bits) & 0x7F) as usize;
            let f_clock = core.f_clock;
            let (data, _, e) =
                core.memory
                    .fetch_line(idx, 0, 0, false, false, Seconds(1.0e-8), f_clock)?;
            let _ = core.zmm_registers[dest_reg].write_bits(data, Joules(1.0e-15));
            e_dyn += e.0 + 1.0e-15;
        }
        ThermoOpcode::LoadL2 {
            dest_reg,
            cache_line_idx,
        } => {
            let core = &mut processor.cores[core_idx];
            let f_clock = core.f_clock;
            let (data, _, e) = core.memory.fetch_line(
                cache_line_idx,
                cache_line_idx,
                0,
                true,
                false,
                Seconds(1.0e-8),
                f_clock,
            )?;
            let _ = core.zmm_registers[dest_reg].write_bits(data, Joules(1.0e-15));
            e_dyn += e.0 + 1.0e-15;
        }
        ThermoOpcode::LoadL3 {
            dest_reg,
            cache_line_idx,
        } => {
            let core = &mut processor.cores[core_idx];
            let f_clock = core.f_clock;
            let (data, _, e) = core.memory.fetch_line(
                cache_line_idx,
                cache_line_idx,
                cache_line_idx,
                true,
                true,
                Seconds(1.0e-8),
                f_clock,
            )?;
            let _ = core.zmm_registers[dest_reg].write_bits(data, Joules(1.0e-15));
            e_dyn += e.0 + 1.0e-15;
        }
        ThermoOpcode::StoreL1 {
            src_reg,
            cache_line_idx,
        } => {
            let data = processor.cores[core_idx].zmm_registers[src_reg].bits;
            let _ = processor.cores[core_idx].memory.l1.write_line(
                cache_line_idx,
                data,
                Joules(1.0e-15),
            );
            processor.broadcast_invalidation(core_idx, cache_line_idx);
            e_dyn += 1.0e-15;
            stored_l1 = Some(cache_line_idx);
        }
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
            let idx = (bits512_to_u64(&processor.cores[core_idx].zmm_registers[addr_reg].bits)
                & 0x7F) as usize;
            let data = processor.cores[core_idx].zmm_registers[src_reg].bits;
            let _ = processor.cores[core_idx]
                .memory
                .l1
                .write_line(idx, data, Joules(1.0e-15));
            processor.broadcast_invalidation(core_idx, idx);
            e_dyn += 1.0e-15;
            stored_l1 = Some(idx);
        }
        ThermoOpcode::Jnz { .. }
        | ThermoOpcode::Nop
        | ThermoOpcode::Lfence
        | ThermoOpcode::Halt => {}
        other => {
            return Err(ThermoSimError::UnsupportedHardwareOperation {
                operation: format!("MultiCoreScheduler::{:?}", other),
                reason: "Off-core peripheral opcodes are only supported in single-core ClockCycleEngine.".to_string(),
            });
        }
    }

    Ok((e_dyn, stored_l1))
}
