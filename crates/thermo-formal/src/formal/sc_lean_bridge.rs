//! Real Lean 4 Interactive Theorem Prover Kernel Bridge (`sc_lean_bridge`)
//!
//! Provides direct integration with the Lean 4 proof assistant kernel (`lake env lean` / `lean`),
//! using `formal_lean/FormalLean.lean` as the single source of truth and emitting focused,
//! instance-specific proof obligations (`import FormalLean`) derived from actual Rust computations
//! (Clifford+T phase reductions, CHL proposition AST lowerings, and TheoremTree node goals).

use crate::components::reversible_gate::ReversibleGateType;
use crate::formal::chl_isomorphism::{LeanPropAst, ReversibleCircuitStage};
use crate::formal::sc_benchmark_ledger::BenchmarkOutcome;
use crate::types::errors::ThermoSimError;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// Canonical list of all machine-checked theorems in `formal_lean/FormalLean.lean`
pub const CANONICAL_FORMAL_LEAN_THEOREMS: &[&str] = &[
    // 0. Constructivist Bedrock (15 theorems)
    "church_to_bool_true",
    "church_to_bool_false",
    "church_not_sound",
    "church_and_sound",
    "church_or_sound",
    "church_xor_sound",
    "church_to_nat_zero",
    "church_to_nat_succ",
    "not_via_nand",
    "and_via_nand",
    "or_via_nand",
    "xor_via_nand",
    "half_adder_arithmetic_soundness",
    "full_adder_arithmetic_soundness",
    "ripple_carry_step_sound",
    // 1. Clifford+T Diagonal Phase Polynomial Invariants
    "t_fuse_s",
    "s_fuse_z",
    "t_fuse_z",
    "z_fuse_identity",
    "t_fuse_identity",
    "t_periodicity",
    "t_cancel_inverse",
    "s_cancel_inverse",
    "t_s_commute",
    "t_z_commute",
    // 2. Inductive Clifford+T Phase Sequence Reduction (Obligation A)
    "foldPhases_nil",
    "foldPhases_cons",
    "foldPhases_append",
    "foldPhases_fuse_two_t",
    "foldPhases_fuse_four_t",
    "foldPhases_cancel_inverse",
    // 3. Sub-Landauer Reversible Logic Involutions
    "feynman_cnot_self_inverse",
    "toffoli_self_inverse",
    "fredkin_self_inverse",
    "de_morgan_or_via_and",
    "de_morgan_and_via_or",
    "implies_via_or",
    "xor_involution",
    "xor_commutative",
    // 4. Inductive Proposition AST Lowering (Obligation B)
    "lowerToNotAnd_sound",
    "evalAst_or_de_morgan",
    "evalAst_xor_sound",
    "evalAst_xor_involution",
    "evalAst_double_not",
    // 5. Artin Braid Group B_3 Algebra & Fibonacci Fusion Invariants (Obligation C)
    "braidEq_preserves_exponent_sum",
    "yang_baxter_braid_sound",
    "fibonacci_fusion_step",
    "fibonacci_fusion_dimension_sound",
    // 6. Reversible Gate Bijectivity & CompCert-Thermo Pass Soundness (Obligation D)
    "toffoliGate_bijective",
    "fredkinGate_bijective",
    "feynmanGate_bijective",
    "execRevInstr_involutive",
    "execRevProg_reverse_inv",
    "compcert_thermo_bijective",
    "compcert_thermo_opt_sound",
    "compcert_thermo_opt_monotonic_cost",
];

/// Audit Receipt for a Lean 4 Machine-Checked Formal Verification run
#[derive(Debug, Clone)]
pub struct LeanVerificationReceipt {
    pub proof_id: String,
    pub lean_module_path: String,
    pub lean_version: String,
    pub theorem_names: Vec<String>,
    pub outcome: BenchmarkOutcome,
    pub kernel_stdout: String,
    pub kernel_stderr: String,
    pub execution_time_micros: u128,
    pub hmac_seal: String,
}

/// The Lean 4 Machine-Checked Kernel Verifier (Isolated to thermo_sim/formal_lean)
pub struct LeanKernelVerifier {
    pub formal_lean_root: PathBuf,
    pub output_dir: Option<PathBuf>,
}

impl Default for LeanKernelVerifier {
    fn default() -> Self {
        Self {
            formal_lean_root: Self::resolve_formal_lean_root(),
            output_dir: None,
        }
    }
}

