// v2.4.0 Bi-Directional URL Hash Permalinks & Share-Link Controller (zero-build ES module)
import { state } from "./state.js";

const MODE_TO_SLUG = {
  soc_tapeout: "soc",
  benchmark: "benchmark",
  probe_lab: "probe_lab",
  sec_audit: "sec_audit",
  hash_foundry: "hash_foundry",
  shuttle: "shuttle",
  ternary_zvs: "ternary",
  llm_inference: "llm",
  noc: "noc",
  dom: "dom",
  cluster: "cluster",
  mesi_soc: "mesi",
  sidechannel: "sidechannel",
  dfa: "dfa",
  pqc: "pqc",
  systolic: "systolic",
  spectre: "spectre",
  compiler: "compiler",
  layout: "layout",
  single: "single"
};

const SLUG_TO_MODE = Object.fromEntries(
  Object.entries(MODE_TO_SLUG).map(([m, s]) => [s, m])
);

const PDK_CODE_TO_SLUG = { "0": "5nm", "1": "7nm", "2": "130nm", "3": "cntfet" };
const PDK_SLUG_TO_CODE = { "5nm": "0", "7nm": "1", "130nm": "2", cntfet: "3" };

const LLM_MODEL_TO_SLUG = { "0": "llama8b", "1": "mixtral", "2": "llama70b", "3": "bitnet2b" };
const LLM_SLUG_TO_MODEL = { llama8b: "0", mixtral: "1", llama70b: "2", bitnet2b: "3" };

const LLM_PREC_TO_SLUG = { "0": "w4a8", "1": "w8a8", "2": "fp16", "3": "bitnet158" };
const LLM_SLUG_TO_PREC = { w4a8: "0", w8a8: "1", fp16: "2", bitnet158: "3" };

const LLM_PAR_TO_SLUG = { "0": "tp", "1": "moe" };
const LLM_SLUG_TO_PAR = { tp: "0", moe: "1" };

const NOC_WL_TO_SLUG = { "0": "allreduce", "1": "halo", "2": "transpose" };
const NOC_SLUG_TO_WL = { allreduce: "0", halo: "1", transpose: "2" };

const SOC_SCEN_TO_SLUG = { "0": "burst", "1": "gemm", "2": "crypto" };
const SOC_SLUG_TO_SCEN = { burst: "0", gemm: "1", crypto: "2" };

