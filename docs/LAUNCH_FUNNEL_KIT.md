# `thermo_sim` Hardware Security Verification IP & Pre-Tapeout Audit — Launch & Acquisition Kit (`v3.6.0`)

This kit operationalizes the customer acquisition funnel backed by:
- **Commercial Landing Page**: `https://blobicue.github.io/thermo_sim/services.html`
- **Live Open-Source Silicon Leakage Leaderboard (8 Cores, incl. Upstream lowRISC OpenTitan `aes_dom_indep_mul_gf2p4`)**: `https://blobicue.github.io/thermo_sim/silicon_benchmark.html` & `https://blobicue.github.io/thermo_sim/#tab=benchmark`
- **Zero-Upload WASM Probing & Lab Trace Verifier**: `https://blobicue.github.io/thermo_sim/#tab=probe_lab`
- **Post-NDA Hardware-Bound Hybrid-PQ Client Vault (`Blobicue/thermo_vault` `v0.7.0`)**: `https://owencruise.tail70b495.ts.net/account.html` (1-Tap Passkeys + FIPS 203 ML-KEM-768 + FIPS 204 ML-DSA-65 + Windows DPAPI + real-time signup toast alerts + 1-click Host Quick-Join)
- **Reusable GitHub Action**: `uses: Blobicue/thermo_sim@v3.6.0`

---

## 1. Funnel Configuration Status (100% Live)

`FUNNEL_CONFIG` in `web/js/services.js` is wired live on GitHub Pages:
1. **`contactEmail`**: `owencruise1@gmail.com`
2. **`bookingUrl`**: `https://cal.com/blobicue` (wires every booking CTA across `services.html`, `silicon_benchmark.html`, and `#tab=benchmark`)
3. **`vaultUrl`**: `https://owencruise.tail70b495.ts.net/account.html` (hardware-bound Windows Scheduled Task `ThermoVaultServer` running `thermo_vault v0.7.0` over Tailscale Funnel HTTPS, managed via Antigravity MCP with real-time desktop signup notifications)
4. **`formEndpoint`** *(optional)*: Paste a Formspree/Web3Forms URL if you prefer webhook capture over `mailto:` + clipboard copy.

---

## 2. GitHub Marketplace Publishing Checklist (`action.yml`)

Your root `action.yml` already passes GitHub Marketplace validation (`name`, `description`, `author`, `branding: { icon: shield, color: blue }`). To publish publicly (1-minute UI click):
1. Open **Edit Release `v3.6.0`**: `https://github.com/Blobicue/thermo_sim/releases/edit/v3.6.0`
2. Check **"Publish this Action to the GitHub Marketplace"**.
3. Select Primary Category: **`Security`**, Secondary Category: **`Code quality`**.
4. Confirm `action.yml` validation is green and click **Update release**.
5. Share `https://github.com/marketplace/actions/thermo_sim-hardware-security-verification-sdk` with `?utm_source=github_marketplace` links back to `/services.html`.

---

## 3. Ready-to-Post Technical Teardowns (Top-of-Funnel Traffic)

