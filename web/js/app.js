// Main ES-Module Application Controller for thermo_sim v2.2.0 (13 Live Interactive WASM Labs)
import {
  state,
  TASK_DELIMITER,
  EXAMPLE_LABELS,
  CLUSTER_PRESETS,
  showError,
  downloadText,
  downloadWasmBinary
} from "./state.js";
import {
  loadWasm,
  runWasmSingle,
  runWasmCluster,
  runWasmMesiSoc,
  runWasmSideChannel,
  runWasmCompileTh,
  runWasmHlsCompile,
  runWasmPhysicalLayout,
  runWasmSpectreV1,
  runWasmFaultDfa,
  runWasmMlKemPqc,
  runWasmSystolicAi,
  runWasmSocTapeout,
  runWasmNocMesh,
  runWasmDomMasking,
  runWasmLlmInference,
  runWasmShuttleSpice,
  runWasmCustomVcdTvla,
  runWasmSecAuditSdk,
  runWasmHashFoundry,
  runWasmTernaryZvs,
  runWasmProbeTraceLab,
  runWasmCustomProbeVerify,
  runWasmCustomProbeVerifyV2,
  runWasmProbeFix,
  runWasmProbeFixV2,
  runWasmSynthesisAuditPreset,
  runWasmSynthesisAudit,
  runWasmCustomTraceUpload,
  runWasmSiliconBenchmark
} from "./wasm_bridge.js";
import {
  renderSocTapeoutResults,
  renderSocDieCanvas,
  renderSocMacroInspector
} from "./render_soc.js";
import {
  renderResults,
  renderHeatmapFrame,
  renderMesiResults,
  renderSideChannelResults,
  renderCompileResults,
  renderLayoutResults,
  renderLayoutDieCanvas,
  renderSpectreResults,
  renderDfaResults,
  renderPqcResults,
  renderSystolicResults,
  renderSystolicWavefrontFrame,
  stopSystolicPlayback
} from "./render_labs.js";
import {
  renderNocResults,
  renderNocFrame,
  stopNocPlayback,
  renderDomResults,
  renderHlsPanel
} from "./render_new_labs.js";
import {
  renderLlmResults,
  renderLlmFrame,
  stopLlmPlayback
} from "./render_llm.js";
import {
  renderShuttleResults,
  renderCustomVcdTvlaOutcome,
  downloadShuttleSpiceDeck
} from "./render_shuttle.js";
import {
  renderSecAuditResults,
  downloadSecAuditSarif,
  downloadSecAuditHtml,
  GITHUB_ACTION_YAML_SNIPPET
} from "./render_sec_audit.js";
import {
  renderHashFoundryResults,
  downloadHashFoundryRtl
} from "./render_hash_foundry.js";
import {
  renderTernaryResults,
  downloadTernarySpiceDeck
} from "./render_ternary.js";
import {
  renderProbeLabResults,
  renderProbePanelOnly,
  renderProbeFixResult,
  renderTraceSectionOnly,
  downloadProbeTraceSarif,
  downloadProbeTraceHtml,
  downloadProbeNetlistSarif,
  downloadFixedVerilog,
  downloadFixMiter,
  downloadFixPatch,
  renderSynthesisAuditResult,
  downloadSynthPatch,
  downloadSynthTcl,
  downloadSynthKeptRtl
} from "./render_probe_lab.js";
import {
  renderBenchmarkResults,
  downloadBenchmarkMarkdown
} from "./render_benchmark.js";
import {
  parseAndApplyHash,
  syncHashFromUi,
  wireShareButton
} from "./permalinks.js";
import { initGuidedDemos } from "./demos.js";

function renderSlotList() {
  const container = document.getElementById("clusterSlotList");
  document.getElementById("slotCountLabel").textContent = String(state.clusterSlots.length);
  document.getElementById("addSlotBtn").disabled = state.clusterSlots.length >= 8;

  container.innerHTML = state.clusterSlots.map((progKey, idx) => {
    const opts = Object.entries(EXAMPLE_LABELS)
      .map(([k, lbl]) => `<option value="${k}" ${k === progKey ? "selected" : ""}>${lbl}</option>`)
      .join("");
    return `
      <div class="slot-item">
        <span class="slot-badge mono">CORE ${idx}</span>
        <select data-slot-idx="${idx}">${opts}</select>
        <button class="btn" type="button" data-del-idx="${idx}" style="padding:0.2rem 0.45rem;font-size:0.72rem;" ${state.clusterSlots.length <= 1 ? "disabled" : ""}>&times;</button>
      </div>
    `;
  }).join("");

  container.querySelectorAll("select[data-slot-idx]").forEach((sel) => {
    sel.addEventListener("change", (e) => {
      state.clusterSlots[Number(e.target.getAttribute("data-slot-idx"))] = e.target.value;
    });
  });
  container.querySelectorAll("button[data-del-idx]").forEach((btn) => {
    btn.addEventListener("click", (e) => {
      const i = Number(e.target.getAttribute("data-del-idx"));
      if (state.clusterSlots.length > 1) {
        state.clusterSlots.splice(i, 1);
        renderSlotList();
      }
    });
  });
}

function stopPlayback() {
  if (state.playTimer) {
    clearInterval(state.playTimer);
    state.playTimer = null;
    document.getElementById("playBtn").innerHTML = "&#9654; Play";
  }
  stopSystolicPlayback();
  stopNocPlayback();
  stopLlmPlayback();
}

const MODE_MAP = [
  ["soc_tapeout", "modeSocBtn", "socControls", "socView"],
  ["benchmark", "modeBenchmarkBtn", "benchmarkControls", "benchmarkView"],
  ["probe_lab", "modeProbeLabBtn", "probeLabControls", "probeLabView"],
  ["sec_audit", "modeSecAuditBtn", "secAuditControls", "secAuditView"],
  ["hash_foundry", "modeHashFoundryBtn", "hashFoundryControls", "hashFoundryView"],
  ["shuttle", "modeShuttleBtn", "shuttleControls", "shuttleView"],
  ["ternary_zvs", "modeTernaryBtn", "ternaryControls", "ternaryView"],
  ["llm_inference", "modeLlmBtn", "llmControls", "llmView"],
  ["noc", "modeNocBtn", "nocControls", "nocView"],
  ["dom", "modeDomBtn", "domControls", "domView"],
  ["cluster", "modeClusterBtn", "clusterControls", "thermalView"],
  ["mesi_soc", "modeMesiBtn", "mesiControls", "mesiView"],
  ["sidechannel", "modeScaBtn", "scaControls", "scaView"],
  ["dfa", "modeDfaBtn", "dfaControls", "dfaView"],
  ["pqc", "modePqcBtn", "pqcControls", "pqcView"],
  ["systolic", "modeSystolicBtn", "systolicControls", "systolicView"],
  ["spectre", "modeSpectreBtn", "spectreControls", "spectreView"],
  ["compiler", "modeCompileBtn", "compileControls", "compileView"],
  ["layout", "modeLayoutBtn", "layoutControls", "layoutView"],
  ["single", "modeSingleBtn", "singleControls", "thermalView"]
];

