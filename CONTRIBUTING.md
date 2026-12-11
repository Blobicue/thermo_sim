# Contributing to `thermo_sim`

Thank you for your interest in contributing to `thermo_sim`! This project combines semiconductor physics, cycle-accurate RTL co-simulation, exhaustive Yosys SAT proofs, machine-checked Lean 4 theorems, live `ngspice` parity, and a zero-dependency WebAssembly browser playground.

## Core Engineering Principles

1. **Zero External Dependencies**:
   - All 5 Rust crates (`thermo-physics`, `thermo-sim`, `thermo-formal`, `thermo-cli`, `thermo-wasm`) must have **zero `crates.io` dependencies**.
   - The browser playground (`web/`) must remain **zero-build native ES modules** (no webpack/Vite/npm build step).
2. **GAP-01 Fail-Closed / Zero-Mock Discipline** (see [docs/VERIFICATION_PARADIGM.md](docs/VERIFICATION_PARADIGM.md)):
   - Never hardcode simulated telemetry, fabricated benchmark matches, or placeholder verification passes.
   - Zero `sorry` or extra axioms in `formal_lean/FormalLean.lean`.
   - Tests must never mutate tracked repository files (use isolated temporary directories).
3. **Zero-Drift Documentation**:
   - Whenever you add a Lean 4 theorem, Verilog RTL/SAT artifact, or verification matrix row, run:
     ```bash
     cargo run --bin thermo -- report --sync README.md
     ```
   - CI enforces `cargo run --bin thermo -- report --check README.md` on every pull request.

## Local Development & Verification

```bash
# 1. Formatting & strict Clippy (default, all-features, and wasm32)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy -p thermo-wasm --target wasm32-unknown-unknown -- -D warnings

# 2. Full Rust test suite
cargo test --workspace
cargo test --workspace --all-features

# 3. Lean 4 kernel proofs (if elan/lake is installed)
cd formal_lean && lake build && cd ..

# 4. Build the browser WebAssembly module & serve locally
cargo build -p thermo-wasm --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/thermo_wasm.wasm web/thermo_wasm.wasm
python3 -m http.server 8765 -d web
# Open http://127.0.0.1:8765/index.html

# 5. Check zero-drift README scorecard
cargo run --bin thermo -- report --check README.md
```

On Windows PowerShell, `./check.ps1` runs the local gate suite cleanly.

## Submitting a Pull Request

1. Branch from `main` using a descriptive name (`feat/...`, `fix/...`, `docs/...`).
2. Keep commits focused and clean — avoid committing untracked build artifacts (e.g., `web/thermo_wasm.wasm`, `formal_lean/.lake/`).
3. Ensure all 5 GitHub Actions CI jobs pass (`Rust Ubuntu`, `Rust Windows`, `Lean 4`, `Verilog/Yosys/ngspice`, and `Headless Chromium E2E`).
