# `thermo_sim` Hardware Security Verification IP & Pre-Tapeout Audit — Launch & Acquisition Kit

This kit operationalizes the customer acquisition funnel backed by **`https://blobicue.github.io/thermo_sim/services.html`**, the live Open-Source Silicon Leakage Leaderboard (`https://blobicue.github.io/thermo_sim/silicon_benchmark.html` & `#tab=benchmark`), the zero-upload WASM verifier (`#tab=probe_lab`), the post-NDA Hybrid-PQ Client Vault (**[`Blobicue/thermo_vault`](https://github.com/Blobicue/thermo_vault)** `v0.2.0`), and the reusable GitHub Action (`uses: Blobicue/thermo_sim@v3.5.0`).

---

## 1. Funnel Configuration Status (Live)

`FUNNEL_CONFIG` in `web/js/services.js` is wired live:
1. **`contactEmail`**: `owencruise1@gmail.com` (live on GitHub Pages)
2. **`bookingUrl`**: `https://cal.com/blobicue` (live on GitHub Pages — wires every booking CTA)
3. **`vaultUrl`**: `https://github.com/Blobicue/thermo_vault` (1-line swap to your live Fly.io HTTPS URL `https://thermo-vault.fly.dev` once deployed via `thermo_vault/docs/DEPLOY.md`)
4. **`formEndpoint`** *(optional)*: Paste a Formspree/Web3Forms URL if you prefer direct webhook capture over `mailto:` + clipboard copy.

---

## 2. GitHub Marketplace Publishing Checklist (`action.yml`)

Your root `action.yml` already has Marketplace-ready `name`, `description`, `author`, and `branding` (`icon: shield`, `color: blue`). To list it publicly:
1. Open [Releases → `v3.5.0`](https://github.com/Blobicue/thermo_sim/releases/tag/v3.5.0) → click **Edit release**.
2. Check **"Publish this Action to the GitHub Marketplace"**.
3. Select Primary Category: **`Security`**, Secondary Category: **`Code quality`**.
4. Confirm `action.yml` validation is green and click **Update release**.
5. Share `https://github.com/marketplace/actions/thermo_sim-hardware-security-verification-sdk` with `?utm_source=github_marketplace` links back to `/services.html`.

---

## 3. Ready-to-Post Technical Teardowns (Top-of-Funnel Traffic)

### A. Hacker News (`Show HN`)
- **Title**: `Show HN: Open-source silicon leakage benchmark & glitch-probing verifier in Rust/WASM`
- **URL**: `https://blobicue.github.io/thermo_sim/#tab=benchmark`
- **First Comment**:
  > Hi HN — I built `thermo_sim v3.5.0`, a zero-dependency Rust + Lean 4 hardware security verification suite compiled to raw `wasm32-unknown-unknown` (zero `crates.io` deps, zero npm bundler).
  >
  > The live `#tab=benchmark` leaderboard runs **static $d=1$ glitch-extended robust probing** (exact Total Variation Distance over every combinational cone) + **5nm gate-level glitch VCD TVLA** across 6 open-source masked/unmasked cores: OpenTitan-style Canright AES S-Box, NIST SP 800-232 Ascon-128a (with our 3-stage DOM S-Box `ascon_dom_chi.v`, `SAT-28`, and Lean 4 Sec 28 — where our own verifier literally caught a real pre-mix/chi glitch collision in Stage 0 before we added the pre-mix register barrier!), and FIPS 202 Keccak-f[1600].
  >
  > On `#tab=probe_lab` you can also drag-and-drop real ChipWhisperer `.npy`, Riscure `.trs`, or `.csv` captures for 1st+2nd-order TVLA, SNR/NICV, and 256-key CPA—100% locally in browser WASM (zero uploads).
  >
  > And for teams needing confidential post-NDA artifact exchange, we also open-sourced a companion 100% Rust **ML-KEM-768 + ECDH P-256 + 2FA time-gated audit channel** (`https://github.com/Blobicue/thermo_vault`) that embeds `thermo_wasm.wasm` for zero-upload in-browser RTL inspection and auto-shreds after the scheduled window.
  >
  > Happy to answer questions on glitch-extended probing, Yosys synthesis traps, Ascon pre-mix register barriers, or raw Rust→WASM!

### B. Reddit (`r/FPGA`, `r/ASIC`, `r/chipdesign`, `r/cryptography`)
- **Title**: `Why 2-share masked Verilog passes 1st-order TVLA yet leaks under Yosys glitches — built a zero-upload WASM probing + .npy/.trs TVLA verifier`
- **Body**:
  > One of the easiest ways to burn an MPW spin or fail a FIPS 140-3 lab test is letting synthesis re-combine Boolean shares across unequal-delay combinational gates before a register boundary.
  >
  > We just shipped `thermo_sim v3.4.0` (MIT, zero external Rust/JS deps) with:
  > - **Static Glitch-Extended Probing Verifier (`thermo probe-verify`)**: parses Yosys Liberty gate netlists, stops glitches strictly at `DFFR_X1` flip-flops, computes exact $d=1$ & $d=2$ Total Variation Distance per cone, and outputs pinpointed leaking wires in SARIF v2.1.0 (`naive_5nm_synth.v` TVD `1.0` FAIL vs `dom_5nm_synth.v` TVD `0.0` PASS).
  > - **Real Oscilloscope Trace Analyzer (`thermo trace-audit`)**: native `.npy`, `.trs`, and `.csv` parsers running 1st/2nd-order TVLA, SNR/NICV, and 256-key CPA.
  > - **Multi-Cycle 2-Share DOM-Keccak-f[1600] Core**: bit-exact NIST FIPS 202 `SHA3-256` in 48 cycles + exhaustive `SAT-27` proof + post-synth glitch VCD TVLA (`max |t| = 1.19`).
  >
  > You can try it with zero install (100% client-side WASM): `https://blobicue.github.io/thermo_sim/#tab=probe_lab?utm_source=reddit&utm_medium=post&utm_campaign=v34_launch`
  >
  > Full repo & reusable GitHub Action: `https://github.com/Blobicue/thermo_sim`

### C. LinkedIn / X — 45-Second Screen-Recording Demo Script
1. **0:00–0:10**: Open `https://blobicue.github.io/thermo_sim/#tab=probe_lab&fixture=0&traces=400&preset=0&order=1`. Call out: *"Here is a ChipWhisperer AES-128 `.npy` trace and a Yosys 5nm masked AND netlist—running 100% locally in WebAssembly."*
2. **0:10–0:22**: Point to the red `TVLA FAIL` curve, `CPA key = 0x2B (|r| = 0.89)`, and the red static probing finding (`_00_ exposes {b0[6], b1[6]}, TVD = 1.000`).
3. **0:22–0:35**: Switch the netlist dropdown to `dom_5nm_synth.v` (`DFFR_X1` barriers) and trace fixture to `Riscure 3-Share DOM d=2 (.trs)` → watch both flip green (`PROVEN SECURE · TVD = 0.0000`, `FIPS PASS`).
4. **0:35–0:45**: Click **View Sample Audit Dossier** / link to `https://blobicue.github.io/thermo_sim/services.html?utm_source=linkedin&utm_campaign=v34_demo`.

---

## 4. 4-Email Technical Drip Sequence (Lead Magnet Follow-Up)

- **Email 1 (Immediate — Subject: `Your Sample Pre-Tapeout Hardware Security Dossier + Local CLI Quickstart`)**: Link `sample_audit_dossier.html`, `sample_audit_dossier.sarif`, and the 2-line `thermo probe-verify` / `thermo trace-audit` commands.
- **Email 2 (Day +4 — Subject: `How Yosys / DC silently break masked Verilog (and the 1-register fix)`)**: Short breakdown of `dom_naive_unreg_and.v` (`_00_ = b0 ^ b1`, `TVD = 1.0`) vs `dom_and_gadget.v` (`DFFR_X1` Stage-1 barrier, `TVD = 0.0`).
- **Email 3 (Day +8 — Subject: `Passing 1st-order TVLA while failing 2nd-order bivariate`)**: Walk through the 2-share `d=1` `.trs` capture (`|t1| < 4.5` PASS yet `|t2_biv| > 10` FAIL) vs 3-share `d=2` + DOM+TMR (`0% SDC / 100% FDR`).
- **Email 4 (Day +12 — Subject: `Tape-out or FIPS lab in the next 90 days?`)**: Plain-text 4-sentence invite to book a free 20-minute scoping diagnostic or run a 5-day fixed-fee pilot audit on 1 module under mutual NDA.

---

## 5. 50-Account Outbound Playbook (First 3–5 Paying Pilots)

### Ideal Customer Profile (ICP)
Build a 50-account list across 5 high-pain segments:
1. **Hardware Wallets & HSM Vendors** (15 accounts) — constant SCA/FI pressure, high cost of post-production key extraction.
2. **RISC-V / Secure Element / IoT MCU Startups** (10 accounts) — lean verification teams shipping MPWs with FIPS/PSA targets.
3. **Post-Quantum Cryptography (PQC) Silicon Teams** (10 accounts) — adopting NIST FIPS 202/203/204 (ML-KEM, ML-DSA, Keccak) under tight schedules.
4. **Defense / Aerospace SBIR & Assured Microelectronics Contractors** (10 accounts) — formal verification & SARIF audit trail budgets.
5. **AI Chiplet / TinyTapeout / Open-Silicon Commercial Spins** (5 accounts) — need fast turnaround sign-off & shuttle packaging.

### 4-Sentence Cold Technical Outreach Template
> Hi [First Name] — saw [Company]'s recent work on [specific RISC-V/HSM/PQC chip or announcement].
>
> We built an open-source, zero-upload WebAssembly verifier (`thermo_sim`) that runs static glitch-extended probing on synthesized gate netlists and 1st/2nd-order TVLA + CPA on `.npy`/`.trs`/`.vcd` traces directly in the browser: `https://blobicue.github.io/thermo_sim/#tab=probe_lab?utm_source=outbound&utm_campaign=icp_pilot`
>
> We also run fixed-scope 5-day pre-tapeout security diagnostics under NDA (static probing + post-synth glitch TVLA + gate-level FI + SARIF/HTML dossier) for teams heading into MPW freeze or FIPS lab testing.
>
> Worth a quick 15-minute look next week, or should I send over a sample HMAC-sealed audit dossier first?

### Funnel Metrics to Track Weekly
| Stage | Target Metric | How to Measure |
| --- | --- | --- |
| Traffic | Landing & Playground visits by `utm_source` | Cloudflare Web Analytics / Plausible |
| Activation | GitHub Action installs + `#tab=probe_lab` sessions + Sample Dossier views | GitHub Traffic + Analytics events |
| Lead Capture | Scoping Briefs submitted + 20-min Diagnostic Calls booked | Formspree / Cal.com |
| Revenue | Fixed-Fee 5-Day Pilots closed → IP License / Retainer upsells | Simple CRM / spreadsheet |
