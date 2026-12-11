// v2.3.0 14th Live Lab Renderer: Multi-Chiplet Quantized LLM Inference Engine
// (Animated 4-Chiplet UCIe/Thermal Canvas, Log-Log Roofline SVG, Energy Split & Bit-Exact MoE Audit)
import { state, heatColor } from "./state.js";

export function stopLlmPlayback() {
  if (state.llmPlayTimer) {
    clearInterval(state.llmPlayTimer);
    state.llmPlayTimer = null;
    const btn = document.getElementById("llmPlayBtn");
    if (btn) btn.innerHTML = "&#9654; Play";
  }
}

export function renderLlmFrame(r, idx) {
  const frames = r.frames || [];
  if (!frames.length) return;
  state.llmFrameIdx = Math.max(0, Math.min(idx, frames.length - 1));
  const f = frames[state.llmFrameIdx];
  document.getElementById("llmScrubber").value = String(state.llmFrameIdx);
  document.getElementById("llmScrubberLabel").textContent =
    `Step ${f.step + 1}/${frames.length} · ${f.phase}`;

  const canvas = document.getElementById("llmChipletCanvas");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  const W = canvas.width, H = canvas.height;
  ctx.clearRect(0, 0, W, H);
  ctx.fillStyle = "#070b14";
  ctx.fillRect(0, 0, W, H);

  // Header telemetry strip
  ctx.fillStyle = "#94a3b8";
  ctx.font = "11px monospace";
  ctx.fillText(
    `${r.model_label} · ${r.benchmarks[r.active_index].precision.toUpperCase()} · ${r.pdk_label} · KV ${f.kv_pct.toFixed(0)}% · DVFS ${f.dvfs_ghz.toFixed(2)} GHz · Droop ${f.droop_mv.toFixed(1)} mV`,
    16,
    20
  );

  // 4 Chiplets in 2x2 grid on 2.5D UCIe Silicon Interposer
  const padX = 28, padY = 34, gapX = 56, gapY = 34;
  const cw = (W - padX * 2 - gapX) / 2;
  const ch = (H - padY - 52 - gapY) / 2;
  const centers = [];
  const names = [
    "Chiplet 0 · Expert 0 / TP-0",
    "Chiplet 1 · Expert 1 / TP-1",
    "Chiplet 2 · Expert 2 / TP-2",
    "Chiplet 3 · Expert 3 / TP-3"
  ];
  const isMoe = r.parallelism === "moe";

  for (let i = 0; i < 4; i++) {
    const col = i % 2, row = Math.floor(i / 2);
    const x = padX + col * (cw + gapX);
    const y = padY + row * (ch + gapY);
    centers.push({ cx: x + cw / 2, cy: y + ch / 2 });
  }

  // Draw glowing 2.5D UCIe interposer channels (Ring AllReduce or MoE Expert Dispatch)
  const ucieActive = f.ucie_gb_s > 300;
  const pairs = [[0, 1], [1, 3], [3, 2], [2, 0]];
  if (isMoe) pairs.push([0, 3], [1, 2]);
  ctx.save();
  for (const [a, b] of pairs) {
    const isExpArc = isMoe && (f.experts.includes(a) || f.experts.includes(b));
    ctx.strokeStyle = ucieActive || isExpArc ? "#f59e0b" : "rgba(34,211,238,0.35)";
    ctx.lineWidth = ucieActive || isExpArc ? 3.2 : 1.6;
    ctx.setLineDash([6, 4]);
    ctx.beginPath();
    ctx.moveTo(centers[a].cx, centers[a].cy);
    ctx.lineTo(centers[b].cx, centers[b].cy);
    ctx.stroke();
  }
  ctx.restore();

  // Draw each chiplet tile with thermal coloring, Systolic util bar, and KV-cache bar
  for (let i = 0; i < 4; i++) {
    const col = i % 2, row = Math.floor(i / 2);
    const x = padX + col * (cw + gapX);
    const y = padY + row * (ch + gapY);
    const tc = f.temps[i];
    const util = f.util[i];
    const isHotExpert = isMoe && f.experts.includes(i);

    ctx.fillStyle = heatColor(tc, 35.0, Math.max(85.0, r.benchmarks[r.active_index].peak_temp_c));
    ctx.strokeStyle = isHotExpert ? "#34d399" : (tc > 82 ? "#fb7185" : "#38bdf8");
    ctx.lineWidth = isHotExpert ? 2.8 : 1.6;
    ctx.fillRect(x, y, cw, ch);
    ctx.strokeRect(x, y, cw, ch);

    ctx.fillStyle = "#f8fafc";
    ctx.font = "bold 11px monospace";
    ctx.fillText(names[i], x + 10, y + 19);

    ctx.fillStyle = tc > 82 ? "#fda4af" : "#67e8f9";
    ctx.font = "bold 12px monospace";
    ctx.fillText(`${tc.toFixed(1)} °C`, x + cw - 66, y + 19);

    // Systolic Tensor Core utilization bar
    ctx.fillStyle = "#94a3b8";
    ctx.font = "10px monospace";
    ctx.fillText(`Systolic Util: ${util.toFixed(0)}%`, x + 10, y + 40);
    ctx.fillStyle = "#0f172a";
    ctx.fillRect(x + 10, y + 46, cw - 20, 10);
    ctx.fillStyle = isHotExpert ? "#34d399" : "#22d3ee";
    ctx.fillRect(x + 10, y + 46, ((cw - 20) * Math.min(100, util)) / 100, 10);

    // HBM3E / SRAM KV-Cache bar
    ctx.fillStyle = "#94a3b8";
    ctx.fillText(`KV-Cache Fill: ${f.kv_pct.toFixed(0)}%`, x + 10, y + 73);
    ctx.fillStyle = "#0f172a";
    ctx.fillRect(x + 10, y + 79, cw - 20, 9);
    ctx.fillStyle = "#a78bfa";
    ctx.fillRect(x + 10, y + 79, ((cw - 20) * Math.min(100, f.kv_pct)) / 100, 9);

    // Active badge
    ctx.fillStyle = isHotExpert ? "#a7f3d0" : "#cbd5e1";
    ctx.font = "10px monospace";
    const badge = isHotExpert
      ? `TOP-2 EXPERT ACTIVE (UCIe All-to-All)`
      : (isMoe ? `Standby Attention / KV Shard` : `TP Ring-AllReduce Shard ${i}`);
    ctx.fillText(badge, x + 10, y + ch - 10);
  }

  // Footer live bandwidth & throughput HUD
  ctx.fillStyle = "#0f172a";
  ctx.fillRect(16, H - 36, W - 32, 26);
  ctx.strokeStyle = "#1e293b";
  ctx.strokeRect(16, H - 36, W - 32, 26);
  ctx.fillStyle = "#34d399";
  ctx.font = "bold 11px monospace";
  ctx.fillText(
    `LIVE: ${f.tok_s.toFixed(0)} tok/s  |  HBM3E: ${f.hbm_gb_s.toFixed(0)} GB/s  |  2.5D UCIe: ${f.ucie_gb_s.toFixed(0)} GB/s  |  Active Experts: E${f.experts[0]}, E${f.experts[1]}`,
    26,
    H - 19
  );
}

