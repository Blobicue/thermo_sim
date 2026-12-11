//! Hardware-Faithful Dual-Core MESI Snooping Coherence Bus Simulator (`mesi_bus`)
//!
//! Mirrors `artifacts/foundry/mesi_coherence_ctrl.v`, `artifacts/foundry/thermo_cluster_soc.v`,
//! and `formal_lean/FormalLean.lean` (`mesiStep` / `SwmrInvariant` / `DataCoherent`) 1-for-1
//! so both native Rust tests and the zero-dependency browser WASM playground can execute
//! shared-memory dual-core `.thermo` programs and inspect every live MESI state transition.

use crate::components::l2_l3_cache::MesiState;
use crate::engine::isa::ThermoOpcode;
use crate::engine::thermo_asm::{AssembledThermoProgram, bits512_to_u64, u64_to_bits512};
use crate::types::errors::ThermoSimError;
use std::collections::BTreeMap;

/// Shared coherent L1 address window `[96..128)` backed by 32-line Shared L2 SRAM.
pub const COHERENT_BASE_ADDR: usize = 96;
pub const COHERENT_LINE_COUNT: usize = 32;

/// Single snooping-bus transaction recorded by the hardware MESI controller.
#[derive(Debug, Clone)]
pub struct MesiBusEvent {
    pub cycle: u64,
    pub core_id: usize,
    pub line_addr: usize,
    pub action: String,
    pub prev_c0: MesiState,
    pub prev_c1: MesiState,
    pub next_c0: MesiState,
    pub next_c1: MesiState,
    pub data_u64: u64,
    pub invalidation: bool,
    pub intervention: bool,
    pub swmr_ok: bool,
}

/// Snapshot of one coherent cache line across Core 0, Core 1, and Shared L2 SRAM.
#[derive(Debug, Clone)]
pub struct CoherentLineSnapshot {
    pub line_addr: usize,
    pub c0_state: MesiState,
    pub c1_state: MesiState,
    pub c0_data_u64: u64,
    pub c1_data_u64: u64,
    pub l2_data_u64: u64,
    pub swmr_ok: bool,
}

/// Complete execution report from a dual-core coherent MESI SoC run.
#[derive(Debug, Clone)]
pub struct DualCoreMesiReport {
    pub total_cycles: u64,
    pub core0_retired: usize,
    pub core1_retired: usize,
    pub core0_mem_stalls: u64,
    pub core1_mem_stalls: u64,
    pub mesi_bus_txns: u64,
    pub mesi_invalidations: u64,
    pub mesi_interventions: u64,
    pub swmr_violations: u64,
    pub core0_final_regs: [u64; 8],
    pub core1_final_regs: [u64; 8],
    pub coherent_lines: Vec<CoherentLineSnapshot>,
    pub events: Vec<MesiBusEvent>,
}

/// Check the formal Single-Writer / Multiple-Reader (SWMR) invariant matching Lean 4 & Yosys SAT.
pub fn swmr_holds(s0: MesiState, s1: MesiState) -> bool {
    let c0_excl = matches!(s0, MesiState::Modified | MesiState::Exclusive);
    let c1_excl = matches!(s1, MesiState::Modified | MesiState::Exclusive);
    !(c0_excl && s1 != MesiState::Invalid) && !(c1_excl && s0 != MesiState::Invalid)
}

pub fn mesi_state_code(s: MesiState) -> &'static str {
    match s {
        MesiState::Invalid => "I",
        MesiState::Shared => "S",
        MesiState::Exclusive => "E",
        MesiState::Modified => "M",
    }
}

struct CoreTileState {
    regs: [u64; 8],
    l1: [u64; 128],
    pc: usize,
    halted: bool,
    retired: usize,
    mem_stalls: u64,
}

impl CoreTileState {
    fn from_program(prog: &AssembledThermoProgram) -> Self {
        let mut regs = [0u64; 8];
        let mut l1 = [0u64; 128];
        for (&r, &v) in &prog.seeds.registers {
            if r < 8 {
                regs[r] = v;
            }
        }
        for (&idx, &v) in &prog.seeds.l1_lines {
            if idx < COHERENT_BASE_ADDR {
                l1[idx] = v;
            }
        }
        Self {
            regs,
            l1,
            pc: 0,
            halted: false,
            retired: 0,
            mem_stalls: 0,
        }
    }
}

