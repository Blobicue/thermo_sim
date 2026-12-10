use thermo_sim::*;

#[test]
fn test_landauer_limit_refusal() {
    let temp = Kelvin(ROOM_TEMP_KELVIN);
    let mut reg = ZmmRegister512::new(temp);

    let new_bits = [true; 512];
    let insufficient_energy = Joules(1.0e-25);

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
    let sufficient_energy = Joules(1.0e-15);

    let result = reg.write_bits(new_bits, sufficient_energy);
    assert!(
        result.is_ok(),
        "Expected Landauer check to pass with sufficient energy."
    );
}

#[test]
fn test_sense_amplifier_underflow_refusal() {
    let cell = SramCell6T::new(true);
    let short_time = Seconds(1.0e-13);

    let result = cell.read_bitline(short_time);
    assert!(
        matches!(result, Err(ThermoSimError::SenseAmplifierUnderflow { .. })),
        "Expected sense amplifier underflow refusal when sampled too quickly!"
    );
}

#[test]
fn test_rc_delay_overclock_refusal() {
    let long_wire = Meters(0.002);
    let fast_clock = Seconds(1.0e-12);

    let result = check_rc_propagation_delay(long_wire, fast_clock);
    assert!(
        matches!(
            result,
            Err(ThermoSimError::PropagationDelayViolation { .. })
        ),
        "Expected RC delay propagation refusal on extreme overclock!"
    );
}

#[test]
fn test_boltzmann_tyranny_refusal() {
    let nmos = ScalableTransistor::new_nmos_5nm();
    let impossible_swing = 45.0;

    let result = nmos.verify_boltzmann_tyranny(impossible_swing);
    assert!(
        matches!(
            result,
            Err(ThermoSimError::BoltzmannTyrannyViolation { .. })
        ),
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
    let nmos = ScalableTransistor::new_nmos_5nm();
    let low_vgs = Volts(0.20);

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
        matches!(
            result,
            Err(ThermoSimError::TransistorSwitchingTimeout { .. })
        ),
        "Expected switching timeout refusal when pulse is faster than intrinsic gate delay!"
    );
}

#[test]
fn test_transistor_5nm_nmos_pass() {
    let nmos = ScalableTransistor::new_nmos_5nm();
    let v_dd = Volts(1.10);
    let valid_pulse = Seconds(1.0e-11);

    let intrinsic_delay = nmos.calculate_intrinsic_switching_delay(v_dd).unwrap();
    assert!(
        intrinsic_delay.0 > 0.0 && intrinsic_delay.0 < 1.0e-12,
        "Intrinsic gate delay should be sub-picosecond for 5nm FinFET!"
    );

    let energy_result = nmos.switch_gate(v_dd, valid_pulse);
    assert!(
        energy_result.is_ok(),
        "Expected valid 5nm FinFET gate switch to pass."
    );
}

#[test]
fn test_cmos_inverter_truth_table_pass() {
    let inv = CmosInverter::new();
    let v_dd = Volts(1.10);
    let pulse = Seconds(1.0e-11);

    let (out_low, e1) = inv.evaluate(true, v_dd, 4, pulse).unwrap();
    assert!(!out_low);
    assert!(e1.0 > 0.0);

    let (out_high, e2) = inv.evaluate(false, v_dd, 4, pulse).unwrap();
    assert!(out_high);
    assert!(e2.0 > 0.0);
}

#[test]
fn test_cmos_nand2_truth_table_pass() {
    let nand = CmosNand2::new();
    let v_dd = Volts(1.10);
    let pulse = Seconds(1.0e-11);

    assert!(nand.evaluate(false, false, v_dd, 2, pulse).unwrap().0);
    assert!(nand.evaluate(true, false, v_dd, 2, pulse).unwrap().0);
    assert!(nand.evaluate(false, true, v_dd, 2, pulse).unwrap().0);
    assert!(!nand.evaluate(true, true, v_dd, 2, pulse).unwrap().0);
}