export function setMode(mode) {
  state.currentMode = mode;
  for (const [m, btnId, ctrlId] of MODE_MAP) {
    const b = document.getElementById(btnId);
    const c = document.getElementById(ctrlId);
    if (b) b.classList.toggle("active", mode === m);
    if (c) c.style.display = mode === m ? "flex" : "none";
  }
  if (mode === "single") {
    document.getElementById("stressSlider").value = "0";
    document.getElementById("stressVal").textContent = "0 W";
  } else if (mode === "cluster") {
    const preset = CLUSTER_PRESETS[document.getElementById("clusterPresetSelect").value];
    document.getElementById("stressSlider").value = String(preset.stress);
    document.getElementById("stressVal").textContent = `${preset.stress} W`;
  }
  runSimulation();
}

export function runSimulation() {
  if (!state.wasm) return;
  stopPlayback();
  showError(null);

  const ambientK = Number(document.getElementById("ambientSlider").value);
  const stressW = Number(document.getElementById("stressSlider").value);
  const t0 = performance.now();

  try {
    let res;
    const m = state.currentMode;
    if (m === "single") {
      res = runWasmSingle(document.getElementById("codeEditor").value, ambientK, stressW);
    } else if (m === "mesi_soc") {
      const p0 = document.getElementById("mesiCore0Editor").value;
      const p1 = document.getElementById("mesiCore1Editor").value;
      res = runWasmMesiSoc(p0 + TASK_DELIMITER + p1);
    } else if (m === "sidechannel") {
      res = runWasmSideChannel(
        document.getElementById("scaKeyInput").value,
        Number(document.getElementById("scaTracesSlider").value),
        Number(document.getElementById("scaNoiseSlider").value),
        Number(document.getElementById("scaByteSelect").value),
        Number(document.getElementById("scaFocusSelect").value)
      );
    } else if (m === "compiler") {
      const src = document.getElementById("thEditor").value;
      res = runWasmCompileTh(src, document.getElementById("enableThermoSchedChk").checked);
    } else if (m === "layout") {
      res = runWasmPhysicalLayout(
        document.getElementById("layoutDesignSelect").value,
        ambientK,
        Number(document.getElementById("layoutWeightSlider").value),
        document.getElementById("layoutViewSelect").value === "1"
      );
    } else if (m === "spectre") {
      res = runWasmSpectreV1(
        document.getElementById("spectreSecretInput").value || "THERMO_SECRET_5NM!",
        Number(document.getElementById("spectreTrainSlider").value),
        Number(document.getElementById("spectreByteInput").value),
        Number(document.getElementById("spectreFocusModeSelect").value)
      );
    } else if (m === "dfa") {
      res = runWasmFaultDfa(
        document.getElementById("dfaKeyInput").value,
        Number(document.getElementById("dfaGlitchSlider").value),
        Number(document.getElementById("dfaFocusSelect").value)
      );
    } else if (m === "pqc") {
      res = runWasmMlKemPqc(
        document.getElementById("pqcMsgInput").value || "THERMO_FIPS203_MLKEM512!",
        Number(document.getElementById("pqcSamplesSlider").value)
      );
    } else if (m === "systolic") {
      res = runWasmSystolicAi(
        Number(document.getElementById("systolicWorkloadSelect").value),
        Number(document.getElementById("systolicArraySelect").value),
        Number(document.getElementById("systolicMatrixSelect").value),
        256
      );
    } else if (m === "soc_tapeout") {
      res = runWasmSocTapeout(
        Number(document.getElementById("socPdkSelect").value),
        Number(document.getElementById("socScenarioSelect").value),
        Number(document.getElementById("socBumpPitchSelect").value),
        document.getElementById("socShieldChk").checked
      );
    } else if (m === "noc") {
      res = runWasmNocMesh(
        Number(document.getElementById("nocWorkloadSelect").value),
        Number(document.getElementById("nocPacketsSlider").value)
      );
    } else if (m === "dom") {
      res = runWasmDomMasking(Number(document.getElementById("domTracesSlider").value));
    } else if (m === "llm_inference") {
      res = runWasmLlmInference(
        Number(document.getElementById("llmModelSelect").value),
        Number(document.getElementById("llmPrecSelect").value),
        Number(document.getElementById("llmParSelect").value),
        Number(document.getElementById("llmCtxSlider").value),
        Number(document.getElementById("llmBatchSlider").value),
        Number(document.getElementById("llmPdkSelect").value)
      );
    } else if (m === "shuttle") {
      res = runWasmShuttleSpice(Number(document.getElementById("shuttleCyclesSlider").value));
    } else if (m === "sec_audit") {
      res = runWasmSecAuditSdk(
        Number(document.getElementById("secAuditTierSelect").value),
        Number(document.getElementById("secAuditOrderSelect").value),
        Number(document.getElementById("secAuditCyclesSlider").value),
        256
      );
    } else if (m === "hash_foundry") {
      const r0 = Number(document.getElementById("hashRot0Slider").value);
      res = runWasmHashFoundry(
        document.getElementById("hashMsgInput").value || "abc",
        Number(document.getElementById("hashAlgoSelect").value),
        Number(document.getElementById("hashRoundsSlider").value),
        r0,
        (r0 + 16) % 62 + 1,
        (r0 + 34) % 62 + 1
      );
    } else if (m === "ternary_zvs") {
      res = runWasmTernaryZvs(
        Number(document.getElementById("ternarySparsitySlider").value),
        Number(document.getElementById("ternaryQSlider").value),
        Number(document.getElementById("ternaryBatchSlider").value),
        Number(document.getElementById("ternaryVmidSlider").value),
        Number(document.getElementById("ternaryTracesSlider").value),
        0
      );
    } else if (m === "probe_lab") {
      res = runWasmProbeTraceLab(
        Number(document.getElementById("probeLabFixtureSelect").value),
        Number(document.getElementById("probeLabTracesSlider").value),
        Number(document.getElementById("probeLabPresetSelect").value),
        Number(document.getElementById("probeLabOrderSelect").value)
      );
    } else if (m === "benchmark") {
      res = runWasmSiliconBenchmark(
        Number(document.getElementById("benchmarkTracesSlider").value)
      );
    } else {
      const payload = state.clusterSlots.map((k) => window.THERMO_EXAMPLES[k]).join(TASK_DELIMITER);
      res = runWasmCluster(
        payload,
        ambientK,
        stressW,
        document.getElementById("enableMigrationChk").checked,
        document.getElementById("abCompareChk").checked
      );
    }

    const dtMs = (performance.now() - t0).toFixed(1);
    if (!res.json.ok) {
      showError(res.json.error || "Unknown simulation error");
      return;
    }

    syncHashFromUi();
    state.lastResult = res.json;
    const r = state.lastResult;
    const labels = {
      soc_tapeout: () => `Signed off ${r.pdk_label} 6-macro SoC (${r.total_std_cells.toLocaleString()} cells, EMIR ${r.peak_ir_drop_mv.toFixed(1)} mV, GDSII ${r.gds_byte_len} B)`,
      shuttle: () => `Verified 4-mode TinyTapeout Shuttle (${r.shuttle.top_module}) + 36-pt MOSFET SPICE + VCD Glitch TVLA (|t|=${r.glitch_naive.max_abs_t.toFixed(1)} -> ${r.glitch_dom.max_abs_t.toFixed(2)})`,
      sec_audit: () => `Security Audit SDK (${r.target}): |t1|=${r.tvla1.max_abs_t.toFixed(2)}, |t2|=${r.tvla2.max_abs_t2_biv.toFixed(2)}, FI SDC=${r.fi_hardened.sdc_pct.toFixed(1)}% (${r.overall_pass ? "PASS" : "FAIL"})`,
      hash_foundry: () => `PQC & Hash Foundry (${r.algo} R=${r.rounds}): SAC ${r.sac_mean_pct.toFixed(1)}%, Keccak Chi TVLA ${r.keccak_tvla.unmasked_t.toFixed(1)}->${r.keccak_tvla.dom_t.toFixed(2)}, ML-DSA ${r.mldsa.matching}/256`,
      ternary_zvs: () => `Evaluated 3-way 1.58b Ternary CNTFET/ZVS TVLA: Sparse ${r.sparse_vs_int8_win_x.toFixed(1)}x (FAIL) vs AD_BAL-Full ${r.adbal_vs_int8_win_x.toFixed(1)}x (|t|=${r.tiers[2].max_abs_t.toFixed(2)} ${r.tiers[2].fips_tvla_pass ? "PASS" : "FAIL"})`,
      probe_lab: () => `Audited ${r.trace.format.toUpperCase()} (${r.trace.num_traces}x${r.trace.num_samples}): |t1|=${r.trace.max_abs_t1.toFixed(2)}, SNR=${r.trace.max_snr.toFixed(2)}, Probing d=${r.probe.order_checked} ${r.probe.probing_secure ? "PASS" : "LEAK (TVD=" + r.probe.max_tvd.toFixed(2) + ")"}`,
      silicon_benchmark: () => `Benchmarked ${r.total_cores} Open-Source Cores (${r.traces_per_core} traces/core): ${r.vulnerable_caught}/3 Glitch Leaks Caught, ${r.hardened_verified}/3 DOM Verified`,
      llm_inference: () => `Simulated ${r.model_label} (${r.precision.toUpperCase()}, ${r.pdk_label}): ${r.benchmarks[r.active_index].decode_tok_s.toFixed(0)} tok/s decode (${r.w4a8_vs_fp16_speedup.toFixed(2)}x W4A8 vs FP16)`,
      noc: () => `Simulated 4x4 2D Mesh NoC + UCIe (${r.xy.delivered}/${r.xy.injected} flits XY deadlock-free, ${r.xy.ucie_hops} UCIe hops)`,
      dom: () => `Ran ${r.num_traces.toLocaleString()}-trace 3-way DOM TVLA (Unmasked |t|=${r.unmasked.max_abs_t.toFixed(1)}, Glitch |t|=${r.naive_glitch.max_abs_t.toFixed(1)}, DOM |t|=${r.dom_registered.max_abs_t.toFixed(2)})`,
      sidechannel: () => `Analyzed ${r.num_traces} 5nm AES-128 power traces across 3 architectures`,
      compiler: () => `Compiled ${r.instruction_count} .thermo instructions (${r.unscheduled_cycles} -> ${r.scheduled_cycles} cycles)`,
      layout: () => `Placed & routed ${r.placed_cell_count} 5nm blocks + M5/M6 CTS + DRC/LVS`,
      spectre: () => `Executed 3-way Spectre-v1 Flush+Reload across ${r.unprotected.secret_len} secret bytes`,
      dfa: () => `Ran 3-way AES-128 Round-9 DFA (${r.glitch.droop_mv} mV Vdd droop)`,
      pqc: () => `Verified FIPS 203 ML-KEM-512 NTT (256/256) + ${r.leaky.samples} KyberSlash TVLA queries`,
      systolic: () => `Simulated ${r.array_dim}x${r.array_dim} 5nm Systolic AI Core (${r.dram_reduction_factor.toFixed(2)}x DRAM cut, 0 error)`
    };
    const unitLabel = labels[r.mode] ? labels[r.mode]() : `Executed ${r.total_cycles.toLocaleString()} physical cycles`;
    document.getElementById("perfMeta").textContent = `${unitLabel} in ${dtMs} ms (in-browser Rust WASM)`;
    document.getElementById("downloadCsvBtn").disabled = !r.csv_trace;
    document.getElementById("downloadJsonBtn").disabled = false;

    const uniqueViews = [...new Set(MODE_MAP.map((x) => x[3]))];
    const showOnlyView = (id) => uniqueViews.forEach((v) => {
      const el = document.getElementById(v);
      if (el) el.style.display = v === id ? "flex" : "none";
    });

    if (r.mode === "soc_tapeout") { showOnlyView("socView"); renderSocTapeoutResults(r, setMode); return; }
    if (r.mode === "silicon_benchmark") { showOnlyView("benchmarkView"); renderBenchmarkResults(r); return; }
    if (r.mode === "probe_lab") {
      showOnlyView("probeLabView");
      renderProbeLabResults(r);
      const trChk = document.getElementById("probeLabTransitionsCheck");
      if (trChk?.checked && r.probe_verilog) {
        const order = Number(document.getElementById("probeLabOrderSelect").value);
        const v2 = runWasmCustomProbeVerifyV2(r.probe_verilog, order, true);
        if (v2.json.ok) {
          r.probe = v2.json.probe;
          r.probe_sarif = v2.json.probe_sarif;
          renderProbePanelOnly(v2.json.probe, v2.json.probe_sarif, "(2-cycle transitions)");
        }
      }
      if (!state.lastSynthAudit && typeof state.wasm?.run_synthesis_audit_preset_json === "function") {
        loadSynthAuditPreset();
      }
      return;
    }
    if (r.mode === "sec_audit") { showOnlyView("secAuditView"); renderSecAuditResults(r); return; }
    if (r.mode === "hash_foundry") { showOnlyView("hashFoundryView"); renderHashFoundryResults(r); return; }
    if (r.mode === "shuttle") { showOnlyView("shuttleView"); renderShuttleResults(r); return; }
    if (r.mode === "ternary_zvs") { showOnlyView("ternaryView"); renderTernaryResults(r); return; }
    if (r.mode === "llm_inference") { showOnlyView("llmView"); renderLlmResults(r); return; }
    if (r.mode === "noc") { showOnlyView("nocView"); renderNocResults(r); return; }
    if (r.mode === "dom") { showOnlyView("domView"); renderDomResults(r); return; }
    if (r.mode === "mesi_soc") { showOnlyView("mesiView"); renderMesiResults(r); return; }
    if (r.mode === "sidechannel") { showOnlyView("scaView"); renderSideChannelResults(r); return; }
    if (r.mode === "compiler") {
      showOnlyView("compileView");
      renderCompileResults(r);
      const hlsRes = runWasmHlsCompile(document.getElementById("thEditor").value);
      if (hlsRes.json.ok) renderHlsPanel(hlsRes.json);
      return;
    }
    if (r.mode === "layout") { showOnlyView("layoutView"); renderLayoutResults(r); return; }
    if (r.mode === "spectre") { showOnlyView("spectreView"); renderSpectreResults(r); return; }
    if (r.mode === "dfa") { showOnlyView("dfaView"); renderDfaResults(r); return; }
    if (r.mode === "pqc") { showOnlyView("pqcView"); renderPqcResults(r); return; }
    if (r.mode === "systolic") { showOnlyView("systolicView"); renderSystolicResults(r); return; }

    showOnlyView("thermalView");
    const traceLen = r.cycle_trace.length;
    const scrubber = document.getElementById("cycleScrubber");
    scrubber.max = String(Math.max(0, traceLen - 1));
    state.frameIndex = Math.max(0, traceLen - 1);
    scrubber.value = String(state.frameIndex);
    renderResults();
  } catch (err) {
    showError(`Runtime error: ${err.message}`);
  }
}

