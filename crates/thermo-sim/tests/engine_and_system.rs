use thermo_sim::*;

#[test]
fn test_physics_dag_topological_sort_pass() {
    let dag = PhysicsDag::new();
    let sorted = dag.topological_sort().unwrap();

    assert_eq!(sorted.len(), 21);
    assert_eq!(sorted[0].level(), DagLevel::Level0Physics);
}

#[test]
fn test_physics_dag_transitive_validation_pass() {
    let dag = PhysicsDag::new();
    let compiler_target = DagNodeId::Compiler501BitSlicePipelineRouter;

    let result = dag.validate_node_transitive(&compiler_target);
    assert!(result.is_ok());
}

#[test]
fn test_physics_dag_invalidation_cascade_refusal() {
    let mut dag = PhysicsDag::new();

    dag.invalidate_node_and_dependents(&DagNodeId::Phys001LandauerLimit);

    let compiler_target = DagNodeId::Compiler501BitSlicePipelineRouter;
    let result = dag.validate_node_transitive(&compiler_target);

    assert!(
        matches!(result, Err(ThermoSimError::DagDependencyViolation { .. })),
        "Expected DAG contract refusal when Level 0 Landauer limit is invalidated!"
    );
}

#[test]
fn test_secondary_semantic_dag_topological_sort_pass() {
    let semantic_dag = SemanticDag::new();
    let sorted = semantic_dag.topological_sort().unwrap();

    assert_eq!(
        sorted.len(),
        11,
        "Secondary Semantic DAG must contain exactly 11 semantic concepts!"
    );
}