#[test]
fn test_cmos_nor2_truth_table_pass() {
    let nor = CmosNor2::new();
    let v_dd = Volts(1.10);
    let pulse = Seconds(1.0e-11);

    assert!(nor.evaluate(false, false, v_dd, 2, pulse).unwrap().0);
    assert!(!nor.evaluate(true, false, v_dd, 2, pulse).unwrap().0);
    assert!(!nor.evaluate(false, true, v_dd, 2, pulse).unwrap().0);
    assert!(!nor.evaluate(true, true, v_dd, 2, pulse).unwrap().0);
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
fn test_constructivist_bedrock_cmos_adders_and_arithmetic() {
    let v_dd = Volts(1.0);
    let pulse = Seconds(1.0e-9);

    let ha = CmosHalfAdder::new();
    for &(a, b, exp_s, exp_c) in &[
        (false, false, false, false),
        (false, true, true, false),
        (true, false, true, false),
        (true, true, false, true),
    ] {
        let (s, c, e) = ha.evaluate(a, b, v_dd, pulse).unwrap();
        assert_eq!(s, exp_s, "Half adder sum failed for ({a}, {b})");
        assert_eq!(c, exp_c, "Half adder carry failed for ({a}, {b})");
        assert!(e.0 > 0.0, "Energy must be accounted for");
    }

    let fa = CmosFullAdder::new();
    for a in [false, true] {
        for b in [false, true] {
            for cin in [false, true] {
                let (s, cout, e) = fa.evaluate(a, b, cin, v_dd, pulse).unwrap();
                let expected_sum = a ^ b ^ cin;
                let expected_cout = (a && b) || (cin && (a ^ b));
                assert_eq!(
                    s, expected_sum,
                    "Full adder sum failed for ({a}, {b}, {cin})"
                );
                assert_eq!(
                    cout, expected_cout,
                    "Full adder cout failed for ({a}, {b}, {cin})"
                );
                assert!(e.0 > 0.0, "Energy must be accounted for");
            }
        }
    }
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

    assert!(out_zmm.bits[0]);
    assert!(!out_zmm.bits[1]);
    assert!(out_zmm.bits[511]);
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

    assert!(out_zmm.bits[0]);
    assert!(!out_zmm.bits[1]);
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

    assert!(read_bits[0]);
    assert!(!read_bits[1]);
    assert!(read_bits[255]);
    assert!(read_bits[511]);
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

    let (_data1, lat1, _e1) = controller
        .fetch_line(0, 0, 0, false, false, valid_duration, f_clock)
        .unwrap();
    assert!((lat1.0 - (4.0 / 4.2e9)).abs() < 1.0e-12);

    let (_data2, lat2, _e2) = controller
        .fetch_line(0, 0, 0, true, false, valid_duration, f_clock)
        .unwrap();
    assert!((lat2.0 - (16.0 / 4.2e9)).abs() < 1.0e-12);

    let (_data3, lat3, _e3) = controller
        .fetch_line(0, 0, 0, true, true, valid_duration, f_clock)
        .unwrap();
    assert!((lat3.0 - (52.0 / 4.2e9)).abs() < 1.0e-12);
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
fn test_pdn_voltage_droop_brownout_refusal() {
    use thermo_sim::physics::pdn::*;

    let mut pdn = PowerDeliveryNetwork {
        last_current_draw: 5.0,
        ..Default::default()
    };

    let result = pdn.evaluate_voltage_droop(120.0, Seconds(200.0e-12));
    assert!(
        matches!(result, Err(ThermoSimError::VoltageDroopBrownout { .. })),
        "Expected PDN VoltageDroopBrownout refusal when di/dt transient causes V_dd to sag below 0.95V!"
    );
}

#[test]
fn test_liquid_cooling_thermal_mass_step() {
    use thermo_sim::physics::cooling::*;

    let mut cooler = CoolingSystemModel::new_aio_360();
    cooler.coolant_temp = Kelvin(308.15);
    let initial_coolant = cooler.coolant_temp.0;

    for _ in 0..10 {
        cooler.step_thermal_mass(Watts(200.0), Kelvin(300.15), Seconds(1.0));
    }

    assert!(cooler.coolant_temp.0 > initial_coolant);
    assert!(cooler.fan_rpm > 800.0);
    assert!(cooler.acoustic_noise_dba() >= 18.0);
}
