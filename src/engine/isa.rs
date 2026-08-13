//! Custom 512-bit Vector Instruction Set Architecture (ISA) for `thermo_sim`
//!
//! Defines custom machine instructions, register operands, memory addresses,
//! and cycle latency metadata for cycle-discrete CPU program execution.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThermoOpcode {
    /// No Operation (1 cycle)
    Nop,
    /// 512-bit Vector Bitwise AND (1 cycle)
    VecAnd { dest_reg: usize, src1_reg: usize, src2_reg: usize },
    /// 512-bit Vector Bitwise XOR (1 cycle)
    VecXor { dest_reg: usize, src1_reg: usize, src2_reg: usize },
    /// 512-bit Vector Bitwise OR (1 cycle)
    VecOr { dest_reg: usize, src1_reg: usize, src2_reg: usize },
    /// Read 512-bit line from L1 Cache into register (4 cycles)
    LoadL1 { dest_reg: usize, cache_line_idx: usize },
    /// Read 512-bit line from L2 Cache into register (16 cycles - L1 miss)
    LoadL2 { dest_reg: usize, cache_line_idx: usize },
    /// Read 512-bit line from L3 3D V-Cache into register (52 cycles - L1/L2 miss)
    LoadL3 { dest_reg: usize, cache_line_idx: usize },
    /// Write 512-bit register payload into L1 Cache line (4 cycles)
    StoreL1 { src_reg: usize, cache_line_idx: usize },
    /// Jump to target_pc if register contains any true bit (1 cycle + 2 cycle mispredict penalty)
    Jnz { reg: usize, target_pc: usize },
    /// Halt Program Execution
    Halt,
}

#[derive(Debug, Clone)]
pub struct ThermoInstruction {
    pub opcode: ThermoOpcode,
}

impl ThermoInstruction {
    pub fn new(opcode: ThermoOpcode) -> Self {
        Self { opcode }
    }

    /// Return the execution latency in CPU clock cycles
    pub fn execution_latency_cycles(&self) -> u64 {
        match &self.opcode {
            ThermoOpcode::Nop => 1,
            ThermoOpcode::VecAnd { .. } => 1,
            ThermoOpcode::VecXor { .. } => 1,
            ThermoOpcode::VecOr { .. } => 1,
            ThermoOpcode::LoadL1 { .. } => 4,
            ThermoOpcode::LoadL2 { .. } => 16,
            ThermoOpcode::LoadL3 { .. } => 52,
            ThermoOpcode::StoreL1 { .. } => 4,
            ThermoOpcode::Jnz { .. } => 1,
            ThermoOpcode::Halt => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ThermoProgram {
    pub name: String,
    pub instructions: Vec<ThermoInstruction>,
}

impl ThermoProgram {
    pub fn new(name: &str, instructions: Vec<ThermoInstruction>) -> Self {
        Self {
            name: name.to_string(),
            instructions,
        }
    }
}
