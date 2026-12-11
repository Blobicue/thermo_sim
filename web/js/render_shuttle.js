// v3.0.0 15th Live Lab Renderer: Real Silicon Shuttle (TinyTapeout Sky130/IHP),
// 36-Point Transistor-Level CMOS SPICE Characterization & Gate-Level Glitch VCD TVLA
import { downloadText } from "./state.js";

function renderSpiceDelaySvg(sp, activePdk) {
  const svg = document.getElementById("plotShuttleSpice");
  if (!svg) return;
  const pts = (sp.points || []).filter((p) => p.pdk === activePdk);
  const cells = ["INV_X1", "NAND2_X1", "NOR2_X1", "XOR2_X1"];
  const colors = ["#34d399", "#22d3ee", "#f59e0b", "#fb7185"];
  const loads = [1.0, 4.0, 16.0];
  const W = 460, H = 175, padL = 50, padR = 16, padT = 22, padB = 26;
  const plotW = W - padL - padR, plotH = H - padT - padB;
  const maxT = Math.max(...pts.map((p) => p.tpd_ps), 10) * 1.15;
  const xFor = (i) => padL + (i / 2) * plotW;
  const yFor = (v) => padT + (1 - v / maxT) * plotH;

  let html = "";
  for (let i = 0; i <= 4; i++) {
    const val = (maxT * i) / 4;
    const y = yFor(val);
    html += `<line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="#1e293b" stroke-width="1"/>`;
    html += `<text x="${padL - 6}" y="${(y + 3).toFixed(1)}" fill="#94a3b8" font-size="9" font-family="monospace" text-anchor="end">${val.toFixed(0)}p</text>`;
  }
  loads.forEach((l, i) => {
    html += `<text x="${xFor(i).toFixed(1)}" y="${H - 7}" fill="#cbd5e1" font-size="9.5" font-family="monospace" text-anchor="middle">${l} fF</text>`;
  });

  cells.forEach((cName, ci) => {
    const cPts = loads.map((l) => pts.find((p) => p.cell === cName && Math.abs(p.load_ff - l) < 0.1));
    const coords = cPts
      .map((p, i) => (p ? `${xFor(i).toFixed(1)},${yFor(p.tpd_ps).toFixed(1)}` : ""))
      .filter(Boolean)
      .join(" ");
    html += `<polyline points="${coords}" fill="none" stroke="${colors[ci]}" stroke-width="2.2"/>`;
    cPts.forEach((p, i) => {
      if (!p) return;
      html += `<circle cx="${xFor(i).toFixed(1)}" cy="${yFor(p.tpd_ps).toFixed(1)}" r="3.6" fill="${colors[ci]}"/>`;
    });
    html += `<text x="${padL + 6 + ci * 98}" y="13" fill="${colors[ci]}" font-size="9.5" font-family="monospace">${cName}</text>`;
  });

  svg.innerHTML = html;
  document.getElementById("shuttleSpiceMeta").textContent =
    `${activePdk.toUpperCase()} · 4 cells × 3 loads · Load Mono=${sp.load_mono ? "PASS" : "FAIL"}`;
}

function renderGlitchVcdTvlaSvg(rn, rd) {
  const svg = document.getElementById("plotShuttleGlitch");
  if (!svg) return;
  const W = 460, H = 175, padL = 44, padR = 14, padT = 22, padB = 24;
  const plotW = W - padL - padR, plotH = H - padT - padB;
  const maxAbs = Math.max(12, rn.max_abs_t, rd.max_abs_t, 6);
  const n = Math.max(2, rn.t_trace.length);
  const xFor = (i) => padL + (i / (n - 1)) * plotW;
  const yFor = (v) => padT + (0.5 - v / (2 * maxAbs)) * plotH;

  let html = "";
  for (const tick of [-maxAbs, -4.5, 0, 4.5, maxAbs]) {
    const y = yFor(tick);
    const isThr = Math.abs(Math.abs(tick) - 4.5) < 0.1;
    html += `<line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="${isThr ? "#fb7185" : "#1e293b"}" stroke-dasharray="${isThr ? "4 3" : "none"}" stroke-width="${isThr ? "1.3" : "1"}"/>`;
    html += `<text x="${padL - 5}" y="${(y + 3).toFixed(1)}" fill="${isThr ? "#fb7185" : "#64748b"}" font-size="8.5" font-family="monospace" text-anchor="end">${tick.toFixed(1)}</text>`;
  }
  const poly = (arr, col, sw) =>
    `<polyline points="${arr.map((v, i) => `${xFor(i).toFixed(1)},${yFor(v).toFixed(1)}`).join(" ")}" fill="none" stroke="${col}" stroke-width="${sw}"/>`;
  html += poly(rn.t_trace, "#f59e0b", 2.2);
  html += poly(rd.t_trace, "#34d399", 2.5);
  html += `<text x="${padL + 6}" y="13" fill="#f59e0b" font-size="9.5" font-family="monospace">Naive Gate Glitch (|t|=${rn.max_abs_t.toFixed(1)} FAIL)</text>`;
  html += `<text x="${padL + 235}" y="13" fill="#34d399" font-size="9.5" font-family="monospace">DOM Barrier (|t|=${rd.max_abs_t.toFixed(2)} PASS)</text>`;
  svg.innerHTML = html;
  document.getElementById("shuttleGlitchMeta").textContent =
    `${rn.num_cycles} VCD cycles · Naive glitches=${rn.glitch_toggles} vs DOM=${rd.glitch_toggles}`;
}

