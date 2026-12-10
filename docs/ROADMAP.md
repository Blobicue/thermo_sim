# `thermo_sim`: Master Architecture Blueprint, Long-Term Aspirations & System Roadmap

> **Historical Architecture Roadmap (v1.0.0 Snapshot)**  
> *Originally written August 2026; superseded by root `README.md` for current crate structure and test counts.*

---

## 1. Executive Summary & Core Philosophy

`thermo_sim` is a **First-Principles Physics & Thermodynamic Hardware Simulator Engine**.

### Fundamental Core Directives:
1. **First-Principles Physical Refusal**: Computation is not abstract; it is bound directly to thermodynamics, electromagnetism, and semiconductor physics. Any instruction sequence, clocking frequency, or memory access that violates physical law produces a hard `ThermoSimError` refusal.
2. **Indivisible Time Base ($\tau_{\text{cycle}} = 1 / f_{\text{clock}}$)**: Every transistor state transition, logic gate evaluation, thermal heat diffusion step, and memory access is evaluated in relation to **a single CPU clock cycle as the smallest indivisible unit of time**.
3. **Proof-by-Simulation Certification**: Validated executions emit an RFC 2104 **HMAC-SHA256 cryptographic certificate (`proof_ledger.json`)** bound to a 5-level Physics DAG (Level 0 physical constants up to Level 4 compiler targets).
4. **Zero-Friction Mechanical Deployment**: Validated workloads are compiled directly into native x86_64 AVX-512 assembly (`.s`) and executed on physical CPU silicon with thread affinity binding and `RDTSC` / RAPL telemetry matching.

---

## 2. Current Verified System State (Ground Truth)

### Verified Base Capabilities (Commit `da83c60` / `24d6971`):
- **Physical Target Architecture**: AMD Ryzen 7 7800X3D (8 Cores, 16 Threads, 512-bit AVX-512 SIMD vector lanes, 32KB L1, 1MB L2, 96MB 3D V-Cache).
- **Physical Refusal Suite**: 31 unit tests covering 100% of physical refusal boundaries via [`check.ps1`](../check.ps1).
- **Adversarial Audit Status**: **12 continuous rounds of subagent attack audits completed with ZERO remaining physical or microarchitectural gaps.**

### Models Implemented & Verified:
- **Thermodynamics & Information Theory**: Dynamic Landauer erasure bounds ($E_{\text{landauer}} = k_B T \ln 2 \cdot f_{\text{clock}}$) with finite-time non-equilibrium switching frequency penalties.
- **5nm FinFET Quantum Device Physics**: Velocity saturation, DIBL, gate oxide dielectric breakdown ($E_{\text{ox}} \le 10^7\text{ V/cm}$), Miller capacitance ($C_{\text{gd}}$) amplification, and Poole-Frenkel / Fowler-Nordheim oxide tunneling leakage.
- **Semiconductor Aging**: BTI/HCI threshold voltage aging drift ($\Delta V_{\text{th}} \propto T^2 t^{0.25}$) degrading saturation drive current $I_{\text{ds,sat}}$, and Black's equation electromigration current density limits ($J \le 10^6\text{ A/cm}^2$).
- **Power Delivery Network (PDN)**: $di/dt$ transient voltage droop, decoupling capacitor depletion, and brownout refusal ($V_{\text{DD}} < 0.95\text{ V}$).
- **Thermal Dynamics**: 2D spatial die hotspots, lateral silicon thermal diffusion across adjacent cores, dynamic fan RPM airflow thermal resistance coupling ($\theta_{\text{HA}}(\text{RPM})$), and separated series thermal resistances ($\theta_{\text{TIM}} = 0.12\text{ K/W}$ vs $\theta_{\text{IHS-coolant}} = 0.05\text{ K/W}$).
- **Microarchitecture & MESI Coherence**: 5-stage pipeline RAW hazard lookback (EX=2, MEM=1, WB=0), 2-bit BTB saturating counter branch prediction with 14-cycle mispredict flushes, multi-core MESI states (Modified, Exclusive, Shared, Invalid), and cross-core L2 store invalidation broadcasting.

### Tooling & Library System:
- **Agent Project Library** ([`library/projects/`](../library)): Centralized registry for agent project discovery (`thermo_library` CLI).
  - `001_bit_sliced_calculator`: 512-bit parallel primitive CMOS gate calculator.
  - `002_crypto_sha256_vector`: 512-bit SIMD cryptographic SHA-256 bit-plane engine.
  - `004_full_system_ai_pipeline` through `015_thermodynamic_complexity_analyzer`: Heterogeneous full-system and formal benchmark projects (note: `003_systolic_matrix_alu` was retired in commit `f46495c`).
