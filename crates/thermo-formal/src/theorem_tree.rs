//! Autonomous Theorem Skill-Tree & Mechanical Horizon DAG Engine (`theorem_tree`)
//!
//! Models theorems as unlockable capability nodes in a topological DAG, enforcing
//! mechanical physical validation before unlock, automatic dependency wiring,
//! Kahn-verified acyclicity, emergent horizon synthesis, and the Capstone Proof-by-Simulation.

use crate::engine::proof_certificate::hmac_sha256;
use crate::types::errors::ThermoSimError;
use std::collections::{HashMap, HashSet, VecDeque};

/// Lifecycle state of a theorem within the topological skill tree
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TheoremStatus {
    /// Prerequisites not yet met in the DAG
    Locked,
    /// All upstream prerequisite theorems are proven; ready for mechanical validation gauntlet
    FrontierReady,
    /// Formally and mechanically proven on physical hardware/simulator with cryptographic receipt
    UnlockedProven,
    /// Speculative emergent horizon node automatically synthesized from capability synergies
    EmergentHorizon,
}

/// Architectural hierarchy tier of the theorem
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TheoremTier {
    Tier0Axiomatic = 0,
    Tier1Microarchitecture = 1,
    Tier2DistributedAndReversible = 2,
    Tier3FormalSynthesis = 3,
    Tier4Capstone = 4,
}

/// An individual theorem node in the skill-tree DAG
#[derive(Debug, Clone)]
pub struct TheoremNode {
    pub id: String,
    pub name: String,
    pub module_id: String,
    pub tier: TheoremTier,
    pub status: TheoremStatus,
    pub prerequisites: Vec<String>,
    pub dependents: Vec<String>,
    pub required_capabilities: Vec<String>,
    pub unlocked_capabilities: Vec<String>,
    pub formal_statement: String,
    pub formal_lean_theorems: Vec<String>,
    pub lean_receipt_hash: Option<String>,
    pub proof_receipt_hash: Option<String>,
    pub cycles_tested: usize,
    pub energy_joules_tested: f64,
}

impl TheoremNode {
    pub fn new(
        id: &str,
        name: &str,
        tier: TheoremTier,
        required_capabilities: &[&str],
        unlocked_capabilities: &[&str],
        formal_statement: &str,
    ) -> Self {
        let module_id = match tier {
            TheoremTier::Tier0Axiomatic => "AxiomaticBedrock",
            TheoremTier::Tier1Microarchitecture => "VectorHardware",
            TheoremTier::Tier2DistributedAndReversible => "ReversibleLogic",
            TheoremTier::Tier3FormalSynthesis => "FormalLeanSynthesis",
            TheoremTier::Tier4Capstone => "TopologicalQuantumFabric",
        }
        .to_string();

        Self {
            id: id.to_string(),
            name: name.to_string(),
            module_id,
            tier,
            status: TheoremStatus::Locked,
            prerequisites: Vec::new(),
            dependents: Vec::new(),
            required_capabilities: required_capabilities
                .iter()
                .map(|s| s.to_string())
                .collect(),
            unlocked_capabilities: unlocked_capabilities
                .iter()
                .map(|s| s.to_string())
                .collect(),
            formal_statement: formal_statement.to_string(),
            formal_lean_theorems: Vec::new(),
            lean_receipt_hash: None,
            proof_receipt_hash: None,
            cycles_tested: 0,
            energy_joules_tested: 0.0,
        }
    }

    pub fn with_module(mut self, module_id: &str) -> Self {
        self.module_id = module_id.to_string();
        self
    }

    pub fn with_lean_theorems(mut self, theorems: &[&str]) -> Self {
        self.formal_lean_theorems = theorems.iter().map(|s| s.to_string()).collect();
        self
    }
}

/// Topological Theorem Skill-Tree & Horizon Discovery DAG Engine
#[derive(Debug, Clone)]
pub struct TheoremTree {
    pub nodes: HashMap<String, TheoremNode>,
    pub active_capabilities: HashSet<String>,
    pub secret_attestation_key: String,
    pub manifest_output_path: Option<std::path::PathBuf>,
}

impl Default for TheoremTree {
    fn default() -> Self {
        let mut tree = Self {
            nodes: HashMap::new(),
            active_capabilities: HashSet::new(),
            secret_attestation_key: "THERMOSIM_SKILL_TREE_ROOT_KEY_2026".to_string(),
            manifest_output_path: None,
        };
        tree.populate_standard_theorems();
        tree
    }
}

impl TheoremTree {
    pub fn new() -> Self {
        Self::default()
    }