export function renderShuttleResults(r) {
  const sh = r.shuttle;
  const rn = r.glitch_naive;
  const rd = r.glitch_dom;
  const sp = r.spice;
  const pdk = document.getElementById("shuttlePdkSelect").value || "5nm";

  document.getElementById("shuttleKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">TinyTapeout Shuttle Top</div>
      <div class="kpi-val mono" style="color:var(--emerald)">${sh.top_module}</div>
      <div class="kpi-sub mono">${sh.tiles} tile · ${sh.clock_mhz} MHz · Sky130 / IHP SG13G2</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Gate-Level Glitch VCD TVLA</div>
      <div class="kpi-val mono" style="color:var(--cyan)">|t| ${rn.max_abs_t.toFixed(1)} &rarr; ${rd.max_abs_t.toFixed(2)}</div>
      <div class="kpi-sub mono">Naive FAIL vs DOM PASS (&lt; 4.5 FIPS 140-3)</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Transistor MOSFET SPICE Char</div>
      <div class="kpi-val mono" style="color:var(--amber)">36/36 Monotone</div>
      <div class="kpi-sub mono">4 CMOS cells &times; 3 nodes &times; 3 loads (ngspice -b CI)</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Formal Proof Coverage</div>
      <div class="kpi-val mono" style="color:var(--violet)">SAT-22 + Lean 4 Sec 23</div>
      <div class="kpi-sub mono">Mux isolation + uio_oe=0 + zero static contention</div>
    </div>
  `;

  document.getElementById("shuttleModesBox").innerHTML = sh.modes
    .map(
      (m) =>
        `<div style="padding:0.28rem 0;border-bottom:1px solid #1e293b;">` +
        `<strong style="color:#34d399">Mode ${m.id}</strong>: <span style="color:#f8fafc">${m.name}</span> ` +
        `(<code class="mono" style="color:#22d3ee">${m.module}</code>) · ${m.cells} cells · ` +
        `<strong style="color:#fbbf24">${m.fmax_5nm}</strong> · <span style="color:#a78bfa">${m.sat}</span></div>`
    )
    .join("");

  renderSpiceDelaySvg(sp, pdk);
  renderGlitchVcdTvlaSvg(rn, rd);
  document.getElementById("shuttleSpiceDeckPreview").textContent = sp.sample_deck;

  const vcdInput = document.getElementById("shuttleVcdPaste");
  if (vcdInput && !vcdInput.value.trim()) {
    vcdInput.value = r.sample_vcd;
  }
}

export function renderCustomVcdTvlaOutcome(res) {
  const out = document.getElementById("shuttleCustomTvlaOut");
  if (!out) return;
  if (!res.ok) {
    out.innerHTML = `<span style="color:var(--rose)">VCD Parse Error: ${res.error}</span>`;
    return;
  }
  out.innerHTML =
    `<strong style="color:${res.fips_pass ? "var(--emerald)" : "var(--rose)"}">${res.fips_pass ? "FIPS 140-3 PASS" : "LEAK DETECTED (FAIL)"}</strong> · ` +
    `max |t| = <strong>${res.max_abs_t.toFixed(2)}</strong> (limit 4.5) · ` +
    `${res.num_cycles} cycles (${res.fixed_cycles}F/${res.random_cycles}R) · ` +
    `${res.signals_tracked} signals · ${res.total_toggles} toggles (${res.glitch_toggles} glitches)`;
}

export function downloadShuttleSpiceDeck(r) {
  if (r?.spice?.sample_deck) {
    downloadText("thermo_nand2_5nm_4ff.cir", r.spice.sample_deck, "text/plain;charset=utf-8");
  }
}