// Wire all 13 tab buttons
for (const [m, btnId] of MODE_MAP) {
  const b = document.getElementById(btnId);
  if (b) b.addEventListener("click", () => setMode(m));
}

// SoC Tape-Out controls & downloads
document.getElementById("socPdkSelect").addEventListener("change", runSimulation);
document.getElementById("socScenarioSelect").addEventListener("change", runSimulation);
document.getElementById("socBumpPitchSelect").addEventListener("change", runSimulation);
document.getElementById("socShieldChk").addEventListener("change", runSimulation);
document.getElementById("socOverlaySelect").addEventListener("change", () => {
  if (state.lastResult?.mode === "soc_tapeout") renderSocDieCanvas(state.lastResult);
});
document.getElementById("socDieCanvas").addEventListener("click", (e) => {
  const r = state.lastResult;
  if (!r || r.mode !== "soc_tapeout") return;
  const rect = e.target.getBoundingClientRect();
  const px = (e.clientX - rect.left) * (e.target.width / rect.width);
  const py = (e.clientY - rect.top) * (e.target.height / rect.height);
  const pad = 28;
  const ux = ((px - pad) / (e.target.width - pad * 2)) * r.die_width_um;
  const uy = ((py - pad) / (e.target.height - pad * 2)) * r.die_height_um;
  const hit = r.macros.findIndex((m) => ux >= m.x_um && ux <= m.x_um + m.w_um && uy >= m.y_um && uy <= m.y_um + m.h_um);
  if (hit >= 0) {
    renderSocMacroInspector(r, hit, setMode);
    renderSocDieCanvas(r);
  }
});
document.getElementById("downloadSocSpiceBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (r?.mode === "soc_tapeout" && r.spice_netlist) {
    downloadText(`thermo_${r.pdk}_soc_${r.scenario}.cir`, r.spice_netlist, "text/plain;charset=utf-8");
  }
});
document.getElementById("downloadSocDefBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (r?.mode === "soc_tapeout" && r.def_text) {
    downloadText(`thermo_${r.pdk}_soc_${r.scenario}.def`, r.def_text, "text/plain;charset=utf-8");
  }
});
document.getElementById("downloadSocGdsBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (r?.mode === "soc_tapeout") downloadWasmBinary(`thermo_${r.pdk}_soc_${r.scenario}.gds`);
});