export function buildHashFromUi() {
  const m = state.currentMode;
  const p = new URLSearchParams();
  p.set("tab", MODE_TO_SLUG[m] || "soc");

  if (m === "soc_tapeout") {
    p.set("pdk", PDK_CODE_TO_SLUG[document.getElementById("socPdkSelect").value] || "5nm");
    p.set("scenario", SOC_SCEN_TO_SLUG[document.getElementById("socScenarioSelect").value] || "burst");
    p.set("bump", document.getElementById("socBumpPitchSelect").value);
    p.set("shield", document.getElementById("socShieldChk").checked ? "1" : "0");
  } else if (m === "llm_inference") {
    p.set("model", LLM_MODEL_TO_SLUG[document.getElementById("llmModelSelect").value] || "mixtral");
    p.set("prec", LLM_PREC_TO_SLUG[document.getElementById("llmPrecSelect").value] || "w4a8");
    p.set("par", LLM_PAR_TO_SLUG[document.getElementById("llmParSelect").value] || "moe");
    p.set("ctx", document.getElementById("llmCtxSlider").value);
    p.set("batch", document.getElementById("llmBatchSlider").value);
    p.set("pdk", PDK_CODE_TO_SLUG[document.getElementById("llmPdkSelect").value] || "5nm");
  } else if (m === "noc") {
    p.set("workload", NOC_WL_TO_SLUG[document.getElementById("nocWorkloadSelect").value] || "allreduce");
    p.set("pkts", document.getElementById("nocPacketsSlider").value);
  } else if (m === "dom") {
    p.set("traces", document.getElementById("domTracesSlider").value);
  } else if (m === "sidechannel") {
    p.set("traces", document.getElementById("scaTracesSlider").value);
    p.set("focus", document.getElementById("scaFocusSelect").value);
  } else if (m === "compiler") {
    p.set("example", document.getElementById("thExampleSelect").value);
  } else if (m === "layout") {
    p.set("design", document.getElementById("layoutDesignSelect").value);
  } else if (m === "dfa") {
    p.set("glitch", document.getElementById("dfaGlitchSlider").value);
  } else if (m === "pqc") {
    p.set("samples", document.getElementById("pqcSamplesSlider").value);
  } else if (m === "shuttle") {
    p.set("pdk", document.getElementById("shuttlePdkSelect").value);
    p.set("cycles", document.getElementById("shuttleCyclesSlider").value);
  } else if (m === "sec_audit") {
    p.set("tier", document.getElementById("secAuditTierSelect").value);
    p.set("order", document.getElementById("secAuditOrderSelect").value);
    p.set("cycles", document.getElementById("secAuditCyclesSlider").value);
  } else if (m === "hash_foundry") {
    p.set("algo", document.getElementById("hashAlgoSelect").value);
    p.set("rounds", document.getElementById("hashRoundsSlider").value);
    p.set("r0", document.getElementById("hashRot0Slider").value);
  } else if (m === "ternary_zvs") {
    p.set("sparsity", document.getElementById("ternarySparsitySlider").value);
    p.set("q", document.getElementById("ternaryQSlider").value);
    p.set("batch", document.getElementById("ternaryBatchSlider").value);
    p.set("vmid", document.getElementById("ternaryVmidSlider").value);
    p.set("traces", document.getElementById("ternaryTracesSlider").value);
  } else if (m === "probe_lab") {
    p.set("fixture", document.getElementById("probeLabFixtureSelect").value);
    p.set("traces", document.getElementById("probeLabTracesSlider").value);
    p.set("preset", document.getElementById("probeLabPresetSelect").value);
    p.set("order", document.getElementById("probeLabOrderSelect").value);
  } else if (m === "benchmark") {
    p.set("traces", document.getElementById("benchmarkTracesSlider").value);
  }
  return "#" + p.toString();
}

export function syncHashFromUi() {
  try {
    const nextHash = buildHashFromUi();
    if (window.location.hash !== nextHash) {
      history.replaceState(null, "", nextHash);
    }
  } catch (_) {
    // Ignore history restrictions on file:// origins
  }
}