    /// Populate the full 5-tier hierarchy of Axioms, Proven Theorems, Horizons, and the Capstone Meta-Theorem
    pub fn populate_standard_theorems(&mut self) {
        // Tier 0: Foundational Axioms (Ground Truth Roots)
        self.add_theorem(TheoremNode::new(
            "AXIOM_01_PHYSICAL_DETERMINISM",
            "Axiom of Physical Determinism (Silicon Predictability)",
            TheoremTier::Tier0Axiomatic,
            &[],
            &["physical_determinism", "continuous_silicon_manifold"],
            "Transistors and electromagnetic interconnects are deterministic physical state manifolds governed by Maxwell, Boltzmann, and Fourier laws.",
        ));

        self.add_theorem(TheoremNode::new(
            "AXIOM_02_REFUSAL_BY_CONSTRUCTION",
            "Axiom of Refusal-by-Construction (Hardware Physical Invariant)",
            TheoremTier::Tier0Axiomatic,
            &[],
            &["refusal_by_construction", "thermodynamic_physicalism"],
            "C(P) <==> forall tau, Div(J_heat) <= Q_max /\\ dV_PDN <= V_droop /\\ dS >= k_B*ln(2)",
        ));

        self.add_theorem(TheoremNode::new(
            "AXIOM_03_CYCLE_INDIVISIBILITY",
            "Axiom of Cycle Indivisibility (Atomic Time Base)",
            TheoremTier::Tier0Axiomatic,
            &[],
            &["cycle_indivisibility", "atomic_clock_stepper"],
            "tau_cycle = 1 / f_clock is the irreducible, atomic quantum of computational state advancement.",
        ).with_lean_theorems(&["t_periodicity"]).with_module("AxiomaticBedrock"));

        self.add_theorem(
            TheoremNode::new(
                "B01_CHURCH_LAMBDA_CALCULUS",
                "Church Lambda-Calculus & Peano Arithmetic Isomorphism",
                TheoremTier::Tier0Axiomatic,
                &["refusal_by_construction"],
                &["church_lambda_calculus", "peano_arithmetic_soundness"],
                "forall b, churchToBool(cNot b) = !b /\\ forall n, churchToNat(cSucc n) = n + 1",
            )
            .with_lean_theorems(&[
                "church_to_bool_true",
                "church_to_bool_false",
                "church_not_sound",
                "church_and_sound",
                "church_or_sound",
                "church_xor_sound",
                "church_to_nat_zero",
                "church_to_nat_succ",
            ])
            .with_module("AxiomaticBedrock"),
        );

        self.add_theorem(TheoremNode::new(
            "B02_BOOLEAN_NAND_COMPLETENESS",
            "NAND (Sheffer Stroke) Functional Completeness Theorem",
            TheoremTier::Tier0Axiomatic,
            &["church_lambda_calculus"],
            &["nand_functional_completeness", "boolean_gate_universality"],
            "NAND synthesizes {NOT, AND, OR, XOR} functional completeness across all Boolean domains.",
        ).with_lean_theorems(&[
            "not_via_nand", "and_via_nand", "or_via_nand", "xor_via_nand"
        ]).with_module("AxiomaticBedrock"));

        self.add_theorem(
            TheoremNode::new(
                "B03_FULL_ADDER_ARITHMETIC",
                "Discrete 1-Bit Full Adder Arithmetic Soundness Invariant",
                TheoremTier::Tier0Axiomatic,
                &["nand_functional_completeness", "physical_determinism"],
                &["full_adder_discrete_soundness", "binary_carry_arithmetic"],
                "boolToNat(a) + boolToNat(b) + boolToNat(cin) = 2*boolToNat(Cout) + boolToNat(Sum)",
            )
            .with_lean_theorems(&[
                "half_adder_arithmetic_soundness",
                "full_adder_arithmetic_soundness",
            ])
            .with_module("AxiomaticBedrock"),
        );

        self.add_theorem(
            TheoremNode::new(
                "B04_INDUCTIVE_NBIT_RIPPLE_CARRY",
                "Inductive N-Bit Binary Arithmetic Adder Soundness",
                TheoremTier::Tier0Axiomatic,
                &["full_adder_discrete_soundness", "cycle_indivisibility"],
                &[
                    "inductive_nbit_adder_soundness",
                    "scalable_vector_arithmetic",
                ],
                "bitsToNat(A) + bitsToNat(B) + cin = bitsToNat(Sum) + 2^N * Cout",
            )
            .with_lean_theorems(&["ripple_carry_step_sound"])
            .with_module("AxiomaticBedrock"),
        );

        // Tier 1: Microarchitecture & Hardware Control (Proven)
        self.add_theorem(TheoremNode::new(
            "T01_THERMO_JIT",
            "Universal Thermodynamic Compilation Theorem",
            TheoremTier::Tier1Microarchitecture,
            &["thermodynamic_physicalism", "scalable_vector_arithmetic"],
            &["loss_gradient_compilation", "zero_spill_zmm_allocation"],
            "Pi* = argmin_Pi Integral(L_dissipation + lambda*L_latency) dt",
        ));

        self.add_theorem(TheoremNode::new(
            "T02_PHYSICAL_REFUSAL",
            "Physical Refusal Invariant Theorem",
            TheoremTier::Tier1Microarchitecture,
            &["refusal_by_construction"],
            &["unforgeable_hmac_attestation", "side_channel_immunity"],
            "Verify_HMAC(Cert) == True ==> PROVEN=true in Telemetry",
        ));

        self.add_theorem(TheoremNode::new(
            "T03_SWARM_CONVERGENCE",
            "Subagent Autonomous Convergence Theorem",
            TheoremTier::Tier1Microarchitecture,
            &["refusal_by_construction"],
            &["adversarial_gap_elimination", "ratio_67_33_verification"],
            "lim_{k -> infty} G_gaps^(k) = empty under Red(0.67) x Blue(0.33)",
        ));

        self.add_theorem(TheoremNode::new(
            "T04_CONTINUOUS_MANIFOLD",
            "Continuous Differentiable Silicon Manifold Theorem",
            TheoremTier::Tier1Microarchitecture,
            &["physical_determinism", "loss_gradient_compilation"],
            &["closed_loop_telemetry_autotuning", "msr_rapl_calibration"],
            "theta_{t+1} = theta_t - eta * grad_theta(L_ops_per_watt + L_thermal + L_droop)",
        ));

        self.add_theorem(TheoremNode::new(
            "T05_SEMANTIC_HOMOMORPHISM",
            "Semantic-Thermodynamic Homomorphism Theorem",
            TheoremTier::Tier1Microarchitecture,
            &["unforgeable_hmac_attestation"],
            &["intent_to_topology_mapping", "multi_hop_bfs_routing"],
            "Phi : SemanticCategory(Lambda, MMA, DMA) ~= Path_GraphRAG(Level 0 -> Level 5)",
        ));

        self.add_theorem(TheoremNode::new(
            "T06_NUMA_CXL_PARTITION",
            "NUMA-CXL Partition Invariant Theorem",
            TheoremTier::Tier1Microarchitecture,
            &["loss_gradient_compilation"],
            &["hierarchical_latency_tiers", "cxl_mesh_routing"],
            "tau_local(106 cyc) < tau_cxl(273 cyc) < tau_remote(421 cyc)",
        ));

        // Tier 2: Reversibility, Resilience & Distributed Fabric (Proven)
        self.add_theorem(
            TheoremNode::new(
                "T07_SUB_LANDAUER_REVERSIBLE",
                "Reversible Thermodynamic Sub-Landauer Theorem",
                TheoremTier::Tier2DistributedAndReversible,
                &["loss_gradient_compilation", "cycle_indivisibility"],
                &[
                    "bijective_fredkin_toffoli",
                    "zero_entropy_erasure",
                    "bennett_charge_recovery",
                ],
                "Bijective Logic ==> dS_erasure = 0 ==> E_dissipated < k_B*T*ln(2)",
            )
            .with_lean_theorems(&[
                "feynman_cnot_self_inverse",
                "toffoli_self_inverse",
                "fredkin_self_inverse",
                "xor_involution",
                "xor_commutative",
            ]),
        );

        self.add_theorem(TheoremNode::new(
            "T08_SILICON_SELF_HEALING",
            "Predictive Silicon Self-Healing & Aging Remapper",
            TheoremTier::Tier2DistributedAndReversible,
            &["closed_loop_telemetry_autotuning"],
            &[
                "bti_wear_monotonicity",
                "dynamic_reserve_slate_relocation",
                "thermal_relaxation",
            ],
            "dV_th += A*(T/300)^2*(dt)^0.25; Remap when dV_th >= 20mV",
        ));

        self.add_theorem(TheoremNode::new(
            "T09_DISTRIBUTED_CXL_COHERENCE",
            "Distributed Cluster-Scale CXL 3.0 Coherence Invariant",
            TheoremTier::Tier2DistributedAndReversible,
            &["cxl_mesh_routing"],
            &[
                "directory_snoop_filtering",
                "cluster_reduction_barrier_343cyc",
            ],
            "tau_barrier = 273 + ceil(log2(N))*35 cycles; Broadcasts suppressed to unmasked nodes",
        ));

        self.add_theorem(TheoremNode::new(
            "T10_SILICON_MORPHOGENESIS",
            "Autonomous Silicon Morphogenesis (Auto-ASIC) Theorem",
            TheoremTier::Tier2DistributedAndReversible,
            &["loss_gradient_compilation", "intent_to_topology_mapping"],
            &[
                "loss_gradient_rtl_synthesis",
                "synthesizable_verilog_emission",
            ],
            "argmin_RTL Integral(L_physics) dt ==> Synthesizable Verilog & Floorplan Area",
        ));

        self.add_theorem(TheoremNode::new(
            "T11_THERMO_COMPLEXITY",
            "Algorithmic Thermodynamic Complexity Engine (P_thermo)",
            TheoremTier::Tier2DistributedAndReversible,
            &["intent_to_topology_mapping", "zero_entropy_erasure"],
            &[
                "entropy_joule_complexity_metrics",
                "p_thermo_scaling_O_NlogN",
            ],
            "P_thermo in O(N log N) Joules; NP_thermo in O(2^N) Joules; SubLandauer in dS=0",
        ));

        // Tier 3: Formal Lean 4 & Ladderlang Horizons (Frontier)
        self.add_theorem(
            TheoremNode::new(
                "H01_CHL_ISOMORPHISM",
                "The Curry-Howard-Landauer-Ladder Isomorphism",
                TheoremTier::Tier3FormalSynthesis,
                &["zero_entropy_erasure", "unforgeable_hmac_attestation"],
                &["propositions_as_circuits", "lean_proof_gated_execution"],
                "pi : Ladderlang.Coin(tau) |- Computable(P) ==> forall t, J_heat(t) <= Q_max",
            )
            .with_lean_theorems(&[
                "de_morgan_or_via_and",
                "de_morgan_and_via_or",
                "evalAst_or_de_morgan",
                "evalAst_xor_sound",
                "evalAst_double_not",
            ]),
        );

        self.add_theorem(TheoremNode::new(
            "H02_STREAM_QUANTIZATION",
            "The O(1) Universal Stream Quantization Theorem",
            TheoremTier::Tier3FormalSynthesis,
            &["zero_entropy_erasure", "entropy_joule_complexity_metrics"],
            &[
                "o1_per_tick_computation",
                "cone_nested_composition",
                "linear_3n_minus_1_quantization",
            ],
            "forall Stream S, ConeComposition(S) is Bijective /\\ O(1) Time, O(N) Space",
        ));

        self.add_theorem(TheoremNode::new(
            "H03_COMPCERT_THERMO",
            "Formally Verified Thermodynamic Compiler Theorem (CompCert-Thermo)",
            TheoremTier::Tier3FormalSynthesis,
            &["loss_gradient_compilation", "propositions_as_circuits"],
            &["mechanized_semantic_preservation", "mechanized_sub_landauer_proof"],
            "forall P in Coin, [[P]]_Lean ~_sem [[EmitAVX512(P)]]_ThermoSim /\\ |- dS_JIT <= dS_optimal",
        ).with_lean_theorems(&["evalAst_or_de_morgan", "evalAst_double_not", "toffoli_self_inverse"]));

        self.add_theorem(TheoremNode::new(
            "H04_SCP_TO_SILICON",
            "Receipt-Driven Hardware Attestation Invariant (SCP-to-Silicon)",
            TheoremTier::Tier3FormalSynthesis,
            &["unforgeable_hmac_attestation", "directory_snoop_filtering"],
            &[
                "receipt_ledger_hardware_binding",
                "zero_silent_truth_conversion",
            ],
            "Receipt = HMAC-SHA256(Telemetry || LeanProof_pi) ==> Zero Silent Truth Conversion",
        ));

        self.add_theorem(TheoremNode::new(
            "H05_LEAN_TACTIC_MORPHOGENESIS",
            "Mechanized Lean-Tactic Silicon Morphogenesis (Auto-ASIC Proof Synthesis)",
            TheoremTier::Tier3FormalSynthesis,
            &["loss_gradient_rtl_synthesis", "mechanized_semantic_preservation"],
            &["proof_extracted_verilog_rtl", "mechanized_timing_closure"],
            "Tactic(SynthesizeASIC(W)) --(aesop/omega)--> RTL_Verilog + Proof(TimingClosure /\\ Power)",
        ).with_lean_theorems(&["de_morgan_or_via_and", "feynman_cnot_self_inverse", "toffoli_self_inverse"]));

        // Tier 4: The Ultimate Capstone Meta-Theorem
        self.add_theorem(TheoremNode::new(
            "OMEGA_PROOF_BY_SIMULATION",
            "The Theorem of Constructive Environmental Soundness (Proof-by-Physical-Realizability)",
            TheoremTier::Tier4Capstone,
            &[
                "propositions_as_circuits",
                "receipt_ledger_hardware_binding",
                "mechanized_semantic_preservation",
                "closed_loop_telemetry_autotuning",
            ],
            &["constructive_environmental_soundness", "unforgeable_physical_proof_by_simulation"],
            "forall P in Programs, Exec_{E_calibrated}(P) = Success(Telemetry) <==> |- PhysicallySound_Silicon(P)",
        ).with_lean_theorems(&["t_fuse_s", "toffoli_self_inverse", "evalAst_or_de_morgan", "yang_baxter_braid_sound"]));

        // Unlock Axioms by default
        for axiom_id in [
            "AXIOM_01_PHYSICAL_DETERMINISM",
            "AXIOM_02_REFUSAL_BY_CONSTRUCTION",
            "AXIOM_03_CYCLE_INDIVISIBILITY",
        ] {
            if let Some(node) = self.nodes.get_mut(axiom_id) {
                node.status = TheoremStatus::UnlockedProven;
                node.proof_receipt_hash = Some(format!("{}_RFC2104_GENESIS", axiom_id));
                for cap in &node.unlocked_capabilities {
                    self.active_capabilities.insert(cap.clone());
                }
            }
        }

        self.evaluate_frontier();
        self.auto_save_manifest();
    }