// NoC controls & playback
document.getElementById("nocWorkloadSelect").addEventListener("change", runSimulation);
document.getElementById("nocPacketsSlider").addEventListener("input", (e) => {
  document.getElementById("nocPacketsVal").textContent = `${e.target.value} pkts/tile`;
});
document.getElementById("nocPacketsSlider").addEventListener("change", runSimulation);
document.getElementById("nocScrubber").addEventListener("input", (e) => {
  stopNocPlayback();
  if (state.lastResult?.mode === "noc") renderNocFrame(state.lastResult, Number(e.target.value));
});
document.getElementById("nocPlayBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (!r || r.mode !== "noc" || !r.frames?.length) return;
  if (state.nocPlayTimer) { stopNocPlayback(); return; }
  if (state.nocFrameIdx >= r.frames.length - 1) state.nocFrameIdx = 0;
  document.getElementById("nocPlayBtn").innerHTML = "&#10074;&#10074; Pause";
  state.nocPlayTimer = setInterval(() => {
    const next = state.nocFrameIdx + 1;
    if (next >= r.frames.length) {
      renderNocFrame(r, r.frames.length - 1);
      stopNocPlayback();
    } else {
      renderNocFrame(r, next);
    }
  }, 180);
});

// DOM Masking controls
document.getElementById("domTracesSlider").addEventListener("input", (e) => {
  document.getElementById("domTracesVal").textContent = `${e.target.value} traces`;
});
document.getElementById("domTracesSlider").addEventListener("change", runSimulation);