/// Run two `.thermo` programs concurrently on the hardware-faithful dual-core MESI SoC model.
pub fn run_dual_core_mesi_soc(
    core0_prog: &AssembledThermoProgram,
    core1_prog: &AssembledThermoProgram,
    l2_seeds: &BTreeMap<usize, u64>,
    max_cycles: u64,
) -> Result<DualCoreMesiReport, ThermoSimError> {
    let mut c0 = CoreTileState::from_program(core0_prog);
    let mut c1 = CoreTileState::from_program(core1_prog);

    let mut l2 = [0u64; COHERENT_LINE_COUNT];
    for (&off, &val) in l2_seeds {
        if off < COHERENT_LINE_COUNT {
            l2[off] = val;
        }
    }
    for (&idx, &val) in &core0_prog.seeds.l1_lines {
        if (COHERENT_BASE_ADDR..COHERENT_BASE_ADDR + COHERENT_LINE_COUNT).contains(&idx) {
            l2[idx - COHERENT_BASE_ADDR] = val;
        }
    }
    for (&idx, &val) in &core1_prog.seeds.l1_lines {
        if (COHERENT_BASE_ADDR..COHERENT_BASE_ADDR + COHERENT_LINE_COUNT).contains(&idx) {
            l2[idx - COHERENT_BASE_ADDR] = val;
        }
    }

    let mut st0 = [MesiState::Invalid; COHERENT_LINE_COUNT];
    let mut st1 = [MesiState::Invalid; COHERENT_LINE_COUNT];
    let mut prio_core1 = false;
    let mut touched = [false; COHERENT_LINE_COUNT];

    let mut cycle = 0u64;
    let mut bus_txns = 0u64;
    let mut invalidations = 0u64;
    let mut interventions = 0u64;
    let mut swmr_violations = 0u64;
    let mut events = Vec::new();

    while !(c0.halted && c1.halted) {
        if cycle >= max_cycles {
            return Err(ThermoSimError::UnsupportedHardwareOperation {
                operation: "run_dual_core_mesi_soc".to_string(),
                reason: format!(
                    "Dual-core MESI simulation exceeded max_cycles ({}) — check spin-lock condition.",
                    max_cycles
                ),
            });
        }
        cycle += 1;

        // Inspect each core's next instruction to determine bus coherence requests
        let req0 = inspect_coherent_request(&c0, core0_prog, &st0);
        let req1 = inspect_coherent_request(&c1, core1_prog, &st1);

        // Fair 2-way round-robin bus arbitration matching `mesi_coherence_ctrl.v`
        let (grant0, grant1) = match (req0.is_some(), req1.is_some()) {
            (true, false) => (true, false),
            (false, true) => (false, true),
            (true, true) => {
                let g = if prio_core1 {
                    (false, true)
                } else {
                    (true, false)
                };
                prio_core1 = !prio_core1;
                g
            }
            (false, false) => (false, false),
        };

        // Process winning bus coherence transaction BEFORE cores retire this cycle
        if grant0 && let Some((is_wr, addr, wval)) = req0 {
            let off = addr - COHERENT_BASE_ADDR;
            touched[off] = true;
            let (p0, p1) = (st0[off], st1[off]);
            let mut inv = false;
            let mut interv = false;
            let action: &str;
            let data_word: u64;

            if is_wr {
                // Core 0 BusRdX (Write-Invalidate)
                st0[off] = MesiState::Modified;
                st1[off] = MesiState::Invalid;
                c0.l1[addr] = wval;
                inv = p1 != MesiState::Invalid;
                action = if inv {
                    "C0 BusRdX (Inv C1)"
                } else {
                    "C0 BusRdX (Wr->M)"
                };
                data_word = wval;
            } else {
                // Core 0 BusRd (Read Miss)
                match p1 {
                    MesiState::Modified => {
                        let dirty = c1.l1[addr];
                        l2[off] = dirty;
                        c0.l1[addr] = dirty;
                        st0[off] = MesiState::Shared;
                        st1[off] = MesiState::Shared;
                        interv = true;
                        action = "C0 BusRd (M->S Interv)";
                        data_word = dirty;
                    }
                    MesiState::Exclusive | MesiState::Shared => {
                        c0.l1[addr] = l2[off];
                        st0[off] = MesiState::Shared;
                        st1[off] = MesiState::Shared;
                        action = "C0 BusRd (Fill->S)";
                        data_word = l2[off];
                    }
                    MesiState::Invalid => {
                        c0.l1[addr] = l2[off];
                        st0[off] = MesiState::Exclusive;
                        action = "C0 BusRd (Fill->E)";
                        data_word = l2[off];
                    }
                }
            }

            let ok = swmr_holds(st0[off], st1[off]);
            bus_txns += 1;
            if inv {
                invalidations += 1;
            }
            if interv {
                interventions += 1;
            }
            if !ok {
                swmr_violations += 1;
            }
            if events.len() < 256 {
                events.push(MesiBusEvent {
                    cycle,
                    core_id: 0,
                    line_addr: addr,
                    action: action.to_string(),
                    prev_c0: p0,
                    prev_c1: p1,
                    next_c0: st0[off],
                    next_c1: st1[off],
                    data_u64: data_word,
                    invalidation: inv,
                    intervention: interv,
                    swmr_ok: ok,
                });
            }
        } else if grant1 && let Some((is_wr, addr, wval)) = req1 {
            let off = addr - COHERENT_BASE_ADDR;
            touched[off] = true;
            let (p0, p1) = (st0[off], st1[off]);
            let mut inv = false;
            let mut interv = false;
            let action: &str;
            let data_word: u64;

            if is_wr {
                st1[off] = MesiState::Modified;
                st0[off] = MesiState::Invalid;
                c1.l1[addr] = wval;
                inv = p0 != MesiState::Invalid;
                action = if inv {
                    "C1 BusRdX (Inv C0)"
                } else {
                    "C1 BusRdX (Wr->M)"
                };
                data_word = wval;
            } else {
                match p0 {
                    MesiState::Modified => {
                        let dirty = c0.l1[addr];
                        l2[off] = dirty;
                        c1.l1[addr] = dirty;
                        st0[off] = MesiState::Shared;
                        st1[off] = MesiState::Shared;
                        interv = true;
                        action = "C1 BusRd (M->S Interv)";
                        data_word = dirty;
                    }
                    MesiState::Exclusive | MesiState::Shared => {
                        c1.l1[addr] = l2[off];
                        st0[off] = MesiState::Shared;
                        st1[off] = MesiState::Shared;
                        action = "C1 BusRd (Fill->S)";
                        data_word = l2[off];
                    }
                    MesiState::Invalid => {
                        c1.l1[addr] = l2[off];
                        st1[off] = MesiState::Exclusive;
                        action = "C1 BusRd (Fill->E)";
                        data_word = l2[off];
                    }
                }
            }

            let ok = swmr_holds(st0[off], st1[off]);
            bus_txns += 1;
            if inv {
                invalidations += 1;
            }
            if interv {
                interventions += 1;
            }
            if !ok {
                swmr_violations += 1;
            }
            if events.len() < 256 {
                events.push(MesiBusEvent {
                    cycle,
                    core_id: 1,
                    line_addr: addr,
                    action: action.to_string(),
                    prev_c0: p0,
                    prev_c1: p1,
                    next_c0: st0[off],
                    next_c1: st1[off],
                    data_u64: data_word,
                    invalidation: inv,
                    intervention: interv,
                    swmr_ok: ok,
                });
            }
        }

        // Step Core 0 & Core 1:
        // - Read miss stalls 1 cycle for L1 fill (retires next cycle once state != I)
        // - Write stalls only if bus arbitration denied this cycle
        let c0_stalled = match req0 {
            Some((false, _, _)) => true,
            Some((true, _, _)) => !grant0,
            None => false,
        };
        let c1_stalled = match req1 {
            Some((false, _, _)) => true,
            Some((true, _, _)) => !grant1,
            None => false,
        };

        if !c0.halted {
            if c0_stalled {
                c0.mem_stalls += 1;
            } else {
                step_core_tile(&mut c0, core0_prog);
            }
        }
        if !c1.halted {
            if c1_stalled {
                c1.mem_stalls += 1;
            } else {
                step_core_tile(&mut c1, core1_prog);
            }
        }
    }

    let mut coherent_lines = Vec::new();
    for off in 0..COHERENT_LINE_COUNT {
        if touched[off] || l2[off] != 0 {
            let addr = COHERENT_BASE_ADDR + off;
            coherent_lines.push(CoherentLineSnapshot {
                line_addr: addr,
                c0_state: st0[off],
                c1_state: st1[off],
                c0_data_u64: c0.l1[addr],
                c1_data_u64: c1.l1[addr],
                l2_data_u64: l2[off],
                swmr_ok: swmr_holds(st0[off], st1[off]),
            });
        }
    }

    let _ = (bits512_to_u64, u64_to_bits512);

    Ok(DualCoreMesiReport {
        total_cycles: cycle,
        core0_retired: c0.retired,
        core1_retired: c1.retired,
        core0_mem_stalls: c0.mem_stalls,
        core1_mem_stalls: c1.mem_stalls,
        mesi_bus_txns: bus_txns,
        mesi_invalidations: invalidations,
        mesi_interventions: interventions,
        swmr_violations,
        core0_final_regs: c0.regs,
        core1_final_regs: c1.regs,
        coherent_lines,
        events,
    })
}

