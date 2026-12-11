// Shared playground state, constants & pure UI utilities (zero-build native ES module)

export const TASK_DELIMITER = "\n---THERMO_TASK---\n";

export const EXAMPLE_LABELS = {
  sha256_full_abc: "SHA-256('abc') 64-Round",
  chacha20_full_block: "ChaCha20 20-Round Block",
  sha256_compression_round: "SHA-256 Round 0",
  chacha20_quarter_round: "ChaCha20 Quarter-Round",
  arx_bitwise_mixer: "ARX Bitwise Mixer",
  bit_sliced_alu: "Bit-Sliced ALU",
  branch_loop_counter: "Branch Loop Counter"
};

export const CLUSTER_PRESETS = {
  sha_chacha_migrate: {
    stress: 150,
    tasks: ["sha256_full_abc", "chacha20_full_block"]
  },
  quad_crypto: {
    stress: 145,
    tasks: ["sha256_full_abc", "chacha20_full_block", "arx_bitwise_mixer", "bit_sliced_alu"]
  },
  octa_dvfs: {
    stress: 150,
    tasks: [
      "chacha20_quarter_round", "chacha20_quarter_round",
      "sha256_compression_round", "sha256_compression_round",
      "arx_bitwise_mixer", "arx_bitwise_mixer",
      "bit_sliced_alu", "branch_loop_counter"
    ]
  },
  single_sha_migrate: {
    stress: 155,
    tasks: ["sha256_full_abc"]
  }
};

export const state = {
  wasm: null,
  currentMode: "soc_tapeout",
  selectedSocMacroIdx: 4,
  clusterSlots: ["sha256_full_abc", "chacha20_full_block"],
  lastResult: null,
  lastHlsResult: null,
  frameIndex: 0,
  playTimer: null,
  systolicPlayTimer: null,
  systolicFrameIdx: 0,
  nocPlayTimer: null,
  nocFrameIdx: 0,
  llmPlayTimer: null,
  llmFrameIdx: 0
};

export function showError(msg) {
  const el = document.getElementById("errorBanner");
  if (!el) return;
  if (!msg) {
    el.style.display = "none";
    el.textContent = "";
  } else {
    el.style.display = "block";
    el.textContent = msg;
  }
}

export function heatColor(temp, minT, maxT) {
  const span = Math.max(maxT - minT, 1.0);
  const t = Math.max(0, Math.min(1, (temp - minT) / span));
  const r = Math.round(16 + t * 224);
  const g = Math.round(48 + (t < 0.5 ? t * 2 * 128 : (1 - t) * 2 * 128));
  const b = Math.round(92 * (1 - t) + 26);
  return `rgba(${r}, ${g}, ${b}, 0.44)`;
}

export function downloadText(filename, content, mime) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function downloadWasmBinary(filename) {
  if (!state.wasm) return;
  const bLen = state.wasm.wasm_binary_len();
  if (bLen === 0) return;
  const bytes = new Uint8Array(state.wasm.memory.buffer, state.wasm.wasm_binary_ptr(), bLen).slice();
  const blob = new Blob([bytes], { type: "application/octet-stream" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