impl LeanKernelVerifier {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolve `formal_lean/` portably:
    /// 1. `THERMO_SIM_LEAN_ROOT` environment variable if set
    /// 2. Walk up from `CARGO_MANIFEST_DIR` looking for `formal_lean`
    /// 3. Fallback to relative `formal_lean`
    pub fn resolve_formal_lean_root() -> PathBuf {
        if let Ok(env_root) = std::env::var("THERMO_SIM_LEAN_ROOT") {
            let p = PathBuf::from(env_root);
            if !p.as_os_str().is_empty() {
                return p;
            }
        }
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for ancestor in manifest_dir.ancestors() {
            let candidate = ancestor.join("formal_lean");
            if candidate.is_dir() {
                return candidate;
            }
        }
        PathBuf::from("formal_lean")
    }

    /// Configure an explicit directory for generated `.lean` proof files (e.g. a temp dir in tests)
    pub fn with_output_dir(mut self, dir: PathBuf) -> Self {
        self.output_dir = Some(dir);
        self
    }

    /// Check if the Lean 4 toolchain is installed and accessible on PATH.
    /// Runs from `formal_lean/` when present so `elan` resolves `formal_lean/lean-toolchain`
    /// even when no global default toolchain is configured (`--default-toolchain none`).
    pub fn check_lean_installed() -> bool {
        let mut cmd = Command::new("lean");
        cmd.arg("--version");
        let root = Self::resolve_formal_lean_root();
        if root.is_dir() {
            cmd.current_dir(root);
        }
        cmd.output()
            .map(|out| out.status.success())
            .unwrap_or(false)
    }

    /// Check if `lake` is installed and accessible on PATH.
    /// Runs from `formal_lean/` when present so `elan` resolves `formal_lean/lean-toolchain`.
    pub fn check_lake_installed() -> bool {
        let mut cmd = Command::new("lake");
        cmd.arg("--version");
        let root = Self::resolve_formal_lean_root();
        if root.is_dir() {
            cmd.current_dir(root);
        }
        cmd.output()
            .map(|out| out.status.success())
            .unwrap_or(false)
    }