### A. Hacker News (`Show HN`)
- **Title**: `Show HN: Static glitch-probing teardown of OpenTitan's GF(2^4) AES DOM in Rust/WASM`
- **URL**: `https://blobicue.github.io/thermo_sim/#tab=benchmark`
- **First Comment**:
  > Hi HN — I built `thermo_sim v3.6.0`, a zero-dependency Rust + Lean 4 hardware security verification suite compiled to raw `wasm32-unknown-unknown` (zero `crates.io` deps, zero npm bundler).
  >
  > The live `#tab=benchmark` leaderboard runs **static $d=1$ glitch-extended robust probing** (with exact maskVerif-style semantic one-time-pad leaf reduction + Total Variation Distance) and **5nm delay-annotated gate-level glitch VCD TVLA** across 8 open-source cryptographic cores:
  >
  > 1. **Upstream lowRISC OpenTitan `aes_dom_indep_mul_gf2p4`** (`lowRISC/opentitan @ a56bfa7`, Apache-2.0): exact Canright normal-basis `GF(2^4)` multiplier synthesized through Yosys+ABC to 5nm Liberty (`182` cells, `4.20+ GHz`). Flattened unregistered synthesis leaks `y[0..3]` (`TVD = 1.000`, pinpointing exact leaking wires), while `Pipeline=1` with `DFFR_X1` barriers passes with **0 leaking wires (`TVD = 0.000`)**, verified by exhaustive `SAT-29` (`2^20` inputs) and 8 Lean 4 Section 29 theorems.
  > 2. **NIST SP 800-232 Ascon-128a 5-Bit S-Box** (`SAT-28`, Lean 4 Sec 28) — where our verifier caught a real Stage-0 affine pre-mix/chi glitch collision before we added the pre-mix register barrier.
  > 3. **NIST FIPS 202 Keccak-f[1600] Chi Layer** (`SAT-27`, Lean 4 Sec 27).
  >
  > Standalone HTML report: `https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=hn&utm_campaign=v36_opentitan`
  >
  > On `#tab=probe_lab` you can also drag-and-drop real ChipWhisperer `.npy`, Riscure `.trs`, or `.csv` captures for 1st+2nd-order TVLA, SNR/NICV, and 256-key CPA—100% locally in browser WASM (zero uploads).
  >
  > For teams needing confidential pre-tapeout RTL audits, we also open-sourced `thermo_vault` (`https://github.com/Blobicue/thermo_vault`) — a 100% Rust Passkey + Hybrid Post-Quantum (`FIPS 203 ML-KEM-768` + `FIPS 204 ML-DSA-65`) time-gated E2EE audit channel that embeds `thermo_wasm.wasm` for zero-upload in-browser inspection and cryptographically auto-shreds after the scheduled window.
  >
  > Happy to answer questions on glitch-extended probing, semantic OTP reduction on Yosys/ABC netlists, OpenTitan Canright `GF(2^4)` masking, or raw Rust→WASM!

### B. Reddit (`r/FPGA`, `r/ASIC`, `r/chipdesign`, `r/cryptography`)
- **Title**: `We ran static glitch-extended probing on Yosys-synthesized OpenTitan GF(2^4) AES DOM, NIST Ascon-128a, and Keccak-f[1600] — live in browser WASM`
- **Body**:
  > One of the easiest ways to burn an MPW spin or fail a FIPS 140-3 lab test is letting synthesis flatten masked domains across unequal-delay combinational gates before a flip-flop boundary.
  >
  > We just shipped **`thermo_sim v3.6.0`** (MIT, zero external Rust/JS deps) with a reproducible 8-core open-source silicon leakage teardown:
  > - **Upstream lowRISC OpenTitan `aes_dom_indep_mul_gf2p4` (`a56bfa7`, Apache-2.0)**: exact Canright normal-basis `GF(2^4)` DOM multiplier. Our static verifier (`thermo probe-verify`) parses the real Yosys+ABC 5nm Liberty netlist, catches flattened unregistered synthesis (`TVD = 1.000`, pinpointing `_000_`, `_041_`, `_046_`), and proves `Pipeline=1` with `DFFR_X1` barriers clean (`0` leaking wires, `TVD = 0.000`, `182` 5nm cells, `SAT-29` + Lean 4 Sec 29).
  > - **NIST SP 800-232 Ascon-128a** (`SAT-28`) & **FIPS 202 Keccak-f[1600]** (`SAT-27`) side-by-side vulnerable vs. 2-share DOM benchmarks.
  > - **Real Oscilloscope Trace Analyzer (`thermo trace-audit`)**: native `.npy`, `.trs`, and `.csv` parsers running 1st/2nd-order TVLA, SNR/NICV, and 256-key CPA.
  > - **Reusable GitHub Action (`uses: Blobicue/thermo_sim@v3.6.0`)**: fail PRs on glitch-probing regressions or VCD TVLA leaks with SARIF v2.1.0 Code Scanning output.
  >
  > Live zero-install browser leaderboard (100% local WASM): `https://blobicue.github.io/thermo_sim/#tab=benchmark?utm_source=reddit&utm_campaign=v36_opentitan`
  > Standalone HTML report: `https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=reddit&utm_campaign=v36_opentitan`
  > Pre-tapeout audit services: `https://blobicue.github.io/thermo_sim/services.html?utm_source=reddit&utm_campaign=v36_opentitan`