#[test]
fn test_clock_cycle_engine_program_execution() {
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;

    let mut engine = ClockCycleEngine::new();

    let prog = ThermoProgram::new(
        "Vector Benchmark Program",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::LoadL2 {
                dest_reg: 1,
                cache_line_idx: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 2,
                cache_line_idx: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&prog).unwrap();

    assert_eq!(report.executed_instructions_count, 4);
    assert_eq!(report.total_executed_cycles, 29);
    assert!(report.total_energy_joules > 0.0);
    assert!(report.average_power_watts > 0.0);
}

#[test]
fn test_native_avx512_assembly_export() {
    use thermo_sim::engine::isa::*;
    use thermo_sim::engine::native_exporter::*;

    let prog = ThermoProgram::new(
        "Export Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let asm = NativeBinaryExporter::export_to_avx512_assembly(&prog);
    assert!(asm.contains("vpandd %zmm1, %zmm0, %zmm2"));
    assert!(asm.contains("rdtsc"));
}

#[test]
fn test_proof_certificate_generation() {
    use thermo_sim::dag::graph::PhysicsDag;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;
    use thermo_sim::engine::proof_certificate::*;

    let mut engine = ClockCycleEngine::new();
    let dag = PhysicsDag::new();

    let prog = ThermoProgram::new(
        "Proof Test Program",
        vec![
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 0,
                src1_reg: 0,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&prog).unwrap();
    let cert = ProofCertificateGenerator::generate_certificate(&prog, &report, &dag);
    let json = ProofCertificateGenerator::export_to_json(&cert);

    assert!(cert.is_physically_proven);
    assert!(!report.cycle_trace.is_empty());
    assert!(report.min_vdd_supply_volts > 0.95 && report.min_vdd_supply_volts <= 1.10);
    assert!(report.max_oxide_field_v_per_cm > 0.0 && report.max_oxide_field_v_per_cm < 1.0e7);
    assert_eq!(cert.min_vdd_supply_volts, report.min_vdd_supply_volts);
    assert_eq!(
        cert.max_oxide_field_v_per_cm,
        report.max_oxide_field_v_per_cm
    );
    assert_eq!(cert.peak_power_watts, report.peak_power_watts);
    assert_ne!(cert.timestamp_utc, "2026-08-13T18:28:00Z");
    assert!(cert.timestamp_utc.ends_with('Z'));
    assert!(json.contains("THERMO_SIM_PROOF_BY_SIMULATION_V2"));
    assert!(json.contains("HMAC-SHA256:"));
    assert!(json.contains("signing_key_source"));
}

#[test]
fn test_vector_shift_and_fma_execution() {
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;

    let mut engine = ClockCycleEngine::new();
    engine.processor.cores[0].zmm_registers[0].bits = [true; 512];
    engine.processor.cores[0].zmm_registers[1].bits = [true; 512];
    engine.processor.cores[0].zmm_registers[2].bits = [false; 512];

    let prog = ThermoProgram::new(
        "Extended Vector Operations Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::VecSll {
                dest_reg: 3,
                src_reg: 0,
                shift_bits: 4,
            }),
            ThermoInstruction::new(ThermoOpcode::VecSrl {
                dest_reg: 4,
                src_reg: 3,
                shift_bits: 4,
            }),
            ThermoInstruction::new(ThermoOpcode::VecFma {
                dest_reg: 5,
                src1_reg: 0,
                src2_reg: 1,
                src3_reg: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::VecBlend {
                dest_reg: 6,
                src1_reg: 0,
                src2_reg: 2,
                mask_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&prog).unwrap();
    assert_eq!(report.executed_instructions_count, 4);
    assert!(report.total_energy_joules > 0.0);
}

#[test]
fn test_interconnect_and_jit_loader() {
    use thermo_sim::engine::hardware_deployer::AutomatedHardwareDeployer;
    use thermo_sim::engine::multi_core::MultiCoreProcessor7800X3D;

    let processor = MultiCoreProcessor7800X3D::new();
    let (cycles, energy) = processor.calculate_interconnect_transfer_cost(256);
    assert_eq!(cycles, 40);
    assert!(energy.0 > 0.0);

    let dummy_bytes = vec![0x90, 0x90, 0xC3];
    let jit_res = AutomatedHardwareDeployer::execute_jit_in_memory(&dummy_bytes);
    assert!(
        matches!(
            jit_res,
            Err(ThermoSimError::UnsupportedHardwareOperation { .. })
        ),
        "Raw RWX JIT execution must fail closed with UnsupportedHardwareOperation"
    );
}

#[test]
fn test_full_system_heterogeneous_hardware() {
    use thermo_sim::components::dram::Ddr5MemoryController;
    use thermo_sim::components::gpu_tensor::GpuTensorCoreAccelerator;
    use thermo_sim::components::nvme_ssd::NvmePcie5Storage;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;
    use thermo_sim::types::units::Hertz;

    let cpu_f_clock = Hertz(4.2e9);

    let mut dram = Ddr5MemoryController::new();
    let (cycles_conflict, _e1) = dram.access_memory(0x1000, false, cpu_f_clock).unwrap();
    let (cycles_hit, _e2) = dram.access_memory(0x1000, false, cpu_f_clock).unwrap();
    assert!(cycles_conflict > cycles_hit);

    let mut ssd = NvmePcie5Storage::new();
    let (read_cycles, _e3) = ssd.read_page(0, cpu_f_clock).unwrap();
    let (write_cycles, _e4) = ssd.write_page(1, cpu_f_clock).unwrap();
    assert!(write_cycles > read_cycles);

    let mut gpu = GpuTensorCoreAccelerator::new();
    let ma = [1.0f32; 256];
    let mb = [1.0f32; 256];
    let (out, _cycles, e_mma, _p) = gpu.execute_mma_fp16(&ma, &mb, cpu_f_clock).unwrap();
    assert_eq!(out.len(), 256);
    assert!(e_mma.0 > 0.0);

    let mut engine = ClockCycleEngine::new();
    let full_sys_prog = ThermoProgram::new(
        "Full System Heterogeneous Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::DramLoad {
                dest_reg: 0,
                dram_addr: 0x1000,
            }),
            ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                dest_reg: 1,
                src1_reg: 0,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::NvmeWrite {
                src_reg: 1,
                lba: 10,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&full_sys_prog).unwrap();
    assert_eq!(report.executed_instructions_count, 3);
    assert!(report.total_executed_cycles > 100_000);
}

#[test]
fn test_project_library_load_program() {
    use thermo_sim::engine::isa::*;
    use thermo_sim::engine::project_library::*;

    let temp_dir = std::env::temp_dir().join(format!("thermo_sim_test_lib_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);

    let library = ProjectLibraryManager::new(&temp_dir);
    let prog = ThermoProgram::new(
        "Test Dynamic Load",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let meta = library
        .register_project("999_test_proj", "Test Dynamic Load", "Desc", "Agent", &prog)
        .unwrap();
    assert_eq!(meta.id, "999_test_proj");

    let loaded_prog = library.load_program("999_test_proj").unwrap();
    assert_eq!(loaded_prog.name, "Test Dynamic Load");
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_absolute_100_percent_full_pc_topology() {
    use thermo_sim::components::pch_chipset::PlatformControllerHub;
    use thermo_sim::components::usb_nic::UsbAndNetworkController;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;
    use thermo_sim::types::units::Hertz;

    let cpu_f_clock = Hertz(4.2e9);

    let mut pch = PlatformControllerHub::new();
    let (pch_cycles, e_pch) = pch.transfer_dmi_payload(64, cpu_f_clock).unwrap();
    assert!(pch_cycles > 0);
    assert!(e_pch.0 > 0.0);

    let mut usb_nic = UsbAndNetworkController::new();
    let (usb_cycles, e_usb) = usb_nic.transfer_usb_data(512, cpu_f_clock).unwrap();
    let (nic_cycles, e_nic) = usb_nic.transfer_nic_dma_packet(1500, cpu_f_clock).unwrap();
    assert!(usb_cycles > 0 && e_usb.0 > 0.0);
    assert!(nic_cycles > 0 && e_nic.0 > 0.0);

    let mut engine = ClockCycleEngine::new();
    let pc_prog = ThermoProgram::new(
        "100% Full PC System Topology Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::NicPacketDma {
                dest_reg: 0,
                frame_bytes: 1500,
            }),
            ThermoInstruction::new(ThermoOpcode::UsbHostTransfer {
                dest_reg: 1,
                payload_bytes: 512,
            }),
            ThermoInstruction::new(ThermoOpcode::PchDmiTransfer {
                dest_reg: 2,
                payload_bytes: 64,
            }),
            ThermoInstruction::new(ThermoOpcode::NvmeRead {
                dest_reg: 3,
                lba: 10,
            }),
            ThermoInstruction::new(ThermoOpcode::DramLoad {
                dest_reg: 4,
                dram_addr: 0x1000,
            }),
            ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                dest_reg: 5,
                src1_reg: 3,
                src2_reg: 4,
            }),
            ThermoInstruction::new(ThermoOpcode::DramStore {
                src_reg: 5,
                dram_addr: 0x2000,
            }),
            ThermoInstruction::new(ThermoOpcode::NvmeWrite {
                src_reg: 5,
                lba: 20,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&pc_prog).unwrap();
    assert_eq!(report.executed_instructions_count, 8);
    assert!(report.total_executed_cycles > 900_000);
}

#[test]
fn test_hardware_topology_graph_rag_and_neural_net() {
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::graph_rag::*;
    use thermo_sim::engine::isa::*;

    let mut rag = HardwareTopologyGraphRag::new();
    let res = rag.query_hardware_topology(20, &[]).unwrap();
    assert_eq!(res.target_node_name, "AVX-512 FMA Vector Unit");
    assert!(res.optimal_path_nodes.len() >= 2);
    assert!(res.physical_proof_validity);

    let workload = [0.6, 0.7, 0.8];
    let activations = rag.neural_net.forward_pass(&workload);
    assert_eq!(activations.len(), 3);

    let _initial_loss = rag.neural_net.current_physics_loss;
    let new_loss = rag.neural_net.backpropagate_physics_loss(1.5e11);
    assert!(new_loss >= 0.0);

    let mut engine = ClockCycleEngine::new();
    let rag_prog = ThermoProgram::new(
        "Graph RAG & Neural Query Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::GraphRagQuery {
                dest_reg: 0,
                target_subsystem_id: 20,
            }),
            ThermoInstruction::new(ThermoOpcode::GraphRagQuery {
                dest_reg: 1,
                target_subsystem_id: 41,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&rag_prog).unwrap();
    assert_eq!(report.executed_instructions_count, 2);
    assert!(report.total_executed_cycles >= 84);
}

#[test]
fn test_semantic_hardware_topology_engine() {
    use thermo_sim::dag::semantic::*;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::graph_rag::*;
    use thermo_sim::engine::isa::*;

    let rag = HardwareTopologyGraphRag::new();
    let sem_res = rag
        .query_semantic_hardware_intent(SemanticNodeId::Sem008ComputeBoundMatrixMath)
        .unwrap();
    assert_eq!(sem_res.target_node_name, "AVX-512 FMA Vector Unit");
    assert!(
        sem_res
            .recommended_optimization_strategy
            .contains("SEMANTIC INTENT STRATEGY")
    );

    let mut engine = ClockCycleEngine::new();
    let sem_prog = ThermoProgram::new(
        "Semantic Hardware Intent Query Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 0,
                intent_id: 8,
            }),
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 1,
                intent_id: 10,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&sem_prog).unwrap();
    assert_eq!(report.executed_instructions_count, 2);
    assert!(report.total_executed_cycles >= 48);
}

#[test]
fn test_thermodynamic_jit_compiler_compilation_and_execution() {
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::thermo_jit::*;
    use thermo_sim::types::errors::ThermoSimError;

    let mut jit = ThermodynamicJitCompiler::new();

    let ast = ExprAst::MatrixMultiply {
        a: Box::new(ExprAst::Fma {
            a: Box::new(ExprAst::BitwiseAnd(
                Box::new(ExprAst::Add(
                    Box::new(ExprAst::ConstantVector([1; 8])),
                    Box::new(ExprAst::MemoryLoad { cache_line_idx: 1 }),
                )),
                Box::new(ExprAst::Sub(
                    Box::new(ExprAst::Variable(0)),
                    Box::new(ExprAst::MemoryLoad { cache_line_idx: 2 }),
                )),
            )),
            b: Box::new(ExprAst::BitwiseOr(
                Box::new(ExprAst::Mul(
                    Box::new(ExprAst::MemoryLoad { cache_line_idx: 3 }),
                    Box::new(ExprAst::MemoryLoad { cache_line_idx: 4 }),
                )),
                Box::new(ExprAst::BitwiseXor(
                    Box::new(ExprAst::MemoryLoad { cache_line_idx: 5 }),
                    Box::new(ExprAst::ConstantVector([2; 8])),
                )),
            )),
            c: Box::new(ExprAst::MemoryLoad { cache_line_idx: 6 }),
        }),
        b: Box::new(ExprAst::MemoryLoad { cache_line_idx: 7 }),
    };

    let compiled_program = jit
        .compile_expression_to_proven_program("ComprehensiveJitAst", &ast)
        .unwrap();
    assert!(compiled_program.instructions.len() >= 10);

    let mut engine = ClockCycleEngine::new();
    let report = engine.run_program(&compiled_program).unwrap();
    assert!(report.executed_instructions_count >= 8);
    assert!(report.total_energy_joules > 0.0);

    let mut unphysical_jit = ThermodynamicJitCompiler::new();
    unphysical_jit.target_ops_per_watt = 1.0e20;
    let simple_ast = ExprAst::MemoryLoad { cache_line_idx: 0 };
    let refusal_res =
        unphysical_jit.compile_expression_to_proven_program("RefusalTest", &simple_ast);
    assert!(matches!(
        refusal_res,
        Err(ThermoSimError::ThermalBudgetExceeded { .. })
    ));
}

#[test]
fn test_telemetry_autotuner_closed_loop_convergence() {
    use thermo_sim::engine::telemetry_autotuner::*;

    let mut autotuner = TelemetryAutotuner::new();
    let live_sample = SiliconTelemetrySample {
        physical_rdtsc_cycles: 1000,
        rapl_package_joules: 5.2e-8,
        msr_junction_temp_c: 68.5,
        estimated_voltage_droop_v: 0.02,
    };

    for _ in 0..10 {
        let residual = autotuner.calibrate_step(&live_sample, 1005, 5.15e-8);
        assert!(residual >= 0.0);
    }

    assert!(autotuner.is_converged());
    assert!(autotuner.calibrated_theta_tim > 0.0);
    assert!(autotuner.calibrated_theta_sink > 0.0);
}

#[test]
fn test_multisocket_cxl_mesh_numa_contention() {
    use thermo_sim::components::cxl_mesh::*;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;

    let mut cxl = CxlMeshTopology::new();

    let (lat_local, _, is_rem_local) = cxl.perform_memory_access(0, 0x1000_0000, false);
    assert_eq!(lat_local, 106);
    assert!(!is_rem_local);

    let (lat_remote, _, is_rem_remote) = cxl.perform_memory_access(0, 0x5000_0000, true);
    assert_eq!(lat_remote, 421);
    assert!(is_rem_remote);
    assert_eq!(cxl.cross_socket_invalidation_traffic_bytes, 64);

    let (lat_cxl, _, is_cxl_pool) = cxl.perform_memory_access(0, 0x9000_0000, false);
    assert_eq!(lat_cxl, 273);
    assert!(is_cxl_pool);

    let mut engine = ClockCycleEngine::new();
    let cxl_prog = ThermoProgram::new(
        "CXL Memory Mesh Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::CxlMemoryPoolTransfer {
                dest_reg: 0,
                pool_addr: 0x9000_0000,
            }),
            ThermoInstruction::new(ThermoOpcode::NumaRemoteAccess {
                dest_reg: 1,
                remote_addr: 0x5000_0000,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );
    let report = engine.run_program(&cxl_prog).unwrap();
    assert_eq!(report.executed_instructions_count, 2);
    assert!(report.total_executed_cycles >= 694);
}

#[test]
fn test_reversible_sub_landauer_zero_entropy_erasure() {
    use thermo_sim::components::reversible_gate::*;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::reversible_jit::*;
    use thermo_sim::types::units::Joules;

    let mut gate_engine = ReversibleGateEngine::new();
    let e_rev = gate_engine.calculate_erasure_dissipation(true, 512);
    assert_eq!(e_rev.0, 0.0);

    let e_irrev = gate_engine.calculate_erasure_dissipation(false, 512);
    assert!(e_irrev.0 > 0.0);

    let control = [true; 512];
    let mut a = [true; 512];
    let mut b = [false; 512];
    let (loss, is_rev) = gate_engine.execute_fredkin_cswap_512(&control, &mut a, &mut b);
    assert!(is_rev);
    assert!(loss.0 > 0.0);
    assert!(!a[0]);
    assert!(b[0]);

    let mut rev_jit = ReversibleJitCompiler::new();
    let ast = vec![
        ReversibleAstNode::ReversibleCswap {
            control_reg: 2,
            reg_a: 0,
            reg_b: 1,
        },
        ReversibleAstNode::ReversibleCcnot {
            reg_a: 0,
            reg_b: 1,
            target_c: 3,
        },
        ReversibleAstNode::BennettChargeRecovery {
            reg: REVERSIBLE_SCRATCH_REG,
        },
    ];
    let prog = rev_jit
        .compile_reversible_pipeline("SubLandauerTest", &ast)
        .unwrap();
    assert_eq!(prog.instructions.len(), 7);

    let mut engine = ClockCycleEngine::new();
    let _ = engine.processor.cores[0].zmm_registers[0].write_bits([true; 512], Joules(1e-15));
    let _ = engine.processor.cores[0].zmm_registers[1].write_bits([false; 512], Joules(1e-15));
    let _ = engine.processor.cores[0].zmm_registers[2].write_bits([true; 512], Joules(1e-15));
    let _ = engine.processor.cores[0].zmm_registers[3].write_bits([false; 512], Joules(1e-15));

    let report = engine.run_program(&prog).unwrap();
    assert_eq!(report.executed_instructions_count, 6);

    assert!(!engine.processor.cores[0].zmm_registers[0].bits[0]);
    assert!(engine.processor.cores[0].zmm_registers[1].bits[0]);
}

#[test]
fn test_silicon_self_healing_aging_remapping() {
    use thermo_sim::engine::aging_remapper::*;

    let mut remapper = SiliconAgingRemapper::new();
    assert_eq!(remapper.get_physical_slate(0), 0);

    let mut remapped = false;
    let mut target_slate = 0;
    for _ in 0..100 {
        let (target, is_remap) = remapper.record_activity_and_check_remapping(0, 10_000_000, 360.0);
        if is_remap {
            remapped = true;
            target_slate = target;
            break;
        }
    }

    assert!(remapped);
    assert!(target_slate >= 32);
    assert_eq!(remapper.get_physical_slate(0), target_slate);
    assert_eq!(remapper.total_self_healing_remaps_count, 1);

    for _ in 0..200 {
        let _ = remapper.record_activity_and_check_remapping(1, 100_000, 300.0);
    }
    let slate0_state = remapper.slate_wear_table.get(&0).unwrap();
    assert!(!slate0_state.is_quarantined_for_cooling);
}

#[test]
fn test_distributed_cxl_cluster_reduction_barrier() {
    use thermo_sim::components::distributed_cxl::*;
    use thermo_sim::engine::clock_stepper::*;
    use thermo_sim::engine::isa::*;

    let mut cluster = DistributedCxlFabric::new();
    let (latency, energy) = cluster.execute_cluster_vector_reduction(0x0F);
    assert_eq!(latency, 343);
    assert!(energy > 0.0);
    assert_eq!(cluster.cluster_nodes[0].snoop_filter_hits, 1);

    let mut engine = ClockCycleEngine::new();
    let barrier_prog = ThermoProgram::new(
        "CXL Cluster Barrier Test",
        vec![
            ThermoInstruction::new(ThermoOpcode::ClusterReductionBarrier {
                cluster_mask: 0x0F,
                reduction_op: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );
    let report = engine.run_program(&barrier_prog).unwrap();
    assert_eq!(report.executed_instructions_count, 1);
    assert!(report.total_executed_cycles >= 343);
}

#[test]
fn test_silicon_morphogenesis_rtl_synthesis() {
    use thermo_sim::engine::silicon_morphogenesis::*;

    let mut morph = SiliconMorphogenesisEngine::new();
    let asic = morph.synthesize_workload_asic("CryptoTensorCore512", 512, 1.5e11);

    assert_eq!(asic.module_name, "CryptoTensorCore512");
    assert_eq!(asic.target_vector_width_bits, 512);
    assert_eq!(asic.pipeline_depth_stages, 5);
    assert!(asic.estimated_area_mm2 > 1.0);
    assert!(
        asic.synthesizable_verilog_code
            .contains("module CryptoTensorCore512")
    );
    assert!(asic.synthesizable_verilog_code.contains("stage_pipe [0:4]"));
}

#[test]
fn test_thermodynamic_complexity_entropy_metrics() {
    use thermo_sim::engine::thermo_complexity::*;

    let mut analyzer = ThermodynamicComplexityAnalyzer::new();

    let m_sub =
        analyzer.analyze_algorithm_complexity(ThermoComplexityClass::SubLandauerReversible, 100);
    assert_eq!(m_sub.total_erased_bits, 0);
    assert_eq!(m_sub.physical_entropy_joules_per_kelvin, 0.0);

    let m_p = analyzer.analyze_algorithm_complexity(ThermoComplexityClass::PThermodynamic, 100);
    assert!(m_p.total_erased_bits > 0);
    assert!(m_p.physical_entropy_joules_per_kelvin > 0.0);

    let m_np = analyzer.analyze_algorithm_complexity(ThermoComplexityClass::NPThermodynamic, 20);
    assert!(m_np.total_erased_bits >= (1 << 20));
    assert!(m_np.total_dissipated_energy_joules > m_p.total_dissipated_energy_joules);
}

#[test]
fn test_adiabatic_autotuner_sub_landauer_pacing() {
    use thermo_sim::engine::adiabatic_autotuner::*;

    let mut autotuner = AdiabaticAutotuner::new();
    let state = autotuner.autotune_adiabatic_slope(305.0).unwrap();

    assert!(state.rise_time_ps >= 200.0);
    assert!(state.energy_dissipated_joules_per_gate > 0.0);
    assert!(state.is_sub_landauer_active);
}

#[test]
fn test_cluster_morphogenesis_cxl_rtl_synthesis() {
    use thermo_sim::engine::cluster_morphogenesis::*;

    let cluster = ClusterMorphogenesisEngine::new(16, 4);
    let report = cluster.synthesize_cluster_asic(8).unwrap();

    assert_eq!(report.total_sockets, 16);
    assert_eq!(report.total_chiplet_dies, 64);
    assert!(report.total_cluster_area_mm2 > 0.0);
    assert!(
        report
            .synthesizable_verilog_rtl
            .contains("module cluster_cxl_mesh_morphogenesis")
    );
}

#[test]
fn test_core_module_7800x3d_execution_pass() {
    let mut core = CoreModule7800X3D::new();

    core.zmm_registers[0].bits = [true; 512];
    core.zmm_registers[1].bits = [false; 512];
    core.zmm_registers[1].bits[0] = true;

    let (step_energy, step_power) = core.execute_bitplane_step().unwrap();

    assert!(step_energy.0 > 0.0);
    assert!(step_power.0 > 0.0 && step_power.0 <= 120.0);
    assert_eq!(core.executed_cycles, 3);
}

#[test]
fn test_multicore_processor_7800x3d_execution_pass() {
    let mut processor = MultiCoreProcessor7800X3D::new();

    let (total_energy, total_power) = processor.execute_parallel_step().unwrap();

    assert!(total_energy.0 > 0.0);
    assert!(total_power.0 > 0.0 && total_power.0 <= 120.0);
    assert_eq!(processor.total_executed_cycles, 3);
}

#[test]
fn test_project_library_json_escaping_round_trip_in_temp_dir() {
    use thermo_sim::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};

    let tmp_root =
        std::env::temp_dir().join(format!("thermo_sim_lib_roundtrip_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_root);

    let mgr = ProjectLibraryManager::new(&tmp_root);
    let prog = ThermoProgram::new(
        "Escaped \"Quotes\" & \\Slashes\\",
        vec![
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 1,
                src1_reg: 0,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );
    let desc = "Line 1 \"quoted\"\nLine 2 \\path\\to\\file";
    let meta = mgr
        .register_project(
            "test_escaped_001",
            "Escaped \"Quotes\" & \\Slashes\\",
            desc,
            "Audit\"Agent",
            &prog,
        )
        .unwrap();

    assert!(meta.is_physically_proven);
    assert!(meta.created_utc.ends_with('Z'));
    assert_ne!(meta.created_utc, "2026-08-13T20:54:00Z");

    let listed = mgr.list_projects();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "test_escaped_001");
    assert_eq!(listed[0].name, "Escaped \"Quotes\" & \\Slashes\\");
    assert_eq!(listed[0].description, desc);
    assert_eq!(listed[0].author_agent, "Audit\"Agent");

    let reloaded = mgr.load_program("test_escaped_001").unwrap();
    assert_eq!(reloaded.name, "Escaped \"Quotes\" & \\Slashes\\");
    assert_eq!(reloaded.instructions.len(), 2);

    let _ = std::fs::remove_dir_all(&tmp_root);
}

#[test]
fn test_host_telemetry_probe_and_sim_to_real_calibration_suite() {
    use thermo_sim::engine::host_telemetry::{
        RaplSample, probe_host_telemetry, rapl_delta_joules, read_isa_counter, read_windows_qpc,
        run_calibration_suite,
    };

    let probe = probe_host_telemetry();
    assert!(!probe.isa_counter_name.is_empty());
    assert!(!probe.os_timer_name.is_empty());
    assert!(!probe.rapl_status.is_empty());

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        assert!(probe.isa_counter_available);
        let t0 = read_isa_counter().expect("ISA counter should be readable on x86_64/aarch64");
        let t1 = read_isa_counter().expect("ISA counter should be readable on x86_64/aarch64");
        assert!(t1 >= t0);
    }

    #[cfg(windows)]
    {
        let q0 = read_windows_qpc().expect("Windows QPC should be readable");
        let q1 = read_windows_qpc().expect("Windows QPC should be readable");
        assert!(q1 >= q0);
        assert!(!probe.rapl_available);
    }
    #[cfg(not(windows))]
    {
        assert!(read_windows_qpc().is_none());
    }

    // Verify RAPL wraparound arithmetic
    let wrap_j = rapl_delta_joules(
        RaplSample {
            energy_uj: 990_000,
            max_range_uj: 1_000_000,
        },
        RaplSample {
            energy_uj: 15_000,
            max_range_uj: 1_000_000,
        },
    );
    assert!((wrap_j - 0.025).abs() < 1e-9);

    // Run real multi-point calibration suite and check statistical invariants
    let report = run_calibration_suite(32).unwrap();
    assert_eq!(report.points.len(), 6);
    assert!(report.raw_rmse_ns.is_finite() && report.raw_rmse_ns >= 0.0);
    assert!(report.calibrated_rmse_ns.is_finite() && report.calibrated_rmse_ns >= 0.0);
    assert!(report.calibrated_rmse_ns <= report.raw_rmse_ns + 1e-9);
    assert!(report.r_squared >= 0.0 && report.r_squared <= 1.0);

    let json = report.to_json();
    assert!(json.contains("\"raw_rmse_ns\""));
    assert!(json.contains("\"calibrated_rmse_ns\""));
    assert!(json.contains("\"ols_slope_alpha\""));
    assert!(json.contains("\"points\""));
}

#[test]
fn test_chacha20_rfc8439_quarter_round_exact_vector() {
    use thermo_sim::engine::clock_stepper::ClockCycleEngine;
    use thermo_sim::engine::thermo_asm::{bits512_to_u64, parse_thermo_assembly};

    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/chacha20_quarter_round.thermo"),
    )
    .expect("read chacha20_quarter_round.thermo");
    let asm = parse_thermo_assembly(&src).expect("parse chacha20_quarter_round.thermo");

    let mut engine = ClockCycleEngine::new();
    asm.apply_seeds_to_engine(&mut engine).unwrap();
    let report = engine.run_program(&asm.program).unwrap();

    assert_eq!(report.executed_instructions_count, 20);
    assert_eq!(
        bits512_to_u64(&engine.processor.cores[0].zmm_registers[0].bits),
        0xEA2A_92F4
    );
    assert_eq!(
        bits512_to_u64(&engine.processor.cores[0].zmm_registers[1].bits),
        0xCB1C_F8CE
    );
    assert_eq!(
        bits512_to_u64(&engine.processor.cores[0].zmm_registers[2].bits),
        0x4581_472E
    );
    assert_eq!(
        bits512_to_u64(&engine.processor.cores[0].zmm_registers[3].bits),
        0x5881_C4BB
    );
    let read_l1 = |eng: &ClockCycleEngine, idx: usize| -> u64 {
        use thermo_sim::types::units::{Hertz, Seconds};
        let (bits, _) = eng.processor.cores[0]
            .memory
            .l1
            .read_line(idx, Seconds(1.0e-8), Hertz(4.2e9))
            .unwrap();
        bits512_to_u64(&bits)
    };
    assert_eq!(read_l1(&engine, 4), 0xEA2A_92F4);
    assert_eq!(read_l1(&engine, 5), 0xCB1C_F8CE);
    assert_eq!(read_l1(&engine, 6), 0x4581_472E);
    assert_eq!(read_l1(&engine, 7), 0x5881_C4BB);
}

#[test]
fn test_sha256_fips180_4_round0_exact_vector() {
    use thermo_sim::engine::clock_stepper::ClockCycleEngine;
    use thermo_sim::engine::thermo_asm::{bits512_to_u64, parse_thermo_assembly};

    // Independent Rust golden FIPS 180-4 SHA-256 Round 0 computation for block "abc"
    let a: u32 = 0x6A09_E667;
    let b: u32 = 0xBB67_AE85;
    let c: u32 = 0x3C6E_F372;
    let d: u32 = 0xA54F_F53A;
    let e: u32 = 0x510E_527F;
    let f: u32 = 0x9B05_688C;
    let g: u32 = 0x1F83_D9AB;
    let h: u32 = 0x5BE0_CD19;
    let k0: u32 = 0x428A_2F98;
    let w0: u32 = 0x6162_6380;

    let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
    let ch = (e & f) ^ ((!e) & g);
    let temp1 = h
        .wrapping_add(s1)
        .wrapping_add(ch)
        .wrapping_add(k0)
        .wrapping_add(w0);
    let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
    let maj = (a & b) ^ (a & c) ^ (b & c);
    let temp2 = s0.wrapping_add(maj);
    let a_next = temp1.wrapping_add(temp2);
    let e_next = d.wrapping_add(temp1);

    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/sha256_compression_round.thermo"),
    )
    .expect("read sha256_compression_round.thermo");
    let asm = parse_thermo_assembly(&src).expect("parse sha256_compression_round.thermo");

    let mut engine = ClockCycleEngine::new();
    asm.apply_seeds_to_engine(&mut engine).unwrap();
    let report = engine.run_program(&asm.program).unwrap();

    assert_eq!(report.executed_instructions_count, 36);
    let read_l1 = |eng: &ClockCycleEngine, idx: usize| -> u64 {
        use thermo_sim::types::units::{Hertz, Seconds};
        let (bits, _) = eng.processor.cores[0]
            .memory
            .l1
            .read_line(idx, Seconds(1.0e-8), Hertz(4.2e9))
            .unwrap();
        bits512_to_u64(&bits)
    };
    assert_eq!(read_l1(&engine, 10), s1 as u64);
    assert_eq!(read_l1(&engine, 11), ch as u64);
    assert_eq!(read_l1(&engine, 12), temp1 as u64);
    assert_eq!(read_l1(&engine, 13), temp2 as u64);
    assert_eq!(read_l1(&engine, 14), a_next as u64);
    assert_eq!(read_l1(&engine, 15), e_next as u64);
    assert_eq!(
        bits512_to_u64(&engine.processor.cores[0].zmm_registers[0].bits),
        a_next as u64
    );
    assert_eq!(
        bits512_to_u64(&engine.processor.cores[0].zmm_registers[1].bits),
        e_next as u64
    );
}

#[test]
fn test_2d_ccd_thermal_mesh_lateral_diffusion_and_vcache_coupling() {
    use thermo_sim::physics::cooling::CoolingSystemModel;
    use thermo_sim::types::units::{Kelvin, Seconds, Watts};

    let mut cooling = CoolingSystemModel::new_aio_360();
    let ambient = Kelvin(300.15);
    // Localized heavy load on Core 0 only, idle leakage elsewhere
    let powers = [
        Watts(60.0),
        Watts(1.0),
        Watts(1.0),
        Watts(1.0),
        Watts(1.0),
        Watts(1.0),
        Watts(1.0),
        Watts(1.0),
    ];

    // Step 100 ms total in 1 ms increments to verify lateral & vertical diffusion physics
    for _ in 0..100 {
        let _ = cooling.step_2d_ccd_thermal_mesh(&powers, Watts(2.0), ambient, Seconds(1.0e-3));
    }

    let c0 = cooling.die_heatmap.core_temperatures[0].0;
    let c1 = cooling.die_heatmap.core_temperatures[1].0; // direct right neighbor of Core 0
    let c4 = cooling.die_heatmap.core_temperatures[4].0; // direct bottom neighbor of Core 0
    let c7 = cooling.die_heatmap.core_temperatures[7].0; // far opposite corner (row 1, col 3)
    let vcache = cooling.die_heatmap.vcache_temperature.0;

    // Core 0 must be hottest, direct neighbors warmer than far corner, and 3D V-Cache warmed vertically
    assert!(c0 > ambient.0 + 1.0, "Core 0 should heat up: {}", c0);
    assert!(c0 > c1 && c0 > c4, "Core 0 must be hottest");
    assert!(
        c1 > c7 && c4 > c7,
        "Direct neighbors (c1={}, c4={}) must be hotter than far corner (c7={}) via 2D lateral diffusion",
        c1,
        c4,
        c7
    );
    assert!(
        vcache > ambient.0,
        "3D V-Cache layer must warm via vertical conduction: {}",
        vcache
    );
}

#[test]
fn test_closed_loop_dvfs_throttling_under_thermal_stress() {
    use thermo_sim::engine::clock_stepper::ClockCycleEngine;
    use thermo_sim::engine::thermo_asm::parse_thermo_assembly;

    let src = r#"
        .name "DVFS Thermal Stress Loop"
        .reg r0 0x0000_0000_0000_0080
        .reg r1 0x5555_5555_AAAA_AAAA
    loop:
        VEC_XOR r2, r1, r0
        VEC_SRL r0, r0, 1
        JNZ     r0, loop
        HALT
    "#;
    let asm = parse_thermo_assembly(src).unwrap();

    // Start near the 358.15 K DVFS threshold with sustained thermal stress so DVFS engages cleanly
    let mut engine = ClockCycleEngine::new();
    engine.ambient_temp_k = 358.0;
    engine.thermal_stress_watts = 110.0;
    for core_t in &mut engine.cooling.die_heatmap.core_temperatures {
        core_t.0 = 358.5;
    }
    engine.cooling.die_heatmap.vcache_temperature.0 = 358.0;
    engine.cooling.coolant_temp.0 = 355.0;

    asm.apply_seeds_to_engine(&mut engine).unwrap();
    let report = engine.run_program(&asm.program).unwrap();

    assert!(
        report.dvfs_throttle_events > 0,
        "Expected DVFS throttle events above 358.15 K"
    );
    assert!(
        report.min_freq_ghz < 4.2,
        "Expected frequency to throttle below 4.2 GHz, got {}",
        report.min_freq_ghz
    );
    assert!(report.min_freq_ghz >= 1.8 - 1e-6);
    assert!(report.peak_vcache_temp_k > 350.0);
    assert!(
        report
            .cycle_trace
            .iter()
            .any(|row| row.dvfs_throttled && row.active_freq_ghz < 4.2)
    );
}

#[test]
fn test_calibration_profile_save_load_roundtrip_in_temp_dir() {
    use thermo_sim::engine::host_telemetry::{CalibrationProfile, run_calibration_suite};

    let report = run_calibration_suite(16).unwrap();
    let profile = CalibrationProfile::from_report(&report);

    let tmp_path = std::env::temp_dir().join(format!(
        "thermo_sim_cal_profile_{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&tmp_path);

    profile.save_to_file(&tmp_path).unwrap();
    let loaded = CalibrationProfile::load_from_file(&tmp_path).unwrap();
    let _ = std::fs::remove_file(&tmp_path);

    assert_eq!(loaded.host_arch, profile.host_arch);
    assert_eq!(loaded.host_os, profile.host_os);
    assert!((loaded.ols_slope_alpha - profile.ols_slope_alpha).abs() < 1e-6);
    assert!((loaded.ols_intercept_beta_ns - profile.ols_intercept_beta_ns).abs() < 1e-6);
    assert!((loaded.r_squared - profile.r_squared).abs() < 1e-6);

    let pred = loaded.predict_host_ns(10.0);
    assert!(pred.is_finite() && pred >= 0.0);
}

#[test]
fn test_sha256_full_64_rounds_abc_exact_fips180_4_digest() {
    use thermo_sim::engine::clock_stepper::ClockCycleEngine;
    use thermo_sim::engine::thermo_asm::{bits512_to_u64, parse_thermo_assembly};
    use thermo_sim::types::units::{Hertz, Seconds};

    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/sha256_full_abc.thermo"),
    )
    .expect("read sha256_full_abc.thermo");
    let asm = parse_thermo_assembly(&src).expect("parse sha256_full_abc.thermo");
    assert!(
        asm.program.instructions.len() <= 256,
        "SHA-256 program ({} instrs) must fit in 256-entry ThermoCore IMEM",
        asm.program.instructions.len()
    );

    let mut engine = ClockCycleEngine::new();
    asm.apply_seeds_to_engine(&mut engine).unwrap();
    let report = engine.run_program(&asm.program).unwrap();
    assert!(report.executed_instructions_count > 4000);

    // Exact FIPS 180-4 SHA-256("abc") =
    // ba7816bf 8f01cfea 414140de 5dae2223 b00361a3 96177a9c b410ff61 f20015ad
    let expected: [u64; 8] = [
        0xBA78_16BF,
        0x8F01_CFEA,
        0x4141_40DE,
        0x5DAE_2223,
        0xB003_61A3,
        0x9617_7A9C,
        0xB410_FF61,
        0xF200_15AD,
    ];
    for (i, &exp) in expected.iter().enumerate() {
        let (bits, _) = engine.processor.cores[0]
            .memory
            .l1
            .read_line(80 + i, Seconds(1.0e-8), Hertz(4.2e9))
            .unwrap();
        let actual = bits512_to_u64(&bits);
        assert_eq!(
            actual, exp,
            "SHA-256('abc') word H[{}] mismatch: got 0x{:08X}, expected 0x{:08X}",
            i, actual, exp
        );
    }
}

#[test]
fn test_chacha20_full_20_rounds_rfc8439_exact_block() {
    use thermo_sim::engine::clock_stepper::ClockCycleEngine;
    use thermo_sim::engine::thermo_asm::{bits512_to_u64, parse_thermo_assembly};
    use thermo_sim::types::units::{Hertz, Seconds};

    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/chacha20_full_block.thermo"),
    )
    .expect("read chacha20_full_block.thermo");
    let asm = parse_thermo_assembly(&src).expect("parse chacha20_full_block.thermo");
    assert!(
        asm.program.instructions.len() <= 256,
        "ChaCha20 program ({} instrs) must fit in 256-entry ThermoCore IMEM",
        asm.program.instructions.len()
    );

    let mut engine = ClockCycleEngine::new();
    asm.apply_seeds_to_engine(&mut engine).unwrap();
    let report = engine.run_program(&asm.program).unwrap();
    assert!(report.executed_instructions_count > 1600);

    // Exact RFC 8439 Section 2.3.2 ChaCha20 block output (16 little-endian 32-bit words)
    let expected: [u64; 16] = [
        0xE4E7_F110,
        0x1559_3BD1,
        0x1FDD_0F50,
        0xC471_20A3,
        0xC7F4_D1C7,
        0x0368_C033,
        0x9AAA_2204,
        0x4E6C_D4C3,
        0x4664_82D2,
        0x09AA_9F07,
        0x05D7_C214,
        0xA202_8BD9,
        0xD19C_12B5,
        0xB94E_16DE,
        0xE883_D0CB,
        0x4E3C_50A2,
    ];
    for (i, &exp) in expected.iter().enumerate() {
        let (bits, _) = engine.processor.cores[0]
            .memory
            .l1
            .read_line(16 + i, Seconds(1.0e-8), Hertz(4.2e9))
            .unwrap();
        let actual = bits512_to_u64(&bits);
        assert_eq!(
            actual, exp,
            "RFC 8439 ChaCha20 block word[{}] mismatch: got 0x{:08X}, expected 0x{:08X}",
            i, actual, exp
        );
    }
}

#[test]
fn test_multicore_concurrent_sha256_and_chacha20_bit_exact() {
    use thermo_sim::engine::multi_core_scheduler::{
        ClusterConfig, ClusterTaskSpec, MigrationPolicy, MultiCoreScheduler,
    };
    use thermo_sim::engine::thermo_asm::parse_thermo_assembly;

    let sha_src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/sha256_full_abc.thermo"),
    )
    .expect("read sha256_full_abc.thermo");
    let chacha_src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/chacha20_full_block.thermo"),
    )
    .expect("read chacha20_full_block.thermo");

    let specs = vec![
        ClusterTaskSpec {
            name: "SHA-256".to_string(),
            program: parse_thermo_assembly(&sha_src).unwrap(),
            initial_core: Some(0),
        },
        ClusterTaskSpec {
            name: "ChaCha20".to_string(),
            program: parse_thermo_assembly(&chacha_src).unwrap(),
            initial_core: Some(3),
        },
    ];

    let cfg = ClusterConfig {
        policy: MigrationPolicy::StaticPinned,
        ..ClusterConfig::default()
    };
    let mut sched = MultiCoreScheduler::new(cfg);
    let report = sched.run_cluster(&specs).unwrap();

    assert_eq!(report.tasks.len(), 2);
    assert_eq!(report.tasks[0].initial_core, 0);
    assert_eq!(report.tasks[1].initial_core, 3);

    let expected_sha: [u64; 8] = [
        0xBA78_16BF,
        0x8F01_CFEA,
        0x4141_40DE,
        0x5DAE_2223,
        0xB003_61A3,
        0x9617_7A9C,
        0xB410_FF61,
        0xF200_15AD,
    ];
    for (i, &exp) in expected_sha.iter().enumerate() {
        assert_eq!(
            report.tasks[0].final_l1_lines_u64.get(&(80 + i)).copied(),
            Some(exp),
            "Concurrent SHA-256 word H[{}] mismatch",
            i
        );
    }

    let expected_chacha: [u64; 16] = [
        0xE4E7_F110,
        0x1559_3BD1,
        0x1FDD_0F50,
        0xC471_20A3,
        0xC7F4_D1C7,
        0x0368_C033,
        0x9AAA_2204,
        0x4E6C_D4C3,
        0x4664_82D2,
        0x09AA_9F07,
        0x05D7_C214,
        0xA202_8BD9,
        0xD19C_12B5,
        0xB94E_16DE,
        0xE883_D0CB,
        0x4E3C_50A2,
    ];
    for (i, &exp) in expected_chacha.iter().enumerate() {
        assert_eq!(
            report.tasks[1].final_l1_lines_u64.get(&(16 + i)).copied(),
            Some(exp),
            "Concurrent ChaCha20 word[{}] mismatch",
            i
        );
    }
}

#[test]
fn test_multicore_thermal_aware_migration_reduces_hotspot_and_preserves_state() {
    use thermo_sim::engine::multi_core_scheduler::{
        ClusterConfig, ClusterTaskSpec, MigrationPolicy, MultiCoreScheduler,
    };
    use thermo_sim::engine::thermo_asm::parse_thermo_assembly;
    use thermo_sim::trace_export::export_cluster_trace_csv;

    let sha_src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/sha256_full_abc.thermo"),
    )
    .unwrap();
    let chacha_src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/chacha20_full_block.thermo"),
    )
    .unwrap();

    let specs = vec![
        ClusterTaskSpec {
            name: "SHA-256".to_string(),
            program: parse_thermo_assembly(&sha_src).unwrap(),
            initial_core: Some(0),
        },
        ClusterTaskSpec {
            name: "ChaCha20".to_string(),
            program: parse_thermo_assembly(&chacha_src).unwrap(),
            initial_core: Some(1),
        },
    ];

    let cfg = ClusterConfig {
        policy: MigrationPolicy::default_thermal_aware(),
        thermal_stress_watts_per_active_core: 150.0,
        ..ClusterConfig::default()
    };

    let cmp = MultiCoreScheduler::compare_static_vs_thermal_aware(&specs, cfg).unwrap();

    assert!(
        cmp.bit_exact_architectural_parity,
        "Thermal migration must preserve 100% bit-exact SHA-256 & ChaCha20 register/L1 state!"
    );
    assert!(
        cmp.thermal_aware.total_migrations > 0,
        "Expected thermal-aware migration under 150 W active core stress"
    );
    assert!(cmp.thermal_aware.mesi_invalidations_broadcast > 0);
    assert!(
        cmp.peak_temp_reduction_k > 1.0,
        "Expected peak hotspot reduction > 1.0 K (static={:.2} K, thermal_aware={:.2} K, delta={:.2} K)",
        cmp.static_pinned.peak_temperature_k,
        cmp.thermal_aware.peak_temperature_k,
        cmp.peak_temp_reduction_k
    );
    assert!(
        cmp.dvfs_throttle_reduction > 0,
        "Expected thermal migration to cut DVFS throttle events (static={}, thermal_aware={})",
        cmp.static_pinned.total_dvfs_throttle_events,
        cmp.thermal_aware.total_dvfs_throttle_events
    );

    let csv = export_cluster_trace_csv(&cmp.thermal_aware);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), cmp.thermal_aware.cycle_trace.len() + 1);
    assert!(lines[0].contains("core0_task"));
    assert!(lines[0].ends_with(",migrations"));
}

