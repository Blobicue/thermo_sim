//! Cycle-Discrete CPU Clock Stepper & Program Execution Engine
//!
//! Forces all processor, memory, and physical transistor operations to be evaluated
//! relative to a single indivisible CPU clock cycle (tau_cycle = 1 / f_clock).

use crate::engine::isa::*;
use crate::engine::multi_core::*;
use crate::physics::constants::{BOLTZMANN_K, ROOM_TEMP_KELVIN};
use crate::physics::cooling::CoolingSystemModel;
use crate::physics::pdn::PowerDeliveryNetwork;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

#[derive(Debug, Clone)]
pub struct CycleExecutionTelemetry {
    pub current_cycle: u64,
    pub elapsed_time_ps: f64,
    pub current_pc: usize,
    pub active_instruction: String,
    pub is_stalled: bool,
    pub cycle_energy_joules: f64,
    pub total_energy_joules: f64,
    pub current_power_watts: f64,
    pub vdd_effective_volts: f64,
    pub oxide_field_v_per_cm: f64,
    pub landauer_margin_joules: f64,
    pub core_temperature_k: f64,
    pub coolant_temperature_k: f64,
    pub active_freq_ghz: f64,
    pub dvfs_throttled: bool,
    pub vcache_temperature_k: f64,
    pub core_temperatures_k: [f64; 8],
}

#[derive(Debug, Clone)]
pub struct ExecutionReport {
    pub program_name: String,
    pub total_executed_cycles: u64,
    pub total_elapsed_time_ns: f64,
    pub total_energy_joules: f64,
    pub average_power_watts: f64,
    pub peak_power_watts: f64,
    pub peak_temperature_k: f64,
    pub min_vdd_supply_volts: f64,
    pub max_oxide_field_v_per_cm: f64,
    pub landauer_entropy_margin_joules: f64,
    pub executed_instructions_count: usize,
    pub dvfs_throttle_events: u64,
    pub min_freq_ghz: f64,
    pub peak_vcache_temp_k: f64,
    pub final_core_temps_k: [f64; 8],
    pub cycle_trace: Vec<CycleExecutionTelemetry>,
}

#[derive(Debug, Clone)]
pub struct ClockCycleEngine {
    pub processor: MultiCoreProcessor7800X3D,
    pub pdn: PowerDeliveryNetwork,
    pub cooling: CoolingSystemModel,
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
    pub active_instruction_label: String,
    pub pending_offcore_energy_per_cycle: f64,
    pub pipeline_write_window: [Option<usize>; 3], // RAW hazard window: [EX, MEM, WB]
    pub branch_predictor_2bit: std::collections::HashMap<usize, u8>,
    pub ambient_temp_k: f64,
    pub thermal_stress_watts: f64,
    pub dvfs_throttle_threshold_k: f64,
    pub dvfs_throttle_events: u64,
}

