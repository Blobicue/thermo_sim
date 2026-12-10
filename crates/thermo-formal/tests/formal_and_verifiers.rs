#[test]
fn test_chl_isomorphism_propositions_as_circuits() {
    use thermo_formal::formal::chl_isomorphism::*;

    let mut chl = ChlIsomorphismEngine::new();
    let prop = LeanPropAst::Implies(
        Box::new(LeanPropAst::And(
            Box::new(LeanPropAst::Var("A".to_string())),
            Box::new(LeanPropAst::Var("B".to_string())),
        )),
        Box::new(LeanPropAst::Var("A".to_string())),
    );

    let report = chl.compile_proposition_to_circuit(&prop).unwrap();
    assert!(report.is_sub_landauer_sound);
    assert_eq!(report.total_erased_bits, 0);
    assert_eq!(report.theoretical_dissipation_joules, 0.0);
    assert!(!report.circuit_stages.is_empty());
}

#[test]
fn test_stream_quantization_linear_fragment_bounds() {
    use thermo_formal::formal::stream_quantization::*;

    let mut stream = StreamQuantizationEngine::new();
    let tokens = [0xAA, 0x55, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC];

    let report = stream.evaluate_stream(&tokens).unwrap();
    assert_eq!(report.total_stream_tokens, 8);
    assert_eq!(report.linear_fragment_bound, 3 * 8 - 1);
    assert!(report.is_strictly_o1_per_tick);
    assert!(report.average_tick_latency_ns < 100.0);
}

#[test]
fn test_scp_hardware_attestation_ledger_integrity() {
    use thermo_formal::formal::scp_attestation::*;

    let mut scp = ScpAttestationEngine::new();

    let receipt1 = scp
        .attest_hardware_execution("POL_01", "CAND_01", 1000, 500, 42000, 1000)
        .unwrap();
    assert!(receipt1.is_physically_verified);

    let receipt2 = scp
        .attest_hardware_execution("POL_02", "CAND_02", 2000, 800, 48000, 1000)
        .unwrap();
    assert_eq!(receipt2.previous_receipt_hash, receipt1.signature_hash);
    assert!(scp.verify_ledger_integrity());

    let over_budget =
        scp.attest_hardware_execution("POL_03", "CAND_FAIL", 5000, 9999, 105000, 1000);
    assert!(over_budget.is_err());
}

#[test]
fn test_compcert_thermo_semantic_preservation() {
    use thermo_formal::formal::chl_isomorphism::LeanPropAst;
    use thermo_formal::formal::compcert_thermo::*;

    let mut compiler = CompCertThermoCompiler::new();
    let prop = LeanPropAst::And(
        Box::new(LeanPropAst::Var("X".to_string())),
        Box::new(LeanPropAst::Var("Y".to_string())),
    );

    let artifact = compiler.compile_verified(&prop).unwrap();
    assert!(artifact.semantic_equivalence_verified);
    assert!(artifact.entropy_optimality_verified);
    assert!(!artifact.emitted_avx512_instructions.is_empty());
}

#[test]
fn test_tactic_morphogenesis_timing_closure() {
    use thermo_formal::formal::tactic_morphogenesis::*;

    let tactic_engine = TacticMorphogenesisEngine::new(4.2);
    let module = tactic_engine
        .synthesize_proven_module("vector_alu", 8)
        .unwrap();

    assert!(module.is_timing_closure_proven);
    assert!(module.critical_path_slack_ps > 0.0);
    assert!(module.tactic_proof_script.contains("by omega"));
    assert!(
        module
            .synthesizable_verilog_code
            .contains("module vector_alu_proven")
    );
}

#[test]
fn test_omega_constructive_proof_by_simulation() {
    use thermo_formal::formal::chl_isomorphism::LeanPropAst;
    use thermo_formal::formal::proof_by_simulation::*;
    use thermo_sim::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};

    let mut proof_engine = ConstructiveProofBySimulationEngine::new();
    let program = ThermoProgram::new(
        "OMEGA_TEST_PROG",
        vec![
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 1,
                src1_reg: 0,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 2,
                src1_reg: 1,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );
    let prop = LeanPropAst::True;

    let cert = proof_engine
        .prove_by_simulation("OMEGA_TEST_PROG", &program, &prop)
        .unwrap();
    assert!(cert.is_physically_sound);
    assert!(cert.is_curry_howard_sound);
    assert!(cert.is_compcert_verified);
    assert!(!cert.hmac_genesis_signature.is_empty());
}

