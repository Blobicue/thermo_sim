use thermo_sim::engine::theorem_tree::*;
use thermo_sim::formal::sc_lean_bridge::LeanKernelVerifier;

fn require_or_skip_lean() -> bool {
    if LeanKernelVerifier::check_lean_installed() {
        return true;
    }
    if std::env::var("THERMO_SIM_REQUIRE_LEAN").as_deref() == Ok("1") {
        panic!("THERMO_SIM_REQUIRE_LEAN=1 is set, but `lean` was not found on PATH");
    }
    eprintln!("Skipping Lean-gated theorem_tree test (`lean` not on PATH)");
    false
}

#[test]
fn test_theorem_tree_automatic_wiring_and_frontier() {
    let tree = TheoremTree::new();

    assert_eq!(
        tree.nodes
            .get("AXIOM_01_PHYSICAL_DETERMINISM")
            .unwrap()
            .status,
        TheoremStatus::UnlockedProven
    );
    assert_eq!(
        tree.nodes
            .get("AXIOM_02_REFUSAL_BY_CONSTRUCTION")
            .unwrap()
            .status,
        TheoremStatus::UnlockedProven
    );
    assert_eq!(
        tree.nodes
            .get("AXIOM_03_CYCLE_INDIVISIBILITY")
            .unwrap()
            .status,
        TheoremStatus::UnlockedProven
    );

    assert_eq!(
        tree.nodes.get("B01_CHURCH_LAMBDA_CALCULUS").unwrap().status,
        TheoremStatus::FrontierReady
    );
    assert_eq!(
        tree.nodes.get("T02_PHYSICAL_REFUSAL").unwrap().status,
        TheoremStatus::FrontierReady
    );

    assert_eq!(
        tree.nodes.get("T01_THERMO_JIT").unwrap().status,
        TheoremStatus::Locked
    );
    assert_eq!(
        tree.nodes.get("T04_CONTINUOUS_MANIFOLD").unwrap().status,
        TheoremStatus::Locked
    );

    assert_eq!(
        tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().status,
        TheoremStatus::Locked
    );
    assert_eq!(
        tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().tier,
        TheoremTier::Tier4Capstone
    );
}

#[test]
fn test_theorem_tree_prerequisite_enforcement() {
    let mut tree = TheoremTree::new();
    let res = tree.mechanically_unlock("T04_CONTINUOUS_MANIFOLD", || Ok((10, 1.0e-9)));
    assert!(res.is_err());
}

#[test]
fn test_theorem_tree_cycle_prevention() {
    let mut tree = TheoremTree::new();

    let node_a = TheoremNode::new(
        "NODE_A",
        "Node A",
        TheoremTier::Tier1Microarchitecture,
        &["cap_b"],
        &["cap_a"],
        "A statement",
    );
    tree.add_theorem(node_a);

    let node_b = TheoremNode::new(
        "NODE_B",
        "Node B",
        TheoremTier::Tier1Microarchitecture,
        &["cap_a"],
        &["cap_b"],
        "B statement",
    );
    tree.add_theorem(node_b);

    let a_prereqs = &tree.nodes.get("NODE_A").unwrap().prerequisites;
    let b_prereqs = &tree.nodes.get("NODE_B").unwrap().prerequisites;
    assert!(
        !(a_prereqs.contains(&"NODE_B".to_string()) && b_prereqs.contains(&"NODE_A".to_string()))
    );
}

#[test]
fn test_theorem_tree_root_node_promotion() {
    let mut tree = TheoremTree::new();

    let root = TheoremNode::new(
        "CUSTOM_ROOT_AXIOM",
        "Custom Root",
        TheoremTier::Tier0Axiomatic,
        &[],
        &["custom_cap"],
        "Root statement",
    );
    tree.add_theorem(root);

    assert_eq!(
        tree.nodes.get("CUSTOM_ROOT_AXIOM").unwrap().status,
        TheoremStatus::FrontierReady
    );
}

