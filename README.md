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
│   ├── thermo-sim/             # ISA, `.thermo` text assembler (`thermo_asm`),
│   │                           # ClockCycleEngine (coupled PDN + cooling per cycle),
│   │                           # ProofCertificate (RFC 2104 HMAC-SHA256, real UTC timestamps),
│   │                           # host_telemetry (RDTSC/CNTVCT_EL0/QPC/Linux RAPL + OLS calibration),
│   │                           # ProjectLibraryManager, NativeBinaryExporter,
│   │                           # trace_export (CSV, Chrome Trace JSON, VCD), json_util
│   ├── thermo-formal/          # Clifford+T optimizer, CHL isomorphism, CompCert-Thermo,
│   │                           # TacticMorphogenesis (IEEE 1364-2001 Verilog RTL),
│   │                           # thermo_core_rtl (4-stage pipelined ThermoCore + per-retirement co-sim),
│   │                           # rtl_cosim (self-checking *_tb.v + Yosys cell/DFF cross-check),
│   │                           # yosys_sat (exhaustive SAT equivalence specs + 2^1536 involution miter),
│   │                           # Independent verifiers (JIT, Verilog RTL, Memory, Benchmark),
│   │                           # LeanKernelVerifier (sc_lean_bridge), TheoremTree, Foundry
│   └── thermo-cli/             # Unified `thermo <subcommand>` CLI (`run`, `sim`, `host`, `calibrate`,
│                               # `library`, `tree`, `foundry`, `quantum`) + standalone binaries
├── examples/                   # Runnable `.thermo` assembly workloads (ALU, branch loop, ARX mixer)
├── formal_lean/                # Lean 4.33.0 Lake package (`FormalLean.lean` single source of truth)
├── artifacts/
│   ├── dag/                    # Epistemic manifest, baseline traces & interactive `trace_viewer.html`
│   ├── pdk/                    # Self-contained 5nm CMOS Liberty PDK (`thermo_cmos5.lib`) for Yosys+ABC
│   └── foundry/                # Synthesizable Verilog-2001 RTL (`MANUF_ART_*.v`, `thermo_core.v`),
│                               # `tb/*_tb.v`, `sat/*`, and `lean/*_proof.lean`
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

### CLI Binaries (Unified `thermo` & Standalone Binaries)

```bash
# Unified CLI entrypoint (`run`, `sim`, `host`, `calibrate`, `library`, `tree`, `foundry`, `quantum`)
cargo run --bin thermo -- --help

# Assemble, simulate, and optionally co-simulate a `.thermo` program on 4-stage pipelined ThermoCore RTL
cargo run --bin thermo -- run examples/bit_sliced_alu.thermo --cosim --trace-csv trace.csv

# Cycle-by-cycle simulation with coupled PDN droop, cooling, and CSV/JSON/VCD trace exports
cargo run --bin thermo -- sim --trace-csv artifacts/dag/sample_trace.csv --trace-json artifacts/dag/sample_trace.json

# Runtime-dispatched host SIMD kernel benchmark (AVX-512 / AVX2 / NEON / scalar)
# Reports honest min/p50/p95 host latency, RDTSC / CNTVCT_EL0 / QPC / Linux RAPL & sim deltas
cargo run --release --bin thermo -- host

# Multi-point sim-to-real OLS calibration suite (honest raw & calibrated RMSE/residuals)
cargo run --release --bin thermo -- calibrate --json

# Browse / inspect / test the Agent Project Library
cargo run --bin thermo -- library list

# Inspect Theorem DAG status and frontiers (add `--features experimental` for Tier 5/6)
cargo run --bin thermo -- tree status

# Manufacture verified Verilog-2001 RTL, self-checking *_tb.v, Lean 4 proof & Genesis cert
cargo run --bin thermo -- foundry build streaming-predictor

# Run Clifford+T optimizer, stratified benchmark campaign, and independent verifiers
cargo run --bin thermo -- quantum verify-all
```

All 6 legacy standalone binaries (`thermo_sim`, `run_on_host_cpu`, `thermo_library`, `thermo_tree`, `thermo_foundry`, `thermo_quantum`) remain available and delegate directly to the same command modules.

### Interactive Telemetry & DAG Viewers

