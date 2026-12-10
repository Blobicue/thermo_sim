use thermo_formal::foundry::industrial_engine::*;
use thermo_formal::theorem_tree::*;

#[test]
fn test_foundry_manufacture_streaming_predictor() {
    let mut foundry = ThermodynamicFoundry::new();
    let request = FoundryRequest {
        target_type: FoundryTargetType::StreamingPredictor,
        target_clock_ghz: 4.2,
        max_tdp_watts: 120.0,
        num_vector_lanes: 8,
    };

    let artifact = foundry.manufacture(&request).unwrap();
    assert!(
        artifact
            .synthesizable_verilog_rtl
            .contains("module aether_stream_predictor_512_proven")
    );
    assert!(artifact.timing_slack_ps > 0.0);
    assert!(artifact.proof_genesis_certificate.is_physically_sound);
    assert!(
        artifact
            .provided_capabilities
            .contains(&"o1_stream_prediction".to_string())
    );
}

#[test]
fn test_foundry_manufacture_sub_landauer_vector_alu() {
    let mut foundry = ThermodynamicFoundry::new();
    let request = FoundryRequest {
        target_type: FoundryTargetType::SubLandauerVectorAlu,
        target_clock_ghz: 4.5,
        max_tdp_watts: 95.0,
        num_vector_lanes: 8,
    };

    let artifact = foundry.manufacture(&request).unwrap();
    assert!(
        artifact
            .synthesizable_verilog_rtl
            .contains("sub_landauer_reversible_alu_512")
    );
    assert!(artifact.proof_genesis_certificate.is_curry_howard_sound);
    assert!(
        artifact
            .provided_capabilities
            .contains(&"zero_erasure_vector_alu".to_string())
    );
}

#[test]
fn test_foundry_manufacture_cluster_cxl_crossbar() {
    let mut foundry = ThermodynamicFoundry::new();
    let request = FoundryRequest {
        target_type: FoundryTargetType::ClusterCxlCrossbar,
        target_clock_ghz: 3.8,
        max_tdp_watts: 150.0,
        num_vector_lanes: 8,
    };

    let artifact = foundry.manufacture(&request).unwrap();
    assert!(
        artifact
            .synthesizable_verilog_rtl
            .contains("cluster_cxl_mesh_crossbar_16s")
    );
    assert!(artifact.proof_genesis_certificate.is_physically_sound);
}

#[test]
fn test_foundry_manufacture_packet_classifier() {
    let mut foundry = ThermodynamicFoundry::new();
    let request = FoundryRequest {
        target_type: FoundryTargetType::LineRatePacketClassifier,
        target_clock_ghz: 4.0,
        max_tdp_watts: 100.0,
        num_vector_lanes: 8,
    };

    let artifact = foundry.manufacture(&request).unwrap();
    assert!(
        artifact
            .synthesizable_verilog_rtl
            .contains("nic_100gbe_packet_classifier")
    );
    assert!(artifact.proof_genesis_certificate.is_physically_sound);
}

#[test]
fn test_foundry_manufacture_topological_quantum_braid_engine() {
    let mut foundry = ThermodynamicFoundry::new();
    let request = FoundryRequest {
        target_type: FoundryTargetType::TopologicalQuantumBraidEngine,
        target_clock_ghz: 4.2,
        max_tdp_watts: 120.0,
        num_vector_lanes: 8,
    };

    let artifact = foundry.manufacture(&request).unwrap();
    assert!(
        artifact
            .synthesizable_verilog_rtl
            .contains("topological_quantum_fibonacci_braid_processor")
    );
    assert!(artifact.timing_slack_ps > 0.0);
    assert!(artifact.proof_genesis_certificate.is_physically_sound);
    assert!(
        artifact
            .provided_capabilities
            .contains(&"fibonacci_anyon_braiding".to_string())
    );
    assert!(
        artifact
            .provided_capabilities
            .contains(&"universal_t_gate_braid_synthesis".to_string())
    );
}

#[test]
fn test_dynamic_skill_tree_artifact_ingestion_and_tier5_horizons() {
    let mut foundry = ThermodynamicFoundry::new();
    let request = FoundryRequest {
        target_type: FoundryTargetType::StreamingPredictor,
        target_clock_ghz: 4.2,
        max_tdp_watts: 120.0,
        num_vector_lanes: 8,
    };

    let artifact = foundry.manufacture(&request).unwrap();

    let mut tree = TheoremTree::new();
    let initial_count = tree.nodes.len();

    tree.ingest_manufactured_artifact(
        &artifact.artifact_id,
        "Autonomous Stream Predictor",
        &["o1_stream_prediction", "cone_compositional_path_mapping"],
        &artifact.proof_genesis_certificate.hmac_genesis_signature,
        artifact.proof_genesis_certificate.total_cycles_executed as usize,
        artifact.proof_genesis_certificate.total_energy_joules,
    );

    assert!(tree.nodes.len() > initial_count);
    assert_eq!(
        tree.nodes.get(&artifact.artifact_id).unwrap().status,
        TheoremStatus::UnlockedProven
    );
    assert!(tree.active_capabilities.contains("o1_stream_prediction"));

    let _ = tree.pulse_dynamic_heartbeat();
}
