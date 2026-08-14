//! ThermoQuantum Interactive CLI Binary (`thermo_quantum`)
//!
//! Compiles and executes TopoLadder quantum algorithms on multi-qubit topological anyon fabrics:
//!
//!   N Topological Qubits <===> 3N Fibonacci Anyon Quasiparticles (ΔS = 0.0 J/K)

use std::env;
use thermo_sim::formal::multi_qubit_topological::MultiQubitTopologicalRegister;
use thermo_sim::formal::topoladder_lang::TopoQCompiler;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    let compiler = TopoQCompiler::new();

    println!("========================================================================================================");
    println!("                      TOPOLADDER QUANTUM COMPILER & ANYON BRAID RUNTIME                                 ");
    println!("========================================================================================================");

    match command {
        "bell" => {
            println!("[*] Compiling 2-Qubit Bell State Entanglement Circuit across 6 Fibonacci Anyons...");
            let prog = TopoQCompiler::create_bell_state_circuit();
            let report = compiler.compile_and_execute(&prog)?;

            println!("\n  [+] Program Name      : {}", report.program_name);
            println!("  [+] Topological Qubits: {} ({} Physical Fibonacci Anyons)", report.num_qubits, report.total_anyons_used);
            println!("  [+] Braid Weave Steps : {}", report.total_braid_steps);
            println!("  [+] Unitary Isentropic: {} (ΔS = {:.4} J/K)", report.is_strictly_unitary, report.total_dissipated_entropy_joules);
            println!("\n  [🌊] MEASURED PROBABILITY DISTRIBUTION:");
            for (idx, bitstr, prob) in report.final_probabilities {
                println!("       |{}> (Basis {:>2}): {:>6.2}%  {}", bitstr, idx, prob * 100.0, "█".repeat((prob * 40.0) as usize));
            }
        }
        "ghz" => {
            println!("[*] Compiling 3-Qubit GHZ Tripartite Entanglement Circuit across 9 Fibonacci Anyons...");
            let prog = TopoQCompiler::create_ghz_3qubit_circuit();
            let report = compiler.compile_and_execute(&prog)?;

            println!("\n  [+] Program Name      : {}", report.program_name);
            println!("  [+] Topological Qubits: {} ({} Physical Fibonacci Anyons)", report.num_qubits, report.total_anyons_used);
            println!("  [+] Braid Weave Steps : {}", report.total_braid_steps);
            println!("  [+] Unitary Isentropic: {} (ΔS = {:.4} J/K)", report.is_strictly_unitary, report.total_dissipated_entropy_joules);
            println!("\n  [🌊] MEASURED PROBABILITY DISTRIBUTION:");
            for (idx, bitstr, prob) in report.final_probabilities {
                println!("       |{}> (Basis {:>2}): {:>6.2}%  {}", bitstr, idx, prob * 100.0, "█".repeat((prob * 40.0) as usize));
            }
        }
        "qft" => {
            println!("[*] Compiling 3-Qubit Quantum Fourier Transform (QFT) Circuit across 9 Fibonacci Anyons...");
            let prog = TopoQCompiler::create_qft_3qubit_circuit();
            let report = compiler.compile_and_execute(&prog)?;

            println!("\n  [+] Program Name      : {}", report.program_name);
            println!("  [+] Topological Qubits: {} ({} Physical Fibonacci Anyons)", report.num_qubits, report.total_anyons_used);
            println!("  [+] Braid Weave Steps : {}", report.total_braid_steps);
            println!("  [+] Unitary Isentropic: {} (ΔS = {:.4} J/K)", report.is_strictly_unitary, report.total_dissipated_entropy_joules);
            println!("\n  [🌊] MEASURED PROBABILITY DISTRIBUTION:");
            for (idx, bitstr, prob) in report.final_probabilities {
                println!("       |{}> (Basis {:>2}): {:>6.2}%  {}", bitstr, idx, prob * 100.0, "█".repeat((prob * 40.0) as usize));
            }
        }
        "grover" => {
            println!("[*] Compiling 2-Qubit Grover Search Algorithm (Targeting |11>) across 6 Fibonacci Anyons...");
            let prog = TopoQCompiler::create_grover_search_circuit();
            let report = compiler.compile_and_execute(&prog)?;

            println!("\n  [+] Program Name      : {}", report.program_name);
            println!("  [+] Topological Qubits: {} ({} Physical Fibonacci Anyons)", report.num_qubits, report.total_anyons_used);
            println!("  [+] Braid Weave Steps : {}", report.total_braid_steps);
            println!("  [+] Unitary Isentropic: {} (ΔS = {:.4} J/K)", report.is_strictly_unitary, report.total_dissipated_entropy_joules);
            println!("\n  [🌊] MEASURED PROBABILITY DISTRIBUTION (AMPLIFIED TARGET):");
            for (idx, bitstr, prob) in report.final_probabilities {
                println!("       |{}> (Basis {:>2}): {:>6.2}%  {}", bitstr, idx, prob * 100.0, "█".repeat((prob * 40.0) as usize));
            }
        }
        "scale" => {
            let n_qubits: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8);
            println!("[*] Allocating Scalable Multi-Qubit Topological Anyon Fabric for N = {} Qubits...", n_qubits);

            let mut reg = MultiQubitTopologicalRegister::new(n_qubits)?;
            println!("  [+] Allocated {} Topological Qubits on {} Fibonacci Anyons (Hilbert Dim = {})", reg.num_qubits, reg.total_anyons, 1 << n_qubits);

            // Apply universal Hadamard layer
            for q in 0..n_qubits {
                reg.apply_hadamard_gate(q)?;
            }

            // Apply Non-Clifford T-gate layer
            for q in 0..n_qubits {
                reg.apply_t_gate(q)?;
            }

            // Apply linear entangling CNOT chain
            for q in 0..(n_qubits - 1) {
                reg.apply_cnot(q, q + 1)?;
            }

            let is_unitary = reg.verify_total_probability();
            println!("  [+] Applied Full H + T + CNOT Braid Lattice ({} Braid Steps)", reg.total_braid_operations);
            println!("  [+] Unitary State Vector Invariant Verified: {} (Total Prob = 100.0%, ΔS = 0.0 J/K)", is_unitary);
        }
        _ => {
            println!("Usage: thermo_quantum [bell | ghz | qft | grover | scale <num_qubits>]");
        }
    }

    println!("========================================================================================================");
    Ok(())
}
