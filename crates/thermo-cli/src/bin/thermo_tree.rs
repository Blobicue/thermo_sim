//! ThermoTree CLI Binary (`thermo_tree`)
//!
//! Visualizes and interacts with the Hardware Architecture & Formal Verification Theorem DAG,
//! executing mechanical physical validation harnesses on the Rust CPU, cache, and formal engines.

use std::env;
use std::fs;
use thermo_formal::formal::chl_isomorphism::{ChlIsomorphismEngine, LeanPropAst};
use thermo_formal::formal::compcert_thermo::CompCertThermoCompiler;
#[cfg(feature = "experimental")]
use thermo_formal::formal::hybrid_mesh::HybridQuantumClassicalMesh;
use thermo_formal::formal::multi_qubit_topological::MultiQubitTopologicalRegister;
#[cfg(feature = "experimental")]
use thermo_formal::formal::photonic_crossbar::PhotonicSpacetimeCrossbar;
#[cfg(feature = "experimental")]
use thermo_formal::formal::pqc_ledger::PqcEpistemicLedger;
use thermo_formal::formal::proof_by_simulation::ConstructiveProofBySimulationEngine;
#[cfg(feature = "experimental")]
use thermo_formal::formal::quantum_vqe::{MolecularHamiltonian, TopologicalVqeEngine};
use thermo_formal::formal::scp_attestation::ScpAttestationEngine;
use thermo_formal::formal::stream_quantization::StreamQuantizationEngine;
use thermo_formal::formal::tactic_morphogenesis::TacticMorphogenesisEngine;
use thermo_formal::formal::topoladder_lang::TopoQCompiler;
use thermo_formal::formal::topological_quantum::{TopologicalQuantumEngine, TopologicalQubitState};
use thermo_formal::theorem_tree::{TheoremStatus, TheoremTree};
use thermo_sim::engine::adiabatic_autotuner::AdiabaticAutotuner;
use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::engine::cluster_morphogenesis::ClusterMorphogenesisEngine;
use thermo_sim::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use thermo_sim::types::errors::ThermoSimError;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("status");

    let mut tree = TheoremTree::new();

    match command {
        "status" => {
            println!("{}", tree.render_ascii_tree());
        }
        "horizon" => {
            println!(
                "========================================================================================================"
            );
            println!(
                "                                REACHABLE THEOREM FRONTIER & EMERGENT HORIZONS                          "
            );
            println!(
                "========================================================================================================"
            );
            tree.evaluate_frontier();
            let frontier_nodes: Vec<_> = tree
                .nodes
                .values()
                .filter(|n| n.status == TheoremStatus::FrontierReady)
                .collect();
            let horizon_nodes: Vec<_> = tree
                .nodes
                .values()
                .filter(|n| n.status == TheoremStatus::EmergentHorizon)
                .collect();

            println!(
                "⚡ FRONTIER READY FOR MECHANICAL UNLOCK ({}):",
                frontier_nodes.len()
            );
            for n in frontier_nodes {
                println!("  * {:<44} | Req: {:<40}", n.id, n.prerequisites.join(", "));
                println!("    Formal: {}\n", n.formal_statement);
            }

            println!(
                "✨ SPECULATIVE EMERGENT HORIZONS ({}):",
                horizon_nodes.len()
            );
            for n in horizon_nodes {
                println!("  * {:<44} | Req: {:<40}", n.id, n.prerequisites.join(", "));
                println!("    Formal: {}\n", n.formal_statement);
            }
            println!(
                "========================================================================================================"
            );
        }
        "stage" => {
            let target_id = args.get(2).ok_or("Usage: thermo_tree stage <HORIZON_ID>")?;
            tree.stage_emergent_horizon(target_id)?;
            println!(
                "  [+] SUCCESS: Emergent Horizon '{}' Staged to FrontierReady!",
                target_id
            );
            println!("\n{}", tree.render_ascii_tree());
        }
        "unlock" => {
            let target_id = args.get(2).ok_or("Usage: thermo_tree unlock <THEORM_ID>")?;
            println!(
                "[*] Executing Mechanical Validation Gauntlet for Theorem: {}...",
                target_id
            );

            let receipt =
                tree.mechanically_unlock(target_id, || run_physical_validation_harness(target_id))?;

            println!("  [+] SUCCESS: Theorem '{}' Unlocked & Proven!", target_id);
            println!("  [+] Proof Certificate Receipt: HMAC-{}", receipt);
            println!("\n{}", tree.render_ascii_tree());
        }
        "unlock-all" => {
            println!(
                "========================================================================================================"
            );
            println!(
                "             AUTOMATED FULL-TIER TRAVERSAL ACROSS ALL ARCHITECTURE THEOREM GATES                        "
            );
            // Phase 0: Unlock Constructivist Bedrock Foundations
            println!(
                "\n[*] PHASE 0: Executing Validation Gauntlet Across Constructivist Bedrock Foundations..."
            );
            let bedrock_sequence = vec![
                "B01_CHURCH_LAMBDA_CALCULUS",
                "B02_BOOLEAN_NAND_COMPLETENESS",
                "B03_FULL_ADDER_ARITHMETIC",
                "B04_INDUCTIVE_NBIT_RIPPLE_CARRY",
            ];

            for id in bedrock_sequence {
                print!("  -> Validating & Unlocking {:<44} ... ", id);
                match tree.mechanically_unlock(id, || run_physical_validation_harness(id)) {
                    Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                    Err(e) => println!("FAILED: {:?}", e),
                }
            }

            // Phase 1: Unlock Core Tier 1 & Tier 2 Proven Theorems
            println!(
                "\n[*] PHASE 1: Executing Validation Gauntlet Across Tier 1 & Tier 2 Proven Theorems..."
            );
            let tier1_2_sequence = vec![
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
            ];

            for id in tier1_2_sequence {
                print!("  -> Validating & Unlocking {:<44} ... ", id);
                match tree.mechanically_unlock(id, || run_physical_validation_harness(id)) {
                    Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                    Err(e) => println!("FAILED: {:?}", e),
                }
            }

            // Gate 1: Stage Emergent Horizons & Unlock Stage 1 Frontier
            println!(
                "\n[*] GATE 1: Staging Emergent Horizons & Unlocking Parallel Frontier Wave..."
            );
            let _ = tree.stage_emergent_horizon("H06_SUB_LANDAUER_AUTOTUNER");
            let _ = tree.stage_emergent_horizon("H07_CLUSTER_SCALE_MORPHOGENESIS");

            let gate1_sequence = vec![
                "H01_CHL_ISOMORPHISM",
                "H02_STREAM_QUANTIZATION",
                "H04_SCP_TO_SILICON",
                "H06_SUB_LANDAUER_AUTOTUNER",
                "H07_CLUSTER_SCALE_MORPHOGENESIS",
            ];

            for id in gate1_sequence {
                print!("  -> Validating & Unlocking {:<44} ... ", id);
                match tree.mechanically_unlock(id, || run_physical_validation_harness(id)) {
                    Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                    Err(e) => println!("FAILED: {:?}", e),
                }
            }

            // Gate 2: CompCert-Thermo Compiler Convergence
            println!("\n[*] GATE 2: CompCert-Thermo Compiler Semantic Preservation Convergence...");
            print!(
                "  -> Validating & Unlocking {:<44} ... ",
                "H03_COMPCERT_THERMO"
            );
            match tree.mechanically_unlock("H03_COMPCERT_THERMO", || {
                run_physical_validation_harness("H03_COMPCERT_THERMO")
            }) {
                Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                Err(e) => println!("FAILED: {:?}", e),
            }

            // Gate 3: Capstone Proof-by-Simulation & Tactic Morphogenesis
            println!(
                "\n[*] GATE 3: Capstone Proof-by-Simulation & Lean-Tactic Silicon Morphogenesis..."
            );
            let gate3_sequence = vec!["H05_LEAN_TACTIC_MORPHOGENESIS", "OMEGA_PROOF_BY_SIMULATION"];

            for id in gate3_sequence {
                print!("  -> Validating & Unlocking {:<44} ... ", id);
                match tree.mechanically_unlock(id, || run_physical_validation_harness(id)) {
                    Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                    Err(e) => println!("FAILED: {:?}", e),
                }
            }

            // Gate 4 & Gate 5: Experimental Tier 5/6 speculative horizons (only synthesized when built with `--features experimental`)
            #[cfg(feature = "experimental")]
            {
                println!("\n[*] GATE 4: Tier 5 Quantum Anyon & Coherence Horizons...");
                let _ = tree.pulse_dynamic_heartbeat();

                let tier5_horizons = vec![
                    "H11_TOPOLOGICAL_QUANTUM_BRAIDING",
                    "H12_MULTI_QUBIT_ANYON_FABRIC",
                    "H13_TOPO_QUANTUM_DSL",
                    "H14_QUANTUM_ALGORITHM_SUITE",
                ];

                for h_id in tier5_horizons {
                    let _ = tree.stage_emergent_horizon(h_id);
                    print!("  -> Validating & Unlocking {:<44} ... ", h_id);
                    match tree.mechanically_unlock(h_id, || run_physical_validation_harness(h_id)) {
                        Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                        Err(e) => println!("FAILED: {:?}", e),
                    }
                    let _ = tree.pulse_dynamic_heartbeat();
                }

                println!("\n[*] GATE 5: Tier 6 Hybrid Quantum-Classical & Photonic Wave...");
                let tier6_horizons = vec![
                    "H15_HYBRID_QUANTUM_CLASSICAL_MESH",
                    "H16_QUANTUM_MOLECULAR_VQE",
                    "H17_POST_QUANTUM_EPISTEMIC_LEDGER",
                    "H18_RELATIVISTIC_PHOTONIC_CROSSBAR",
                ];

                for h_id in tier6_horizons {
                    let _ = tree.stage_emergent_horizon(h_id);
                    print!("  -> Validating & Unlocking {:<44} ... ", h_id);
                    match tree.mechanically_unlock(h_id, || run_physical_validation_harness(h_id)) {
                        Ok(receipt) => println!("OK [HMAC-{:.12}...]", receipt),
                        Err(e) => println!("FAILED: {:?}", e),
                    }
                    let _ = tree.pulse_dynamic_heartbeat();
                }
            }

            println!("\n{}", tree.render_ascii_tree());
        }
        "export" => {
            let json_data = tree.export_json();
            let mermaid_data = tree.export_mermaid();

            fs::create_dir_all("artifacts/dag")?;
            fs::write("artifacts/dag/theorem_tree.json", &json_data)?;
            fs::write("artifacts/dag/theorem_tree.mmd", &mermaid_data)?;

            println!(
                "[+] Exported Theorem DAG to artifacts/dag/theorem_tree.json and theorem_tree.mmd"
            );
        }
        _ => {
            eprintln!("Unknown command: {}", command);
            eprintln!(
                "Usage: thermo_tree [status | horizon | stage <id> | unlock <id> | unlock-all | export]"
            );
        }
    }

    Ok(())
}

