//! Secondary Semantic DAG (`SemanticDag`) Definition
//!
//! Maps information-theoretic flows, thermodynamic entropy transfers, and computability abstractions
//! between primary physical nodes.

use crate::dag::node::DagNodeId;
use crate::types::errors::ThermoSimError;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticCategory {
    Thermodynamics,
    InformationTheory,
    Electromagnetics,
    ComputabilityAbstractions,
    HardwareArchitecture,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticNodeId {
    Sem001ThermodynamicEntropyFloor,
    Sem002ChargeCarrierDriftDynamics,
    Sem003DielectricBreakdownCeiling,
    Sem004InterconnectSignalVelocity,
    Sem005DifferentialStateDiscrimination,
    Sem006CorePackageHeatDissipation,
    Sem007BitSlicedBetaReduction,
    Sem008ComputeBoundMatrixMath,
    Sem009SpatialMemoryPrefetch,
    Sem010DmaPipeliningAndRingBuffers,
    Sem011DynamicVoltageFrequencyScaling,
}

#[derive(Debug, Clone)]
pub struct SemanticDagNode {
    pub id: SemanticNodeId,
    pub category: SemanticCategory,
    pub title: &'static str,
    pub equation: &'static str,
    pub description: &'static str,
    pub primary_nodes: Vec<DagNodeId>,
    pub semantic_dependencies: Vec<SemanticNodeId>,
}

impl SemanticDagNode {
    pub fn new(
        id: SemanticNodeId,
        category: SemanticCategory,
        title: &'static str,
        equation: &'static str,
        description: &'static str,
        primary_nodes: Vec<DagNodeId>,
        semantic_dependencies: Vec<SemanticNodeId>,
    ) -> Self {
        Self {
            id,
            category,
            title,
            equation,
            description,
            primary_nodes,
            semantic_dependencies,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SemanticDag {
    pub nodes: HashMap<SemanticNodeId, SemanticDagNode>,
}

impl Default for SemanticDag {
    fn default() -> Self {
        let mut dag = Self {
            nodes: HashMap::new(),
        };
        dag.build_master_semantic_dag();
        dag
    }
}

impl SemanticDag {
    pub fn new() -> Self {
        Self::default()
    }

    fn build_master_semantic_dag(&mut self) {
        // SEM 001: Thermodynamic Entropy Floor
        self.nodes.insert(
            SemanticNodeId::Sem001ThermodynamicEntropyFloor,
            SemanticDagNode::new(
                SemanticNodeId::Sem001ThermodynamicEntropyFloor,
                SemanticCategory::Thermodynamics,
                "CONCEPT: Thermodynamic Entropy & Erasure Energy Floor",
                "ΔS_universe = k_B * ln(2) >= 0",
                "Information-theoretic entropy limit stating that bit erasure transfers non-recoverable thermal energy to the universe.",
                vec![DagNodeId::Phys001LandauerLimit, DagNodeId::Logic205ZmmRegister512],
                vec![],
            ),
        );

        // SEM 002: Charge Carrier Drift Dynamics
        self.nodes.insert(
            SemanticNodeId::Sem002ChargeCarrierDriftDynamics,
            SemanticDagNode::new(
                SemanticNodeId::Sem002ChargeCarrierDriftDynamics,
                SemanticCategory::Electromagnetics,
                "CONCEPT: Sub-Threshold Charge Carrier Drift Dynamics",
                "v_drift = µ * E_channel",
                "Models electron and hole drift dynamics under thermal voltage gradients and gate capacitive modulation.",
                vec![DagNodeId::Phys002BoltzmannTyranny, DagNodeId::Dev101NmosTransistor, DagNodeId::Dev102PmosTransistor],
                vec![SemanticNodeId::Sem001ThermodynamicEntropyFloor],
            ),
        );

        // SEM 003: Dielectric Breakdown Ceiling
        self.nodes.insert(
            SemanticNodeId::Sem003DielectricBreakdownCeiling,
            SemanticDagNode::new(
                SemanticNodeId::Sem003DielectricBreakdownCeiling,
                SemanticCategory::Electromagnetics,
                "CONCEPT: Gate Oxide Field & Avalanche Breakdown Ceiling",
                "E_breakdown = V_gs / t_ox <= 10^7 V/cm",
                "Defines the maximum electrostatic potential gradient before insulator crystal lattice breakdown occurs.",
                vec![DagNodeId::Phys003DielectricBreakdown, DagNodeId::Dev101NmosTransistor],
                vec![SemanticNodeId::Sem002ChargeCarrierDriftDynamics],
            ),
        );

        // SEM 004: Interconnect Signal Velocity
        self.nodes.insert(
            SemanticNodeId::Sem004InterconnectSignalVelocity,
            SemanticDagNode::new(
                SemanticNodeId::Sem004InterconnectSignalVelocity,
                SemanticCategory::InformationTheory,
                "CONCEPT: Interconnect Relativistic & RC Signal Velocity",
                "v_signal = c / sqrt(ε_r)",
                "Governs the propagation velocity of electromagnetic wavefronts across metallic interconnect lines.",
                vec![
                    DagNodeId::Phys004RcWireDelay,
                    DagNodeId::Mem302L1DataCache32K,
                    DagNodeId::Mem303L2Cache1M,
                    DagNodeId::Mem304L3VCache96M,
                ],
                vec![SemanticNodeId::Sem003DielectricBreakdownCeiling],
            ),
        );

        // SEM 005: Differential State Discrimination
        self.nodes.insert(
            SemanticNodeId::Sem005DifferentialStateDiscrimination,
            SemanticDagNode::new(
                SemanticNodeId::Sem005DifferentialStateDiscrimination,
                SemanticCategory::InformationTheory,
                "CONCEPT: Differential Bit-State Noise Discrimination",
                "SNR = 20 * log10(ΔV_bitline / V_noise) >= 30 dB",
                "Information-theoretic signal-to-noise margin required to cleanly distinguish binary 0 and 1 states.",
                vec![DagNodeId::Phys005SenseAmpThreshold, DagNodeId::Dev103SramCell6T],
                vec![SemanticNodeId::Sem004InterconnectSignalVelocity],
            ),
        );

        // SEM 006: Core Package Heat Dissipation
        self.nodes.insert(
            SemanticNodeId::Sem006CorePackageHeatDissipation,
            SemanticDagNode::new(
                SemanticNodeId::Sem006CorePackageHeatDissipation,
                SemanticCategory::Thermodynamics,
                "CONCEPT: Macro Thermal Package Heat Flux & Joule Dissipation",
                "dQ/dt = P_dynamic + P_leakage <= 120 W",
                "Macroscopic heat flux transport from silicon die junction across copper heat spreader to ambient cooling sink.",
                vec![DagNodeId::Phys006PackageTdpCeiling, DagNodeId::Alu301VpAlu512, DagNodeId::Proc402MultiCoreProcessor7800X3D],
                vec![SemanticNodeId::Sem001ThermodynamicEntropyFloor],
            ),
        );

        // SEM 007: Bit-Sliced Universal β-Reduction
        self.nodes.insert(
            SemanticNodeId::Sem007BitSlicedBetaReduction,
            SemanticDagNode::new(
                SemanticNodeId::Sem007BitSlicedBetaReduction,
                SemanticCategory::ComputabilityAbstractions,
                "CONCEPT: Bit-Sliced Universal λ-Calculus β-Reduction Engine",
                "(λx.E) M -> E[x := M]",
                "Maps pure functional computation graphs into parallel bit-slice SIMD execution masks.",
                vec![DagNodeId::Compiler501BitSlicePipelineRouter, DagNodeId::Alu301VpAlu512],
                vec![SemanticNodeId::Sem005DifferentialStateDiscrimination],
            ),
        );

        // SEM 008: Compute-Bound Matrix Math & SIMD Tensor Semantics
        self.nodes.insert(
            SemanticNodeId::Sem008ComputeBoundMatrixMath,
            SemanticDagNode::new(
                SemanticNodeId::Sem008ComputeBoundMatrixMath,
                SemanticCategory::HardwareArchitecture,
                "CONCEPT: Compute-Bound FP16 Tensor MMA & SIMD Vectorization",
                "C = A * B + C",
                "Optimizes compute-bound matrix multiplication using 512-bit AVX-512 FMA and 16x16 GPU Tensor Cores.",
                vec![DagNodeId::Alu301VpAlu512, DagNodeId::Logic205ZmmRegister512],
                vec![SemanticNodeId::Sem007BitSlicedBetaReduction],
            ),
        );

        // SEM 009: Spatial Memory Prefetch & Non-Temporal Streaming
        self.nodes.insert(
            SemanticNodeId::Sem009SpatialMemoryPrefetch,
            SemanticDagNode::new(
                SemanticNodeId::Sem009SpatialMemoryPrefetch,
                SemanticCategory::HardwareArchitecture,
                "CONCEPT: Spatial Memory Prefetch & Non-Temporal Store Semantics",
                "Prefetch(Addr + 64B) -> L1 Cache",
                "Eliminates cache pollution and DDR5 row buffer conflicts via Structure-of-Arrays (SoA) layout.",
                vec![DagNodeId::Mem302L1DataCache32K, DagNodeId::Mem304L3VCache96M],
                vec![SemanticNodeId::Sem008ComputeBoundMatrixMath],
            ),
        );

        // SEM 010: Asynchronous DMA Pipelining & Ring Buffer Semantics
        self.nodes.insert(
            SemanticNodeId::Sem010DmaPipeliningAndRingBuffers,
            SemanticDagNode::new(
                SemanticNodeId::Sem010DmaPipeliningAndRingBuffers,
                SemanticCategory::HardwareArchitecture,
                "CONCEPT: Asynchronous PCIe NVMe DMA & 10GbE Ring Buffer Pipelining",
                "DMA_Transfer(NVMe -> Host_DRAM -> GPU_HBM3e)",
                "Pipelining off-chip I/O transfers across PCH DMI 4.0 and PCIe Gen5 channels to overlap compute and data movement.",
                vec![DagNodeId::Core401CoreModule7800X3D, DagNodeId::Proc402MultiCoreProcessor7800X3D],
                vec![SemanticNodeId::Sem009SpatialMemoryPrefetch],
            ),
        );

        // SEM 011: Dynamic Voltage/Frequency Scaling & Physics Refusal Avoidance
        self.nodes.insert(
            SemanticNodeId::Sem011DynamicVoltageFrequencyScaling,
            SemanticDagNode::new(
                SemanticNodeId::Sem011DynamicVoltageFrequencyScaling,
                SemanticCategory::HardwareArchitecture,
                "CONCEPT: DVFS Dynamic Voltage Scaling & PDN Droop Avoidance",
                "V_dd(t) = V_min + ΔV_droop(t)",
                "Dynamically modulates clock frequencies and voltage supply to operate at peak efficiency without triggering Landauer or PDN brownout refusals.",
                vec![DagNodeId::Phys006PackageTdpCeiling, DagNodeId::Proc402MultiCoreProcessor7800X3D],
                vec![SemanticNodeId::Sem006CorePackageHeatDissipation, SemanticNodeId::Sem010DmaPipeliningAndRingBuffers],
            ),
        );
    }

    pub fn topological_sort(&self) -> Result<Vec<SemanticNodeId>, ThermoSimError> {
        let mut in_degree: HashMap<SemanticNodeId, usize> = HashMap::new();
        let mut adj_list: HashMap<SemanticNodeId, Vec<SemanticNodeId>> = HashMap::new();

        for id in self.nodes.keys() {
            in_degree.insert(id.clone(), 0);
            adj_list.insert(id.clone(), vec![]);
        }

        for (id, node) in &self.nodes {
            for dep in &node.semantic_dependencies {
                adj_list.get_mut(dep).unwrap().push(id.clone());
                *in_degree.get_mut(id).unwrap() += 1;
            }
        }

        let mut queue = VecDeque::new();
        for (id, &deg) in &in_degree {
            if deg == 0 {
                queue.push_back(id.clone());
            }
        }

        let mut sorted = Vec::new();
        while let Some(curr) = queue.pop_front() {
            sorted.push(curr.clone());
            if let Some(neighbors) = adj_list.get(&curr) {
                for n in neighbors {
                    let d = in_degree.get_mut(n).unwrap();
                    *d -= 1;
                    if *d == 0 {
                        queue.push_back(n.clone());
                    }
                }
            }
        }

        if sorted.len() != self.nodes.len() {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: "SEMANTIC_DAG".to_string(),
                missing_prerequisite_node: "CYCLE".to_string(),
                reason: "Cycle detected in Secondary Semantic DAG!".to_string(),
            });
        }

        Ok(sorted)
    }
}
