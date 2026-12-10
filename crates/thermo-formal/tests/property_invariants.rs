//! Deterministic Zero-Dependency Property & Fuzz Invariant Suite (`thermo-formal`)
//!
//! Uses a reproducible SplitMix64 PRNG to hammer:
//! 1. `TGateOptimizerPipeline` across 300 random 2-3 qubit Clifford+T circuits, verifying
//!    exact statevector equivalence (up to global phase) and non-increasing T-count.
//! 2. `ChlIsomorphismEngine` across 250 random Boolean `LeanPropAst` trees (depth <= 4,
//!    all connectives), verifying zero bit erasure (`total_erased_bits == 0`) AND exhaustive
//!    2^N truth-table equivalence between the compiled reversible Toffoli/Feynman circuit
//!    and direct Boolean AST evaluation.

use std::collections::HashMap;
use std::f64::consts::FRAC_1_SQRT_2;
use thermo_formal::components::reversible_gate::ReversibleGateType;
use thermo_formal::formal::chl_isomorphism::{ChlIsomorphismEngine, LeanPropAst};
use thermo_formal::formal::t_gate_optimizer::{
    CliffordTCircuit, CliffordTGate, TGateOptimizerPipeline,
};

struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }
}

#[derive(Clone, Copy)]
struct C64(f64, f64);