#[test]
fn test_topological_quantum_fibonacci_fusion_and_golden_ratio() {
    use thermo_formal::formal::topological_quantum::*;

    let qengine = TopologicalQuantumEngine::new();
    let expected_phi = (1.0_f64 + 5.0_f64.sqrt()) / 2.0;
    assert!((qengine.golden_ratio_phi - expected_phi).abs() < 1.0e-12);
    assert!(qengine.f_matrix.is_unitary(1.0e-9));
    assert!(qengine.r_matrix.is_unitary(1.0e-9));
    assert!(qengine.sigma_1.is_unitary(1.0e-9));
    assert!(qengine.sigma_2.is_unitary(1.0e-9));
}

#[test]
fn test_topological_quantum_yang_baxter_braid_invariance() {
    use thermo_formal::formal::topological_quantum::*;

    let qengine = TopologicalQuantumEngine::new();
    assert!(qengine.verify_yang_baxter_invariance());
}

#[test]
fn test_topological_quantum_t_gate_synthesis_and_unitary_evolution() {
    use thermo_formal::formal::topological_quantum::*;

    let qengine = TopologicalQuantumEngine::new();
    let initial_state = TopologicalQubitState::default();

    let t_state = qengine.synthesize_t_gate(&initial_state).unwrap();
    let total_prob = t_state.probability_zero() + t_state.probability_one();
    assert!((total_prob - 1.0).abs() < 1.0e-9);
    assert_eq!(t_state.total_erased_entropy_joules_per_k, 0.0);
}

#[test]
fn test_topological_quantum_cnot_entangling_braid() {
    use thermo_formal::formal::topological_quantum::*;

    let qengine = TopologicalQuantumEngine::new();
    let q1 = TopologicalQubitState::default();
    let q2 = TopologicalQubitState::default();

    let (out_q1, out_q2) = qengine
        .synthesize_two_qubit_entangling_braid(&q1, &q2)
        .unwrap();
    assert!((out_q1.probability_zero() + out_q1.probability_one() - 1.0).abs() < 1.0e-9);
    assert!((out_q2.probability_zero() + out_q2.probability_one() - 1.0).abs() < 1.0e-9);
}

#[test]
fn test_multi_qubit_topological_register_scaling_and_hadamard_t_chain() {
    use thermo_formal::formal::multi_qubit_topological::*;

    let mut reg = MultiQubitTopologicalRegister::new(6).unwrap();
    assert_eq!(reg.num_qubits, 6);
    assert_eq!(reg.total_anyons, 18);
    assert_eq!(reg.amplitudes.len(), 64);

    for q in 0..6 {
        reg.apply_hadamard_gate(q).unwrap();
        reg.apply_t_gate(q).unwrap();
    }
    for q in 0..5 {
        reg.apply_cnot(q, q + 1).unwrap();
    }

    assert!(reg.verify_total_probability());
    assert_eq!(reg.total_dissipated_entropy, 0.0);
}

#[test]
fn test_topoladder_bell_state_entanglement() {
    use thermo_formal::formal::topoladder_lang::*;

    let compiler = TopoQCompiler::new();
    let prog = TopoQCompiler::create_bell_state_circuit();
    let report = compiler.compile_and_execute(&prog).unwrap();

    assert_eq!(report.num_qubits, 2);
    assert_eq!(report.total_anyons_used, 6);
    assert!(report.is_strictly_unitary);

    let p_00 = report
        .final_probabilities
        .iter()
        .find(|(_, s, _)| s == "00")
        .map(|(_, _, p)| *p)
        .unwrap_or(0.0);
    let p_11 = report
        .final_probabilities
        .iter()
        .find(|(_, s, _)| s == "11")
        .map(|(_, _, p)| *p)
        .unwrap_or(0.0);

    assert!((p_00 - 0.5).abs() < 1.0e-5);
    assert!((p_11 - 0.5).abs() < 1.0e-5);
}

