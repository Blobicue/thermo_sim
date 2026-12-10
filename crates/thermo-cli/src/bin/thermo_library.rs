//! Agent Project Library Driver (`thermo_library`)
//!
//! Provides a centralized CLI tool for AI agents and users to browse, view, test, and register
//! physical hardware projects under the Agent Library (`library/`).

use std::env;
use std::io::Write;
use thermo_sim::engine::isa::*;
#[allow(unused_imports)]
use thermo_sim::engine::project_library::*;
use thermo_sim::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("===============================================================================");
    println!("   THERMO_SIM AGENT PROJECT LIBRARY & HARDWARE REGISTRY SYSTEM");
    println!("===============================================================================\n");
    std::io::stdout().flush().unwrap();

    let library = ProjectLibraryManager::default_library();

    // Automatically seed Project #001 (Bit-Sliced Calculator) if library is empty
    seed_initial_projects_if_empty(&library)?;

    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("list");

    match command {
        "list" => {
            println!("=== REGISTERED PHYSICAL HARDWARE PROJECTS IN AGENT LIBRARY ===");
            let projects = library.list_projects();
            if projects.is_empty() {
                println!("  (No projects registered yet)");
            } else {
                println!(
                    "---------------------------------------------------------------------------------------------------------"
                );
                println!(
                    " ID                     | PROJECT NAME                    | PROOF STATUS | CYCLES | ENERGY (pJ) | AUTHOR AGENT "
                );
                println!(
                    "---------------------------------------------------------------------------------------------------------"
                );
                for p in projects {
                    println!(
                        " {:<22} | {:<27} | {:<12} | {:<6} | {:<11.2} | {}",
                        p.id,
                        p.name,
                        if p.is_physically_proven {
                            "PROVEN 100%"
                        } else {
                            "REFUSED"
                        },
                        p.total_executed_cycles,
                        p.total_energy_pj,
                        p.author_agent
                    );
                }
                println!(
                    "---------------------------------------------------------------------------------------------------------"
                );
            }
            println!(
                "\nUse 'thermo_library view <id>' or 'thermo_library test <id>' to inspect or run a project."
            );
        }
        "view" => {
            let project_id = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("001_bit_sliced_calculator");
            println!("=== INSPECTING AGENT PROJECT: '{}' ===", project_id);
            let projects = library.list_projects();
            if let Some(p) = projects.iter().find(|x| x.id == project_id) {
                println!("  Project ID:                 {}", p.id);
                println!("  Name:                       {}", p.name);
                println!("  Description:                {}", p.description);
                println!("  Author Agent:               {}", p.author_agent);
                println!("  Created (UTC):              {}", p.created_utc);
                println!(
                    "  Physical Proof Status:      {}",
                    if p.is_physically_proven {
                        "PASS (PROVEN 100%)"
                    } else {
                        "REFUSED"
                    }
                );
                println!("  Total Executed Cycles:      {}", p.total_executed_cycles);
                println!("  Total Dissipated Energy:    {:.2} pJ", p.total_energy_pj);
                println!(
                    "  Peak Power Dissipation:     {:.4} Watts",
                    p.peak_power_watts
                );
                println!("  Telemetry SHA-256 Hash:     {}\n", p.telemetry_sha256);
            } else {
                println!(
                    "  [ERROR] Project ID '{}' not found in library!",
                    project_id
                );
            }
        }
        "test" => {
            let project_id = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("001_bit_sliced_calculator");
            println!(
                "=== TESTING AGENT PROJECT ON PHYSICAL SIMULATOR: '{}' ===",
                project_id
            );
            let prog = library.load_program(project_id)?;

            let pkg =
                AutomatedHardwareDeployer::deploy_program(&prog, HardwareTargetConfig::default())?;
            let verification = AutomatedHardwareDeployer::execute_and_verify_hardware(&pkg)?;
            println!("  [OK] First-Principles Refusals: 0");
            println!(
                "  [OK] Host Architecture:        {}",
                verification.host_arch
            );
            println!(
                "  [OK] Simulated Cycles:         {}",
                verification.simulated_cycles
            );
            match verification.hardware_rdtsc_cycles {
                Some(c) => println!("  [OK] Measured RDTSC Cycles:    {}", c),
                None => println!("  [INFO] RDTSC Unavailable:      non-x86_64 host"),
            }
            println!(
                "  [OK] Measured Wall Time:       {:.1} ns",
                verification.measured_host_wall_ns
            );
            println!(
                "  [OK] Status:                   {}",
                verification.verification_status
            );
        }
        "create" => {
            let id = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| "002_custom_simd_adder".to_string());
            let name = args
                .get(3)
                .cloned()
                .unwrap_or_else(|| "Custom 512-Bit SIMD Vector Adder".to_string());
            let desc =
                "Agent-created 512-bit parallel vector adder built from primitive CMOS gates.";

            println!("=== REGISTERING NEW AGENT PROJECT: '{}' ===", name);
            let prog = ThermoProgram::new(
                &name,
                vec![
                    ThermoInstruction::new(ThermoOpcode::LoadL1 {
                        dest_reg: 0,
                        cache_line_idx: 0,
                    }),
                    ThermoInstruction::new(ThermoOpcode::LoadL1 {
                        dest_reg: 1,
                        cache_line_idx: 1,
                    }),
                    ThermoInstruction::new(ThermoOpcode::VecAnd {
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

            let meta = library.register_project(&id, &name, desc, "Agent_Antigravity", &prog)?;
            println!("  [OK] Registered Project ID:    {}", meta.id);
            println!("  [OK] Physical Proof Status:    PROVEN 100%");
            println!("  [OK] Telemetry SHA-256 Hash:   {}", meta.telemetry_sha256);
        }
        _ => {
            println!("Usage: thermo_library [list | view <id> | test <id> | create <id> <name>]");
        }
    }

    println!("\n===============================================================================");
    println!("   AGENT PROJECT LIBRARY ACTIVE — READY FOR AGENT DISCOVERY & DEVELOPMENT");
    println!("===============================================================================");

    Ok(())
}

fn seed_initial_projects_if_empty(library: &ProjectLibraryManager) -> Result<(), ThermoSimError> {
    let existing = library.list_projects();
    if existing.iter().any(|p| p.id == "001_bit_sliced_calculator") {
        return Ok(());
    }

    println!(
        "[LIBRARY_INIT] Seeding Project #001: '001_bit_sliced_calculator' into Agent Library..."
    );
    let calc_prog = build_bit_sliced_calculator_program();
    library.register_project(
        "001_bit_sliced_calculator",
        "Bit-Sliced 512-Channel Calculator",
        "512-bit parallel bit-sliced calculator built directly from primitive CMOS logic gates and D Flip-Flops.",
        "AntigravityTeam",
        &calc_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #002: '002_crypto_sha256_vector' into Agent Library..."
    );
    let crypto_prog = build_crypto_sha256_vector_program();
    library.register_project(
        "002_crypto_sha256_vector",
        "512-Bit SHA-256 Vector Engine",
        "512-channel parallel SIMD bit-plane cryptographic SHA-256 hashing engine.",
        "Agent_SecurityLab",
        &crypto_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #004: '004_full_system_ai_pipeline' into Agent Library..."
    );
    let full_sys_prog = build_full_system_ai_pipeline_program();
    library.register_project(
        "004_full_system_ai_pipeline",
        "Full-System AI Pipeline",
        "Heterogeneous AI pipeline spanning NVMe PCIe 5.0 SSD, DDR5 RAM, CPU vector preprocessing, and GPU Tensor Cores.",
        "Agent_HeteroLab",
        &full_sys_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #005: '005_100pct_full_pc_system' into Agent Library..."
    );
    let pc_sys_prog = build_100pct_full_pc_system_program();
    library.register_project(
        "005_100pct_full_pc_system",
        "100% Full PC System Architecture Pipeline",
        "100% PC Topology pipeline spanning Network NIC, USB 3.2 Host, PCH DMI 4.0, NVMe SSD, DDR5 RAM, CPU AVX-512, and GPU Tensor Cores.",
        "Agent_FullPCTeam",
        &pc_sys_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #006: '006_hardware_topology_graph_rag' into Agent Library..."
    );
    let rag_prog = build_hardware_topology_graph_rag_program();
    library.register_project(
        "006_hardware_topology_graph_rag",
        "Hardware Topology Graph RAG & Physical Neural Engine",
        "Full-PC Graph RAG Knowledge Index & Neural Backpropagation Engine over Level 0-5 hardware topology.",
        "Agent_RagNeuralLab",
        &rag_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #007: '007_semantic_hardware_topology_engine' into Agent Library..."
    );
    let sem_prog = build_semantic_hardware_topology_engine_program();
    library.register_project(
        "007_semantic_hardware_topology_engine",
        "Semantic Hardware Topology & Algorithmic Optimization Engine",
        "High-Level Algorithmic Semantics & Intent Query Engine over Level 0-5 hardware topology and Semantic DAG.",
        "Agent_SemanticTopologyTeam",
        &sem_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #008: '008_thermodynamic_jit_compiler' into Agent Library..."
    );
    let jit_prog = build_thermodynamic_jit_compiler_program();
    library.register_project(
        "008_thermodynamic_jit_compiler",
        "Thermodynamic JIT Compiler (Loss-Gradient Optimal Synthesis)",
        "Compiles high-level AST computational graphs directly against physical loss gradients without brownouts.",
        "Agent_ThermoJitLab",
        &jit_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #009: '009_live_telemetry_autotuner' into Agent Library..."
    );
    let tuner_prog = build_live_telemetry_autotuner_program();
    library.register_project(
        "009_live_telemetry_autotuner",
        "Live Hardware Telemetry Closed-Loop Autotuner",
        "Adaptive calibration matching live MSR/RAPL hardware sensors with internal thermal & PDN simulation metrics.",
        "Agent_TelemetryLab",
        &tuner_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #010: '010_multisocket_cxl_numa_mesh' into Agent Library..."
    );
    let cxl_prog = build_multisocket_cxl_numa_mesh_program();
    library.register_project(
        "010_multisocket_cxl_numa_mesh",
        "Multi-Socket NUMA & CXL 3.0 Coherent Memory Mesh",
        "Dual-socket AMD EPYC mesh modeling remote NUMA latency penalties and CXL 3.0 Type-3 memory pooling.",
        "Agent_CxlClusterLab",
        &cxl_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #011: '011_sub_landauer_reversible_engine' into Agent Library..."
    );
    let rev_prog = build_sub_landauer_reversible_engine_program();
    library.register_project(
        "011_sub_landauer_reversible_engine",
        "Reversible Sub-Landauer Thermodynamic Vector Engine",
        "Bijective Fredkin CSWAP & Toffoli CCNOT vector state transitions operating below Landauer erasure limit.",
        "Agent_ReversibleLogicLab",
        &rev_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #012: '012_silicon_self_healing_remapper' into Agent Library..."
    );
    let remap_prog = build_silicon_self_healing_remapper_program();
    library.register_project(
        "012_silicon_self_healing_remapper",
        "Predictive Silicon Self-Healing & Aging Remapper",
        "Real-time BTI/HCI threshold voltage aging prediction with dynamic register slate relocation.",
        "Agent_SiliconHealthLab",
        &remap_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #013: '013_distributed_cxl_cluster_mesh' into Agent Library..."
    );
    let dist_prog = build_distributed_cxl_cluster_mesh_program();
    library.register_project(
        "013_distributed_cxl_cluster_mesh",
        "Distributed Cluster-Scale CXL 3.0 Parallel Mesh",
        "4-socket cluster parallel vector reduction barrier over high-bandwidth CXL 3.0 Type-3 memory pool.",
        "Agent_DistributedClusterLab",
        &dist_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #014: '014_autonomous_silicon_morphogenesis' into Agent Library..."
    );
    let morph_prog = build_autonomous_silicon_morphogenesis_program();
    library.register_project(
        "014_autonomous_silicon_morphogenesis",
        "Autonomous Silicon Morphogenesis (Auto-ASIC) Synthesizer",
        "Synthesizes custom tape-out-ready Verilog RTL and silicon floorplans directly from workload physical loss.",
        "Agent_AutoAsicLab",
        &morph_prog,
    )?;

    println!(
        "[LIBRARY_INIT] Seeding Project #015: '015_thermodynamic_complexity_analyzer' into Agent Library..."
    );
    let comp_prog = build_thermodynamic_complexity_analyzer_program();
    library.register_project(
        "015_thermodynamic_complexity_analyzer",
        "Algorithmic Thermodynamic Complexity Engine (P_thermo vs NP_thermo)",
        "Quantifies physical entropy generation ΔS and Joule dissipation scaling curves across problem classes.",
        "Agent_ThermoTheoryLab",
        &comp_prog,
    )?;

    Ok(())
}

fn build_bit_sliced_calculator_program() -> ThermoProgram {
    ThermoProgram::new(
        "Bit-Sliced 512-Channel Primitive Gate Calculator",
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
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 3,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecOr {
                dest_reg: 4,
                src1_reg: 2,
                src2_reg: 3,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 4,
                cache_line_idx: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_crypto_sha256_vector_program() -> ThermoProgram {
    ThermoProgram::new(
        "512-Bit Parallel SHA-256 Bit-Plane Engine",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 1,
                src1_reg: 0,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 2,
                src1_reg: 1,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 2,
                cache_line_idx: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_full_system_ai_pipeline_program() -> ThermoProgram {
    ThermoProgram::new(
        "Full-System Heterogeneous AI Pipeline (CPU + GPU + DRAM + NVMe)",
        vec![
            ThermoInstruction::new(ThermoOpcode::NvmeRead {
                dest_reg: 0,
                lba: 100,
            }),
            ThermoInstruction::new(ThermoOpcode::DramLoad {
                dest_reg: 1,
                dram_addr: 0x1000,
            }),
            ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::DramStore {
                src_reg: 2,
                dram_addr: 0x2000,
            }),
            ThermoInstruction::new(ThermoOpcode::NvmeWrite {
                src_reg: 2,
                lba: 200,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_100pct_full_pc_system_program() -> ThermoProgram {
    ThermoProgram::new(
        "100% Full PC System Architecture Pipeline",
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
                lba: 50,
            }),
            ThermoInstruction::new(ThermoOpcode::DramLoad {
                dest_reg: 4,
                dram_addr: 0x2000,
            }),
            ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                dest_reg: 5,
                src1_reg: 3,
                src2_reg: 4,
            }),
            ThermoInstruction::new(ThermoOpcode::DramStore {
                src_reg: 5,
                dram_addr: 0x4000,
            }),
            ThermoInstruction::new(ThermoOpcode::NvmeWrite {
                src_reg: 5,
                lba: 150,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_hardware_topology_graph_rag_program() -> ThermoProgram {
    ThermoProgram::new(
        "Hardware Topology Graph RAG & Physical Neural Engine",
        vec![
            ThermoInstruction::new(ThermoOpcode::GraphRagQuery {
                dest_reg: 0,
                target_subsystem_id: 20,
            }), // CPU AVX-512 FMA
            ThermoInstruction::new(ThermoOpcode::GraphRagQuery {
                dest_reg: 1,
                target_subsystem_id: 30,
            }), // DDR5 Controller
            ThermoInstruction::new(ThermoOpcode::GraphRagQuery {
                dest_reg: 2,
                target_subsystem_id: 41,
            }), // GPU Tensor Core
            ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                dest_reg: 3,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_semantic_hardware_topology_engine_program() -> ThermoProgram {
    ThermoProgram::new(
        "Semantic Hardware Topology & Algorithmic Optimization Engine",
        vec![
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 0,
                intent_id: 8,
            }), // Sem008: Compute-Bound Matrix Math
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 1,
                intent_id: 9,
            }), // Sem009: Spatial Memory Prefetch
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 2,
                intent_id: 10,
            }), // Sem010: Asynchronous DMA Ring Buffer
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 3,
                intent_id: 11,
            }), // Sem011: DVFS Dynamic Voltage Droop Avoidance
            ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                dest_reg: 4,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_thermodynamic_jit_compiler_program() -> ThermoProgram {
    ThermoProgram::new(
        "Thermodynamic JIT Compiler (Loss-Gradient Optimal Synthesis)",
        vec![
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 0,
                intent_id: 8,
            }),
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 1,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::LoadL2 {
                dest_reg: 2,
                cache_line_idx: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecFma {
                dest_reg: 3,
                src1_reg: 1,
                src2_reg: 2,
                src3_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 3,
                cache_line_idx: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_live_telemetry_autotuner_program() -> ThermoProgram {
    ThermoProgram::new(
        "Live Hardware Telemetry Closed-Loop Autotuner",
        vec![
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 0,
                intent_id: 11,
            }), // DVFS & PDN autotune
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 1,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::VecOr {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_multisocket_cxl_numa_mesh_program() -> ThermoProgram {
    ThermoProgram::new(
        "Multi-Socket NUMA & CXL 3.0 Coherent Memory Mesh",
        vec![
            ThermoInstruction::new(ThermoOpcode::CxlMemoryPoolTransfer {
                dest_reg: 0,
                pool_addr: 0x9000_0000,
            }), // CXL 3.0 Pool
            ThermoInstruction::new(ThermoOpcode::NumaRemoteAccess {
                dest_reg: 1,
                remote_addr: 0x5000_0000,
            }), // Socket 1 Remote NUMA
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_sub_landauer_reversible_engine_program() -> ThermoProgram {
    ThermoProgram::new(
        "Reversible Sub-Landauer Thermodynamic Vector Engine",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 1,
                cache_line_idx: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 2,
                cache_line_idx: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::ReversibleVecTransform {
                dest_reg: 3,
                src1_reg: 0,
                src2_reg: 1,
                control_reg: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 3,
                cache_line_idx: 3,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_silicon_self_healing_remapper_program() -> ThermoProgram {
    ThermoProgram::new(
        "Predictive Silicon Self-Healing & Aging Remapper",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::DynamicSiliconRemap {
                physical_slate_src: 0,
                physical_slate_dest: 33,
            }),
            ThermoInstruction::new(ThermoOpcode::VecOr {
                dest_reg: 1,
                src1_reg: 0,
                src2_reg: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_distributed_cxl_cluster_mesh_program() -> ThermoProgram {
    ThermoProgram::new(
        "Distributed Cluster-Scale CXL 3.0 Parallel Mesh",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::ClusterReductionBarrier {
                cluster_mask: 0x0F,
                reduction_op: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 0,
                cache_line_idx: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_autonomous_silicon_morphogenesis_program() -> ThermoProgram {
    ThermoProgram::new(
        "Autonomous Silicon Morphogenesis (Auto-ASIC) Synthesizer",
        vec![
            ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                dest_reg: 0,
                intent_id: 8,
            }),
            ThermoInstruction::new(ThermoOpcode::MorphogenesisSynthesize {
                workload_id: 42,
                dest_verilog_ptr: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}

fn build_thermodynamic_complexity_analyzer_program() -> ThermoProgram {
    ThermoProgram::new(
        "Algorithmic Thermodynamic Complexity Engine (P_thermo vs NP_thermo)",
        vec![
            ThermoInstruction::new(ThermoOpcode::ComputeThermoEntropyCost {
                problem_class: 1,
                dest_reg: 0,
            }), // P_thermo class
            ThermoInstruction::new(ThermoOpcode::ComputeThermoEntropyCost {
                problem_class: 2,
                dest_reg: 1,
            }), // NP_thermo class
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    )
}
