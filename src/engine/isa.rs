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
    /// 512-bit Vector Shift Left Logical (1 cycle)
    VecSll { dest_reg: usize, src_reg: usize, shift_bits: usize },
    /// 512-bit Vector Shift Right Logical (1 cycle)
    VecSrl { dest_reg: usize, src_reg: usize, shift_bits: usize },
    /// 512-bit Vector Fused Multiply-Add (3 cycles)
    VecFma { dest_reg: usize, src1_reg: usize, src2_reg: usize, src3_reg: usize },
    /// 512-bit Vector Conditional Mask Blend (1 cycle)
    VecBlend { dest_reg: usize, src1_reg: usize, src2_reg: usize, mask_reg: usize },
    /// Read 512-bit line from L1 Cache into register (4 cycles)
    LoadL1 { dest_reg: usize, cache_line_idx: usize },
    /// Read 512-bit line from L2 Cache into register (16 cycles - L1 miss)
    LoadL2 { dest_reg: usize, cache_line_idx: usize },
    /// Read 512-bit line from L3 3D V-Cache into register (52 cycles - L1/L2 miss)
    LoadL3 { dest_reg: usize, cache_line_idx: usize },
    /// Write 512-bit register payload into L1 Cache line (4 cycles)
    StoreL1 { src_reg: usize, cache_line_idx: usize },
    /// Read 64-byte line from off-chip DDR5 RAM (106 cycles on row conflict)
    DramLoad { dest_reg: usize, dram_addr: usize },
    /// Write 64-byte payload to off-chip DDR5 RAM (106 cycles on row conflict)
    DramStore { src_reg: usize, dram_addr: usize },
    /// Read 4KB page from NVMe PCIe 5.0 SSD (105,000 CPU cycles / 25 us)
    NvmeRead { dest_reg: usize, lba: usize },
    /// Write 4KB page to NVMe PCIe 5.0 SSD (840,000 CPU cycles / 200 us)
    NvmeWrite { src_reg: usize, lba: usize },
    /// GPU Tensor Core FP16 16x16 Matrix Multiply-Accumulate (28 CPU cycles)
    GpuMmaFP16 { dest_reg: usize, src1_reg: usize, src2_reg: usize },
    /// Jump to target_pc if register contains any true bit (1 cycle + 14 cycle mispredict pipeline flush penalty)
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

    /// Return the execution latency in CPU clock cycles, accounting for 14-cycle branch mispredict pipeline flushes
    pub fn execution_latency_cycles_with_mispredict(&self, branch_mispredicted: bool) -> u64 {
        match &self.opcode {
            ThermoOpcode::Nop => 1,
            ThermoOpcode::VecAnd { .. } => 1,
            ThermoOpcode::VecXor { .. } => 1,
            ThermoOpcode::VecOr { .. } => 1,
            ThermoOpcode::VecSll { .. } => 1,
            ThermoOpcode::VecSrl { .. } => 1,
            ThermoOpcode::VecFma { .. } => 3,
            ThermoOpcode::VecBlend { .. } => 1,
            ThermoOpcode::LoadL1 { .. } => 4,
            ThermoOpcode::LoadL2 { .. } => 16,
            ThermoOpcode::LoadL3 { .. } => 52,
            ThermoOpcode::StoreL1 { .. } => 4,
            ThermoOpcode::DramLoad { .. } => 106,
            ThermoOpcode::DramStore { .. } => 106,
            ThermoOpcode::NvmeRead { .. } => 105_000,
            ThermoOpcode::NvmeWrite { .. } => 840_000,
            ThermoOpcode::GpuMmaFP16 { .. } => 28,
            ThermoOpcode::Jnz { .. } => {
                if branch_mispredicted {
                    1 + 14 // 1 execution cycle + 14-cycle pipeline flush penalty
                } else {
                    1
                }
            }
            ThermoOpcode::Halt => 1,
        }
    }

    pub fn execution_latency_cycles(&self) -> u64 {
        self.execution_latency_cycles_with_mispredict(false)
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