### C. LinkedIn / X — Launch Post + 45-Second Demo Script
- **Post Copy**:
  > Upstream open-source masked RTL is only as glitch-resistant as the post-synthesis gate netlist that hits tape-out.
  >
  > Today we released `thermo_sim v3.6.0` with a reproducible 8-core pre-tapeout leakage teardown — including upstream lowRISC OpenTitan's Canright normal-basis `GF(2^4)` DOM multiplier (`a56bfa7`), NIST SP 800-232 Ascon-128a, and FIPS 202 Keccak-f[1600].
  >
  > In `< 50 ms` on real Yosys+ABC 5nm synthesized netlists, `thermo probe-verify` pinpoints exact leaking wires when synthesis flattens Stage-1 barriers (`TVD = 1.000`) and proves registered `Pipeline=1` DOM clean (`0` leaks, `TVD = 0.000`) — backed by 29 exhaustive Yosys SAT proofs and 140+ Lean 4 theorems (0 `sorry`).
  >
  > Run it live in browser WASM (zero uploads): `https://blobicue.github.io/thermo_sim/#tab=benchmark?utm_source=linkedin&utm_campaign=v36_opentitan`
  > Pre-tapeout diagnostic & Post-NDA Hybrid-PQ Client Vault: `https://blobicue.github.io/thermo_sim/services.html?utm_source=linkedin&utm_campaign=v36_opentitan`
- **45-Second Screen-Recording Script**:
  1. **0:00–0:10**: Open `#tab=benchmark` and point to the 8-core OpenTitan `GF(2^4)` / Ascon / Keccak matrix (`4/4 LEAKS CAUGHT · 4/4 DOM PASS`).
  2. **0:10–0:22**: Select `opentitan_gf2p4_dom_unreg` in the Netlist Inspector → highlight exact leaking wire (`TVD = 1.00`) vs. `opentitan_gf2p4_dom_reg` (`16 DFFR_X1`, `TVD = 0.00`).
  3. **0:22–0:35**: Switch to `#tab=probe_lab` → show `.npy` CPA key recovery + `Riscure 3-Share DOM d=2 (.trs)` FIPS PASS.
  4. **0:35–0:45**: Show `services.html` → `https://cal.com/blobicue` + `https://owencruise.tail70b495.ts.net/account.html` (1-tap Passkey + ML-KEM-768 Client Vault).

---

## 4. 10 Researched Target Accounts & Personalized Outbound Messages

All 10 accounts below are active hardware-wallet, open-silicon RoT, PQC IP, or TinyTapeout cryptography teams. Every message offers a concrete, zero-friction **free 15-minute diagnostic** on `https://cal.com/blobicue` (and mentions the Passkey + ML-KEM-768 Post-NDA Client Vault at `https://owencruise.tail70b495.ts.net/account.html` for confidential RTL).