// Silicon Shuttle, SPICE Cell Char & Custom VCD Glitch TVLA controls
document.getElementById("shuttlePdkSelect").addEventListener("change", () => {
  if (state.lastResult?.mode === "shuttle") {
    renderShuttleResults(state.lastResult);
    syncHashFromUi();
  }
});
document.getElementById("shuttleCyclesSlider").addEventListener("input", (e) => {
  document.getElementById("shuttleCyclesVal").textContent = `${e.target.value} cyc`;
});
document.getElementById("shuttleCyclesSlider").addEventListener("change", runSimulation);
document.getElementById("downloadShuttleSpiceBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "shuttle") downloadShuttleSpiceDeck(state.lastResult);
});
document.getElementById("runCustomVcdBtn").addEventListener("click", () => {
  if (!state.wasm) return;
  const txt = document.getElementById("shuttleVcdPaste").value;
  const res = runWasmCustomVcdTvla(txt, 1000, 16);
  renderCustomVcdTvlaOutcome(res.json);
});

// v3.1.0 Hardware Security Verification SDK controls & downloads
document.getElementById("secAuditTierSelect").addEventListener("change", runSimulation);
document.getElementById("secAuditOrderSelect").addEventListener("change", runSimulation);
document.getElementById("secAuditCyclesSlider").addEventListener("input", (e) => {
  document.getElementById("secAuditCyclesVal").textContent = `${e.target.value} cyc`;
});
document.getElementById("secAuditCyclesSlider").addEventListener("change", runSimulation);
document.getElementById("downloadSecSarifBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "sec_audit") downloadSecAuditSarif(state.lastResult);
});
document.getElementById("downloadSecHtmlBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "sec_audit") downloadSecAuditHtml(state.lastResult);
});
document.getElementById("copyGhActionBtn").addEventListener("click", async () => {
  const btn = document.getElementById("copyGhActionBtn");
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(GITHUB_ACTION_YAML_SNIPPET);
    }
  } catch (_) {}
  btn.textContent = "Copied YAML!";
  setTimeout(() => { btn.textContent = "Copy GitHub Action YAML"; }, 1600);
});

// v3.3.0 Masked PQC & Parametric Hash Foundry controls
document.getElementById("hashAlgoSelect").addEventListener("change", runSimulation);
document.getElementById("hashMsgInput").addEventListener("change", runSimulation);
document.getElementById("hashRoundsSlider").addEventListener("input", (e) => {
  document.getElementById("hashRoundsVal").textContent = `${e.target.value} rounds`;
});
document.getElementById("hashRoundsSlider").addEventListener("change", runSimulation);
document.getElementById("hashRot0Slider").addEventListener("input", (e) => {
  document.getElementById("hashRot0Val").textContent = `rot=${e.target.value}`;
});
document.getElementById("hashRot0Slider").addEventListener("change", runSimulation);
document.getElementById("downloadHashRtlBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "hash_foundry") downloadHashFoundryRtl(state.lastResult);
});

// 1.58-Bit Ternary CNTFET/ZVS & 3-Way Security-vs-Energy TVLA controls
document.getElementById("ternarySparsitySlider").addEventListener("input", (e) => {
  document.getElementById("ternarySparsityVal").textContent = `${e.target.value}%`;
});
document.getElementById("ternarySparsitySlider").addEventListener("change", runSimulation);
document.getElementById("ternaryQSlider").addEventListener("input", (e) => {
  document.getElementById("ternaryQVal").textContent = `Q=${e.target.value}`;
});
document.getElementById("ternaryQSlider").addEventListener("change", runSimulation);
document.getElementById("ternaryBatchSlider").addEventListener("input", (e) => {
  document.getElementById("ternaryBatchVal").textContent = `B=${e.target.value}`;
});
document.getElementById("ternaryBatchSlider").addEventListener("change", runSimulation);
document.getElementById("ternaryVmidSlider").addEventListener("input", (e) => {
  document.getElementById("ternaryVmidVal").textContent = `${e.target.value} mV`;
});
document.getElementById("ternaryVmidSlider").addEventListener("change", runSimulation);
document.getElementById("ternaryTracesSlider").addEventListener("input", (e) => {
  document.getElementById("ternaryTracesVal").textContent = `${e.target.value} cyc`;
});
document.getElementById("ternaryTracesSlider").addEventListener("change", runSimulation);
document.getElementById("downloadTernarySpiceBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "ternary_zvs") downloadTernarySpiceDeck(state.lastResult);
});

