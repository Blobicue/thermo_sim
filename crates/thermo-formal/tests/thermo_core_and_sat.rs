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