#[test]
fn test_topoladder_ghz_tripartite_entanglement() {
    use thermo_formal::formal::topoladder_lang::*;

    let compiler = TopoQCompiler::new();
    let prog = TopoQCompiler::create_ghz_3qubit_circuit();
    let report = compiler.compile_and_execute(&prog).unwrap();

    assert_eq!(report.num_qubits, 3);
    assert_eq!(report.total_anyons_used, 9);
    assert!(report.is_strictly_unitary);

    let p_000 = report
        .final_probabilities
        .iter()
        .find(|(_, s, _)| s == "000")
        .map(|(_, _, p)| *p)
        .unwrap_or(0.0);
    let p_111 = report
        .final_probabilities
        .iter()
        .find(|(_, s, _)| s == "111")
        .map(|(_, _, p)| *p)
        .unwrap_or(0.0);

    assert!((p_000 - 0.5).abs() < 1.0e-5);
    assert!((p_111 - 0.5).abs() < 1.0e-5);
}

#[test]
fn test_topoladder_quantum_fourier_transform_3qubits() {
    use thermo_formal::formal::topoladder_lang::*;

    let compiler = TopoQCompiler::new();
    let prog = TopoQCompiler::create_qft_3qubit_circuit();
    let report = compiler.compile_and_execute(&prog).unwrap();

    assert_eq!(report.num_qubits, 3);
    assert!(report.is_strictly_unitary);
    for (_, _, prob) in report.final_probabilities {
        assert!((prob - 0.125).abs() < 1.0e-5);
    }
}

#[test]
fn test_topoladder_grover_search_target_amplification() {
    use thermo_formal::formal::topoladder_lang::*;

    let compiler = TopoQCompiler::new();
    let prog = TopoQCompiler::create_grover_search_circuit();
    let report = compiler.compile_and_execute(&prog).unwrap();

    assert_eq!(report.num_qubits, 2);
    assert!(report.is_strictly_unitary);

    let p_11 = report
        .final_probabilities
        .iter()
        .find(|(_, s, _)| s == "11")
        .map(|(_, _, p)| *p)
        .unwrap_or(0.0);
    assert!(p_11 > 0.95);
}

#[cfg(feature = "experimental")]
#[test]
fn test_hybrid_quantum_classical_mesh_parametric_dispatch() {
    use thermo_formal::formal::hybrid_mesh::*;

    let mesh = HybridQuantumClassicalMesh::new(8).unwrap();
    let mut frame = mesh.create_frame(42).unwrap();

    let params = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
    mesh.dispatch_zmm_parametric_rotations(&mut frame, &params)
        .unwrap();

    assert_eq!(frame.total_hybrid_cycles, 42);
    assert!(frame.total_energy_joules > 0.0);

    let zmm_probs = mesh.read_probabilities_to_zmm(&frame);
    let sum: f64 = zmm_probs.iter().sum();
    assert!(sum <= 1.0 + 1.0e-9);
}

#[cfg(feature = "experimental")]
#[test]
fn test_quantum_vqe_hydrogen_molecule_ground_state() {
    use thermo_formal::formal::quantum_vqe::*;

    let vqe = TopologicalVqeEngine::new();
    let h2 = MolecularHamiltonian::hydrogen_molecule_h2();
    let result = vqe.find_ground_state(&h2).unwrap();

    assert_eq!(result.molecule_name, "H2_Molecular_Hydrogen");
    assert!(result.is_energy_converged);
    assert!(result.total_molecular_energy_hartree < -0.5);
}