### 1. Tropic Square (TROPIC01 Transparent Secure Element — Prague)
- **Why they fit**: Shipping TROPIC01, the first open/auditable secure element (integrated in Trezor Safe 7); public transparency + physical SCA/FI auditability is literally their core moat.
- **Personalized Note**:
  > Hi [Name] — huge fan of what Tropic Square achieved getting TROPIC01 into production silicon on Trezor Safe 7.
  >
  > We just published an open-source, zero-upload static glitch-extended probing verifier (`thermo_sim v3.6.0`) with a live 5nm teardown of upstream OpenTitan `aes_dom_indep_mul_gf2p4`, NIST Ascon-128a, and Keccak-f[1600]: `https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=outbound&utm_campaign=tropicsquare`
  >
  > It runs exact `d=1`/`d=2` glitch-extended probing directly on synthesized gate netlists and 1st/2nd-order TVLA + CPA on `.npy`/`.trs`/`.vcd` captures in CI (SARIF v2.1.0 + HMAC-sealed FIPS 140-3 HTML reports).
  >
  > Happy to run a free 15-minute pre-tapeout diagnostic on one masked sub-block (or walk through how we catch synthesis-flattened glitch leaks): `https://cal.com/blobicue` (we also run a Passkey + ML-KEM-768 time-gated post-NDA vault at `https://owencruise.tail70b495.ts.net/account.html`).

### 2. ZeroRISC (OpenTitan / Caliptra / Pavona Open Silicon Platform)
- **Why they fit**: Operationalizing OpenTitan & Caliptra with silicon-native CI and PQC RoT blocks; our v3.6.0 teardown literally benchmarks upstream OpenTitan `aes_sbox_dom.sv` (`a56bfa7`)!
- **Personalized Note**:
  > Hi [Name] — been following ZeroRISC's silicon-native CI work around OpenTitan and Caliptra closely.
  >
  > We just shipped `thermo_sim v3.6.0` featuring a live post-synthesis 5nm glitch-probing teardown of upstream OpenTitan `aes_dom_indep_mul_gf2p4` (`a56bfa7`, `SAT-29` + Lean 4 Sec 29) that catches flattened cross-domain glitch leaks (`TVD = 1.000`) and verifies `Pipeline=1` registered barriers (`0` leaks) in `< 50 ms` inside a reusable GitHub Action (`uses: Blobicue/thermo_sim@v3.6.0`): `https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=outbound&utm_campaign=zerorisc`
  >
  > Would love to compare notes on gating post-synthesis masked RTL in CI — open to a quick 15-minute diagnostic chat? `https://cal.com/blobicue`

### 3. PQShield (Post-Quantum Cryptography Silicon IP — ML-KEM / ML-DSA / Keccak)
- **Why they fit**: Shipping production masked ML-KEM, ML-DSA, and SHA-3/Keccak IP cores for ASIC/FPGA/MCUs with strict SCA & FIPS 140-3 requirements.
- **Personalized Note**:
  > Hi [Name] — saw PQShield's latest PQC hardware IP work across ML-KEM, ML-DSA, and masked Keccak for constrained silicon.
  >
  > We open-sourced `thermo_sim v3.6.0` (zero-dependency Rust + WASM) with a 2-share multi-cycle `keccak_dom_core.v` (`SAT-27`), constant-time FIPS 204 ML-DSA NTT checks, native ChipWhisperer `.npy` / Riscure `.trs` 1st+2nd-order TVLA + CPA, and a static glitch-extended probing verifier for synthesized Liberty gate netlists: `https://blobicue.github.io/thermo_sim/#tab=benchmark?utm_source=outbound&utm_campaign=pqshield`
  >
  > If your verification team ever wants an independent pre-tapeout glitch-probing + gate-level FI pass (fixed-scope 5-day pilot under NDA via our Hybrid-PQ Client Vault), happy to do a free 15-minute scoping walkthrough: `https://cal.com/blobicue`

### 4. Xiphera (Quantum-Safe FPGA & ASIC Cryptographic IP Cores — Finland)
- **Why they fit**: Specialized compact FPGA/ASIC IP vendor shipping ML-KEM, ML-DSA, AES, and SHA-3 cores where lean pre-tapeout SCA/FI CI verification has immediate ROI.
- **Personalized Note**:
  > Hi [Name] — impressive footprint numbers on Xiphera's quantum-safe ML-KEM / ML-DSA and AES IP cores for FPGA and ASIC targets.
  >
  > We built a zero-upload Rust/WASM static glitch-probing + VCD/oscilloscope TVLA verifier (`thermo_sim v3.6.0`) that catches synthesis-induced masking regressions before lab testing (`https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=outbound&utm_campaign=xiphera`) and runs as a drop-in GitHub Action (`SARIF v2.1.0` + HTML FIPS 140-3 certificate).
  >
  > Worth a quick 15-minute diagnostic on one of your upcoming masked PQC or AES cores? `https://cal.com/blobicue`