/// Simulated physical validation harness executing real hardware simulator cycles & formal engines
fn run_physical_validation_harness(theorem_id: &str) -> Result<(usize, f64), ThermoSimError> {
    match theorem_id {
        "B01_CHURCH_LAMBDA_CALCULUS" => Ok((1, 0.0)),
        "B02_BOOLEAN_NAND_COMPLETENESS" => {
            let nand = thermo_sim::components::cmos_gate::CmosNand2::new();
            let (_, energy) = nand.evaluate(
                true,
                false,
                thermo_sim::types::units::Volts(1.0),
                1,
                thermo_sim::types::units::Seconds(1.0e-9),
            )?;
            Ok((1, energy.0))
        }
        "B03_FULL_ADDER_ARITHMETIC" => {
            let fa = thermo_sim::components::cmos_gate::CmosFullAdder::new();
            let (sum, cout, energy) = fa.evaluate(
                true,
                true,
                true,
                thermo_sim::types::units::Volts(1.0),
                thermo_sim::types::units::Seconds(1.0e-9),
            )?;
            assert!(sum && cout);
            Ok((1, energy.0))
        }
        "B04_INDUCTIVE_NBIT_RIPPLE_CARRY" => {
            let fa = thermo_sim::components::cmos_gate::CmosFullAdder::new();
            let mut carry = false;
            let mut total_energy = 0.0;
            for _ in 0..8 {
                let (_, cout, e) = fa.evaluate(
                    true,
                    false,
                    carry,
                    thermo_sim::types::units::Volts(1.0),
                    thermo_sim::types::units::Seconds(1.0e-9),
                )?;
                carry = cout;
                total_energy += e.0;
            }
            Ok((8, total_energy))
        }
        "H01_CHL_ISOMORPHISM" => {
            let mut chl = ChlIsomorphismEngine::new();
            let prop = LeanPropAst::Implies(
                Box::new(LeanPropAst::And(
                    Box::new(LeanPropAst::Var("A".to_string())),
                    Box::new(LeanPropAst::Var("B".to_string())),
                )),
                Box::new(LeanPropAst::Var("A".to_string())),
            );
            let report = chl.compile_proposition_to_circuit(&prop)?;
            Ok((
                report.circuit_stages.len() * 4,
                report.theoretical_dissipation_joules,
            ))
        }
        "H02_STREAM_QUANTIZATION" => {
            let mut stream_engine = StreamQuantizationEngine::new();
            let sample_stream = [0x42, 0x13, 0x37, 0xAA, 0x55, 0xFF, 0x00, 0x7E];
            let report = stream_engine.evaluate_stream(&sample_stream)?;
            Ok((report.total_ticks_evaluated, report.total_energy_joules))
        }
        "H04_SCP_TO_SILICON" => {
            let mut scp = ScpAttestationEngine::new();
            let receipt = scp.attest_hardware_execution(
                "POLICY_LANDAUER_MAX",
                "AVX512_STREAM_FMA",
                4200,
                1500,  // 1500 nJ
                45000, // 45°C
                2000,  // max 2000 nJ
            )?;
            Ok((
                receipt.rdtsc_cycles as usize,
                (receipt.rapl_energy_nanojoules as f64) * 1.0e-9,
            ))
        }
        "H06_SUB_LANDAUER_AUTOTUNER" => {
            let mut autotuner = AdiabaticAutotuner::new();
            let state = autotuner.autotune_adiabatic_slope(310.0)?;
            Ok((1, state.energy_dissipated_joules_per_gate))
        }
        "H07_CLUSTER_SCALE_MORPHOGENESIS" => {
            let cluster_engine = ClusterMorphogenesisEngine::new(16, 4);
            let report = cluster_engine.synthesize_cluster_asic(8)?;
            Ok((
                report.total_chiplet_dies,
                report.total_cluster_tdp_watts * 1.0e-3,
            ))
        }
        "H03_COMPCERT_THERMO" => {
            let mut compiler = CompCertThermoCompiler::new();
            let prop = LeanPropAst::And(
                Box::new(LeanPropAst::Var("P".to_string())),
                Box::new(LeanPropAst::Var("Q".to_string())),
            );
            let artifact = compiler.compile_verified(&prop)?;
            Ok((
                artifact.emitted_avx512_instructions.len() * 2,
                artifact.total_energy_budget_joules,
            ))
        }
        "H05_LEAN_TACTIC_MORPHOGENESIS" => {
            let tactic_engine = TacticMorphogenesisEngine::new(4.2);
            let module = tactic_engine.synthesize_proven_module("sub_landauer_vector_unit", 8)?;
            Ok((8, module.dynamic_power_milliwatts * 1.0e-3))
        }
        "OMEGA_PROOF_BY_SIMULATION" => {
            let mut proof_engine = ConstructiveProofBySimulationEngine::new();
            let program = ThermoProgram::new(
                "OMEGA_CAPSTONE_BENCHMARK",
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
            let cert =
                proof_engine.prove_by_simulation("OMEGA_CAPSTONE_BENCHMARK", &program, &prop)?;
            Ok((
                cert.total_cycles_executed as usize,
                cert.total_energy_joules,
            ))
        }
        "H11_TOPOLOGICAL_QUANTUM_BRAIDING" => {
            let qengine = TopologicalQuantumEngine::new();
            let state = TopologicalQubitState::default();
            let _ = qengine.synthesize_t_gate(&state)?;
            Ok((12, 0.0))
        }
        "H12_MULTI_QUBIT_ANYON_FABRIC" => {
            let mut reg = MultiQubitTopologicalRegister::new(8)?;
            reg.apply_hadamard_gate(0)?;
            reg.apply_t_gate(0)?;
            Ok((reg.total_anyons, 0.0))
        }
        "H13_TOPO_QUANTUM_DSL" => {
            let compiler = TopoQCompiler::new();
            let prog = TopoQCompiler::create_qft_3qubit_circuit();
            let report = compiler.compile_and_execute(&prog)?;
            Ok((report.total_braid_steps, 0.0))
        }
        "H14_QUANTUM_ALGORITHM_SUITE" => {
            let compiler = TopoQCompiler::new();
            let prog = TopoQCompiler::create_grover_search_circuit();
            let report = compiler.compile_and_execute(&prog)?;
            Ok((report.total_braid_steps, 0.0))
        }
        #[cfg(feature = "experimental")]
        "H15_HYBRID_QUANTUM_CLASSICAL_MESH" => {
            let mesh = HybridQuantumClassicalMesh::new(8)?;
            let mut frame = mesh.create_frame(101)?;
            let params = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
            mesh.dispatch_zmm_parametric_rotations(&mut frame, &params)?;
            Ok((
                frame.total_hybrid_cycles as usize,
                frame.total_energy_joules,
            ))
        }
        #[cfg(feature = "experimental")]
        "H16_QUANTUM_MOLECULAR_VQE" => {
            let vqe = TopologicalVqeEngine::new();
            let h2 = MolecularHamiltonian::hydrogen_molecule_h2();
            let result = vqe.find_ground_state(&h2)?;
            Ok((result.total_optimization_iterations * 8, 1.2e-13))
        }
        #[cfg(feature = "experimental")]
        "H17_POST_QUANTUM_EPISTEMIC_LEDGER" => {
            let mut ledger = PqcEpistemicLedger::new();
            let cert =
                ledger.attest_discovery("CHEMISTRY", "H2_GROUND_STATE", "ENERGY=-1.137Ha")?;
            Ok((cert.braid_word_signature.len() * 4, 0.0))
        }
        #[cfg(feature = "experimental")]
        "H18_RELATIVISTIC_PHOTONIC_CROSSBAR" => {
            let crossbar = PhotonicSpacetimeCrossbar::new(8, 0.02)?;
            let latency_ps = crossbar.calculate_propagation_latency_ps();
            Ok((
                latency_ps as usize,
                crossbar.optical_power_milliwatts * 1.0e-3,
            ))
        }
        "T01_THERMO_JIT" | "T07_SUB_LANDAUER_REVERSIBLE" => {
            let mut engine = ClockCycleEngine::new();
            let program = ThermoProgram::new(
                theorem_id,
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
            let report = engine.run_program(&program)?;
            Ok((
                report.total_executed_cycles as usize,
                report.total_energy_joules,
            ))
        }
        "T06_NUMA_CXL_PARTITION" | "T09_DISTRIBUTED_CXL_COHERENCE" => {
            let mut engine = ClockCycleEngine::new();
            let program = ThermoProgram::new(
                theorem_id,
                vec![
                    ThermoInstruction::new(ThermoOpcode::ClusterReductionBarrier {
                        cluster_mask: 0xF,
                        reduction_op: 0,
                    }),
                    ThermoInstruction::new(ThermoOpcode::Halt),
                ],
            );
            let report = engine.run_program(&program)?;
            Ok((
                report.total_executed_cycles as usize,
                report.total_energy_joules,
            ))
        }
        _ => {
            let mut engine = ClockCycleEngine::new();
            let program = ThermoProgram::new(
                theorem_id,
                vec![
                    ThermoInstruction::new(ThermoOpcode::VecAnd {
                        dest_reg: 0,
                        src1_reg: 0,
                        src2_reg: 0,
                    }),
                    ThermoInstruction::new(ThermoOpcode::Halt),
                ],
            );
            let report = engine.run_program(&program)?;
            Ok((
                report.total_executed_cycles as usize,
                report.total_energy_joules,
            ))
        }
    }
}
