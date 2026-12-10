//! Integration Tests for Multi-Cycle `ThermoCore` RTL Co-Simulation, `.thermo` Examples,
//! and Yosys SAT Golden Specifications / Involution Miters

use std::path::PathBuf;
use thermo_formal::formal::rtl_cosim::check_iverilog_installed;
use thermo_formal::formal::sc_verilog_verifier::IndependentVerilogVerifier;
use thermo_formal::formal::tactic_morphogenesis::RtlDatapathSpec;
use thermo_formal::formal::thermo_core_rtl::{
    capture_golden_retirement_trace, emit_thermo_core_verilog, generate_thermo_core_testbench,
    run_thermo_core_cosim,
};
use thermo_formal::formal::yosys_sat::{
    emit_golden_spec_verilog, emit_reversible_alu_involution_miter,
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
    ];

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

        let golden = capture_golden_retirement_trace(&asm, 512)
            .unwrap_or_else(|e| panic!("golden trace failed for {}: {:?}", ex, e));
        assert!(!golden.retirements.is_empty());
        assert!(golden.sim_cycles > 0);

        let tb = generate_thermo_core_testbench("test", &asm, &golden);
        assert!(tb.contains("THERMOCORE_COSIM_PASS:"));
        assert!(tb.contains("THERMOCORE_COSIM_FAIL"));

        if iverilog_ok {
            let sub = tmp.join(ex.trim_end_matches(".thermo"));
            let (_, cosim) = run_thermo_core_cosim(&asm, &sub).unwrap();
            assert!(
                cosim.passed,
                "ThermoCore co-simulation failed for {}: stdout={} stderr={}",
                ex, cosim.stdout, cosim.stderr
            );
            assert_eq!(cosim.retired_checked, golden.retirements.len());
            assert!(cosim.rtl_cycles >= golden.retirements.len() as u64);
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
}