    /// Machine-check a Lean 4 formal specification script through the Lean kernel.
    /// When `lean_code` imports `FormalLean`, uses `lake env lean` (building `FormalLean`
    /// if its `.olean` artifact is missing) so `FormalLean.lean` serves as the single source of truth.
    pub fn verify_proof_script(
        &self,
        module_name: &str,
        theorem_names: &[&str],
        lean_code: &str,
    ) -> Result<LeanVerificationReceipt, ThermoSimError> {
        let start = Instant::now();

        // 1. Anti-Bypass Static Analysis: Reject unproven axioms, sorry, or admit
        let has_sorry = lean_code.contains("sorry") || lean_code.contains("admit");
        let has_axiom = lean_code.lines().any(|l| {
            let t = l.trim();
            t.starts_with("axiom ") || t.starts_with("axiom\t")
        });

        // 2. Anti-Bypass Theorem Existence Check: Ensure all declared theorems are referenced
        //    either as a local `theorem <name>` definition or an explicit `@FormalLean.<name>` witness.
        let missing_theorems: Vec<&str> = theorem_names
            .iter()
            .copied()
            .filter(|name| {
                !lean_code.contains(&format!("theorem {}", name))
                    && !lean_code.contains(&format!("@FormalLean.{}", name))
            })
            .collect();

        if has_sorry {
            return Ok(LeanVerificationReceipt {
                proof_id: format!("LEAN4_PROOF_{}", module_name),
                lean_module_path: "".to_string(),
                lean_version: "Lean 4".to_string(),
                theorem_names: theorem_names.iter().map(|s| s.to_string()).collect(),
                outcome: BenchmarkOutcome::Break(
                    "Lean 4 Security Refusal: Unproven 'sorry' or 'admit' detected in proof script"
                        .to_string(),
                ),
                kernel_stdout: "".to_string(),
                kernel_stderr: "Security refusal: sorry detected".to_string(),
                execution_time_micros: start.elapsed().as_micros(),
                hmac_seal: "0".to_string(),
            });
        }

        if has_axiom {
            return Ok(LeanVerificationReceipt {
                proof_id: format!("LEAN4_PROOF_{}", module_name),
                lean_module_path: "".to_string(),
                lean_version: "Lean 4".to_string(),
                theorem_names: theorem_names.iter().map(|s| s.to_string()).collect(),
                outcome: BenchmarkOutcome::Break(
                    "Lean 4 Security Refusal: Custom unverified 'axiom' declaration detected in proof script"
                        .to_string(),
                ),
                kernel_stdout: "".to_string(),
                kernel_stderr: "Security refusal: axiom detected".to_string(),
                execution_time_micros: start.elapsed().as_micros(),
                hmac_seal: "0".to_string(),
            });
        }

        if !missing_theorems.is_empty() {
            return Ok(LeanVerificationReceipt {
                proof_id: format!("LEAN4_PROOF_{}", module_name),
                lean_module_path: "".to_string(),
                lean_version: "Lean 4".to_string(),
                theorem_names: theorem_names.iter().map(|s| s.to_string()).collect(),
                outcome: BenchmarkOutcome::Break(format!(
                    "Lean 4 Security Refusal: Declared theorem(s) not found in script: {:?}",
                    missing_theorems
                )),
                kernel_stdout: "".to_string(),
                kernel_stderr: format!("Missing theorem definitions: {:?}", missing_theorems),
                execution_time_micros: start.elapsed().as_micros(),
                hmac_seal: "0".to_string(),
            });
        }

        // Target path under configured output_dir or thermo_sim/formal_lean/Generated/<module_name>.lean
        let generated_dir = self
            .output_dir
            .clone()
            .unwrap_or_else(|| self.formal_lean_root.join("Generated"));
        if !generated_dir.exists() {
            fs::create_dir_all(&generated_dir).map_err(|e| {
                ThermoSimError::DagDependencyViolation {
                    target_node: "FormalLeanGeneratedDir".to_string(),
                    missing_prerequisite_node: "Filesystem".to_string(),
                    reason: format!("Failed to create FormalLean Generated dir: {}", e),
                }
            })?;
        }

        let lean_file_path = generated_dir.join(format!("{}.lean", module_name));
        fs::write(&lean_file_path, lean_code).map_err(|e| {
            ThermoSimError::DagDependencyViolation {
                target_node: lean_file_path.to_string_lossy().to_string(),
                missing_prerequisite_node: "FilesystemWrite".to_string(),
                reason: format!("Failed to write Lean proof file: {}", e),
            }
        })?;

        let imports_formal_lean = lean_code
            .lines()
            .any(|l| l.trim().starts_with("import FormalLean"));

        // Ensure FormalLean.olean is built when importing FormalLean
        if imports_formal_lean && Self::check_lake_installed() {
            let olean_path = self
                .formal_lean_root
                .join(".lake")
                .join("build")
                .join("lib")
                .join("lean")
                .join("FormalLean.olean");
            if !olean_path.exists() {
                let _ = Command::new("lake")
                    .arg("build")
                    .current_dir(&self.formal_lean_root)
                    .output();
            }
        }

        // Invoke Lean 4 kernel: prefer `lake env lean` when importing FormalLean so LEAN_PATH resolves FormalLean.olean
        let output = if imports_formal_lean && Self::check_lake_installed() {
            Command::new("lake")
                .args(["env", "lean"])
                .arg(&lean_file_path)
                .current_dir(&self.formal_lean_root)
                .output()
        } else {
            Command::new("lean")
                .arg(&lean_file_path)
                .current_dir(&self.formal_lean_root)
                .output()
        }
        .map_err(|e| ThermoSimError::DagDependencyViolation {
            target_node: "LeanKernelExecution".to_string(),
            missing_prerequisite_node: "LeanExecutable".to_string(),
            reason: format!("Failed to invoke lean compiler: {}", e),
        })?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let elapsed = start.elapsed().as_micros();

        let has_warning = stderr.contains("warning:") || stdout.contains("warning:");
        let is_verified = output.status.success()
            && !stderr.contains("error:")
            && !stdout.contains("error:")
            && !has_warning;

        let outcome = if is_verified {
            BenchmarkOutcome::Hold
        } else {
            let err_msg = if !stderr.is_empty() {
                stderr.clone()
            } else {
                stdout.clone()
            };
            BenchmarkOutcome::Break(format!(
                "Lean 4 Kernel Proof Refusal: {}",
                err_msg
                    .lines()
                    .next()
                    .unwrap_or("Unknown verification failure")
            ))
        };

        let mut ver_cmd = Command::new("lean");
        ver_cmd.arg("--version");
        if self.formal_lean_root.is_dir() {
            ver_cmd.current_dir(&self.formal_lean_root);
        }
        let lean_ver = ver_cmd
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Lean 4".to_string());

        // Compute real cryptographic HMAC-SHA256 seal over Lean source digest, theorems, version, and outcome
        let code_sha256 = crate::engine::proof_certificate::sha256_digest(lean_code.as_bytes());
        let outcome_tag = match &outcome {
            BenchmarkOutcome::Hold => "HOLD",
            BenchmarkOutcome::Break(_) => "BREAK",
            BenchmarkOutcome::Open(_) => "OPEN",
        };
        let seal_payload = format!(
            "LEAN4_SEAL|MOD={}|VER={}|CODE_SHA256={}|THEOREMS={}|OUTCOME={}",
            module_name,
            lean_ver,
            code_sha256,
            theorem_names.join(","),
            outcome_tag
        );
        let (signing_key, _) = crate::engine::proof_certificate::resolve_signing_key();
        let hmac_seal =
            crate::engine::proof_certificate::hmac_sha256(&signing_key, seal_payload.as_bytes());

        Ok(LeanVerificationReceipt {
            proof_id: format!("LEAN4_PROOF_{}", module_name),
            lean_module_path: lean_file_path.to_string_lossy().to_string(),
            lean_version: lean_ver,
            theorem_names: theorem_names.iter().map(|s| s.to_string()).collect(),
            outcome,
            kernel_stdout: stdout,
            kernel_stderr: stderr,
            execution_time_micros: elapsed,
            hmac_seal,
        })
    }

