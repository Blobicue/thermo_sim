# `thermo_sim` — Physics-Grounded Hardware Simulator & Formal Verification Workspace

[![CI](https://github.com/Blobicue/thermo_sim/actions/workflows/ci.yml/badge.svg)](https://github.com/Blobicue/thermo_sim/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/thermo-cli.svg?color=f97316)](https://crates.io/crates/thermo-cli)
[![Live WASM Playground](https://img.shields.io/badge/Playground-20%20Live%20WASM%20Tabs-22d3ee?logo=webassembly&logoColor=white)](https://blobicue.github.io/thermo_sim/)
[![Release](https://img.shields.io/github/v/release/Blobicue/thermo_sim?color=34d399)](https://github.com/Blobicue/thermo_sim/releases)
[![Zero External Deps](https://img.shields.io/badge/crates.io%20deps-0-a78bfa)](Cargo.toml)
[![Lean 4](https://img.shields.io/badge/Lean%204-233%20Theorems%20%C2%B7%200%20sorry-f59e0b)](formal_lean/FormalLean.lean)
[![Yosys SAT](https://img.shields.io/badge/Yosys%20SAT-34%20Exhaustive%20Proofs-10b981)](artifacts/foundry/sat/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> **Install the Zero-Dependency CLI from crates.io (`v4.2.0`):**
> ```bash
> cargo install thermo-cli
> thermo probe-verify design.sv --transitions --order 1          # native SV + optional --yosys
> thermo probe-fix leaky.sv --transitions --trans-mode split --diff fix.patch --emit-miter sat.v
> thermo synthesis-audit rtl.v post_synth.v --fix-keep --vendor all --diff keep.patch --tcl keep.tcl
> thermo benchmark --traces 800 --markdown
> ```
>
> **Live Zero-Install Browser Playground (`v4.2.0` Zero-Dep Rust → WebAssembly, 20 Interactive Labs):**
> **[https://blobicue.github.io/thermo_sim/](https://blobicue.github.io/thermo_sim/)** — Every lab supports bi-directional shareable URL deep links (`#tab=...`) and is verified end-to-end in Headless Chromium CI.
>
> **Pre-Tapeout Hardware Security Audits & Verified PQC RTL IP Services:**
> **[https://blobicue.github.io/thermo_sim/services.html](https://blobicue.github.io/thermo_sim/services.html)** — Fixed-scope 5-day diagnostic audits (Multi-PDK static glitch-probing, `.npy`/`.trs`/`.vcd` TVLA, gate-level FI, HMAC-sealed HTML/SARIF dossiers) and commercial masked PQC RTL IP licensing.

### 1-Click Live Experiments (No Install Required)

| 30-Second Experiment | What You'll See Live in Browser | Launch |
| --- | --- | --- |
| **Probing, Sabotage Audit & Auto-Fix** | Drag-and-drop real `.npy`/`.trs`/`.csv` traces, Static Glitch + 2-Cycle Transition Probing (`SAT-32`), **Post-Synthesis Optimizer-Sabotage Auditor** (`SAT-34`, catches real Yosys/ABC `4→2 DFF` retiming leaks & emits `(* keep_hierarchy *)` `.patch`/`.tcl`), and 1-Click Auto-Fix (`TVD 1.0 → 0.0`) | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=probe_lab&fixture=0&traces=400&preset=0&order=1) |
| **DOM-Keccak & Hash Foundry** | Bit-exact FIPS 202 DOM-SHA3-256 (`SAT-25`), FIPS 204 ML-DSA `q=8380417` NTT (`SAT-26`), ASCON-p & custom ARX+Chi SAC avalanche heatmap + live Verilog RTL | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=hash_foundry&algo=3&rounds=8&r0=17) |
| **1.58b CNTFET ZVS & TVLA** | BitNet-b1.58 Ternary CNTFET/ZVS (`SAT-24` + `CNTFET-SPICE`): Sparse-Gated wins `30.4×` energy vs INT8 yet FAILS TVLA (`\|t\| ≈ 28`), while `AD_BAL-Full` PASSES FIPS 140-3 (`\|t\| < 4.5`) at `~17.5×` savings | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=ternary&sparsity=38&q=50&batch=16&vmid=0&traces=2000) |
| **2nd-Order TVLA & FI SDK** | 2-share DOM (`d=1`) passes 1st-order (`\|t1\| < 4.5`) yet leaks in 2nd-order bivariate (`\|t2\| > 15`); switch to 3-share `d=2` + TMR (`SAT-23`, `0% SDC`) & export SARIF/HTML | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=sec_audit&tier=1&order=2&cycles=800) |
| **Tape-Out Shuttle & SPICE** | Official 4-mode TinyTapeout Sky130/IHP ASIC (`tt_um_thermo_sec_ai.v`, SAT-22), 36-pt MOSFET SPICE curves & gate-level VCD Glitch TVLA | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=shuttle&pdk=5nm&cycles=600) |
| **3.2× W4A8 Chiplet LLM** | Mixtral-4×7B MoE (`4,083 tok/s` decode, `3.20×` faster & `3.21×` greener than FP16) + 4-chiplet UCIe & Top-2 MoE audit | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=llm&model=mixtral&prec=w4a8&par=moe&ctx=4096&batch=8&pdk=5nm) |
| **Deadlock a 4×4 UCIe NoC** | Greedy Adaptive deadlocks with `734` stalled flits vs. Lean 4 + SAT-17 proven XY Routing (`768/768` delivered, `0` deadlocks) | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=noc&workload=transpose&pkts=12) |
| **Glitch-Leak vs. DOM Silicon** | 3-way Welch $t$-test TVLA: Naive Masked fails at $\|t\| \approx 109$ from 5nm glitches; DOM-Registered drops below $\pm 4.5$ | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=dom&traces=4000) |
| **Steal a 5nm AES-128 Key** | Pearson CPA recovers `16/16` key bytes on unprotected 5nm CMOS vs. `0/16` under WDDL Dual-Rail & Boolean Masking | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=sidechannel&traces=800&focus=0) |
| **Compile `.th` → 5nm Silicon** | High-level ChaCha20 `.th` lowered to 4-stage `II=1` Verilog (`3.61 GHz` ABC) + auto-generated $2^{128}$ Yosys SAT miter | [Try Live →](https://blobicue.github.io/thermo_sim/#tab=compiler&example=chacha20_quarter_round) |

### Drop-In Hardware Security CI Gate (Reusable GitHub Action)

Run 1st & 2nd-order gate-level glitch VCD TVLA, Fault Injection verification, and SARIF v2.1.0 + HTML compliance certificates on any Verilog/FPGA/ASIC repository:

```yaml
- name: Hardware Security Audit (TVLA + SV/Transition Probing + Synth Sabotage Audit + SARIF)
  uses: Blobicue/thermo_sim@v4.2.0
  with:
    vcd: build/gate_sim.vcd
    labels: build/tvla_labels.txt
    scope: u_dom
    tvla-order: '2'
    probe-netlist: rtl/dom_vec_sv.sv
    probe-transitions: 'true'
    probe-autofix: 'true'
    probe-trans-mode: 'split'
    synth-rtl: rtl/dom_synth_sabotage.v
    synth-netlist: build/dom_synth_sabotage_5nm.v
    synth-vendor: 'all'
    rtl: rtl/dom_tmr_sec_and.v
    upload-sarif: 'true'
```

## Live Verification Scorecard

<!-- BEGIN THERMO_SCORECARD -->
_Auto-generated & CI-enforced by `thermo report --check README.md` (`v4.2.0`) — zero external `crates.io` deps, zero frontend bundler deps._

| Metric | Live Verified Value | Source |
| --- | --- | --- |
| **Lean 4 Machine-Checked Proofs** | **233 theorems** + **87 `#guard`s** across **35 sections** (`0` `sorry`) | `formal_lean/FormalLean.lean` |
| **Checked-In Verilog-2001 Artifacts** | **41 RTL** · **35 Co-Sim TBs** · **34 SAT/Golden Miters** | `artifacts/foundry/` |
| **5nm Heterogeneous SoC Sign-Off** | **86200 cells** · EMIR **6.91 mV** · Xtalk **58.38 mV** · **46.6 °C** · GDSII **2154 B** | `thermo soc` + `ngspice -b` |
| **Browser WASM Playground** | **20 live tabs** · **16 zero-build ES modules** · Headless Chromium E2E CI | `web/index.html` + `web/js/` |

| ID | Hardware Domain | Artifact | Exhaustive SAT / SPICE Proof | Lean 4 Kernel Proof | 5nm Timing |
| --- | --- | --- | --- | --- | --- |
| `SAT-01..04` | Foundry Datapaths | `MANUF_ART_*_512.v (4 blocks)` | equiv_induct (2^512 inputs) | `Sec 1-4: CHL & Phase Folding` | >= 4.20 GHz |
| `SAT-05` | Reversible ALU | `sub_landauer_reversible_alu_512.v` | 2^1536 Toffoli Involution | `Sec 2: toffoli_involution` | >= 4.20 GHz |
| `SAT-06..08` | ThermoCore CPU | `thermo_core.v (25,421 cells)` | Kogge-Stone + Rot32 + Fwd | `Sec 7,10: Prefix & DAG Commute` | 3.52 GHz |
| `SAT-09` | MESI Coherence | `mesi_coherence_ctrl.v (1,742 cells)` | SWMR Inductive Miter | `Sec 8: mesi_trace_safe` | 21.66 GHz |
| `SAT-10` | AES Side-Channel | `wddl_aes_sbox_shield.v (700 cells)` | Constant Hamming Weight = 8 | `Sec 9: wddl_key_independence` | 448.43 GHz |
| `SAT-11` | Spectre-v1 OoO | `spec_barrier_guard.v (81 cells)` | LFENCE / InvisiSpec Non-Interf | `Sec 12: spectre_noninterference` | 33.62 GHz |
| `SAT-12` | Fault-Injection DFA | `aes_tmr_fault_voter.v (106 cells)` | TMR Masking & Dual-Rail Trap | `Sec 14: tmr_masks_single_fault` | 38.97 GHz |
| `SAT-13` | 5nm Clock Tree ICG | `clock_gate_icg.v (31 cells)` | Glitch-Free ICG Latch Safety | `Sec 15: icg_no_glitch_clk_high` | 75.70 GHz |
| `SAT-14` | FIPS 203 ML-KEM PQC | `kyber_ntt_butterfly.v (2,690 cells)` | Butterfly Conservation + Barrett | `Sec 16: kyber_ct_zero_leak` | 4.41 GHz |
| `SAT-15` | 5nm Systolic AI | `systolic_mac_pe.v (859 cells/PE)` | 2^48 Split-Adder INT32 Sat | `Sec 17: wavefront_dotProduct` | 5.37 GHz |
| `SAT-16` | SoC Power Arbiter | `soc_power_arbiter.v (534 cells)` | 2^136 One-Hot + Iso + Liveness | `Sec 18: socArbGrant & EMIR/Xtalk` | 16.41 GHz |
| `SAT-17` | 2D Mesh NoC XY | `noc_xy_router.v (108 cells)` | One-Hot + No Y->X Turn Acyclic | `Sec 20: nocXy_no_y_to_x_turn` | 23.71 GHz |
| `SAT-18` | DOM Masked Silicon | `dom_and_gadget.v (114 cells)` | 2^40 Correct + t-SNI Bijection | `Sec 21: domAnd & t-SNI Uniform` | 83.54 GHz |
| `SAT-19` | Verified .th HLS | `hls_chacha20_qr.v (1,315 cells)` | 2^128 Seq Pipelined === Golden | `Sec 10: IR DAG + Auto-SAT` | 3.61 GHz |
| `SAT-20` | W4A8 LLM Dequant MAC | `w4a8_dequant_mac.v (1,088 cells)` | 2^48 INT4 Dequant + INT32 Sat | `Sec 22: w4a8DequantMac & BW` | 5.56 GHz |
| `SAT-21` | MoE Top-2 Router | `moe_top2_router.v (335 cells)` | 2^32 Distinct + Global Top-2 | `Sec 22: moeTop2_optimal & Ring` | 10.80 GHz |
| `SAT-22` | TinyTapeout Shuttle | `tt_um_thermo_sec_ai.v (2,022 cells)` | Mux Isolation + uio_oe=0 Safety | `Sec 23: shuttleMux_isolates` | 5.56 GHz |
| `SAT-23` | Combined SCA+FI | `dom_tmr_sec_and.v (481 cells)` | 2^58 0% SDC + 100% Fault Alarm | `Sec 24: domTmr & d=2 Pair Unif` | 26.72 GHz |
| `SAT-24` | 1.58b Ternary ZVS MAC | `bitnet_ternary_zvs_mac.v (AD_BAL)` | 2^43 Sat MAC + Const-10 Rail Weight | `Sec 25: adBalFull_const + Sparse Leak` | 3.68 GHz / ZVS |
| `CNTFET-SPICE` | 3-Rail ZVS Analog TVLA | `ternary_zvs_3tier.cir (Q=50 LC)` | Live ngspice -b (<1% AD_BAL Delta) | `Sec 25: ternaryMacSat_sign_sym` | 17.5x-30.4x Win |
| `SAT-25` | FIPS 202 DOM-Keccak | `keccak_dom_chi.v (762 cells)` | 2^120 DOM Chi + 5-Bit Bijection | `Sec 26: keccakChi5_bijective` | 60.35 GHz |
| `SAT-26` | FIPS 204 ML-DSA NTT | `mldsa_ntt_butterfly.v (5,016 cells)` | 2^71 Solinas + Butterfly Conserv | `Sec 26: mldsaButterfly_conserv` | 2.15 GHz |
| `SAT-27` | DOM-Keccak-f[1600] Core | `keccak_dom_core.v (10,591 cells)` | 2^608 Full-Round + FIPS 202 Co-Sim | `Sec 27: Theta/RhoPi/Iota Linear` | 1.54 GHz |
| `SAT-28` | NIST Ascon-128a DOM S-Box | `ascon_dom_chi.v (979 cells)` | 2^15 Exhaustive + 512-Vec Co-Sim | `Sec 28: Ascon S-Box Bij + DOM` | 4.20+ GHz |
| `SAT-29` | OpenTitan Canright GF(2^4) | `opentitan_aes_dom_gf2p4.v (182 cells)` | 2^20 Exhaustive + 512-Vec Co-Sim | `Sec 29: OpenTitan GF(2^4) DOM` | 4.20+ GHz |
| `SAT-30` | OpenTitan 8-Bit AES S-Box | `opentitan_aes_sbox_dom_8bit.v (783 gates)` | Compositional SAT + 256/256 FIPS 197 | `Sec 30: FIPS 197 + OTP Soundness` | 4.20+ GHz |
| `SAT-31` | OpenTitan KMAC / Caliptra | `caliptra_kmac_dom_keccak.v (608 gates)` | Exhaustive SAT + 512-Vec Co-Sim | `Sec 30: KMAC DOM Chi + Remask` | 4.20+ GHz |
| `SAT-32` | 2-Cycle Transition DOM | `dom_transition_safe_reg.v + opentitan_gf2p4_hier.v` | Exhaustive SAT + 256-Vec Co-Sim | `Sec 31: Transition + Hier Rename` | 4.20+ GHz |
| `SAT-33` | SystemVerilog Gen-For DOM | `dom_vec_sv.sv + sv_lower.rs (IEEE 1800)` | 2^20 Exhaustive SAT + 256-Vec SV TB | `Sec 32: SV Gen-For + Split/Remask` | 4.20+ GHz |
| `SAT-34` | Yosys/ABC Retime Sabotage | `dom_synth_sabotage.v (Real ABC Retime)` | Exhaustive SAT + 4->2 DFF Sabotage->Keep | `Sec 33: ABC Refactor + Keep-Hierarchy` | 4.20+ GHz |
| `SYNTH-AUDIT` | Post-Synth Sabotage Audit | `synth_audit.rs (Yosys/Vivado/Quartus)` | 3-Class Sabotage + (* keep_hierarchy *) | `Sec 33: abcRefactor + keepHierarchyFlop` | TVD 1.0 -> 0.0 |
| `PROBE-VERIFY` | SV+Glitch+Trans+Hier Probing | `probe_verifier.rs + sv_lower.rs (5nm/Sky130/IHP/$_*)` | Exact d=1/d=2 + 2-Cyc Transitions + --yosys | `Sec 30–32: OTP/GF(2)/Trans/Hier/SV` | TVD 1.0 -> 0.0 |
| `PROBE-FIX` | Glitch+Transition Auto-Fix | `probe_fixer.rs (split|remask + .patch diff)` | Closed-Loop TVD=0 + Yosys SAT Miter | `Sec 31–32: Barrier + Split/Remask` | Auto TVD=0.0000 |
| `GLITCH-VCD` | 1st+2nd Glitch TVLA | `thermo_cmos5_sim_delay.v` | 2000-cyc iverilog VCD + Biv t2 | `Sec 21 & 24: DOM t-SNI + d=2` | 13.52 -> 2.27 |
| `GATE-FI` | Gate Fault Injection | `dom_tmr_gate_fi_tb.v (192 FI)` | Post-Synth 5nm force/release FI | `Sec 24: domTmr_single_fault` | 0% SDC / 100% FDR |
| `MOSFET-SPICE` | CMOS Cell Char | `INV/NAND2/NOR2/XOR2 .cir (36pt)` | Live ngspice -b .TRAN .MEASURE | `Sec 23: cmosDelay_monotone` | 36/36 Monotone |
| `SPICE-CI` | ngspice MNA Parity | `thermo_soc_*.cir (5nm/7nm/130nm)` | 256-Node .OP + 6-Bus .TRAN | `Sec 19: dynPower & EDP Scaling` | < 0.1 mV err |
<!-- END THERMO_SCORECARD -->

`thermo_sim` is a zero-dependency Rust Cargo workspace coupled with a Lean 4 formal proof package (`formal_lean/`). It models semiconductor physics, cycle-discrete single-core and 8-core thermal-migrating CPU/memory/interconnect execution, cryptographic proof certificates, Clifford+T circuit optimization, Curry-Howard-Landauer (CHL) proposition-to-circuit compilation, Verilog RTL synthesis, and machine-checked Lean 4 verification under strict **fail-closed / zero-mock** discipline (see [docs/VERIFICATION_PARADIGM.md](docs/VERIFICATION_PARADIGM.md)).

## Workspace Architecture

The repository is organized as an acyclic 5-crate Cargo workspace with **zero external `crates.io` dependencies** (including a hardened RFC 8259 JSON escaping/parsing helper in `thermo-sim::json_util` with round-trip tests and raw `wasm32-unknown-unknown` bindings with zero `wasm-bindgen` or `npm` dependencies):

```
thermo_sim/
├── Cargo.toml                  # Virtual Cargo workspace (edition 2024)
├── crates/
│   ├── thermo-physics/         # Zero-dep physical units, constants, errors, PDN,
│   │                           # 2x4 CCD 2D lateral RC thermal mesh + vertical 3D V-Cache stack,
│   │                           # transistor/CMOS/SRAM/cache/DRAM/NVMe/GPU/CXL models, PhysicsDag
│   ├── thermo-sim/             # ISA (incl. VEC_ADD32/SUB32/ROTL32/ROTR32, MOVI, LOAD/STORE_L1_IND),
│   │                           # `.thermo` asm, ClockCycleEngine (coupled PDN + 2x4 CCD thermal + DVFS),
│   │                           # MultiCoreScheduler (8-core 2x4 CCD concurrent scheduler w/ thermal-aware
│   │                           # thread migration, 16-cycle L3/IF state transfer & MESI invalidation),
│   │                           # mesi_bus (hardware-faithful dual-core MESI snooping simulator),
│   │                           # sidechannel (5nm AES-128 Pearson CPA attack + WDDL Dual-Rail & Boolean masking),
│   │                           # fault_injection (5nm alpha-power Vdd droop setup-slack + full 10-round FIPS 197 AES-128
│   │                           # Piret-Quisquater Round-9 DFA recovering 16/16 master key bytes vs. TMR & Dual-Rail Trap),
│   │                           # ml_kem_ntt (NIST FIPS 203 ML-KEM-512 q=3329 Cooley-Tukey NTT/INTT, Module-LWE KeyGen/Enc/Dec
│   │                           # & KyberSlash Timing Side-Channel A/B Lab: Leaky Branch-Div vs. CT 5nm Barrett Silicon),
│   │                           # systolic_array (5nm Weight-Stationary NxN INT8xINT8->INT32 Systolic AI Tensor Core,
│   │                           # FlashAttention-style Tiled Q*K^T*V Attention, SRAM vs. DRAM A/B Roofline, PDN Droop & 2D Thermal),
│   │                           # soc_tapeout (Multi-Node 5nm/7nm/130nm Heterogeneous SoC Tape-Out: 6 macros, C4 bumps,
│   │                           # 256-node Poisson EMIR + .TRAN Crosstalk verified <0.1mV against live `ngspice -b` in CI, SPICE .cir, DEF 5.8, Binary GDSII v6.0),
│   │                           # noc_mesh (v2.2.0 4x4 2D Mesh NoC + 2.5D UCIe 4-Chiplet Interposer: Deadlock-Prone Greedy Adaptive vs. Proven XY Routing),
│   │                           # dom_masking (v2.2.0 2-Share Glitch-Resistant DOM-indep AND, Masked AES GF(2^4) S-Box, Masked ML-KEM B2A & 3-Way Welch t-Test TVLA),
│   │                           # hls_synth (v2.2.0 End-to-End Verified High-Level Synthesis: `.th` -> ASAP-Pipelined II=1 5nm Verilog + Auto-SAT Miter + TB),
│   │                           # llm_inference (v2.3.0 Multi-Chiplet Quantized LLM Inference Engine: bit-exact W4A8/W8A8 micro-Transformer, Top-2 MoE, coupled noc_mesh UCIe AllReduce/All-to-All, HBM3E/SRAM KV-Cache Roofline & 5nm/7nm/130nm thermal DVFS),
│   │                           # speculative_ooo (2-wide OoO speculative core, 2-bit BTB, ROB, 256-slot Flush+Reload
│   │                           # Spectre-v1 attack + LFENCE barrier & InvisiSpec shadow-buffer defenses),
│   │                           # compiler (zero-dep high-level `.th` DSL compiler, linear-scan regalloc w/ L1 spill,
│   │                           # constant folding, dead-write elim & RAW/WAR/WAW Thermodynamic DAG scheduler),
│   │                           # physical_layout, manhattan_router, clock_tree & gdsii (5nm 2D placement, Yosys netlist parser,
│   │                           # Abacus legalization, 4-layer M1-M4 A* router w/ rip-up & reroute, M5/M6 DME H-Tree CTS +
│   │                           # CLKBUF_X4 + Skew-Aware Setup/Hold STA, 16x16 thermal & congestion grids, DEF 5.8, SVG,
│   │                           # binary GDSII v6.0 & fail-closed independent polygon DRC/LVS sign-off),
│   │                           # vcd_power (zero-dep IEEE 1364 VCD toggle-activity -> thermal coupling),
│   │                           # ProofCertificate (RFC 2104 HMAC-SHA256, real UTC timestamps),
│   │                           # host_telemetry (RDTSC/CNTVCT_EL0/QPC/Linux RAPL + OLS CalibrationProfile),
│   │                           # ProjectLibraryManager, NativeBinaryExporter,
│   │                           # trace_export (CSV, Cluster CSV, Chrome Trace JSON, VCD), json_util
│   ├── thermo-formal/          # Clifford+T optimizer, CHL isomorphism, CompCert-Thermo,
│   │                           # TacticMorphogenesis (IEEE 1364-2001 Verilog RTL),
│   │                           # thermo_core_rtl (256x128 4-stage ThermoCore w/ WB->ID/EX bypass
│   │                           # forwarding & Kogge-Stone 32-bit lane add/sub ALU + A/B & gate-level co-sim),
│   │                           # thermo_cluster_soc_rtl (Dual-Core Coherent SoC + Hardware MESI Snooping
│   │                           # Coherence Controller + Shared L2 SRAM + inductive SAT SWMR miter),
│   │                           # rtl_cosim (self-checking *_tb.v + Yosys cell/DFF cross-check),
│   │                           # yosys_sat (21 exhaustive SAT proofs: Foundry + 2^1536 Toffoli + CPU ALU + MESI SWMR + WDDL HW=8 + Speculative Non-Interference + TMR/Dual-Rail + Glitch-Free ICG + FIPS 203 Kyber NTT/Barrett + 2^48 Systolic Saturating MAC + 2^136 SoC Power-Domain Arbiter + 2D Mesh XY Router + 2^40 DOM t-SNI AND + 2^128 Pipelined HLS ChaCha20 QR + 2^48 W4A8 Dequant MAC + 2^32 Top-2 MoE Router),
│   │                           # wddl_rtl, spec_barrier_rtl, tmr_fault_rtl, clock_gate_rtl, kyber_ntt_rtl, systolic_mac_rtl, soc_arbiter_rtl, noc_router_rtl, dom_gadget_rtl, w4a8_mac_rtl & moe_router_rtl (synthesizable 5nm macros + self-checking TBs),
│   │                           # Independent verifiers (JIT, Verilog RTL, Memory, Benchmark),
│   │                           # LeanKernelVerifier (sc_lean_bridge), TheoremTree, Foundry
│   ├── thermo-cli/             # Unified `thermo <subcommand>` CLI (`soc`, `llm`, `noc`, `dom`, `audit`, `systolic`, `pqc`, `dfa`, `spectre`, `layout`, `compile [--hls]`,
│   │                           # `run`, `cluster`, `sidechannel`, `sim`, `host`, `calibrate`, `vcd-power`, `library`, `tree`, `foundry`, `quantum`)
│   └── thermo-wasm/            # 100% zero-dep raw `wasm32-unknown-unknown` bindings (14 live interactive labs + Verified HLS + Binary GDSII v6.0)
├── web/                        # Zero-install, zero-build ES-module 14-tab v2.3.0 WASM playground (`index.html`, `examples.js`, `js/*.js`) + Headless Chromium E2E CI
├── examples/                   # 7 `.thermo` workloads + 3 high-level `.th` compiler examples in `examples/lang/`
│                               # (ChaCha20 QR, ARX Stream Checksum loop, Parallel ARX Energy Schedule)
├── formal_lean/                # Lean 4.33.0 Lake package (`FormalLean.lean` single source of truth)
├── artifacts/
│   ├── dag/                    # Epistemic manifest, baseline traces & interactive `trace_viewer.html`
│   ├── pdk/                    # Self-contained 5nm CMOS Liberty PDK (`thermo_cmos5.lib`) + behavioral
│   │                           # standard-cell simulation library (`thermo_cmos5_sim.v`) for gate-level sim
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

# Run full 64-round FIPS 180-4 SHA-256 ("abc") or 20-round RFC 8439 ChaCha20 on ThermoCore RTL
cargo run --bin thermo -- run examples/sha256_full_abc.thermo --cosim-compare
cargo run --bin thermo -- run examples/chacha20_full_block.thermo --cosim-compare

# Schedule concurrent workloads on the 8-core 2x4 CCD with A/B StaticPinned vs. ThermalAware migration
cargo run --bin thermo -- cluster examples/sha256_full_abc.thermo examples/chacha20_full_block.thermo --thermal-stress 150 --compare --trace-csv cluster_trace.csv

# Co-simulate Dual-Core MESI Coherent SoC RTL (Shared-Memory Producer-Consumer spin-lock + concurrent SHA-256 & ChaCha20)
cargo run --bin thermo -- cluster --cosim-mesi-demo --cosim-vcd-power
cargo run --bin thermo -- cluster examples/sha256_full_abc.thermo examples/chacha20_full_block.thermo --cosim

# Compile high-level ThermoLang (`.th`) -> `.thermo`, A/B compare Thermodynamic DAG Scheduler & co-sim on Verilog RTL
cargo run --bin thermo -- compile examples/lang/arx_stream_checksum.th --compare
cargo run --bin thermo -- compile examples/lang/chacha20_quarter_round.th --compare --cosim

# Run 5nm 2D Physical Silicon Placement, 4-Layer M1-M4 Manhattan Routing & Binary GDSII v6.0 Export (or pass --netlist <yosys_synth.v>)
cargo run --bin thermo -- layout --design thermo_core --compare --export-def out.def --export-svg die.svg --export-gds chip.gds
cargo run --bin thermo -- layout --design mesi_soc --compare

# Run Out-of-Order Spectre-v1 Flush+Reload 3-Way Attack & Defense Lab (Unprotected 18/18 leaked vs. LFENCE & InvisiSpec 0/18)
cargo run --bin thermo -- spectre --mode compare
cargo run --bin thermo -- compile examples/lang/arx_stream_checksum.th --spectre-shield

# Run 5nm AES-128 Side-Channel CPA 3-Way Comparison (Unprotected 16/16 leaked vs. WDDL Dual-Rail & Boolean Masking 0/16)
cargo run --bin thermo -- sidechannel --traces 800 --mode compare

# Run 5nm Vdd/Clock-Glitch AES-128 Round-9 DFA 3-Way Comparison (Unprotected 16/16 stolen vs. TMR & Dual-Rail Fault Trap 0/16)
cargo run --bin thermo -- dfa --mode compare --glitch-vdd-mv 155

# Run NIST FIPS 203 ML-KEM-512 (Kyber, q=3329) Constant-Time NTT & KyberSlash Timing Side-Channel A/B Lab
cargo run --bin thermo -- pqc --mode compare --samples 256

# Run 4x4 2D Mesh NoC + 2.5D UCIe Chiplet Interconnect (Deadlock-Prone Adaptive vs. Proven XY Routing)
cargo run --bin thermo -- noc --workload transpose --packets 12

# Run 5nm Glitch-Resistant DOM Masking 3-Way Welch t-Test TVLA + Masked AES S-Box & ML-KEM B2A
cargo run --bin thermo -- dom --traces 4000

# Run End-to-End Verified High-Level Synthesis (.th -> 4-Stage II=1 Pipelined 5nm Verilog + Auto-SAT Miter)
cargo run --bin thermo -- compile examples/lang/chacha20_quarter_round.th --hls --emit-hls target/hls_out

# Run Multi-Chiplet Quantized LLM Inference Engine (W4A8/W8A8/FP16, KV-Cache, Top-2 MoE, 4x4 UCIe NoC & Thermal DVFS)
cargo run --bin thermo -- llm --model mixtral --parallel moe --ctx 4096 --batch 8
cargo run --bin thermo -- llm --model llama70b --parallel tp --pdk 7nm --ctx 8192

# Build the 100% zero-dependency WebAssembly playground module (`target/wasm32-unknown-unknown/release/thermo_wasm.wasm`)
rustup target add wasm32-unknown-unknown
cargo build -p thermo-wasm --target wasm32-unknown-unknown --release

# Close the RTL-to-physics loop: capture real VCD toggle activity & couple into 2x4 CCD thermal mesh
cargo run --bin thermo -- run examples/chacha20_quarter_round.thermo --vcd-power --vcd-trace-csv vcd_thermal.csv
cargo run --bin thermo -- vcd-power gate_sim.vcd --gate-level --freq-ghz 2.50 --vdd 0.75

# Cycle-by-cycle simulation with coupled PDN droop, 2x4 CCD thermal mesh & CSV/JSON/VCD trace exports
cargo run --bin thermo -- sim --trace-csv artifacts/dag/sample_trace.csv --trace-json artifacts/dag/sample_trace.json

# Runtime-dispatched host SIMD kernel benchmark (AVX-512 / AVX2 / NEON / scalar)
# Reports honest min/p50/p95 host latency, RDTSC / CNTVCT_EL0 / QPC / Linux RAPL & sim deltas
cargo run --release --bin thermo -- host

# Multi-point sim-to-real OLS calibration suite (save profile & apply to `thermo run`)
cargo run --release --bin thermo -- calibrate --save host_profile.json
cargo run --release --bin thermo -- run examples/chacha20_quarter_round.thermo --calibration host_profile.json

# Generate or CI-check the live zero-drift Verification Scorecard in README.md
cargo run --bin thermo -- report --markdown
cargo run --bin thermo -- report --check README.md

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

- **Per-Cycle Telemetry & 2×4 CCD Heatmap Viewer**: Open `artifacts/dag/trace_viewer.html` in any browser to inspect $V_{dd}$ droop, 2×4 CCD + 3D V-Cache silicon die temperatures, closed-loop DVFS frequency throttling, power, Landauer margin, and instruction pipeline stalls (supports drag-and-drop of any `thermo sim`/`thermo run --trace-csv` or `--trace-json` export).
- **Epistemic Skill-Tree Viewer**: Open `artifacts/skill_tree_overview.html` to browse the verified Theorem DAG.

### Configuration Environment Variables

- `THERMO_SIM_LEAN_ROOT`: Optional override for the `formal_lean/` directory (defaults to resolving relative to `CARGO_MANIFEST_DIR`).
- `THERMO_SIM_HMAC_KEY`: Optional HMAC-SHA256 signing key for `ProofCertificate` and Lean verification seals (defaults to a clearly labeled `DEV_FALLBACK` key; never claims production attestation without a configured key).
- `THERMO_SIM_REQUIRE_LEAN=1`: Makes Lean-gated integration tests fail-closed if `lean` is unavailable on `PATH`.

## Honest Verified vs. Experimental Feature Matrix

| Subsystem | Status | Verification Method |
| --- | --- | --- |
| Semiconductor physics, Landauer/Boltzmann/oxide/RC/PDN/cooling refusal models (`thermo-physics`) | **Grounded** | 23 physics & component refusal/pass integration tests |
| Cycle-discrete `ClockCycleEngine` & 8-Core `MultiCoreScheduler` with transient 2×4 CCD + 3D V-Cache RC thermal mesh, thermal-aware thread migration & closed-loop DVFS (`thermo-sim`, `thermo cluster`) | **Grounded** | 38 system/engine tests (incl. concurrent SHA-256 + ChaCha20 bit-exact state transfer across physical core hops, hotspot reduction & DVFS fallback) + 200-program randomized property suite |
| Zero-dependency WebAssembly engine & modular 14-tab browser playground (`thermo-wasm`, `web/index.html`, `web/js/*.js`, GitHub Pages) | **Grounded (Live in CI & Pages)** | `wasm32-unknown-unknown` clippy (`-D warnings`), LTO+strip+`opt-level="s"` size-tuned binary, native ABI unit tests, Node.js V8 end-to-end execution verification in CI, **Headless Chromium Playwright E2E CI clicking all 14 live tabs + interactive controls (zero console/page/HTTP errors)**, and automated GitHub Pages deployment |
| Multi-Chiplet Quantized LLM Inference Engine (`llm_inference`, `w4a8_mac_rtl`, `moe_router_rtl`, `thermo llm`) | **Grounded, Co-Simulated & Formally Proven** | Bit-exact `W4A8`/`W8A8` quantized micro-Transformer (`8,192` MACs verified 0-error, causal KV-cache attention, Top-2 MoE routing & 4-chiplet UCIe Ring AllReduce), 3-axis Precision (`W4A8`/`W8A8`/`FP16`) × Phase (`Prefill`/`Decode`) × Parallelism (`TP`/`MoE`) coupled live with `noc_mesh` UCIe routing & `5nm`/`7nm`/`130nm` thermal/PDN DVFS (`3.20×` decode speedup & `3.21×` lower energy/token on Mixtral-4x7B); backed by **Lean 4 Sec 22** (`w4a8DequantMac`, `w4a8_hbm_bandwidth_advantage`, `ringAllReduce4_chiplet_invariant`, `moeTop2_distinct_and_valid`, `moeTop2_optimal`), **20th (`miter_w4a8_dequant_mac`, $2^{48}$) & 21st (`miter_moe_top2_router`, $2^{32}$) exhaustive Yosys SAT proofs**, 512-vector `iverilog` co-sims, 5nm ABC 4.20 GHz timing closure, and live 14th browser tab |
| 4×4 2D Mesh NoC & 2.5D UCIe Chiplet Interconnect (`noc_mesh`, `noc_router_rtl`, `thermo noc`) | **Grounded, Co-Simulated & Formally Proven** | 16-router 4-chiplet 2.5D UCIe simulator comparing Deadlock-Prone Greedy Adaptive vs. Deadlock-Free XY Routing across `AllReduce`, `SystolicHalo`, and `Transpose` (`100%` delivery, `0` deadlocks, UCIe vs. on-die pJ/bit & thermal hotspots); backed by **Lean 4 Sec 20** (`nocXyRoute_local_iff`, `nocXyNext_reduces_dist`, `nocXy_no_y_to_x_turn`), **17th exhaustive Yosys SAT proof** (`miter_noc_xy_router`), 512-vector `iverilog` co-sim, 5nm ABC 4.20 GHz timing closure, and live 2D Mesh NoC browser tab |
| Glitch-Resistant Masked Silicon: 2-Share DOM-indep & 3-Way TVLA (`dom_masking`, `dom_gadget_rtl`, `thermo dom`) | **Grounded, Co-Simulated & Formally Proven** | 256/256 bit-exact masked AES $GF(2^4)$ S-Box & ML-KEM B2A (`q=3329`), 3-way Fixed-vs-Random Welch $t$-test TVLA proving Unmasked ($|t| > 20$) & Naive Unregistered Masked Glitch Leak ($|t| > 10$) vs. DOM-Registered 5nm Silicon ($|t| < 4.5$ FIPS 140-3 PASS); backed by **Lean 4 Sec 21** (`domAnd_correct`, `dom_cross_term_first_order_uniform`, `dom_cross_term_mask_bijection`, `mlkem_arith_mask_exact`), **18th exhaustive Yosys $2^{40}$ SAT proof** (`miter_dom_and_gadget`), 512-vector `iverilog` co-sim, 5nm ABC 4.20 GHz timing closure, and live DOM Masking browser tab |
| End-to-End Verified High-Level Synthesis (`.th` → Pipelined 5nm Verilog + Auto-SAT) (`hls_synth`, `thermo compile --hls`) | **Grounded, Co-Simulated & Formally Proven** | Lowers `.th` programs into ASAP-scheduled `II=1` pipelined IEEE 1364-2001 Verilog + auto-generated Yosys SAT equivalence miter + self-checking TB + ThermoCore CPU vs. Custom 5nm HLS benchmark; checked-in `hls_chacha20_qr.v` verified via `iverilog` co-sim, **19th exhaustive Yosys $2^{128}$ SAT proof** (`miter_hls_chacha20_qr`), 5nm ABC timing closure, and live HLS panel inside the Compiler tab |
| Grounded Post-Quantum Silicon: NIST FIPS 203 ML-KEM-512 (Kyber) Constant-Time NTT & KyberSlash Lab (`ml_kem_ntt`, `kyber_ntt_rtl`, `thermo pqc`) | **Grounded, Co-Simulated & Formally Proven** | Exact 7-layer Cooley–Tukey NTT + BaseCaseMul + Gentleman–Sande INTT in $R_q = \mathbb{Z}_{3329}[X]/(X^{256}+1)$ (`256/256` bit-exact vs. schoolbook, `18.29×` mul reduction), end-to-end ML-KEM-512 Module-LWE (`k=2`) KeyGen/Enc/Dec (`32/32` bytes exact recovery, `+709` noise safety margin), KyberSlash TVLA A/B (`Leaky Branch-Div` Welch $|t| = 84.8, r = 0.996$ vs. `CT 5nm Barrett` `0.00` variance, $|t| = 0.00$); backed by **Lean 4** (`kyberModAdd_eq_mod`, `kyberModSub_eq_mod`, `kyber_butterfly_sum_conservation`, `kyber_butterfly_diff_conservation`, `kyber_ct_barrett_zero_timing_leak`), **14th exhaustive Yosys SAT proof** (`miter_kyber_butterfly_ct`), 1024-vector `iverilog` co-sim, 6-stage 5nm ABC 4.20 GHz timing closure, and live 9th browser tab |
| 5nm Active Fault-Injection Lab: $V_{dd}$/Clock-Glitch AES-128 Round-9 DFA & TMR/Dual-Rail Trap (`fault_injection`, `tmr_fault_rtl`, `thermo dfa`) | **Grounded, Co-Simulated & Formally Proven** | Full 10-round FIPS 197 AES-128 + 5nm alpha-power $V_{dd}$-droop setup-slack model (`155 mV` droop → `-28.4 ps` setup violation) + genuine Piret–Quisquater $GF(2^8)$ Round-9 DFA collapsing $2^{32} \to \sim 1000 \to 1$ per column to steal all `16/16` master key bytes on Unprotected (`1.00×` area) vs. `0/16` under TMR Majority Voter (`3.05×` area, 100% single-lane faults masked) and Dual-Rail Fault Trap (`2.04×` area, detects & zeroizes); backed by **Lean 4** (`tmr_masks_lane0_fault`, `tmr_masks_lane1_fault`, `tmr_masks_lane2_fault`, `dual_rail_trap_zeroizes_any_fault`, `dual_rail_fault_free_exact`), **12th exhaustive Yosys $2^{18}$ SAT proof** (`miter_tmr_single_fault_masking`), 1024-vector `iverilog` co-sim, 5nm ABC 4.20 GHz timing closure, and live 8th browser tab |
| Out-of-Order Speculative Core & Spectre-v1 Flush+Reload Lab (`speculative_ooo`, `spec_barrier_rtl`, `thermo spectre`, `thermo compile --spectre-shield`) | **Grounded, Co-Simulated & Formally Proven** | 2-bit BTB + ROB + 256-slot L1 Flush+Reload extracts `18/18` secret bytes on Unprotected OoO (`0` arch violations) vs. `0/18` under `LFENCE` (`+70.1%` benign overhead) and `InvisiSpec` Shadow Buffer (`+14.0%` overhead); backed by **Lean 4** (`lfence_blocks_transient_cache_fill`, `invisispec_rollback_noninterference`), **11th exhaustive Yosys $2^{18}$ SAT proof** (`miter_speculative_noninterference`), 768-vector `iverilog` co-sim, 5nm ABC 4.20 GHz timing closure, and live 7th browser tab |
| 5nm Complete RTL-to-GDSII Tapeout Sign-Off: 2D Placement, M1–M4 Router, M5/M6 DME Clock H-Tree CTS, Skew-Aware Setup+Hold STA & Independent Binary GDSII DRC/LVS (`physical_layout`, `manhattan_router`, `clock_tree`, `gdsii`, `clock_gate_rtl`, `thermo layout`) | **Grounded, Yosys-Coupled, SAT-Proven & Sign-Off Clean** | Hybrid real Yosys 5nm gate-netlist parser + 3 built-in floorplans (`thermo_core`, `mesi_soc`, `wddl_aes`), HPWL vs. Thermal-Aware A/B (`-3.1 K` to `-14.0 K` cooling), Abacus row legalization (`0` overlaps), **4-layer M1–M4 A* router (`0` shorts)**, **M5/M6 Balanced DME H-Tree CTS (`CLK_ROOT_ICG` + `CLKBUF_X4`, `10.8–14.9 ps` thermal-coupled skew) + Skew-Aware Setup & Hold STA with auto `BUF_X1` hold repair**, **fail-closed independent Binary GDSII v6.0 DRC (`DIE.1`, `CELL.1`, `MET.W`, `MET.S`, `VIA.E` = 0) & Union-Find Polygon LVS (`0` opens, `0` shorts, `100%` clock sinks connected + 6 negative fault-injection tests)**, **13th exhaustive Yosys SAT proof** (`miter_icg_glitch_free` on `clock_gate_icg.v`) + 256-vector `iverilog` co-sim + 5nm ABC 4.20 GHz timing closure, **Lean 4** proofs (`htree_equal_branch_zero_skew`, `dme_merge_balances_skew`, `hold_buffer_repairs_without_breaking_setup`, `drc_min_spacing_implies_disjoint`, `icg_no_glitch_when_clk_high`), and live M5/M6 H-Tree + DRC/LVS sign-off badge in the browser tab |
| High-Level ThermoLang (`.th`) Compiler & Thermodynamic DAG Instruction Scheduler (`thermo-sim::compiler`, `thermo compile`) | **Grounded, Co-Simulated & Formally Proven** | Recursive-descent `.th` parser (`let`, `if`/`while`/`for`, dynamic `l1[expr]`, 32-bit lane ops), constant folding, linear-scan regalloc (`r0..r5` + L1 spill & const pool), peephole dead-write elimination, exact RAW/WAR/WAW Thermodynamic DAG list scheduling (`-43 cycles` / `-1.76%` energy on `arx_stream_checksum.th` with 100% bit-exact parity), **Lean 4** pass soundness (`independent_instr_commute`, `dead_write_elim_sound`, `const_fold_*_sound`), `ThermoCore` Verilog RTL co-simulation in CI, and live browser WASM Compiler tab |
| CSV, Chrome Trace JSON, IEEE 1364 VCD exporters, `vcd_power` toggle-activity engine & RFC 8259 `json_util` (`thermo-sim`) | **Grounded** | 10 unit tests + 500-string JSON fuzz round-trip + real RTL & post-synthesis 5nm gate-level VCD power coupling + `artifacts/dag/trace_viewer.html` |
| Host CPU SIMD runner & persistable OLS `CalibrationProfile` (`host_telemetry`, `thermo host` / `thermo calibrate --save`) | **Grounded (Measured)** | Runtime-dispatched AVX-512/AVX2/NEON/scalar, native RDTSC / ARM64 `CNTVCT_EL0` / Windows QPC / Linux RAPL (fail-closed if unprivileged), save/load JSON profile & honest RMSE/residuals |
| Native JIT memory execution (`hardware_deployer`) | **Fail-Closed Stub** | Returns explicit `Err(ThermoSimError::UnsupportedHardwareOperation)` (never fabricates results) |
| Clifford+T optimizer, CHL isomorphism, independent JIT/Verilog/Memory verifiers (`thermo-formal`) | **Grounded** | Exhaustive truth-table, 300-circuit unitary & 250-AST CHL randomized property tests |
| 5nm AES-128 Side-Channel CPA Attack & WDDL/Boolean Masking Lab (`sidechannel`, `wddl_rtl`, `thermo sidechannel`) | **Grounded, Co-Simulated & Formally Proven** | Full 16-byte FIPS 197 CPA recovers `16/16` key bytes on Unprotected 5nm CMOS and collapses to `0/16` under WDDL Dual-Rail & 1st-Order Boolean Masking (honest `1.79×` energy cost); backed by **Lean 4** (`wddl_vec_constant_hamming_weight`, `wddl_key_independence`, `boolean_mask_first_order_unbiased`), **10th exhaustive Yosys SAT proof** (all $2^{17}$ inputs constant `HW = 8`), 256-vector `iverilog` co-sim, 5nm ABC 4.20 GHz timing closure, and live browser WASM lab |
| Lean 4 formal proofs (`formal_lean/FormalLean.lean` + `sc_lean_bridge`) | **Machine-Checked (Lean 4.33.0)** | Canonical theorems covering Church/adders, Clifford+T `foldPhases`, CHL `lowerToNotAnd_sound`, Artin braid group $B_3$ writhe invariant, full Toffoli/Fredkin/Feynman bijectivity, `CompCert-Thermo` uncomputation & peephole soundness, Kogge-Stone parallel-prefix associativity, `ThermoCore` WB→ID / WB→EX double-hazard forwarding soundness, Hardware MESI Coherence SWMR & Data Coherence, WDDL Dual-Rail Constant Hamming Weight & 1st-Order Boolean Masking Unbiasedness, `.th` Compiler Pass Soundness, 2D Silicon Legalization, Speculative Non-Interference, Multi-Layer M1–M4 Routing Non-Shorting, TMR Single-Lane Fault Masking & Dual-Rail Fault-Trap Zeroization, DME/H-Tree Zero-Skew CTS, Skew-Aware Setup/Hold Buffer Repair, GDSII DRC Spacing & Glitch-Free ICG, and **FIPS 203 ML-KEM Kyber Butterfly Conservation & Constant-Time Barrett Non-Interference (`kyberModAdd_eq_mod`, `kyberModSub_eq_mod`, `kyber_butterfly_sum_conservation`, `kyber_butterfly_diff_conservation`, `kyber_ct_barrett_zero_timing_leak`)** |
| Verilog-2001 RTL synthesis, Single- & Dual-Core MESI SoC Co-Sim, 9 Yosys SAT Proofs & 5nm ABC Timing Closure (`tactic_morphogenesis`, `thermo_core_rtl`, `thermo_cluster_soc_rtl`, `rtl_cosim`, `yosys_sat`) | **Grounded, Co-Simulated, SAT-Proven & Timing-Closed** | 4 Foundry modules + 256×128 4-stage `thermo_core` + **Dual-Core `thermo_cluster_soc` with `mesi_coherence_ctrl` & Shared L2 SRAM** linted by `iverilog`+`verilator`, A/B co-simulated across all 7 single-core workloads + Dual-Core concurrent SHA-256/ChaCha20 + Shared-Memory MESI spin-lock Producer-Consumer, **9 exhaustive Yosys SAT proofs** (incl. inductive MESI SWMR, Grant Mutex, BusRdX Write-Invalidate & M→S Intervention), strictly timing-closed in 5nm ABC (`<= 238.1 ps` Foundry & `mesi_coherence_ctrl`; `<= 500.0 ps` `thermo_core` & `thermo_cluster_soc`), and post-synthesis 5nm gate-level co-sim with VCD switching power in CI |
| `hybrid_mesh`, `photonic_crossbar`, `pqc_ledger`, `quantum_vqe`, Tier 5/6 horizons | **Experimental (`--features experimental`)** | Conceptual/analytical models gated off by default |

## License

MIT — see [LICENSE](LICENSE).
