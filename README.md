# `thermo_sim` — Physics-Grounded Hardware Simulator & Formal Verification Workspace

`thermo_sim` is a zero-dependency Rust Cargo workspace coupled with a Lean 4 formal proof package (`formal_lean/`). It models semiconductor physics, cycle-discrete CPU/memory/interconnect execution, cryptographic proof certificates, Clifford+T circuit optimization, Curry-Howard-Landauer (CHL) proposition-to-circuit compilation, Verilog RTL synthesis, and machine-checked Lean 4 verification under strict **fail-closed / zero-mock** discipline (see [docs/VERIFICATION_PARADIGM.md](docs/VERIFICATION_PARADIGM.md)).

## Workspace Architecture

The repository is organized as an acyclic 4-crate Cargo workspace with **zero external `crates.io` dependencies** (including a hardened RFC 8259 JSON escaping/parsing helper in `thermo-sim::json_util` with round-trip tests):

```
thermo_sim/
├── Cargo.toml                  # Virtual Cargo workspace (edition 2024)
├── crates/
│   ├── thermo-physics/         # Zero-dep physical units, constants, errors, PDN, cooling,
│   │                           # transistor/CMOS/SRAM/cache/DRAM/NVMe/GPU/CXL models, PhysicsDag
│   ├── thermo-sim/             # ISA, ClockCycleEngine (coupled PDN + cooling per cycle),
│   │                           # ProofCertificate (RFC 2104 HMAC-SHA256, real UTC timestamps),
│   │                           # ProjectLibraryManager, NativeBinaryExporter,
│   │                           # trace_export (CSV, Chrome Trace JSON, VCD), json_util
│   ├── thermo-formal/          # Clifford+T optimizer, CHL isomorphism, CompCert-Thermo,
│   │                           # TacticMorphogenesis (IEEE 1364-2001 Verilog RTL),
│   │                           # Independent verifiers (JIT, Verilog RTL, Memory, Benchmark),
│   │                           # LeanKernelVerifier (sc_lean_bridge), TheoremTree, Foundry
│   └── thermo-cli/             # CLI binaries: thermo_sim, run_on_host_cpu, thermo_library,
│                               # thermo_tree, thermo_foundry, thermo_quantum
├── formal_lean/                # Lean 4.33.0 Lake package (`FormalLean.lean` single source of truth)
├── artifacts/
│   ├── dag/                    # Epistemic manifest viewer & checked-in snapshot
│   └── foundry/                # Checked-in synthesizable Verilog-2001 RTL & genesis certs
├── library/projects/           # Registered hardware projects (001, 002, 004; see docs/)
├── docs/                       # Roadmap, verification paradigm, work ratio, subagent guide
├── check.ps1                   # Local verification harness mirroring CI
└── deploy.ps1                  # End-to-end build, test, simulation & host runner script
```

### Feature Flags

- **Default build (`cargo test --workspace`)**: 100% grounded physics, simulation, trace export, formal verification, Lean 4 kernel bridge, and Verilog synthesis.
- **`experimental` feature (`--all-features` / `--features experimental`)**: Opt-in gate for speculative/conceptual modules in `thermo-formal` (`hybrid_mesh`, `photonic_crossbar`, `pqc_ledger`, `quantum_vqe`) and Tier 5/6 speculative horizon synthesis (`H11`–`H18`) in `TheoremTree`.

## Quick Start

### Build, Lint & Test

```bash
# Formatting & Clippy (zero warnings enforced)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run all tests (default grounded features & experimental features)
cargo test --workspace
cargo test --workspace --all-features

# Build Lean 4 formal proofs (requires Lean 4 / Lake)
cd formal_lean && lake build && cd ..

# Run Lean-required integration tests (fail-closed if lean is missing)
THERMO_SIM_REQUIRE_LEAN=1 cargo test -p thermo-formal --test formal_and_verifiers --test theorem_tree
```

On Windows PowerShell, `./check.ps1` runs all local gates (formatting, clippy, Lean 4 build when installed, workspace tests, and external Verilog lint when `verilator`/`iverilog`/`yosys` is available).