    /// Generate a focused `import FormalLean` verification script referencing only the
    /// specified canonical theorems from `formal_lean/FormalLean.lean` (zero template duplication).
    pub fn generate_node_verification_script(module_name: &str, theorem_names: &[&str]) -> String {
        let mut script = format!(
            "import FormalLean\n\n\
             namespace FormalLean.Generated.{}\n\n\
             /-!\n\
               # Focused Theorem Verification Obligation ({})\n\
               Imports canonical proofs from `FormalLean` (single source of truth)\n\
               and type-checks each declared theorem goal against the Lean 4 kernel.\n\
             -/\n\n",
            module_name, module_name
        );

        for thm in theorem_names {
            script.push_str(&format!("example := @FormalLean.{}\n", thm));
        }

        script.push_str(&format!("\nend FormalLean.Generated.{}\n", module_name));
        script
    }

    /// Generate a full Frontier verification obligation script importing `FormalLean`
    /// as the single source of truth (no duplicated definitions).
    pub fn generate_frontier_proof_suite(module_name: &str) -> String {
        Self::generate_node_verification_script(module_name, CANONICAL_FORMAL_LEAN_THEOREMS)
    }

    /// Emit an instance-specific Lean 4 proof obligation derived from an actual Rust
    /// `t_gate_optimizer` phase-reduction pass, proving that folding `input_phases` modulo 8
    /// equals `reduced_phase` (and matches `output_phases`).
    pub fn generate_phase_reduction_obligation(
        module_name: &str,
        input_phases: &[u8],
        output_phases: &[u8],
    ) -> String {
        let fmt_list = |xs: &[u8]| -> String {
            let items: Vec<String> = xs.iter().map(|v| v.to_string()).collect();
            format!("[{}]", items.join(", "))
        };
        let in_list = fmt_list(input_phases);
        let out_list = fmt_list(output_phases);
        let reduced: u8 = input_phases
            .iter()
            .fold(0u8, |acc, &x| acc.wrapping_add(x) % 8);

        format!(
            "import FormalLean\n\n\
             namespace FormalLean.Generated.{mod_name}\n\n\
             /-!\n\
             \x20\x20# Instance-Specific Clifford+T Phase Reduction Obligation\n\
             \x20\x20Derived directly from a Rust `t_gate_optimizer` pass.\n\
             -/\n\n\
             theorem instance_phase_reduction_sound :\n\
             \x20\x20FormalLean.foldPhases {in_list} = FormalLean.foldPhases {out_list} := rfl\n\n\
             theorem instance_phase_target_exact :\n\
             \x20\x20FormalLean.foldPhases {in_list} = {reduced} := rfl\n\n\
             theorem instance_phase_suffix_invariant (suffix : List Nat) :\n\
             \x20\x20FormalLean.foldPhases ({in_list} ++ suffix) = FormalLean.foldPhases ({out_list} ++ suffix) := by\n\
             \x20\x20simp only [FormalLean.foldPhases_append, instance_phase_reduction_sound]\n\n\
             end FormalLean.Generated.{mod_name}\n",
            mod_name = module_name,
            in_list = in_list,
            out_list = out_list,
            reduced = reduced,
        )
    }