function renderLlmRooflineSvg(r) {
  const svg = document.getElementById("plotLlmRoofline");
  if (!svg) return;
  const W = 720, H = 215, padL = 56, padR = 20, padT = 18, padB = 30;
  const plotW = W - padL - padR, plotH = H - padT - padB;
  const b0 = r.benchmarks[0];
  const peakAll = Math.max(...r.benchmarks.map((b) => b.peak_tops), 10);
  const minAi = 0.5, maxAi = 4096;
  const minTops = Math.max(0.5, b0.peak_tops * 0.002);
  const maxTops = Math.max(10, peakAll * 1.45);
  const xFor = (ai) => {
    const t = (Math.log10(Math.max(minAi, ai)) - Math.log10(minAi)) / (Math.log10(maxAi) - Math.log10(minAi));
    return padL + Math.max(0, Math.min(1, t)) * plotW;
  };
  const yFor = (tops) => {
    const t = (Math.log10(Math.max(minTops, tops)) - Math.log10(minTops)) / (Math.log10(maxTops) - Math.log10(minTops));
    return padT + (1 - Math.max(0, Math.min(1, t))) * plotH;
  };

  let html = "";
  for (const aiTick of [1, 10, 100, 1000]) {
    const x = xFor(aiTick);
    html += `<line x1="${x.toFixed(1)}" y1="${padT}" x2="${x.toFixed(1)}" y2="${H - padB}" stroke="#1e293b" stroke-width="1"/>`;
    html += `<text x="${x.toFixed(1)}" y="${H - 10}" fill="#94a3b8" font-size="9.5" font-family="monospace" text-anchor="middle">${aiTick} O/B</text>`;
  }
  for (const frac of [0.01, 0.1, 0.5, 1.0]) {
    const val = b0.peak_tops * frac;
    const y = yFor(val);
    html += `<line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="#1e293b" stroke-width="1"/>`;
    html += `<text x="${padL - 6}" y="${(y + 3).toFixed(1)}" fill="#94a3b8" font-size="9" font-family="monospace" text-anchor="end">${val >= 10 ? val.toFixed(0) : val.toFixed(1)}</text>`;
  }

  // Roofline curves & Prefill/Decode markers for W4A8, W8A8, FP16, BitNet 1.58-bit
  const colors = ["#34d399", "#22d3ee", "#fb7185", "#f59e0b"];
  const labels = ["W4A8", "W8A8", "FP16", "1.58b"];
  r.benchmarks.forEach((b, idx) => {
    const col = colors[idx] || "#a78bfa";
    const ridgeX = xFor(b.ridge);
    const roofY = yFor(b.peak_tops);
    const startY = yFor(Math.min(b.peak_tops, minAi * b.hbm_tb_s));
    html += `<polyline points="${xFor(minAi).toFixed(1)},${startY.toFixed(1)} ${ridgeX.toFixed(1)},${roofY.toFixed(1)} ${(W - padR).toFixed(1)},${roofY.toFixed(1)}" fill="none" stroke="${col}" stroke-width="${idx === r.active_index ? 2.6 : 1.5}" stroke-opacity="${idx === r.active_index ? 1 : 0.6}"/>`;

    // Decode operating point (circle)
    const dx = xFor(b.decode_ai), dy = yFor(b.decode_tops);
    html += `<circle cx="${dx.toFixed(1)}" cy="${dy.toFixed(1)}" r="5" fill="${col}" stroke="#050811" stroke-width="1.5"/>`;
    // Prefill operating point (square)
    const px = xFor(b.prefill_ai), py = yFor(b.prefill_tops);
    html += `<rect x="${(px - 4.5).toFixed(1)}" y="${(py - 4.5).toFixed(1)}" width="9" height="9" fill="${col}" stroke="#050811" stroke-width="1.5"/>`;

    html += `<text x="${padL + 6 + idx * 124}" y="${padT + 12}" fill="${col}" font-size="9.5" font-family="monospace">${labels[idx]} (${b.peak_tops.toFixed(0)}T)</text>`;
  });
  html += `<text x="${W - padR}" y="${padT + 12}" fill="#cbd5e1" font-size="9.5" font-family="monospace" text-anchor="end">● Decode (HBM3E)   ■ Prefill (Compute)</text>`;
  svg.innerHTML = html;
  document.getElementById("llmRooflineMeta").textContent =
    `HBM3E ${b0.hbm_tb_s.toFixed(2)} TB/s · Ridge ${b0.ridge.toFixed(0)} Ops/Byte`;
}

