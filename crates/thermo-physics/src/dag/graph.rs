//! First-Principles Physical Dependency Graph & Topological Engine (`PhysicsDag`)
//!
//! Enforces strict physical dependency contracts from Level 0 (Physics) to Level 5 (Compiler Router).

use crate::dag::node::*;
use crate::types::errors::ThermoSimError;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone)]
pub struct PhysicsDag {
    pub nodes: HashMap<DagNodeId, PhysicsDagNode>,
}

impl Default for PhysicsDag {
    fn default() -> Self {
        let mut graph = Self {
            nodes: HashMap::new(),
        };
        graph.build_master_physics_dag();
        graph
    }
}

impl PhysicsDag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build the master First-Principles Physical Dependency DAG
    fn build_master_physics_dag(&mut self) {
        // Level 0: Physics (No dependencies)
        self.add_node(PhysicsDagNode::new(DagNodeId::Phys001LandauerLimit, vec![]));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Phys002BoltzmannTyranny,
            vec![],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Phys003DielectricBreakdown,
            vec![],
        ));
        self.add_node(PhysicsDagNode::new(DagNodeId::Phys004RcWireDelay, vec![]));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Phys005SenseAmpThreshold,
            vec![],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Phys006PackageTdpCeiling,
            vec![],
        ));

        // Level 1: Semiconductor Devices
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Dev101NmosTransistor,
            vec![
                DagNodeId::Phys002BoltzmannTyranny,
                DagNodeId::Phys003DielectricBreakdown,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Dev102PmosTransistor,
            vec![
                DagNodeId::Phys002BoltzmannTyranny,
                DagNodeId::Phys003DielectricBreakdown,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Dev103SramCell6T,
            vec![
                DagNodeId::Phys001LandauerLimit,
                DagNodeId::Phys005SenseAmpThreshold,
                DagNodeId::Dev101NmosTransistor,
                DagNodeId::Dev102PmosTransistor,
            ],
        ));

        // Level 2: CMOS Logic & Registers
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Logic201Inverter,
            vec![
                DagNodeId::Dev101NmosTransistor,
                DagNodeId::Dev102PmosTransistor,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Logic202Nand2,
            vec![
                DagNodeId::Dev101NmosTransistor,
                DagNodeId::Dev102PmosTransistor,
                DagNodeId::Phys001LandauerLimit,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Logic203Nor2,
            vec![
                DagNodeId::Dev101NmosTransistor,
                DagNodeId::Dev102PmosTransistor,
                DagNodeId::Phys001LandauerLimit,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Logic204FanOutDriveController,
            vec![
                DagNodeId::Logic201Inverter,
                DagNodeId::Logic202Nand2,
                DagNodeId::Logic203Nor2,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Logic205ZmmRegister512,
            vec![DagNodeId::Dev103SramCell6T, DagNodeId::Phys001LandauerLimit],
        ));

        // Level 3: SIMD ALU & Cache Memory Hierarchy
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Alu301VpAlu512,
            vec![
                DagNodeId::Logic201Inverter,
                DagNodeId::Logic202Nand2,
                DagNodeId::Logic203Nor2,
                DagNodeId::Logic204FanOutDriveController,
                DagNodeId::Logic205ZmmRegister512,
                DagNodeId::Phys004RcWireDelay,
                DagNodeId::Phys006PackageTdpCeiling,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Mem302L1DataCache32K,
            vec![
                DagNodeId::Dev103SramCell6T,
                DagNodeId::Phys004RcWireDelay,
                DagNodeId::Phys005SenseAmpThreshold,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Mem303L2Cache1M,
            vec![
                DagNodeId::Mem302L1DataCache32K,
                DagNodeId::Phys004RcWireDelay,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Mem304L3VCache96M,
            vec![DagNodeId::Mem303L2Cache1M, DagNodeId::Phys004RcWireDelay],
        ));

        // Level 4: Core & Multi-Core Assemblies
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Core401CoreModule7800X3D,
            vec![
                DagNodeId::Alu301VpAlu512,
                DagNodeId::Logic205ZmmRegister512,
                DagNodeId::Mem304L3VCache96M,
                DagNodeId::Phys006PackageTdpCeiling,
            ],
        ));
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Proc402MultiCoreProcessor7800X3D,
            vec![
                DagNodeId::Core401CoreModule7800X3D,
                DagNodeId::Phys006PackageTdpCeiling,
            ],
        ));

        // Level 5: Compiler / Bit-Slice Pipeline Router
        self.add_node(PhysicsDagNode::new(
            DagNodeId::Compiler501BitSlicePipelineRouter,
            vec![
                DagNodeId::Proc402MultiCoreProcessor7800X3D,
                DagNodeId::Core401CoreModule7800X3D,
            ],
        ));
    }

    pub fn add_node(&mut self, node: PhysicsDagNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    /// Perform a topological sort of the physical DAG to verify zero cycles
    pub fn topological_sort(&self) -> Result<Vec<DagNodeId>, ThermoSimError> {
        let mut in_degree: HashMap<DagNodeId, usize> = HashMap::new();
        let mut adj_list: HashMap<DagNodeId, Vec<DagNodeId>> = HashMap::new();

        for node_id in self.nodes.keys() {
            in_degree.insert(node_id.clone(), 0);
            adj_list.insert(node_id.clone(), vec![]);
        }

        for (node_id, node) in &self.nodes {
            for dep in &node.dependencies {
                adj_list.get_mut(dep).unwrap().push(node_id.clone());
                *in_degree.get_mut(node_id).unwrap() += 1;
            }
        }

        let mut queue: VecDeque<DagNodeId> = VecDeque::new();
        for (node_id, &degree) in &in_degree {
            if degree == 0 {
                queue.push_back(node_id.clone());
            }
        }

        let mut sorted_nodes = Vec::new();
        while let Some(curr) = queue.pop_front() {
            sorted_nodes.push(curr.clone());
            if let Some(neighbors) = adj_list.get(&curr) {
                for neighbor in neighbors {
                    let degree = in_degree.get_mut(neighbor).unwrap();
                    *degree -= 1;
                    if *degree == 0 {
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        if sorted_nodes.len() != self.nodes.len() {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: "PHYSICS_DAG_ROOT".to_string(),
                missing_prerequisite_node: "CYCLE_DETECTED".to_string(),
                reason: "Cycle detected in First-Principles Physics DAG!".to_string(),
            });
        }

        Ok(sorted_nodes)
    }

    /// Validate transitive dependency contract for a target node down to Level 0 Physics
    pub fn validate_node_transitive(&self, target_id: &DagNodeId) -> Result<(), ThermoSimError> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(target_id.clone());

        while let Some(curr_id) = queue.pop_front() {
            if !visited.insert(curr_id.clone()) {
                continue;
            }

            let node =
                self.nodes
                    .get(&curr_id)
                    .ok_or_else(|| ThermoSimError::DagDependencyViolation {
                        target_node: target_id.name().to_string(),
                        missing_prerequisite_node: curr_id.name().to_string(),
                        reason: "Node missing from physical DAG!".to_string(),
                    })?;

            if !node.is_valid {
                return Err(ThermoSimError::DagDependencyViolation {
                    target_node: target_id.name().to_string(),
                    missing_prerequisite_node: curr_id.name().to_string(),
                    reason: format!(
                        "Prerequisite node '{}' is currently INVALID due to physical law refusal!",
                        curr_id.name()
                    ),
                });
            }

            for dep in &node.dependencies {
                queue.push_back(dep.clone());
            }
        }

        Ok(())
    }

    /// Invalidate a node (e.g. on physics refusal) and cascade invalidation upward to all dependent nodes
    pub fn invalidate_node_and_dependents(&mut self, invalidated_id: &DagNodeId) {
        if let Some(node) = self.nodes.get_mut(invalidated_id) {
            node.is_valid = false;
        }

        let mut changed = true;
        while changed {
            changed = false;
            let current_nodes = self.nodes.clone();
            for (node_id, node) in &current_nodes {
                if !node.is_valid {
                    continue;
                }
                for dep in &node.dependencies {
                    if let Some(dep_node) = current_nodes.get(dep)
                        && !dep_node.is_valid
                    {
                        self.nodes.get_mut(node_id).unwrap().is_valid = false;
                        changed = true;
                    }
                }
            }
        }
    }

    /// Validate that all nodes in the DAG are reachable from the top-level compiler target (zero dangling nodes)
    pub fn validate_no_dangling_nodes(&self, target_id: &DagNodeId) -> Result<(), ThermoSimError> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(target_id.clone());

        while let Some(curr) = queue.pop_front() {
            if !visited.insert(curr.clone()) {
                continue;
            }
            if let Some(node) = self.nodes.get(&curr) {
                for dep in &node.dependencies {
                    queue.push_back(dep.clone());
                }
            }
        }

        if visited.len() != self.nodes.len() {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: target_id.name().to_string(),
                missing_prerequisite_node: "DANGLING_NODE".to_string(),
                reason: format!(
                    "DAG contains {} unreferenced dangling nodes!",
                    self.nodes.len() - visited.len()
                ),
            });
        }

        Ok(())
    }
}
