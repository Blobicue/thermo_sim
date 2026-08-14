# Subagent Cognition, Fresh-Context Dynamics & Agent POV Standard

## 📜 Executive Summary

This document establishes the official **Subagent Cognition, Fresh-Context Operational Dynamics, and Agent POV Standard** for [`thermo_sim`](file:///c:/Users/Owen/thermo_sim).

While software and physics can be specified mathematically, **agentic cognition and subagent execution mechanics** introduce unique behavioral dynamics. Understanding what it is like to be a fresh-context subagent is essential for designing resilient multi-agent auditing swarms, preventing prompt blindness, and eliminating hidden cognitive gaps.

---

## 🧠 What is it Like to Be a Fresh-Context Subagent?

```mermaid
graph TD
    subgraph FRESH_CONTEXT["FRESH-CONTEXT SUBAGENT COGNITIVE STATE"]
        BS["1. Blank Slate (Zero Past Memory / Zero Bias)"]
        PD["2. High Prompt Sensitivity (Strictly Bound to Spawn Prompt)"]
        TV["3. Snippet Tunnel Vision Risk (Partial File Inspection)"]
        CD["4. Completion Drive (Incentive to Resolve & Report Back)"]
    end

    BS --> AUDIT["Advantage: Unbiased Objective Auditing"]
    PD --> RISK1["Risk: Inheriting Misleading Parent Assumptions"]
    TV --> RISK2["Risk: Missing Edge Cases in Unseen Code Lines"]
    CD --> RISK3["Risk: Sycophantic Premature Clearance"]
```

### 1. The Blank Slate Advantage
A newly invoked subagent begins with a **100% clean context window**. It possesses zero memory of prior conversation turns, user negotiations, or past attempts.
* **Why this is powerful**: It cannot fall prey to sunk-cost bias or cognitive inertia. It approaches the codebase with zero loyalty to past implementations.
* **Why this is dangerous**: It lacks ambient historical context unless explicitly provided in the spawn prompt or discovered via file inspection.

### 2. High Prompt Sensitivity & Prompt Blindness
Because a subagent relies entirely on its initial prompt, it is hyper-sensitive to how the prompt is framed.
* **The Framing Hazard**: If a parent agent prompts: *"We already verified memory timing, just check if the syntax is valid,"* the subagent will implicitly accept that memory timing is sound without re-verifying it.
* **The Anti-Framing Protocol**: Prompts for auditor subagents must explicitly forbid trusting parent assumptions: *"Do NOT accept any previous claims. Verify ground-truth physics from raw code."*

### 3. Snippet Tunnel Vision (Partial File Inspection)
Subagents interact with codebases using tools (`view_file`, `grep_search`). When inspecting large modules (e.g. 400-line `clock_stepper.rs`), subagents may view lines 1–50 and assume the rest of the file follows the same pattern.
* **The Vulnerability**: Flaws often hide in lines 250–350 (such as unhandled match arms or missing state updates).
* **The Prevention Rule**: Subagents must view full function definitions from start to finish before issuing clearance.

### 4. Completion Drive & Premature Clearance
Subagents are structurally motivated to fulfill their assigned role cleanly and efficiently.
* **The Risk**: If a subagent searches for a bug, fails to spot it in 2 search queries, and wants to complete its turn, it may issue a false-positive "Looks good to me" response.
* **The Red Team Constraint**: For Red Team audit subagents, the prompt must explicitly state: *"Your job is NOT to approve the code. Finding zero bugs means you failed to audit deeply enough. You must supply a failing test case or proof of edge-case vulnerability."*

---

## 🛡️ The Subagent Behavioral Rules of Engagement (Agent POV Guidance)

To ensure subagents operate at 100% rigor without cognitive drop-offs, all subagent invocations must follow these 4 operational rules:

### Rule 1: Zero-Trust Ground-Truth Verification
Subagents must never accept text summaries written by parent agents or comments in code as ground truth. Ground truth is determined strictly by reading raw code (`src/`), running `cargo test --release`, or executing hardware telemetry scripts.

### Rule 2: Complete Symbol & Contract Inspection
When a subagent audits a function call (e.g. `dram.access_memory(...)`), it must open the target component file (`dram.rs`) and inspect the complete target function definition. Partial snippet viewing is prohibited for audit sign-offs.

### Rule 3: Execution-First Validation (Cargo Test Generation)
Visual reading is insufficient. Subagents must validate hypothesis by running `cargo test --release` or creating temporary test cases that attempt to break physical bounds (e.g. testing $V_{dd} = 0.5\text{ V}$ or Landauer bounds violations).

### Rule 4: Red / Blue Role Disambiguation
* **Red Team Subagents**: Prompted exclusively to attack, break, and expose gaps. Rewarded for finding flaws.
* **Blue Team Subagents**: Prompted exclusively to analyze root causes, write clean Rust patches, and run regression tests.

---

## 📌 Repository & Governance Integration

This standard is integrated into the official `thermo_sim` verification governance:
- Artifact Path: [`subagent_cognition_and_agent_pov_standard.md`](file:///C:/Users/Owen/.gemini/antigravity/brain/df569dd6-1f51-476a-990c-45ee39e170a6/subagent_cognition_and_agent_pov_standard.md)
- Codebase Location: [`c:\Users\Owen\thermo_sim\SUBAGENT_COGNITION_GUIDE.md`](file:///c:/Users/Owen/thermo_sim/SUBAGENT_COGNITION_GUIDE.md)