#[test]
fn test_multicore_all_8_cores_busy_falls_back_to_dvfs() {
    use thermo_sim::engine::multi_core_scheduler::{
        ClusterConfig, ClusterTaskSpec, MigrationPolicy, MultiCoreScheduler,
    };
    use thermo_sim::engine::thermo_asm::parse_thermo_assembly;

    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/chacha20_quarter_round.thermo"),
    )
    .unwrap();
    let asm = parse_thermo_assembly(&src).unwrap();

    let specs: Vec<ClusterTaskSpec> = (0..8)
        .map(|i| ClusterTaskSpec {
            name: format!("Worker_{}", i),
            program: asm.clone(),
            initial_core: Some(i),
        })
        .collect();

    let cfg = ClusterConfig {
        policy: MigrationPolicy::default_thermal_aware(),
        thermal_stress_watts_per_active_core: 150.0,
        ..ClusterConfig::default()
    };
    let mut sched = MultiCoreScheduler::new(cfg);
    let report = sched.run_cluster(&specs).unwrap();

    assert_eq!(
        report.total_migrations, 0,
        "When all 8 cores are busy, no idle migration target exists"
    );
    assert!(
        report.total_dvfs_throttle_events > 0,
        "Expected closed-loop per-core DVFS fallback when all 8 cores saturate thermally"
    );
    assert!(report.min_freq_ghz < 4.2);
}