#[cfg(feature = "experimental")]
#[test]
fn test_pqc_epistemic_ledger_knot_attestation_and_integrity() {
    use thermo_formal::formal::pqc_ledger::*;

    let mut ledger = PqcEpistemicLedger::new();
    let cert = ledger
        .attest_discovery(
            "PHYSICS",
            "SUB_LANDAUER_REVERSIBILITY",
            "DELTA_S=0.0_J_PER_K",
        )
        .unwrap();

    assert!(cert.is_quantum_resistant);
    assert!(!cert.topological_knot_hash.is_empty());
    assert!(!cert.lattice_hmac_seal.is_empty());
    assert!(ledger.verify_ledger_integrity());
}

#[cfg(feature = "experimental")]
#[test]
fn test_relativistic_photonic_crossbar_light_propagation_and_mzi() {
    use thermo_formal::formal::photonic_crossbar::*;
    use thermo_formal::formal::topological_quantum::Complex64;

    let crossbar = PhotonicSpacetimeCrossbar::new(4, 0.01).unwrap();
    let latency_ps = crossbar.calculate_propagation_latency_ps();
    assert!(latency_ps > 100.0 && latency_ps < 200.0);

    let in_vec = vec![
        Complex64::one(),
        Complex64::zero(),
        Complex64::zero(),
        Complex64::zero(),
    ];
    let out_vec = crossbar
        .execute_optical_matrix_multiplication(&in_vec)
        .unwrap();
    assert_eq!(out_vec.len(), 4);
}

#[test]
fn test_topological_quantum_benchmark_capacity_and_scaling() {
    use thermo_formal::formal::topological_benchmark::*;

    let report = TopologicalQuantumBenchmark::run_full_benchmark().unwrap();
    assert_eq!(report.max_dense_logical_qubits, 16);
    assert_eq!(report.physical_to_logical_ratio, 3);
    assert_eq!(report.scaling_tiers.len(), 5);

    let top_tier = report.scaling_tiers.last().unwrap();
    assert_eq!(top_tier.logical_qubits, 16);
    assert_eq!(top_tier.physical_anyons, 48);
    assert_eq!(top_tier.total_entropy_dissipated_joules, 0.0);
    assert!(top_tier.is_unitary_conserved);
}

#[test]
fn test_toffoli_decomposition_and_t_count() {
    use thermo_formal::formal::t_gate_optimizer::*;

    let mut circuit = CliffordTCircuit::new(3);
    circuit.add(CliffordTGate::Toffoli(0, 1, 2));

    let metrics_before = circuit.compute_metrics();
    assert_eq!(metrics_before.toffoli_count, 1);
    assert_eq!(metrics_before.t_count, 7);

    let decomposed = TGateOptimizerPipeline::pass_decompose_toffolis(&circuit);
    let metrics_after = decomposed.compute_metrics();

    assert_eq!(metrics_after.toffoli_count, 0);
    assert_eq!(metrics_after.t_count, 7);
    assert_eq!(metrics_after.cnot_count, 6);
}

#[test]
fn test_t_gate_peephole_cancellation_and_merging() {
    use thermo_formal::formal::t_gate_optimizer::*;

    let mut c1 = CliffordTCircuit::new(1);
    c1.add(CliffordTGate::T(0));
    c1.add(CliffordTGate::T(0));
    c1.add(CliffordTGate::T(0));
    c1.add(CliffordTGate::T(0));

    let opt1 = TGateOptimizerPipeline::pass_commute_and_fuse_phases(&c1);
    let m1 = opt1.compute_metrics();
    assert_eq!(m1.t_count, 0);
    assert_eq!(opt1.gates, vec![CliffordTGate::Z(0)]);

    let mut c2 = CliffordTCircuit::new(1);
    c2.add(CliffordTGate::T(0));
    c2.add(CliffordTGate::Tdg(0));

    let opt2 = TGateOptimizerPipeline::pass_commute_and_fuse_phases(&c2);
    assert_eq!(opt2.gates.len(), 0);
    assert_eq!(opt2.compute_metrics().t_count, 0);
}