#[test]
fn test_theorem_tree_receipt_immutability_without_lean() {
    let mut tree = TheoremTree::new();

    // T02_PHYSICAL_REFUSAL is FrontierReady and has no Lean proof requirement
    let receipt1 = tree
        .mechanically_unlock("T02_PHYSICAL_REFUSAL", || Ok((51, 9.06e-10)))
        .unwrap();

    let receipt2 = tree
        .mechanically_unlock("T02_PHYSICAL_REFUSAL", || {
            panic!("Should not be called for already proven theorem");
        })
        .unwrap();

    assert_eq!(receipt1, receipt2);
    assert_eq!(
        tree.nodes
            .get("T02_PHYSICAL_REFUSAL")
            .unwrap()
            .cycles_tested,
        51
    );
}

#[test]
fn test_theorem_tree_transitive_cycle_prevention_3_nodes() {
    let mut tree = TheoremTree::new();

    let node_a = TheoremNode::new(
        "NODE_A",
        "Node A",
        TheoremTier::Tier1Microarchitecture,
        &[],
        &["cap_a"],
        "A",
    );
    tree.add_theorem(node_a);

    let node_b = TheoremNode::new(
        "NODE_B",
        "Node B",
        TheoremTier::Tier1Microarchitecture,
        &["cap_a"],
        &["cap_b"],
        "B",
    );
    tree.add_theorem(node_b);

    let node_c = TheoremNode::new(
        "NODE_C",
        "Node C",
        TheoremTier::Tier1Microarchitecture,
        &["cap_b"],
        &["cap_c"],
        "C",
    );
    tree.add_theorem(node_c);

    assert!(
        tree.nodes
            .get("NODE_B")
            .unwrap()
            .prerequisites
            .contains(&"NODE_A".to_string())
    );
    assert!(
        tree.nodes
            .get("NODE_C")
            .unwrap()
            .prerequisites
            .contains(&"NODE_B".to_string())
    );

    let mut cyclic_a = tree.nodes.get("NODE_A").unwrap().clone();
    cyclic_a.required_capabilities.push("cap_c".to_string());
    tree.add_theorem(cyclic_a);

    assert!(
        !tree
            .nodes
            .get("NODE_A")
            .unwrap()
            .prerequisites
            .contains(&"NODE_C".to_string())
    );
    assert!(tree.is_acyclic());
}

#[test]
fn test_theorem_tree_horizon_staging_prerequisite_gating() {
    let mut tree = TheoremTree::new();

    let horizon_node = TheoremNode::new(
        "H_SPECULATIVE_LOCKED",
        "Speculative Horizon",
        TheoremTier::Tier3FormalSynthesis,
        &["unmet_nonexistent_capability"],
        &["future_capability"],
        "Speculative",
    );
    tree.add_theorem(horizon_node);
    if let Some(n) = tree.nodes.get_mut("H_SPECULATIVE_LOCKED") {
        n.status = TheoremStatus::EmergentHorizon;
        n.prerequisites.push("T02_PHYSICAL_REFUSAL".to_string());
    }

    let res = tree.stage_emergent_horizon("H_SPECULATIVE_LOCKED");
    assert!(res.is_err());
    assert_eq!(
        tree.nodes.get("H_SPECULATIVE_LOCKED").unwrap().status,
        TheoremStatus::EmergentHorizon
    );

    let _ = tree
        .mechanically_unlock("T02_PHYSICAL_REFUSAL", || Ok((10, 1.0e-11)))
        .unwrap();

    let res_ok = tree.stage_emergent_horizon("H_SPECULATIVE_LOCKED");
    assert!(res_ok.is_ok());
    assert_eq!(
        tree.nodes.get("H_SPECULATIVE_LOCKED").unwrap().status,
        TheoremStatus::FrontierReady
    );
}

