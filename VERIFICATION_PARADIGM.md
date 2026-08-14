# ThermoSim Verification Paradigm, Adversarial Audit Standard & Gap Taxonomy

## 📜 Executive Summary

This document establishes the official **Verification Paradigm, Adversarial Swarm Auditing Protocol, and Gap Taxonomy** for [`thermo_sim`](file:///c:/Users/Owen/thermo_sim).

Its purpose is to define an uncompromisable standard for physical law compliance, hardware telemetry verification, and zero-gap software engineering. Whenever a bug, mock, or physical inaccuracy is discovered, this document provides the formal **Failure Taxonomy ("Blame Matrix")** to trace the root cause and update our verification protocol.

### ⚖️ The 67% Verification / 33% Creation Mandate
All engineering effort follows a strict **2:1 Verification Ratio**:
* **33% Creation**: Building new components, ISA opcodes, and pipeline features.
* **67% Validation & Attacks**: 23% Adversarial Attack Swarms + 22% First-Principles Physics Validation + 22% Empirical Telemetry & Regression Testing.
See [`WORK_RATIO_STANDARD.md`](file:///c:/Users/Owen/thermo_sim/WORK_RATIO_STANDARD.md) for full details.

---

## 🏛️ The Core Verification Triad

```mermaid
graph TD
    subgraph TRIAD["THERMO_SIM ZERO-GAP VERIFICATION TRIAD"]
        FP["1. First-Principles Refusal Gates (Physics Invariance)"]
        EMP["2. Empirical Host CPU Telemetry (RDTSC / AVX-512)"]
        SWARM["3. Multi-Agent Adversarial Attack Swarms (Auditing)"]
    end

    FP <--> CERT["HMAC-SHA256 Cryptographic Proof Certificate"]
    EMP <--> CERT
    SWARM <--> CERT
```

### 1. First-Principles Physical Refusal Gates
Physics is non-negotiable. Software must not fail silently or wrap errors in dummy fallbacks. If any physical bound is violated, the simulation engine triggers an immediate `PHYSICS_REFUSED` runtime panic.
* **Landauer Limit Gate**: Dissipating less energy than $E_L = k_B T \ln(2)$ per bit erasure.
* **Boltzmann Tyranny Gate**: Sub-threshold swing $S(T) < 60 \text{ mV/dec}$ at $300\text{ K}$.
* **Dielectric Breakdown Gate**: Electric field $E_{ox} = V_{dd} / t_{ox} > 10^7 \text{ V/cm}$.
* **PDN Brownout Gate**: Voltage droop $I \cdot R_{PDN} + L \cdot \frac{dI}{dt} > 0.10 \cdot V_{dd}$.

### 2. Empirical Host CPU Ground Truth (`RDTSC`)
Simulation models must be validated against real hardware execution.
* Native AVX-512 machine code is generated with `lfence` serialization barriers surrounding `RDTSC` cycle counter reads.
* Execution is pinned to Core 0 (Thread 0 / Physical CCD 0).
* Simulated cycle counts must match hardware cycle counts within tolerance ($\Delta \le \pm 2$ cycles).

### 3. Multi-Agent Adversarial Attack Swarms
Self-congratulatory checks are forbidden. Every major module update must undergo hostile code auditing by independent subagents whose sole objective is to break the system.

---

## 🛑 Gap & Failure Taxonomy ("The Blame Matrix")

Whenever a gap is discovered in `thermo_sim`, it must be classified under one of the following 5 failure categories:

| Category Code | Failure Mode Name | Description & Root Cause | Prevention & Verification Rule |
| :--- | :--- | :--- | :--- |
| **GAP-01** | **Mock / Placeholder Contamination** | Code returns hardcoded constants or fake arrays (e.g. `[1.0; 256]`) instead of evaluating actual math or logic. | Ban hardcoded return values in non-test functions. All computations must consume input registers. |
| **GAP-02** | **Unparsed Parameter Bypass** | Functions or parsers match string headers (e.g., `"op":"LoadL1"`) but fail to parse instruction operands (`dest`, `src`, `addr`). | All JSON parsers must extract and validate every numeric parameter. Add unit tests with non-zero registers. |
| **GAP-03** | **Idle & Time-Ticking Disconnect** | Component state (e.g. DRAM $t_{\text{REFI}}$ refresh) only advances during explicit calls, ignoring CPU idle cycles. | Stepper must tick elapsed time (`dram.tick_time(dt)`) unconditionally on every clock cycle. |
| **GAP-04** | **Simplification & Idealization Drift** | Omitting physical non-idealities (e.g. Flash wear leveling, $t_{\text{RAS}}$ active bounds, thermal dissipation). | Audit physical components against published IEEE semiconductor timing standards. |
| **GAP-05** | **CLI Verification Gate Bypass** | CLI test commands intercept specific IDs (e.g. `if id == "001"`) and fall back to dummy passes for all other projects. | Remove hardcoded CLI branches. Commands must call generic `load_program()` and `deploy_program()` for all IDs. |
| **GAP-06** | **HMAC Signed Payload Omission** | Generating HMAC signatures over raw telemetry while omitting the physical compliance flag (`is_physically_proven`). | Include `is_physically_proven` and physical refusal variables in the HMAC payload string. |
| **GAP-07** | **Swarm Prompt Blindness & Sycophancy** | Auditor subagents agreeing with lead agent prompts or suffering context truncation over large modules. | Divide swarms into Red Team (forbidden from approving without failing unit tests) and Blue Team (patchers). |
| **GAP-08** | **Static Reading vs Dynamic Execution** | Auditors relying purely on visual inspection instead of writing and running executable unit tests (`cargo test`). | Require auditor subagents to write and execute adversarial unit test scripts to prove edge-case failures. |

---

## 🔄 Adversarial Audit Swarm Protocol

When invoking Round-based Audit Swarms, the following protocol must be enforced:

```mermaid
sequenceDiagram
    participant Agent as Lead Agent
    participant Swarm as Adversarial Auditor Swarm
    participant Repo as Codebase (thermo_sim)
    
    Agent->>Swarm: Spawn Subagents with Hostile Audit Prompt
    Swarm->>Repo: Inspect Source Code & Test Suite Line-by-Line
    Swarm-->>Agent: Report Uncovered Gaps (Categorized GAP-01 to GAP-05)
    Agent->>Repo: Apply Complete Fix & Run `cargo test --release`
    Agent->>Swarm: Re-Invoke Swarm for Adversarial Re-Verification
    Swarm-->>Agent: Issue Unanimous "ZERO GAPS REMAIN" Clearance
```

---

## 📌 Maintenance & Governance

1. **Continuous Audit Execution**: After any feature or architecture change, run `cargo test --release` and `deploy.ps1`.
2. **Updating the Taxonomy**: If a new type of flaw is discovered that is not covered by GAP-01 through GAP-05, this document must be updated with a new category entry.
3. **Repository Persistence**: This standard is saved as both an artifact and in the codebase root at [`c:\Users\Owen\thermo_sim\VERIFICATION_PARADIGM.md`](file:///c:/Users/Owen/thermo_sim/VERIFICATION_PARADIGM.md).