impl C64 {
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1)
    }
    fn sub(self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1)
    }
    fn mul(self, o: Self) -> Self {
        Self(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn conj(self) -> Self {
        Self(self.0, -self.1)
    }
    fn norm_sq(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }
}

/// Independent exact 2^n statevector simulator for Clifford+T circuits
fn simulate_clifford_t(circuit: &CliffordTCircuit, init_basis: usize) -> Vec<C64> {
    let dim = 1usize << circuit.num_qubits;
    let mut state = vec![C64(0.0, 0.0); dim];
    state[init_basis] = C64(1.0, 0.0);

    let t_phase = C64(FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    let tdg_phase = C64(FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
    let s_phase = C64(0.0, 1.0);
    let sdg_phase = C64(0.0, -1.0);
    let z_phase = C64(-1.0, 0.0);

    for g in &circuit.gates {
        match *g {
            CliffordTGate::H(q) => {
                let bit = 1usize << q;
                let inv_sqrt2 = C64(FRAC_1_SQRT_2, 0.0);
                for idx in 0..dim {
                    if (idx & bit) == 0 {
                        let a = state[idx];
                        let b = state[idx | bit];
                        state[idx] = a.add(b).mul(inv_sqrt2);
                        state[idx | bit] = a.sub(b).mul(inv_sqrt2);
                    }
                }
            }
            CliffordTGate::X(q) => {
                let bit = 1usize << q;
                for idx in 0..dim {
                    if (idx & bit) == 0 {
                        state.swap(idx, idx | bit);
                    }
                }
            }
            CliffordTGate::Y(q) => {
                let bit = 1usize << q;
                for idx in 0..dim {
                    if (idx & bit) == 0 {
                        let a = state[idx];
                        let b = state[idx | bit];
                        state[idx] = C64(0.0, -1.0).mul(b);
                        state[idx | bit] = C64(0.0, 1.0).mul(a);
                    }
                }
            }
            CliffordTGate::Z(q) => apply_diag(&mut state, q, z_phase),
            CliffordTGate::S(q) => apply_diag(&mut state, q, s_phase),
            CliffordTGate::Sdg(q) => apply_diag(&mut state, q, sdg_phase),
            CliffordTGate::T(q) => apply_diag(&mut state, q, t_phase),
            CliffordTGate::Tdg(q) => apply_diag(&mut state, q, tdg_phase),
            CliffordTGate::Cnot(c, t) => {
                let cbit = 1usize << c;
                let tbit = 1usize << t;
                for idx in 0..dim {
                    if (idx & cbit) != 0 && (idx & tbit) == 0 {
                        state.swap(idx, idx | tbit);
                    }
                }
            }
            CliffordTGate::Swap(q1, q2) => {
                let b1 = 1usize << q1;
                let b2 = 1usize << q2;
                for idx in 0..dim {
                    if (idx & b1) != 0 && (idx & b2) == 0 {
                        state.swap(idx, (idx ^ b1) | b2);
                    }
                }
            }
            CliffordTGate::Toffoli(c1, c2, t) => {
                let b1 = 1usize << c1;
                let b2 = 1usize << c2;
                let bt = 1usize << t;
                for idx in 0..dim {
                    if (idx & b1) != 0 && (idx & b2) != 0 && (idx & bt) == 0 {
                        state.swap(idx, idx | bt);
                    }
                }
            }
        }
    }
    state
}

fn apply_diag(state: &mut [C64], q: usize, phase: C64) {
    let bit = 1usize << q;
    for (idx, amp) in state.iter_mut().enumerate() {
        if (idx & bit) != 0 {
            *amp = amp.mul(phase);
        }
    }
}

fn states_equal_up_to_global_phase(a: &[C64], b: &[C64]) -> bool {
    let mut inner = C64(0.0, 0.0);
    for (x, y) in a.iter().zip(b.iter()) {
        inner = inner.add(x.conj().mul(*y));
    }
    (inner.norm_sq() - 1.0).abs() < 1e-8
}

#[test]
fn property_t_gate_optimizer_300_random_circuits_preserve_unitary_and_t_count() {
    let mut prng = SplitMix64::new(0x7467_6174_655f_0300);

    for trial in 0..300 {
        let num_qubits = 2 + prng.range(2); // 2 or 3 qubits
        let num_gates = 4 + prng.range(24);
        let mut circuit = CliffordTCircuit::new(num_qubits);

        for _ in 0..num_gates {
            let q = prng.range(num_qubits);
            let q2 = (q + 1 + prng.range(num_qubits - 1)) % num_qubits;
            let g = match prng.range(9) {
                0 => CliffordTGate::H(q),
                1 => CliffordTGate::S(q),
                2 => CliffordTGate::Sdg(q),
                3 => CliffordTGate::T(q),
                4 => CliffordTGate::Tdg(q),
                5 => CliffordTGate::X(q),
                6 => CliffordTGate::Z(q),
                7 => CliffordTGate::Cnot(q, q2),
                _ => CliffordTGate::T(q),
            };
            circuit.add(g);
        }

        let orig_metrics = circuit.compute_metrics();
        let opt = TGateOptimizerPipeline::optimize_circuit(&circuit)
            .unwrap_or_else(|e| panic!("Trial {} optimize_circuit failed: {:?}", trial, e));
        let opt_metrics = opt.compute_metrics();

        // Monotonic T-count invariant (without Toffoli decomposition, T-count must never grow)
        assert!(
            opt_metrics.t_count <= orig_metrics.t_count,
            "Trial {} increased T-count from {} to {}",
            trial,
            orig_metrics.t_count,
            opt_metrics.t_count
        );

        // Verify exact unitary equivalence across computational basis states
        let dim = 1usize << num_qubits;
        for basis in 0..dim {
            let s_orig = simulate_clifford_t(&circuit, basis);
            let s_opt = simulate_clifford_t(&opt, basis);
            assert!(
                states_equal_up_to_global_phase(&s_orig, &s_opt),
                "Trial {} basis |{:b}> semantic mismatch after optimization!",
                trial,
                basis
            );
        }
    }
}

fn gen_random_prop(prng: &mut SplitMix64, depth: usize, var_names: &[&str]) -> LeanPropAst {
    if depth == 0 {
        match prng.range(4) {
            0 => LeanPropAst::True,
            1 => LeanPropAst::False,
            _ => LeanPropAst::Var(var_names[prng.range(var_names.len())].to_string()),
        }
    } else {
        match prng.range(8) {
            0 => LeanPropAst::True,
            1 => LeanPropAst::False,
            2 => LeanPropAst::Var(var_names[prng.range(var_names.len())].to_string()),
            3 => LeanPropAst::Not(Box::new(gen_random_prop(prng, depth - 1, var_names))),
            4 => LeanPropAst::And(
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
            ),
            5 => LeanPropAst::Or(
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
            ),
            6 => LeanPropAst::Implies(
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
            ),
            _ => LeanPropAst::Iff(
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
                Box::new(gen_random_prop(prng, depth - 1, var_names)),
            ),
        }
    }
}

fn eval_prop_direct(ast: &LeanPropAst, env: &HashMap<String, bool>) -> bool {
    match ast {
        LeanPropAst::True => true,
        LeanPropAst::False => false,
        LeanPropAst::Var(v) => *env.get(v).unwrap_or(&false),
        LeanPropAst::Not(p) => !eval_prop_direct(p, env),
        LeanPropAst::And(a, b) => eval_prop_direct(a, env) && eval_prop_direct(b, env),
        LeanPropAst::Or(a, b) => eval_prop_direct(a, env) || eval_prop_direct(b, env),
        LeanPropAst::Implies(a, b) => !eval_prop_direct(a, env) || eval_prop_direct(b, env),
        LeanPropAst::Iff(a, b) => eval_prop_direct(a, env) == eval_prop_direct(b, env),
    }
}

#[test]
fn property_chl_isomorphism_250_random_propositions_exhaustive_truth_table_parity() {
    let mut prng = SplitMix64::new(0x6368_6c5f_0250);
    let var_pool = ["x0", "x1", "x2", "x3"];
    let mut engine = ChlIsomorphismEngine::new();

    for trial in 0..250 {
        let depth = 1 + prng.range(3); // depth 1..=3
        let ast = gen_random_prop(&mut prng, depth, &var_pool);
        let report = engine
            .compile_proposition_to_circuit(&ast)
            .unwrap_or_else(|e| panic!("Trial {} CHL compile failed: {:?}", trial, e));

        assert_eq!(report.total_erased_bits, 0);
        assert!(report.is_sub_landauer_sound);
        assert_eq!(report.theoretical_dissipation_joules, 0.0);

        // Exhaustively verify all 2^4 = 16 truth assignments
        for mask in 0..(1usize << var_pool.len()) {
            let mut env = HashMap::new();
            let mut regs = report.initial_register_values.clone();
            for (bit_idx, &vname) in var_pool.iter().enumerate() {
                let val = ((mask >> bit_idx) & 1) == 1;
                env.insert(vname.to_string(), val);
                if let Some(&reg_idx) = engine.var_map.get(vname) {
                    regs[reg_idx] = val;
                }
            }

            // Execute compiled reversible gates
            for stage in &report.circuit_stages {
                match stage.gate_type {
                    ReversibleGateType::FeynmanCNot | ReversibleGateType::BennettClocking => {
                        regs[stage.target_a_reg] ^= regs[stage.control_reg];
                    }
                    ReversibleGateType::ToffoliCCNot => {
                        let ctrl = regs[stage.control_reg] && regs[stage.target_b_reg];
                        regs[stage.target_a_reg] ^= ctrl;
                    }
                    ReversibleGateType::FredkinCSwap => {
                        if regs[stage.control_reg] {
                            regs.swap(stage.target_a_reg, stage.target_b_reg);
                        }
                    }
                }
            }

            let circuit_out = regs[report.output_register];
            let expected_out = eval_prop_direct(&ast, &env);
            assert_eq!(
                circuit_out, expected_out,
                "Trial {} mask {:04b} mismatch for AST {:?}",
                trial, mask, ast
            );
        }
    }
}