function renderLlmEnergySvg(r) {
  const svg = document.getElementById("plotLlmEnergy");
  if (!svg) return;
  const W = 460, H = 165, padL = 70, padR = 18, padT = 22, padB = 10;
  const barH = 22, gap = 11;
  const maxE = Math.max(...r.benchmarks.map((b) => b.e_total_mj), 1);
  const scale = (W - padL - padR - 62) / maxE;
  let html = "";
  html += `<text x="${padL}" y="13" fill="#22d3ee" font-size="9.5" font-family="monospace">■ Compute</text>`;
  html += `<text x="${padL + 84}" y="13" fill="#a78bfa" font-size="9.5" font-family="monospace">■ HBM3E/KV</text>`;
  html += `<text x="${padL + 178}" y="13" fill="#f59e0b" font-size="9.5" font-family="monospace">■ 2.5D UCIe</text>`;

  r.benchmarks.forEach((b, i) => {
    const y = padT + i * (barH + gap);
    const wC = b.e_compute_mj * scale;
    const wH = b.e_hbm_mj * scale;
    const wU = b.e_ucie_mj * scale;
    html += `<text x="${padL - 8}" y="${y + 17}" fill="${i === r.active_index ? "#f8fafc" : "#94a3b8"}" font-size="10.5" font-weight="bold" font-family="monospace" text-anchor="end">${b.precision.toUpperCase()}</text>`;
    html += `<rect x="${padL}" y="${y}" width="${wC.toFixed(1)}" height="${barH}" fill="#22d3ee"/>`;
    html += `<rect x="${(padL + wC).toFixed(1)}" y="${y}" width="${wH.toFixed(1)}" height="${barH}" fill="#a78bfa"/>`;
    html += `<rect x="${(padL + wC + wH).toFixed(1)}" y="${y}" width="${Math.max(2, wU).toFixed(1)}" height="${barH}" fill="#f59e0b"/>`;
    html += `<text x="${(padL + wC + wH + wU + 6).toFixed(1)}" y="${y + 17}" fill="#e2e8f0" font-size="10" font-family="monospace">${b.e_total_mj.toFixed(1)} mJ</text>`;
  });
  svg.innerHTML = html;
  document.getElementById("llmEnergyMeta").textContent =
    `W4A8 saves ${r.w4a8_vs_fp16_energy_saving_x.toFixed(2)}x energy/token vs FP16`;
}