    /// Convert a Rust `LeanPropAst` (from `chl_isomorphism.rs`) into a concrete `FormalLean.PropAst`
    /// Lean 4 term using deterministic variable indexing.
    pub fn encode_prop_ast_to_lean(ast: &LeanPropAst) -> (String, BTreeMap<String, usize>) {
        fn collect(node: &LeanPropAst, map: &mut BTreeMap<String, usize>) {
            match node {
                LeanPropAst::Var(name) => {
                    if !map.contains_key(name) {
                        let next = map.len();
                        map.insert(name.clone(), next);
                    }
                }
                LeanPropAst::Not(inner) => collect(inner, map),
                LeanPropAst::And(l, r)
                | LeanPropAst::Or(l, r)
                | LeanPropAst::Implies(l, r)
                | LeanPropAst::Iff(l, r) => {
                    collect(l, map);
                    collect(r, map);
                }
                LeanPropAst::True | LeanPropAst::False => {}
            }
        }

        fn emit(node: &LeanPropAst, map: &BTreeMap<String, usize>) -> String {
            match node {
                LeanPropAst::True => "(FormalLean.PropAst.Const true)".to_string(),
                LeanPropAst::False => "(FormalLean.PropAst.Const false)".to_string(),
                LeanPropAst::Var(name) => format!("(FormalLean.PropAst.Var {})", map[name]),
                LeanPropAst::Not(inner) => {
                    format!("(FormalLean.PropAst.Not {})", emit(inner, map))
                }
                LeanPropAst::And(l, r) => {
                    format!("(FormalLean.PropAst.And {} {})", emit(l, map), emit(r, map))
                }
                LeanPropAst::Or(l, r) => {
                    format!("(FormalLean.PropAst.Or {} {})", emit(l, map), emit(r, map))
                }
                LeanPropAst::Implies(l, r) => {
                    format!(
                        "(FormalLean.PropAst.Implies {} {})",
                        emit(l, map),
                        emit(r, map)
                    )
                }
                LeanPropAst::Iff(l, r) => {
                    format!("(FormalLean.PropAst.Iff {} {})", emit(l, map), emit(r, map))
                }
            }
        }

        let mut map = BTreeMap::new();
        collect(ast, &mut map);
        let term = emit(ast, &map);
        (term, map)
    }

    /// Emit an instance-specific Lean 4 proof obligation derived from an actual Rust
    /// `chl_isomorphism::LeanPropAst`, proving semantic preservation of lowering to primitive
    /// `Not`/`And` gates across ALL variable environments.
    pub fn generate_prop_lowering_obligation(module_name: &str, ast: &LeanPropAst) -> String {
        let (lean_term, var_map) = Self::encode_prop_ast_to_lean(ast);
        let var_doc: Vec<String> = var_map
            .iter()
            .map(|(k, v)| format!("{} -> Var {}", k, v))
            .collect();

        format!(
            "import FormalLean\n\n\
             namespace FormalLean.Generated.{}\n\n\
             /-!\n\
               # Instance-Specific CHL Proposition Lowering Obligation\n\
               Variable mapping: [{}]\n\
             -/\n\n\
             def targetAst : FormalLean.PropAst :=\n\
               {}\n\n\
             theorem instance_prop_lowering_sound (env : Nat -> Bool) :\n\
               FormalLean.evalAst env (FormalLean.lowerToNotAnd targetAst) =\n\
               FormalLean.evalAst env targetAst :=\n\
               FormalLean.lowerToNotAnd_sound targetAst env\n\n\
             end FormalLean.Generated.{}\n",
            module_name,
            var_doc.join(", "),
            lean_term,
            module_name
        )
    }