### 5. KiviCore (KiviPQC Area-Optimized PQC Hardware IP)
- **Why they fit**: Area-optimized `KiviPQC-KEM`, `KiviPQC-DSA`, and `KiviPQC-Box` cores targeting constrained FPGAs/ASICs where register-barrier placement vs. LUT/gate budget is a constant trade-off.
- **Personalized Note**:
  > Hi [Name] — really like KiviCore's area-optimized sequential architecture on `KiviPQC-KEM` and `KiviPQC-DSA`.
  >
  > When optimizing masked PQC/Keccak blocks for minimal area, missing a single Stage-0 or Stage-1 flip-flop barrier lets glitches recombine shares silently — we just published a live teardown showing exact wire-level detection on OpenTitan `GF(2^4)` DOM, Ascon-128a, and Keccak-f[1600]: `https://blobicue.github.io/thermo_sim/#tab=benchmark?utm_source=outbound&utm_campaign=kivicore`
  >
  > Happy to run a free 15-minute diagnostic on a synthesized netlist or `.vcd`/`.trs` trace if useful: `https://cal.com/blobicue`

### 6. Crypto Quantique (Q-Silicon / PQC Root-of-Trust Hardware)
- **Why they fit**: Integrating PQC (ML-KEM, ML-DSA, SLH-DSA) + PUF/side-channel defenses into secure IoT silicon where independent pre-tapeout SCA/FI sign-off saves costly respins.
- **Personalized Note**:
  > Hi [Name] — followed Crypto Quantique's work bringing side-channel-hardened PQC into secure IoT silicon.
  >
  > We built `thermo_sim v3.6.0` (MIT, zero external deps) to verify post-synthesis gate netlists for glitch-extended probing (`d=1`/`d=2` exact TVD), combined DOM+TMR gate-level fault injection (`0% SDC / 100% FDR`), and `.npy`/`.trs` 1st+2nd-order TVLA: `https://blobicue.github.io/thermo_sim/services.html?utm_source=outbound&utm_campaign=cryptoquantique`
  >
  > Open to a quick 15-minute diagnostic walkthrough next week? `https://cal.com/blobicue`

### 7. Shift Crypto / BitBox (Open-Source Hardware Wallet — Switzerland)
- **Why they fit**: Deep open-source hardware-wallet engineering culture evaluating dual-chip / transparent secure elements and side-channel resilience.
- **Personalized Note**:
  > Hi [Name] — respect how rigorously the BitBox team approaches open-source hardware security and transparent physical threat modeling.
  >
  > We just released `thermo_sim v3.6.0` with a 100% client-side WebAssembly lab (`#tab=probe_lab`) for analyzing ChipWhisperer `.npy` / Riscure `.trs` power traces (TVLA + SNR/NICV + CPA) alongside an 8-core open-source masked-RTL leakage leaderboard (`#tab=benchmark`): `https://blobicue.github.io/thermo_sim/#tab=probe_lab?utm_source=outbound&utm_campaign=bitbox`
  >
  > If your hardware security team ever wants a second set of eyes on SCA/FI verification or custom trace automation, happy to grab 15 minutes: `https://cal.com/blobicue`