// v4.0.0 Probing, 2-Cycle Transition, Hierarchy & Auto-Fix Lab controls
document.getElementById("probeLabFixtureSelect").addEventListener("change", runSimulation);
document.getElementById("probeLabPresetSelect").addEventListener("change", runSimulation);
document.getElementById("probeLabOrderSelect").addEventListener("change", runSimulation);
document.getElementById("probeLabTracesSlider").addEventListener("input", (e) => {
  document.getElementById("probeLabTracesVal").textContent = `${e.target.value} traces`;
});
document.getElementById("probeLabTracesSlider").addEventListener("change", runSimulation);
const runCustomProbeVerifyFromUi = () => {
  if (!state.wasm) return;
  const src = document.getElementById("probeLabVerilogInput").value;
  const order = Number(document.getElementById("probeLabOrderSelect").value);
  const checkTrans = Boolean(document.getElementById("probeLabTransitionsCheck")?.checked);
  const res = checkTrans
    ? runWasmCustomProbeVerifyV2(src, order, true)
    : runWasmCustomProbeVerify(src, order);
  if (res.json.ok) {
    renderProbePanelOnly(
      res.json.probe,
      res.json.probe_sarif,
      checkTrans ? "(custom Verilog + 2-cycle transitions)" : "(custom pasted Verilog)"
    );
    if (state.lastResult?.mode === "probe_lab") {
      state.lastResult.probe = res.json.probe;
      state.lastResult.probe_sarif = res.json.probe_sarif;
    }
  } else {
    showError(res.json.error || "Probing parse error");
  }
};
document.getElementById("runCustomProbeBtn").addEventListener("click", runCustomProbeVerifyFromUi);
document.getElementById("probeLabTransitionsCheck")?.addEventListener("change", runCustomProbeVerifyFromUi);
document.getElementById("runAutoFixProbeBtn")?.addEventListener("click", () => {
  if (!state.wasm) return;
  const src = document.getElementById("probeLabVerilogInput").value;
  const fixTrans = Boolean(document.getElementById("probeLabTransitionsCheck")?.checked);
  const transMode = Number(document.getElementById("probeLabTransModeSelect")?.value || 0);
  const res = typeof state.wasm.run_probe_fix_v2_json === "function"
    ? runWasmProbeFixV2(src, fixTrans, transMode)
    : runWasmProbeFix(src);
  renderProbeFixResult(res.json);
  if (res.json.ok && res.json.fix) {
    state.lastProbeFix = res.json.fix;
    const f = res.json.fix;
    document.getElementById("perfMeta").textContent =
      `Auto-fixed ${f.module_name} (${f.parser_mode}): TVD ${f.before_max_tvd.toFixed(4)} -> ${f.after_max_tvd.toFixed(4)} (+${f.inserted_barriers} barrier DFFs, +${f.transition_dffs_repaired || 0} transition DFFs [${f.transition_mode || "none"}], certified=${f.certified_secure})`;
  }
});
document.getElementById("downloadFixPatchBtn")?.addEventListener("click", () => {
  if (state.lastProbeFix) downloadFixPatch(state.lastProbeFix);
});
document.getElementById("downloadFixedVerilogBtn")?.addEventListener("click", () => {
  if (state.lastProbeFix) downloadFixedVerilog(state.lastProbeFix);
});
document.getElementById("downloadFixMiterBtn")?.addEventListener("click", () => {
  if (state.lastProbeFix) downloadFixMiter(state.lastProbeFix);
});

// v4.2.0 Post-Synthesis Optimizer-Sabotage Auditor controls inside #tab=probe_lab
function loadSynthAuditPreset() {
  if (!state.wasm || typeof state.wasm.run_synthesis_audit_preset_json !== "function") return;
  const preset = Number(document.getElementById("synthAuditPresetSelect")?.value || 0);
  const vendor = Number(document.getElementById("synthAuditVendorSelect")?.value || 0);
  const checkTr = Boolean(document.getElementById("probeLabTransitionsCheck")?.checked);
  const res = runWasmSynthesisAuditPreset(preset, checkTr, vendor);
  if (res.json.ok) {
    const rtlEl = document.getElementById("synthAuditRtlInput");
    const postEl = document.getElementById("synthAuditPostInput");
    if (rtlEl && res.json.rtl_verilog) rtlEl.value = res.json.rtl_verilog;
    if (postEl && res.json.synth_verilog) postEl.value = res.json.synth_verilog;
    state.lastSynthAudit = res.json.audit;
  }
  renderSynthesisAuditResult(res.json);
}
function runCustomSynthAuditFromUi() {
  if (!state.wasm || typeof state.wasm.run_synthesis_audit_json !== "function") return;
  const rtlSrc = document.getElementById("synthAuditRtlInput")?.value || "";
  const postSrc = document.getElementById("synthAuditPostInput")?.value || "";
  const vendor = Number(document.getElementById("synthAuditVendorSelect")?.value || 0);
  const checkTr = Boolean(document.getElementById("probeLabTransitionsCheck")?.checked);
  const res = runWasmSynthesisAudit(rtlSrc, postSrc, checkTr, vendor);
  if (res.json.ok && res.json.audit) {
    state.lastSynthAudit = res.json.audit;
    const a = res.json.audit;
    document.getElementById("perfMeta").textContent =
      `Synthesis Audit (${a.module_name}): RTL ${a.rtl_registers} DFFs (TVD=${a.rtl_max_tvd.toFixed(4)}) -> Post-Synth ${a.synth_registers} DFFs (TVD=${a.synth_max_tvd.toFixed(4)}, sabotage=${a.sabotage_detected})`;
  }
  renderSynthesisAuditResult(res.json);
}
document.getElementById("synthAuditPresetSelect")?.addEventListener("change", loadSynthAuditPreset);
document.getElementById("synthAuditVendorSelect")?.addEventListener("change", runCustomSynthAuditFromUi);
document.getElementById("runSynthAuditBtn")?.addEventListener("click", runCustomSynthAuditFromUi);
document.getElementById("downloadSynthPatchBtn")?.addEventListener("click", () => {
  if (state.lastSynthAudit) downloadSynthPatch(state.lastSynthAudit);
});
document.getElementById("downloadSynthTclBtn")?.addEventListener("click", () => {
  if (state.lastSynthAudit) downloadSynthTcl(state.lastSynthAudit);
});
document.getElementById("downloadSynthKeptBtn")?.addEventListener("click", () => {
  if (state.lastSynthAudit) downloadSynthKeptRtl(state.lastSynthAudit);
});
document.getElementById("probeLabFileInput").addEventListener("change", async (e) => {
  const file = e.target.files?.[0];
  if (!file || !state.wasm) return;
  const buf = new Uint8Array(await file.arrayBuffer());
  const res = runWasmCustomTraceUpload(buf, file.name, 0);
  if (res.json.ok) {
    renderTraceSectionOnly(res.json.trace);
    if (state.lastResult?.mode === "probe_lab") {
      state.lastResult.trace = res.json.trace;
      state.lastResult.trace_sarif = res.json.trace_sarif;
      state.lastResult.trace_html = res.json.trace_html;
    }
    document.getElementById("perfMeta").textContent =
      `Uploaded ${file.name} (${res.json.trace.format.toUpperCase()}, ${res.json.trace.num_traces}x${res.json.trace.num_samples}): |t1|=${res.json.trace.max_abs_t1.toFixed(2)}, SNR=${res.json.trace.max_snr.toFixed(3)}`;
  } else {
    showError(res.json.error || "Failed to parse uploaded trace file");
  }
});
document.getElementById("downloadProbeTraceSarifBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "probe_lab") downloadProbeTraceSarif(state.lastResult);
});
document.getElementById("downloadProbeTraceHtmlBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "probe_lab") downloadProbeTraceHtml(state.lastResult);
});
document.getElementById("downloadProbeNetlistSarifBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "probe_lab") downloadProbeNetlistSarif(state.lastResult);
});
document.getElementById("downloadProbeFixtureBinBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "probe_lab") {
    downloadWasmBinary(state.lastResult.fixture_file || "thermo_trace_fixture.bin");
  }
});