#[test]
fn test_phase_polynomial_cnot_t_block_simplification() {
    use thermo_formal::formal::t_gate_optimizer::*;

    let mut c = CliffordTCircuit::new(2);
    c.add(CliffordTGate::H(0));
    c.add(CliffordTGate::H(1));
    c.add(CliffordTGate::T(0));
    c.add(CliffordTGate::Cnot(0, 1));
    c.add(CliffordTGate::T(1));
    c.add(CliffordTGate::Cnot(0, 1));
    c.add(CliffordTGate::T(0));
    c.add(CliffordTGate::H(0));

    let m_orig = c.compute_metrics();
    assert_eq!(m_orig.t_count, 3);

    let opt = TGateOptimizerPipeline::optimize_circuit(&c).unwrap();
    let m_opt = opt.compute_metrics();

    assert_eq!(m_opt.t_count, 1);
    assert!(m_opt.t_depth <= m_orig.t_depth);
}

#[test]
fn test_t_depth_scheduling_and_parallelism() {
    use thermo_formal::formal::t_gate_optimizer::*;

    let mut c = CliffordTCircuit::new(3);
    c.add(CliffordTGate::T(0));
    c.add(CliffordTGate::T(1));
    c.add(CliffordTGate::T(2));

    let metrics = c.compute_metrics();
    assert_eq!(metrics.t_count, 3);
    assert_eq!(metrics.t_depth, 1);
}

#[test]
fn test_optimized_circuit_topoladder_execution_and_unitarity() {
    use thermo_formal::formal::t_gate_optimizer::*;
    use thermo_formal::formal::topoladder_lang::TopoQCompiler;

    let mut c = CliffordTCircuit::new(3);
    c.add(CliffordTGate::H(0));
    c.add(CliffordTGate::H(1));
    c.add(CliffordTGate::Toffoli(0, 1, 2));
    c.add(CliffordTGate::Toffoli(0, 1, 2));
    c.add(CliffordTGate::H(0));

    let opt = TGateOptimizerPipeline::optimize_circuit(&c).unwrap();
    let prog = opt.to_topoladder_program("Optimized_Toffoli_Cascade");

    let compiler = TopoQCompiler::new();
    let report = compiler.compile_and_execute(&prog).unwrap();

    assert!(report.is_strictly_unitary);
    assert_eq!(report.total_dissipated_entropy_joules, 0.0);
}

#[test]
fn test_independent_verifier_detects_semantic_corruption_as_break() {
    use thermo_formal::formal::sc_benchmark_ledger::*;
    use thermo_formal::formal::t_gate_optimizer::*;

    let mut c_orig = CliffordTCircuit::new(2);
    c_orig.add(CliffordTGate::H(0));
    c_orig.add(CliffordTGate::Cnot(0, 1));

    let mut c_corrupt = CliffordTCircuit::new(2);
    c_corrupt.add(CliffordTGate::H(0));
    c_corrupt.add(CliffordTGate::Z(1));

    let (fidelity, is_equiv) =
        IndependentEquivalenceVerifier::verify_circuit_equivalence(&c_orig, &c_corrupt).unwrap();
    assert!(!is_equiv);
    assert!(fidelity < 0.99);
}

#[test]
fn test_independent_verifier_certifies_valid_optimizations_as_hold() {
    use thermo_formal::formal::sc_benchmark_ledger::*;
    use thermo_formal::formal::t_gate_optimizer::*;

    let mut c_orig = CliffordTCircuit::new(2);
    c_orig.add(CliffordTGate::T(0));
    c_orig.add(CliffordTGate::T(0));

    let mut c_opt = CliffordTCircuit::new(2);
    c_opt.add(CliffordTGate::S(0));

    let (fidelity, is_equiv) =
        IndependentEquivalenceVerifier::verify_circuit_equivalence(&c_orig, &c_opt).unwrap();
    assert!(is_equiv);
    assert!((fidelity - 1.0).abs() < 1.0e-5);
}

#[test]
fn test_stratified_benchmark_suite_execution_across_all_four_strata() {
    use thermo_formal::formal::sc_benchmark_ledger::*;

    let seeds = [7, 42];
    let report = StratifiedBenchmarkHarness::run_campaign(&seeds).unwrap();

    assert_eq!(report.total_runs, 8);
    assert_eq!(report.total_breaks, 0);
    assert_eq!(report.total_opens, 0);
    assert_eq!(report.total_holds, 8);
    assert!(report.overall_mean_t_count_reduction_pct >= 0.0);
    assert!(report.is_promoted);
}