export function parseAndApplyHash(hashStr) {
  const raw = (hashStr || "").replace(/^#/, "").trim();
  if (!raw) return null;
  const p = new URLSearchParams(raw);
  const tab = (p.get("tab") || "").toLowerCase();
  const mode = SLUG_TO_MODE[tab];
  if (!mode) return null;

  if (mode === "soc_tapeout") {
    if (p.has("pdk") && PDK_SLUG_TO_CODE[p.get("pdk")]) {
      document.getElementById("socPdkSelect").value = PDK_SLUG_TO_CODE[p.get("pdk")];
    }
    if (p.has("scenario") && SOC_SLUG_TO_SCEN[p.get("scenario")]) {
      document.getElementById("socScenarioSelect").value = SOC_SLUG_TO_SCEN[p.get("scenario")];
    }
    if (p.has("bump") && ["20", "30", "40"].includes(p.get("bump"))) {
      document.getElementById("socBumpPitchSelect").value = p.get("bump");
    }
    if (p.has("shield")) {
      document.getElementById("socShieldChk").checked = p.get("shield") !== "0";
    }
  } else if (mode === "llm_inference") {
    if (p.has("model") && LLM_SLUG_TO_MODEL[p.get("model")]) {
      document.getElementById("llmModelSelect").value = LLM_SLUG_TO_MODEL[p.get("model")];
    }
    if (p.has("prec") && LLM_SLUG_TO_PREC[p.get("prec")]) {
      document.getElementById("llmPrecSelect").value = LLM_SLUG_TO_PREC[p.get("prec")];
    }
    if (p.has("par") && LLM_SLUG_TO_PAR[p.get("par")]) {
      document.getElementById("llmParSelect").value = LLM_SLUG_TO_PAR[p.get("par")];
    }
    if (p.has("pdk") && PDK_SLUG_TO_CODE[p.get("pdk")]) {
      document.getElementById("llmPdkSelect").value = PDK_SLUG_TO_CODE[p.get("pdk")];
    }
    if (p.has("ctx")) {
      const v = Math.max(512, Math.min(32768, Number(p.get("ctx")) || 4096));
      document.getElementById("llmCtxSlider").value = String(v);
      document.getElementById("llmCtxVal").textContent = `${v} tok`;
    }
    if (p.has("batch")) {
      const b = Math.max(1, Math.min(64, Number(p.get("batch")) || 8));
      document.getElementById("llmBatchSlider").value = String(b);
      document.getElementById("llmBatchVal").textContent = `B=${b}`;
    }
  } else if (mode === "noc") {
    if (p.has("workload") && NOC_SLUG_TO_WL[p.get("workload")]) {
      document.getElementById("nocWorkloadSelect").value = NOC_SLUG_TO_WL[p.get("workload")];
    }
    if (p.has("pkts")) {
      const k = Math.max(4, Math.min(24, Number(p.get("pkts")) || 10));
      document.getElementById("nocPacketsSlider").value = String(k);
      document.getElementById("nocPacketsVal").textContent = `${k} pkts/tile`;
    }
  } else if (mode === "dom") {
    if (p.has("traces")) {
      const n = Math.max(1000, Math.min(8000, Number(p.get("traces")) || 4000));
      document.getElementById("domTracesSlider").value = String(n);
      document.getElementById("domTracesVal").textContent = `${n} traces`;
    }
  } else if (mode === "sidechannel") {
    if (p.has("traces")) {
      const n = Math.max(64, Math.min(1600, Number(p.get("traces")) || 800));
      document.getElementById("scaTracesSlider").value = String(n);
      document.getElementById("scaTracesVal").textContent = String(n);
    }
    if (p.has("focus") && ["0", "1", "2"].includes(p.get("focus"))) {
      document.getElementById("scaFocusSelect").value = p.get("focus");
    }
  } else if (mode === "compiler") {
    const ex = p.get("example");
    if (ex && window.THERMO_LANG_EXAMPLES && window.THERMO_LANG_EXAMPLES[ex]) {
      document.getElementById("thExampleSelect").value = ex;
      document.getElementById("thEditor").value = window.THERMO_LANG_EXAMPLES[ex];
    }
  } else if (mode === "layout") {
    const d = p.get("design");
    if (d && ["thermo_core", "mesi_soc", "wddl_aes"].includes(d)) {
      document.getElementById("layoutDesignSelect").value = d;
    }
  } else if (mode === "dfa" && p.has("glitch")) {
    const g = Math.max(0, Math.min(300, Number(p.get("glitch")) || 155));
    document.getElementById("dfaGlitchSlider").value = String(g);
    document.getElementById("dfaGlitchVal").textContent = `${g} mV`;
  } else if (mode === "pqc" && p.has("samples")) {
    const s = Math.max(64, Math.min(512, Number(p.get("samples")) || 256));
    document.getElementById("pqcSamplesSlider").value = String(s);
    document.getElementById("pqcSamplesVal").textContent = `${s} queries`;
  } else if (mode === "shuttle") {
    if (p.has("pdk") && ["5nm", "7nm", "130nm"].includes(p.get("pdk"))) {
      document.getElementById("shuttlePdkSelect").value = p.get("pdk");
    }
    if (p.has("cycles")) {
      const c = Math.max(200, Math.min(1200, Number(p.get("cycles")) || 600));
      document.getElementById("shuttleCyclesSlider").value = String(c);
      document.getElementById("shuttleCyclesVal").textContent = `${c} cyc`;
    }
  } else if (mode === "sec_audit") {
    if (p.has("tier") && ["0", "1", "2"].includes(p.get("tier"))) {
      document.getElementById("secAuditTierSelect").value = p.get("tier");
    }
    if (p.has("order") && ["1", "2"].includes(p.get("order"))) {
      document.getElementById("secAuditOrderSelect").value = p.get("order");
    }
    if (p.has("cycles")) {
      const c = Math.max(200, Math.min(1600, Number(p.get("cycles")) || 800));
      document.getElementById("secAuditCyclesSlider").value = String(c);
      document.getElementById("secAuditCyclesVal").textContent = `${c} cyc`;
    }
  } else if (mode === "hash_foundry") {
    if (p.has("algo") && ["0", "1", "2", "3"].includes(p.get("algo"))) {
      document.getElementById("hashAlgoSelect").value = p.get("algo");
    }
    if (p.has("rounds")) {
      const r = Math.max(1, Math.min(24, Number(p.get("rounds")) || 24));
      document.getElementById("hashRoundsSlider").value = String(r);
      document.getElementById("hashRoundsVal").textContent = `${r} rounds`;
    }
    if (p.has("r0")) {
      const r0 = Math.max(1, Math.min(62, Number(p.get("r0")) || 13));
      document.getElementById("hashRot0Slider").value = String(r0);
      document.getElementById("hashRot0Val").textContent = `rot=${r0}`;
    }
  } else if (mode === "ternary_zvs") {
    if (p.has("sparsity")) {
      const sp = Math.max(0, Math.min(70, Number(p.get("sparsity")) || 38));
      document.getElementById("ternarySparsitySlider").value = String(sp);
      document.getElementById("ternarySparsityVal").textContent = `${sp}%`;
    }
    if (p.has("q")) {
      const q = Math.max(5, Math.min(100, Number(p.get("q")) || 50));
      document.getElementById("ternaryQSlider").value = String(q);
      document.getElementById("ternaryQVal").textContent = `Q=${q}`;
    }
    if (p.has("batch")) {
      const b = Math.max(1, Math.min(16, Number(p.get("batch")) || 16));
      document.getElementById("ternaryBatchSlider").value = String(b);
      document.getElementById("ternaryBatchVal").textContent = `B=${b}`;
    }
    if (p.has("vmid")) {
      const v = Math.max(0, Math.min(150, Number(p.get("vmid")) || 0));
      document.getElementById("ternaryVmidSlider").value = String(v);
      document.getElementById("ternaryVmidVal").textContent = `${v} mV`;
    }
    if (p.has("traces")) {
      const tr = Math.max(500, Math.min(5000, Number(p.get("traces")) || 2000));
      document.getElementById("ternaryTracesSlider").value = String(tr);
      document.getElementById("ternaryTracesVal").textContent = `${tr} cyc`;
    }
  } else if (mode === "probe_lab") {
    if (p.has("fixture") && ["0", "1", "2"].includes(p.get("fixture"))) {
      document.getElementById("probeLabFixtureSelect").value = p.get("fixture");
    }
    if (p.has("traces")) {
      const n = Math.max(200, Math.min(1200, Number(p.get("traces")) || 400));
      document.getElementById("probeLabTracesSlider").value = String(n);
      document.getElementById("probeLabTracesVal").textContent = `${n} traces`;
    }
    if (p.has("preset") && ["0", "1", "2", "3"].includes(p.get("preset"))) {
      document.getElementById("probeLabPresetSelect").value = p.get("preset");
    }
    if (p.has("order") && ["1", "2"].includes(p.get("order"))) {
      document.getElementById("probeLabOrderSelect").value = p.get("order");
    }
  } else if (mode === "benchmark") {
    if (p.has("traces")) {
      const n = Math.max(200, Math.min(2000, Number(p.get("traces")) || 600));
      document.getElementById("benchmarkTracesSlider").value = String(n);
      document.getElementById("benchmarkTracesVal").textContent = `${n} traces`;
    }
  }

  return mode;
}

export function wireShareButton() {
  const btn = document.getElementById("shareLinkBtn");
  if (!btn) return;
  let resetTimer = null;
  btn.addEventListener("click", async () => {
    syncHashFromUi();
    const url = window.location.href;
    let copied = false;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      try {
        await navigator.clipboard.writeText(url);
        copied = true;
      } catch (_) {
        copied = false;
      }
    }
    if (!copied) {
      const ta = document.createElement("textarea");
      ta.value = url;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      try {
        document.execCommand("copy");
      } catch (_) {}
      document.body.removeChild(ta);
    }
    btn.textContent = "Copied Link!";
    btn.classList.add("btn-primary");
    if (resetTimer) clearTimeout(resetTimer);
    resetTimer = setTimeout(() => {
      btn.textContent = "Share Link";
      btn.classList.remove("btn-primary");
    }, 1800);
  });
}
