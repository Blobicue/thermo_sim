//! Integration Tests for Multi-Cycle `ThermoCore` RTL Co-Simulation, `.thermo` Examples,
//! and Yosys SAT Golden Specifications / Involution Miters

use std::path::PathBuf;
use thermo_formal::formal::rtl_cosim::check_iverilog_installed;
use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;
use thermo_formal::formal::tactic_morphogenesis::RtlDatapathSpec;
use thermo_formal::formal::thermo_core_rtl::{
    capture_golden_retirement_trace, emit_thermo_core_verilog,
    generate_thermo_core_testbench_with_forwarding, run_thermo_core_cosim_with_options,
};
use thermo_formal::formal::yosys_sat::{
    emit_golden_spec_verilog, emit_reversible_alu_involution_miter,
    emit_thermo_core_forwarding_sat_verilog, emit_thermo_core_kogge_stone_sat_verilog,
    emit_thermo_core_rot32_sat_verilog,
};
use thermo_sim::engine::thermo_asm::parse_thermo_assembly;

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .ancestors()
        .find(|p| p.join("examples").is_dir() && p.join("artifacts").is_dir())
        .expect("workspace root containing examples/ and artifacts/ should exist")
        .to_path_buf()
}

#[test]
fn test_thermo_core_rtl_passes_structural_lint_and_example_cosim() {
    let rtl = emit_thermo_core_verilog(64);
    let lint = IndependentVerilogVerifier::validate_verilog_rtl(&rtl);
    assert!(
        lint.is_valid,
        "ThermoCore RTL failed structural lint: {:?}",
        lint.diagnostics
    );

    let root = repo_root();
    let examples = [
        "bit_sliced_alu.thermo",
        "branch_loop_counter.thermo",
        "arx_bitwise_mixer.thermo",
        "chacha20_quarter_round.thermo",
        "sha256_compression_round.thermo",
        "chacha20_full_block.thermo",
        "sha256_full_abc.thermo",
    ];
    let lib_text = std::fs::read_to_string(root.join("artifacts/pdk/thermo_cmos5.lib")).ok();

    let iverilog_ok = check_iverilog_installed();
    if !iverilog_ok && std::env::var("THERMO_SIM_REQUIRE_VERILOG").as_deref() == Ok("1") {
        panic!("THERMO_SIM_REQUIRE_VERILOG=1 is set, but iverilog/vvp were not found");
    }

    let tmp = std::env::temp_dir().join(format!("thermo_core_examples_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);

    for ex in examples {
        let path = root.join("examples").join(ex);
        let src = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {:?}: {}", path, e));
        let asm = parse_thermo_assembly(&src)
            .unwrap_or_else(|e| panic!("failed to assemble {}: {}", ex, e));

        let golden = capture_golden_retirement_trace(&asm, 16_384)
            .unwrap_or_else(|e| panic!("golden trace failed for {}: {:?}", ex, e));
        assert!(!golden.retirements.is_empty());
        assert!(golden.sim_cycles > 0);

        if ex == "chacha20_quarter_round.thermo" {
            assert_eq!(golden.final_regs_low64[0], 0xEA2A_92F4);
            assert_eq!(golden.final_regs_low64[1], 0xCB1C_F8CE);
            assert_eq!(golden.final_regs_low64[2], 0x4581_472E);
            assert_eq!(golden.final_regs_low64[3], 0x5881_C4BB);
        }
        if ex == "sha256_full_abc.thermo" {
            assert_eq!(golden.final_l1_low64[80], 0xBA78_16BF);
            assert_eq!(golden.final_l1_low64[87], 0xF200_15AD);
        }
        if ex == "chacha20_full_block.thermo" {
            assert_eq!(golden.final_l1_low64[16], 0xE4E7_F110);
            assert_eq!(golden.final_l1_low64[31], 0x4E3C_50A2);
        }

        let tb_fwd =
            generate_thermo_core_testbench_with_forwarding("test_fwd", &asm, &golden, true);
        let tb_nofwd =
            generate_thermo_core_testbench_with_forwarding("test_nofwd", &asm, &golden, false);
        assert!(tb_fwd.contains("ENABLE_FORWARDING = 1"));
        assert!(tb_nofwd.contains("ENABLE_FORWARDING = 0"));
        assert!(tb_fwd.contains("THERMOCORE_COSIM_PASS:"));

        if iverilog_ok {
            let base = ex.trim_end_matches(".thermo");
            let capture_vcd = ex == "chacha20_quarter_round.thermo";
            let (_, cosim_fwd) = run_thermo_core_cosim_with_options(
                &asm,
                &tmp.join(format!("{}_fwd", base)),
                true,
                capture_vcd,
                lib_text.as_deref(),
            )
            .unwrap();
            assert!(
                cosim_fwd.passed,
                "ThermoCore co-simulation (FORWARDING=1) failed for {}: stdout={} stderr={}",
                ex, cosim_fwd.stdout, cosim_fwd.stderr
            );
            assert_eq!(cosim_fwd.retired_checked, golden.retirements.len());
            assert_eq!(
                cosim_fwd.rtl_stalls, 0,
                "Forwarded ThermoCore should incur 0 RAW stalls on {}, got {}",
                ex, cosim_fwd.rtl_stalls
            );
            if capture_vcd {
                let vcd = cosim_fwd
                    .vcd_power
                    .expect("expected VcdPowerReport when capture_vcd=true");
                assert!(vcd.total_bit_toggles > 0);
                assert!(vcd.total_dynamic_energy_joules > 0.0);
            }

            let (_, cosim_nofwd) = run_thermo_core_cosim_with_options(
                &asm,
                &tmp.join(format!("{}_nofwd", base)),
                false,
                false,
                None,
            )
            .unwrap();
            assert!(
                cosim_nofwd.passed,
                "ThermoCore co-simulation (FORWARDING=0) failed for {}: stdout={} stderr={}",
                ex, cosim_nofwd.stdout, cosim_nofwd.stderr
            );
            assert_eq!(cosim_nofwd.retired_checked, golden.retirements.len());
            assert!(
                cosim_fwd.rtl_cycles < cosim_nofwd.rtl_cycles,
                "Forwarding must strictly reduce cycles on {}: fwd={} vs nofwd={}",
                ex,
                cosim_fwd.rtl_cycles,
                cosim_nofwd.rtl_cycles
            );
        }
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn test_pdk_liberty_and_sat_golden_specs_are_present_and_valid() {
    let root = repo_root();
    let lib_path = root.join("artifacts").join("pdk").join("thermo_cmos5.lib");
    let lib_text = std::fs::read_to_string(&lib_path)
        .expect("artifacts/pdk/thermo_cmos5.lib should exist in repo");
    for cell in [
        "cell(INV_X1)",
        "cell(NAND2_X1)",
        "cell(NOR2_X1)",
        "cell(AND2_X1)",
        "cell(OR2_X1)",
        "cell(XOR2_X1)",
        "cell(MUX2_X1)",
        "cell(DFFR_X1)",
    ] {
        assert!(
            lib_text.contains(cell),
            "Liberty PDK missing required standard cell {}",
            cell
        );
    }

    for (name, spec) in [
        (
            "aether_stream_predictor_512",
            RtlDatapathSpec::StreamPredictor,
        ),
        (
            "sub_landauer_reversible_alu_512",
            RtlDatapathSpec::ReversibleAlu,
        ),
        (
            "cluster_cxl_mesh_crossbar_16s",
            RtlDatapathSpec::CxlReduction,
        ),
        (
            "nic_100gbe_packet_classifier",
            RtlDatapathSpec::PacketClassifier,
        ),
    ] {
        let gold = emit_golden_spec_verilog(name, 8, spec);
        let lint = IndependentVerilogVerifier::validate_verilog_rtl(&gold);
        assert!(
            lint.is_valid,
            "Golden spec for {} failed lint: {:?}",
            name, lint.diagnostics
        );
    }

    let miter = emit_reversible_alu_involution_miter("sub_landauer_reversible_alu_512", 8);
    let miter_lint = IndependentVerilogVerifier::validate_verilog_rtl(&miter);
    assert!(
        miter_lint.is_valid,
        "Reversible ALU involution miter failed lint: {:?}",
        miter_lint.diagnostics
    );

    for (label, rtl) in [
        (
            "kogge_stone_addsub32",
            emit_thermo_core_kogge_stone_sat_verilog(),
        ),
        ("rot32", emit_thermo_core_rot32_sat_verilog()),
        ("forwarding_unit", emit_thermo_core_forwarding_sat_verilog()),
    ] {
        let res = IndependentVerilogVerifier::validate_verilog_rtl(&rtl);
        assert!(
            res.is_valid,
            "ThermoCore SAT proof module {} failed lint: {:?}",
            label, res.diagnostics
        );
    }
}

#[test]
fn test_dual_core_mesi_soc_rtl_artifacts_and_cosim() {
    use std::collections::BTreeMap;
    use std::path::Path;
    use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;
    use thermo_formal::formal::thermo_cluster_soc_rtl::{
        emit_mesi_coherence_ctrl_verilog, emit_mesi_coherence_sat_verilog,
        emit_thermo_cluster_soc_verilog, run_dual_core_independent_cosim,
        run_dual_core_soc_cosim_custom,
    };
    use thermo_sim::engine::thermo_asm::parse_thermo_assembly;

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mesi_file =
        std::fs::read_to_string(repo_root.join("artifacts/foundry/mesi_coherence_ctrl.v"))
            .expect("read checked-in mesi_coherence_ctrl.v");
    let soc_file =
        std::fs::read_to_string(repo_root.join("artifacts/foundry/thermo_cluster_soc.v"))
            .expect("read checked-in thermo_cluster_soc.v");
    let sat_file = std::fs::read_to_string(
        repo_root.join("artifacts/foundry/sat/thermo_mesi_coherence_sat.v"),
    )
    .expect("read checked-in thermo_mesi_coherence_sat.v");

    assert_eq!(
        mesi_file.replace("\r\n", "\n"),
        emit_mesi_coherence_ctrl_verilog().replace("\r\n", "\n"),
        "checked-in mesi_coherence_ctrl.v is stale; run `thermo foundry export-sat`"
    );
    assert_eq!(
        soc_file.replace("\r\n", "\n"),
        emit_thermo_cluster_soc_verilog().replace("\r\n", "\n"),
        "checked-in thermo_cluster_soc.v is stale; run `thermo foundry export-sat`"
    );
    assert_eq!(
        sat_file.replace("\r\n", "\n"),
        emit_mesi_coherence_sat_verilog().replace("\r\n", "\n"),
        "checked-in thermo_mesi_coherence_sat.v is stale; run `thermo foundry export-sat`"
    );

    assert!(IndependentVerilogVerifier::validate_verilog_rtl(&mesi_file).is_valid);
    assert!(IndependentVerilogVerifier::validate_verilog_rtl(&soc_file).is_valid);
    assert!(IndependentVerilogVerifier::validate_verilog_rtl(&sat_file).is_valid);

    let require_verilog = std::env::var("THERMO_SIM_REQUIRE_VERILOG").as_deref() == Ok("1");

    // 1. Shared-Memory MESI Producer-Consumer Co-Simulation (spin-lock invalidation + M->S interventions)
    let prod = parse_thermo_assembly(
        &std::fs::read_to_string(repo_root.join("examples/mesi_producer_core0.thermo")).unwrap(),
    )
    .unwrap();
    let cons = parse_thermo_assembly(
        &std::fs::read_to_string(repo_root.join("examples/mesi_consumer_core1.thermo")).unwrap(),
    )
    .unwrap();

    let work_dir = std::env::temp_dir().join(format!("thermo_soc_test_{}", std::process::id()));

    let mut exp_c1_l1 = BTreeMap::new();
    exp_c1_l1.insert(100, 0xFD3E_F201);
    let mut exp_l2 = BTreeMap::new();
    exp_l2.insert(0, 0x1357_9BDF);
    exp_l2.insert(1, 0x2468_ACE0);
    exp_l2.insert(2, 0x37C0_48BF);
    exp_l2.insert(3, 0xFD3E_F201);
    exp_l2.insert(31, 0x0000_0001);

    match run_dual_core_soc_cosim_custom(
        &prod,
        &cons,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &exp_c1_l1,
        &exp_l2,
        1,
        5,
        &work_dir,
        true,
    ) {
        Ok(report) => {
            assert!(
                report.passed,
                "Dual-core MESI Producer-Consumer RTL co-sim failed:\n{}",
                report.stdout
            );
            assert!(!report.swmr_violation);
            assert!(report.mesi_invalidations >= 1);
            assert!(report.mesi_interventions >= 5);
            let vp = report.vcd_power.expect("VCD power report expected");
            assert!(vp.total_bit_toggles > 0);
            assert!(vp.total_dynamic_energy_joules > 0.0);

            // 2. Concurrent Independent Full 64-round SHA-256 + Full 20-round ChaCha20 on Dual-Core SoC
            let sha = parse_thermo_assembly(
                &std::fs::read_to_string(repo_root.join("examples/sha256_full_abc.thermo"))
                    .unwrap(),
            )
            .unwrap();
            let chacha = parse_thermo_assembly(
                &std::fs::read_to_string(repo_root.join("examples/chacha20_full_block.thermo"))
                    .unwrap(),
            )
            .unwrap();
            let crypto_work = work_dir.join("crypto");
            let crypto_rep =
                run_dual_core_independent_cosim(&sha, &chacha, &crypto_work, false).unwrap();
            assert!(
                crypto_rep.passed,
                "Dual-core concurrent SHA-256 + ChaCha20 RTL co-sim failed:\n{}",
                crypto_rep.stdout
            );
            assert!(!crypto_rep.swmr_violation);
        }
        Err(e) if !require_verilog => {
            eprintln!(
                "Skipping dual-core RTL co-sim (iverilog/vvp unavailable): {}",
                e
            );
        }
        Err(e) => panic!(
            "THERMO_SIM_REQUIRE_VERILOG=1 but dual-core RTL co-sim failed: {}",
            e
        ),
    }

    let _ = std::fs::remove_dir_all(&work_dir);
}

#[test]
fn test_wddl_aes_sbox_shield_rtl_and_sat_artifacts_are_fresh_and_valid() {
    use std::path::Path;
    use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;
    use thermo_formal::formal::wddl_rtl::{
        emit_wddl_aes_sbox_shield_verilog, emit_wddl_aes_sbox_testbench_verilog,
        emit_wddl_sidechannel_sat_verilog,
    };

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rtl_file =
        std::fs::read_to_string(repo_root.join("artifacts/foundry/wddl_aes_sbox_shield.v"))
            .expect("read checked-in wddl_aes_sbox_shield.v");
    let tb_file =
        std::fs::read_to_string(repo_root.join("artifacts/foundry/tb/wddl_aes_sbox_shield_tb.v"))
            .expect("read checked-in wddl_aes_sbox_shield_tb.v");
    let sat_file = std::fs::read_to_string(
        repo_root.join("artifacts/foundry/sat/thermo_wddl_sidechannel_sat.v"),
    )
    .expect("read checked-in thermo_wddl_sidechannel_sat.v");

    assert_eq!(
        rtl_file.replace("\r\n", "\n"),
        emit_wddl_aes_sbox_shield_verilog().replace("\r\n", "\n"),
        "checked-in wddl_aes_sbox_shield.v is stale; run `thermo foundry export-sat`"
    );
    assert_eq!(
        tb_file.replace("\r\n", "\n"),
        emit_wddl_aes_sbox_testbench_verilog().replace("\r\n", "\n"),
        "checked-in wddl_aes_sbox_shield_tb.v is stale; run `thermo foundry export-sat`"
    );
    assert_eq!(
        sat_file.replace("\r\n", "\n"),
        emit_wddl_sidechannel_sat_verilog().replace("\r\n", "\n"),
        "checked-in thermo_wddl_sidechannel_sat.v is stale; run `thermo foundry export-sat`"
    );

    assert!(IndependentVerilogVerifier::validate_verilog_rtl(&rtl_file).is_valid);
    assert!(IndependentVerilogVerifier::validate_verilog_rtl(&sat_file).is_valid);
}