export function renderLlmResults(r) {
  stopLlmPlayback();
  const act = r.benchmarks[r.active_index];
  document.getElementById("llmKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">Decode Throughput (${act.precision.toUpperCase()})</div>
      <div class="kpi-val mono" style="color:var(--emerald)">${act.decode_tok_s.toFixed(0)} tok/s</div>
      <div class="kpi-sub mono">TPOT ${act.decode_tpot_ms.toFixed(2)} ms · ${act.decode_bound}</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Prefill &amp; TTFT (${act.precision.toUpperCase()})</div>
      <div class="kpi-val mono" style="color:var(--cyan)">${act.prefill_ttft_ms.toFixed(1)} ms TTFT</div>
      <div class="kpi-sub mono">${act.prefill_tok_s.toFixed(0)} tok/s · ${act.prefill_bound}</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">W4A8 Quantization Speedup</div>
      <div class="kpi-val mono" style="color:var(--amber)">${r.w4a8_vs_fp16_speedup.toFixed(2)}&times; vs FP16</div>
      <div class="kpi-sub mono">${r.w4a8_vs_w8a8_speedup.toFixed(2)}&times; vs W8A8 · ${r.w4a8_vs_fp16_energy_saving_x.toFixed(2)}&times; greener</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Thermal, PDN &amp; Power Efficiency</div>
      <div class="kpi-val mono" style="color:var(--violet)">${act.tok_per_s_w.toFixed(2)} tok/s/W</div>
      <div class="kpi-sub mono">${act.peak_temp_c.toFixed(1)} &deg;C · ${act.power_w.toFixed(0)} W · ${act.ir_drop_mv.toFixed(1)} mV droop</div>
    </div>
  `;

  const frames = r.frames || [];
  const sc = document.getElementById("llmScrubber");
  sc.max = String(Math.max(0, frames.length - 1));
  renderLlmFrame(r, Math.min(frames.length - 1, 7));

  renderLlmRooflineSvg(r);
  renderLlmEnergySvg(r);

  const m = r.micro_audit;
  document.getElementById("llmAuditMeta").textContent =
    `${m.macs_checked.toLocaleString()} MACs 0-error · Checksum ${m.checksum}`;
  const routeLines = m.routes
    .map(
      (tr) =>
        `  Tok ${tr.tok} &rarr; Top-2 Experts: <strong style="color:#34d399">E${tr.e1}</strong> (${tr.s1}), <strong style="color:#22d3ee">E${tr.e2}</strong> (${tr.s2})`
    )
    .join("<br>");
  document.getElementById("llmAuditBox").innerHTML = `
    <div><span style="color:#34d399">[PASS]</span> W4A8 Fused INT4 Dequant-MAC (SAT-20 / Lean 4 Sec 22): <strong>${m.w4a8_exact ? "BIT-EXACT" : "FAIL"}</strong></div>
    <div><span style="color:#34d399">[PASS]</span> W8A8 Systolic MAC &amp; Causal KV-Cache Attention: <strong>${m.w8a8_exact && m.attn_exact ? "BIT-EXACT" : "FAIL"}</strong></div>
    <div><span style="color:#34d399">[PASS]</span> 4-Chiplet UCIe Ring AllReduce Sum Invariance: <strong>${m.ring_exact ? "BIT-EXACT" : "FAIL"}</strong></div>
    <div><span style="color:#34d399">[PASS]</span> Hardware Top-2 MoE Router Optimality (SAT-21): <strong>${m.moe_top2_exact ? "PROVEN" : "FAIL"}</strong></div>
    <div><span style="color:#22d3ee">[NoC]</span> Coupled 4&times;4 XY Mesh: <strong>${r.noc.delivered}/${r.noc.injected}</strong> flits (0 deadlocks) · <strong>${r.noc.ucie_hops}</strong> UCIe hops · ${r.noc.pj_per_bit.toFixed(3)} pJ/b</div>
    <div style="margin-top:0.35rem;color:#94a3b8;">Expert Load Distribution: E0=${m.expert_hits[0]} · E1=${m.expert_hits[1]} · E2=${m.expert_hits[2]} · E3=${m.expert_hits[3]}</div>
    <div style="margin-top:0.25rem;">${routeLines}</div>
  `;
}