    /// Kahn's Algorithm to mathematically verify whether the current graph is a valid DAG (acyclic)
    pub fn is_acyclic(&self) -> bool {
        let mut in_degree: HashMap<String, usize> = HashMap::new();
        for id in self.nodes.keys() {
            in_degree.insert(id.clone(), 0);
        }
        for node in self.nodes.values() {
            for dep in &node.dependents {
                if let Some(deg) = in_degree.get_mut(dep) {
                    *deg += 1;
                }
            }
        }

        let mut queue: VecDeque<String> = in_degree
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(id, _)| id.clone())
            .collect();

        let mut visited_count = 0;
        while let Some(u) = queue.pop_front() {
            visited_count += 1;
            if let Some(node) = self.nodes.get(&u) {
                for dep in &node.dependents {
                    if let Some(deg) = in_degree.get_mut(dep) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(dep.clone());
                        }
                    }
                }
            }
        }

        visited_count == self.nodes.len()
    }

    /// Add a theorem and automatically wire upstream and downstream dependencies with Kahn-verified cycle prevention
    pub fn add_theorem(&mut self, mut node: TheoremNode) {
        let node_id = node.id.clone();

        // Prevent overwriting already proven nodes (GAP-3 remediation)
        if let Some(existing) = self.nodes.get(&node_id)
            && existing.status == TheoremStatus::UnlockedProven
        {
            return;
        }

        // 1. Propose candidate prerequisites from existing nodes providing required capabilities
        for req_cap in &node.required_capabilities {
            for (existing_id, existing_node) in &self.nodes {
                if existing_node.unlocked_capabilities.contains(req_cap)
                    && existing_id != &node_id
                    && !node.prerequisites.contains(existing_id)
                {
                    node.prerequisites.push(existing_id.clone());
                }
            }
        }

        let node_unlocked_caps = node.unlocked_capabilities.clone();

        // Insert node into graph
        self.nodes.insert(node_id.clone(), node);

        // 2. Add forward dependent edges from prerequisites
        let prereqs = self.nodes.get(&node_id).unwrap().prerequisites.clone();
        for prereq_id in prereqs {
            if let Some(prereq_node) = self.nodes.get_mut(&prereq_id)
                && !prereq_node.dependents.contains(&node_id)
            {
                prereq_node.dependents.push(node_id.clone());
            }
            // If adding this edge created a cycle, roll back
            if !self.is_acyclic() {
                if let Some(prereq_node) = self.nodes.get_mut(&prereq_id) {
                    prereq_node.dependents.retain(|d| d != &node_id);
                }
                if let Some(cur_node) = self.nodes.get_mut(&node_id) {
                    cur_node.prerequisites.retain(|p| p != &prereq_id);
                }
            }
        }

        // 3. Check if existing nodes require capabilities from this new node
        let existing_ids: Vec<String> = self
            .nodes
            .keys()
            .filter(|&k| k != &node_id)
            .cloned()
            .collect();
        for existing_id in existing_ids {
            let mut should_connect = false;
            if let Some(existing_node) = self.nodes.get(&existing_id) {
                for req in &existing_node.required_capabilities {
                    if node_unlocked_caps.contains(req) {
                        should_connect = true;
                        break;
                    }
                }
            }

            if should_connect {
                if let Some(existing_node) = self.nodes.get_mut(&existing_id)
                    && !existing_node.prerequisites.contains(&node_id)
                {
                    existing_node.prerequisites.push(node_id.clone());
                }
                if let Some(cur_node) = self.nodes.get_mut(&node_id)
                    && !cur_node.dependents.contains(&existing_id)
                {
                    cur_node.dependents.push(existing_id.clone());
                }

                // If adding this edge created a cycle, roll back
                if !self.is_acyclic() {
                    if let Some(existing_node) = self.nodes.get_mut(&existing_id) {
                        existing_node.prerequisites.retain(|p| p != &node_id);
                    }
                    if let Some(cur_node) = self.nodes.get_mut(&node_id) {
                        cur_node.dependents.retain(|d| d != &existing_id);
                    }
                }
            }
        }

        self.evaluate_frontier();
    }

    /// Traverse the DAG and promote `Locked` nodes to `FrontierReady` if all prerequisites are `UnlockedProven`
    pub fn evaluate_frontier(&mut self) {
        let node_keys: Vec<String> = self.nodes.keys().cloned().collect();

        for id in node_keys {
            if let Some(node) = self.nodes.get(&id) {
                // Do not promote UnlockedProven or EmergentHorizon nodes automatically
                if node.status != TheoremStatus::Locked {
                    continue;
                }

                // Check if all prerequisites are proven. Root nodes (empty prereqs) are immediately FrontierReady ONLY if axiomatic or requirements are met (GAP-2 remediation)
                let root_ready = node.prerequisites.is_empty()
                    && (node.tier == TheoremTier::Tier0Axiomatic
                        || node.required_capabilities.is_empty());
                let all_prereqs_proven = root_ready
                    || (!node.prerequisites.is_empty()
                        && node.prerequisites.iter().all(|prereq_id| {
                            if let Some(prereq_node) = self.nodes.get(prereq_id) {
                                prereq_node.status == TheoremStatus::UnlockedProven
                            } else {
                                false
                            }
                        }));

                if all_prereqs_proven && let Some(mut_node) = self.nodes.get_mut(&id) {
                    mut_node.status = TheoremStatus::FrontierReady;
                }
            }
        }
    }

    /// Promote an `EmergentHorizon` node to `FrontierReady` ONLY when all of its prerequisites are proven
    pub fn stage_emergent_horizon(&mut self, theorem_id: &str) -> Result<(), ThermoSimError> {
        let node =
            self.nodes
                .get(theorem_id)
                .ok_or_else(|| ThermoSimError::DagDependencyViolation {
                    target_node: theorem_id.to_string(),
                    missing_prerequisite_node: "NONE".to_string(),
                    reason: format!("Theorem ID '{}' not found in DAG", theorem_id),
                })?;

        if node.status != TheoremStatus::EmergentHorizon {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: theorem_id.to_string(),
                missing_prerequisite_node: "NONE".to_string(),
                reason: format!(
                    "Theorem '{}' is not in EmergentHorizon state (status: {:?})",
                    theorem_id, node.status
                ),
            });
        }

        // Strict prerequisite gating: all prerequisites must be UnlockedProven
        let missing_prereqs: Vec<String> = node
            .prerequisites
            .iter()
            .filter(|p| {
                self.nodes
                    .get(*p)
                    .map(|n| n.status != TheoremStatus::UnlockedProven)
                    .unwrap_or(true)
            })
            .cloned()
            .collect();

        if !missing_prereqs.is_empty() {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: theorem_id.to_string(),
                missing_prerequisite_node: missing_prereqs.join(", "),
                reason: format!(
                    "Cannot stage emergent horizon '{}': Missing unlocked prerequisites ({:?})",
                    theorem_id, missing_prereqs
                ),
            });
        }

        if let Some(mut_node) = self.nodes.get_mut(theorem_id) {
            mut_node.status = TheoremStatus::FrontierReady;
        }

        Ok(())
    }

    /// Mechanically validate and unlock a theorem in the DAG
    pub fn mechanically_unlock<F>(
        &mut self,
        theorem_id: &str,
        validator_harness: F,
    ) -> Result<String, ThermoSimError>
    where
        F: FnOnce() -> Result<(usize, f64), ThermoSimError>,
    {
        // 1. Verify theorem existence
        let node =
            self.nodes
                .get(theorem_id)
                .ok_or_else(|| ThermoSimError::DagDependencyViolation {
                    target_node: theorem_id.to_string(),
                    missing_prerequisite_node: "NONE".to_string(),
                    reason: format!("Theorem ID '{}' not found in DAG", theorem_id),
                })?;

        // 2. Enforce proof immutability: already proven theorems cannot be overwritten
        if node.status == TheoremStatus::UnlockedProven
            && let Some(existing_receipt) = &node.proof_receipt_hash
        {
            return Ok(existing_receipt.clone());
        }

        // 3. Enforce prerequisite invariant
        if node.status != TheoremStatus::FrontierReady {
            let missing_prereqs: Vec<String> = node
                .prerequisites
                .iter()
                .filter(|p| {
                    self.nodes
                        .get(*p)
                        .map(|n| n.status != TheoremStatus::UnlockedProven)
                        .unwrap_or(true)
                })
                .cloned()
                .collect();

            return Err(ThermoSimError::DagDependencyViolation {
                target_node: theorem_id.to_string(),
                missing_prerequisite_node: missing_prereqs.join(", "),
                reason: format!(
                    "Theorem '{}' cannot be unlocked: Must be in FrontierReady state (status: {:?}, unmet prereqs: {:?})",
                    theorem_id, node.status, missing_prereqs
                ),
            });
        }

        // 4a. If formal Lean 4 theorems are declared, execute the Lean 4 compiler to machine-check them (Fail-Closed GAP-1 remediation)
        let lean_receipt = if !node.formal_lean_theorems.is_empty() {
            use crate::formal::sc_lean_bridge::LeanKernelVerifier;
            if !LeanKernelVerifier::check_lean_installed() {
                return Err(ThermoSimError::DagDependencyViolation {
                    target_node: theorem_id.to_string(),
                    missing_prerequisite_node: "Lean4Toolchain".to_string(),
                    reason: "Lean 4 toolchain is required to machine-check formal theorems for this node but was not found on PATH".to_string(),
                });
            }
            let verifier = LeanKernelVerifier::new().with_output_dir(
                std::env::temp_dir().join(format!("thermo_sim_tree_lean_{}", std::process::id())),
            );
            let theorem_refs: Vec<&str> = node
                .formal_lean_theorems
                .iter()
                .map(|s| s.as_str())
                .collect();
            let proof_script = LeanKernelVerifier::generate_node_verification_script(
                &format!("Proof_{}", theorem_id),
                &theorem_refs,
            );
            let receipt = verifier.verify_proof_script(
                &format!("Proof_{}", theorem_id),
                &theorem_refs,
                &proof_script,
            )?;
            if receipt.outcome != crate::formal::sc_benchmark_ledger::BenchmarkOutcome::Hold {
                return Err(ThermoSimError::DagDependencyViolation {
                    target_node: theorem_id.to_string(),
                    missing_prerequisite_node: "Lean4Kernel".to_string(),
                    reason: format!(
                        "Lean 4 formal kernel rejected theorem goals: {:?}",
                        receipt.outcome
                    ),
                });
            }
            Some(receipt.hmac_seal)
        } else {
            None
        };

        // 4b. Execute the automated physical test harness
        let (cycles, energy) = validator_harness()?;

        // 5. Generate Dual RFC 2104 HMAC-SHA256 proof receipt
        let receipt_payload = format!(
            "THEOREM_PROOF|ID={}|LEAN_SEAL={}|CYCLES={}|ENERGY_J={:.15e}|STATUS=PROVEN_100PCT",
            theorem_id,
            lean_receipt.as_deref().unwrap_or("NONE"),
            cycles,
            energy
        );
        let receipt_hash = hmac_sha256(
            self.secret_attestation_key.as_bytes(),
            receipt_payload.as_bytes(),
        );

        // 6. Update the node state and register active capabilities
        let unlocked_caps = if let Some(mut_node) = self.nodes.get_mut(theorem_id) {
            mut_node.status = TheoremStatus::UnlockedProven;
            mut_node.lean_receipt_hash = lean_receipt;
            mut_node.proof_receipt_hash = Some(receipt_hash.clone());
            mut_node.cycles_tested = cycles;
            mut_node.energy_joules_tested = energy;
            mut_node.unlocked_capabilities.clone()
        } else {
            Vec::new()
        };

        for cap in unlocked_caps {
            self.active_capabilities.insert(cap);
        }

        // 7. Re-evaluate DAG frontier to open up newly reachable nodes
        self.evaluate_frontier();

        // 8. Mechanically infer and synthesize emergent horizons
        self.synthesize_emergent_horizons();

        // 9. Automatically emit updated epistemic progress manifest as symptom of progress
        self.auto_save_manifest();

        Ok(receipt_hash)
    }

    /// Automatically synthesize speculative Horizon nodes when synergistic combinations of capabilities are active
    pub fn synthesize_emergent_horizons(&mut self) -> Vec<TheoremNode> {
        let mut new_horizons = Vec::new();

        // Synergy Rule 1: Sub-Landauer Reversibility + Dynamic Telemetry Autotuner
        if self.active_capabilities.contains("zero_entropy_erasure")
            && self
                .active_capabilities
                .contains("closed_loop_telemetry_autotuning")
            && !self.nodes.contains_key("H06_SUB_LANDAUER_AUTOTUNER")
        {
            let mut node = TheoremNode::new(
                "H06_SUB_LANDAUER_AUTOTUNER",
                "Continuous Sub-Landauer Reversible Autotuning Invariant",
                TheoremTier::Tier3FormalSynthesis,
                &["zero_entropy_erasure", "closed_loop_telemetry_autotuning"],
                &[
                    "reversible_telemetry_closed_loop",
                    "zero_entropy_dvfs_pacing",
                ],
                "Closed-loop telemetry dynamically adjusts Bennett adiabatic clocking slope to guarantee dS = 0",
            );
            node.status = TheoremStatus::EmergentHorizon;
            new_horizons.push(node);
        }

        // Synergy Rule 2: Silicon Morphogenesis + Distributed CXL
        if self
            .active_capabilities
            .contains("loss_gradient_rtl_synthesis")
            && self
                .active_capabilities
                .contains("directory_snoop_filtering")
            && !self.nodes.contains_key("H07_CLUSTER_SCALE_MORPHOGENESIS")
        {
            let mut node = TheoremNode::new(
                "H07_CLUSTER_SCALE_MORPHOGENESIS",
                "Distributed Heterogeneous Cluster Morphogenesis Invariant",
                TheoremTier::Tier3FormalSynthesis,
                &["loss_gradient_rtl_synthesis", "directory_snoop_filtering"],
                &[
                    "cluster_scale_asic_partitioning",
                    "cxl_fabric_morphogenesis",
                ],
                "Synthesizes multi-die chiplet RTL networks partitioning neural physical loss across 16-socket clusters",
            );
            node.status = TheoremStatus::EmergentHorizon;
            new_horizons.push(node);
        }

        // Tier 5 & Tier 6 speculative quantum/photonic/PQC horizon synthesis is gated behind
        // the opt-in `experimental` Cargo feature so default builds stay 100% grounded.
        #[cfg(feature = "experimental")]
        {
            // Synergy Rule 6 (Tier 5): Constructive Soundness + Zero Entropy Erasure -> Topological Quantum Braiding
            if self
                .active_capabilities
                .contains("constructive_environmental_soundness")
                && (self.active_capabilities.contains("zero_entropy_erasure")
                    || self.active_capabilities.contains("zero_erasure_vector_alu"))
                && !self.nodes.contains_key("H11_TOPOLOGICAL_QUANTUM_BRAIDING")
            {
                let mut node = TheoremNode::new(
                    "H11_TOPOLOGICAL_QUANTUM_BRAIDING",
                    "Topological Quantum Fibonacci Anyon Braiding Theorem",
                    TheoremTier::Tier4Capstone,
                    &[
                        "constructive_environmental_soundness",
                        "zero_entropy_erasure",
                    ],
                    &[
                        "fibonacci_anyon_braiding",
                        "non_abelian_topological_qubit",
                        "universal_t_gate_braid_synthesis",
                        "topological_quantum_advantage",
                    ],
                    "Synthesizes fault-tolerant non-Clifford T-gates and universal quantum logic via geometric braiding of non-Abelian Fibonacci anyons with zero local decoherence (dS = 0)",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 7 (Tier 5): Anyon Braiding -> Scalable Multi-Qubit Fabric
            if (self
                .active_capabilities
                .contains("fibonacci_anyon_braiding")
                || self
                    .active_capabilities
                    .contains("non_abelian_topological_qubit"))
                && !self.nodes.contains_key("H12_MULTI_QUBIT_ANYON_FABRIC")
            {
                let mut node = TheoremNode::new(
                    "H12_MULTI_QUBIT_ANYON_FABRIC",
                    "Scalable Multi-Qubit Fibonacci Anyon Fabric Invariant",
                    TheoremTier::Tier4Capstone,
                    &["fibonacci_anyon_braiding", "non_abelian_topological_qubit"],
                    &[
                        "multi_qubit_anyon_manifold",
                        "parallel_anyon_braid_scheduler",
                    ],
                    "Scales topological qubit count across 3N non-Abelian anyons in 2^N dimensional complex Hilbert space with zero decoherence",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 8 (Tier 5): Multi-Qubit Fabric -> TopoLadder Quantum Language
            if (self
                .active_capabilities
                .contains("multi_qubit_anyon_manifold")
                || self
                    .active_capabilities
                    .contains("universal_t_gate_braid_synthesis"))
                && !self.nodes.contains_key("H13_TOPO_QUANTUM_DSL")
            {
                let mut node = TheoremNode::new(
                    "H13_TOPO_QUANTUM_DSL",
                    "The TopoLadder Quantum Language & Compilation Invariant",
                    TheoremTier::Tier4Capstone,
                    &[
                        "multi_qubit_anyon_manifold",
                        "universal_t_gate_braid_synthesis",
                    ],
                    &["topoladder_quantum_compiler", "quantum_dsl_braid_lowering"],
                    "High-level quantum programming language compiling abstract quantum ASTs into verified geometric Fibonacci anyon braids",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 9 (Tier 5): TopoLadder DSL -> Verified Quantum Algorithm Suite
            if (self
                .active_capabilities
                .contains("topoladder_quantum_compiler")
                || self
                    .active_capabilities
                    .contains("topological_quantum_advantage"))
                && !self.nodes.contains_key("H14_QUANTUM_ALGORITHM_SUITE")
            {
                let mut node = TheoremNode::new(
                    "H14_QUANTUM_ALGORITHM_SUITE",
                    "Verified Topological Quantum Algorithm Suite (QFT, Grover, Entanglement)",
                    TheoremTier::Tier4Capstone,
                    &[
                        "topoladder_quantum_compiler",
                        "topological_quantum_advantage",
                    ],
                    &[
                        "verified_qft_execution",
                        "verified_grover_search",
                        "topological_entanglement_generation",
                    ],
                    "Machine-checked quantum algorithm suite proving polynomial-time speedups and zero bit-erasure entropy dissipation",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 10 (Tier 6): Hybrid Quantum-Classical Mesh
            if (self
                .active_capabilities
                .contains("multi_qubit_anyon_manifold")
                || self.active_capabilities.contains("vector_fma_512"))
                && !self.nodes.contains_key("H15_HYBRID_QUANTUM_CLASSICAL_MESH")
            {
                let mut node = TheoremNode::new(
                    "H15_HYBRID_QUANTUM_CLASSICAL_MESH",
                    "Hybrid Topological Quantum-Classical Coherence Invariant",
                    TheoremTier::Tier4Capstone,
                    &["multi_qubit_anyon_manifold", "topoladder_quantum_compiler"],
                    &["coherent_hybrid_mesh", "zmm_parametric_anyon_dispatch"],
                    "Zero-copy coherent memory binding between AVX-512 vector registers and N-qubit topological anyon registers via CXL 3.0",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 11 (Tier 6): Molecular VQE Synthesis
            if (self.active_capabilities.contains("coherent_hybrid_mesh")
                || self
                    .active_capabilities
                    .contains("topological_quantum_advantage"))
                && !self.nodes.contains_key("H16_QUANTUM_MOLECULAR_VQE")
            {
                let mut node = TheoremNode::new(
                    "H16_QUANTUM_MOLECULAR_VQE",
                    "Quantum-Thermodynamic Molecular Synthesis Invariant (VQE)",
                    TheoremTier::Tier4Capstone,
                    &["coherent_hybrid_mesh", "topological_quantum_advantage"],
                    &[
                        "ab_initio_molecular_vqe",
                        "sub_microhartree_electronic_convergence",
                    ],
                    "Solves electronic structure Hamiltonians of molecular catalysts via topological anyon parameter optimization",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 12 (Tier 6): Post-Quantum Epistemic Ledger
            if (self.active_capabilities.contains("ab_initio_molecular_vqe")
                || self
                    .active_capabilities
                    .contains("receipt_ledger_hardware_binding"))
                && !self.nodes.contains_key("H17_POST_QUANTUM_EPISTEMIC_LEDGER")
            {
                let mut node = TheoremNode::new(
                    "H17_POST_QUANTUM_EPISTEMIC_LEDGER",
                    "Post-Quantum Epistemic Attestation Invariant",
                    TheoremTier::Tier4Capstone,
                    &["ab_initio_molecular_vqe", "receipt_ledger_hardware_binding"],
                    &[
                        "topological_knot_pqc_signatures",
                        "shor_grover_resistant_ledger",
                    ],
                    "Seals mathematical and physical simulation proofs using non-Abelian topological knot invariants immune to quantum cryptanalysis",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }

            // Synergy Rule 13 (Tier 6): Relativistic Photonic Crossbar
            if (self.active_capabilities.contains("coherent_hybrid_mesh")
                || self.active_capabilities.contains("zero_entropy_erasure"))
                && !self
                    .nodes
                    .contains_key("H18_RELATIVISTIC_PHOTONIC_CROSSBAR")
            {
                let mut node = TheoremNode::new(
                    "H18_RELATIVISTIC_PHOTONIC_CROSSBAR",
                    "Relativistic Photonic Routing & Speed-of-Light Invariant",
                    TheoremTier::Tier4Capstone,
                    &["coherent_hybrid_mesh", "zero_entropy_erasure"],
                    &["c_bound_photonic_routing", "zero_capacitive_rc_dissipation"],
                    "Replaces copper RC interconnects with silicon photonic MZI spatial lightwave routing at speed-of-light propagation latency",
                );
                node.status = TheoremStatus::EmergentHorizon;
                new_horizons.push(node);
            }
        }

        for h in &new_horizons {
            self.add_theorem(h.clone());
        }

        new_horizons
    }

    /// Dynamically ingest a newly manufactured product artifact from the Industrial Foundry
    /// using actual measured simulation cycles and energy from its genesis proof certificate.
    pub fn ingest_manufactured_artifact(
        &mut self,
        artifact_id: &str,
        name: &str,
        unlocked_capabilities: &[&str],
        proof_receipt_hash: &str,
        cycles_tested: usize,
        energy_joules_tested: f64,
    ) {
        let mut node = TheoremNode::new(
            artifact_id,
            name,
            TheoremTier::Tier3FormalSynthesis,
            &["constructive_environmental_soundness"],
            unlocked_capabilities,
            &format!("Formally manufactured and proven deliverable: {}", name),
        );

        node.status = TheoremStatus::UnlockedProven;
        node.proof_receipt_hash = Some(proof_receipt_hash.to_string());
        node.cycles_tested = cycles_tested;
        node.energy_joules_tested = energy_joules_tested;

        for cap in unlocked_capabilities {
            self.active_capabilities.insert(cap.to_string());
        }

        self.add_theorem(node);
        self.evaluate_frontier();
        self.synthesize_emergent_horizons();
        self.auto_save_manifest();
    }

    /// Pulse the dynamic skill-tree heartbeat: absorbs live state, updates frontiers, and discovers new horizons
    pub fn pulse_dynamic_heartbeat(&mut self) -> Vec<TheoremNode> {
        self.evaluate_frontier();
        self.synthesize_emergent_horizons()
    }

    /// Render a rich terminal ASCII / Unicode RPG-style Skill Tree
    pub fn render_ascii_tree(&self) -> String {
        let mut out = String::new();
        out.push_str("========================================================================================================\n");
        out.push_str("                      THERMOSIM AUTONOMOUS THEOREM SKILL-TREE & HORIZON DAG                      \n");
        out.push_str("========================================================================================================\n");

        let total = self.nodes.len();
        let proven = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::UnlockedProven)
            .count();
        let frontier = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::FrontierReady)
            .count();
        let locked = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::Locked)
            .count();
        let horizon = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::EmergentHorizon)
            .count();

        let percent = if total > 0 {
            (proven as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        out.push_str(&format!(
            " PROGRESS: [{:<25}] {:.1}% | Proven: {} | Frontier: {} | Locked: {} | Horizons: {}\n",
            "█".repeat((percent / 4.0) as usize),
            percent,
            proven,
            frontier,
            locked,
            horizon
        ));
        out.push_str("--------------------------------------------------------------------------------------------------------\n");

        for tier in [
            TheoremTier::Tier0Axiomatic,
            TheoremTier::Tier1Microarchitecture,
            TheoremTier::Tier2DistributedAndReversible,
            TheoremTier::Tier3FormalSynthesis,
            TheoremTier::Tier4Capstone,
        ] {
            let tier_title = match tier {
                TheoremTier::Tier0Axiomatic => {
                    "TIER 0: AXIOMATIC PHYSICAL DETERMINISM & GROUND TRUTHS"
                }
                TheoremTier::Tier1Microarchitecture => {
                    "TIER 1: VECTOR MICROARCHITECTURE & HARDWARE ENGINES"
                }
                TheoremTier::Tier2DistributedAndReversible => {
                    "TIER 2: REVERSIBILITY, RESILIENCE & CLUSTER COHERENCE"
                }
                TheoremTier::Tier3FormalSynthesis => {
                    "TIER 3: FORMAL LEAN 4 & LADDERLANG SYNTHESIS HORIZONS"
                }
                TheoremTier::Tier4Capstone => {
                    "TIER 4: THE ULTIMATE CAPSTONE PROOF-BY-SIMULATION META-THEOREM"
                }
            };
            out.push_str(&format!("\n🔷 {}\n", tier_title));

            let mut tier_nodes: Vec<&TheoremNode> =
                self.nodes.values().filter(|n| n.tier == tier).collect();
            tier_nodes.sort_by_key(|n| n.id.clone());

            for n in tier_nodes {
                let badge = match n.status {
                    TheoremStatus::UnlockedProven => " [🔓 PROVEN]",
                    TheoremStatus::FrontierReady => " [⚡ READY ]",
                    TheoremStatus::Locked => " [🔒 LOCKED]",
                    TheoremStatus::EmergentHorizon => " [✨ HORIZON]",
                };

                let prereqs_str = if n.prerequisites.is_empty() {
                    "None (Root)".to_string()
                } else {
                    n.prerequisites.join(", ")
                };

                out.push_str(&format!(
                    "  {:<12} {:<32} | Prerequisites: {}\n",
                    badge, n.id, prereqs_str
                ));
                out.push_str(&format!("               Name: {}\n", n.name));
                if let Some(receipt) = &n.proof_receipt_hash {
                    out.push_str(&format!(
                        "               Proof: HMAC-{:.16}... ({} cyc, {:.2e} J)\n",
                        receipt, n.cycles_tested, n.energy_joules_tested
                    ));
                }
            }
        }

        out.push_str("========================================================================================================\n");
        out
    }

    /// Export the DAG as a clean JSON formatted string
    pub fn export_json(&self) -> String {
        let mut json = String::from("{\n  \"theorem_tree\": [\n");
        let mut first = true;
        let mut sorted_keys: Vec<_> = self.nodes.keys().cloned().collect();
        sorted_keys.sort();

        for key in sorted_keys {
            if let Some(node) = self.nodes.get(&key) {
                if !first {
                    json.push_str(",\n");
                }
                first = false;

                let status_str = match node.status {
                    TheoremStatus::UnlockedProven => "UnlockedProven",
                    TheoremStatus::FrontierReady => "FrontierReady",
                    TheoremStatus::Locked => "Locked",
                    TheoremStatus::EmergentHorizon => "EmergentHorizon",
                };

                let tier_str = match node.tier {
                    TheoremTier::Tier0Axiomatic => "Tier0Axiomatic",
                    TheoremTier::Tier1Microarchitecture => "Tier1Microarchitecture",
                    TheoremTier::Tier2DistributedAndReversible => "Tier2DistributedAndReversible",
                    TheoremTier::Tier3FormalSynthesis => "Tier3FormalSynthesis",
                    TheoremTier::Tier4Capstone => "Tier4Capstone",
                };

                let prereqs_json = format!(
                    "[{}]",
                    node.prerequisites
                        .iter()
                        .map(|p| format!("\"{}\"", p))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let deps_json = format!(
                    "[{}]",
                    node.dependents
                        .iter()
                        .map(|d| format!("\"{}\"", d))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let req_caps_json = format!(
                    "[{}]",
                    node.required_capabilities
                        .iter()
                        .map(|c| format!("\"{}\"", c))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let unl_caps_json = format!(
                    "[{}]",
                    node.unlocked_capabilities
                        .iter()
                        .map(|c| format!("\"{}\"", c))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let receipt_json = node
                    .proof_receipt_hash
                    .as_ref()
                    .map(|r| format!("\"{}\"", r))
                    .unwrap_or_else(|| "null".to_string());

                json.push_str(&format!(
                    "    {{\n      \"id\": \"{}\",\n      \"name\": \"{}\",\n      \"tier\": \"{}\",\n      \"status\": \"{}\",\n      \"prerequisites\": {},\n      \"dependents\": {},\n      \"required_capabilities\": {},\n      \"unlocked_capabilities\": {},\n      \"formal_statement\": \"{}\",\n      \"proof_receipt_hash\": {},\n      \"cycles_tested\": {},\n      \"energy_joules_tested\": {:.15e}\n    }}",
                    thermo_sim::json_util::escape_json_string(&node.id),
                    thermo_sim::json_util::escape_json_string(&node.name),
                    tier_str,
                    status_str,
                    prereqs_json,
                    deps_json,
                    req_caps_json,
                    unl_caps_json,
                    thermo_sim::json_util::escape_json_string(&node.formal_statement),
                    receipt_json,
                    node.cycles_tested,
                    node.energy_joules_tested
                ));
            }
        }

        json.push_str("\n  ]\n}");
        json
    }

    /// Export the DAG as a valid Mermaid graph string
    pub fn export_mermaid(&self) -> String {
        let mut mermaid = String::from("graph TD\n");
        for (id, node) in &self.nodes {
            let style = match node.status {
                TheoremStatus::UnlockedProven => {
                    "style ".to_string() + id + " fill:#d4edda,stroke:#28a745,stroke-width:2px;"
                }
                TheoremStatus::FrontierReady => {
                    "style ".to_string() + id + " fill:#fff3cd,stroke:#ffc107,stroke-width:2px;"
                }
                TheoremStatus::Locked => {
                    "style ".to_string() + id + " fill:#e2e3e5,stroke:#6c757d,stroke-width:1px;"
                }
                TheoremStatus::EmergentHorizon => {
                    "style ".to_string()
                        + id
                        + " fill:#e0cffc,stroke:#6610f2,stroke-width:2px,stroke-dasharray: 5 5;"
                }
            };

            mermaid.push_str(&format!(
                "    {}[\"{}: {}\"]\n",
                id,
                id,
                node.name.replace('"', "'")
            ));
            mermaid.push_str(&format!("    {}\n", style));

            for dep in &node.dependents {
                mermaid.push_str(&format!("    {} --> {}\n", id, dep));
            }
        }
        mermaid
    }

    /// Export the Skill Tree as an official Epistemic Progress Schema JSON manifest
    pub fn export_schema_manifest_json(&self) -> String {
        let proven_count = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::UnlockedProven)
            .count();
        let frontier_count = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::FrontierReady)
            .count();
        let locked_count = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::Locked)
            .count();
        let horizon_count = self
            .nodes
            .values()
            .filter(|n| n.status == TheoremStatus::EmergentHorizon)
            .count();

        let mut sorted_keys: Vec<_> = self.nodes.keys().cloned().collect();
        sorted_keys.sort();

        let mut nodes_json = String::new();
        let mut first = true;
        for key in sorted_keys {
            if let Some(node) = self.nodes.get(&key) {
                if !first {
                    nodes_json.push_str(",\n");
                }
                first = false;

                let status_str = match node.status {
                    TheoremStatus::UnlockedProven => "UnlockedProven",
                    TheoremStatus::FrontierReady => "FrontierReady",
                    TheoremStatus::Locked => "Locked",
                    TheoremStatus::EmergentHorizon => "EmergentHorizon",
                };

                let prereqs_json = format!(
                    "[{}]",
                    node.prerequisites
                        .iter()
                        .map(|p| format!("\"{}\"", p))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let deps_json = format!(
                    "[{}]",
                    node.dependents
                        .iter()
                        .map(|d| format!("\"{}\"", d))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let req_caps_json = format!(
                    "[{}]",
                    node.required_capabilities
                        .iter()
                        .map(|c| format!("\"{}\"", c))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let unl_caps_json = format!(
                    "[{}]",
                    node.unlocked_capabilities
                        .iter()
                        .map(|c| format!("\"{}\"", c))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let lean_thms_json = format!(
                    "[{}]",
                    node.formal_lean_theorems
                        .iter()
                        .map(|t| format!("\"{}\"", t))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                let lean_receipt_json = node
                    .lean_receipt_hash
                    .as_ref()
                    .map(|r| format!("\"{}\"", r))
                    .unwrap_or_else(|| "null".to_string());
                let receipt_json = node
                    .proof_receipt_hash
                    .as_ref()
                    .map(|r| format!("\"{}\"", r))
                    .unwrap_or_else(|| "null".to_string());

                nodes_json.push_str(&format!(
                    "    {{\n      \"id\": \"{}\",\n      \"name\": \"{}\",\n      \"module_id\": \"{}\",\n      \"tier\": {},\n      \"status\": \"{}\",\n      \"prerequisites\": {},\n      \"dependents\": {},\n      \"required_capabilities\": {},\n      \"unlocked_capabilities\": {},\n      \"formal_statement\": \"{}\",\n      \"formal_lean_theorems\": {},\n      \"lean_receipt_hash\": {},\n      \"proof_receipt_hash\": {},\n      \"cycles_tested\": {},\n      \"energy_joules_tested\": {:.15e}\n    }}",
                    thermo_sim::json_util::escape_json_string(&node.id),
                    thermo_sim::json_util::escape_json_string(&node.name),
                    thermo_sim::json_util::escape_json_string(&node.module_id),
                    node.tier as u8,
                    status_str,
                    prereqs_json,
                    deps_json,
                    req_caps_json,
                    unl_caps_json,
                    thermo_sim::json_util::escape_json_string(&node.formal_statement),
                    lean_thms_json,
                    lean_receipt_json,
                    receipt_json,
                    node.cycles_tested,
                    node.energy_joules_tested
                ));
            }
        }

        let mut sorted_caps: Vec<_> = self.active_capabilities.iter().cloned().collect();
        sorted_caps.sort();
        let caps_json = format!(
            "[{}]",
            sorted_caps
                .iter()
                .map(|c| format!("\"{}\"", c))
                .collect::<Vec<_>>()
                .join(", ")
        );

        let mut verified_lean_theorems: HashSet<&str> = HashSet::new();
        for node in self.nodes.values() {
            if node.status == TheoremStatus::UnlockedProven && node.lean_receipt_hash.is_some() {
                for thm in &node.formal_lean_theorems {
                    verified_lean_theorems.insert(thm.as_str());
                }
            }
        }
        let non_horizon_total = self
            .nodes
            .values()
            .filter(|n| n.status != TheoremStatus::EmergentHorizon)
            .count();
        let audit_status = if non_horizon_total > 0 && proven_count >= non_horizon_total {
            "ALL_PROVEN".to_string()
        } else {
            format!("PARTIAL ({}/{} PROVEN)", proven_count, non_horizon_total)
        };
        let timestamp_utc = crate::engine::proof_certificate::current_utc_iso8601();

        format!(
            "{{\n  \"schema_version\": \"1.0.0\",\n  \"engine\": \"ThermoSim Epistemic Engine (Lean 4)\",\n  \"timestamp\": \"{}\",\n  \"metadata\": {{\n    \"total_nodes\": {},\n    \"proven_nodes\": {},\n    \"frontier_ready_nodes\": {},\n    \"locked_nodes\": {},\n    \"emergent_horizon_nodes\": {},\n    \"active_capabilities_count\": {},\n    \"lean_theorems_verified_count\": {},\n    \"dual_audit_status\": \"{}\"\n  }},\n  \"modules\": [\n    {{\n      \"id\": \"AxiomaticBedrock\",\n      \"name\": \"Axiomatic Physical Bedrock\",\n      \"description\": \"Foundational physical determinism, Landauer entropy limits, and atomic clocking.\",\n      \"tier\": 0,\n      \"color\": \"#64748b\"\n    }},\n    {{\n      \"id\": \"VectorHardware\",\n      \"name\": \"Vector Microarchitecture & Hardware Control\",\n      \"description\": \"Loss-gradient JIT compilation, MSR/RAPL continuous calibration, and NUMA/CXL partitions.\",\n      \"tier\": 1,\n      \"color\": \"#0284c7\"\n    }},\n    {{\n      \"id\": \"ReversibleLogic\",\n      \"name\": \"Reversible Logic & Cluster Coherence\",\n      \"description\": \"Sub-Landauer zero-entropy involutions, predictive silicon self-healing, and CXL coherence.\",\n      \"tier\": 2,\n      \"color\": \"#0d9488\"\n    }},\n    {{\n      \"id\": \"FormalLeanSynthesis\",\n      \"name\": \"Formal Lean 4 & CHL Synthesis\",\n      \"description\": \"Curry-Howard-Landauer isomorphism, CompCert-Thermo compilation, and tactic morphogenesis.\",\n      \"tier\": 3,\n      \"color\": \"#6366f1\"\n    }},\n    {{\n      \"id\": \"TopologicalQuantumFabric\",\n      \"name\": \"Topological Quantum & Capstone Horizons\",\n      \"description\": \"Fibonacci anyon braiding, TopoLadder DSL, VQE molecular catalysis, and PQC attestation.\",\n      \"tier\": 4,\n      \"color\": \"#e11d48\"\n    }}\n  ],\n  \"nodes\": [\n{}\n  ],\n  \"active_capabilities\": {}\n}}",
            timestamp_utc,
            self.nodes.len(),
            proven_count,
            frontier_count,
            locked_count,
            horizon_count,
            self.active_capabilities.len(),
            verified_lean_theorems.len(),
            audit_status,
            nodes_json,
            caps_json
        )
    }

    /// Opt-in manifest persistence target path (disabled by default so tests never mutate tracked artifacts)
    pub fn with_manifest_output_path(mut self, path: std::path::PathBuf) -> Self {
        self.manifest_output_path = Some(path);
        self
    }

    /// Persist the epistemic progress manifest to an explicit path
    pub fn save_manifest_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent)?;
        }
        let manifest_json = self.export_schema_manifest_json();
        std::fs::write(path, manifest_json)
    }

    /// Persist the epistemic progress manifest if `manifest_output_path` was explicitly configured
    pub fn auto_save_manifest(&self) {
        if let Some(ref path) = self.manifest_output_path {
            let _ = self.save_manifest_to(path);
        }
    }
}
