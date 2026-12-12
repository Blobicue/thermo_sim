// Zero-dependency raw WebAssembly ABI bridge for all 13 thermo_sim v2.2.0 labs
import { state, showError } from "./state.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8");

export async function loadWasm(onReady) {
  const pill = document.getElementById("wasmStatus");
  const t0 = performance.now();
  try {
    let instance;
    if (WebAssembly.instantiateStreaming) {
      try {
        const resp = await fetch("./thermo_wasm.wasm");
        if (!resp.ok) throw new Error(`HTTP ${resp.status} fetching thermo_wasm.wasm`);
        const cloned = resp.clone();
        try {
          ({ instance } = await WebAssembly.instantiateStreaming(resp, {}));
        } catch (_) {
          const bytes = await cloned.arrayBuffer();
          ({ instance } = await WebAssembly.instantiate(bytes, {}));
        }
      } catch (e) {
        throw e;
      }
    } else {
      const resp = await fetch("./thermo_wasm.wasm");
      if (!resp.ok) throw new Error(`HTTP ${resp.status} fetching thermo_wasm.wasm`);
      const bytes = await resp.arrayBuffer();
      ({ instance } = await WebAssembly.instantiate(bytes, {}));
    }

    state.wasm = instance.exports;
    const ms = (performance.now() - t0).toFixed(0);
    pill.textContent = `WASM Ready (${ms} ms)`;
    pill.className = "pill ready";
    document.getElementById("runBtn").disabled = false;
    if (onReady) onReady();
  } catch (err) {
    pill.textContent = "WASM Load Error";
    pill.className = "pill err";
    showError(
      `Failed to load ./thermo_wasm.wasm: ${err.message}. ` +
      `Build it with: cargo build -p thermo-wasm --target wasm32-unknown-unknown --release ` +
      `and serve web/ over HTTP.`
    );
  }
}

export function callWasmJson(fn) {
  const status = fn();
  const resPtr = state.wasm.wasm_result_ptr();
  const resLen = state.wasm.wasm_result_len();
  const outBytes = new Uint8Array(state.wasm.memory.buffer, resPtr, resLen);
  const text = decoder.decode(outBytes);
  return { status, json: JSON.parse(text) };
}

function withUtf8Buf(str, invoke) {
  const bytes = encoder.encode(str);
  const ptr = state.wasm.wasm_alloc(bytes.length);
  new Uint8Array(state.wasm.memory.buffer, ptr, bytes.length).set(bytes);
  try {
    return callWasmJson(() => invoke(ptr, bytes.length));
  } finally {
    state.wasm.wasm_free(ptr, bytes.length);
  }
}

export const runWasmSingle = (src, ambientK, stressW) =>
  withUtf8Buf(src, (p, n) => state.wasm.run_thermo_program_json(p, n, ambientK, stressW));

export const runWasmCluster = (payload, ambientK, stressW, enableMigration, abCompare) =>
  withUtf8Buf(payload, (p, n) =>
    state.wasm.run_cluster_json(p, n, ambientK, stressW, enableMigration ? 1 : 0, abCompare ? 1 : 0)
  );

export const runWasmMesiSoc = (payload) =>
  withUtf8Buf(payload, (p, n) => state.wasm.run_mesi_soc_json(p, n));

export const runWasmSideChannel = (keyHex, numTraces, noiseSigma, targetByte, focusMode) =>
  withUtf8Buf(keyHex, (p, n) =>
    state.wasm.run_sidechannel_cpa_json(p, n, numTraces, noiseSigma, targetByte, focusMode)
  );

export const runWasmCompileTh = (src, enableSchedule) =>
  withUtf8Buf(src, (p, n) => state.wasm.compile_and_run_th_json(p, n, enableSchedule ? 1 : 0));

export const runWasmHlsCompile = (src) =>
  withUtf8Buf(src, (p, n) => state.wasm.run_hls_compile_json(p, n));

export const runWasmPhysicalLayout = (designSlug, ambientK, thermalWeight, showThermalAware) =>
  withUtf8Buf(designSlug, (p, n) =>
    state.wasm.run_physical_layout_json(p, n, ambientK, thermalWeight, showThermalAware ? 1 : 0)
  );

export const runWasmSpectreV1 = (secret, trainIters, focusByte, focusMode) =>
  withUtf8Buf(secret, (p, n) =>
    state.wasm.run_spectre_v1_json(p, n, trainIters, focusByte, focusMode)
  );

export const runWasmFaultDfa = (keyHex, droopMv, focusMode) =>
  withUtf8Buf(keyHex, (p, n) => state.wasm.run_fault_dfa_json(p, n, droopMv, focusMode));

export const runWasmMlKemPqc = (msg, samples) =>
  withUtf8Buf(msg, (p, n) => state.wasm.run_ml_kem_pqc_json(p, n, samples));

export const runWasmSystolicAi = (workloadCode, arrayDim, matrixDim, sramKb) =>
  callWasmJson(() => state.wasm.run_systolic_ai_json(workloadCode, arrayDim, matrixDim, sramKb));

export const runWasmSocTapeout = (pdkCode, scenarioCode, bumpPitchUm, groundShield) =>
  callWasmJson(() =>
    state.wasm.run_soc_multinode_json(pdkCode, scenarioCode, bumpPitchUm, groundShield ? 1 : 0)
  );