#[test]
fn test_theorem_tree_overwriting_proven_node_is_prevented() {
    let mut tree = TheoremTree::new();
    let axiom_id = "AXIOM_01_PHYSICAL_DETERMINISM";
    assert_eq!(
        tree.nodes.get(axiom_id).unwrap().status,
        TheoremStatus::UnlockedProven
    );
    let orig_receipt = tree.nodes.get(axiom_id).unwrap().proof_receipt_hash.clone();

    let bogus = TheoremNode::new(
        axiom_id,
        "Bogus Node",
        TheoremTier::Tier0Axiomatic,
        &[],
        &["fake_cap"],
        "False statement",
    );
    tree.add_theorem(bogus);

    assert_eq!(
        tree.nodes.get(axiom_id).unwrap().status,
        TheoremStatus::UnlockedProven
    );
    assert_eq!(
        tree.nodes.get(axiom_id).unwrap().proof_receipt_hash,
        orig_receipt
    );
    assert!(!tree.active_capabilities.contains("fake_cap"));
}

#[test]
fn test_theorem_tree_save_manifest_to_temp_path() {
    let tree = TheoremTree::new();
    let temp_manifest =
        std::env::temp_dir().join(format!("thermo_sim_manifest_{}.json", std::process::id()));
    let _ = std::fs::remove_file(&temp_manifest);

    tree.save_manifest_to(&temp_manifest).unwrap();
    let content = std::fs::read_to_string(&temp_manifest).unwrap();
    assert!(content.contains("AXIOM_01_PHYSICAL_DETERMINISM"));
    let _ = std::fs::remove_file(&temp_manifest);
}

#[test]
fn test_theorem_tree_mechanical_unlock_and_emergent_horizons() {
    if !require_or_skip_lean() {
        return;
    }

    let mut tree = TheoremTree::new();

    tree.mechanically_unlock("B01_CHURCH_LAMBDA_CALCULUS", || Ok((1, 0.0)))
        .unwrap();
    tree.mechanically_unlock("B02_BOOLEAN_NAND_COMPLETENESS", || Ok((1, 1.0e-12)))
        .unwrap();
    tree.mechanically_unlock("B03_FULL_ADDER_ARITHMETIC", || Ok((1, 1.0e-12)))
        .unwrap();
    tree.mechanically_unlock("B04_INDUCTIVE_NBIT_RIPPLE_CARRY", || Ok((8, 8.0e-12)))
        .unwrap();

    let r1 = tree
        .mechanically_unlock("T01_THERMO_JIT", || Ok((51, 9.06e-10)))
        .unwrap();
    assert!(!r1.is_empty());
    assert_eq!(
        tree.nodes.get("T01_THERMO_JIT").unwrap().status,
        TheoremStatus::UnlockedProven
    );
    assert_eq!(
        tree.nodes.get("T04_CONTINUOUS_MANIFOLD").unwrap().status,
        TheoremStatus::FrontierReady
    );

    for (id, c, e) in [
        ("T02_PHYSICAL_REFUSAL", 1, 1.0e-12),
        ("T03_SWARM_CONVERGENCE", 26, 1.0e-10),
        ("T04_CONTINUOUS_MANIFOLD", 31, 8.55e-10),
        ("T05_SEMANTIC_HOMOMORPHISM", 124, 3.81e-9),
        ("T06_NUMA_CXL_PARTITION", 695, 6.20e-8),
        ("T07_SUB_LANDAUER_REVERSIBLE", 17, 1.38e-11),
        ("T08_SILICON_SELF_HEALING", 7, 4.79e-12),
        ("T09_DISTRIBUTED_CXL_COHERENCE", 317, 1.28e-7),
        ("T10_SILICON_MORPHOGENESIS", 89, 3.35e-9),
        ("T11_THERMO_COMPLEXITY", 37, 1.01e-8),
    ] {
        let _ = tree.mechanically_unlock(id, || Ok((c, e))).unwrap();
    }

    let h06 = tree.nodes.get("H06_SUB_LANDAUER_AUTOTUNER").unwrap();
    assert_eq!(h06.status, TheoremStatus::EmergentHorizon);
    let h07 = tree.nodes.get("H07_CLUSTER_SCALE_MORPHOGENESIS").unwrap();
    assert_eq!(h07.status, TheoremStatus::EmergentHorizon);

    tree.stage_emergent_horizon("H06_SUB_LANDAUER_AUTOTUNER")
        .unwrap();
    assert_eq!(
        tree.nodes.get("H06_SUB_LANDAUER_AUTOTUNER").unwrap().status,
        TheoremStatus::FrontierReady
    );

    let ascii_tree = tree.render_ascii_tree();
    assert!(ascii_tree.contains("TIER 3: FORMAL LEAN 4"));
    assert!(ascii_tree.contains("H06_SUB_LANDAUER_AUTOTUNER"));

    let mermaid = tree.export_mermaid();
    assert!(mermaid.contains("graph TD"));
    assert!(mermaid.contains("T01_THERMO_JIT"));
}