/// Returns `Some((is_write, full_addr, write_val))` if this core needs a coherent bus transaction.
fn inspect_coherent_request(
    core: &CoreTileState,
    prog: &AssembledThermoProgram,
    states: &[MesiState; COHERENT_LINE_COUNT],
) -> Option<(bool, usize, u64)> {
    if core.halted || core.pc >= prog.program.instructions.len() {
        return None;
    }
    match prog.program.instructions[core.pc].opcode {
        ThermoOpcode::LoadL1 { cache_line_idx, .. } => {
            let addr = cache_line_idx & 0x7F;
            if addr >= COHERENT_BASE_ADDR && states[addr - COHERENT_BASE_ADDR] == MesiState::Invalid
            {
                Some((false, addr, 0))
            } else {
                None
            }
        }
        ThermoOpcode::LoadL1Ind { addr_reg, .. } => {
            let addr = (core.regs[addr_reg] & 0x7F) as usize;
            if addr >= COHERENT_BASE_ADDR && states[addr - COHERENT_BASE_ADDR] == MesiState::Invalid
            {
                Some((false, addr, 0))
            } else {
                None
            }
        }
        ThermoOpcode::StoreL1 {
            src_reg,
            cache_line_idx,
        } => {
            let addr = cache_line_idx & 0x7F;
            if addr >= COHERENT_BASE_ADDR {
                Some((true, addr, core.regs[src_reg]))
            } else {
                None
            }
        }
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
            let addr = (core.regs[addr_reg] & 0x7F) as usize;
            if addr >= COHERENT_BASE_ADDR {
                Some((true, addr, core.regs[src_reg]))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn add32_lanes(a: u64, b: u64) -> u64 {
    let lo = (a as u32).wrapping_add(b as u32) as u64;
    let hi = ((a >> 32) as u32).wrapping_add((b >> 32) as u32) as u64;
    (hi << 32) | lo
}

fn sub32_lanes(a: u64, b: u64) -> u64 {
    let lo = (a as u32).wrapping_sub(b as u32) as u64;
    let hi = ((a >> 32) as u32).wrapping_sub((b >> 32) as u32) as u64;
    (hi << 32) | lo
}

fn rotl32_lanes(a: u64, rot: usize) -> u64 {
    let sh = (rot & 31) as u32;
    let lo = (a as u32).rotate_left(sh) as u64;
    let hi = ((a >> 32) as u32).rotate_left(sh) as u64;
    (hi << 32) | lo
}

fn rotr32_lanes(a: u64, rot: usize) -> u64 {
    let sh = (rot & 31) as u32;
    let lo = (a as u32).rotate_right(sh) as u64;
    let hi = ((a >> 32) as u32).rotate_right(sh) as u64;
    (hi << 32) | lo
}

fn step_core_tile(core: &mut CoreTileState, prog: &AssembledThermoProgram) {
    if core.pc >= prog.program.instructions.len() {
        core.halted = true;
        return;
    }
    let op = prog.program.instructions[core.pc].opcode.clone();
    match op {
        ThermoOpcode::Halt => {
            core.halted = true;
            return;
        }
        ThermoOpcode::Nop | ThermoOpcode::Lfence => {
            core.pc += 1;
        }
        ThermoOpcode::VecAnd {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            core.regs[dest_reg] = core.regs[src1_reg] & core.regs[src2_reg];
            core.pc += 1;
        }
        ThermoOpcode::VecXor {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            core.regs[dest_reg] = core.regs[src1_reg] ^ core.regs[src2_reg];
            core.pc += 1;
        }
        ThermoOpcode::VecOr {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            core.regs[dest_reg] = core.regs[src1_reg] | core.regs[src2_reg];
            core.pc += 1;
        }
        ThermoOpcode::VecSll {
            dest_reg,
            src_reg,
            shift_bits,
        } => {
            core.regs[dest_reg] = core.regs[src_reg].wrapping_shl((shift_bits & 63) as u32);
            core.pc += 1;
        }
        ThermoOpcode::VecSrl {
            dest_reg,
            src_reg,
            shift_bits,
        } => {
            core.regs[dest_reg] = core.regs[src_reg].wrapping_shr((shift_bits & 63) as u32);
            core.pc += 1;
        }
        ThermoOpcode::VecBlend {
            dest_reg,
            src1_reg,
            src2_reg,
            mask_reg,
        } => {
            let m = core.regs[mask_reg];
            core.regs[dest_reg] = (core.regs[src1_reg] & m) | (core.regs[src2_reg] & !m);
            core.pc += 1;
        }
        ThermoOpcode::VecAdd32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            core.regs[dest_reg] = add32_lanes(core.regs[src1_reg], core.regs[src2_reg]);
            core.pc += 1;
        }
        ThermoOpcode::VecSub32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => {
            core.regs[dest_reg] = sub32_lanes(core.regs[src1_reg], core.regs[src2_reg]);
            core.pc += 1;
        }
        ThermoOpcode::VecRotl32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => {
            core.regs[dest_reg] = rotl32_lanes(core.regs[src_reg], rot_bits);
            core.pc += 1;
        }
        ThermoOpcode::VecRotr32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => {
            core.regs[dest_reg] = rotr32_lanes(core.regs[src_reg], rot_bits);
            core.pc += 1;
        }
        ThermoOpcode::Movi { dest_reg, imm16 } => {
            core.regs[dest_reg] = imm16 as u64;
            core.pc += 1;
        }
        ThermoOpcode::LoadL1 {
            dest_reg,
            cache_line_idx,
        } => {
            core.regs[dest_reg] = core.l1[cache_line_idx & 0x7F];
            core.pc += 1;
        }
        ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => {
            let idx = (core.regs[addr_reg] & 0x7F) as usize;
            core.regs[dest_reg] = core.l1[idx];
            core.pc += 1;
        }
        ThermoOpcode::StoreL1 {
            src_reg,
            cache_line_idx,
        } => {
            core.l1[cache_line_idx & 0x7F] = core.regs[src_reg];
            core.pc += 1;
        }
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
            let idx = (core.regs[addr_reg] & 0x7F) as usize;
            core.l1[idx] = core.regs[src_reg];
            core.pc += 1;
        }
        ThermoOpcode::Jnz { reg, target_pc } if core.regs[reg] != 0 => {
            core.pc = target_pc;
        }
        _ => {
            core.pc += 1;
        }
    }
    core.retired += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::thermo_asm::parse_thermo_assembly;

    #[test]
    fn test_dual_core_mesi_producer_consumer_spinlock_and_interventions() {
        let prod = parse_thermo_assembly(
            &std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../examples/mesi_producer_core0.thermo"),
            )
            .unwrap(),
        )
        .unwrap();
        let cons = parse_thermo_assembly(
            &std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../examples/mesi_consumer_core1.thermo"),
            )
            .unwrap(),
        )
        .unwrap();

        let report = run_dual_core_mesi_soc(&prod, &cons, &BTreeMap::new(), 5_000).unwrap();
        assert_eq!(report.swmr_violations, 0);
        assert!(report.mesi_invalidations >= 1);
        assert!(report.mesi_interventions >= 5);

        let line100 = report
            .coherent_lines
            .iter()
            .find(|l| l.line_addr == 100)
            .expect("line 100 written by Core 1");
        assert_eq!(line100.c1_data_u64, 0xFD3E_F201);
        assert_eq!(line100.c1_state, MesiState::Modified);
        assert_eq!(line100.c0_state, MesiState::Invalid);

        let line96 = report
            .coherent_lines
            .iter()
            .find(|l| l.line_addr == 96)
            .unwrap();
        assert_eq!(line96.c0_state, MesiState::Shared);
        assert_eq!(line96.c1_state, MesiState::Shared);
        assert_eq!(line96.l2_data_u64, 0x1357_9BDF);
    }
}
