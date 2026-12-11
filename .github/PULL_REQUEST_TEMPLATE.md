## Summary
<!-- Briefly describe what this PR adds, fixes, or improves. -->

## Verification Checklist
- [ ] **Zero external dependencies**: no new `crates.io` or frontend bundler dependencies introduced.
- [ ] **GAP-01 Fail-Closed Discipline**: no hardcoded telemetry, no mocks, zero `sorry` in `formal_lean/FormalLean.lean`.
- [ ] **Rust checks**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass locally.
- [ ] **Zero-drift scorecard**: ran `cargo run --bin thermo -- report --sync README.md` (if Lean/RTL/matrix counts changed) and `report --check README.md` passes.
- [ ] **Web / WASM** (if applicable): `cargo build -p thermo-wasm --target wasm32-unknown-unknown --release` and `node --check web/js/*.js` pass.
