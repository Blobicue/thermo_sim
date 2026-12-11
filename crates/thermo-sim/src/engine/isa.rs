//! Custom 512-bit Vector Instruction Set Architecture (ISA) for `thermo_sim`
//!
//! Defines custom machine instructions, register operands, memory addresses,
//! and cycle latency metadata for cycle-discrete CPU program execution.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThermoOpcode {
    /// No Operation (1 cycle)
    Nop,
    /// Load Fence / Speculation Barrier (1 cycle; stalls younger loads behind unresolved branches in OoO cores)
    Lfence,
    /// 512-bit Vector Bitwise AND (1 cycle)
    VecAnd {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
    },
    /// 512-bit Vector Bitwise XOR (1 cycle)
    VecXor {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
    },
    /// 512-bit Vector Bitwise OR (1 cycle)
    VecOr {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
    },
    /// 512-bit Vector Shift Left Logical (1 cycle)
    VecSll {
        dest_reg: usize,
        src_reg: usize,
        shift_bits: usize,
    },
    /// 512-bit Vector Shift Right Logical (1 cycle)
    VecSrl {
        dest_reg: usize,
        src_reg: usize,
        shift_bits: usize,
    },
    /// 512-bit Vector Fused Multiply-Add (3 cycles)
    VecFma {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
        src3_reg: usize,
    },
    /// 512-bit Vector Conditional Mask Blend (1 cycle)
    VecBlend {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
        mask_reg: usize,
    },
    /// 512-bit Packed 16x32-bit Wrapping Integer Addition (1 cycle)
    VecAdd32 {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
    },
    /// 512-bit Packed 16x32-bit Rotate Left (1 cycle)
    VecRotl32 {
        dest_reg: usize,
        src_reg: usize,
        rot_bits: usize,
    },
    /// 512-bit Packed 16x32-bit Rotate Right (1 cycle)
    VecRotr32 {
        dest_reg: usize,
        src_reg: usize,
        rot_bits: usize,
    },
    /// 512-bit Packed 16x32-bit Wrapping Integer Subtraction (1 cycle)
    VecSub32 {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
    },
    /// Load zero-extended 16-bit immediate into low lane of register (1 cycle)
    Movi { dest_reg: usize, imm16: u16 },
    /// Read 512-bit line from L1 Cache at index given by `addr_reg & 0x7F` (4 cycles)
    LoadL1Ind { dest_reg: usize, addr_reg: usize },
    /// Write 512-bit register into L1 Cache at index given by `addr_reg & 0x7F` (4 cycles)
    StoreL1Ind { src_reg: usize, addr_reg: usize },
    /// Read 512-bit line from L1 Cache into register (4 cycles)
    LoadL1 {
        dest_reg: usize,
        cache_line_idx: usize,
    },
    /// Read 512-bit line from L2 Cache into register (16 cycles - L1 miss)
    LoadL2 {
        dest_reg: usize,
        cache_line_idx: usize,
    },
    /// Read 512-bit line from L3 3D V-Cache into register (52 cycles - L1/L2 miss)
    LoadL3 {
        dest_reg: usize,
        cache_line_idx: usize,
    },
    /// Write 512-bit register payload into L1 Cache line (4 cycles)
    StoreL1 {
        src_reg: usize,
        cache_line_idx: usize,
    },
    /// Read 64-byte line from off-chip DDR5 RAM (106 cycles on row conflict)
    DramLoad { dest_reg: usize, dram_addr: usize },
    /// Write 64-byte payload to off-chip DDR5 RAM (106 cycles on row conflict)
    DramStore { src_reg: usize, dram_addr: usize },
    /// Read 4KB page from NVMe PCIe 5.0 SSD (105,000 CPU cycles / 25 us)
    NvmeRead { dest_reg: usize, lba: usize },
    /// Write 4KB page to NVMe PCIe 5.0 SSD (840,000 CPU cycles / 200 us)
    NvmeWrite { src_reg: usize, lba: usize },
    /// GPU Tensor Core FP16 16x16 Matrix Multiply-Accumulate (28 CPU cycles)
    GpuMmaFP16 {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
    },
    /// PCH DMI 4.0 x8 Bus Link Payload Transfer (68 CPU cycles / 16.1 ns)
    PchDmiTransfer {
        dest_reg: usize,
        payload_bytes: usize,
    },
    /// USB 3.2 Gen 2x2 Host Transfer (210 CPU cycles / 50.0 ns)
    UsbHostTransfer {
        dest_reg: usize,
        payload_bytes: usize,
    },
    /// 10GbE Network Interface Card DMA Packet Transfer (374 CPU cycles / 89.1 ns)
    NicPacketDma { dest_reg: usize, frame_bytes: usize },
    /// Hardware Topology Graph RAG & Physical Neural Engine Query (42 CPU cycles)
    GraphRagQuery {
        dest_reg: usize,
        target_subsystem_id: usize,
    },
    /// High-Level Semantic Optimization Intent Query (24 CPU cycles)
    SemanticQuery { dest_reg: usize, intent_id: usize },
    /// CXL 3.0 Type-3 Pooled Memory Device Transfer (273 CPU cycles / 65 ns)
    CxlMemoryPoolTransfer { dest_reg: usize, pool_addr: u64 },
    /// Multi-Socket NUMA Remote Node Access across Infinity Fabric (421 CPU cycles / 100 ns)
    NumaRemoteAccess { dest_reg: usize, remote_addr: u64 },
    /// Reversible Bijective Sub-Landauer Vector Transform (1 CPU cycle)
    ReversibleVecTransform {
        dest_reg: usize,
        src1_reg: usize,
        src2_reg: usize,
        control_reg: usize,
    },
    /// Predictive Silicon Self-Healing Slate Remapping (1 CPU cycle)
    DynamicSiliconRemap {
        physical_slate_src: usize,
        physical_slate_dest: usize,
    },
    /// Distributed Cluster-Scale CXL 3.0 Parallel Vector Reduction Barrier (308 CPU cycles)
    ClusterReductionBarrier { cluster_mask: u64, reduction_op: u8 },
    /// Autonomous Silicon Morphogenesis ASIC Synthesis (64 CPU cycles)
    MorphogenesisSynthesize {
        workload_id: usize,
        dest_verilog_ptr: usize,
    },
    /// Algorithmic Thermodynamic Complexity Entropy Calculation (18 CPU cycles)
    ComputeThermoEntropyCost {
        problem_class: usize,
        dest_reg: usize,
    },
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
            ThermoOpcode::Lfence => 1,
            ThermoOpcode::VecAnd { .. } => 1,
            ThermoOpcode::VecXor { .. } => 1,
            ThermoOpcode::VecOr { .. } => 1,
            ThermoOpcode::VecSll { .. } => 1,
            ThermoOpcode::VecSrl { .. } => 1,
            ThermoOpcode::VecFma { .. } => 3,
            ThermoOpcode::VecBlend { .. } => 1,
            ThermoOpcode::VecAdd32 { .. } => 1,
            ThermoOpcode::VecRotl32 { .. } => 1,
            ThermoOpcode::VecRotr32 { .. } => 1,
            ThermoOpcode::VecSub32 { .. } => 1,
            ThermoOpcode::Movi { .. } => 1,
            ThermoOpcode::LoadL1 { .. } => 4,
            ThermoOpcode::LoadL1Ind { .. } => 4,
            ThermoOpcode::LoadL2 { .. } => 16,
            ThermoOpcode::LoadL3 { .. } => 52,
            ThermoOpcode::StoreL1 { .. } => 4,
            ThermoOpcode::StoreL1Ind { .. } => 4,
            ThermoOpcode::DramLoad { .. } => 106,
            ThermoOpcode::DramStore { .. } => 106,
            ThermoOpcode::NvmeRead { .. } => 105_000,
            ThermoOpcode::NvmeWrite { .. } => 840_000,
            ThermoOpcode::GpuMmaFP16 { .. } => 28,
            ThermoOpcode::PchDmiTransfer { .. } => 68,
            ThermoOpcode::UsbHostTransfer { .. } => 210,
            ThermoOpcode::NicPacketDma { .. } => 374,
            ThermoOpcode::GraphRagQuery { .. } => 42,
            ThermoOpcode::SemanticQuery { .. } => 24,
            ThermoOpcode::CxlMemoryPoolTransfer { .. } => 273,
            ThermoOpcode::NumaRemoteAccess { .. } => 421,
            ThermoOpcode::ReversibleVecTransform { .. } => 1,
            ThermoOpcode::DynamicSiliconRemap { .. } => 1,
            ThermoOpcode::ClusterReductionBarrier { .. } => 343,
            ThermoOpcode::MorphogenesisSynthesize { .. } => 64,
            ThermoOpcode::ComputeThermoEntropyCost { .. } => 18,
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

    pub fn export_to_json(&self) -> String {
        let mut json = String::new();
        json.push_str(&format!(
            "{{\n  \"name\": \"{}\",\n  \"instructions\": [\n",
            self.name
        ));
        for (i, instr) in self.instructions.iter().enumerate() {
            let comma = if i + 1 < self.instructions.len() {
                ","
            } else {
                ""
            };
            let repr = match &instr.opcode {
                ThermoOpcode::Nop => "{\"op\":\"Nop\"}".to_string(),
                ThermoOpcode::Lfence => "{\"op\":\"Lfence\"}".to_string(),
                ThermoOpcode::VecAnd {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => format!(
                    "{{\"op\":\"VecAnd\",\"dest\":{},\"src1\":{},\"src2\":{}}}",
                    dest_reg, src1_reg, src2_reg
                ),
                ThermoOpcode::VecXor {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => format!(
                    "{{\"op\":\"VecXor\",\"dest\":{},\"src1\":{},\"src2\":{}}}",
                    dest_reg, src1_reg, src2_reg
                ),
                ThermoOpcode::VecOr {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => format!(
                    "{{\"op\":\"VecOr\",\"dest\":{},\"src1\":{},\"src2\":{}}}",
                    dest_reg, src1_reg, src2_reg
                ),
                ThermoOpcode::VecSll {
                    dest_reg,
                    src_reg,
                    shift_bits,
                } => format!(
                    "{{\"op\":\"VecSll\",\"dest\":{},\"src\":{},\"shift\":{}}}",
                    dest_reg, src_reg, shift_bits
                ),
                ThermoOpcode::VecSrl {
                    dest_reg,
                    src_reg,
                    shift_bits,
                } => format!(
                    "{{\"op\":\"VecSrl\",\"dest\":{},\"src\":{},\"shift\":{}}}",
                    dest_reg, src_reg, shift_bits
                ),
                ThermoOpcode::VecFma {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    src3_reg,
                } => format!(
                    "{{\"op\":\"VecFma\",\"dest\":{},\"src1\":{},\"src2\":{},\"src3\":{}}}",
                    dest_reg, src1_reg, src2_reg, src3_reg
                ),
                ThermoOpcode::VecBlend {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    mask_reg,
                } => format!(
                    "{{\"op\":\"VecBlend\",\"dest\":{},\"src1\":{},\"src2\":{},\"mask\":{}}}",
                    dest_reg, src1_reg, src2_reg, mask_reg
                ),
                ThermoOpcode::VecAdd32 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => format!(
                    "{{\"op\":\"VecAdd32\",\"dest\":{},\"src1\":{},\"src2\":{}}}",
                    dest_reg, src1_reg, src2_reg
                ),
                ThermoOpcode::VecRotl32 {
                    dest_reg,
                    src_reg,
                    rot_bits,
                } => format!(
                    "{{\"op\":\"VecRotl32\",\"dest\":{},\"src\":{},\"rot\":{}}}",
                    dest_reg, src_reg, rot_bits
                ),
                ThermoOpcode::VecRotr32 {
                    dest_reg,
                    src_reg,
                    rot_bits,
                } => format!(
                    "{{\"op\":\"VecRotr32\",\"dest\":{},\"src\":{},\"rot\":{}}}",
                    dest_reg, src_reg, rot_bits
                ),
                ThermoOpcode::VecSub32 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => format!(
                    "{{\"op\":\"VecSub32\",\"dest\":{},\"src1\":{},\"src2\":{}}}",
                    dest_reg, src1_reg, src2_reg
                ),
                ThermoOpcode::Movi { dest_reg, imm16 } => format!(
                    "{{\"op\":\"Movi\",\"dest\":{},\"imm16\":{}}}",
                    dest_reg, imm16
                ),
                ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => format!(
                    "{{\"op\":\"LoadL1Ind\",\"dest\":{},\"addr_reg\":{}}}",
                    dest_reg, addr_reg
                ),
                ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => format!(
                    "{{\"op\":\"StoreL1Ind\",\"src\":{},\"addr_reg\":{}}}",
                    src_reg, addr_reg
                ),
                ThermoOpcode::LoadL1 {
                    dest_reg,
                    cache_line_idx,
                } => format!(
                    "{{\"op\":\"LoadL1\",\"dest\":{},\"line\":{}}}",
                    dest_reg, cache_line_idx
                ),
                ThermoOpcode::LoadL2 {
                    dest_reg,
                    cache_line_idx,
                } => format!(
                    "{{\"op\":\"LoadL2\",\"dest\":{},\"line\":{}}}",
                    dest_reg, cache_line_idx
                ),
                ThermoOpcode::LoadL3 {
                    dest_reg,
                    cache_line_idx,
                } => format!(
                    "{{\"op\":\"LoadL3\",\"dest\":{},\"line\":{}}}",
                    dest_reg, cache_line_idx
                ),
                ThermoOpcode::StoreL1 {
                    src_reg,
                    cache_line_idx,
                } => format!(
                    "{{\"op\":\"StoreL1\",\"src\":{},\"line\":{}}}",
                    src_reg, cache_line_idx
                ),
                ThermoOpcode::DramLoad {
                    dest_reg,
                    dram_addr,
                } => format!(
                    "{{\"op\":\"DramLoad\",\"dest\":{},\"addr\":{}}}",
                    dest_reg, dram_addr
                ),
                ThermoOpcode::DramStore { src_reg, dram_addr } => format!(
                    "{{\"op\":\"DramStore\",\"src\":{},\"addr\":{}}}",
                    src_reg, dram_addr
                ),
                ThermoOpcode::NvmeRead { dest_reg, lba } => format!(
                    "{{\"op\":\"NvmeRead\",\"dest\":{},\"lba\":{}}}",
                    dest_reg, lba
                ),
                ThermoOpcode::NvmeWrite { src_reg, lba } => format!(
                    "{{\"op\":\"NvmeWrite\",\"src\":{},\"lba\":{}}}",
                    src_reg, lba
                ),
                ThermoOpcode::GpuMmaFP16 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => format!(
                    "{{\"op\":\"GpuMmaFP16\",\"dest\":{},\"src1\":{},\"src2\":{}}}",
                    dest_reg, src1_reg, src2_reg
                ),
                ThermoOpcode::PchDmiTransfer {
                    dest_reg,
                    payload_bytes,
                } => format!(
                    "{{\"op\":\"PchDmiTransfer\",\"dest\":{},\"bytes\":{}}}",
                    dest_reg, payload_bytes
                ),
                ThermoOpcode::UsbHostTransfer {
                    dest_reg,
                    payload_bytes,
                } => format!(
                    "{{\"op\":\"UsbHostTransfer\",\"dest\":{},\"bytes\":{}}}",
                    dest_reg, payload_bytes
                ),
                ThermoOpcode::NicPacketDma {
                    dest_reg,
                    frame_bytes,
                } => format!(
                    "{{\"op\":\"NicPacketDma\",\"dest\":{},\"bytes\":{}}}",
                    dest_reg, frame_bytes
                ),
                ThermoOpcode::GraphRagQuery {
                    dest_reg,
                    target_subsystem_id,
                } => format!(
                    "{{\"op\":\"GraphRagQuery\",\"dest\":{},\"subsystem\":{}}}",
                    dest_reg, target_subsystem_id
                ),
                ThermoOpcode::SemanticQuery {
                    dest_reg,
                    intent_id,
                } => format!(
                    "{{\"op\":\"SemanticQuery\",\"dest\":{},\"intent\":{}}}",
                    dest_reg, intent_id
                ),
                ThermoOpcode::CxlMemoryPoolTransfer {
                    dest_reg,
                    pool_addr,
                } => format!(
                    "{{\"op\":\"CxlMemoryPoolTransfer\",\"dest\":{},\"addr\":{}}}",
                    dest_reg, pool_addr
                ),
                ThermoOpcode::NumaRemoteAccess {
                    dest_reg,
                    remote_addr,
                } => format!(
                    "{{\"op\":\"NumaRemoteAccess\",\"dest\":{},\"addr\":{}}}",
                    dest_reg, remote_addr
                ),
                ThermoOpcode::ReversibleVecTransform {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    control_reg,
                } => format!(
                    "{{\"op\":\"ReversibleVecTransform\",\"dest\":{},\"src1\":{},\"src2\":{},\"control\":{}}}",
                    dest_reg, src1_reg, src2_reg, control_reg
                ),
                ThermoOpcode::DynamicSiliconRemap {
                    physical_slate_src,
                    physical_slate_dest,
                } => format!(
                    "{{\"op\":\"DynamicSiliconRemap\",\"src\":{},\"dest\":{}}}",
                    physical_slate_src, physical_slate_dest
                ),
                ThermoOpcode::ClusterReductionBarrier {
                    cluster_mask,
                    reduction_op,
                } => format!(
                    "{{\"op\":\"ClusterReductionBarrier\",\"mask\":{},\"op_type\":{}}}",
                    cluster_mask, reduction_op
                ),
                ThermoOpcode::MorphogenesisSynthesize {
                    workload_id,
                    dest_verilog_ptr,
                } => format!(
                    "{{\"op\":\"MorphogenesisSynthesize\",\"workload\":{},\"ptr\":{}}}",
                    workload_id, dest_verilog_ptr
                ),
                ThermoOpcode::ComputeThermoEntropyCost {
                    problem_class,
                    dest_reg,
                } => format!(
                    "{{\"op\":\"ComputeThermoEntropyCost\",\"class\":{},\"dest\":{}}}",
                    problem_class, dest_reg
                ),
                ThermoOpcode::Jnz { reg, target_pc } => format!(
                    "{{\"op\":\"Jnz\",\"reg\":{},\"target\":{}}}",
                    reg, target_pc
                ),
                ThermoOpcode::Halt => "{\"op\":\"Halt\"}".to_string(),
            };
            json.push_str(&format!("    {}{}\n", repr, comma));
        }
        json.push_str("  ]\n}");
        json
    }
}