// v3.5.0 Public Open-Source Silicon Leakage Benchmark controls
document.getElementById("benchmarkTracesSlider")?.addEventListener("input", (e) => {
  document.getElementById("benchmarkTracesVal").textContent = `${e.target.value} traces`;
});
document.getElementById("benchmarkTracesSlider")?.addEventListener("change", runSimulation);
document.getElementById("benchmarkCoreInspectSelect")?.addEventListener("change", (e) => {
  if (state.lastResult?.mode === "silicon_benchmark") {
    const idx = Number(e.target.value);
    const core = state.lastResult.cores?.[idx];
    if (core) document.getElementById("benchmarkNetlistPreview").textContent = core.verilog_netlist;
  }
});
document.getElementById("downloadBenchmarkMdBtn")?.addEventListener("click", () => {
  if (state.lastResult?.mode === "silicon_benchmark") downloadBenchmarkMarkdown(state.lastResult);
});

// Multi-Chiplet LLM Inference controls & playback
document.getElementById("llmModelSelect").addEventListener("change", runSimulation);
document.getElementById("llmPrecSelect").addEventListener("change", runSimulation);
document.getElementById("llmParSelect").addEventListener("change", runSimulation);
document.getElementById("llmPdkSelect").addEventListener("change", runSimulation);
document.getElementById("llmCtxSlider").addEventListener("input", (e) => {
  document.getElementById("llmCtxVal").textContent = `${e.target.value} tok`;
});
document.getElementById("llmCtxSlider").addEventListener("change", runSimulation);
document.getElementById("llmBatchSlider").addEventListener("input", (e) => {
  document.getElementById("llmBatchVal").textContent = `B=${e.target.value}`;
});
document.getElementById("llmBatchSlider").addEventListener("change", runSimulation);
document.getElementById("llmScrubber").addEventListener("input", (e) => {
  stopLlmPlayback();
  if (state.lastResult?.mode === "llm_inference") renderLlmFrame(state.lastResult, Number(e.target.value));
});
document.getElementById("llmPlayBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (!r || r.mode !== "llm_inference" || !r.frames?.length) return;
  if (state.llmPlayTimer) { stopLlmPlayback(); return; }
  if (state.llmFrameIdx >= r.frames.length - 1) state.llmFrameIdx = 0;
  document.getElementById("llmPlayBtn").innerHTML = "&#10074;&#10074; Pause";
  state.llmPlayTimer = setInterval(() => {
    const next = state.llmFrameIdx + 1;
    if (next >= r.frames.length) {
      renderLlmFrame(r, r.frames.length - 1);
      stopLlmPlayback();
    } else {
      renderLlmFrame(r, next);
    }
  }, 240);
});

// HLS downloads inside Compiler tab
document.getElementById("downloadHlsRtlBtn").addEventListener("click", () => {
  if (state.lastHlsResult?.hls_verilog) {
    downloadText(`${state.lastHlsResult.module_name}.v`, state.lastHlsResult.hls_verilog, "text/plain;charset=utf-8");
  }
});
document.getElementById("downloadHlsSatBtn").addEventListener("click", () => {
  if (state.lastHlsResult?.sat_miter_verilog) {
    downloadText(`miter_${state.lastHlsResult.module_name}.v`, state.lastHlsResult.sat_miter_verilog, "text/plain;charset=utf-8");
  }
});

// Systolic controls & playback
document.getElementById("systolicWorkloadSelect").addEventListener("change", runSimulation);
document.getElementById("systolicArraySelect").addEventListener("change", runSimulation);
document.getElementById("systolicMatrixSelect").addEventListener("change", runSimulation);
document.getElementById("systolicOverlaySelect").addEventListener("change", () => {
  if (state.lastResult?.mode === "systolic") renderSystolicWavefrontFrame(state.lastResult, state.systolicFrameIdx);
});
document.getElementById("systolicCycleScrubber").addEventListener("input", (e) => {
  stopSystolicPlayback();
  if (state.lastResult?.mode === "systolic") renderSystolicWavefrontFrame(state.lastResult, Number(e.target.value));
});
document.getElementById("systolicPlayBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (!r || r.mode !== "systolic" || !r.wavefront_frames?.length) return;
  if (state.systolicPlayTimer) { stopSystolicPlayback(); return; }
  if (state.systolicFrameIdx >= r.wavefront_frames.length - 1) state.systolicFrameIdx = 0;
  document.getElementById("systolicPlayBtn").innerHTML = "&#10074;&#10074; Pause";
  state.systolicPlayTimer = setInterval(() => {
    const next = state.systolicFrameIdx + 1;
    if (next >= r.wavefront_frames.length) {
      renderSystolicWavefrontFrame(r, r.wavefront_frames.length - 1);
      stopSystolicPlayback();
    } else {
      renderSystolicWavefrontFrame(r, next);
    }
  }, 220);
});

