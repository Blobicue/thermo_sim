//! Cycle-Discrete CPU Clock Stepper & Program Execution Engine
//!
//! Forces all processor, memory, and physical transistor operations to be evaluated
//! relative to a single indivisible CPU clock cycle (tau_cycle = 1 / f_clock).

use crate::engine::isa::*;
use crate::engine::multi_core::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

#[derive(Debug, Clone)]
pub struct CycleExecutionTelemetry {
    pub current_cycle: u64,
    pub elapsed_time_ps: f64,
    pub current_pc: usize,
    pub active_instruction: String,
    pub total_energy_joules: f64,
    pub current_power_watts: f64,
    pub core_temperature_k: f64,
}

#[derive(Debug, Clone)]
pub struct ExecutionReport {
    pub program_name: String,
    pub total_executed_cycles: u64,
    pub total_elapsed_time_ns: f64,
    pub total_energy_joules: f64,
    pub average_power_watts: f64,
    pub peak_temperature_k: f64,
    pub executed_instructions_count: usize,
}

#[derive(Debug, Clone)]
pub struct ClockCycleEngine {
    pub processor: MultiCoreProcessor7800X3D,
    pub dram: crate::components::dram::Ddr5MemoryController,
    pub nvme: crate::components::nvme_ssd::NvmePcie5Storage,
    pub gpu: crate::components::gpu_tensor::GpuTensorCoreAccelerator,
    pub pch: crate::components::pch_chipset::PlatformControllerHub,
    pub usb_nic: crate::components::usb_nic::UsbAndNetworkController,
    pub graph_rag: crate::engine::graph_rag::HardwareTopologyGraphRag,
    pub cxl_mesh: crate::components::cxl_mesh::CxlMeshTopology,
    pub reversible_gates: crate::components::reversible_gate::ReversibleGateEngine,
    pub aging_remapper: crate::engine::aging_remapper::SiliconAgingRemapper,
    pub distributed_cxl: crate::components::distributed_cxl::DistributedCxlFabric,
    pub morphogenesis: crate::engine::silicon_morphogenesis::SiliconMorphogenesisEngine,
    pub thermo_complexity: crate::engine::thermo_complexity::ThermodynamicComplexityAnalyzer,
    pub current_cycle: u64,
    pub current_time: Seconds,
    pub pc: usize,
    pub stall_cycles_remaining: u64,
    pub current_instruction: Option<ThermoInstruction>,
    pub pipeline_write_window: [Option<usize>; 3], // RAW hazard window: [EX, MEM, WB]
    pub branch_predictor_2bit: std::collections::HashMap<usize, u8>,
}

impl Default for ClockCycleEngine {
    fn default() -> Self {
        Self {
            processor: MultiCoreProcessor7800X3D::new(),
            dram: crate::components::dram::Ddr5MemoryController::new(),
            nvme: crate::components::nvme_ssd::NvmePcie5Storage::new(),
            gpu: crate::components::gpu_tensor::GpuTensorCoreAccelerator::new(),
            pch: crate::components::pch_chipset::PlatformControllerHub::new(),
            usb_nic: crate::components::usb_nic::UsbAndNetworkController::new(),
            graph_rag: crate::engine::graph_rag::HardwareTopologyGraphRag::new(),
            cxl_mesh: crate::components::cxl_mesh::CxlMeshTopology::new(),
            reversible_gates: crate::components::reversible_gate::ReversibleGateEngine::new(),
            aging_remapper: crate::engine::aging_remapper::SiliconAgingRemapper::new(),
            distributed_cxl: crate::components::distributed_cxl::DistributedCxlFabric::new(),
            morphogenesis: crate::engine::silicon_morphogenesis::SiliconMorphogenesisEngine::new(),
            thermo_complexity:
                crate::engine::thermo_complexity::ThermodynamicComplexityAnalyzer::new(),
            current_cycle: 0,
            current_time: Seconds(0.0),
            pc: 0,
            stall_cycles_remaining: 0,
            current_instruction: None,
            pipeline_write_window: [None, None, None],
            branch_predictor_2bit: std::collections::HashMap::new(),
        }
    }
}