impl Default for ClockCycleEngine {
    fn default() -> Self {
        Self {
            processor: MultiCoreProcessor7800X3D::new(),
            pdn: PowerDeliveryNetwork::default(),
            cooling: CoolingSystemModel::new_aio_360(),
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
            active_instruction_label: "Idle".to_string(),
            pending_offcore_energy_per_cycle: 0.0,
            pipeline_write_window: [None, None, None],
            branch_predictor_2bit: std::collections::HashMap::new(),
            ambient_temp_k: ROOM_TEMP_KELVIN,
            thermal_stress_watts: 0.0,
            dvfs_throttle_threshold_k: 358.15, // 85.0 °C closed-loop DVFS knee
            dvfs_throttle_events: 0,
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

        let mut on_core_dynamic_energy = 0.0;
        let mut off_core_dynamic_energy = 0.0;
        let is_stalled = self.stall_cycles_remaining > 0;

        // If pipeline is currently stalled (e.g. waiting for L1/L2/L3 cache miss completion)
        if is_stalled {
            self.stall_cycles_remaining -= 1;
            off_core_dynamic_energy += self.pending_offcore_energy_per_cycle;
            if self.stall_cycles_remaining == 0 {
                self.pending_offcore_energy_per_cycle = 0.0;
            }
        } else if let Some(instr) = self.current_instruction.clone() {
            self.active_instruction_label = format!("{:?}", instr.opcode);
            self.pending_offcore_energy_per_cycle = 0.0;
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
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecAdd32 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpadd32(
                        &r1,
                        &r2,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    on_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecRotl32 {
                    dest_reg,
                    src_reg,
                    rot_bits,
                } => {
                    let r = self.processor.cores[0].zmm_registers[src_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vprol32(
                        &r,
                        rot_bits,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    on_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecRotr32 {
                    dest_reg,
                    src_reg,
                    rot_bits,
                } => {
                    let r = self.processor.cores[0].zmm_registers[src_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpror32(
                        &r,
                        rot_bits,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    on_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::VecSub32 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    let r1 = self.processor.cores[0].zmm_registers[src1_reg].clone();
                    let r2 = self.processor.cores[0].zmm_registers[src2_reg].clone();
                    let (res, e_dyn, _) = self.processor.cores[0].alu.execute_vpsub32(
                        &r1,
                        &r2,
                        self.processor.cores[0].v_dd,
                        self.processor.cores[0].f_clock,
                    )?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    on_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::Movi { dest_reg, imm16 } => {
                    let temp = self.processor.cores[0].temp;
                    let f_clock = self.processor.cores[0].f_clock;
                    let (res, e_dyn, _) = self.processor.cores[0]
                        .alu
                        .execute_movi(imm16, temp, f_clock)?;
                    self.processor.cores[0].zmm_registers[dest_reg] = res;
                    on_core_dynamic_energy += e_dyn.0;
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
                    on_core_dynamic_energy += e_dyn.0 + 1.0e-15;
                }
                ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => {
                    let idx = (crate::engine::thermo_asm::bits512_to_u64(
                        &self.processor.cores[0].zmm_registers[addr_reg].bits,
                    ) & 0x7F) as usize;
                    let f_clock = self.processor.cores[0].f_clock;
                    let (data, _, e_dyn) = self.processor.cores[0].memory.fetch_line(
                        idx,
                        0,
                        0,
                        false,
                        false,
                        Seconds(1.0e-8),
                        f_clock,
                    )?;
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(data, Joules(1.0e-15));
                    on_core_dynamic_energy += e_dyn.0 + 1.0e-15;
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
                    on_core_dynamic_energy += e_dyn.0 + 1.0e-15;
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
                    on_core_dynamic_energy += e_dyn.0 + 1.0e-15;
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
                    on_core_dynamic_energy += 1.0e-15;
                }
                ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
                    let idx = (crate::engine::thermo_asm::bits512_to_u64(
                        &self.processor.cores[0].zmm_registers[addr_reg].bits,
                    ) & 0x7F) as usize;
                    let data = self.processor.cores[0].zmm_registers[src_reg].bits;
                    let _ =
                        self.processor.cores[0]
                            .memory
                            .l1
                            .write_line(idx, data, Joules(1.0e-15));
                    self.processor.broadcast_invalidation(0, idx);
                    on_core_dynamic_energy += 1.0e-15;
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
                    off_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::DramStore { src_reg, dram_addr } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let _src_bits = self.processor.cores[0].zmm_registers[src_reg].bits;
                    let (cycles, e_dyn) = self.dram.access_memory(dram_addr, true, f_clock)?;
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    off_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::NvmeRead { dest_reg, lba } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let (cycles, e_dyn) = self.nvme.read_page(lba, f_clock)?;
                    let nvme_data = [true; 512]; // 4KB page chunk payload
                    let _ = self.processor.cores[0].zmm_registers[dest_reg]
                        .write_bits(nvme_data, Joules(1.0e-15));
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    off_core_dynamic_energy += e_dyn.0;
                }
                ThermoOpcode::NvmeWrite { src_reg, lba } => {
                    let f_clock = self.processor.cores[0].f_clock;
                    let _src_bits = self.processor.cores[0].zmm_registers[src_reg].bits;
                    let (cycles, e_dyn) = self.nvme.write_page(lba, f_clock)?;
                    self.stall_cycles_remaining += cycles.saturating_sub(1);
                    off_core_dynamic_energy += e_dyn.0;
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
                    off_core_dynamic_energy += e_dyn.0;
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
                    off_core_dynamic_energy += e_dyn.0;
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
                    off_core_dynamic_energy += e_dyn.0;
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
                    off_core_dynamic_energy += e_dyn.0;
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
                    off_core_dynamic_energy += 1.2e-9;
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
                    off_core_dynamic_energy += 8.5e-10;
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
                    off_core_dynamic_energy += energy;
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
                    off_core_dynamic_energy += energy;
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
                    on_core_dynamic_energy += e_diss.0;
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
                        on_core_dynamic_energy += 1.5e-12;
                    }
                }
                ThermoOpcode::ClusterReductionBarrier { cluster_mask, .. } => {
                    let (latency, energy) = self
                        .distributed_cxl
                        .execute_cluster_vector_reduction(cluster_mask);
                    if latency > 1 {
                        self.stall_cycles_remaining += latency - 1;
                    }
                    off_core_dynamic_energy += energy;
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
                    off_core_dynamic_energy += 2.5e-9;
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
                    off_core_dynamic_energy += metrics.total_dissipated_energy_joules.min(1.0e-8);
                }
                ThermoOpcode::Jnz { reg, .. } => {
                    let _ = self.processor.cores[0].zmm_registers[reg]
                        .bits
                        .iter()
                        .any(|&b| b);
                }
                ThermoOpcode::Nop | ThermoOpcode::Lfence | ThermoOpcode::Halt => {}
            }

            self.current_instruction = None;
        }

        self.dram.tick_time(tau_cycle.0 * 1.0e9);

        let cpu_package_energy = on_core_dynamic_energy + (cycle_static_power * tau_cycle.0);
        let cpu_package_power = cpu_package_energy / tau_cycle.0;
        let cycle_energy = cpu_package_energy + off_core_dynamic_energy;
        let cycle_power = cycle_energy / tau_cycle.0;

        self.processor.aggregate_energy_joules += cycle_energy;

        // Couple CPU Power Delivery Network (PDN) to the CPU core VRM rail (off-core DRAM/NVMe/GPU/CXL use separate rails)
        let nominal_vdd = self.processor.cores[0].v_dd;
        self.pdn.nominal_v_dd = nominal_vdd;
        let target_cpu_current = 5.0 + (cpu_package_power / nominal_vdd.0.max(0.1));
        let rc_alpha = (tau_cycle.0 / 20.0e-9).min(1.0);
        let filtered_current = self.pdn.last_current_draw
            + (target_cpu_current - self.pdn.last_current_draw) * rc_alpha;
        let vdd_effective = self
            .pdn
            .evaluate_voltage_droop(filtered_current, tau_cycle)?;

        // Couple 2x4 CCD Spatial Thermal Mesh + Vertical 3D V-Cache Stack
        // Active program workload concentrates on Core 0; cores 1..7 carry idle leakage + optional background stress
        let active_core0_power = (cpu_package_power + self.thermal_stress_watts).min(220.0);
        let bg_core_power = (cycle_static_power / 8.0) + (0.15 * self.thermal_stress_watts);
        let mut core_powers = [Watts(bg_core_power); 8];
        core_powers[0] = Watts(active_core0_power);
        let vcache_power = Watts(0.8 + 0.05 * self.thermal_stress_watts);

        let peak_die_temp = self.cooling.step_2d_ccd_thermal_mesh(
            &core_powers,
            vcache_power,
            Kelvin(self.ambient_temp_k),
            tau_cycle,
        );
        let mut core_temps_k = [self.ambient_temp_k; 8];
        for i in 0..8 {
            let t = self.cooling.die_heatmap.core_temperatures[i];
            self.processor.cores[i].temp = t;
            core_temps_k[i] = t.0;
        }
        let vcache_temp_k = self.cooling.die_heatmap.vcache_temperature.0;

        // Closed-loop per-core DVFS thermal throttling when hotspot >= threshold (default 358.15 K / 85°C)
        let mut dvfs_throttled = false;
        if peak_die_temp.0 >= self.dvfs_throttle_threshold_k {
            dvfs_throttled = true;
            self.dvfs_throttle_events += 1;
            let excess_k = (peak_die_temp.0 - self.dvfs_throttle_threshold_k).max(0.5);
            let scale = (1.0 - 0.025 * excess_k).clamp(0.45, 0.96);
            let new_f = Hertz((self.processor.cores[0].f_clock.0 * scale).max(1.80e9));
            // Keep DVFS voltage strictly above the 0.95 V 5nm FinFET PDN brownout threshold (+30 mV guardband)
            let new_v = Volts((self.processor.cores[0].v_dd.0 * (0.85 + 0.15 * scale)).max(0.98));
            self.processor.cores[0].set_dvfs(new_f, new_v);
        }
        let active_freq_ghz = self.processor.cores[0].f_clock.0 / 1.0e9;

        // Compute real gate-oxide electric field (E_ox = V_eff / t_ox in V/cm)
        let tox_cm = self.processor.cores[0].alu.inverter_array[0].nmos.tox.0 * 100.0;
        let oxide_field_v_per_cm = vdd_effective.0 / tox_cm;

        // Compute real Landauer margin above 512-bit erasure floor: k_B * T * ln(2) * 512
        let landauer_floor_j = 512.0 * BOLTZMANN_K * peak_die_temp.0 * std::f64::consts::LN_2;
        let landauer_margin_joules = (cycle_energy - landauer_floor_j).max(0.0);

        Ok(CycleExecutionTelemetry {
            current_cycle: self.current_cycle,
            elapsed_time_ps: self.current_time.0 * 1.0e12,
            current_pc: self.pc,
            active_instruction: self.active_instruction_label.clone(),
            is_stalled,
            cycle_energy_joules: cycle_energy,
            total_energy_joules: self.processor.aggregate_energy_joules,
            current_power_watts: cycle_power,
            vdd_effective_volts: vdd_effective.0,
            oxide_field_v_per_cm,
            landauer_margin_joules,
            core_temperature_k: peak_die_temp.0,
            coolant_temperature_k: self.cooling.coolant_temp.0,
            active_freq_ghz,
            dvfs_throttled,
            vcache_temperature_k: vcache_temp_k,
            core_temperatures_k: core_temps_k,
        })
    }

    /// Execute a custom `ThermoProgram` cycle-by-cycle to completion
    pub fn run_program(
        &mut self,
        program: &ThermoProgram,
    ) -> Result<ExecutionReport, ThermoSimError> {
        self.pc = 0;
        let mut executed_instr_count = 0;
        let mut peak_power_watts = 0.0_f64;
        let mut peak_temperature_k = self.processor.cores[0].temp.0;
        let mut min_vdd_supply_volts = self.processor.cores[0].v_dd.0;
        let mut max_oxide_field_v_per_cm = 0.0_f64;
        let mut min_landauer_margin_joules = f64::INFINITY;
        let mut min_freq_ghz = self.processor.cores[0].f_clock.0 / 1.0e9;
        let mut peak_vcache_temp_k = self.cooling.die_heatmap.vcache_temperature.0;
        let mut final_core_temps_k = [self.ambient_temp_k; 8];
        let mut cycle_trace: Vec<CycleExecutionTelemetry> = Vec::new();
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
                }
                | ThermoOpcode::VecAdd32 {
                    src1_reg, src2_reg, ..
                }
                | ThermoOpcode::VecSub32 {
                    src1_reg, src2_reg, ..
                }
                | ThermoOpcode::StoreL1Ind {
                    src_reg: src1_reg,
                    addr_reg: src2_reg,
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
                ThermoOpcode::VecRotl32 { src_reg, .. }
                | ThermoOpcode::VecRotr32 { src_reg, .. }
                | ThermoOpcode::VecSll { src_reg, .. }
                | ThermoOpcode::VecSrl { src_reg, .. }
                | ThermoOpcode::LoadL1Ind {
                    addr_reg: src_reg, ..
                } => {
                    let r = Some(*src_reg);
                    if pipeline_write_window[0].is_some() && pipeline_write_window[0] == r {
                        2
                    } else if pipeline_write_window[1].is_some() && pipeline_write_window[1] == r {
                        1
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
                | ThermoOpcode::VecAdd32 { dest_reg, .. }
                | ThermoOpcode::VecSub32 { dest_reg, .. }
                | ThermoOpcode::Movi { dest_reg, .. }
                | ThermoOpcode::VecRotl32 { dest_reg, .. }
                | ThermoOpcode::VecRotr32 { dest_reg, .. }
                | ThermoOpcode::VecSll { dest_reg, .. }
                | ThermoOpcode::VecSrl { dest_reg, .. }
                | ThermoOpcode::VecBlend { dest_reg, .. }
                | ThermoOpcode::LoadL1 { dest_reg, .. }
                | ThermoOpcode::LoadL1Ind { dest_reg, .. }
                | ThermoOpcode::LoadL2 { dest_reg, .. }
                | ThermoOpcode::LoadL3 { dest_reg, .. } => Some(*dest_reg),
                _ => None,
            };

            pipeline_write_window[2] = pipeline_write_window[1];
            pipeline_write_window[1] = pipeline_write_window[0];
            pipeline_write_window[0] = next_dest;

            self.current_instruction = Some(instr.clone());
            self.active_instruction_label = format!("{:?}", instr.opcode);
            self.stall_cycles_remaining = latency.saturating_sub(1);

            // Step forward clock cycles during instruction latency & cache miss stalls
            for step_idx in 0..latency {
                let telem = self.step_one_cycle()?;
                peak_power_watts = peak_power_watts.max(telem.current_power_watts);
                peak_temperature_k = peak_temperature_k.max(telem.core_temperature_k);
                min_vdd_supply_volts = min_vdd_supply_volts.min(telem.vdd_effective_volts);
                max_oxide_field_v_per_cm = max_oxide_field_v_per_cm.max(telem.oxide_field_v_per_cm);
                min_landauer_margin_joules =
                    min_landauer_margin_joules.min(telem.landauer_margin_joules);
                min_freq_ghz = min_freq_ghz.min(telem.active_freq_ghz);
                peak_vcache_temp_k = peak_vcache_temp_k.max(telem.vcache_temperature_k);
                final_core_temps_k = telem.core_temperatures_k;

                let should_record = cycle_trace.len() < 2048
                    || step_idx == 0
                    || step_idx + 1 == latency
                    || telem.current_cycle.is_multiple_of(10_000);
                if should_record {
                    cycle_trace.push(telem);
                }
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
        let landauer_margin = if min_landauer_margin_joules.is_finite() {
            min_landauer_margin_joules
        } else {
            0.0
        };

        Ok(ExecutionReport {
            program_name: program.name.clone(),
            total_executed_cycles: self.current_cycle,
            total_elapsed_time_ns: self.current_time.0 * 1.0e9,
            total_energy_joules: self.processor.aggregate_energy_joules,
            average_power_watts: avg_power,
            peak_power_watts,
            peak_temperature_k,
            min_vdd_supply_volts,
            max_oxide_field_v_per_cm,
            landauer_entropy_margin_joules: landauer_margin,
            executed_instructions_count: executed_instr_count,
            dvfs_throttle_events: self.dvfs_throttle_events,
            min_freq_ghz,
            peak_vcache_temp_k,
            final_core_temps_k,
            cycle_trace,
        })
    }
}
