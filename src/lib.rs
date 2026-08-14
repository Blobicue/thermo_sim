//! THERMO_SIM — First-Principles Physics & Thermodynamic Hardware Simulator Engine
//!
//! Grounds computation directly in thermodynamics, electromagnetism, and semiconductor physics.
//! Any assembly, clocking, or memory operation that violates physical law produces a hard refusal error.

pub mod types;
pub mod physics;
pub mod components;
pub mod engine;
pub mod dag;
pub mod formal;
pub mod foundry;

pub use types::units::*;
pub use types::errors::ThermoSimError;
pub use physics::constants::*;
pub use components::sram_cell::*;
pub use components::zmm_register::*;
pub use components::transistor::*;
pub use components::cmos_gate::*;
pub use components::alu_vector::*;
pub use components::l1_cache::*;
pub use components::l2_l3_cache::*;
pub use components::dram::*;
pub use components::nvme_ssd::*;
pub use components::gpu_tensor::*;
pub use engine::core_module::*;
pub use engine::multi_core::*;
pub use engine::hardware_deployer::*;
pub use engine::project_library::*;
pub use dag::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_landauer_limit_refusal() {
        let temp = Kelvin(ROOM_TEMP_KELVIN); // 300.15 K
        let mut reg = ZmmRegister512::new(temp);

        let new_bits = [true; 512]; // Erasing/flipping 512 bits
        let insufficient_energy = Joules(1.0e-25); // Less than min required

        let result = reg.write_bits(new_bits, insufficient_energy);
        assert!(
            matches!(result, Err(ThermoSimError::LandauerLimitViolation { .. })),
            "Expected Landauer limit refusal on insufficient energy!"
        );
    }

    #[test]
    fn test_landauer_limit_pass() {
        let temp = Kelvin(ROOM_TEMP_KELVIN);
        let mut reg = ZmmRegister512::new(temp);

        let new_bits = [true; 512];
        let sufficient_energy = Joules(1.0e-15); // Well above min required

        let result = reg.write_bits(new_bits, sufficient_energy);
        assert!(result.is_ok(), "Expected Landauer check to pass with sufficient energy.");
    }

    #[test]
    fn test_sense_amplifier_underflow_refusal() {
        let cell = SramCell6T::new(true);
        let short_time = Seconds(1.0e-13); // 0.1 ps

        let result = cell.read_bitline(short_time);
        assert!(
            matches!(result, Err(ThermoSimError::SenseAmplifierUnderflow { .. })),
            "Expected sense amplifier underflow refusal when sampled too quickly!"
        );
    }

    #[test]
    fn test_rc_delay_overclock_refusal() {
        let long_wire = Meters(0.002); // 2 mm interconnect
        let fast_clock = Seconds(1.0e-12); // 1 ps clock period (1 THz!)

        let result = check_rc_propagation_delay(long_wire, fast_clock);
        assert!(
            matches!(result, Err(ThermoSimError::PropagationDelayViolation { .. })),
            "Expected RC delay propagation refusal on extreme overclock!"
        );
    }

    #[test]
    fn test_boltzmann_tyranny_refusal() {
        let nmos = ScalableTransistor::new_nmos_5nm();
        let impossible_swing = 45.0; // 45 mV/dec

        let result = nmos.verify_boltzmann_tyranny(impossible_swing);
        assert!(
            matches!(result, Err(ThermoSimError::BoltzmannTyrannyViolation { .. })),
            "Expected Boltzmann tyranny refusal for sub-threshold swing < 60 mV/dec!"
        );
    }

    #[test]
    fn test_dielectric_breakdown_refusal() {
        let nmos = ScalableTransistor::new_nmos_5nm();
        let excessive_vgs = Volts(2.5);

        let result = nmos.verify_dielectric_breakdown(excessive_vgs);
        assert!(
            matches!(result, Err(ThermoSimError::DielectricBreakdown { .. })),
            "Expected dielectric breakdown refusal for oxide field > 1e7 V/cm!"
        );
    }

    #[test]
    fn test_insufficient_gate_drive_refusal() {
        let nmos = ScalableTransistor::new_nmos_5nm(); // V_th = 0.35 V
        let low_vgs = Volts(0.20); // 0.20 V <= 0.35 V

        let result = nmos.calculate_saturation_drain_current(low_vgs);
        assert!(
            matches!(result, Err(ThermoSimError::InsufficientGateDrive { .. })),
            "Expected insufficient gate drive refusal when V_gs <= V_th!"
        );
    }

    #[test]
    fn test_transistor_switching_timeout_refusal() {
        let nmos = ScalableTransistor::new_nmos_5nm();
        let v_dd = Volts(1.10);
        let ultrafast_pulse = Seconds(1.0e-15);

        let result = nmos.switch_gate(v_dd, ultrafast_pulse);
        assert!(
            matches!(result, Err(ThermoSimError::TransistorSwitchingTimeout { .. })),
            "Expected switching timeout refusal when pulse is faster than intrinsic gate delay!"
        );
    }

    #[test]
    fn test_transistor_5nm_nmos_pass() {
        let nmos = ScalableTransistor::new_nmos_5nm();
        let v_dd = Volts(1.10);
        let valid_pulse = Seconds(1.0e-11);

        let intrinsic_delay = nmos.calculate_intrinsic_switching_delay(v_dd).unwrap();
        assert!(intrinsic_delay.0 > 0.0 && intrinsic_delay.0 < 1.0e-12, "Intrinsic gate delay should be sub-picosecond for 5nm FinFET!");

        let energy_result = nmos.switch_gate(v_dd, valid_pulse);
        assert!(energy_result.is_ok(), "Expected valid 5nm FinFET gate switch to pass.");
    }

    #[test]
    fn test_cmos_inverter_truth_table_pass() {
        let inv = CmosInverter::new();
        let v_dd = Volts(1.10);
        let pulse = Seconds(1.0e-11);

        let (out_low, e1) = inv.evaluate(true, v_dd, 4, pulse).unwrap();
        assert_eq!(out_low, false);
        assert!(e1.0 > 0.0);

        let (out_high, e2) = inv.evaluate(false, v_dd, 4, pulse).unwrap();
        assert_eq!(out_high, true);
        assert!(e2.0 > 0.0);
    }

    #[test]
    fn test_cmos_nand2_truth_table_pass() {
        let nand = CmosNand2::new();
        let v_dd = Volts(1.10);
        let pulse = Seconds(1.0e-11);

        assert_eq!(nand.evaluate(false, false, v_dd, 2, pulse).unwrap().0, true);
        assert_eq!(nand.evaluate(true, false, v_dd, 2, pulse).unwrap().0, true);
        assert_eq!(nand.evaluate(false, true, v_dd, 2, pulse).unwrap().0, true);
        assert_eq!(nand.evaluate(true, true, v_dd, 2, pulse).unwrap().0, false);
    }

    #[test]
    fn test_cmos_nor2_truth_table_pass() {
        let nor = CmosNor2::new();
        let v_dd = Volts(1.10);
        let pulse = Seconds(1.0e-11);

        assert_eq!(nor.evaluate(false, false, v_dd, 2, pulse).unwrap().0, true);
        assert_eq!(nor.evaluate(true, false, v_dd, 2, pulse).unwrap().0, false);
        assert_eq!(nor.evaluate(false, true, v_dd, 2, pulse).unwrap().0, false);
        assert_eq!(nor.evaluate(true, true, v_dd, 2, pulse).unwrap().0, false);
    }

    #[test]
    fn test_cmos_fan_out_overload_refusal() {
        let inv = CmosInverter::new();
        let v_dd = Volts(1.10);
        let pulse = Seconds(1.0e-11);
        let excessive_fan_out = 24;

        let result = inv.evaluate(true, v_dd, excessive_fan_out, pulse);
        assert!(
            matches!(result, Err(ThermoSimError::FanOutOverload { .. })),
            "Expected fan-out overload refusal when fan-out > 16!"
        );
    }

    #[test]
    fn test_vpand512_execution_pass() {
        let alu = VpAlu512::new();
        let temp = Kelvin(ROOM_TEMP_KELVIN);

        let mut reg_a = ZmmRegister512::new(temp);
        let mut reg_b = ZmmRegister512::new(temp);

        reg_a.bits = [true; 512];
        reg_b.bits = [false; 512];
        reg_b.bits[0] = true;
        reg_b.bits[511] = true;

        let v_dd = Volts(1.10);
        let f_clock = Hertz(4.2e9);

        let (out_zmm, energy, power) = alu.execute_vpand(&reg_a, &reg_b, v_dd, f_clock).unwrap();

        assert_eq!(out_zmm.bits[0], true);
        assert_eq!(out_zmm.bits[1], false);
        assert_eq!(out_zmm.bits[511], true);
        assert!(energy.0 > 0.0);
        assert!(power.0 > 0.0 && power.0 <= 120.0);
    }

    #[test]
    fn test_vpxor512_execution_pass() {
        let alu = VpAlu512::new();
        let temp = Kelvin(ROOM_TEMP_KELVIN);

        let mut reg_a = ZmmRegister512::new(temp);
        let mut reg_b = ZmmRegister512::new(temp);

        reg_a.bits = [true; 512];
        reg_b.bits = [true; 512];
        reg_b.bits[0] = false;

        let v_dd = Volts(1.10);
        let f_clock = Hertz(4.2e9);

        let (out_zmm, _energy, _power) = alu.execute_vpxor(&reg_a, &reg_b, v_dd, f_clock).unwrap();

        assert_eq!(out_zmm.bits[0], true);
        assert_eq!(out_zmm.bits[1], false);
    }

    #[test]
    fn test_thermal_budget_exceeded_refusal() {
        let alu = VpAlu512::new();
        let excessive_power = Watts(150.0);

        let result = alu.verify_thermal_budget(excessive_power);
        assert!(
            matches!(result, Err(ThermoSimError::ThermalBudgetExceeded { .. })),
            "Expected thermal budget exceeded refusal on 150 W power dissipation!"
        );
    }

    #[test]
    fn test_l1_cache_read_write_pass() {
        let mut l1 = L1DataCache32K::new();
        let f_clock = Hertz(4.2e9);

        let mut test_data = [false; 512];
        test_data[0] = true;
        test_data[255] = true;
        test_data[511] = true;

        let write_energy = Joules(1.0e-15);
        l1.write_line(42, test_data, write_energy).unwrap();

        let read_duration = Seconds(1.0e-9);
        let (read_bits, read_energy) = l1.read_line(42, read_duration, f_clock).unwrap();

        assert_eq!(read_bits[0], true);
        assert_eq!(read_bits[1], false);
        assert_eq!(read_bits[255], true);
        assert_eq!(read_bits[511], true);
        assert!(read_energy.0 > 0.0);
    }

    #[test]
    fn test_l1_cache_read_timeout_refusal() {
        let l1 = L1DataCache32K::new();
        let f_clock = Hertz(4.2e9);

        let ultrafast_read = Seconds(1.0e-11);

        let result = l1.read_line(0, ultrafast_read, f_clock);
        assert!(
            matches!(result, Err(ThermoSimError::CacheReadTimeout { .. })),
            "Expected cache read timeout refusal when sampled faster than 4-cycle latency!"
        );
    }

    #[test]
    fn test_l1_cache_out_of_bounds_refusal() {
        let l1 = L1DataCache32K::new();
        let f_clock = Hertz(4.2e9);
        let read_duration = Seconds(1.0e-9);
        let invalid_index = 512;

        let result = l1.read_line(invalid_index, read_duration, f_clock);
        assert!(
            matches!(result, Err(ThermoSimError::CacheLineOutOfBounds { .. })),
            "Expected cache line out of bounds refusal when index >= 512!"
        );
    }

    #[test]
    fn test_memory_hierarchy_controller_hits_pass() {
        let mut controller = MemoryHierarchyController::new();
        let f_clock = Hertz(4.2e9);
        let valid_duration = Seconds(2.0e-8);

        let (_data1, lat1, _e1) = controller.fetch_line(0, 0, 0, false, false, valid_duration, f_clock).unwrap();
        assert!((lat1.0 - (4.0 / 4.2e9)).abs() < 1.0e-12);

        let (_data2, lat2, _e2) = controller.fetch_line(0, 0, 0, true, false, valid_duration, f_clock).unwrap();
        assert!((lat2.0 - (16.0 / 4.2e9)).abs() < 1.0e-12); // 12 + 4 bus contention cycles

        let (_data3, lat3, _e3) = controller.fetch_line(0, 0, 0, true, true, valid_duration, f_clock).unwrap();
        assert!((lat3.0 - (52.0 / 4.2e9)).abs() < 1.0e-12); // 44 + 8 bus contention cycles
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

        assert_eq!(sorted.len(), 11, "Secondary Semantic DAG must contain exactly 11 semantic concepts!");
    }

    #[test]
    fn test_clock_cycle_engine_program_execution() {
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;

        let mut engine = ClockCycleEngine::new();

        let prog = ThermoProgram::new("Vector Benchmark Program", vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 { dest_reg: 0, cache_line_idx: 0 }),
            ThermoInstruction::new(ThermoOpcode::LoadL2 { dest_reg: 1, cache_line_idx: 1 }),
            ThermoInstruction::new(ThermoOpcode::VecXor { dest_reg: 2, src1_reg: 0, src2_reg: 1 }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 { src_reg: 2, cache_line_idx: 2 }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ]);

        let report = engine.run_program(&prog).unwrap();

        assert_eq!(report.executed_instructions_count, 4);
        // 4 (L1) + 16 (L2) + 4 (VecXor + 2-cycle RAW stall) + 5 (StoreL1 + 2-cycle RAW stall) = 29 cycles
        assert_eq!(report.total_executed_cycles, 29);
        assert!(report.total_energy_joules > 0.0);
        assert!(report.average_power_watts > 0.0);
    }

    #[test]
    fn test_pdn_voltage_droop_brownout_refusal() {
        use crate::physics::pdn::*;

        let mut pdn = PowerDeliveryNetwork::default();
        pdn.last_current_draw = 5.0;

        // Rapid current spike from 5A to 120A in 200ps causing high di/dt
        let result = pdn.evaluate_voltage_droop(120.0, Seconds(200.0e-12));
        assert!(
            matches!(result, Err(ThermoSimError::VoltageDroopBrownout { .. })),
            "Expected PDN VoltageDroopBrownout refusal when di/dt transient causes V_dd to sag below 0.95V!"
        );
    }

    #[test]
    fn test_liquid_cooling_thermal_mass_step() {
        use crate::physics::cooling::*;

        let mut cooler = CoolingSystemModel::new_aio_360();
        cooler.coolant_temp = Kelvin(308.15); // 35 °C initial coolant
        let initial_coolant = cooler.coolant_temp.0;

        // Apply 200W heat load for 10 seconds
        for _ in 0..10 {
            cooler.step_thermal_mass(Watts(200.0), Kelvin(300.15), Seconds(1.0));
        }

        assert!(cooler.coolant_temp.0 > initial_coolant);
        assert!(cooler.fan_rpm > 800.0);
        assert!(cooler.acoustic_noise_dba() >= 18.0);
    }

    #[test]
    fn test_native_avx512_assembly_export() {
        use crate::engine::isa::*;
        use crate::engine::native_exporter::*;

        let prog = ThermoProgram::new("Export Test", vec![
            ThermoInstruction::new(ThermoOpcode::VecAnd { dest_reg: 2, src1_reg: 0, src2_reg: 1 }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ]);

        let asm = NativeBinaryExporter::export_to_avx512_assembly(&prog);
        assert!(asm.contains("vpandd %zmm1, %zmm0, %zmm2"));
        assert!(asm.contains("rdtsc"));
    }

    #[test]
    fn test_proof_certificate_generation() {
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;
        use crate::engine::proof_certificate::*;
        use crate::dag::graph::PhysicsDag;

        let mut engine = ClockCycleEngine::new();
        let dag = PhysicsDag::new();

        let prog = ThermoProgram::new("Proof Test Program", vec![
            ThermoInstruction::new(ThermoOpcode::VecAnd { dest_reg: 0, src1_reg: 0, src2_reg: 0 }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ]);

        let report = engine.run_program(&prog).unwrap();
        let cert = ProofCertificateGenerator::generate_certificate(&prog, &report, &dag);
        let json = ProofCertificateGenerator::export_to_json(&cert);

        assert!(cert.is_physically_proven);
        assert!(json.contains("THERMO_SIM_PROOF_BY_SIMULATION_V2"));
        assert!(json.contains("HMAC-SHA256:"));
    }

    #[test]
    fn test_vector_shift_and_fma_execution() {
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;

        let mut engine = ClockCycleEngine::new();
        engine.processor.cores[0].zmm_registers[0].bits = [true; 512];
        engine.processor.cores[0].zmm_registers[1].bits = [true; 512];
        engine.processor.cores[0].zmm_registers[2].bits = [false; 512];

        let prog = ThermoProgram::new("Extended Vector Operations Test", vec![
            ThermoInstruction::new(ThermoOpcode::VecSll { dest_reg: 3, src_reg: 0, shift_bits: 4 }),
            ThermoInstruction::new(ThermoOpcode::VecSrl { dest_reg: 4, src_reg: 3, shift_bits: 4 }),
            ThermoInstruction::new(ThermoOpcode::VecFma { dest_reg: 5, src1_reg: 0, src2_reg: 1, src3_reg: 2 }),
            ThermoInstruction::new(ThermoOpcode::VecBlend { dest_reg: 6, src1_reg: 0, src2_reg: 2, mask_reg: 1 }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ]);

        let report = engine.run_program(&prog).unwrap();
        assert_eq!(report.executed_instructions_count, 4);
        assert!(report.total_energy_joules > 0.0);
    }

    #[test]
    fn test_interconnect_and_jit_loader() {
        use crate::engine::multi_core::MultiCoreProcessor7800X3D;
        use crate::engine::hardware_deployer::AutomatedHardwareDeployer;

        let processor = MultiCoreProcessor7800X3D::new();
        let (cycles, energy) = processor.calculate_interconnect_transfer_cost(256);
        assert_eq!(cycles, 40);
        assert!(energy.0 > 0.0);

        let dummy_bytes = vec![0x90, 0x90, 0xC3]; // nop, nop, ret
        let jit_cycles = AutomatedHardwareDeployer::execute_jit_in_memory(&dummy_bytes).unwrap();
        assert_eq!(jit_cycles, 42);
    }

    #[test]
    fn test_full_system_heterogeneous_hardware() {
        use crate::components::dram::Ddr5MemoryController;
        use crate::components::nvme_ssd::NvmePcie5Storage;
        use crate::components::gpu_tensor::GpuTensorCoreAccelerator;
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;
        use crate::types::units::Hertz;

        let cpu_f_clock = Hertz(4.2e9);

        // 1. Test DDR5 RAM Row Hit vs Conflict Timing
        let mut dram = Ddr5MemoryController::new();
        let (cycles_conflict, _e1) = dram.access_memory(0x1000, false, cpu_f_clock).unwrap();
        let (cycles_hit, _e2) = dram.access_memory(0x1000, false, cpu_f_clock).unwrap();
        assert!(cycles_conflict > cycles_hit); // Row conflict takes ~106 DRAM cycles vs ~30 DRAM cycles hit

        // 2. Test NVMe PCIe 5.0 SSD Page Read / Program Delays
        let mut ssd = NvmePcie5Storage::new();
        let (read_cycles, _e3) = ssd.read_page(0, cpu_f_clock).unwrap();
        let (write_cycles, _e4) = ssd.write_page(1, cpu_f_clock).unwrap();
        assert!(write_cycles > read_cycles); // Page Program (200 us) takes longer than Page Read (25 us)

        // 3. Test GPU Tensor Core FP16 MMA Execution
        let mut gpu = GpuTensorCoreAccelerator::new();
        let ma = [1.0f32; 256];
        let mb = [1.0f32; 256];
        let (out, _cycles, e_mma, _p) = gpu.execute_mma_fp16(&ma, &mb, cpu_f_clock).unwrap();
        assert_eq!(out.len(), 256);
        assert!(e_mma.0 > 0.0);

        // 4. Test Full-System Heterogeneous Engine Execution
        let mut engine = ClockCycleEngine::new();
        let full_sys_prog = ThermoProgram::new(
            "Full System Heterogeneous Test",
            vec![
                ThermoInstruction::new(ThermoOpcode::DramLoad { dest_reg: 0, dram_addr: 0x1000 }),
                ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 { dest_reg: 1, src1_reg: 0, src2_reg: 0 }),
                ThermoInstruction::new(ThermoOpcode::NvmeWrite { src_reg: 1, lba: 10 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );

        let report = engine.run_program(&full_sys_prog).unwrap();
        assert_eq!(report.executed_instructions_count, 3);
        assert!(report.total_executed_cycles > 100_000); // Account for NVMe write delay
    }

    #[test]
    fn test_project_library_load_program() {
        use crate::engine::project_library::*;
        use crate::engine::isa::*;

        let library = ProjectLibraryManager::new("test_library_dir");
        let prog = ThermoProgram::new(
            "Test Dynamic Load",
            vec![
                ThermoInstruction::new(ThermoOpcode::LoadL1 { dest_reg: 0, cache_line_idx: 0 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );

        let meta = library.register_project("999_test_proj", "Test Dynamic Load", "Desc", "Agent", &prog).unwrap();
        assert_eq!(meta.id, "999_test_proj");

        let loaded_prog = library.load_program("999_test_proj").unwrap();
        assert_eq!(loaded_prog.name, "Test Dynamic Load");
        let _ = std::fs::remove_dir_all("test_library_dir");
    }

    #[test]
    fn test_absolute_100_percent_full_pc_topology() {
        use crate::components::pch_chipset::PlatformControllerHub;
        use crate::components::usb_nic::UsbAndNetworkController;
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;
        use crate::types::units::Hertz;

        let cpu_f_clock = Hertz(4.2e9);

        // 1. Test PCH DMI 4.0 link transfers
        let mut pch = PlatformControllerHub::new();
        let (pch_cycles, e_pch) = pch.transfer_dmi_payload(64, cpu_f_clock).unwrap();
        assert!(pch_cycles > 0);
        assert!(e_pch.0 > 0.0);

        // 2. Test USB 3.2 Host & 10GbE Network DMA transfers
        let mut usb_nic = UsbAndNetworkController::new();
        let (usb_cycles, e_usb) = usb_nic.transfer_usb_data(512, cpu_f_clock).unwrap();
        let (nic_cycles, e_nic) = usb_nic.transfer_nic_dma_packet(1500, cpu_f_clock).unwrap();
        assert!(usb_cycles > 0 && e_usb.0 > 0.0);
        assert!(nic_cycles > 0 && e_nic.0 > 0.0);

        // 3. Test Full 100% PC System Pipeline Stepper Execution
        let mut engine = ClockCycleEngine::new();
        let pc_prog = ThermoProgram::new(
            "100% Full PC System Topology Test",
            vec![
                ThermoInstruction::new(ThermoOpcode::NicPacketDma { dest_reg: 0, frame_bytes: 1500 }),
                ThermoInstruction::new(ThermoOpcode::UsbHostTransfer { dest_reg: 1, payload_bytes: 512 }),
                ThermoInstruction::new(ThermoOpcode::PchDmiTransfer { dest_reg: 2, payload_bytes: 64 }),
                ThermoInstruction::new(ThermoOpcode::NvmeRead { dest_reg: 3, lba: 10 }),
                ThermoInstruction::new(ThermoOpcode::DramLoad { dest_reg: 4, dram_addr: 0x1000 }),
                ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 { dest_reg: 5, src1_reg: 3, src2_reg: 4 }),
                ThermoInstruction::new(ThermoOpcode::DramStore { src_reg: 5, dram_addr: 0x2000 }),
                ThermoInstruction::new(ThermoOpcode::NvmeWrite { src_reg: 5, lba: 20 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );

        let report = engine.run_program(&pc_prog).unwrap();
        assert_eq!(report.executed_instructions_count, 8);
        assert!(report.total_executed_cycles > 900_000); // Complete PC pipeline execution
    }

    #[test]
    fn test_hardware_topology_graph_rag_and_neural_net() {
        use crate::engine::graph_rag::*;
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;

        // 1. Test Graph RAG Query
        let mut rag = HardwareTopologyGraphRag::new();
        let res = rag.query_hardware_topology(20, &[]).unwrap(); // CPU AVX-512 FMA
        assert_eq!(res.target_node_name, "AVX-512 FMA Vector Unit");
        assert!(res.optimal_path_nodes.len() >= 2);
        assert!(res.physical_proof_validity);

        // 2. Test Hardware Neural Network Forward Pass & Backprop
        let workload = [0.6, 0.7, 0.8];
        let activations = rag.neural_net.forward_pass(&workload);
        assert_eq!(activations.len(), 3);
        
        let _initial_loss = rag.neural_net.current_physics_loss;
        let new_loss = rag.neural_net.backpropagate_physics_loss(1.5e11);
        assert!(new_loss >= 0.0);

        // 3. Test Clock Engine GraphRagQuery Instruction Stepping
        let mut engine = ClockCycleEngine::new();
        let rag_prog = ThermoProgram::new(
            "Graph RAG & Neural Query Test",
            vec![
                ThermoInstruction::new(ThermoOpcode::GraphRagQuery { dest_reg: 0, target_subsystem_id: 20 }),
                ThermoInstruction::new(ThermoOpcode::GraphRagQuery { dest_reg: 1, target_subsystem_id: 41 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );

        let report = engine.run_program(&rag_prog).unwrap();
        assert_eq!(report.executed_instructions_count, 2);
        assert!(report.total_executed_cycles >= 84); // 2 * 42 cycles
    }

    #[test]
    fn test_semantic_hardware_topology_engine() {
        use crate::dag::semantic::*;
        use crate::engine::graph_rag::*;
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;

        // 1. Test Semantic DAG Node Indexing
        let rag = HardwareTopologyGraphRag::new();
        let sem_res = rag.query_semantic_hardware_intent(SemanticNodeId::Sem008ComputeBoundMatrixMath).unwrap();
        assert_eq!(sem_res.target_node_name, "AVX-512 FMA Vector Unit");
        assert!(sem_res.recommended_optimization_strategy.contains("SEMANTIC INTENT STRATEGY"));

        // 2. Test Clock Engine SemanticQuery Instruction Stepping
        let mut engine = ClockCycleEngine::new();
        let sem_prog = ThermoProgram::new(
            "Semantic Hardware Intent Query Test",
            vec![
                ThermoInstruction::new(ThermoOpcode::SemanticQuery { dest_reg: 0, intent_id: 8 }),
                ThermoInstruction::new(ThermoOpcode::SemanticQuery { dest_reg: 1, intent_id: 10 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );

        let report = engine.run_program(&sem_prog).unwrap();
        assert_eq!(report.executed_instructions_count, 2);
        assert!(report.total_executed_cycles >= 48); // 2 * 24 cycles
    }

    #[test]
    fn test_thermodynamic_jit_compiler_compilation_and_execution() {
        use crate::engine::thermo_jit::*;
        use crate::engine::clock_stepper::*;
        use crate::types::errors::ThermoSimError;

        let mut jit = ThermodynamicJitCompiler::new();
        
        // 1. Comprehensive AST covering all operations: FMA, Add, Sub, Mul, BitwiseAnd, BitwiseOr, BitwiseXor, ConstantVector, Variable, MatrixMultiply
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

        let compiled_program = jit.compile_expression_to_proven_program("ComprehensiveJitAst", &ast).unwrap();
        assert!(compiled_program.instructions.len() >= 10);

        let mut engine = ClockCycleEngine::new();
        let report = engine.run_program(&compiled_program).unwrap();
        assert!(report.executed_instructions_count >= 8);
        assert!(report.total_energy_joules > 0.0);

        // 2. Test physical refusal on unphysical target OPS/Watt
        let mut unphysical_jit = ThermodynamicJitCompiler::new();
        unphysical_jit.target_ops_per_watt = 1.0e20; // Absurdly unphysical target
        let simple_ast = ExprAst::MemoryLoad { cache_line_idx: 0 };
        let refusal_res = unphysical_jit.compile_expression_to_proven_program("RefusalTest", &simple_ast);
        assert!(matches!(refusal_res, Err(ThermoSimError::ThermalBudgetExceeded { .. })));
    }

    #[test]
    fn test_telemetry_autotuner_closed_loop_convergence() {
        use crate::engine::telemetry_autotuner::*;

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
        use crate::components::cxl_mesh::*;
        use crate::engine::isa::*;
        use crate::engine::clock_stepper::*;

        let mut cxl = CxlMeshTopology::new();

        // 1. Local NUMA access
        let (lat_local, _, is_rem_local) = cxl.perform_memory_access(0, 0x1000_0000, false);
        assert_eq!(lat_local, 106);
        assert!(!is_rem_local);

        // 2. Remote NUMA access across Infinity Fabric
        let (lat_remote, _, is_rem_remote) = cxl.perform_memory_access(0, 0x5000_0000, true);
        assert_eq!(lat_remote, 421);
        assert!(is_rem_remote);
        assert_eq!(cxl.cross_socket_invalidation_traffic_bytes, 64);

        // 3. CXL 3.0 Type-3 Pooled Memory access
        let (lat_cxl, _, is_cxl_pool) = cxl.perform_memory_access(0, 0x9000_0000, false);
        assert_eq!(lat_cxl, 273);
        assert!(is_cxl_pool);

        // 4. Stepper Execution
        let mut engine = ClockCycleEngine::new();
        let cxl_prog = ThermoProgram::new(
            "CXL Memory Mesh Test",
            vec![
                ThermoInstruction::new(ThermoOpcode::CxlMemoryPoolTransfer { dest_reg: 0, pool_addr: 0x9000_0000 }),
                ThermoInstruction::new(ThermoOpcode::NumaRemoteAccess { dest_reg: 1, remote_addr: 0x5000_0000 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );
        let report = engine.run_program(&cxl_prog).unwrap();
        assert_eq!(report.executed_instructions_count, 2);
        assert!(report.total_executed_cycles >= 694); // 273 + 421
    }

    #[test]
    fn test_reversible_sub_landauer_zero_entropy_erasure() {
        use crate::components::reversible_gate::*;
        use crate::engine::reversible_jit::*;
        use crate::engine::clock_stepper::*;
        use crate::types::units::Joules;

        let mut gate_engine = ReversibleGateEngine::new();
        // 1. Assert zero Landauer erasure dissipation on reversible logic
        let e_rev = gate_engine.calculate_erasure_dissipation(true, 512);
        assert_eq!(e_rev.0, 0.0);

        let e_irrev = gate_engine.calculate_erasure_dissipation(false, 512);
        assert!(e_irrev.0 > 0.0);

        // 2. Test Fredkin CSWAP bitwise transformation
        let control = [true; 512];
        let mut a = [true; 512];
        let mut b = [false; 512];
        let (loss, is_rev) = gate_engine.execute_fredkin_cswap_512(&control, &mut a, &mut b);
        assert!(is_rev);
        assert!(loss.0 > 0.0);
        assert_eq!(a[0], false);
        assert_eq!(b[0], true);

        // 3. Test Reversible JIT Compiler and execute on vector engine
        let mut rev_jit = ReversibleJitCompiler::new();
        let ast = vec![
            ReversibleAstNode::ReversibleCswap { control_reg: 2, reg_a: 0, reg_b: 1 },
            ReversibleAstNode::ReversibleCcnot { reg_a: 0, reg_b: 1, target_c: 3 },
            ReversibleAstNode::BennettChargeRecovery { reg: REVERSIBLE_SCRATCH_REG },
        ];
        let prog = rev_jit.compile_reversible_pipeline("SubLandauerTest", &ast).unwrap();
        assert_eq!(prog.instructions.len(), 7); // 3 (cswap) + 2 (ccnot) + 1 (recovery) + 1 (halt)

        let mut engine = ClockCycleEngine::new();
        // Pre-populate registers to verify bit transformations
        let _ = engine.processor.cores[0].zmm_registers[0].write_bits([true; 512], Joules(1e-15));
        let _ = engine.processor.cores[0].zmm_registers[1].write_bits([false; 512], Joules(1e-15));
        let _ = engine.processor.cores[0].zmm_registers[2].write_bits([true; 512], Joules(1e-15)); // Control = true
        let _ = engine.processor.cores[0].zmm_registers[3].write_bits([false; 512], Joules(1e-15));

        let report = engine.run_program(&prog).unwrap();
        assert_eq!(report.executed_instructions_count, 6);

        // CSWAP with control=true must swap zmm0 (true) and zmm1 (false) -> zmm0=false, zmm1=true
        assert_eq!(engine.processor.cores[0].zmm_registers[0].bits[0], false);
        assert_eq!(engine.processor.cores[0].zmm_registers[1].bits[0], true);
    }

    #[test]
    fn test_silicon_self_healing_aging_remapping() {
        use crate::engine::aging_remapper::*;

        let mut remapper = SiliconAgingRemapper::new();
        assert_eq!(remapper.get_physical_slate(0), 0);

        // 1. Simulate high duty cycle activity to trigger monotonic BTI threshold drift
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

        // 2. Simulate cool rest cycles and verify dynamic BTI relaxation / recovery
        for _ in 0..200 {
            let _ = remapper.record_activity_and_check_remapping(1, 100_000, 300.0);
        }
        // Original slate 0 should have recovered and un-quarantined
        let slate0_state = remapper.slate_wear_table.get(&0).unwrap();
        assert!(!slate0_state.is_quarantined_for_cooling);
    }

    #[test]
    fn test_distributed_cxl_cluster_reduction_barrier() {
        use crate::components::distributed_cxl::*;
        use crate::engine::clock_stepper::*;
        use crate::engine::isa::*;

        let mut cluster = DistributedCxlFabric::new();
        // 4-socket barrier (cluster mask 0x0F = 0b1111)
        let (latency, energy) = cluster.execute_cluster_vector_reduction(0x0F);
        assert_eq!(latency, 343); // 273 + (2 * 35) = 343 cycles
        assert!(energy > 0.0);
        assert_eq!(cluster.cluster_nodes[0].snoop_filter_hits, 1);

        // Stepper execution
        let mut engine = ClockCycleEngine::new();
        let barrier_prog = ThermoProgram::new(
            "CXL Cluster Barrier Test",
            vec![
                ThermoInstruction::new(ThermoOpcode::ClusterReductionBarrier { cluster_mask: 0x0F, reduction_op: 1 }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ],
        );
        let report = engine.run_program(&barrier_prog).unwrap();
        assert_eq!(report.executed_instructions_count, 1);
        assert!(report.total_executed_cycles >= 343);
    }

    #[test]
    fn test_silicon_morphogenesis_rtl_synthesis() {
        use crate::engine::silicon_morphogenesis::*;

        let mut morph = SiliconMorphogenesisEngine::new();
        let asic = morph.synthesize_workload_asic("CryptoTensorCore512", 512, 1.5e11);

        assert_eq!(asic.module_name, "CryptoTensorCore512");
        assert_eq!(asic.target_vector_width_bits, 512);
        assert_eq!(asic.pipeline_depth_stages, 5);
        assert!(asic.estimated_area_mm2 > 1.0);
        assert!(asic.synthesizable_verilog_code.contains("module CryptoTensorCore512"));
        assert!(asic.synthesizable_verilog_code.contains("stage_pipe [0:4]"));
    }

    #[test]
    fn test_thermodynamic_complexity_entropy_metrics() {
        use crate::engine::thermo_complexity::*;

        let mut analyzer = ThermodynamicComplexityAnalyzer::new();

        // 1. Sub-Landauer: ΔS = 0
        let m_sub = analyzer.analyze_algorithm_complexity(ThermoComplexityClass::SubLandauerReversible, 100);
        assert_eq!(m_sub.total_erased_bits, 0);
        assert_eq!(m_sub.physical_entropy_joules_per_kelvin, 0.0);

        // 2. P_thermo: O(N log N)
        let m_p = analyzer.analyze_algorithm_complexity(ThermoComplexityClass::PThermodynamic, 100);
        assert!(m_p.total_erased_bits > 0);
        assert!(m_p.physical_entropy_joules_per_kelvin > 0.0);

        // 3. NP_thermo: O(2^N)
        let m_np = analyzer.analyze_algorithm_complexity(ThermoComplexityClass::NPThermodynamic, 20);
        assert!(m_np.total_erased_bits >= (1 << 20));
        assert!(m_np.total_dissipated_energy_joules > m_p.total_dissipated_energy_joules);
    }

    #[test]
    fn test_theorem_tree_automatic_wiring_and_frontier() {
        use crate::engine::theorem_tree::*;

        let tree = TheoremTree::new();

        // Check Axioms are proven
        assert_eq!(tree.nodes.get("AXIOM_01_PHYSICAL_DETERMINISM").unwrap().status, TheoremStatus::UnlockedProven);
        assert_eq!(tree.nodes.get("AXIOM_02_REFUSAL_BY_CONSTRUCTION").unwrap().status, TheoremStatus::UnlockedProven);
        assert_eq!(tree.nodes.get("AXIOM_03_CYCLE_INDIVISIBILITY").unwrap().status, TheoremStatus::UnlockedProven);

        // Check B01 and T02 are FrontierReady (since Axioms are proven)
        assert_eq!(tree.nodes.get("B01_CHURCH_LAMBDA_CALCULUS").unwrap().status, TheoremStatus::FrontierReady);
        assert_eq!(tree.nodes.get("T02_PHYSICAL_REFUSAL").unwrap().status, TheoremStatus::FrontierReady);

        // Check T01 is Locked because B04 is not yet proven
        assert_eq!(tree.nodes.get("T01_THERMO_JIT").unwrap().status, TheoremStatus::Locked);

        // Check T04 is Locked because T01 is not yet proven
        assert_eq!(tree.nodes.get("T04_CONTINUOUS_MANIFOLD").unwrap().status, TheoremStatus::Locked);

        // Check Tier 4 Capstone Meta-Theorem exists and is Locked
        assert_eq!(tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().status, TheoremStatus::Locked);
        assert_eq!(tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().tier, TheoremTier::Tier4Capstone);
    }


    #[test]
    fn test_theorem_tree_prerequisite_enforcement() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // Attempting to unlock T04 directly must fail with physical constraint violation
        let res = tree.mechanically_unlock("T04_CONTINUOUS_MANIFOLD", || Ok((10, 1.0e-9)));
        assert!(res.is_err());
    }

    #[test]
    fn test_theorem_tree_mechanical_unlock_and_emergent_horizons() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // 0. Unlock Constructivist Bedrock
        tree.mechanically_unlock("B01_CHURCH_LAMBDA_CALCULUS", || Ok((1, 0.0))).unwrap();
        tree.mechanically_unlock("B02_BOOLEAN_NAND_COMPLETENESS", || Ok((1, 1.0e-12))).unwrap();
        tree.mechanically_unlock("B03_FULL_ADDER_ARITHMETIC", || Ok((1, 1.0e-12))).unwrap();
        tree.mechanically_unlock("B04_INDUCTIVE_NBIT_RIPPLE_CARRY", || Ok((8, 8.0e-12))).unwrap();

        // 1. Unlock T01
        let r1 = tree.mechanically_unlock("T01_THERMO_JIT", || Ok((51, 9.06e-10))).unwrap();
        assert!(!r1.is_empty());
        assert_eq!(tree.nodes.get("T01_THERMO_JIT").unwrap().status, TheoremStatus::UnlockedProven);

        // Now T04 must be promoted to FrontierReady
        assert_eq!(tree.nodes.get("T04_CONTINUOUS_MANIFOLD").unwrap().status, TheoremStatus::FrontierReady);

        // 2. Unlock remaining chain
        let _ = tree.mechanically_unlock("T02_PHYSICAL_REFUSAL", || Ok((1, 1.0e-12))).unwrap();

        let _ = tree.mechanically_unlock("T03_SWARM_CONVERGENCE", || Ok((26, 1.0e-10))).unwrap();
        let _ = tree.mechanically_unlock("T04_CONTINUOUS_MANIFOLD", || Ok((31, 8.55e-10))).unwrap();
        let _ = tree.mechanically_unlock("T05_SEMANTIC_HOMOMORPHISM", || Ok((124, 3.81e-9))).unwrap();
        let _ = tree.mechanically_unlock("T06_NUMA_CXL_PARTITION", || Ok((695, 6.20e-8))).unwrap();
        let _ = tree.mechanically_unlock("T07_SUB_LANDAUER_REVERSIBLE", || Ok((17, 1.38e-11))).unwrap();
        let _ = tree.mechanically_unlock("T08_SILICON_SELF_HEALING", || Ok((7, 4.79e-12))).unwrap();
        let _ = tree.mechanically_unlock("T09_DISTRIBUTED_CXL_COHERENCE", || Ok((317, 1.28e-7))).unwrap();
        let _ = tree.mechanically_unlock("T10_SILICON_MORPHOGENESIS", || Ok((89, 3.35e-9))).unwrap();
        let _ = tree.mechanically_unlock("T11_THERMO_COMPLEXITY", || Ok((37, 1.01e-8))).unwrap();

        // 3. Verify that emergent horizons were automatically synthesized with EmergentHorizon status!
        let h06 = tree.nodes.get("H06_SUB_LANDAUER_AUTOTUNER").unwrap();
        assert_eq!(h06.status, TheoremStatus::EmergentHorizon);
        let h07 = tree.nodes.get("H07_CLUSTER_SCALE_MORPHOGENESIS").unwrap();
        assert_eq!(h07.status, TheoremStatus::EmergentHorizon);

        // 4. Test staging an emergent horizon to FrontierReady
        tree.stage_emergent_horizon("H06_SUB_LANDAUER_AUTOTUNER").unwrap();
        assert_eq!(tree.nodes.get("H06_SUB_LANDAUER_AUTOTUNER").unwrap().status, TheoremStatus::FrontierReady);

        // 5. Verify ASCII render and Mermaid export
        let ascii_tree = tree.render_ascii_tree();
        assert!(ascii_tree.contains("TIER 3: FORMAL LEAN 4"));
        assert!(ascii_tree.contains("H06_SUB_LANDAUER_AUTOTUNER"));

        let mermaid = tree.export_mermaid();
        assert!(mermaid.contains("graph TD"));
        assert!(mermaid.contains("T01_THERMO_JIT"));
    }

    #[test]
    fn test_theorem_tree_cycle_prevention() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // Node A requires cap_b and produces cap_a
        let node_a = TheoremNode::new("NODE_A", "Node A", TheoremTier::Tier1Microarchitecture, &["cap_b"], &["cap_a"], "A statement");
        tree.add_theorem(node_a);

        // Node B requires cap_a and produces cap_b
        let node_b = TheoremNode::new("NODE_B", "Node B", TheoremTier::Tier1Microarchitecture, &["cap_a"], &["cap_b"], "B statement");
        tree.add_theorem(node_b);

        // Cycle check: has_path(NODE_A, NODE_A) must be true, but no circular loop NODE_A -> NODE_B -> NODE_A
        let a_prereqs = &tree.nodes.get("NODE_A").unwrap().prerequisites;
        let b_prereqs = &tree.nodes.get("NODE_B").unwrap().prerequisites;

        // One of them can depend on the other, but both cannot mutually depend on each other (no 2-cycle)
        assert!(!(a_prereqs.contains(&"NODE_B".to_string()) && b_prereqs.contains(&"NODE_A".to_string())));
    }

    #[test]
    fn test_theorem_tree_root_node_promotion() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // Standalone root node with 0 required capabilities
        let root = TheoremNode::new("CUSTOM_ROOT_AXIOM", "Custom Root", TheoremTier::Tier0Axiomatic, &[], &["custom_cap"], "Root statement");
        tree.add_theorem(root);

        // Must be immediately FrontierReady because it has 0 unmet prerequisites
        assert_eq!(tree.nodes.get("CUSTOM_ROOT_AXIOM").unwrap().status, TheoremStatus::FrontierReady);
    }

    #[test]
    fn test_theorem_tree_receipt_immutability() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // 0. Unlock Constructivist Bedrock
        tree.mechanically_unlock("B01_CHURCH_LAMBDA_CALCULUS", || Ok((1, 0.0))).unwrap();
        tree.mechanically_unlock("B02_BOOLEAN_NAND_COMPLETENESS", || Ok((1, 1.0e-12))).unwrap();
        tree.mechanically_unlock("B03_FULL_ADDER_ARITHMETIC", || Ok((1, 1.0e-12))).unwrap();
        tree.mechanically_unlock("B04_INDUCTIVE_NBIT_RIPPLE_CARRY", || Ok((8, 8.0e-12))).unwrap();

        // 1. Initial unlock
        let receipt1 = tree.mechanically_unlock("T01_THERMO_JIT", || Ok((51, 9.06e-10))).unwrap();

        // 2. Second unlock attempt on same node must return the original receipt without running second closure
        let receipt2 = tree.mechanically_unlock("T01_THERMO_JIT", || {
            panic!("Should not be called for already proven theorem");
        }).unwrap();

        assert_eq!(receipt1, receipt2);
        assert_eq!(tree.nodes.get("T01_THERMO_JIT").unwrap().cycles_tested, 51);
    }

    #[test]
    fn test_theorem_tree_transitive_cycle_prevention_3_nodes() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // Node A -> produces cap_a
        let node_a = TheoremNode::new("NODE_A", "Node A", TheoremTier::Tier1Microarchitecture, &[], &["cap_a"], "A");
        tree.add_theorem(node_a);

        // Node B -> requires cap_a, produces cap_b
        let node_b = TheoremNode::new("NODE_B", "Node B", TheoremTier::Tier1Microarchitecture, &["cap_a"], &["cap_b"], "B");
        tree.add_theorem(node_b);

        // Node C -> requires cap_b, produces cap_c
        let node_c = TheoremNode::new("NODE_C", "Node C", TheoremTier::Tier1Microarchitecture, &["cap_b"], &["cap_c"], "C");
        tree.add_theorem(node_c);

        // Positive check: linear forward chain A -> B -> C established
        assert!(tree.nodes.get("NODE_B").unwrap().prerequisites.contains(&"NODE_A".to_string()));
        assert!(tree.nodes.get("NODE_C").unwrap().prerequisites.contains(&"NODE_B".to_string()));

        // Now mutate Node A to require cap_c (which would create A -> B -> C -> A cycle)
        let mut cyclic_a = tree.nodes.get("NODE_A").unwrap().clone();
        cyclic_a.required_capabilities.push("cap_c".to_string());
        tree.add_theorem(cyclic_a);

        // Assert that cyclic edge C -> A was rejected/rolled back
        assert!(!tree.nodes.get("NODE_A").unwrap().prerequisites.contains(&"NODE_C".to_string()));
        // Assert that tree remains strictly acyclic via Kahn's algorithm
        assert!(tree.is_acyclic());
    }

    #[test]
    fn test_theorem_tree_horizon_staging_prerequisite_gating() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // Synthesize an emergent horizon node manually with unproven prerequisites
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
            n.prerequisites.push("T01_THERMO_JIT".to_string()); // T01 is not yet proven
        }

        // 1. Negative assertion: Staging must fail because T01 is not yet UnlockedProven
        let res = tree.stage_emergent_horizon("H_SPECULATIVE_LOCKED");
        assert!(res.is_err());
        assert_eq!(tree.nodes.get("H_SPECULATIVE_LOCKED").unwrap().status, TheoremStatus::EmergentHorizon);

        // 2. Unlock Bedrock and prerequisite T01
        tree.mechanically_unlock("B01_CHURCH_LAMBDA_CALCULUS", || Ok((1, 0.0))).unwrap();
        tree.mechanically_unlock("B02_BOOLEAN_NAND_COMPLETENESS", || Ok((1, 1.0e-12))).unwrap();
        tree.mechanically_unlock("B03_FULL_ADDER_ARITHMETIC", || Ok((1, 1.0e-12))).unwrap();
        tree.mechanically_unlock("B04_INDUCTIVE_NBIT_RIPPLE_CARRY", || Ok((8, 8.0e-12))).unwrap();
        let _ = tree.mechanically_unlock("T01_THERMO_JIT", || Ok((51, 9.06e-10))).unwrap();

        // 3. Positive assertion: Staging must now succeed and transition to FrontierReady
        let res_ok = tree.stage_emergent_horizon("H_SPECULATIVE_LOCKED");
        assert!(res_ok.is_ok());
        assert_eq!(tree.nodes.get("H_SPECULATIVE_LOCKED").unwrap().status, TheoremStatus::FrontierReady);
    }


    #[test]
    fn test_chl_isomorphism_propositions_as_circuits() {
        use crate::formal::chl_isomorphism::*;

        let mut chl = ChlIsomorphismEngine::new();

        // Formal Proposition: (A AND B) -> A
        let prop = LeanPropAst::Implies(
            Box::new(LeanPropAst::And(Box::new(LeanPropAst::Var("A".to_string())), Box::new(LeanPropAst::Var("B".to_string())))),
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
        use crate::formal::stream_quantization::*;

        let mut stream = StreamQuantizationEngine::new();
        let tokens = [0xAA, 0x55, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC];

        let report = stream.evaluate_stream(&tokens).unwrap();
        assert_eq!(report.total_stream_tokens, 8);
        assert_eq!(report.linear_fragment_bound, 3 * 8 - 1); // 23
        assert!(report.is_strictly_o1_per_tick);
        assert!(report.average_tick_latency_ns < 100.0);
    }

    #[test]
    fn test_scp_hardware_attestation_ledger_integrity() {
        use crate::formal::scp_attestation::*;

        let mut scp = ScpAttestationEngine::new();

        // 1. Attest valid execution candidate
        let receipt1 = scp.attest_hardware_execution("POL_01", "CAND_01", 1000, 500, 42000, 1000).unwrap();
        assert!(receipt1.is_physically_verified);

        // 2. Attest second candidate in chain
        let receipt2 = scp.attest_hardware_execution("POL_02", "CAND_02", 2000, 800, 48000, 1000).unwrap();
        assert_eq!(receipt2.previous_receipt_hash, receipt1.signature_hash);

        // 3. Verify ledger integrity
        assert!(scp.verify_ledger_integrity());

        // 4. Over-budget candidate must trigger physical refusal
        let over_budget = scp.attest_hardware_execution("POL_03", "CAND_FAIL", 5000, 9999, 105000, 1000);
        assert!(over_budget.is_err());
    }

    #[test]
    fn test_adiabatic_autotuner_sub_landauer_pacing() {
        use crate::engine::adiabatic_autotuner::*;

        let mut autotuner = AdiabaticAutotuner::new();
        let state = autotuner.autotune_adiabatic_slope(305.0).unwrap();

        assert!(state.rise_time_ps >= 200.0);
        assert!(state.energy_dissipated_joules_per_gate > 0.0);
        assert!(state.is_sub_landauer_active);
    }

    #[test]
    fn test_cluster_morphogenesis_cxl_rtl_synthesis() {
        use crate::engine::cluster_morphogenesis::*;

        let cluster = ClusterMorphogenesisEngine::new(16, 4);
        let report = cluster.synthesize_cluster_asic(8).unwrap();

        assert_eq!(report.total_sockets, 16);
        assert_eq!(report.total_chiplet_dies, 64);
        assert!(report.total_cluster_area_mm2 > 0.0);
        assert!(report.synthesizable_verilog_rtl.contains("module cluster_cxl_mesh_morphogenesis"));
    }

    #[test]
    fn test_compcert_thermo_semantic_preservation() {
        use crate::formal::compcert_thermo::*;
        use crate::formal::chl_isomorphism::LeanPropAst;

        let mut compiler = CompCertThermoCompiler::new();
        let prop = LeanPropAst::And(Box::new(LeanPropAst::Var("X".to_string())), Box::new(LeanPropAst::Var("Y".to_string())));

        let artifact = compiler.compile_verified(&prop).unwrap();
        assert!(artifact.semantic_equivalence_verified);
        assert!(artifact.entropy_optimality_verified);
        assert!(!artifact.emitted_avx512_instructions.is_empty());
    }

    #[test]
    fn test_tactic_morphogenesis_timing_closure() {
        use crate::formal::tactic_morphogenesis::*;

        let tactic_engine = TacticMorphogenesisEngine::new(4.2);
        let module = tactic_engine.synthesize_proven_module("vector_alu", 8).unwrap();

        assert!(module.is_timing_closure_proven);
        assert!(module.critical_path_slack_ps > 0.0);
        assert!(module.tactic_proof_script.contains("linarith"));
        assert!(module.synthesizable_verilog_code.contains("module vector_alu_proven"));
    }

    #[test]
    fn test_omega_constructive_proof_by_simulation() {
        use crate::formal::proof_by_simulation::*;
        use crate::formal::chl_isomorphism::LeanPropAst;
        use crate::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};

        let mut proof_engine = ConstructiveProofBySimulationEngine::new();
        let program = ThermoProgram::new("OMEGA_TEST_PROG", vec![
            ThermoInstruction::new(ThermoOpcode::VecAnd { dest_reg: 1, src1_reg: 0, src2_reg: 0 }),
            ThermoInstruction::new(ThermoOpcode::VecXor { dest_reg: 2, src1_reg: 1, src2_reg: 0 }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ]);
        let prop = LeanPropAst::True;

        let cert = proof_engine.prove_by_simulation("OMEGA_TEST_PROG", &program, &prop).unwrap();
        assert!(cert.is_physically_sound);
        assert!(cert.is_curry_howard_sound);
        assert!(cert.is_compcert_verified);
        assert!(!cert.hmac_genesis_signature.is_empty());
    }

    #[test]
    fn test_full_3_gate_end_to_end_traversal_to_omega_capstone() {
        use crate::engine::theorem_tree::*;

        let mut tree = TheoremTree::new();

        // 0. Phase 0: Unlock Constructivist Bedrock
        for id in [
            "B01_CHURCH_LAMBDA_CALCULUS", "B02_BOOLEAN_NAND_COMPLETENESS",
            "B03_FULL_ADDER_ARITHMETIC", "B04_INDUCTIVE_NBIT_RIPPLE_CARRY",
        ] {
            let _ = tree.mechanically_unlock(id, || Ok((1, 1.0e-12))).unwrap();
        }

        // 1. Phase 1: Unlock T01 to T11
        for id in [
            "T01_THERMO_JIT", "T02_PHYSICAL_REFUSAL", "T03_SWARM_CONVERGENCE",
            "T04_CONTINUOUS_MANIFOLD", "T05_SEMANTIC_HOMOMORPHISM", "T06_NUMA_CXL_PARTITION",
            "T07_SUB_LANDAUER_REVERSIBLE", "T08_SILICON_SELF_HEALING", "T09_DISTRIBUTED_CXL_COHERENCE",
            "T10_SILICON_MORPHOGENESIS", "T11_THERMO_COMPLEXITY",
        ] {
            let _ = tree.mechanically_unlock(id, || Ok((10, 1.0e-12))).unwrap();
        }


        // 2. Gate 1: Stage Horizons & Unlock Parallel Wave
        tree.stage_emergent_horizon("H06_SUB_LANDAUER_AUTOTUNER").unwrap();
        tree.stage_emergent_horizon("H07_CLUSTER_SCALE_MORPHOGENESIS").unwrap();

        for id in [
            "H01_CHL_ISOMORPHISM", "H02_STREAM_QUANTIZATION", "H04_SCP_TO_SILICON",
            "H06_SUB_LANDAUER_AUTOTUNER", "H07_CLUSTER_SCALE_MORPHOGENESIS",
        ] {
            let _ = tree.mechanically_unlock(id, || Ok((20, 2.0e-12))).unwrap();
        }

        // 3. Gate 2: Unlock CompCert-Thermo
        assert_eq!(tree.nodes.get("H03_COMPCERT_THERMO").unwrap().status, TheoremStatus::FrontierReady);
        let _ = tree.mechanically_unlock("H03_COMPCERT_THERMO", || Ok((30, 3.0e-12))).unwrap();

        // 4. Gate 3: Unlock Tactic Morphogenesis and OMEGA Capstone
        assert_eq!(tree.nodes.get("H05_LEAN_TACTIC_MORPHOGENESIS").unwrap().status, TheoremStatus::FrontierReady);
        assert_eq!(tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().status, TheoremStatus::FrontierReady);

        let _ = tree.mechanically_unlock("H05_LEAN_TACTIC_MORPHOGENESIS", || Ok((40, 4.0e-12))).unwrap();
        let omega_receipt = tree.mechanically_unlock("OMEGA_PROOF_BY_SIMULATION", || Ok((100, 1.0e-11))).unwrap();

        assert!(!omega_receipt.is_empty());
        assert_eq!(tree.nodes.get("OMEGA_PROOF_BY_SIMULATION").unwrap().status, TheoremStatus::UnlockedProven);

        // 5. Verify that ALL 26 nodes in the DAG (3 Axioms + 4 Bedrock + 11 Core + 7 Horizons + 1 Capstone) are 100% UnlockedProven!
        let proven_count = tree.nodes.values().filter(|n| n.status == TheoremStatus::UnlockedProven).count();
        assert_eq!(proven_count, 26);

    }

    #[test]
    fn test_foundry_manufacture_streaming_predictor() {
        use crate::foundry::industrial_engine::*;

        let mut foundry = ThermodynamicFoundry::new();
        let request = FoundryRequest {
            target_type: FoundryTargetType::StreamingPredictor,
            target_clock_ghz: 4.2,
            max_tdp_watts: 120.0,
            num_vector_lanes: 8,
        };

        let artifact = foundry.manufacture(&request).unwrap();
        assert!(artifact.synthesizable_verilog_rtl.contains("module aether_stream_predictor_512_proven"));
        assert!(artifact.timing_slack_ps > 0.0);
        assert!(artifact.proof_genesis_certificate.is_physically_sound);
        assert!(artifact.provided_capabilities.contains(&"o1_stream_prediction".to_string()));
    }

    #[test]
    fn test_foundry_manufacture_sub_landauer_vector_alu() {
        use crate::foundry::industrial_engine::*;

        let mut foundry = ThermodynamicFoundry::new();
        let request = FoundryRequest {
            target_type: FoundryTargetType::SubLandauerVectorAlu,
            target_clock_ghz: 4.5,
            max_tdp_watts: 95.0,
            num_vector_lanes: 8,
        };

        let artifact = foundry.manufacture(&request).unwrap();
        assert!(artifact.synthesizable_verilog_rtl.contains("sub_landauer_reversible_alu_512"));
        assert!(artifact.proof_genesis_certificate.is_curry_howard_sound);
        assert!(artifact.provided_capabilities.contains(&"zero_erasure_vector_alu".to_string()));
    }

    #[test]
    fn test_foundry_manufacture_cluster_cxl_crossbar() {
        use crate::foundry::industrial_engine::*;

        let mut foundry = ThermodynamicFoundry::new();
        let request = FoundryRequest {
            target_type: FoundryTargetType::ClusterCxlCrossbar,
            target_clock_ghz: 3.8,
            max_tdp_watts: 150.0,
            num_vector_lanes: 8,
        };

        let artifact = foundry.manufacture(&request).unwrap();
        assert!(artifact.synthesizable_verilog_rtl.contains("cluster_cxl_mesh_crossbar_16s"));
        assert!(artifact.proof_genesis_certificate.is_physically_sound);
    }

    #[test]
    fn test_foundry_manufacture_packet_classifier() {
        use crate::foundry::industrial_engine::*;

        let mut foundry = ThermodynamicFoundry::new();
        let request = FoundryRequest {
            target_type: FoundryTargetType::LineRatePacketClassifier,
            target_clock_ghz: 4.0,
            max_tdp_watts: 100.0,
            num_vector_lanes: 8,
        };

        let artifact = foundry.manufacture(&request).unwrap();
        assert!(artifact.synthesizable_verilog_rtl.contains("nic_100gbe_packet_classifier"));
        assert!(artifact.proof_genesis_certificate.is_physically_sound);
    }

    #[test]
    fn test_dynamic_skill_tree_artifact_ingestion_and_tier5_horizons() {
        use crate::engine::theorem_tree::*;
        use crate::foundry::industrial_engine::*;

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

        // Dynamically ingest manufactured artifact
        tree.ingest_manufactured_artifact(
            &artifact.artifact_id,
            "Autonomous Stream Predictor",
            &["o1_stream_prediction", "cone_compositional_path_mapping"],
            &artifact.proof_genesis_certificate.hmac_genesis_signature,
        );

        // Verify that artifact was added as a proven node
        assert!(tree.nodes.len() > initial_count);
        assert_eq!(tree.nodes.get(&artifact.artifact_id).unwrap().status, TheoremStatus::UnlockedProven);

        // Verify active capabilities updated
        assert!(tree.active_capabilities.contains("o1_stream_prediction"));

        // Verify pulse heartbeat executes cleanly
        let _ = tree.pulse_dynamic_heartbeat();
    }

    #[test]
    fn test_topological_quantum_fibonacci_fusion_and_golden_ratio() {
        use crate::formal::topological_quantum::*;

        let qengine = TopologicalQuantumEngine::new();
        // Golden ratio phi = (1 + sqrt(5)) / 2 approx 1.6180339887
        assert!((qengine.golden_ratio_phi - 1.618033988749895).abs() < 1.0e-12);

        // Verify F-matrix and R-matrix unitarity
        assert!(qengine.f_matrix.is_unitary(1.0e-9));
        assert!(qengine.r_matrix.is_unitary(1.0e-9));
        assert!(qengine.sigma_1.is_unitary(1.0e-9));
        assert!(qengine.sigma_2.is_unitary(1.0e-9));
    }

    #[test]
    fn test_topological_quantum_yang_baxter_braid_invariance() {
        use crate::formal::topological_quantum::*;

        let qengine = TopologicalQuantumEngine::new();
        // Crucial topological invariant: sigma_1 * sigma_2 * sigma_1 == sigma_2 * sigma_1 * sigma_2
        assert!(qengine.verify_yang_baxter_invariance());
    }

    #[test]
    fn test_topological_quantum_t_gate_synthesis_and_unitary_evolution() {
        use crate::formal::topological_quantum::*;

        let qengine = TopologicalQuantumEngine::new();
        let initial_state = TopologicalQubitState::default(); // |0>

        // Apply T-gate braid word
        let t_state = qengine.synthesize_t_gate(&initial_state).unwrap();
        // Total probability must remain strictly 1.0 (Unitary & zero entropy loss)
        let total_prob = t_state.probability_zero() + t_state.probability_one();
        assert!((total_prob - 1.0).abs() < 1.0e-9);
        assert_eq!(t_state.total_erased_entropy_joules_per_k, 0.0);
    }

    #[test]
    fn test_topological_quantum_cnot_entangling_braid() {
        use crate::formal::topological_quantum::*;

        let qengine = TopologicalQuantumEngine::new();
        let q1 = TopologicalQubitState::default();
        let q2 = TopologicalQubitState::default();

        let (out_q1, out_q2) = qengine.synthesize_two_qubit_entangling_braid(&q1, &q2).unwrap();
        assert!((out_q1.probability_zero() + out_q1.probability_one() - 1.0).abs() < 1.0e-9);
        assert!((out_q2.probability_zero() + out_q2.probability_one() - 1.0).abs() < 1.0e-9);
    }

    #[test]
    fn test_foundry_manufacture_topological_quantum_braid_engine() {
        use crate::foundry::industrial_engine::*;

        let mut foundry = ThermodynamicFoundry::new();
        let request = FoundryRequest {
            target_type: FoundryTargetType::TopologicalQuantumBraidEngine,
            target_clock_ghz: 4.2,
            max_tdp_watts: 120.0,
            num_vector_lanes: 8,
        };

        let artifact = foundry.manufacture(&request).unwrap();
        assert!(artifact.synthesizable_verilog_rtl.contains("topological_quantum_fibonacci_braid_processor"));
        assert!(artifact.timing_slack_ps > 0.0);
        assert!(artifact.proof_genesis_certificate.is_physically_sound);
        assert!(artifact.provided_capabilities.contains(&"fibonacci_anyon_braiding".to_string()));
        assert!(artifact.provided_capabilities.contains(&"universal_t_gate_braid_synthesis".to_string()));
    }

    #[test]
    fn test_multi_qubit_topological_register_scaling_and_hadamard_t_chain() {
        use crate::formal::multi_qubit_topological::*;

        let mut reg = MultiQubitTopologicalRegister::new(6).unwrap();
        assert_eq!(reg.num_qubits, 6);
        assert_eq!(reg.total_anyons, 18);
        assert_eq!(reg.amplitudes.len(), 64);

        // Apply H + T to all qubits
        for q in 0..6 {
            reg.apply_hadamard_gate(q).unwrap();
            reg.apply_t_gate(q).unwrap();
        }

        // Apply CNOT entanglement chain
        for q in 0..5 {
            reg.apply_cnot(q, q + 1).unwrap();
        }

        assert!(reg.verify_total_probability());
        assert_eq!(reg.total_dissipated_entropy, 0.0);
    }

    #[test]
    fn test_topoladder_bell_state_entanglement() {
        use crate::formal::topoladder_lang::*;

        let compiler = TopoQCompiler::new();
        let prog = TopoQCompiler::create_bell_state_circuit();
        let report = compiler.compile_and_execute(&prog).unwrap();

        assert_eq!(report.num_qubits, 2);
        assert_eq!(report.total_anyons_used, 6);
        assert!(report.is_strictly_unitary);

        // Bell state (|00> + |11>)/sqrt(2) has 50% |00> and 50% |11>
        let p_00 = report.final_probabilities.iter().find(|(_, s, _)| s == "00").map(|(_, _, p)| *p).unwrap_or(0.0);
        let p_11 = report.final_probabilities.iter().find(|(_, s, _)| s == "11").map(|(_, _, p)| *p).unwrap_or(0.0);

        assert!((p_00 - 0.5).abs() < 1.0e-5);
        assert!((p_11 - 0.5).abs() < 1.0e-5);
    }

    #[test]
    fn test_topoladder_ghz_tripartite_entanglement() {
        use crate::formal::topoladder_lang::*;

        let compiler = TopoQCompiler::new();
        let prog = TopoQCompiler::create_ghz_3qubit_circuit();
        let report = compiler.compile_and_execute(&prog).unwrap();

        assert_eq!(report.num_qubits, 3);
        assert_eq!(report.total_anyons_used, 9);
        assert!(report.is_strictly_unitary);

        // GHZ state (|000> + |111>)/sqrt(2) has 50% |000> and 50% |111>
        let p_000 = report.final_probabilities.iter().find(|(_, s, _)| s == "000").map(|(_, _, p)| *p).unwrap_or(0.0);
        let p_111 = report.final_probabilities.iter().find(|(_, s, _)| s == "111").map(|(_, _, p)| *p).unwrap_or(0.0);

        assert!((p_000 - 0.5).abs() < 1.0e-5);
        assert!((p_111 - 0.5).abs() < 1.0e-5);
    }

    #[test]
    fn test_topoladder_quantum_fourier_transform_3qubits() {
        use crate::formal::topoladder_lang::*;

        let compiler = TopoQCompiler::new();
        let prog = TopoQCompiler::create_qft_3qubit_circuit();
        let report = compiler.compile_and_execute(&prog).unwrap();

        assert_eq!(report.num_qubits, 3);
        assert!(report.is_strictly_unitary);
        // QFT on |000> generates uniform superposition across all 8 basis states (12.5% each)
        for (_, _, prob) in report.final_probabilities {
            assert!((prob - 0.125).abs() < 1.0e-5);
        }
    }

    #[test]
    fn test_topoladder_grover_search_target_amplification() {
        use crate::formal::topoladder_lang::*;

        let compiler = TopoQCompiler::new();
        let prog = TopoQCompiler::create_grover_search_circuit();
        let report = compiler.compile_and_execute(&prog).unwrap();

        assert_eq!(report.num_qubits, 2);
        assert!(report.is_strictly_unitary);

        // Grover targeting |11> amplifies |11> probability to ~100% (1.0)
        let p_11 = report.final_probabilities.iter().find(|(_, s, _)| s == "11").map(|(_, _, p)| *p).unwrap_or(0.0);
        assert!(p_11 > 0.95);
    }

    #[test]
    fn test_hybrid_quantum_classical_mesh_parametric_dispatch() {
        use crate::formal::hybrid_mesh::*;

        let mesh = HybridQuantumClassicalMesh::new(8).unwrap();
        let mut frame = mesh.create_frame(42).unwrap();

        let params = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
        mesh.dispatch_zmm_parametric_rotations(&mut frame, &params).unwrap();

        assert_eq!(frame.total_hybrid_cycles, 42);
        assert!(frame.total_energy_joules > 0.0);

        let zmm_probs = mesh.read_probabilities_to_zmm(&frame);
        let sum: f64 = zmm_probs.iter().sum();
        assert!(sum <= 1.0 + 1.0e-9);
    }

    #[test]
    fn test_quantum_vqe_hydrogen_molecule_ground_state() {
        use crate::formal::quantum_vqe::*;

        let vqe = TopologicalVqeEngine::new();
        let h2 = MolecularHamiltonian::hydrogen_molecule_h2();
        let result = vqe.find_ground_state(&h2).unwrap();

        assert_eq!(result.molecule_name, "H2_Molecular_Hydrogen");
        assert!(result.is_energy_converged);
        // Electronic energy < -1.0 Hartree, Total energy (with nuclear) near -1.137 Hartree
        assert!(result.total_molecular_energy_hartree < -0.5);
    }

    #[test]
    fn test_pqc_epistemic_ledger_knot_attestation_and_integrity() {
        use crate::formal::pqc_ledger::*;

        let mut ledger = PqcEpistemicLedger::new();
        let cert = ledger.attest_discovery("PHYSICS", "SUB_LANDAUER_REVERSIBILITY", "DELTA_S=0.0_J_PER_K").unwrap();

        assert!(cert.is_quantum_resistant);
        assert!(!cert.topological_knot_hash.is_empty());
        assert!(!cert.lattice_hmac_seal.is_empty());
        assert!(ledger.verify_ledger_integrity());
    }

    #[test]
    fn test_relativistic_photonic_crossbar_light_propagation_and_mzi() {
        use crate::formal::photonic_crossbar::*;
        use crate::formal::topological_quantum::Complex64;

        let crossbar = PhotonicSpacetimeCrossbar::new(4, 0.01).unwrap();
        let latency_ps = crossbar.calculate_propagation_latency_ps();
        assert!(latency_ps > 100.0 && latency_ps < 200.0); // ~116 ps for 10mm in Si waveguide

        let in_vec = vec![Complex64::one(), Complex64::zero(), Complex64::zero(), Complex64::zero()];
        let out_vec = crossbar.execute_optical_matrix_multiplication(&in_vec).unwrap();
        assert_eq!(out_vec.len(), 4);
    }

    #[test]
    fn test_topological_quantum_benchmark_capacity_and_scaling() {
        use crate::formal::topological_benchmark::*;

        let report = TopologicalQuantumBenchmark::run_full_benchmark().unwrap();
        assert_eq!(report.max_dense_logical_qubits, 16);
        assert_eq!(report.physical_to_logical_ratio, 3);
        assert_eq!(report.scaling_tiers.len(), 5);

        // Verify that 16 logical qubits tier exists and is verified
        let top_tier = report.scaling_tiers.last().unwrap();
        assert_eq!(top_tier.logical_qubits, 16);
        assert_eq!(top_tier.physical_anyons, 48);
        assert_eq!(top_tier.total_entropy_dissipated_joules, 0.0);
        assert!(top_tier.is_unitary_conserved);
    }

    #[test]
    fn test_toffoli_decomposition_and_t_count() {
        use crate::formal::t_gate_optimizer::*;

        let mut circuit = CliffordTCircuit::new(3);
        circuit.add(CliffordTGate::Toffoli(0, 1, 2));

        let metrics_before = circuit.compute_metrics();
        assert_eq!(metrics_before.toffoli_count, 1);
        assert_eq!(metrics_before.t_count, 7);

        let decomposed = TGateOptimizerPipeline::pass_decompose_toffolis(&circuit);
        let metrics_after = decomposed.compute_metrics();

        assert_eq!(metrics_after.toffoli_count, 0);
        assert_eq!(metrics_after.t_count, 7); // Exactly 7 T/Tdg gates
        assert_eq!(metrics_after.cnot_count, 6); // Exactly 6 CNOTs
    }

    #[test]
    fn test_t_gate_peephole_cancellation_and_merging() {
        use crate::formal::t_gate_optimizer::*;

        // Circuit: T(0) -> T(0) -> T(0) -> T(0) should fuse into Z(0) (0 T-gates)
        let mut c1 = CliffordTCircuit::new(1);
        c1.add(CliffordTGate::T(0));
        c1.add(CliffordTGate::T(0));
        c1.add(CliffordTGate::T(0));
        c1.add(CliffordTGate::T(0));

        let opt1 = TGateOptimizerPipeline::pass_commute_and_fuse_phases(&c1);
        let m1 = opt1.compute_metrics();
        assert_eq!(m1.t_count, 0);
        assert_eq!(opt1.gates, vec![CliffordTGate::Z(0)]);

        // Circuit: T(0) -> Tdg(0) should cancel to identity (empty)
        let mut c2 = CliffordTCircuit::new(1);
        c2.add(CliffordTGate::T(0));
        c2.add(CliffordTGate::Tdg(0));

        let opt2 = TGateOptimizerPipeline::pass_commute_and_fuse_phases(&c2);
        assert_eq!(opt2.gates.len(), 0);
        assert_eq!(opt2.compute_metrics().t_count, 0);
    }

    #[test]
    fn test_phase_polynomial_cnot_t_block_simplification() {
        use crate::formal::t_gate_optimizer::*;

        // Circuit with CNOTs and matching parities:
        // H(0), H(1), T(0), CNOT(0,1), T(1), CNOT(0,1), T(0), H(0)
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

        // T(0) on wire 0 twice fuses into S(0), so T-count drops from 3 to 1
        assert_eq!(m_opt.t_count, 1);
        assert!(m_opt.t_depth <= m_orig.t_depth);
    }

    #[test]
    fn test_t_depth_scheduling_and_parallelism() {
        use crate::formal::t_gate_optimizer::*;

        // Circuit with concurrent T-gates on independent qubits: T(0), T(1), T(2)
        let mut c = CliffordTCircuit::new(3);
        c.add(CliffordTGate::T(0));
        c.add(CliffordTGate::T(1));
        c.add(CliffordTGate::T(2));

        let metrics = c.compute_metrics();
        assert_eq!(metrics.t_count, 3);
        assert_eq!(metrics.t_depth, 1); // All 3 T-gates can execute in parallel!
    }

    #[test]
    fn test_optimized_circuit_topoladder_execution_and_unitarity() {
        use crate::formal::t_gate_optimizer::*;
        use crate::formal::topoladder_lang::TopoQCompiler;

        // Build a reversible Toffoli cascade and optimize it
        let mut c = CliffordTCircuit::new(3);
        c.add(CliffordTGate::H(0));
        c.add(CliffordTGate::H(1));
        c.add(CliffordTGate::Toffoli(0, 1, 2));
        c.add(CliffordTGate::Toffoli(0, 1, 2)); // Cancels to Identity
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
        use crate::formal::sc_benchmark_ledger::*;
        use crate::formal::t_gate_optimizer::*;

        let mut c_orig = CliffordTCircuit::new(2);
        c_orig.add(CliffordTGate::H(0));
        c_orig.add(CliffordTGate::Cnot(0, 1)); // Bell state circuit

        // Intentionally corrupted candidate (replaced CNOT with Z)
        let mut c_corrupt = CliffordTCircuit::new(2);
        c_corrupt.add(CliffordTGate::H(0));
        c_corrupt.add(CliffordTGate::Z(1));

        let (fidelity, is_equiv) = IndependentEquivalenceVerifier::verify_circuit_equivalence(&c_orig, &c_corrupt).unwrap();
        assert!(!is_equiv);
        assert!(fidelity < 0.99);
    }

    #[test]
    fn test_independent_verifier_certifies_valid_optimizations_as_hold() {
        use crate::formal::sc_benchmark_ledger::*;
        use crate::formal::t_gate_optimizer::*;

        let mut c_orig = CliffordTCircuit::new(2);
        c_orig.add(CliffordTGate::T(0));
        c_orig.add(CliffordTGate::T(0)); // Equivalent to S(0)

        let mut c_opt = CliffordTCircuit::new(2);
        c_opt.add(CliffordTGate::S(0));

        let (fidelity, is_equiv) = IndependentEquivalenceVerifier::verify_circuit_equivalence(&c_orig, &c_opt).unwrap();
        assert!(is_equiv);
        assert!((fidelity - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn test_stratified_benchmark_suite_execution_across_all_four_strata() {
        use crate::formal::sc_benchmark_ledger::*;

        let seeds = [7, 42];
        let report = StratifiedBenchmarkHarness::run_campaign(&seeds).unwrap();

        assert_eq!(report.total_runs, 8); // 2 seeds * 4 strata
        assert_eq!(report.total_breaks, 0); // Zero reversibility breaks
        assert_eq!(report.total_opens, 0); // Zero resource bounds exceeded
        assert_eq!(report.total_holds, 8); // 100% verifier holds
        assert!(report.overall_mean_t_count_reduction_pct >= 0.0);
        assert!(report.is_promoted);
    }

    #[test]
    fn test_campaign_receipt_ledger_integrity_and_promotion_decision() {
        use crate::formal::sc_benchmark_ledger::*;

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
        use crate::formal::sc_jit_verifier::IndependentJitVerifier;
        use crate::formal::sc_benchmark_ledger::BenchmarkOutcome;

        // Test 1: Bit-exact parity across 100 randomized 512-bit vector trials
        let receipt = IndependentJitVerifier::verify_jit_bit_exactness(42, 100).unwrap();
        assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
        assert_eq!(receipt.bit_exact_matches, 100);
        assert_eq!(receipt.bit_deviations, 0);
        assert!(!receipt.hmac_seal.is_empty());
    }

    #[test]
    fn test_sc_verilog_verifier_truth_table_exhaustive_equivalence() {
        use crate::formal::sc_verilog_verifier::IndependentVerilogVerifier;
        use crate::formal::sc_benchmark_ledger::BenchmarkOutcome;
        use crate::formal::chl_isomorphism::LeanPropAst;

        // Test 2: Exhaustive 2^3 = 8 truth-table equivalence for (A \/ B) /\ ~C
        let prop = LeanPropAst::And(
            Box::new(LeanPropAst::Or(Box::new(LeanPropAst::Var("A".to_string())), Box::new(LeanPropAst::Var("B".to_string())))),
            Box::new(LeanPropAst::Not(Box::new(LeanPropAst::Var("C".to_string())))),
        );

        let receipt = IndependentVerilogVerifier::verify_proposition_circuit_equivalence(&prop, "TestPropMuxModule").unwrap();
        assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
        assert_eq!(receipt.total_truth_table_rows_tested, 8);
        assert_eq!(receipt.matching_rows, 8);
        assert_eq!(receipt.mismatch_rows, 0);
    }

    #[test]
    fn test_sc_memory_verifier_linearizability_and_stale_read_detection() {
        use crate::formal::sc_memory_verifier::IndependentMemoryLinearizabilityVerifier;
        use crate::formal::sc_benchmark_ledger::BenchmarkOutcome;

        // Test 3: Multi-socket linearizability and NUMA/CXL latency ordering across 200 random memory operations
        let receipt = IndependentMemoryLinearizabilityVerifier::verify_memory_linearizability(1337, 200).unwrap();
        assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
        assert_eq!(receipt.latency_violations, 0);
        assert_eq!(receipt.consistency_violations, 0);
        assert!(receipt.snoop_filter_verified);
    }

    #[test]
    fn test_sc_lean_bridge_machine_checks_formal_theorems() {
        use crate::formal::sc_lean_bridge::LeanKernelVerifier;
        use crate::formal::sc_benchmark_ledger::BenchmarkOutcome;

        if !LeanKernelVerifier::check_lean_installed() {
            println!("Lean 4 not available on PATH, skipping test");
            return;
        }

        let verifier = LeanKernelVerifier::new();
        let script = LeanKernelVerifier::generate_frontier_proof_suite("UnitTestFrontierSuite");
        let theorem_list = [
            // Section 0: Constructivist Bedrock (15 theorems)
            "church_to_bool_true", "church_to_bool_false", "church_not_sound",
            "church_and_sound", "church_or_sound", "church_xor_sound",
            "church_to_nat_zero", "church_to_nat_succ",
            "not_via_nand", "and_via_nand", "or_via_nand", "xor_via_nand",
            "half_adder_arithmetic_soundness", "full_adder_arithmetic_soundness", "ripple_carry_step_sound",
            // Section 1: Clifford+T Phase Polynomials (10 theorems)
            "t_fuse_s", "s_fuse_z", "t_fuse_z", "z_fuse_identity", "t_fuse_identity",
            "t_periodicity", "t_cancel_inverse", "s_cancel_inverse", "t_s_commute", "t_z_commute",
            // Section 2: Phase Sequence Reduction (5 theorems)
            "foldPhases_nil", "foldPhases_cons", "foldPhases_fuse_two_t", "foldPhases_fuse_four_t", "foldPhases_cancel_inverse",
            // Section 3: Reversible Logic (8 theorems)
            "feynman_cnot_self_inverse", "toffoli_self_inverse", "fredkin_self_inverse",
            "de_morgan_or_via_and", "de_morgan_and_via_or", "implies_via_or",
            "xor_involution", "xor_commutative",
            // Section 4: AST Lowering (4 theorems)
            "evalAst_or_de_morgan", "evalAst_xor_sound", "evalAst_xor_involution", "evalAst_double_not",
            // Section 5: Topological Braids (3 theorems)
            "yang_baxter_braid_sound", "fibonacci_fusion_step", "fibonacci_fusion_dimension_sound"
        ];
        let receipt = verifier.verify_proof_script(
            "UnitTestFrontierSuite",
            &theorem_list,
            &script,
        ).unwrap();

        assert_eq!(receipt.outcome, BenchmarkOutcome::Hold);
        assert_eq!(receipt.theorem_names.len(), 45);
        assert!(!receipt.lean_version.is_empty());
        assert!(!receipt.hmac_seal.is_empty());
    }

    #[test]
    fn test_constructivist_bedrock_cmos_adders_and_arithmetic() {
        use crate::components::cmos_gate::*;
        use crate::types::units::{Volts, Seconds};

        let v_dd = Volts(1.0);
        let pulse = Seconds(1.0e-9);

        // 1. Test CMOS Half Adder truth table: Sum = A ^ B, Carry = A & B
        let ha = CmosHalfAdder::new();
        for &(a, b, exp_s, exp_c) in &[
            (false, false, false, false),
            (false, true, true, false),
            (true, false, true, false),
            (true, true, false, true),
        ] {
            let (s, c, e) = ha.evaluate(a, b, v_dd, pulse).unwrap();
            assert_eq!(s, exp_s, "Half adder sum failed for ({}, {})", a, b);
            assert_eq!(c, exp_c, "Half adder carry failed for ({}, {})", a, b);
            assert!(e.0 > 0.0, "Energy must be accounted for");
        }

        // 2. Test CMOS Full Adder truth table across all 8 input states (2^3)
        let fa = CmosFullAdder::new();
        for a in [false, true] {
            for b in [false, true] {
                for cin in [false, true] {
                    let (s, cout, e) = fa.evaluate(a, b, cin, v_dd, pulse).unwrap();
                    let expected_sum = a ^ b ^ cin;
                    let expected_cout = (a && b) || (cin && (a ^ b));
                    assert_eq!(s, expected_sum, "Full adder sum failed for ({}, {}, {})", a, b, cin);
                    assert_eq!(cout, expected_cout, "Full adder cout failed for ({}, {}, {})", a, b, cin);
                    assert!(e.0 > 0.0, "Energy must be accounted for");
                }
            }
        }
    }

    #[test]
    fn test_lean_kernel_verifier_rejects_sorry_axiom_and_missing_theorems() {

        use crate::formal::sc_lean_bridge::LeanKernelVerifier;
        use crate::formal::sc_benchmark_ledger::BenchmarkOutcome;

        let verifier = LeanKernelVerifier::new();

        // 1. Script containing 'sorry'
        let sorry_script = "theorem fake_proof : True := by sorry\n";
        let r1 = verifier.verify_proof_script("SorryTest", &["fake_proof"], sorry_script).unwrap();
        assert!(matches!(r1.outcome, BenchmarkOutcome::Break(_)), "Must reject sorry");

        // 2. Script containing 'axiom'
        let axiom_script = "axiom fake_axiom : False\n";
        let r2 = verifier.verify_proof_script("AxiomTest", &["fake_axiom"], axiom_script).unwrap();
        assert!(matches!(r2.outcome, BenchmarkOutcome::Break(_)), "Must reject unverified axiom declarations");

        // 3. Script missing declared theorem names
        let missing_script = "theorem actual_thm : True := by rfl\n";
        let r3 = verifier.verify_proof_script("MissingTest", &["actual_thm", "unwritten_thm"], missing_script).unwrap();
        assert!(matches!(r3.outcome, BenchmarkOutcome::Break(_)), "Must reject missing theorem names");
    }

    #[test]
    fn test_theorem_tree_overwriting_proven_node_is_prevented() {
        use crate::engine::theorem_tree::{TheoremTree, TheoremNode, TheoremTier, TheoremStatus};

        let mut tree = TheoremTree::new();
        let axiom_id = "AXIOM_01_PHYSICAL_DETERMINISM";
        assert_eq!(tree.nodes.get(axiom_id).unwrap().status, TheoremStatus::UnlockedProven);
        let orig_receipt = tree.nodes.get(axiom_id).unwrap().proof_receipt_hash.clone();

        // Attempt malicious overwrite
        let bogus = TheoremNode::new(
            axiom_id,
            "Bogus Node",
            TheoremTier::Tier0Axiomatic,
            &[],
            &["fake_cap"],
            "False statement",
        );
        tree.add_theorem(bogus);

        // Verify that proven node was NOT overwritten
        assert_eq!(tree.nodes.get(axiom_id).unwrap().status, TheoremStatus::UnlockedProven);
        assert_eq!(tree.nodes.get(axiom_id).unwrap().proof_receipt_hash, orig_receipt);
        assert!(!tree.active_capabilities.contains("fake_cap"));
    }
}