impl ClockCycleEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Return single clock cycle duration tau_cycle = 1 / f_clock (Seconds)
    pub fn cycle_duration(&self) -> Seconds {
        let f_clock = self.processor.cores[0].f_clock;
        Seconds(1.0 / f_clock.0)
    }

    /// Advance simulation by EXACTLY 1 CPU Clock Cycle (atomic iteration unit)
    pub fn step_one_cycle(&mut self) -> Result<CycleExecutionTelemetry, ThermoSimError> {
        let tau_cycle = self.cycle_duration();
        self.current_cycle += 1;
        self.current_time = Seconds(self.current_time.0 + tau_cycle.0);

        // Calculate single-cycle static leakage energy across all 8 physical cores
        let mut cycle_static_power = 0.0;
        for core in &self.processor.cores {
            cycle_static_power += core.calculate_core_static_leakage_power().0;
        }

        let mut cycle_dynamic_energy = 0.0;

        // If pipeline is currently stalled (e.g. waiting for L1/L2/L3 cache miss completion)
        if self.stall_cycles_remaining > 0 {
            self.stall_cycles_remaining -= 1;
        } else if let Some(instr) = self.current_instruction.clone() {
            // Execute instruction state transition logic
            match instr.opcode {
                ThermoOpcode::VecAnd {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpand(
                        &r1,
                        &r2,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecXor {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpxor(
                        &r1,
                        &r2,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecOr {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpor(
                        &r1,
                        &r2,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecSll {
                    dest_reg,
                    src_reg,
                    shift_bits,
                } => {
                    let r = self.processor.cores[0].zmm_registers[src_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpsll(
                        &r,
                        shift_bits,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecSrl {
                    dest_reg,
                    src_reg,
                    shift_bits,
                } => {
                    let r = self.processor.cores[0].zmm_registers[src_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpsrl(
                        &r,
                        shift_bits,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecFma {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    src3_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let r3 = self.processor.cores[0].zmm_registers[src3_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpfma(
                        &r1,
                        &r2,
                        &r3,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecBlend {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    mask_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let rm = self.processor.cores[0].zmm_registers[mask_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpblend(
                        &r1,
                        &r2,
                        &rm,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::LoadL1 {
                    dest_reg,
                    cache_line_idx,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (data, _, e_dyn) = self.processor.cores[0].memory.fetch_line(
                        cache_line_idx,
                        0,
                        0,
                        false,
                        false,
                        Seconds(1.0e-8),
                        f_clock,
                    )?;
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(data, Joules(1.0e-15));
                    cycle_dynamic_energy += e_dyn.0 + 1.0e-15;
                }
                ThermoOpcode::LoadL2 {
                    dest_reg,
                    cache_line_idx,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (data, _, e_dyn) = self.processor.cores[0].memory.fetch_line(
                        cache_line_idx,
                        cache_line_idx,
                        0,
                        true,
                        false,
                        Seconds(1.0e-8),
                        f_clock,
                    )?;
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(data, Joules(1.0e-15));
                    cycle_dynamic_energy += e_dyn.0 + 1.0e-15;
                }
                ThermoOpcode::LoadL3 {
                    dest_reg,
                    cache_line_idx,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (data, _, e_dyn) = self.processor.cores[0].memory.fetch_line(
                        cache_line_idx,
                        cache_line_idx,
                        cache_line_idx,
                        true,
                        true,
                        Seconds(1.0e-8),
                        f_clock,
                    )?;
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(data, Joules(1.0e-15));
                    cycle_dynamic_energy += e_dyn.0 + 1.0e-15;
                }
                ThermoOpcode::StoreL1 {
                    src_reg,
                    cache_line_idx,
                } => {
                    let data = self.processor.cores[0].zmm_registers[src_reg].bits;
                    let _ = self.processor.cores[0].memory.l1.write_line(
                        cache_line_idx,
                        data,
                        Joules(1.0e-15),
                    );
                    self.processor.broadcast_invalidation(0, cache_line_idx);
                    cycle_dynamic_energy += 1.0e-15;
                }
                ThermoOpcode::DramLoad {
                    dest_reg,
                    dram_addr,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (cycles, e_dyn) = self.dram.access_memory(dram_addr, false, f_clock)?;
                    let dram_data = [true; 512]; // 64-byte payload
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(dram_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::DramStore { src_reg, dram_addr } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let _src_bits = self.processor.cores[0].zmm_registers[src_reg].bits;
                    let (cycles, e_dyn) = self.dram.access_memory(dram_addr, true, f_clock)?;
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::NvmeRead { dest_reg, lba } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (cycles, e_dyn) = self.nvme.read_page(lba, f_clock)?;
                    let nvme_data = [true; 512]; // 4KB page chunk payload
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(nvme_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::NvmeWrite { src_reg, lba } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let _src_bits = self.processor.cores[0].zmm_registers[src_reg].bits;
                    let (cycles, e_dyn) = self.nvme.write_page(lba, f_clock)?;
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::GpuMmaFP16 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let bits1 = self.processor.cores[0].zmm_registers[src1_reg].bits;
                    let bits2 = self.processor.cores[0].zmm_registers[src2_reg].bits;

                    let mut ma = [1.0f32; 256];
                    let mut mb = [1.0f32; 256];
                    for i in 0..256 {
                        ma[i] = if bits1[i % 512] { 1.0 } else { 0.0 };
                        mb[i] = if bits2[i % 512] { 1.0 } else { 0.0 };
                    }

                    let (out, cycles, e_dyn, _p) = self.gpu.execute_mma_fp16(&ma, &mb, f_clock)?;
                    let mut gpu_res_bits = [false; 512];
                    for i in 0..256 {
                        gpu_res_bits[i] = out[i] > 0.0;
                    }

                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(gpu_res_bits, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::PchDmiTransfer {
                    dest_reg,
                    payload_bytes,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (cycles, e_dyn) = self.pch.transfer_dmi_payload(payload_bytes, f_clock)?;
                    let pch_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(pch_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::UsbHostTransfer {
                    dest_reg,
                    payload_bytes,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (cycles, e_dyn) = self.usb_nic.transfer_usb_data(payload_bytes, f_clock)?;
                    let usb_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(usb_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::NicPacketDma {
                    dest_reg,
                    frame_bytes,
                } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (cycles, e_dyn) =
                        self.usb_nic.transfer_nic_dma_packet(frame_bytes, f_clock)?;
                    let nic_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(nic_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    cycle_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::GraphRagQuery {
                    dest_reg,
                    target_subsystem_id,
                } => {
                    let _res = self
                        .graph_rag
                        .query_hardware_topology(target_subsystem_id, &[])?;
                    let _workload = [0.5, 0.8, 0.9];
                    let _nn_act = self.graph_rag.neural_net.forward_pass(&_workload);
                    let _loss = self.graph_rag.neural_net.backpropagate_physics_loss(1.5e11);

                    let rag_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(rag_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += 41; // 42 total cycles
                    cycle_dynamic_energy += 1.2e-9;
                }
                ThermoOpcode::SemanticQuery {
                    dest_reg,
                    intent_id,
                } => {
                    let sem_id = match intent_id {
                        8 => crate::dag::semantic::SemanticNodeId::Sem008ComputeBoundMatrixMath,
                        9 => crate::dag::semantic::SemanticNodeId::Sem009SpatialMemoryPrefetch,
                        10 => crate::dag::semantic::SemanticNodeId::Sem010DmaPipeliningAndRingBuffers,
                        11 => crate::dag::semantic::SemanticNodeId::Sem011DynamicVoltageFrequencyScaling,
                        _ => crate::dag::semantic::SemanticNodeId::Sem001ThermodynamicEntropyFloor,
                    };
                    let _res = self.graph_rag.query_semantic_hardware_intent(sem_id)?;
                    let sem_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(sem_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += 23; // 24 total cycles
                    cycle_dynamic_energy += 8.5e-10;
                }
                ThermoOpcode::CxlMemoryPoolTransfer {
                    dest_reg,
                    pool_addr,
                } => {
                    let (latency, energy, _) =
                        self.cxl_mesh.perform_memory_access(0, pool_addr, false);
                    let cxl_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(cxl_data, Joules(1.0e-15));
                    if latency > 1 {
                        self.stall_cycles_remaining += latency - 1;
                    }
                    cycle_dynamic_energy += energy;
                }
                ThermoOpcode::NumaRemoteAccess {
                    dest_reg,
                    remote_addr,
                } => {
                    let (latency, energy, _) =
                        self.cxl_mesh.perform_memory_access(0, remote_addr, false);
                    let numa_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(numa_data, Joules(1.0e-15));
                    if latency > 1 {
                        self.stall_cycles_remaining += latency - 1;
                    }
                    cycle_dynamic_energy += energy;
                }
                ThermoOpcode::ReversibleVecTransform {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    control_reg,
                } => {
                    let mut b_src1 = self.processor.cores[0].zmm_registers[src1_reg].bits;
                    let mut b_src2 = self.processor.cores[0].zmm_registers[src2_reg].bits;
                    let b_ctrl = self.processor.cores[0].zmm_registers[control_reg].bits;
                    let (e_diss, _) = self.reversible_gates.execute_fredkin_cswap_512(
                        &b_ctrl,
                        &mut b_src1,
                        &mut b_src2,
                    );
                    let _ =
                        self.processor.cores[0].zmm_registers[dest_reg].write_bits(b_src1, e_diss);
                    cycle_dynamic_energy += e_diss.0;
                }
                ThermoOpcode::DynamicSiliconRemap {
                    physical_slate_src, ..
                } => {
                    let (_, remapped) = self.aging_remapper.record_activity_and_check_remapping(
                        physical_slate_src,
                        1,
                        320.0,
                    );
                    if remapped {
                        cycle_dynamic_energy += 1.5e-12;
                    }
                }
                ThermoOpcode::ClusterReductionBarrier { cluster_mask, .. } => {
                    let (latency, energy) = self
                        .distributed_cxl
                        .execute_cluster_vector_reduction(cluster_mask);
                    if latency > 1 {
                        self.stall_cycles_remaining += latency - 1;
                    }
                    cycle_dynamic_energy += energy;
                }
                ThermoOpcode::MorphogenesisSynthesize {
                    workload_id,
                    dest_verilog_ptr,
                } => {
                    let _module = self.morphogenesis.synthesize_workload_asic(
                        &format!("AsicModule_{}", workload_id),
                        512,
                        1.5e11,
                    );
                    let synth_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_verilog_ptr]
                        .write_bits(synth_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += 63; // 64 total cycles
                    cycle_dynamic_energy += 2.5e-9;
                }
                ThermoOpcode::ComputeThermoEntropyCost {
                    problem_class,
                    dest_reg,
                } => {
                    let p_class = match problem_class {
                        0 => crate::engine::thermo_complexity::ThermoComplexityClass::SubLandauerReversible,
                        1 => crate::engine::thermo_complexity::ThermoComplexityClass::PThermodynamic,
                        2 => crate::engine::thermo_complexity::ThermoComplexityClass::NPThermodynamic,
                        _ => crate::engine::thermo_complexity::ThermoComplexityClass::ExpThermodynamic,
                    };
                    let metrics = self
                        .thermo_complexity
                        .analyze_algorithm_complexity(p_class, 100);
                    let cost_data = [true; 512];
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(cost_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += 17; // 18 total cycles
                    cycle_dynamic_energy += metrics.total_dissipated_energy_joules.min(1.0e-8);
                }
                ThermoOpcode::Jnz { reg, .. } => {
                    let _ = self.processor.cores[0].zmm_registers[reg]
                        .bits
                        .iter()
                        .any(|&b| b);
                }
                ThermoOpcode::Nop | ThermoOpcode::Halt => {}
            }

            self.current_instruction = None;
        }

        self.dram.tick_time(tau_cycle.0 * 1.0e9);

        let cycle_energy = cycle_dynamic_energy + (cycle_static_power * tau_cycle.0);
        let cycle_power = cycle_energy / tau_cycle.0;

        self.processor.aggregate_energy_joules += cycle_energy;

        Ok(CycleExecutionTelemetry {
            current_cycle: self.current_cycle,
            elapsed_time_ps: self.current_time.0 * 1.0e12,
            current_pc: self.pc,
            active_instruction: format!("{:?}", self.current_instruction),
            total_energy_joules: self.processor.aggregate_energy_joules,
            current_power_watts: cycle_power,
            core_temperature_k: self.processor.cores[0].temp.0,
        })
    }

    /// Execute a custom `ThermoProgram` cycle-by-cycle to completion
    pub fn run_program(
        &mut self,
        program: &ThermoProgram,
    ) -> Result<ExecutionReport, ThermoSimError> {
        self.pc = 0;
        let mut executed_instr_count = 0;
        // 3-Stage Pipeline Write Window: [EX stage (1 cycle ago), MEM stage (2 cycles ago), WB stage (3 cycles ago)]
        let mut pipeline_write_window: [Option<usize>; 3] = [None, None, None];

        while self.pc < program.instructions.len() {
            let instr = program.instructions[self.pc].clone();
            if instr.opcode == ThermoOpcode::Halt {
                break;
            }

            // Check RAW (Read-After-Write) hazard across full 3-stage pipeline window (EX, MEM, WB)
            let raw_stall_cycles = match &instr.opcode {
                ThermoOpcode::VecAnd {
                    src1_reg, src2_reg, ..
                }
                | ThermoOpcode::VecXor {
                    src1_reg, src2_reg, ..
                }
                | ThermoOpcode::VecOr {
                    src1_reg, src2_reg, ..
                } => {
                    let r1 = Some(*src1_reg);
                    let r2 = Some(*src2_reg);
                    if pipeline_write_window[0].is_some()
                        && (pipeline_write_window[0] == r1 || pipeline_write_window[0] == r2)
                    {
                        2 // 2-cycle stall for EX-stage dependency without forwarding
                    } else if pipeline_write_window[1].is_some()
                        && (pipeline_write_window[1] == r1 || pipeline_write_window[1] == r2)
                    {
                        1 // 1-cycle stall for MEM-stage dependency
                    } else {
                        0
                    }
                }
                ThermoOpcode::StoreL1 { src_reg, .. } => {
                    let r = Some(*src_reg);
                    if pipeline_write_window[0].is_some() && pipeline_write_window[0] == r {
                        2
                    } else if pipeline_write_window[1].is_some() && pipeline_write_window[1] == r {
                        1
                    } else {
                        0
                    }
                }
                ThermoOpcode::Jnz { reg: src_reg, .. } => {
                    let r = Some(*src_reg);
                    if pipeline_write_window[0].is_some() && pipeline_write_window[0] == r {
                        2
                    } else if pipeline_write_window[1].is_some() && pipeline_write_window[1] == r {
                        1
                    } else {
                        0
                    }
                }
                _ => 0,
            };

            // Dynamic 2-bit Saturating Counter Branch Target Buffer (BTB) prediction & state machine update
            let is_branch_mispredicted = match &instr.opcode {
                ThermoOpcode::Jnz { reg, target_pc } => {
                    let branch_taken = self.processor.cores[0].zmm_registers[*reg]
                        .bits
                        .iter()
                        .any(|&b| b);
                    let current_pc = self.pc;
                    let predictor_state = self
                        .branch_predictor_2bit
                        .entry(current_pc)
                        .or_insert_with(|| {
                            if *target_pc <= current_pc { 2 } else { 1 } // Default: 10 (Weakly Taken) for loops, 01 (Weakly Not-Taken) for forward
                        });
                    let predict_taken = *predictor_state >= 2;

                    // Update 2-bit saturating counter state: 00 <-> 01 <-> 10 <-> 11
                    if branch_taken {
                        *predictor_state = (*predictor_state + 1).min(3);
                    } else {
                        *predictor_state = predictor_state.saturating_sub(1);
                    }

                    branch_taken != predict_taken
                }
                _ => false,
            };

            let latency = instr.execution_latency_cycles_with_mispredict(is_branch_mispredicted)
                + raw_stall_cycles;

            // Shift pipeline write window
            let next_dest = match &instr.opcode {
                ThermoOpcode::VecAnd { dest_reg, .. }
                | ThermoOpcode::VecXor { dest_reg, .. }
                | ThermoOpcode::VecOr { dest_reg, .. }
                | ThermoOpcode::LoadL1 { dest_reg, .. }
                | ThermoOpcode::LoadL2 { dest_reg, .. }
                | ThermoOpcode::LoadL3 { dest_reg, .. } => Some(*dest_reg),
                _ => None,
            };

            pipeline_write_window[2] = pipeline_write_window[1];
            pipeline_write_window[1] = pipeline_write_window[0];
            pipeline_write_window[0] = next_dest;

            self.current_instruction = Some(instr.clone());
            self.stall_cycles_remaining = latency.saturating_sub(1);

            // Step forward clock cycles during instruction latency & cache miss stalls
            for _ in 0..latency {
                self.step_one_cycle()?;
            }

            executed_instr_count += 1;

            // Advance program counter: for Jnz, jump if branch taken, otherwise advance by 1
            match &instr.opcode {
                ThermoOpcode::Jnz { reg, target_pc } => {
                    let branch_taken = self.processor.cores[0].zmm_registers[*reg]
                        .bits
                        .iter()
                        .any(|&b| b);
                    if branch_taken {
                        self.pc = *target_pc;
                    } else {
                        self.pc += 1;
                    }
                }
                _ => {
                    self.pc += 1;
                }
            }
        }

        let avg_power = if self.current_time.0 > 0.0 {
            self.processor.aggregate_energy_joules / self.current_time.0
        } else {
            0.0
        };

        Ok(ExecutionReport {
            program_name: program.name.clone(),
            total_executed_cycles: self.current_cycle,
            total_elapsed_time_ns: self.current_time.0 * 1.0e9,
            total_energy_joules: self.processor.aggregate_energy_joules,
            average_power_watts: avg_power,
            peak_temperature_k: self.processor.cores[0].temp.0,
            executed_instructions_count: executed_instr_count,
        })
    }
}