    /// Emit a complete instance-specific Lean 4 proof obligation for a synthesized Foundry
    /// deliverable (`import FormalLean`), proving:
    /// 1. Timing closure (`delay_ps <= period_ps`)
    /// 2. CHL `PropAst` lowering soundness (`lowerToNotAnd_sound`)
    /// 3. Well-formedness, bijectivity (0 bit erasure), and peephole optimization soundness
    ///    of the target's actual `CompCert-Thermo` reversible gate pipeline.
    pub fn generate_foundry_target_obligation(
        namespace_id: &str,
        module_name: &str,
        delay_ps: u64,
        period_ps: u64,
        ast: &LeanPropAst,
        stages: &[ReversibleCircuitStage],
    ) -> String {
        let (lean_term, var_map) = Self::encode_prop_ast_to_lean(ast);
        let var_doc: Vec<String> = var_map
            .iter()
            .map(|(k, v)| format!("{} -> Var {}", k, v))
            .collect();

        let rev_instrs: Vec<String> = stages
            .iter()
            .map(|s| match s.gate_type {
                ReversibleGateType::ToffoliCCNot => format!(
                    "FormalLean.RevInstr.toffoli {} {} {}",
                    s.control_reg, s.target_b_reg, s.target_a_reg
                ),
                ReversibleGateType::FredkinCSwap => format!(
                    "FormalLean.RevInstr.fredkin {} {} {}",
                    s.control_reg, s.target_a_reg, s.target_b_reg
                ),
                ReversibleGateType::FeynmanCNot | ReversibleGateType::BennettClocking => format!(
                    "FormalLean.RevInstr.feynman {} {}",
                    s.control_reg, s.target_a_reg
                ),
            })
            .collect();

        let prog_list = if rev_instrs.is_empty() {
            "[]".to_string()
        } else {
            format!("[\n    {}\n  ]", rev_instrs.join(",\n    "))
        };

        format!(
            "import FormalLean\n\n\
             namespace FormalLean.Foundry.{ns}\n\n\
             /-!\n\
               # Machine-Checked Foundry Proof Obligation: `{mod_name}`\n\
               Variable mapping: [{vars}]\n\
               Compiled reversible stages: {stage_count}\n\
             -/\n\n\
             /-- Timing closure proof obligation derived from TacticMorphogenesisEngine -/\n\
             theorem foundry_timing_closure : {delay} <= {period} := by omega\n\n\
             /-- Target CHL Proposition AST -/\n\
             def foundryAst : FormalLean.PropAst :=\n\
               {ast_term}\n\n\
             /-- Instance CHL lowering soundness across all variable assignments -/\n\
             theorem foundry_prop_lowering_sound (env : Nat -> Bool) :\n\
               FormalLean.evalAst env (FormalLean.lowerToNotAnd foundryAst) =\n\
               FormalLean.evalAst env foundryAst :=\n\
               FormalLean.lowerToNotAnd_sound foundryAst env\n\n\
             /-- Compiled CompCert-Thermo reversible register pipeline -/\n\
             def foundryRevProg : List FormalLean.RevInstr :=\n\
               {prog}\n\n\
             /-- Register-distinctness well-formedness of every compiled reversible stage -/\n\
             theorem foundry_rev_prog_wf : FormalLean.wfProg foundryRevProg := by\n\
             \x20\x20dsimp [foundryRevProg, FormalLean.wfProg, FormalLean.wfInstr]\n\
             \x20\x20decide\n\n\
             /-- Full bijectivity (zero logical bit erasure) of the compiled CompCert-Thermo pipeline -/\n\
             theorem foundry_compcert_bijective :\n\
               FormalLean.IsBijective (FormalLean.execRevProg foundryRevProg) :=\n\
               FormalLean.compcert_thermo_bijective foundryRevProg foundry_rev_prog_wf\n\n\
             /-- Semantic preservation of CompCert-Thermo peephole pass on this target -/\n\
             theorem foundry_compcert_opt_sound (rf : Nat -> Bool) :\n\
               FormalLean.execRevProg (FormalLean.optCancelAdjacent foundryRevProg) rf =\n\
               FormalLean.execRevProg foundryRevProg rf :=\n\
               FormalLean.compcert_thermo_opt_sound foundryRevProg foundry_rev_prog_wf rf\n\n\
             /-- Monotonic energy/gate-count bound of CompCert-Thermo peephole optimization -/\n\
             theorem foundry_compcert_opt_monotonic :\n\
               (FormalLean.optCancelAdjacent foundryRevProg).length <= foundryRevProg.length :=\n\
               FormalLean.compcert_thermo_opt_monotonic_cost foundryRevProg\n\n\
             end FormalLean.Foundry.{ns}\n",
            ns = namespace_id,
            mod_name = module_name,
            vars = var_doc.join(", "),
            stage_count = rev_instrs.len(),
            delay = delay_ps,
            period = period_ps,
            ast_term = lean_term,
            prog = prog_list,
        )
    }
}