### 8. Fraunhofer IIS — RISC-V Secure Element (22FDX Ibex RoT Group)
- **Why they fit**: Building sovereign 22FDX RISC-V Ibex Secure Element hard macros with active SCA/FI countermeasures and PQC readiness — ideal research/industrial pilot partner.
- **Personalized Note**:
  > Hi [Name] — saw Fraunhofer IIS's impressive 22FDX RISC-V Ibex Secure Element work with side-channel, fault-injection, and PQC countermeasures.
  >
  > We open-sourced `thermo_sim v3.6.0`, combining static glitch-extended probing (`thermo probe-verify`) on Yosys/Liberty netlists, 5nm delay-annotated VCD TVLA, gate-level FI campaigns, 29 exhaustive Yosys SAT proofs, and Lean 4 formal proofs (including upstream OpenTitan `aes_dom_indep_mul_gf2p4` & Ascon-128a): `https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=outbound&utm_campaign=fraunhofer`
  >
  > Would be glad to run a quick 15-minute demo or benchmark one of your open Ibex/crypto sub-blocks: `https://cal.com/blobicue`

### 9. Caliptra / CHIPS Alliance Open RoT Security Working Group
- **Why they fit**: Integrating ML-DSA / ML-KEM / SHA-3 into Caliptra 2.x data-center Root-of-Trust RTL with open GitHub Actions CI where `uses: Blobicue/thermo_sim@v3.6.0` fits natively.
- **Personalized Note**:
  > Hi [Name] — been tracking Caliptra 2.x's open-source RoT integration of ML-DSA and PQC primitives across CHIPS Alliance repos.
  >
  > We just published a drop-in GitHub Action (`uses: Blobicue/thermo_sim@v3.6.0`) + live OpenTitan `GF(2^4)` / Ascon / Keccak leakage benchmark (`https://blobicue.github.io/thermo_sim/silicon_benchmark.html?utm_source=outbound&utm_campaign=caliptra`) that gates synthesized RTL on static glitch-extended probing (`TVD = 0.000`), post-synth VCD TVLA, and SARIF v2.1.0 Code Scanning.
  >
  > Happy to walk through a 15-minute live run against a Caliptra masked crypto block whenever you have a slot: `https://cal.com/blobicue`

### 10. TinyTapeout Hardware-Security & Crypto Shuttle Builders (Sky130 / IHP130)
- **Why they fit**: Active community of ASIC builders taping out AES S-boxes, lightweight ciphers, and crypto blocks onto Sky130/IHP130 shuttles (`tt_um_*`), directly matching our `tt_um_thermo_sec_ai.v` shuttle module and `#tab=shuttle` tab.
- **Personalized Note**:
  > Hi [Name] — saw your TinyTapeout cryptography ASIC project on Sky130/IHP130!
  >
  > We built `thermo_sim v3.6.0` (which includes our own 4-mode `tt_um_thermo_sec_ai` DOM+AI shuttle ASIC + `#tab=shuttle`) so TinyTapeout crypto builders can run zero-install static glitch-probing + 1st/2nd-order VCD TVLA in CI before shuttle freeze: `https://blobicue.github.io/thermo_sim/#tab=benchmark?utm_source=outbound&utm_campaign=tinytapeout`
  >
  > If you're submitting a masked AES, Ascon, or PQC tile to the next shuttle, I'm offering free 15-minute pre-freeze glitch-probing checks here: `https://cal.com/blobicue`

---

## 5. Funnel Metrics to Track Weekly

| Stage | Target Metric | How to Measure |
| :--- | :--- | :--- |
| Traffic | Landing, Benchmark & Playground visits by `utm_source` | Analytics / GitHub Traffic |
| Activation | GitHub Marketplace installs + `#tab=benchmark` / `#tab=probe_lab` runs | GitHub Insights |
| Lead Capture | Scoping Briefs submitted + 15-min Diagnostic Calls booked | `https://cal.com/blobicue` |
| Post-NDA Conversion | Client Passkey signups on `https://owencruise.tail70b495.ts.net/account.html` | `ThermoVaultServer` desktop toast + MCP `vault_list_accounts` |
| Revenue | Fixed-Fee 5-Day Pre-Tapeout Pilots closed → IP License / Retainer upsells | CRM / pipeline tracker |