### CLI Binaries

```bash
# Cycle-by-cycle simulation with coupled PDN droop, cooling, and optional trace exports
cargo run --bin thermo_sim -- --trace-csv trace.csv --trace-json trace.json --trace-vcd trace.vcd

# Runtime-dispatched host SIMD kernel benchmark (AVX-512 / AVX2 / NEON / scalar)
# Reports honest min/p50/p95 host latency, RDTSC cycles (x86_64), bit-exact parity & sim deltas
cargo run --release --bin run_on_host_cpu

# Browse / inspect / test the Agent Project Library
cargo run --bin thermo_library -- list

# Inspect Theorem DAG status and frontiers (add `--features experimental` for Tier 5/6)
cargo run --bin thermo_tree -- status

# Manufacture verified Verilog-2001 RTL + Genesis Proof Certificate
cargo run --bin thermo_foundry -- build streaming-predictor

# Run Clifford+T optimizer, stratified benchmark campaign, and independent verifiers
cargo run --bin thermo_quantum -- verify-all
```

### Configuration Environment Variables

- `THERMO_SIM_LEAN_ROOT`: Optional override for the `formal_lean/` directory (defaults to resolving relative to `CARGO_MANIFEST_DIR`).
- `THERMO_SIM_HMAC_KEY`: Optional HMAC-SHA256 signing key for `ProofCertificate` and Lean verification seals (defaults to a clearly labeled `DEV_FALLBACK` key; never claims production attestation without a configured key).
- `THERMO_SIM_REQUIRE_LEAN=1`: Makes Lean-gated integration tests fail-closed if `lean` is unavailable on `PATH`.

## Honest Verified vs. Experimental Feature Matrix

| Subsystem | Status | Verification Method |
| --- | --- | --- |
| Semiconductor physics, Landauer/Boltzmann/oxide/RC/PDN/cooling refusal models (`thermo-physics`) | **Grounded** | 23 physics & component refusal/pass integration tests |
| Cycle-discrete `ClockCycleEngine` with per-cycle PDN droop & thermal stepping (`thermo-sim`) | **Grounded** | 27 system/engine tests + real cycle traces |
| CSV, Chrome Trace JSON & IEEE 1364 VCD trace exporters + RFC 8259 `json_util` (`thermo-sim`) | **Grounded** | 6 unit tests + project library round-trip integration test |
| Host CPU SIMD runner (`run_on_host_cpu`) | **Grounded (Measured)** | Runtime-dispatched AVX-512/AVX2/NEON/scalar, warmup + 1,000 samples, bit-exact parity, honest deltas (no RAPL without OS privileges) |
| Native JIT memory execution (`hardware_deployer`) | **Fail-Closed Stub** | Returns explicit `Err(ThermoSimError::UnsupportedHardwareOperation)` (never fabricates results) |
| Clifford+T optimizer, CHL isomorphism, independent JIT/Verilog/Memory verifiers (`thermo-formal`) | **Grounded** | Exhaustive truth-table, stratified campaign & corruption-detection tests |
| Lean 4 formal proofs (`formal_lean/FormalLean.lean` + `sc_lean_bridge`) | **Machine-Checked (Lean 4.33.0)** | 48 canonical theorems (Church/adders, `foldPhases_append`, `lowerToNotAnd_sound`, Artin braid group $B_3$ equivalence & abelianization invariant) + instance-specific `import FormalLean` proof obligations |
| Verilog-2001 RTL synthesis (`tactic_morphogenesis`, `foundry`, `artifacts/foundry/*.v`) | **Grounded** | Parameterized IEEE 1364-2001 RTL validated by Rust structural linter & CI `iverilog` + `verilator` |
| `hybrid_mesh`, `photonic_crossbar`, `pqc_ledger`, `quantum_vqe`, Tier 5/6 horizons | **Experimental (`--features experimental`)** | Conceptual/analytical models gated off by default |

## License

MIT — see [LICENSE](LICENSE).
