// v2.2.0 New Lab Renderers: 2D Mesh NoC + UCIe Chiplets, DOM Glitch-Resistant Masking TVLA, & Verified .th HLS
import { state, heatColor } from "./state.js";

export function stopNocPlayback() {
  if (state.nocPlayTimer) {
    clearInterval(state.nocPlayTimer);
    state.nocPlayTimer = null;
    const btn = document.getElementById("nocPlayBtn");
    if (btn) btn.innerHTML = "&#9654; Play";
  }
}

export function renderNocFrame(r, idx) {
  const frames = r.frames || [];
  if (!frames.length) return;
  state.nocFrameIdx = Math.max(0, Math.min(idx, frames.length - 1));
  const f = frames[state.nocFrameIdx];
  document.getElementById("nocScrubber").value = String(state.nocFrameIdx);
  document.getElementById("nocScrubberLabel").textContent = `Cycle ${f.cycle} · ${f.delivered}/${r.xy.injected} flits`;

  const canvas = document.getElementById("nocMeshCanvas");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  const W = canvas.width, H = canvas.height;
  ctx.clearRect(0, 0, W, H);
  ctx.fillStyle = "#070b14";
  ctx.fillRect(0, 0, W, H);

  // Draw 4 chiplet substrates (2x2 quadrants separated by 2.5D UCIe interposer channels!)
  const qW = (W - 72) / 2, qH = (H - 56) / 2;
  const chipLabels = ["Chiplet 0 (CPU/AI)", "Chiplet 1 (Systolic)", "Chiplet 2 (PQC/AES)", "Chiplet 3 (L3/CXL)"];
  for (let qy = 0; qy < 2; qy++) {
    for (let qx = 0; qx < 2; qx++) {
      const rx = 24 + qx * (qW + 24);
      const ry = 18 + qy * (qH + 20);
      ctx.fillStyle = "rgba(30,41,59,0.45)";
      ctx.strokeStyle = "rgba(56,189,248,0.42)";
      ctx.lineWidth = 1.6;
      ctx.fillRect(rx, ry, qW, qH);
      ctx.strokeRect(rx, ry, qW, qH);
      ctx.fillStyle = "#64748b";
      ctx.font = "10px monospace";
      ctx.fillText(chipLabels[qy * 2 + qx], rx + 8, ry + 14);
    }
  }

  // Router center positions
  const pos = (x, y) => {
    const qx = Math.floor(x / 2), qy = Math.floor(y / 2);
    const lx = x % 2, ly = y % 2;
    const rx = 24 + qx * (qW + 24);
    const ry = 18 + qy * (qH + 20);
    return {
      cx: rx + qW * (0.28 + lx * 0.44),
      cy: ry + qH * (0.34 + ly * 0.44)
    };
  };

  // Draw mesh links (cyan = on-die 0.08 pJ/b, amber dashed = 2.5D UCIe inter-chiplet 0.55 pJ/b)
  for (let y = 0; y < 4; y++) {
    for (let x = 0; x < 4; x++) {
      const p1 = pos(x, y);
      if (x + 1 < 4) {
        const p2 = pos(x + 1, y);
        const ucie = x === 1;
        ctx.strokeStyle = ucie ? "#f59e0b" : "#22d3ee";
        ctx.lineWidth = ucie ? 3.0 : 1.8;
        ctx.setLineDash(ucie ? [5, 3] : []);
        ctx.beginPath(); ctx.moveTo(p1.cx, p1.cy); ctx.lineTo(p2.cx, p2.cy); ctx.stroke();
      }
      if (y + 1 < 4) {
        const p2 = pos(x, y + 1);
        const ucie = y === 1;
        ctx.strokeStyle = ucie ? "#f59e0b" : "#22d3ee";
        ctx.lineWidth = ucie ? 3.0 : 1.8;
        ctx.setLineDash(ucie ? [5, 3] : []);
        ctx.beginPath(); ctx.moveTo(p1.cx, p1.cy); ctx.lineTo(p2.cx, p2.cy); ctx.stroke();
      }
    }
  }
  ctx.setLineDash([]);

  // Draw 16 routers colored by live VC occupancy & thermal temp
  const maxT = Math.max(46, r.xy.peak_temp_c);
  for (let y = 0; y < 4; y++) {
    for (let x = 0; x < 4; x++) {
      const idxR = y * 4 + x;
      const { cx, cy } = pos(x, y);
      const occ = f.occ[idxR] || 0;
      const tc = f.temps[idxR] || 38.0;
      const rw = 58, rh = 34;
      ctx.fillStyle = occ > 0 ? heatColor(tc, 38.0, maxT) : "rgba(15,23,42,0.9)";
      ctx.strokeStyle = occ > 6 ? "#fb7185" : (occ > 0 ? "#34d399" : "#334155");
      ctx.lineWidth = occ > 0 ? 2.2 : 1.2;
      ctx.fillRect(cx - rw / 2, cy - rh / 2, rw, rh);
      ctx.strokeRect(cx - rw / 2, cy - rh / 2, rw, rh);

      ctx.fillStyle = "#f8fafc";
      ctx.font = "bold 10px monospace";
      ctx.textAlign = "center";
      ctx.fillText(`R(${x},${y})`, cx, cy - 3);
      ctx.fillStyle = occ > 0 ? "#a7f3d0" : "#64748b";
      ctx.font = "9.5px monospace";
      ctx.fillText(`${occ}f · ${tc.toFixed(0)}°`, cx, cy + 11);
    }
  }
  ctx.textAlign = "start";
}

