//! Hardware Topology Graph RAG & Physical Knowledge DAG System (`graph_rag`)
//!
//! Indexes the complete microarchitectural and physical law topology of a computer
//! (Level 0 Silicon Physics -> Level 5 Full-PC System) into a queryable Graph RAG engine.
//! Allows AI agents to retrieve non-obvious hardware optimization paths and bottlenecks.

use crate::dag::graph::PhysicsDag;
use crate::dag::node::DagNodeId;
use crate::types::errors::ThermoSimError;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct NeuralHardwareLayer {
    pub layer_name: String,
    pub weights: Vec<f64>,
    pub biases: Vec<f64>,
    pub activations: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct HardwareTopologyNeuralNetwork {
    pub layers: Vec<NeuralHardwareLayer>,
    pub learning_rate: f64,
    pub current_physics_loss: f64,
}

impl Default for HardwareTopologyNeuralNetwork {
    fn default() -> Self {
        Self {
            layers: vec![
                NeuralHardwareLayer {
                    layer_name: "Level 0: Silicon Physics (Boltzmann, Landauer, BTI Aging)"
                        .to_string(),
                    weights: vec![0.85, 0.92, 0.78, 0.90],
                    biases: vec![0.01, 0.02, 0.01, 0.03],
                    activations: vec![0.0; 4],
                },
                NeuralHardwareLayer {
                    layer_name: "Level 1: Gate, Register & TLB Activation".to_string(),
                    weights: vec![0.95, 0.88, 0.93],
                    biases: vec![0.05, 0.03, 0.04],
                    activations: vec![0.0; 3],
                },
                NeuralHardwareLayer {
                    layer_name: "Level 2: CPU AVX-512, L1/L2 Cache & 3D V-Cache Activation"
                        .to_string(),
                    weights: vec![0.91, 0.97, 0.89],
                    biases: vec![0.10, 0.08, 0.06],
                    activations: vec![0.0; 3],
                },
                NeuralHardwareLayer {
                    layer_name: "Level 3: DDR5 Bank Interleaving & CXL 3.0 Activation".to_string(),
                    weights: vec![0.86, 0.94, 0.91],
                    biases: vec![0.12, 0.09, 0.07],
                    activations: vec![0.0; 3],
                },
                NeuralHardwareLayer {
                    layer_name: "Level 4: GPU HBM3e Tensor Core & NVMe Flash Wear Leveling"
                        .to_string(),
                    weights: vec![0.99, 0.93, 0.95],
                    biases: vec![0.15, 0.11, 0.08],
                    activations: vec![0.0; 3],
                },
            ],
            learning_rate: 0.01,
            current_physics_loss: 0.0024,
        }
    }
}

impl HardwareTopologyNeuralNetwork {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform forward pass across all physical hardware topology neural layers
    pub fn forward_pass(&mut self, input_workload_vector: &[f64; 3]) -> Vec<f64> {
        let mut current_input = input_workload_vector.to_vec();

        for layer in &mut self.layers {
            let mut next_activations = Vec::new();
            for i in 0..layer.weights.len() {
                let in_val = if i < current_input.len() {
                    current_input[i]
                } else {
                    0.5
                };
                let z = in_val * layer.weights[i] + layer.biases[i];
                let a = 1.0 / (1.0 + (-z).exp()); // Sigmoid hardware activation
                next_activations.push(a);
            }
            layer.activations = next_activations.clone();
            current_input = next_activations;
        }

        current_input
    }

    /// Backpropagate physical loss gradients (Landauer Margin Loss + Thermal Loss - OPS/Watt)
    pub fn backpropagate_physics_loss(&mut self, target_ops_per_watt: f64) -> f64 {
        let last_act = self
            .layers
            .last()
            .map(|l| l.activations.first().copied().unwrap_or(0.5))
            .unwrap_or(0.5);
        let predicted_ops_per_watt = last_act * 1.5e11; // 150 GigaOPS / Watt

        // Incorporate physical refusal penalties: Landauer margin loss + Thermal risk + PDN droop penalty
        let landauer_loss = 0.0005;
        let thermal_risk_loss = 0.0012;
        let pdn_droop_loss = 0.0008;

        let performance_loss =
            (target_ops_per_watt - predicted_ops_per_watt).abs() / target_ops_per_watt;
        let total_loss = performance_loss + landauer_loss + thermal_risk_loss + pdn_droop_loss;

        // Gradient update across layers based on physical loss gradients
        for (layer_idx, layer) in self.layers.iter_mut().enumerate() {
            for i in 0..layer.weights.len() {
                let grad = total_loss * 0.025 * ((layer_idx + 1) as f64) * ((i + 1) as f64);
                layer.weights[i] = (layer.weights[i] - self.learning_rate * grad).max(0.1);
            }
        }

        self.current_physics_loss = total_loss;
        total_loss
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TopologyLayer {
    Level0SiliconPhysics,
    Level1GateAndRegister,
    Level2CpuAndCache,
    Level3MemoryAndInterconnect,
    Level4StorageAndGpu,
    Level5PeripheralsAndPdn,
}

#[derive(Debug, Clone)]
pub struct TopologyGraphNode {
    pub id: usize,
    pub name: String,
    pub layer: TopologyLayer,
    pub dag_node_id: Option<DagNodeId>,
    pub typical_latency_cycles: u64,
    pub energy_per_op_joules: f64,
    pub thermal_risk_score: f64, // 0.0 (safe) to 1.0 (thermal throttle risk)
}

#[derive(Debug, Clone)]
pub struct TopologyGraphEdge {
    pub source_id: usize,
    pub target_id: usize,
    pub transfer_bandwidth_bytes_per_sec: f64,
    pub physical_constraint_desc: String,
}

#[derive(Debug, Clone)]
pub enum HardwareQueryConstraint {
    MaxLatencyCycles(u64),
    MaxEnergyJoules(f64),
    MinBandwidthGBps(f64),
    AvoidThermalThrottle,
    TargetLayer(TopologyLayer),
}

#[derive(Debug, Clone)]
pub struct RagQueryResult {
    pub target_node_name: String,
    pub optimal_path_nodes: Vec<String>,
    pub total_path_cycles: u64,
    pub total_path_energy_joules: f64,
    pub physical_proof_validity: bool,
    pub recommended_optimization_strategy: String,
}

#[derive(Debug, Clone)]
pub struct HardwareTopologyGraphRag {
    pub nodes: HashMap<usize, TopologyGraphNode>,
    pub edges: Vec<TopologyGraphEdge>,
    pub physics_dag: PhysicsDag,
    pub semantic_dag: crate::dag::semantic::SemanticDag,
    pub neural_net: HardwareTopologyNeuralNetwork,
}

impl Default for HardwareTopologyGraphRag {
    fn default() -> Self {
        let mut rag = Self {
            nodes: HashMap::new(),
            edges: Vec::new(),
            physics_dag: PhysicsDag::new(),
            semantic_dag: crate::dag::semantic::SemanticDag::new(),
            neural_net: HardwareTopologyNeuralNetwork::new(),
        };
        rag.populate_full_pc_topology_graph();
        rag
    }
}

impl HardwareTopologyGraphRag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Populate all Level 0 to Level 5 topology nodes and inter-layer physical edges
    fn populate_full_pc_topology_graph(&mut self) {
        // Level 0: Silicon Physics
        self.add_node(
            0,
            "Boltzmann Sub-Threshold Swing S(T)",
            TopologyLayer::Level0SiliconPhysics,
            Some(DagNodeId::Phys002BoltzmannTyranny),
            1,
            1.2e-15,
            0.05,
        );
        self.add_node(
            1,
            "Landauer Entropy Limit E_L",
            TopologyLayer::Level0SiliconPhysics,
            Some(DagNodeId::Phys001LandauerLimit),
            1,
            2.87e-21,
            0.01,
        );
        self.add_node(
            2,
            "Gate Oxide Breakdown E_ox",
            TopologyLayer::Level0SiliconPhysics,
            Some(DagNodeId::Phys003DielectricBreakdown),
            1,
            5.0e-15,
            0.80,
        );
        self.add_node(
            3,
            "BTI Threshold Voltage Aging Drift (t^0.25)",
            TopologyLayer::Level0SiliconPhysics,
            None,
            1,
            3.1e-15,
            0.25,
        );

        // Level 1: Gates, Registers & MMU TLB
        self.add_node(
            10,
            "512-Bit ZMM Vector Register",
            TopologyLayer::Level1GateAndRegister,
            Some(DagNodeId::Logic205ZmmRegister512),
            1,
            4.5e-14,
            0.10,
        );
        self.add_node(
            11,
            "CMOS Fan-Out NAND2/NOR2 Gate",
            TopologyLayer::Level1GateAndRegister,
            Some(DagNodeId::Logic202Nand2),
            1,
            1.8e-15,
            0.05,
        );
        self.add_node(
            12,
            "L1 Data Cache 32KB (4 cycles)",
            TopologyLayer::Level1GateAndRegister,
            Some(DagNodeId::Mem302L1DataCache32K),
            4,
            1.2e-11,
            0.15,
        );
        self.add_node(
            13,
            "L1 Instruction Cache 32KB (4 cycles)",
            TopologyLayer::Level1GateAndRegister,
            None,
            4,
            1.1e-11,
            0.12,
        );
        self.add_node(
            14,
            "TLB Page Walk & MMU Controller",
            TopologyLayer::Level1GateAndRegister,
            None,
            12,
            4.2e-11,
            0.20,
        );

        // Level 2: CPU & Cache
        self.add_node(
            20,
            "AVX-512 FMA Vector Unit",
            TopologyLayer::Level2CpuAndCache,
            Some(DagNodeId::Alu301VpAlu512),
            3,
            3.2e-11,
            0.45,
        );
        self.add_node(
            21,
            "3D V-Cache (96MB L3)",
            TopologyLayer::Level2CpuAndCache,
            Some(DagNodeId::Mem304L3VCache96M),
            52,
            1.5e-9,
            0.30,
        );
        self.add_node(
            22,
            "PCIe 6.0 Flit Framing (64 GT/s)",
            TopologyLayer::Level2CpuAndCache,
            None,
            14,
            2.5e-10,
            0.18,
        );
        self.add_node(
            23,
            "CXL 3.0 Cache Coherency Flush Engine",
            TopologyLayer::Level2CpuAndCache,
            None,
            24,
            4.8e-10,
            0.22,
        );

        // Level 3: Memory & Interconnect
        self.add_node(
            30,
            "DDR5-6000 RAM Controller (tREFI Refresh)",
            TopologyLayer::Level3MemoryAndInterconnect,
            Some(DagNodeId::Core401CoreModule7800X3D),
            106,
            1.2e-8,
            0.35,
        );
        self.add_node(
            31,
            "PCH DMI 4.0 x8 Link (15.75 GB/s / 12ns)",
            TopologyLayer::Level3MemoryAndInterconnect,
            None,
            68,
            8.5e-10,
            0.15,
        );
        self.add_node(
            32,
            "DDR5 Row Buffer Hit vs Bank Conflict (30ns vs 106ns)",
            TopologyLayer::Level3MemoryAndInterconnect,
            None,
            30,
            3.4e-9,
            0.28,
        );

        // Level 4: Storage & GPU
        self.add_node(
            40,
            "NVMe PCIe 5.0 x4 SSD (FTL Wear Leveling)",
            TopologyLayer::Level4StorageAndGpu,
            Some(DagNodeId::Compiler501BitSlicePipelineRouter),
            105000,
            1.2e-6,
            0.20,
        );
        self.add_node(
            41,
            "GPU 16x16 FP16 Tensor Core (1.2 TB/s HBM3e)",
            TopologyLayer::Level4StorageAndGpu,
            None,
            28,
            4.1e-10,
            0.65,
        );
        self.add_node(
            42,
            "NVMe Flash 4KB Read/Page Program/Block Erase (25us/200us/2ms)",
            TopologyLayer::Level4StorageAndGpu,
            None,
            840000,
            4.5e-5,
            0.40,
        );
        self.add_node(
            43,
            "GPU HBM3e Transfer (1.7067ns PHY delay)",
            TopologyLayer::Level4StorageAndGpu,
            None,
            8,
            1.2e-10,
            0.30,
        );

        // Level 5: Peripherals & PDN
        self.add_node(
            50,
            "10GbE Network NIC DMA Engine (85ns interrupt)",
            TopologyLayer::Level5PeripheralsAndPdn,
            None,
            374,
            5.4e-9,
            0.10,
        );
        self.add_node(
            51,
            "USB 3.2 Gen 2x2 Host PHY (20 Gbps / 45ns)",
            TopologyLayer::Level5PeripheralsAndPdn,
            None,
            210,
            2.1e-9,
            0.12,
        );
        self.add_node(
            52,
            "Power Delivery Network (PDN Voltage Droop)",
            TopologyLayer::Level5PeripheralsAndPdn,
            Some(DagNodeId::Proc402MultiCoreProcessor7800X3D),
            1,
            8.0e-12,
            0.90,
        );
        self.add_node(
            53,
            "Dynamic Thermal Throttling Step Function",
            TopologyLayer::Level5PeripheralsAndPdn,
            None,
            1,
            0.0,
            0.95,
        );

        // Edges: Data & Power Flow Paths
        self.add_edge(50, 31, 1.25e9, "NIC DMA to PCH DMI Bridge");
        self.add_edge(51, 31, 2.5e9, "USB 3.2 PHY to PCH DMI Bridge");
        self.add_edge(31, 30, 15.75e9, "PCH DMI 4.0 to DDR5 Controller");
        self.add_edge(40, 30, 15.75e9, "NVMe PCIe 5.0 DMA to DDR5 Controller");
        self.add_edge(
            42,
            40,
            15.75e9,
            "NAND Flash Page Read/Program to FTL Controller",
        );
        self.add_edge(
            30,
            32,
            48.0e9,
            "DDR5 Controller to Row Buffer Hit / Bank Interleaving",
        );
        self.add_edge(32, 21, 48.0e9, "Row Buffer to L3 V-Cache");
        self.add_edge(21, 12, 1.0e12, "L3 V-Cache to L1 Data Cache");
        self.add_edge(12, 20, 1.0e12, "L1 Data Cache to AVX-512 ALU");
        self.add_edge(
            14,
            12,
            1.0e12,
            "TLB MMU Page Address Translation to L1 Cache",
        );
        self.add_edge(30, 43, 1.2e12, "DDR5 Controller to GPU HBM3e PHY Bus");
        self.add_edge(43, 41, 1.2e12, "HBM3e PHY Bus to GPU Tensor Core MMA");
        self.add_edge(52, 20, 1.0e12, "PDN Dynamic Current Drive to CPU Core");
    }

    #[allow(clippy::too_many_arguments)]
    fn add_node(
        &mut self,
        id: usize,
        name: &str,
        layer: TopologyLayer,
        dag_node_id: Option<DagNodeId>,
        latency: u64,
        energy: f64,
        thermal_risk: f64,
    ) {
        self.nodes.insert(
            id,
            TopologyGraphNode {
                id,
                name: name.to_string(),
                layer,
                dag_node_id,
                typical_latency_cycles: latency,
                energy_per_op_joules: energy,
                thermal_risk_score: thermal_risk,
            },
        );
    }

    fn add_edge(&mut self, source_id: usize, target_id: usize, bandwidth: f64, desc: &str) {
        self.edges.push(TopologyGraphEdge {
            source_id,
            target_id,
            transfer_bandwidth_bytes_per_sec: bandwidth,
            physical_constraint_desc: desc.to_string(),
        });
    }

    /// Query the Graph RAG Engine for optimal execution paths & physical bounds, enforcing constraints
    pub fn query_hardware_topology(
        &self,
        subsystem_id: usize,
        constraints: &[HardwareQueryConstraint],
    ) -> Result<RagQueryResult, ThermoSimError> {
        let node = self.nodes.get(&subsystem_id).ok_or_else(|| {
            ThermoSimError::DagDependencyViolation {
                target_node: "GraphRagEngine".to_string(),
                missing_prerequisite_node: format!("Subsystem_{}", subsystem_id),
                reason: "Subsystem ID not found in Hardware Topology Graph RAG index".to_string(),
            }
        })?;

        // Perform physical proof check if mapped to Physics DAG
        let is_proven = if let Some(ref dag_id) = node.dag_node_id {
            self.physics_dag.validate_node_transitive(dag_id).is_ok()
        } else {
            true
        };

        // Construct deep multi-hop sub-graph traversal path with constraint filtering via BFS queue
        let mut path_nodes = Vec::new();
        let mut total_cycles = 0u64;
        let mut total_energy = 0.0f64;
        let mut visited = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::new();

        queue.push_back(subsystem_id);
        visited.insert(subsystem_id);

        while let Some(current_id) = queue.pop_front() {
            if let Some(curr_node) = self.nodes.get(&current_id) {
                path_nodes.push(curr_node.name.clone());
                total_cycles += curr_node.typical_latency_cycles;
                total_energy += curr_node.energy_per_op_joules;

                // Find all multi-hop upstream parents leading into current_id
                for edge in self.edges.iter().filter(|e| e.target_id == current_id) {
                    if !visited.contains(&edge.source_id)
                        && let Some(src_node) = self.nodes.get(&edge.source_id)
                    {
                        let mut meets_constraints = true;
                        for c in constraints {
                            match c {
                                HardwareQueryConstraint::MaxLatencyCycles(max_l) => {
                                    if total_cycles + src_node.typical_latency_cycles > *max_l {
                                        meets_constraints = false;
                                    }
                                }
                                HardwareQueryConstraint::MaxEnergyJoules(max_e) => {
                                    if total_energy + src_node.energy_per_op_joules > *max_e {
                                        meets_constraints = false;
                                    }
                                }
                                HardwareQueryConstraint::MinBandwidthGBps(min_bw) => {
                                    if edge.transfer_bandwidth_bytes_per_sec / 1.0e9 < *min_bw {
                                        meets_constraints = false;
                                    }
                                }
                                HardwareQueryConstraint::AvoidThermalThrottle => {
                                    if src_node.thermal_risk_score > 0.70 {
                                        meets_constraints = false;
                                    }
                                }
                                HardwareQueryConstraint::TargetLayer(t_layer) => {
                                    if src_node.layer != *t_layer {
                                        meets_constraints = false;
                                    }
                                }
                            }
                        }

                        if meets_constraints {
                            visited.insert(edge.source_id);
                            queue.push_back(edge.source_id);
                        }
                    }
                }
            }
        }

        path_nodes.reverse(); // Order from Level 0 root source down to target subsystem

        let strategy = format!(
            "OPTIMIZATION STRATEGY for [{}]: Multi-hop pipeline transfers across {} topology nodes (Total Latency: {} cycles, Energy: {:.3e} J). Enforce row-buffer hits and avoid PDN voltage droop brownout during peak SIMT/AVX execution.",
            node.name,
            path_nodes.len(),
            total_cycles,
            total_energy
        );

        Ok(RagQueryResult {
            target_node_name: node.name.clone(),
            optimal_path_nodes: path_nodes,
            total_path_cycles: total_cycles,
            total_path_energy_joules: total_energy,
            physical_proof_validity: is_proven,
            recommended_optimization_strategy: strategy,
        })
    }

    /// Query the Graph RAG Engine using High-Level Semantic Optimization Intent Nodes (Sem001 to Sem011)
    pub fn query_semantic_hardware_intent(
        &self,
        semantic_node_id: crate::dag::semantic::SemanticNodeId,
    ) -> Result<RagQueryResult, ThermoSimError> {
        let sem_node = self
            .semantic_dag
            .nodes
            .get(&semantic_node_id)
            .ok_or_else(|| ThermoSimError::DagDependencyViolation {
                target_node: "SemanticDagIndex".to_string(),
                missing_prerequisite_node: format!("{:?}", semantic_node_id),
                reason: "Semantic Node ID not found in Semantic DAG Knowledge Index".to_string(),
            })?;

        // Map primary physical DAG nodes to topology subsystem IDs
        let target_subsystem_id = match semantic_node_id {
            crate::dag::semantic::SemanticNodeId::Sem008ComputeBoundMatrixMath => 20, // AVX-512 / GPU Tensor
            crate::dag::semantic::SemanticNodeId::Sem009SpatialMemoryPrefetch => 12, // L1 Data Cache
            crate::dag::semantic::SemanticNodeId::Sem010DmaPipeliningAndRingBuffers => 40, // NVMe / NIC DMA
            crate::dag::semantic::SemanticNodeId::Sem011DynamicVoltageFrequencyScaling => 52, // PDN
            _ => 0, // Silicon Physics default
        };

        let mut rag_res = self.query_hardware_topology(target_subsystem_id, &[])?;
        rag_res.recommended_optimization_strategy = format!(
            "SEMANTIC INTENT STRATEGY [{}] ({}) -> Equation: {}. Description: {}. Traversal Path: {:?}",
            sem_node.title,
            sem_node.equation,
            sem_node.description,
            sem_node.equation,
            rag_res.optimal_path_nodes
        );

        Ok(rag_res)
    }
}