// Existing lab controls
document.getElementById("pqcSamplesSlider").addEventListener("input", (e) => {
  document.getElementById("pqcSamplesVal").textContent = `${e.target.value} queries`;
});
document.getElementById("pqcSamplesSlider").addEventListener("change", runSimulation);
document.getElementById("pqcMsgInput").addEventListener("change", runSimulation);
document.getElementById("dfaGlitchSlider").addEventListener("input", (e) => {
  document.getElementById("dfaGlitchVal").textContent = `${e.target.value} mV`;
});
document.getElementById("dfaGlitchSlider").addEventListener("change", runSimulation);
document.getElementById("dfaFocusSelect").addEventListener("change", runSimulation);
document.getElementById("spectreFocusModeSelect").addEventListener("change", runSimulation);
document.getElementById("spectreTrainSlider").addEventListener("input", (e) => {
  document.getElementById("spectreTrainVal").textContent = e.target.value;
});
document.getElementById("spectreTrainSlider").addEventListener("change", runSimulation);
document.getElementById("spectreByteInput").addEventListener("input", (e) => {
  document.getElementById("spectreByteVal").textContent = `Byte ${e.target.value}`;
});
document.getElementById("spectreByteInput").addEventListener("change", runSimulation);
document.getElementById("layoutDesignSelect").addEventListener("change", runSimulation);
document.getElementById("layoutViewSelect").addEventListener("change", runSimulation);
document.getElementById("layoutWeightSlider").addEventListener("input", (e) => {
  document.getElementById("layoutWeightVal").textContent = Number(e.target.value).toFixed(2);
});
document.getElementById("layoutWeightSlider").addEventListener("change", runSimulation);
document.getElementById("layoutUnderlaySelect").addEventListener("change", () => {
  if (state.lastResult?.mode === "layout") renderLayoutDieCanvas(state.lastResult);
});
document.getElementById("layoutRouteOverlaySelect").addEventListener("change", () => {
  if (state.lastResult?.mode === "layout") renderLayoutDieCanvas(state.lastResult);
});
document.getElementById("downloadGdsBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (r?.mode === "layout") downloadWasmBinary(`${r.design_name}_${r.active_view}.gds`);
});
document.getElementById("downloadDefBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (r?.mode === "layout" && r.def_text) downloadText(`${r.design_name}_${r.active_view}.def`, r.def_text, "text/plain;charset=utf-8");
});
document.getElementById("downloadSvgBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (r?.mode === "layout" && r.svg_text) downloadText(`${r.design_name}_${r.active_view}.svg`, r.svg_text, "image/svg+xml;charset=utf-8");
});
document.getElementById("thExampleSelect").addEventListener("change", (e) => {
  document.getElementById("thEditor").value = window.THERMO_LANG_EXAMPLES[e.target.value];
  runSimulation();
});
document.getElementById("enableThermoSchedChk").addEventListener("change", runSimulation);
document.getElementById("sendToSingleBtn").addEventListener("click", () => {
  if (state.lastResult?.mode === "compiler" && state.lastResult.assembly_source) {
    document.getElementById("codeEditor").value = state.lastResult.assembly_source;
    setMode("single");
  }
});
document.getElementById("scaTracesSlider").addEventListener("input", (e) => {
  document.getElementById("scaTracesVal").textContent = e.target.value;
});
document.getElementById("scaNoiseSlider").addEventListener("input", (e) => {
  document.getElementById("scaNoiseVal").textContent = `${Number(e.target.value).toFixed(2)} pJ`;
});
document.getElementById("scaFocusSelect").addEventListener("change", runSimulation);
document.getElementById("scaByteSelect").addEventListener("change", runSimulation);
document.getElementById("clusterPresetSelect").addEventListener("change", (e) => {
  const preset = CLUSTER_PRESETS[e.target.value];
  state.clusterSlots = [...preset.tasks];
  document.getElementById("stressSlider").value = String(preset.stress);
  document.getElementById("stressVal").textContent = `${preset.stress} W`;
  renderSlotList();
  runSimulation();
});
document.getElementById("addSlotBtn").addEventListener("click", () => {
  if (state.clusterSlots.length < 8) {
    state.clusterSlots.push("chacha20_quarter_round");
    renderSlotList();
  }
});
document.getElementById("exampleSelect").addEventListener("change", (e) => {
  document.getElementById("codeEditor").value = window.THERMO_EXAMPLES[e.target.value];
  runSimulation();
});
document.getElementById("ambientSlider").addEventListener("input", (e) => {
  const k = Number(e.target.value);
  document.getElementById("ambientVal").innerHTML = `${k.toFixed(2)} K (${(k - 273.15).toFixed(1)} &deg;C)`;
});
document.getElementById("stressSlider").addEventListener("input", (e) => {
  document.getElementById("stressVal").textContent = `${e.target.value} W`;
});
document.getElementById("runBtn").addEventListener("click", runSimulation);
document.getElementById("cycleScrubber").addEventListener("input", (e) => {
  stopPlayback();
  state.frameIndex = Number(e.target.value);
  renderHeatmapFrame();
});
document.getElementById("playBtn").addEventListener("click", () => {
  const r = state.lastResult;
  if (!r || !r.cycle_trace?.length) return;
  if (state.playTimer) { stopPlayback(); return; }
  if (state.frameIndex >= r.cycle_trace.length - 1) state.frameIndex = 0;
  document.getElementById("playBtn").innerHTML = "&#9646;&#9646; Pause";
  state.playTimer = setInterval(() => {
    state.frameIndex++;
    if (state.frameIndex >= r.cycle_trace.length) {
      stopPlayback();
      state.frameIndex = r.cycle_trace.length - 1;
      return;
    }
    renderHeatmapFrame();
  }, 45);
});
document.getElementById("downloadCsvBtn").addEventListener("click", () => {
  if (state.lastResult?.csv_trace) {
    downloadText(`thermo_sim_${state.lastResult.mode}_trace.csv`, state.lastResult.csv_trace, "text/csv;charset=utf-8");
  }
});
document.getElementById("downloadJsonBtn").addEventListener("click", () => {
  if (!state.lastResult) return;
  const copy = { ...state.lastResult };
  delete copy.csv_trace;
  downloadText(`thermo_sim_${state.lastResult.mode}_report.json`, JSON.stringify(copy, null, 2), "application/json");
});

// Bootstrap
document.getElementById("codeEditor").value = window.THERMO_EXAMPLES.sha256_full_abc;
document.getElementById("mesiCore0Editor").value = window.THERMO_EXAMPLES.mesi_producer_core0;
document.getElementById("mesiCore1Editor").value = window.THERMO_EXAMPLES.mesi_consumer_core1;
document.getElementById("thEditor").value = window.THERMO_LANG_EXAMPLES.chacha20_quarter_round;
renderSlotList();
wireShareButton();
initGuidedDemos((mode) => setMode(mode));

// Hydrate initial deep-link URL hash (if present) before first WASM run, and respond to hashchange
const initialHashMode = parseAndApplyHash(window.location.hash);
window.addEventListener("hashchange", () => {
  const m = parseAndApplyHash(window.location.hash);
  if (m) setMode(m);
});

loadWasm(() => {
  if (initialHashMode) {
    setMode(initialHashMode);
  } else {
    runSimulation();
  }
});
