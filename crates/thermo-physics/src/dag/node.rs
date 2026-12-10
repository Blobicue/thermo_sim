//! First-Principles Physical DAG Node Definitions
//!
//! Models nodes from Level 0 (Physics) up to Level 5 (Compiler / Bit-Slice Router).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DagLevel {
    Level0Physics = 0,
    Level1SemiconductorDevice = 1,
    Level2CmosLogic = 2,
    Level3AluAndMemory = 3,
    Level4ProcessorAssembly = 4,
    Level5CompilerRouter = 5,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DagNodeId {
    // Level 0: Physics
    Phys001LandauerLimit,
    Phys002BoltzmannTyranny,
    Phys003DielectricBreakdown,
    Phys004RcWireDelay,
    Phys005SenseAmpThreshold,
    Phys006PackageTdpCeiling,

    // Level 1: Devices
    Dev101NmosTransistor,
    Dev102PmosTransistor,
    Dev103SramCell6T,

    // Level 2: CMOS Logic
    Logic201Inverter,
    Logic202Nand2,
    Logic203Nor2,
    Logic204FanOutDriveController,
    Logic205ZmmRegister512,

    // Level 3: SIMD ALU & Caches
    Alu301VpAlu512,
    Mem302L1DataCache32K,
    Mem303L2Cache1M,
    Mem304L3VCache96M,

    // Level 4: Assemblies
    Core401CoreModule7800X3D,
    Proc402MultiCoreProcessor7800X3D,

    // Level 5: Compiler / Router
    Compiler501BitSlicePipelineRouter,
}

impl DagNodeId {
    pub fn level(&self) -> DagLevel {
        match self {
            DagNodeId::Phys001LandauerLimit
            | DagNodeId::Phys002BoltzmannTyranny
            | DagNodeId::Phys003DielectricBreakdown
            | DagNodeId::Phys004RcWireDelay
            | DagNodeId::Phys005SenseAmpThreshold
            | DagNodeId::Phys006PackageTdpCeiling => DagLevel::Level0Physics,

            DagNodeId::Dev101NmosTransistor
            | DagNodeId::Dev102PmosTransistor
            | DagNodeId::Dev103SramCell6T => DagLevel::Level1SemiconductorDevice,

            DagNodeId::Logic201Inverter
            | DagNodeId::Logic202Nand2
            | DagNodeId::Logic203Nor2
            | DagNodeId::Logic204FanOutDriveController
            | DagNodeId::Logic205ZmmRegister512 => DagLevel::Level2CmosLogic,

            DagNodeId::Alu301VpAlu512
            | DagNodeId::Mem302L1DataCache32K
            | DagNodeId::Mem303L2Cache1M
            | DagNodeId::Mem304L3VCache96M => DagLevel::Level3AluAndMemory,

            DagNodeId::Core401CoreModule7800X3D | DagNodeId::Proc402MultiCoreProcessor7800X3D => {
                DagLevel::Level4ProcessorAssembly
            }

            DagNodeId::Compiler501BitSlicePipelineRouter => DagLevel::Level5CompilerRouter,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            DagNodeId::Phys001LandauerLimit => "NODE_PHYS_001 (Landauer Bound E >= k_B T ln 2)",
            DagNodeId::Phys002BoltzmannTyranny => {
                "NODE_PHYS_002 (Boltzmann Tyranny S >= 60 mV/dec)"
            }
            DagNodeId::Phys003DielectricBreakdown => {
                "NODE_PHYS_003 (Oxide Breakdown E_ox <= 10^7 V/cm)"
            }
            DagNodeId::Phys004RcWireDelay => "NODE_PHYS_004 (RC Wire Delay τ = R*C)",
            DagNodeId::Phys005SenseAmpThreshold => "NODE_PHYS_005 (Sense Amp ΔV >= 80 mV)",
            DagNodeId::Phys006PackageTdpCeiling => "NODE_PHYS_006 (Package TDP Limit P <= 120 W)",
            DagNodeId::Dev101NmosTransistor => "NODE_DEV_101 (ScalableTransistor NMOS 5nm)",
            DagNodeId::Dev102PmosTransistor => "NODE_DEV_102 (ScalableTransistor PMOS 5nm)",
            DagNodeId::Dev103SramCell6T => "NODE_DEV_103 (SramCell6T Bitline Sensing)",
            DagNodeId::Logic201Inverter => "NODE_LOGIC_201 (CmosInverter)",
            DagNodeId::Logic202Nand2 => "NODE_LOGIC_202 (CmosNand2)",
            DagNodeId::Logic203Nor2 => "NODE_LOGIC_203 (CmosNor2)",
            DagNodeId::Logic204FanOutDriveController => {
                "NODE_LOGIC_204 (FanOutDriveController <= 16)"
            }
            DagNodeId::Logic205ZmmRegister512 => "NODE_LOGIC_205 (ZmmRegister512 Vector Slate)",
            DagNodeId::Alu301VpAlu512 => "NODE_ALU_301 (VpAlu512 SIMD Vector Engine)",
            DagNodeId::Mem302L1DataCache32K => "NODE_MEM_302 (L1DataCache32K 4-cycle)",
            DagNodeId::Mem303L2Cache1M => "NODE_MEM_303 (L2Cache1M 12-cycle)",
            DagNodeId::Mem304L3VCache96M => "NODE_MEM_304 (L3VCache96M 44-cycle 3D V-Cache)",
            DagNodeId::Core401CoreModule7800X3D => "NODE_CORE_401 (CoreModule7800X3D)",
            DagNodeId::Proc402MultiCoreProcessor7800X3D => {
                "NODE_PROC_402 (MultiCoreProcessor7800X3D)"
            }
            DagNodeId::Compiler501BitSlicePipelineRouter => {
                "NODE_COMPILER_501 (BitSlicePipelineRouter)"
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct PhysicsDagNode {
    pub id: DagNodeId,
    pub dependencies: Vec<DagNodeId>,
    pub is_valid: bool,
}

impl PhysicsDagNode {
    pub fn new(id: DagNodeId, dependencies: Vec<DagNodeId>) -> Self {
        Self {
            id,
            dependencies,
            is_valid: true,
        }
    }
}
