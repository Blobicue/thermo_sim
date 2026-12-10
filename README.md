# thermo_sim

First-principles semiconductor, thermal, and discrete cycle-accurate hardware simulator paired with formal verification hooks in Rust and Lean 4.

## Overview

`thermo_sim` models computation directly against physical constraints—Landauer bit-erasure floors, Boltzmann sub-threshold swing limits, gate-oxide dielectric breakdown, RC propagation delay, PDN $di/dt$ voltage droop, and liquid-cooling thermal mass—returning hard `ThermoSimError` refusals whenever an operation violates physical bounds.

## Quickstart

### Prerequisites
- Rust toolchain (Edition 2024, `cargo`, `rustfmt`, `clippy`)
- Optional: Lean 4 (`elan` / `lean` / `lake`, toolchain pinned in `formal_lean/lean-toolchain`) for machine-checked proof verification
- Optional: `verilator`, `iverilog`, or `yosys` for RTL syntax/simulation linting

### Build & Test

```bash
cargo test --all-targets
```

To enforce that Lean 4 kernel proofs run (fail-closed if `lean` is missing):

```bash
THERMO_SIM_REQUIRE_LEAN=1 cargo test --all-targets
```

Run the Lean 4 formal library build:

```bash
cd formal_lean && lake build
```

Run the verification harness on Windows:

```powershell
.\check.ps1
```

### Binaries

| Binary | Purpose |
| :--- | :--- |
| `thermo_sim` | Runs the 512-bit bit-sliced primitive CMOS calculator simulation and prints cycle-by-cycle telemetry |
| `run_on_host_cpu` | Executes host SIMD/scalar microbenchmark with serialized timing and compares against simulation |
| `thermo_library` | Lists, views, tests, and registers hardware programs in `library/projects/` |
| `thermo_tree` | Evaluates and visualizes the capability/theorem DAG (`artifacts/skill_tree_overview.html`) |
| `thermo_foundry` | Synthesizes Verilog RTL and verification receipts for preset hardware targets |
| `thermo_quantum` | Runs Clifford+T optimization and small state-vector quantum benchmarks |

## Project Layout

- `src/types/` — Strongly typed physical units (`Volts`, `Seconds`, `Joules`, `Watts`, `Kelvin`, `Hertz`, `Meters`, `Farads`) and `ThermoSimError`
- `src/physics/` — Physical constants, PDN voltage-droop model, and cooling thermal-mass model
- `src/components/` — 5nm FinFET transistor, CMOS logic gates & adders, SRAM/L1/L2/L3 caches, DDR5 DRAM, NVMe SSD, GPU tensor core, PCH, NIC/USB, CXL mesh, reversible gates
- `src/engine/` — ISA, cycle-discrete `ClockCycleEngine`, multi-core model, proof certificates, project library, JIT/autotuner, theorem DAG
- `src/formal/` — Clifford+T optimizer, CHL reversible lowering, independent JIT/Verilog/memory verifiers, Lean 4 kernel bridge
- `src/foundry/` — Preset RTL synthesis pipeline
- `formal_lean/` — Isolated Lean 4 package (`FormalLean.lean`) with zero-`sorry`, zero-`axiom` proofs
- `tests/` — Integration test suite covering physics, components, simulation engine, theorem DAG, verifiers, and foundry
- `docs/` — Architecture notes, roadmap, and verification standards (`docs/VERIFICATION_PARADIGM.md`)

## Documentation

- [Verification Paradigm & Gap Taxonomy](docs/VERIFICATION_PARADIGM.md)
- [Master Architecture Blueprint](docs/MASTER_ROADMAP_AND_BLUEPRINT.md)
- [Roadmap](docs/ROADMAP.md)
- [Work Ratio Standard](docs/WORK_RATIO_STANDARD.md)
- [Subagent Cognition Guide](docs/SUBAGENT_COGNITION_GUIDE.md)

## License

Licensed under the [MIT License](LICENSE).
