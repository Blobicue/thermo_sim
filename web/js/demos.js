// v2.4.0 Interactive 5-Card Guided Demo Strip ("30-Second Wow Moments")
import { parseAndApplyHash, syncHashFromUi } from "./permalinks.js";

export const GUIDED_DEMOS = [
  {
    id: "llm_w4a8",
    title: "3.2× W4A8 Chiplet LLM",
    tag: "Mixtral MoE · SAT-20/21",
    hash: "#tab=llm&model=mixtral&prec=w4a8&par=moe&ctx=4096&batch=8&pdk=5nm",
    watch: "W4A8 cuts HBM3E weight traffic 3.5× to deliver 4,083 tok/s decode (3.20× faster & 3.21× greener than FP16) with 8,192 MACs & Top-2 MoE routing verified 0-error."
  },
  {
    id: "noc_deadlock",
    title: "Deadlock a 4×4 UCIe NoC",
    tag: "Transpose · Lean 4 Sec 20",
    hash: "#tab=noc&workload=transpose&pkts=12",
    watch: "Greedy Adaptive deadlocks with 734 stalled flits under Quadrant-Transpose stress, while Lean 4 & SAT-17 proven XY Routing delivers 768/768 flits with 0 deadlocks."
  },
  {
    id: "dom_glitch",
    title: "Glitch-Leak vs. DOM Silicon",
    tag: "3-Way TVLA · SAT-18",
    hash: "#tab=dom&traces=4000",
    watch: "Naive Unregistered Masking leaks badly (|t| ≈ 109) from combinational 5nm glitches; DOM-Registered 2-share silicon drops safely under the ±4.5 FIPS 140-3 threshold."
  },
  {
    id: "aes_cpa",
    title: "Steal a 5nm AES-128 Key",
    tag: "Pearson CPA · WDDL",
    hash: "#tab=sidechannel&traces=800&focus=0",
    watch: "800 5nm CMOS power traces recover all 16/16 AES-128 key bytes via Pearson CPA; switch focus to WDDL Dual-Rail or Boolean Masking to collapse leakage to 0/16."
  },
  {
    id: "th_hls",
    title: "Compile .th → 5nm Silicon",
    tag: "HLS II=1 · SAT-19",
    hash: "#tab=compiler&example=chacha20_quarter_round",
    watch: "High-level ChaCha20 .th lowers into a 4-stage II=1 5nm Verilog pipeline (17.25× faster latency, 3.61 GHz ABC timing) plus an auto-generated 2^128 Yosys SAT miter."
  },
  {
    id: "shuttle_spice",
    title: "Tape-Out Shuttle & SPICE",
    tag: "TinyTapeout · ngspice · SAT-22",
    hash: "#tab=shuttle&pdk=5nm&cycles=600",
    watch: "Inspect our 4-mode TinyTapeout Sky130/IHP shuttle ASIC (DOM+W4A8+MoE+NoC), 36-point MOSFET SPICE delay curves, and real gate-level VCD glitch TVLA."
  },
  {
    id: "sec_audit_sdk",
    title: "2nd-Order TVLA & FI SDK",
    tag: "SARIF · DOM+TMR · SAT-23",
    hash: "#tab=sec_audit&tier=1&order=2&cycles=800",
    watch: "Watch 2-share DOM (d=1) pass 1st-order TVLA (|t1|<4.5) yet trigger a bright red 2nd-order bivariate leak (|t2|>15), then switch to 3-share DOM (d=2) + TMR to pass with 0% SDC & export SARIF/HTML!"
  },
  {
    id: "ternary_zvs",
    title: "1.58b CNTFET ZVS & TVLA",
    tag: "BitNet · SAT-24 · Lean Sec 25",
    hash: "#tab=ternary&sparsity=38&q=50&batch=16&vmid=0&traces=2000",
    watch: "Sparse-Gated Ternary ZVS hits 30.4x energy savings vs INT8 but FAILS TVLA (|t|≈28) from w=0 power gating; AD_BAL-Full passes FIPS 140-3 (|t|<4.5) while still beating INT8 by ~17x!"
  },
  {
    id: "pqc_hash_foundry",
    title: "DOM-Keccak & Hash Foundry",
    tag: "FIPS 202/204 · SAT-25/26",
    hash: "#tab=hash_foundry&algo=3&rounds=8&r0=17",
    watch: "Tune custom ARX+Chi sponge rounds (try dropping Rounds to 1 to break the 50% SAC avalanche heatmap!), verify bit-exact 2-share DOM SHA3-256 + ML-DSA q=8380417 NTT, and download live Verilog RTL."
  },
  {
    id: "probe_trace_lab",
    title: "Probing & Real Trace Lab",
    tag: ".npy/.trs · d=1/2 · SAT-27",
    hash: "#tab=probe_lab&fixture=0&traces=400&preset=0&order=1",
    watch: "Watch Unprotected AES .npy leak TVLA/SNR/CPA (recovering key 0x2B!) AND Static Probing catch Naive 5nm glitch cones (TVD=1.0), then switch to DOM-Registered 5nm + 3-share .trs to drop TVD to 0.0000!"
  },
  {
    id: "silicon_benchmark",
    title: "Open-Source Leakage Leaderboard",
    tag: "OpenTitan · Ascon · SAT-28",
    hash: "#tab=benchmark&traces=600",
    watch: "Compare 6 real open-source masked/unmasked cores (OpenTitan Canright AES, NIST SP 800-232 Ascon-128a, FIPS 202 Keccak) live in browser WASM — catching 3/3 glitch leaks (TVD=1.0) and verifying 3/3 DOM cores clean!"
  }
];

export function initGuidedDemos(onSelectMode) {
  const grid = document.getElementById("demoCardsGrid");
  const wrap = document.getElementById("demoCardsWrap");
  const callout = document.getElementById("demoCallout");
  const toggleBtn = document.getElementById("toggleDemosBtn");
  if (!grid || !wrap || !toggleBtn) return;

  let activeDemoId = null;

  const setActiveCard = (id) => {
    activeDemoId = id;
    grid.querySelectorAll("button[data-demo-id]").forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-demo-id") === id);
    });
    const demo = GUIDED_DEMOS.find((d) => d.id === id);
    if (callout) {
      if (demo) {
        callout.style.display = "block";
        callout.innerHTML = `<strong style="color:var(--emerald)">What to watch:</strong> ${demo.watch}`;
      } else {
        callout.style.display = "none";
      }
    }
  };

  grid.innerHTML = GUIDED_DEMOS.map(
    (d) => `
      <button type="button" class="demo-card" data-demo-id="${d.id}" id="demoBtn_${d.id}">
        <span class="demo-card-title">${d.title}</span>
        <span class="demo-card-tag mono">${d.tag}</span>
      </button>
    `
  ).join("");

  grid.querySelectorAll("button[data-demo-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const id = btn.getAttribute("data-demo-id");
      const demo = GUIDED_DEMOS.find((d) => d.id === id);
      if (!demo) return;
      const mode = parseAndApplyHash(demo.hash);
      setActiveCard(id);
      if (mode && onSelectMode) {
        onSelectMode(mode);
        syncHashFromUi();
      }
    });
  });

  toggleBtn.addEventListener("click", () => {
    const collapsed = wrap.style.display === "none";
    wrap.style.display = collapsed ? "flex" : "none";
    toggleBtn.textContent = collapsed ? "Hide Demos" : "Show 10 Guided Demos";
    if (!collapsed && callout) callout.style.display = "none";
    else if (collapsed && activeDemoId) setActiveCard(activeDemoId);
  });

  return { clearActiveDemo: () => setActiveCard(null) };
}