#[test]
fn test_full_3_gate_end_to_end_traversal_to_omega_capstone() {
    if !require_or_skip_lean() {
        return;
    }

    let mut tree = TheoremTree::new();

    for id in [
        "B01_CHURCH_LAMBDA_CALCULUS",
        "B02_BOOLEAN_NAND_COMPLETENESS",
        "B03_FULL_ADDER_ARITHMETIC",
        "B04_INDUCTIVE_NBIT_RIPPLE_CARRY",
    ] {
        let _ = tree.mechanically_unlock(id, || Ok((1, 1.0e-12))).unwrap();
    }

    for id in [
        "T01_THERMO_JIT",
        "T02_PHYSICAL_REFUSAL",
        "T03_SWARM_CONVERGENCE",
        "T04_CONTINUOUS_MANIFOLD",
        "T05_SEMANTIC_HOMOMORPHISM",
        "T06_NUMA_CXL_PARTITION",
        "T07_SUB_LANDAUER_REVERSIBLE",
        "T08_SILICON_SELF_HEALING",
        "T09_DISTRIBUTED_CXL_COHERENCE",
        "T10_SILICON_MORPHOGENESIS",
        "T11_THERMO_COMPLEXITY",
    ] {
        let _ = tree.mechanically_unlock(id, || Ok((10, 1.0e-12))).unwrap();
    }

    tree.stage_emergent_horizon("H06_SUB_LANDAUER_AUTOTUNER")
        .unwrap();
    tree.stage_emergent_horizon("H07_CLUSTER_SCALE_MORPHOGENESIS")
        .unwrap();

    for id in [
        "H01_CHL_ISOMORPHISM",
        "H02_STREAM_QUANTIZATION",
        "H04_SCP_TO_SILICON",
        "H06_SUB_LANDAUER_AUTOTUNER",
        "H07_CLUSTER_SCALE_MORPHOGENESIS",
    ] {
        let _ = tree.mechanically_unlock(id, || Ok((20, 2.0e-12))).unwrap();
    }

    assert_eq!(
        tree.nodes.get("H03_COMPCERT_THERMO").unwrap().status,
        TheoremStatus::FrontierReady
    );
    let _ = tree
        .mechanically_unlock("H03_COMPCERT_THERMO", || Ok((30, 3.0e-12)))
        .unwrap();

    assert_eq!(
        tree.nodes
            .get("H05_LEAN_TACTIC_MORPHOGENESIS")
            .unwrap()
            .status,
        TheoremStatus::FrontierReady
    );
    assert_eq!(
        tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().status,
        TheoremStatus::FrontierReady
    );

    let _ = tree
        .mechanically_unlock("H05_LEAN_TACTIC_MORPHOGENESIS", || Ok((40, 4.0e-12)))
        .unwrap();
    let omega_receipt = tree
        .mechanically_unlock("OMEGA_PROOF_BY_SIMULATION", || Ok((100, 1.0e-11)))
        .unwrap();

    assert!(!omega_receipt.is_empty());
    assert_eq!(
        tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().status,
        TheoremStatus::UnlockedProven
    );

    let proven_count = tree
        .nodes
        .values()
        .filter(|n| n.status == TheoremStatus::UnlockedProven)
        .count();
    assert_eq!(proven_count, 26);
}