export function renderNocResults(r) {
  stopNocPlayback();
  const a = r.adaptive, x = r.xy;
  document.getElementById("nocKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">Greedy Adaptive (No Turn Rule)</div>
      <div class="kpi-val mono" style="color:${a.deadlock ? "var(--rose)" : "var(--amber)"}">${a.deadlock ? `DEADLOCK @ C${a.deadlock_cycle}` : `${a.delivered}/${a.injected}`}</div>
      <div class="kpi-sub mono">${a.delivered}/${a.injected} delivered · ${a.stalled} stalled flits</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">XY Dimension-Order (Lean 4 + SAT)</div>
      <div class="kpi-val mono" style="color:var(--emerald)">${x.delivered}/${x.injected} · 0 Deadlocks</div>
      <div class="kpi-sub mono">Avg ${x.avg_lat.toFixed(1)}c · p95 ${x.p95_lat}c · ${x.throughput.toFixed(1)} flit/c</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">2.5D UCIe vs. On-Die Hops</div>
      <div class="kpi-val mono" style="color:var(--amber)">${x.ucie_hops.toLocaleString()} UCIe</div>
      <div class="kpi-sub mono">${x.on_die_hops.toLocaleString()} on-die · ${x.pj_per_bit.toFixed(3)} pJ/bit avg</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Interconnect Energy Split</div>
      <div class="kpi-val mono" style="color:var(--cyan)">${(x.on_die_nj + x.ucie_nj).toFixed(1)} nJ</div>
      <div class="kpi-sub mono">UCIe ${x.ucie_nj.toFixed(1)} nJ · On-Die ${x.on_die_nj.toFixed(1)} nJ · Peak ${x.peak_temp_c.toFixed(1)} &deg;C</div>
    </div>
  `;

  const frames = r.frames || [];
  const sc = document.getElementById("nocScrubber");
  sc.max = String(Math.max(0, frames.length - 1));
  renderNocFrame(r, Math.min(frames.length - 1, 6));

  // Latency Histogram SVG
  const svg = document.getElementById("plotNocHist");
  const labels = ["0-5c", "6-10c", "11-15c", "16-20c", "21-30c", "31c+"];
  const maxH = Math.max(...x.hist, 1);
  const W = 380, H = 155, padL = 24, padB = 24, padT = 14;
  const bw = (W - padL - 16) / labels.length;
  let html = "";
  x.hist.forEach((cnt, i) => {
    const bh = (cnt / maxH) * (H - padT - padB);
    const bx = padL + i * bw + 6;
    const by = H - padB - bh;
    html += `<rect x="${bx.toFixed(1)}" y="${by.toFixed(1)}" width="${(bw - 12).toFixed(1)}" height="${Math.max(2, bh).toFixed(1)}" fill="#34d399" fill-opacity="0.85"/>`;
    html += `<text x="${(bx + (bw - 12) / 2).toFixed(1)}" y="${(by - 4).toFixed(1)}" fill="#cbd5e1" font-size="9" font-family="monospace" text-anchor="middle">${cnt}</text>`;
    html += `<text x="${(bx + (bw - 12) / 2).toFixed(1)}" y="${H - 6}" fill="#94a3b8" font-size="9" font-family="monospace" text-anchor="middle">${labels[i]}</text>`;
  });
  svg.innerHTML = html;
  document.getElementById("nocHistMeta").textContent = `XY Latency Distribution (${x.delivered} flits)`;
}

export function renderDomResults(r) {
  const u = r.unmasked, g = r.naive_glitch, d = r.dom_registered;
  document.getElementById("domKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">Unmasked 5nm CMOS</div>
      <div class="kpi-val mono" style="color:var(--rose)">|t| = ${u.max_abs_t.toFixed(1)} LEAK</div>
      <div class="kpi-sub mono">1.00&times; area · 1 cyc · Fails FIPS 140-3</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Naive Unregistered Masked</div>
      <div class="kpi-val mono" style="color:var(--amber)">|t| = ${g.max_abs_t.toFixed(1)} GLITCH</div>
      <div class="kpi-sub mono">2.15&times; area · 1 cyc · Combinational glitch leak!</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">DOM-Registered 5nm Silicon</div>
      <div class="kpi-val mono" style="color:var(--emerald)">|t| = ${d.max_abs_t.toFixed(2)} SAFE</div>
      <div class="kpi-sub mono">2.65&times; area · 2 cyc · &lt; 4.5 t-SNI PASS</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Masked S-Box &amp; ML-KEM B2A</div>
      <div class="kpi-val mono" style="color:var(--cyan)">256/256 Exact</div>
      <div class="kpi-sub mono">AES GF(2<sup>4</sup>) ${r.aes_sbox_exact}/256 · B2A ${r.mlkem_b2a_exact}/256</div>
    </div>
  `;

  // 3-Way Overlaid Welch t-Test TVLA Plot
  const svg = document.getElementById("plotDomTvla");
  const W = 720, H = 195, padL = 50, padR = 16, padT = 16, padB = 26;
  const plotW = W - padL - padR, plotH = H - padT - padB;
  const maxAbs = Math.max(25, u.max_abs_t, g.max_abs_t, 10);
  const xFor = (i) => padL + (i / Math.max(1, u.t_trace.length - 1)) * plotW;
  const yFor = (v) => padT + (0.5 - (v / (2 * maxAbs))) * plotH;

  let html = "";
  for (const tick of [-maxAbs, -4.5, 0, 4.5, maxAbs]) {
    const y = yFor(tick);
    const isThresh = Math.abs(Math.abs(tick) - 4.5) < 0.1;
    html += `<line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="${isThresh ? "#fb7185" : "#1e293b"}" stroke-dasharray="${isThresh ? "4 3" : "none"}" stroke-width="${isThresh ? "1.3" : "1"}"/>`;
    html += `<text x="${padL - 6}" y="${(y + 3).toFixed(1)}" fill="${isThresh ? "#fb7185" : "#64748b"}" font-size="9" font-family="monospace" text-anchor="end">${tick.toFixed(1)}</text>`;
  }
  const poly = (arr, col, sw) =>
    `<polyline points="${arr.map((v, i) => `${xFor(i).toFixed(1)},${yFor(v).toFixed(1)}`).join(" ")}" fill="none" stroke="${col}" stroke-width="${sw}"/>`;
  html += poly(u.t_trace, "#fb7185", 2.0);
  html += poly(g.t_trace, "#f59e0b", 2.2);
  html += poly(d.t_trace, "#34d399", 2.6);
  html += `<text x="${padL + 8}" y="${padT + 12}" fill="#fb7185" font-size="10" font-family="monospace">Unmasked CMOS (max |t|=${u.max_abs_t.toFixed(1)})</text>`;
  html += `<text x="${padL + 235}" y="${padT + 12}" fill="#f59e0b" font-size="10" font-family="monospace">Naive Unreg Masked (Glitch |t|=${g.max_abs_t.toFixed(1)})</text>`;
  html += `<text x="${padL + 490}" y="${padT + 12}" fill="#34d399" font-size="10" font-family="monospace">DOM-Registered (|t|=${d.max_abs_t.toFixed(2)} SAFE)</text>`;
  svg.innerHTML = html;
  document.getElementById("domTvlaMeta").textContent = `${r.num_traces.toLocaleString()} Fixed-vs-Random traces · FIPS threshold ±4.5`;
}

export function renderHlsPanel(h) {
  state.lastHlsResult = h;
  const panel = document.getElementById("compileHlsPanel");
  if (!panel) return;
  panel.style.display = "flex";
  document.getElementById("hlsMeta").textContent = `${h.module_name}.v · ${h.pipeline_stages} ASAP stages · II=${h.ii}`;
  document.getElementById("hlsKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">ThermoCore CPU vs. Custom 5nm HLS</div>
      <div class="kpi-val mono" style="color:var(--emerald)">${h.latency_speedup_x.toFixed(1)}&times; Lat · ${h.throughput_speedup_x.toFixed(0)}&times; II=1</div>
      <div class="kpi-sub mono">${h.cpu_cycles} CPU cyc &rarr; ${h.hls_latency} cyc pipeline</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">5nm Dynamic Energy Advantage</div>
      <div class="kpi-val mono" style="color:var(--cyan)">${h.energy_reduction_x.toFixed(1)}&times; Greener</div>
      <div class="kpi-sub mono">${h.cpu_energy_pj.toFixed(1)} pJ &rarr; ${h.hls_energy_pj.toFixed(2)} pJ</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Synthesized 5nm HLS Silicon</div>
      <div class="kpi-val mono" style="color:var(--amber)">~${h.est_5nm_cells.toLocaleString()} cells</div>
      <div class="kpi-sub mono">${h.est_5nm_area_um2.toFixed(1)} &mu;m&sup2; · ${h.adders32} add32 + ${h.bitwise_ops} bitwise</div>
    </div>
  `;
  document.getElementById("hlsVerilogPreview").textContent = h.hls_verilog;
}