- **Per-Cycle Telemetry Viewer**: Open `artifacts/dag/trace_viewer.html` in any browser to inspect $V_{dd}$ droop, hotspot temperature, power, Landauer margin, and instruction pipeline stalls (supports drag-and-drop of any `thermo sim --trace-csv` or `--trace-json` export).
- **Epistemic Skill-Tree Viewer**: Open `artifacts/skill_tree_overview.html` to browse the verified Theorem DAG.

### Configuration Environment Variables

- `THERMO_SIM_LEAN_ROOT`: Optional override for the `formal_lean/` directory (defaults to resolving relative to `CARGO_MANIFEST_DIR`).
- `THERMO_SIM_HMAC_KEY`: Optional HMAC-SHA256 signing key for `ProofCertificate` and Lean verification seals (defaults to a clearly labeled `DEV_FALLBACK` key; never claims production attestation without a configured key).
- `THERMO_SIM_REQUIRE_LEAN=1`: Makes Lean-gated integration tests fail-closed if `lean` is unavailable on `PATH`.

## Honest Verified vs. Experimental Feature Matrix

| Subsystem | Status | Verification Method |
| --- | --- | --- |
| Semiconductor physics, Landauer/Boltzmann/oxide/RC/PDN/cooling refusal models (`thermo-physics`) | **Grounded** | 23 physics & component refusal/pass integration tests |
| Cycle-discrete `ClockCycleEngine` with per-cycle PDN droop & thermal stepping (`thermo-sim`) | **Grounded** | 28 system/engine tests + 200-program randomized property suite |
| CSV, Chrome Trace JSON & IEEE 1364 VCD trace exporters + RFC 8259 `json_util` (`thermo-sim`) | **Grounded** | 6 unit tests + 500-string JSON fuzz round-trip + `artifacts/dag/trace_viewer.html` |
| Host CPU SIMD runner & OLS calibration suite (`host_telemetry`, `thermo host` / `thermo calibrate`) | **Grounded (Measured)** | Runtime-dispatched AVX-512/AVX2/NEON/scalar, native RDTSC / ARM64 `CNTVCT_EL0` / Windows QPC / Linux RAPL (fail-closed if unprivileged), multi-point OLS RMSE & residuals |
| Native JIT memory execution (`hardware_deployer`) | **Fail-Closed Stub** | Returns explicit `Err(ThermoSimError::UnsupportedHardwareOperation)` (never fabricates results) |
| Clifford+T optimizer, CHL isomorphism, independent JIT/Verilog/Memory verifiers (`thermo-formal`) | **Grounded** | Exhaustive truth-table, 300-circuit unitary & 250-AST CHL randomized property tests |
| Lean 4 formal proofs (`formal_lean/FormalLean.lean` + `sc_lean_bridge`) | **Machine-Checked (Lean 4.33.0)** | Canonical theorems covering Church/adders, Clifford+T `foldPhases`, CHL `lowerToNotAnd_sound`, Artin braid group $B_3$ writhe invariant, full Toffoli/Fredkin/Feynman bijectivity, `CompCert-Thermo` uncomputation & peephole soundness + per-target Foundry Lean obligations |
| Verilog-2001 RTL synthesis, Co-Simulation, Yosys SAT Proofs & 5nm ABC Mapping (`tactic_morphogenesis`, `thermo_core_rtl`, `rtl_cosim`, `yosys_sat`) | **Grounded, Co-Simulated & SAT-Proven** | 4 Foundry modules + 4-stage pipelined `thermo_core` linted by `iverilog`+`verilator`, bit-exact co-simulated via `iverilog`+`vvp` (including per-retirement `.thermo` workloads), exhaustively SAT-proven (`equiv_induct` + $2^{1536}$ Toffoli self-inverse `sat -prove`), and mapped to 5nm standard cells (`artifacts/pdk/thermo_cmos5.lib`) via Yosys+ABC in CI |
| `hybrid_mesh`, `photonic_crossbar`, `pqc_ledger`, `quantum_vqe`, Tier 5/6 horizons | **Experimental (`--features experimental`)** | Conceptual/analytical models gated off by default |

## License

MIT — see [LICENSE](LICENSE).