#[test]
fn test_campaign_receipt_ledger_integrity_and_promotion_decision() {
    use thermo_formal::formal::sc_benchmark_ledger::*;

    let seeds = [1337];
    let report = StratifiedBenchmarkHarness::run_campaign(&seeds).unwrap();

    assert_eq!(report.receipts.len(), 4);
    for r in &report.receipts {
        assert_eq!(r.outcome, BenchmarkOutcome::Hold);
        assert!(!r.hmac_seal.is_empty());
        assert!(r.verifier_fidelity >= 1.0 - 1.0e-5);
    }
}

#[test]
fn test_sc_jit_verifier_bit_exact_parity_and_corruption_detection() {
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_jit_verifier::IndependentJitVerifier;

    let receipt = IndependentJitVerifier::verify_jit_bit_exactness(42, 100).unwrap();
    assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
    assert_eq!(receipt.bit_exact_matches, 100);
    assert_eq!(receipt.bit_deviations, 0);
    assert!(!receipt.hmac_seal.is_empty());
}

#[test]
fn test_sc_verilog_verifier_truth_table_exhaustive_equivalence() {
    use thermo_formal::formal::chl_isomorphism::LeanPropAst;
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;

    let prop = LeanPropAst::And(
        Box::new(LeanPropAst::Or(
            Box::new(LeanPropAst::Var("A".to_string())),
            Box::new(LeanPropAst::Var("B".to_string())),
        )),
        Box::new(LeanPropAst::Not(Box::new(LeanPropAst::Var(
            "C".to_string(),
        )))),
    );

    let receipt = IndependentVerilogVerifier::verify_proposition_circuit_equivalence(
        &prop,
        "TestPropMuxModule",
    )
    .unwrap();
    assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
    assert_eq!(receipt.total_truth_table_rows_tested, 8);
    assert_eq!(receipt.matching_rows, 8);
    assert_eq!(receipt.mismatch_rows, 0);
}

#[test]
fn test_sc_memory_verifier_linearizability_and_stale_read_detection() {
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_memory_verifier::IndependentMemoryLinearizabilityVerifier;

    let receipt =
        IndependentMemoryLinearizabilityVerifier::verify_memory_linearizability(1337, 200).unwrap();
    assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
    assert_eq!(receipt.latency_violations, 0);
    assert_eq!(receipt.consistency_violations, 0);
    assert!(receipt.snoop_filter_verified);
}

