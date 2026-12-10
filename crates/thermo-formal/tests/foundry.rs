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

#[test]
fn test_all_foundry_targets_emit_valid_verilog_rtl() {
    use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;

    let mut foundry = ThermodynamicFoundry::new();
    let targets = [
        FoundryTargetType::StreamingPredictor,
        FoundryTargetType::SubLandauerVectorAlu,
        FoundryTargetType::ClusterCxlCrossbar,
        FoundryTargetType::LineRatePacketClassifier,
        FoundryTargetType::TopologicalQuantumBraidEngine,
    ];
    for target in targets {
        let req = FoundryRequest {
            target_type: target.clone(),
            target_clock_ghz: 4.2,
            max_tdp_watts: 120.0,
            num_vector_lanes: 8,
        };
        let art = foundry.manufacture(&req).unwrap();
        let lint = IndependentVerilogVerifier::validate_verilog_rtl(&art.synthesizable_verilog_rtl);
        assert!(
            lint.is_valid,
            "Foundry target {:?} emitted invalid Verilog: {:?}",
            target, lint.diagnostics
        );
    }
}

#[test]
fn test_checked_in_foundry_verilog_artifacts_are_valid() {
    use std::path::PathBuf;
    use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let foundry_dir = manifest_dir
        .ancestors()
        .map(|a| a.join("artifacts").join("foundry"))
        .find(|p| p.is_dir())
        .expect("artifacts/foundry directory should exist in repo root");

    let mut checked = 0usize;
    for entry in std::fs::read_dir(&foundry_dir).unwrap().flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("v") {
            let content = std::fs::read_to_string(&path).unwrap();
            let report = IndependentVerilogVerifier::validate_verilog_rtl(&content);
            assert!(
                report.is_valid,
                "Checked-in Verilog artifact {:?} failed lint: {:?}",
                path, report.diagnostics
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 2,
        "Expected at least 2 checked-in Verilog artifacts in artifacts/foundry/"
    );
}

#[test]
fn test_all_foundry_targets_emit_cosim_testbench_and_lean_obligations() {
    use thermo_formal::formal::rtl_cosim::{
        check_iverilog_installed, parse_yosys_stat_and_cross_check, run_iverilog_cosim,
    };
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_lean_bridge::LeanKernelVerifier;

    let mut foundry = ThermodynamicFoundry::new();
    let targets = [
        FoundryTargetType::StreamingPredictor,
        FoundryTargetType::SubLandauerVectorAlu,
        FoundryTargetType::ClusterCxlCrossbar,
        FoundryTargetType::LineRatePacketClassifier,
        FoundryTargetType::TopologicalQuantumBraidEngine,
    ];

    let temp_dir = std::env::temp_dir().join(format!(
        "thermo_sim_foundry_cosim_lean_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).unwrap();

    let lean_available = LeanKernelVerifier::check_lean_installed();
    let iverilog_available = check_iverilog_installed();

    if !lean_available && std::env::var("THERMO_SIM_REQUIRE_LEAN").as_deref() == Ok("1") {
        panic!("THERMO_SIM_REQUIRE_LEAN=1 is set, but `lean` was not available");
    }
    if !iverilog_available && std::env::var("THERMO_SIM_REQUIRE_VERILOG").as_deref() == Ok("1") {
        panic!("THERMO_SIM_REQUIRE_VERILOG=1 is set, but `iverilog`/`vvp` were not available");
    }

    let lean_verifier = LeanKernelVerifier::new().with_output_dir(temp_dir.join("lean"));

    for target in &targets {
        let req = FoundryRequest {
            target_type: target.clone(),
            target_clock_ghz: 4.2,
            max_tdp_watts: 120.0,
            num_vector_lanes: 8,
        };
        let art = foundry.manufacture(&req).unwrap();

        // 1. Self-checking Verilog-2001 testbench checks
        assert!(art.self_checking_testbench_v.contains("COSIM_PASS:"));
        assert!(art.self_checking_testbench_v.contains("COSIM_FAIL"));
        assert!(art.cosim_vector_count >= 16);
        assert!(art.rtl_cell_budget.expected_dff_bits >= 512);
        assert!(art.rtl_cell_budget.analytical_energy_per_cycle_joules > 0.0);

        // 2. Machine-check every Foundry target's instance-specific Lean 4 obligation
        assert!(art.lean_obligation_script.starts_with("import FormalLean"));
        assert!(
            art.lean_obligation_script
                .contains("foundry_timing_closure")
        );
        assert!(
            art.lean_obligation_script
                .contains("foundry_compcert_bijective")
        );
        assert!(
            art.lean_obligation_script
                .contains("foundry_compcert_opt_sound")
        );

        if lean_available {
            let receipt = lean_verifier
                .verify_proof_script(
                    &format!("{}_proof", art.artifact_id),
                    &[
                        "foundry_timing_closure",
                        "foundry_prop_lowering_sound",
                        "foundry_rev_prog_wf",
                        "foundry_compcert_bijective",
                        "foundry_compcert_opt_sound",
                        "foundry_compcert_opt_monotonic",
                    ],
                    &art.lean_obligation_script,
                )
                .unwrap();
            assert_eq!(
                receipt.outcome,
                BenchmarkOutcome::Hold,
                "Lean 4 rejected foundry obligation for {}: {}",
                art.artifact_id,
                receipt.kernel_stderr
            );
        }

        // 3. Run real iverilog + vvp co-simulation when installed
        if iverilog_available {
            let rtl_path = temp_dir.join(format!("{}.v", art.artifact_id));
            let tb_path = temp_dir.join(format!("{}_tb.v", art.artifact_id));
            let sim_out = temp_dir.join(format!("{}.vvp", art.artifact_id));
            std::fs::write(&rtl_path, &art.synthesizable_verilog_rtl).unwrap();
            std::fs::write(&tb_path, &art.self_checking_testbench_v).unwrap();
            let cosim = run_iverilog_cosim(&rtl_path, &tb_path, &sim_out).unwrap();
            assert!(
                cosim.passed,
                "iverilog/vvp co-sim failed for {}: stdout={} stderr={}",
                art.artifact_id, cosim.stdout, cosim.stderr
            );
            assert_eq!(cosim.vectors_checked, art.cosim_vector_count);
        }

        // 4. Verify Yosys stat parser cross-check against architectural DFF width
        let sample_yosys = format!(
            "=== {}_proven ===\n   Number of cells: {}\n     $_DFF_PN0_     {}\n     $_XOR_         512\n",
            art.rtl_cell_budget.module_name,
            art.rtl_cell_budget.expected_dff_bits + 512,
            art.rtl_cell_budget.expected_dff_bits
        );
        let parsed = parse_yosys_stat_and_cross_check(&sample_yosys, &art.rtl_cell_budget)
            .expect("Yosys stat parser should parse valid cell table");
        assert!(parsed.dff_matches_architecture);
        assert_eq!(parsed.dff_cells, art.rtl_cell_budget.expected_dff_bits);
        assert_eq!(parsed.comb_cells, 512);
        assert!(parsed.yosys_derived_energy_per_cycle_joules > 0.0);
        assert!(parsed.energy_ratio_yosys_to_model > 0.0);
    }

    let _ = std::fs::remove_dir_all(&temp_dir);
}