export const runWasmNocMesh = (workloadCode, packetsPerTile) =>
  callWasmJson(() => state.wasm.run_noc_mesh_json(workloadCode, packetsPerTile));

export const runWasmDomMasking = (numTraces) =>
  callWasmJson(() => state.wasm.run_dom_masking_json(numTraces));

export const runWasmLlmInference = (modelCode, precCode, parCode, ctxLen, batchSize, pdkCode) =>
  callWasmJson(() =>
    state.wasm.run_llm_inference_json(modelCode, precCode, parCode, ctxLen, batchSize, pdkCode)
  );

export const runWasmShuttleSpice = (glitchCycles) =>
  callWasmJson(() => state.wasm.run_shuttle_spice_json(glitchCycles));

export const runWasmCustomVcdTvla = (vcdText, periodUnits, bins) =>
  withUtf8Buf(vcdText, (p, n) => state.wasm.run_vcd_tvla_custom_json(p, n, periodUnits, bins));

export const runWasmSecAuditSdk = (tierIdx, tvlaOrder, numCycles, fiInjections) =>
  callWasmJson(() =>
    state.wasm.run_sec_audit_sdk_json(tierIdx, tvlaOrder, numCycles, fiInjections)
  );

export const runWasmTernaryZvs = (sparsityPct, lcQ, batchReuse, vmidMv, traces, seed = 0) =>
  callWasmJson(() =>
    state.wasm.run_ternary_zvs_json(sparsityPct, lcQ, batchReuse, vmidMv, traces, seed)
  );

export const runWasmHashFoundry = (msg, algoCode, rounds, r0, r1, r2) =>
  withUtf8Buf(msg, (p, n) =>
    state.wasm.run_pqc_hash_foundry_json(p, n, algoCode, rounds, r0, r1, r2)
  );

export const runWasmProbeTraceLab = (fixtureCode, numTraces, probePreset, probeOrder) =>
  callWasmJson(() =>
    state.wasm.run_probe_trace_lab_json(fixtureCode, numTraces, probePreset, probeOrder)
  );

export const runWasmCustomProbeVerify = (verilogSrc, order) =>
  withUtf8Buf(verilogSrc, (p, n) => state.wasm.run_custom_probe_verify_json(p, n, order));

export const runWasmCustomProbeVerifyV2 = (verilogSrc, order, checkTransitions) =>
  withUtf8Buf(verilogSrc, (p, n) =>
    state.wasm.run_custom_probe_verify_v2_json(p, n, order, checkTransitions ? 1 : 0)
  );

export const runWasmProbeFix = (verilogSrc) =>
  withUtf8Buf(verilogSrc, (p, n) => state.wasm.run_probe_fix_json(p, n));

export const runWasmProbeFixV2 = (verilogSrc, fixTransitions, transMode) =>
  withUtf8Buf(verilogSrc, (p, n) =>
    state.wasm.run_probe_fix_v2_json(p, n, fixTransitions ? 1 : 0, transMode ? 1 : 0)
  );

export const runWasmSynthesisAuditPreset = (preset, checkTransitions, vendorCode) =>
  callWasmJson(() =>
    state.wasm.run_synthesis_audit_preset_json(preset, checkTransitions ? 1 : 0, vendorCode)
  );

export function runWasmSynthesisAudit(rtlSrc, synthSrc, checkTransitions, vendorCode) {
  const rb = new TextEncoder().encode(rtlSrc || "");
  const sb = new TextEncoder().encode(synthSrc || "");
  const rp = state.wasm.wasm_alloc(rb.length);
  const sp = state.wasm.wasm_alloc(sb.length);
  try {
    new Uint8Array(state.wasm.memory.buffer, rp, rb.length).set(rb);
    new Uint8Array(state.wasm.memory.buffer, sp, sb.length).set(sb);
    return callWasmJson(() =>
      state.wasm.run_synthesis_audit_json(
        rp,
        rb.length,
        sp,
        sb.length,
        checkTransitions ? 1 : 0,
        vendorCode
      )
    );
  } finally {
    state.wasm.wasm_free(rp, rb.length);
    state.wasm.wasm_free(sp, sb.length);
  }
}

export const runWasmSiliconBenchmark = (tracesPerCore) =>
  callWasmJson(() => state.wasm.run_silicon_benchmark_json(tracesPerCore));

export function runWasmCustomTraceUpload(uint8Bytes, filename, cpaMode = 0) {
  const nameBytes = new TextEncoder().encode(filename || "uploaded_trace.csv");
  const bp = state.wasm.wasm_alloc(uint8Bytes.length);
  const np = state.wasm.wasm_alloc(nameBytes.length);
  try {
    new Uint8Array(state.wasm.memory.buffer, bp, uint8Bytes.length).set(uint8Bytes);
    new Uint8Array(state.wasm.memory.buffer, np, nameBytes.length).set(nameBytes);
    return callWasmJson(() =>
      state.wasm.run_custom_trace_upload_json(bp, uint8Bytes.length, np, nameBytes.length, cpaMode)
    );
  } finally {
    state.wasm.wasm_free(bp, uint8Bytes.length);
    state.wasm.wasm_free(np, nameBytes.length);
  }
}