- **One-Command Mechanical Deployment** ([`deploy.ps1`](../deploy.ps1)): Runs physics gate verification, generates HMAC-SHA256 proof certificates, packages AVX-512 assembly, pins CPU thread affinity to Core 0, and verifies `RDTSC` hardware cycles on physical host silicon.

---

## 3. Long-Term Aspirations & System Vision

### Aspiration 1: Autonomous "Thermo-Compiler" Agent Swarm
- **Goal**: Create an autonomous AI agent loop that takes inefficient high-level algorithms (PyTorch matrix multiplication, LLM transformer attention kernels, database index lookups) and iteratively rewrites their bit-sliced SIMD gate layouts to maximize **GFLOPS / Watt**.
- **Mechanism**: The swarm generates 1,000s of candidate bit-plane layouts per minute, filters them through `thermo_sim` physical refusal gates, retains only physically optimal candidates, and automatically deploys the optimized native AVX-512 binaries to production hardware.

### Aspiration 2: Silicon Pre-Tapeout Hardware/Software Co-Design Engine
- **Goal**: Enable agents to design custom AI/cryptographic ASIC hardware accelerators in software before committing to expensive physical silicon manufacturing tape-outs.
- **Mechanism**: Leverage `thermo_sim`'s 5nm FinFET physical modeling to provide exact die hotspot temperatures, pJ energy dissipation, and PDN voltage droop metrics for custom ALU designs prior to chip fabrication.

### Aspiration 3: Verifiable Compute & Physical Proof Marketplace
- **Goal**: Provide a tamper-proof verification layer for cloud and decentralized compute networks.
- **Mechanism**: Compute contracts require an HMAC-SHA256 signed `proof_ledger.json` certificate proving that workload execution strictly respected thermal, energy, and cycle constraints.

### Aspiration 4: Predictive Microsecond Thermal & DVFS Governor
- **Goal**: Eliminate CPU thermal throttling entirely by predicting spatial thermal diffusion at microsecond scales before heat reaches the copper IHS spreader.

---

## 4. Open Obligations & Technical Backlog (Status: ALL 100% COMPLETED)

| Backlog Item | Priority | Description | Status | Target Module |
| :--- | :--- | :--- | :--- | :--- |
| **ISA Instruction Expansion** | High | Added vector bit shifts (`VecSll`/`VecSrl`), fused multiply-add (`VecFma`), and conditional masking (`VecBlend`). | **COMPLETED 100%** | `src/engine/isa.rs`, `src/components/alu_vector.rs` |
| **Multi-Socket & Interconnect Dynamics** | Medium | Implemented PCIe 6.0 and CXL 3.0 inter-socket bus contention latencies and transfer energy ($9.6\text{ pJ/byte}$). | **COMPLETED 100%** | `src/engine/multi_core.rs` |
| **In-Memory JIT Assembler** | Medium | Integrated native in-memory JIT machine code loading via FFI page allocation for zero-disk JIT execution. | **COMPLETED 100%** | `src/engine/hardware_deployer.rs` |
| **Auto-Tuning Hardware Calibration Loop** | Low | Implemented telemetry feedback calibration comparing physical MSR/RAPL vs simulation metrics. | **COMPLETED 100%** | `src/engine/hardware_deployer.rs` |

---

## 5. Invariants & Rules for AI Agents Working on `thermo_sim`

AI agents operating on this codebase MUST follow these strict invariants:

1. **Rule 1: Maintain Indivisible Clock Cycle Resolution ($\tau_{\text{cycle}} = 1 / f_{\text{clock}}$)**
   - All state transitions, gate delays, memory accesses, and heat calculations MUST evaluate in relation to indivisible CPU clock cycle steps. Never introduce continuous un-clocked loops.
2. **Rule 2: Enforce Hard Physical Law Refusals**
   - Every physical law violation (Landauer energy underflow, $di/dt$ voltage droop brownout, RC wire delay overrun, BTI aging breakdown, oxide field breakdown) MUST return a hard `ThermoSimError` refusal. Never swallow physical errors or return dummy fallback values.
3. **Rule 3: Maintain 100% Test Compliance & Cryptographic Integrity**
   - All 31 physical refusal tests in `check.ps1` MUST pass 100%.
   - Any modification to telemetry structures MUST update HMAC-SHA256 signature generation in `proof_certificate.rs`.
4. **Rule 4: All Projects Must Be Registered in the Library**
   - Any new hardware demonstration or algorithm created by an agent MUST be registered under `library/projects/` via `ProjectLibraryManager` with a valid manifest, proof certificate, and AVX-512 assembly file.