#[test]
fn test_sc_lean_bridge_machine_checks_formal_theorems() {
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_lean_bridge::{
        CANONICAL_FORMAL_LEAN_THEOREMS, LeanKernelVerifier,
    };

    if !LeanKernelVerifier::check_lean_installed() {
        if std::env::var("THERMO_SIM_REQUIRE_LEAN").as_deref() == Ok("1") {
            panic!("THERMO_SIM_REQUIRE_LEAN=1 is set, but `lean` was not found on PATH");
        }
        eprintln!("Lean 4 not available on PATH, skipping test");
        return;
    }

    let temp_dir =
        std::env::temp_dir().join(format!("thermo_sim_lean_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);

    let verifier = LeanKernelVerifier::new().with_output_dir(temp_dir.clone());
    let script = LeanKernelVerifier::generate_frontier_proof_suite("UnitTestFrontierSuite");
    assert!(script.starts_with("import FormalLean"));
    let receipt = verifier
        .verify_proof_script(
            "UnitTestFrontierSuite",
            CANONICAL_FORMAL_LEAN_THEOREMS,
            &script,
        )
        .unwrap();

    let _ = std::fs::remove_dir_all(&temp_dir);

    assert_eq!(
        receipt.outcome,
        BenchmarkOutcome::Hold,
        "stderr: {}",
        receipt.kernel_stderr
    );
    assert_eq!(
        receipt.theorem_names.len(),
        CANONICAL_FORMAL_LEAN_THEOREMS.len()
    );
    assert!(!receipt.lean_version.is_empty());
    assert!(!receipt.hmac_seal.is_empty());
}

#[test]
fn test_lean_kernel_verifier_rejects_sorry_axiom_and_missing_theorems() {
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_lean_bridge::LeanKernelVerifier;

    let temp_dir =
        std::env::temp_dir().join(format!("thermo_sim_lean_reject_{}", std::process::id()));
    let verifier = LeanKernelVerifier::new().with_output_dir(temp_dir);

    let sorry_script = "theorem fake_proof : True := by sorry\n";
    let r1 = verifier
        .verify_proof_script("SorryTest", &["fake_proof"], sorry_script)
        .unwrap();
    assert!(
        matches!(r1.outcome, BenchmarkOutcome::Break(_)),
        "Must reject sorry"
    );

    let axiom_script = "axiom fake_axiom : False\n";
    let r2 = verifier
        .verify_proof_script("AxiomTest", &["fake_axiom"], axiom_script)
        .unwrap();
    assert!(
        matches!(r2.outcome, BenchmarkOutcome::Break(_)),
        "Must reject unverified axiom declarations"
    );

    let missing_script = "theorem actual_thm : True := by rfl\n";
    let r3 = verifier
        .verify_proof_script(
            "MissingTest",
            &["actual_thm", "unwritten_thm"],
            missing_script,
        )
        .unwrap();
    assert!(
        matches!(r3.outcome, BenchmarkOutcome::Break(_)),
        "Must reject missing theorem names"
    );
}

#[test]
fn test_lean_instance_specific_phase_and_prop_obligations() {
    use thermo_formal::formal::chl_isomorphism::LeanPropAst;
    use thermo_formal::formal::sc_benchmark_ledger::BenchmarkOutcome;
    use thermo_formal::formal::sc_lean_bridge::LeanKernelVerifier;
    use thermo_formal::formal::t_gate_optimizer::{
        CliffordTCircuit, CliffordTGate, TGateOptimizerPipeline,
    };

    // 1. Derive a concrete phase-reduction obligation from a real TGateOptimizerPipeline run
    let mut circ = CliffordTCircuit::new(1);
    circ.add(CliffordTGate::T(0));
    circ.add(CliffordTGate::T(0));
    circ.add(CliffordTGate::T(0));
    circ.add(CliffordTGate::Tdg(0));
    let opt = TGateOptimizerPipeline::optimize_circuit(&circ).unwrap();

    let extract_phases = |c: &CliffordTCircuit| -> Vec<u8> {
        c.gates
            .iter()
            .filter_map(|g| match g {
                CliffordTGate::T(_) => Some(1),
                CliffordTGate::S(_) => Some(2),
                CliffordTGate::Z(_) => Some(4),
                CliffordTGate::Sdg(_) => Some(6),
                CliffordTGate::Tdg(_) => Some(7),
                _ => None,
            })
            .collect()
    };
    let in_phases = extract_phases(&circ);
    let out_phases = extract_phases(&opt);
    assert_eq!(in_phases, vec![1, 1, 1, 7]);
    assert_eq!(out_phases, vec![2]); // T+T+T+Tdg = S

    let phase_script = LeanKernelVerifier::generate_phase_reduction_obligation(
        "InstancePhasePass",
        &in_phases,
        &out_phases,
    );
    assert!(phase_script.starts_with("import FormalLean"));
    assert!(phase_script.contains("FormalLean.foldPhases [1, 1, 1, 7]"));
    assert!(phase_script.contains("FormalLean.foldPhases [2]"));

    // 2. Derive a concrete proposition lowering obligation from a real LeanPropAst
    let ast = LeanPropAst::Implies(
        Box::new(LeanPropAst::And(
            Box::new(LeanPropAst::Var("StreamToken".to_string())),
            Box::new(LeanPropAst::Or(
                Box::new(LeanPropAst::Var("Valid".to_string())),
                Box::new(LeanPropAst::Not(Box::new(LeanPropAst::Var(
                    "Bypass".to_string(),
                )))),
            )),
        )),
        Box::new(LeanPropAst::Var("Emit".to_string())),
    );
    let prop_script =
        LeanKernelVerifier::generate_prop_lowering_obligation("InstancePropLowering", &ast);
    assert!(prop_script.starts_with("import FormalLean"));
    assert!(prop_script.contains("FormalLean.lowerToNotAnd_sound targetAst env"));

    // If Lean 4 is available, machine-check BOTH instance-specific obligations!
    if LeanKernelVerifier::check_lean_installed() {
        let temp_dir =
            std::env::temp_dir().join(format!("thermo_sim_lean_inst_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        let verifier = LeanKernelVerifier::new().with_output_dir(temp_dir.clone());

        let r_phase = verifier
            .verify_proof_script(
                "InstancePhasePass",
                &[
                    "instance_phase_reduction_sound",
                    "instance_phase_target_exact",
                    "instance_phase_suffix_invariant",
                ],
                &phase_script,
            )
            .unwrap();
        assert_eq!(
            r_phase.outcome,
            BenchmarkOutcome::Hold,
            "Phase obligation failed: {}",
            r_phase.kernel_stderr
        );

        let r_prop = verifier
            .verify_proof_script(
                "InstancePropLowering",
                &["instance_prop_lowering_sound"],
                &prop_script,
            )
            .unwrap();
        assert_eq!(
            r_prop.outcome,
            BenchmarkOutcome::Hold,
            "Prop lowering obligation failed: {}",
            r_prop.kernel_stderr
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    } else if std::env::var("THERMO_SIM_REQUIRE_LEAN").as_deref() == Ok("1") {
        panic!("THERMO_SIM_REQUIRE_LEAN=1 is set, but `lean` was not found on PATH");
    }
}

#[test]
fn test_verilog_rtl_structural_validator_rejects_broken_and_accepts_all_specs() {
    use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;
    use thermo_formal::formal::tactic_morphogenesis::{RtlDatapathSpec, TacticMorphogenesisEngine};

    // 1. Legacy broken RTL (undeclared num_vector_lanes + SV-only '0) MUST be rejected
    let broken_rtl = "\
module broken_mod (
    input wire clk,
    input wire rst_n,
    input wire [511:0] in_vector,
    output reg [511:0] out_vector
);
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            out_vector <= '0;
        end else begin
            out_vector <= in_vector ^ {num_vector_lanes{64'h5555555555555555}};
        end
    end
endmodule
";
    let bad_report = IndependentVerilogVerifier::validate_verilog_rtl(broken_rtl);
    assert!(!bad_report.is_valid);
    assert!(
        bad_report
            .diagnostics
            .iter()
            .any(|d| d.contains("num_vector_lanes")),
        "Expected undeclared identifier diagnostic, got: {:?}",
        bad_report.diagnostics
    );
    assert!(
        bad_report.diagnostics.iter().any(|d| d.contains("'0")),
        "Expected SV-only '0 diagnostic, got: {:?}",
        bad_report.diagnostics
    );

    // 2. All 5 synthesized RtlDatapathSpec variants MUST pass cleanly
    let engine = TacticMorphogenesisEngine::new(4.2);
    for (name, spec) in [
        ("stream_pred", RtlDatapathSpec::StreamPredictor),
        ("rev_alu", RtlDatapathSpec::ReversibleAlu),
        ("cxl_xbar", RtlDatapathSpec::CxlReduction),
        ("pkt_cls", RtlDatapathSpec::PacketClassifier),
        ("vec_xor", RtlDatapathSpec::VectorXorMask),
    ] {
        let m = engine.synthesize_module_with_spec(name, 8, spec).unwrap();
        let rep = IndependentVerilogVerifier::validate_verilog_rtl(&m.synthesizable_verilog_code);
        assert!(
            rep.is_valid,
            "Spec {:?} failed RTL validation: {:?}",
            spec, rep.diagnostics
        );
        assert!(
            rep.declared_parameters
                .contains(&"NUM_VECTOR_LANES".to_string())
        );
        assert!(
            rep.declared_parameters
                .contains(&"VECTOR_WIDTH".to_string())
        );
    }
}
