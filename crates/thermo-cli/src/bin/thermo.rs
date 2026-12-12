//! Unified `thermo` CLI Entrypoint
//!
//! Consolidates all `thermo_sim` workflows behind a single ergonomic interface:
//!   thermo run <file.thermo> [--cosim] [--emit-rtl <dir>] [--trace-csv/json/vcd <file>]
//!   thermo sim [--trace-csv <file>] [--trace-json <file>] [--trace-vcd <file>]
//!   thermo host
//!   thermo calibrate [--json]
//!   thermo library [list | inspect <id> | test <id> | ...]
//!   thermo tree [status | horizon | export-manifest | ...]
//!   thermo foundry [build <preset> | inspect <cert.json>]
//!   thermo quantum [bell | ghz | grover | qft | verify-all | ...]

fn print_help() {
    println!(
        "thermo {} — Physics-Grounded Hardware Simulator & Formal Verification CLI",
        env!("CARGO_PKG_VERSION")
    );
    println!();
    println!("USAGE:");
    println!("  thermo <SUBCOMMAND> [ARGS...]");
    println!();
    println!("SUBCOMMANDS:");
    println!(
        "  run        Assemble, simulate, and optionally RTL co-simulate a `.thermo` program file"
    );
    println!(
        "  cluster    Schedule 1–8 `.thermo` workloads on the 8-core 2x4 CCD with thermal migration"
    );
    println!(
        "  compile    Compile high-level `.th` source to `.thermo` with Thermodynamic DAG scheduling"
    );
    println!(
        "  layout     Run 5nm 2D physical silicon placement, BEOL Elmore Wire-RC & 16x16 thermal solver"
    );
    println!(
        "  sim        Run cycle-discrete ClockCycleEngine simulation & export CSV/JSON/VCD traces"
    );
    println!(
        "  host       Run runtime-dispatched host CPU SIMD parity benchmark & hardware counters"
    );
    println!(
        "  calibrate  Run multi-point sim-to-real OLS calibration suite (honest RMSE & residuals)"
    );
    println!("  library    Browse, inspect, test, or register projects in library/projects/");
    println!("  tree       Inspect the epistemic Theorem DAG, frontiers, and manifests");
    println!(
        "  foundry    Synthesize IEEE 1364-2001 Verilog RTL, self-checking testbenches & Lean 4 proofs"
    );
    println!("  quantum    Run Clifford+T optimizer, TopoLadder circuits & independent verifiers");
    println!(
        "  vcd-power  Analyze IEEE 1364 VCD toggle activity & couple 5nm switching power into thermal mesh"
    );
    println!(
        "  sidechannel Run 5nm AES-128 CPA power-attack & WDDL/Boolean-masking countermeasure lab"
    );
    println!(
        "  spectre    Run Out-of-Order Spectre-v1 Flush+Reload attack & LFENCE/InvisiSpec defense lab"
    );
    println!(
        "  dfa        Run 5nm Vdd-glitch AES-128 Round-9 DFA attack & TMR/Dual-Rail fault defense lab"
    );
    println!(
        "  pqc        Run FIPS 203 ML-KEM (Kyber) NTT accelerator & KyberSlash timing side-channel lab"
    );
    println!(
        "  systolic   Run 5nm Weight-Stationary Systolic AI Tensor Core, Tiled Attention & Roofline A/B"
    );
    println!(
        "  soc        Run Multi-Macro 5nm Heterogeneous SoC EMIR/Crosstalk Sign-Off & SPICE/DEF/GDS Export"
    );
    println!(
        "  audit      Generate unified v2.0.0 Verification & 5nm Tape-Out Audit Dossier (--html / --json)"
    );
    println!(
        "  noc        Run 4x4 2D Mesh NoC & 2.5D UCIe Chiplet Interconnect Deadlock-Free XY Lab"
    );
    println!(
        "  dom        Run Glitch-Resistant Domain-Oriented Masking (DOM) & 3-Way Welch t-Test TVLA Lab"
    );
    println!(
        "  llm        Run Multi-Chiplet Quantized LLM Inference Engine (W4A8/W8A8/FP16, KV-Cache, MoE, UCIe)"
    );
    println!(
        "  report     Generate or CI-check live zero-drift Verification Scorecard (--markdown | --sync | --check)"
    );
    println!(
        "  tvla-vcd   Run FIPS 140-3 Welch t-test TVLA directly on gate-level delay-annotated VCD files"
    );
    println!(
        "  char-cell  Run 36-point transistor-level CMOS cell characterization (INV/NAND2/NOR2/XOR2 via ngspice)"
    );
    println!(
        "  sec-audit  Run 1st+2nd-order VCD TVLA + Fault Injection audit & export SARIF/HTML/JSON certificates"
    );
    println!(
        "  fault-inject Run single-bit fault-injection campaign (dom_and_gadget vs dom_tmr_sec_and) or parse iverilog FI logs"
    );
    println!(
        "  ternary    Run 1.58-bit Balanced-Ternary CNTFET/ZVS Accelerator & 3-Way Security-vs-Energy TVLA"
    );
    println!(
        "  hash-foundry Run FIPS 202 DOM-Keccak, ASCON-p, ThermoSponge & custom hash SAC/BIC/TVLA foundry"
    );
    println!(
        "  mldsa      Run FIPS 204 ML-DSA (q=8380417) 256-coeff constant-time NTT & timing audit"
    );
    println!(
        "  trace-audit Run 1st+2nd-order TVLA, SNR/NICV & CPA on real .npy/.trs/.csv lab traces"
    );
    println!(
        "  probe-verify Run static glitch + 2-cycle transition probing on hierarchical / multi-PDK Verilog"
    );
    println!(
        "  probe-fix  Auto-insert minimal native-PDK DFF glitch barriers + certify TVD=0 + emit SAT miter"
    );
    println!(
        "  synthesis-audit Compare RTL vs. post-synth netlists to catch optimizer sabotage & inject (* keep *)"
    );
    println!(
        "  benchmark  Run Public Open-Source Silicon Leakage Benchmark (OpenTitan AES / Ascon / Keccak)"
    );
    println!(
        "  audit-pack Generate 1-command client-ready Executive Dossier + SARIF + HMAC Attestation bundle"
    );
    println!("  help       Print this help message");
    println!();
    println!("EXAMPLES:");
    println!(
        "  thermo run examples/chacha20_quarter_round.thermo --cosim-compare --trace-csv trace.csv"
    );
    println!(
        "  thermo cluster examples/sha256_full_abc.thermo examples/chacha20_full_block.thermo --thermal-stress 150 --compare"
    );
    println!("  thermo run examples/sha256_compression_round.thermo --thermal-stress 120");
    println!(
        "  thermo sim --trace-csv artifacts/dag/sample_trace.csv --trace-json artifacts/dag/sample_trace.json"
    );
    println!("  thermo calibrate --save host_profile.json");
    println!("  thermo foundry build streaming-predictor");
    println!("  thermo tree status");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_args: Vec<String> = std::env::args().collect();
    let subcmd = raw_args.get(1).map(|s| s.as_str()).unwrap_or("help");

    // Construct sub-argv with synthetic argv[0] = subcommand name + forwarded tail args
    let mut forwarded = Vec::with_capacity(raw_args.len());
    forwarded.push(format!("thermo-{}", subcmd));
    if raw_args.len() > 2 {
        forwarded.extend_from_slice(&raw_args[2..]);
    }

    match subcmd {
        "run" => thermo_cli::commands::run::run(&forwarded),
        "cluster" => thermo_cli::commands::cluster::run(&forwarded),
        "compile" => thermo_cli::commands::compile::run(&forwarded),
        "layout" => thermo_cli::commands::layout::run(&forwarded),
        "sim" => thermo_cli::commands::sim::run(&forwarded),
        "host" => thermo_cli::commands::host::run(&forwarded),
        "calibrate" => {
            let mut cal_args = vec!["thermo-calibrate".to_string(), "--calibrate".to_string()];
            if raw_args.len() > 2 {
                cal_args.extend_from_slice(&raw_args[2..]);
            }
            thermo_cli::commands::host::run(&cal_args)
        }
        "library" => thermo_cli::commands::library::run(&forwarded),
        "tree" => thermo_cli::commands::tree::run(&forwarded),
        "foundry" => thermo_cli::commands::foundry::run(&forwarded),
        "quantum" => thermo_cli::commands::quantum::run(&forwarded),
        "vcd-power" => thermo_cli::commands::vcd_power::run(&forwarded),
        "sidechannel" => thermo_cli::commands::sidechannel::run(&forwarded),
        "spectre" => thermo_cli::commands::spectre::run(&forwarded),
        "dfa" => thermo_cli::commands::dfa::run(&forwarded),
        "pqc" => thermo_cli::commands::pqc::run(&forwarded),
        "systolic" => thermo_cli::commands::systolic::run(&forwarded),
        "soc" => thermo_cli::commands::soc::run(&forwarded),
        "audit" => thermo_cli::commands::audit::run(&forwarded),
        "noc" => thermo_cli::commands::noc::run(&forwarded),
        "dom" => thermo_cli::commands::dom::run(&forwarded),
        "llm" => thermo_cli::commands::llm::run(&forwarded),
        "report" => thermo_cli::commands::report::run(&forwarded),
        "tvla-vcd" => thermo_cli::commands::tvla_vcd::run(&forwarded),
        "char-cell" => thermo_cli::commands::char_cell::run(&forwarded),
        "sec-audit" => thermo_cli::commands::sec_audit::run(&forwarded),
        "fault-inject" => thermo_cli::commands::sec_audit::run_fault_inject(&forwarded),
        "ternary" => thermo_cli::commands::ternary::run(&forwarded),
        "hash-foundry" => thermo_cli::commands::hash_foundry::run(&forwarded),
        "mldsa" => thermo_cli::commands::hash_foundry::run_mldsa(&forwarded),
        "trace-audit" => thermo_cli::commands::trace_audit::run_trace_audit(&forwarded),
        "probe-verify" => thermo_cli::commands::trace_audit::run_probe_verify(&forwarded),
        "probe-fix" => thermo_cli::commands::trace_audit::run_probe_fix(&forwarded),
        "synthesis-audit" => thermo_cli::commands::trace_audit::run_synthesis_audit(&forwarded),
        "benchmark" => thermo_cli::commands::benchmark::run(&forwarded),
        "audit-pack" => thermo_cli::commands::audit_pack::run(&forwarded),
        "-V" | "--version" | "version" => {
            println!("thermo {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        other => {
            eprintln!("Unknown subcommand: '{}'\n", other);
            print_help();
            Err(format!("Unknown subcommand '{}'", other).into())
        }
    }
}
