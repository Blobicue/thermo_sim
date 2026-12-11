//! ThermoFoundry Interactive CLI Binary (`thermo_foundry`)
//!
//! Autonomous, zero-bottleneck manufacturing pipeline transforming high-level intent into
//! proven synthesizable Verilog RTL, native AVX-512 bytecode, and cryptographic Genesis proof certificates.

use std::fs;
use thermo_formal::foundry::industrial_engine::{
    FoundryRequest, FoundryTargetType, ThermodynamicFoundry,
};
use thermo_formal::theorem_tree::TheoremTree;

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    let mut foundry = ThermodynamicFoundry::new();

    match command {
        "build" => {
            let target_str = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("streaming-predictor");

            let target_type = match target_str {
                "streaming-predictor" | "stream" => FoundryTargetType::StreamingPredictor,
                "sub-landauer-alu" | "alu" => FoundryTargetType::SubLandauerVectorAlu,
                "cluster-cxl-mesh" | "cxl" => FoundryTargetType::ClusterCxlCrossbar,
                "packet-classifier" | "nic" => FoundryTargetType::LineRatePacketClassifier,
                custom => FoundryTargetType::CustomIntent(custom.to_string()),
            };

            let request = FoundryRequest {
                target_type,
                target_clock_ghz: 4.2,
                max_tdp_watts: 120.0,
                num_vector_lanes: 8,
            };

            println!(
                "========================================================================================================"
            );
            println!(
                "                          THERMOSIM AUTONOMOUS INDUSTRIAL FOUNDRY PIPELINE                              "
            );
            println!(
                "========================================================================================================"
            );
            println!("[*] INGESTING INTENT: Target = {:?}", request.target_type);
            println!("[*] LAYER 1: Compiling Semantic Intent to Formal Lean 4 Type Class AST...");
            println!(
                "[*] LAYER 2: Synthesizing Reversible Bijective Circuit Pipeline (CompCert-Thermo, dS = 0)..."
            );
            println!(
                "[*] LAYER 3: Executing Lean-Tactic Silicon Morphogenesis (Verilog RTL + Timing Closure)..."
            );
            println!(
                "[*] LAYER 4: Executing Constructive Proof-by-Simulation Gatekeeper (OMEGA Verification)..."
            );

            let artifact = foundry.manufacture(&request)?;

            println!(
                "\n  [+] MANUFACTURING SUCCESS: Artifact '{}' Formally Verified & Synthesized!",
                artifact.artifact_id
            );
            println!(
                "  [+] Timing Closure Slack : {:.2} ps (PASS)",
                artifact.timing_slack_ps
            );
            println!(
                "  [+] Dynamic Power Est    : {:.3} Watts",
                artifact.dynamic_power_watts
            );
            println!(
                "  [+] Genesis Certificate  : HMAC-{:.16}...",
                artifact.proof_genesis_certificate.hmac_genesis_signature
            );
            println!(
                "  [+] Provided Capabilities: {:?}",
                artifact.provided_capabilities
            );

            // Export to artifacts/foundry/ (RTL, self-checking testbench, Lean 4 obligation, Genesis cert)
            fs::create_dir_all("artifacts/foundry/tb")?;
            fs::create_dir_all("artifacts/foundry/lean")?;
            let verilog_file = format!("artifacts/foundry/{}.v", artifact.artifact_id);
            let tb_file = format!("artifacts/foundry/tb/{}_tb.v", artifact.artifact_id);
            let lean_file = format!("artifacts/foundry/lean/{}_proof.lean", artifact.artifact_id);
            let cert_file = format!(
                "artifacts/foundry/{}_genesis_cert.json",
                artifact.artifact_id
            );

            fs::write(&verilog_file, &artifact.synthesizable_verilog_rtl)?;
            fs::write(&tb_file, &artifact.self_checking_testbench_v)?;
            fs::write(&lean_file, &artifact.lean_obligation_script)?;
            let cert_json = format!(
                "{{\n  \"certificate_id\": \"{}\",\n  \"tested_program_id\": \"{}\",\n  \"total_cycles\": {},\n  \"total_energy_joules\": {:.15e},\n  \"max_junction_temp_k\": {:.2},\n  \"expected_dff_bits\": {},\n  \"analytical_energy_per_cycle_joules\": {:.15e},\n  \"cosim_vectors\": {},\n  \"is_physically_sound\": {},\n  \"hmac_genesis_signature\": \"{}\"\n}}",
                artifact.proof_genesis_certificate.certificate_id,
                artifact.proof_genesis_certificate.tested_program_id,
                artifact.proof_genesis_certificate.total_cycles_executed,
                artifact.proof_genesis_certificate.total_energy_joules,
                artifact.proof_genesis_certificate.max_junction_temp_k,
                artifact.rtl_cell_budget.expected_dff_bits,
                artifact.rtl_cell_budget.analytical_energy_per_cycle_joules,
                artifact.cosim_vector_count,
                artifact.proof_genesis_certificate.is_physically_sound,
                artifact.proof_genesis_certificate.hmac_genesis_signature
            );
            fs::write(&cert_file, &cert_json)?;

            println!("\n[+] Exported Synthesizable RTL to: {}", verilog_file);
            println!(
                "[+] Exported Self-Checking Testbench ({} checks) to: {}",
                artifact.cosim_vector_count, tb_file
            );
            println!("[+] Exported Lean 4 Proof Obligation to: {}", lean_file);
            println!("[+] Exported Genesis Certificate to: {}", cert_file);

            // Dynamically Ingest into Theorem Skill Tree!
            println!(
                "\n[*] Dynamically ingesting newly manufactured deliverable into Theorem Skill-Tree..."
            );
            let mut tree = TheoremTree::new();
            tree.ingest_manufactured_artifact(
                &artifact.artifact_id,
                &format!("Industrial Deliverable: {:?}", artifact.target_type),
                &artifact
                    .provided_capabilities
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>(),
                &artifact.proof_genesis_certificate.hmac_genesis_signature,
                artifact.proof_genesis_certificate.total_cycles_executed as usize,
                artifact.proof_genesis_certificate.total_energy_joules,
            );

            let new_horizons = tree.pulse_dynamic_heartbeat();
            println!(
                "  [+] Ingestion Complete! Active Capabilities in Tree: {}",
                tree.active_capabilities.len()
            );
            if !new_horizons.is_empty() {
                println!(
                    "  [✨] DYNAMIC EMERGENT HORIZONS DISCOVERED ({}):",
                    new_horizons.len()
                );
                for h in new_horizons {
                    println!("       * {:<32} | {}", h.id, h.name);
                }
            }
            println!(
                "========================================================================================================"
            );
        }
        "inspect" => {
            let cert_path = args
                .get(2)
                .ok_or("Usage: thermo_foundry inspect <CERT_JSON_PATH>")?;
            let content = fs::read_to_string(cert_path)?;
            println!(
                "========================================================================================================"
            );
            println!(
                "                          GENESIS PROOF CERTIFICATE INSPECTOR                                           "
            );
            println!(
                "========================================================================================================"
            );
            println!("{}", content);
            println!(
                "========================================================================================================"
            );
        }
        "export-sat" => {
            use thermo_formal::formal::tactic_morphogenesis::RtlDatapathSpec;
            use thermo_formal::formal::thermo_core_rtl::emit_thermo_core_verilog;
            use thermo_formal::formal::yosys_sat::{
                emit_golden_spec_verilog, emit_reversible_alu_involution_miter,
                emit_thermo_core_forwarding_sat_verilog, emit_thermo_core_kogge_stone_sat_verilog,
                emit_thermo_core_rot32_sat_verilog,
            };

            fs::create_dir_all("artifacts/foundry/sat")?;
            fs::write(
                "artifacts/foundry/thermo_core.v",
                emit_thermo_core_verilog(64),
            )?;
            println!("[+] Exported multi-cycle processor RTL to artifacts/foundry/thermo_core.v");

            for (base, mod_name, spec) in [
                (
                    "MANUF_ART_aether_stream_predictor_512",
                    "aether_stream_predictor_512",
                    RtlDatapathSpec::StreamPredictor,
                ),
                (
                    "MANUF_ART_sub_landauer_reversible_alu_512",
                    "sub_landauer_reversible_alu_512",
                    RtlDatapathSpec::ReversibleAlu,
                ),
                (
                    "MANUF_ART_cluster_cxl_mesh_crossbar_16s",
                    "cluster_cxl_mesh_crossbar_16s",
                    RtlDatapathSpec::CxlReduction,
                ),
                (
                    "MANUF_ART_nic_100gbe_packet_classifier",
                    "nic_100gbe_packet_classifier",
                    RtlDatapathSpec::PacketClassifier,
                ),
            ] {
                let p = format!("artifacts/foundry/sat/{}_golden.v", base);
                fs::write(&p, emit_golden_spec_verilog(mod_name, 8, spec))?;
                println!("[+] Exported Yosys SAT golden spec to {}", p);
            }

            let miter_path = "artifacts/foundry/sat/miter_sub_landauer_involution.v";
            fs::write(
                miter_path,
                emit_reversible_alu_involution_miter("sub_landauer_reversible_alu_512", 8),
            )?;
            println!(
                "[+] Exported 2^1536 Toffoli involution SAT miter to {}",
                miter_path
            );

            for (fname, content) in [
                (
                    "artifacts/foundry/sat/thermo_core_kogge_stone_addsub32.v",
                    emit_thermo_core_kogge_stone_sat_verilog(),
                ),
                (
                    "artifacts/foundry/sat/thermo_core_rot32.v",
                    emit_thermo_core_rot32_sat_verilog(),
                ),
                (
                    "artifacts/foundry/sat/thermo_core_forwarding_unit.v",
                    emit_thermo_core_forwarding_sat_verilog(),
                ),
            ] {
                fs::write(fname, content)?;
                println!(
                    "[+] Exported ThermoCore CPU Yosys SAT proof module to {}",
                    fname
                );
            }

            let exported_soc =
                thermo_formal::formal::thermo_cluster_soc_rtl::export_soc_rtl_and_sat_artifacts(
                    std::path::Path::new("."),
                )?;
            for p in exported_soc {
                println!("[+] Exported Dual-Core MESI SoC RTL/SAT artifact to {}", p);
            }

            let exported_wddl = thermo_formal::formal::wddl_rtl::export_wddl_rtl_and_sat_artifacts(
                std::path::Path::new("."),
            )?;
            for p in exported_wddl {
                println!(
                    "[+] Exported WDDL Side-Channel Shield RTL/TB/SAT artifact to {}",
                    p
                );
            }

            thermo_formal::formal::spec_barrier_rtl::export_spec_barrier_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported Speculative Execution Barrier RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::tmr_fault_rtl::export_tmr_fault_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported AES TMR Majority Voter & Dual-Rail Fault Trap RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::clock_gate_rtl::export_clock_gate_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm Glitch-Free Integrated Clock-Gate (ICG) RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::kyber_ntt_rtl::export_kyber_ntt_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported FIPS 203 ML-KEM Kyber NTT Butterfly RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::systolic_mac_rtl::export_systolic_mac_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm Systolic AI Saturating MAC PE RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::soc_arbiter_rtl::export_soc_power_arbiter_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm SoC Power-Domain Isolation Arbiter RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::noc_router_rtl::export_noc_xy_router_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm 2D Mesh NoC Deadlock-Free XY Router RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::dom_gadget_rtl::export_dom_and_gadget_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm Glitch-Resistant DOM-indep AND Gadget RTL/TB/SAT artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::w4a8_mac_rtl::export_w4a8_dequant_mac_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm W4A8 Fused INT4-Dequant MAC RTL/TB/SAT-20 artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::moe_router_rtl::export_moe_top2_router_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported 5nm Top-2 MoE Expert Router RTL/TB/SAT-21 artifacts to artifacts/foundry/"
            );

            thermo_formal::formal::shuttle_asic_rtl::export_shuttle_asic_artifacts(
                std::path::Path::new("."),
            )?;
            println!(
                "[+] Exported TinyTapeout 4-Mode Shuttle ASIC (tt_um_thermo_sec_ai) + info.yaml + SAT-22 artifacts!"
            );

            thermo_formal::formal::dom_tmr_rtl::export_dom_tmr_artifacts(std::path::Path::new(
                "artifacts/foundry",
            ))?;
            println!(
                "[+] Exported Combined SCA+FI DOM+TMR (dom_tmr_sec_and) RTL + Gate-FI TB + SAT-23 artifacts!"
            );

            thermo_formal::formal::ternary_zvs_rtl::export_ternary_zvs_artifacts(
                std::path::Path::new("."),
            )?;
            println!(
                "[+] Exported 1.58-Bit Balanced-Ternary CNTFET/ZVS MAC (bitnet_ternary_zvs_mac.v) + TB/TVLA + SAT-24 artifacts!"
            );

            thermo_formal::formal::pqc_hash_rtl::export_pqc_hash_artifacts(std::path::Path::new(
                "artifacts/foundry",
            ))?;
            println!(
                "[+] Exported FIPS 202 DOM-Keccak Chi (SAT-25) & FIPS 204 ML-DSA NTT (SAT-26) artifacts!"
            );

            thermo_formal::formal::keccak_dom_core_rtl::export_keccak_dom_core_artifacts(
                std::path::Path::new("artifacts/foundry"),
            )?;
            println!(
                "[+] Exported Multi-Cycle 2-Share DOM-Keccak-p[25*W] Core (SAT-27) & FIPS 202 Co-Sim artifacts!"
            );

            if let Ok(chacha_th) = fs::read_to_string("examples/lang/chacha20_quarter_round.th")
                && let Ok(hls_rep) =
                    thermo_sim::hls_synth::synthesize_th_to_hls(&chacha_th, Some("hls_chacha20_qr"))
            {
                thermo_sim::hls_synth::write_hls_artifacts(
                    &hls_rep,
                    std::path::Path::new("artifacts/foundry/hls"),
                )?;
                println!(
                    "[+] Exported Verified HLS ChaCha20 QR RTL/TB/Auto-SAT artifacts to artifacts/foundry/hls/"
                );
            }
        }
        _ => {
            println!("Usage: thermo_foundry [build <preset> | inspect <cert_file> | export-sat]");
            println!(
                "Available Presets: streaming-predictor, sub-landauer-alu, cluster-cxl-mesh, packet-classifier"
            );
        }
    }

    Ok(())
}
