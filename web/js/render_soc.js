// Multi-Node SoC Tape-Out Canvas, 3-Node PDK Scaling Table, SPICE Preview & Proof Matrix
import { state } from "./state.js";

export function renderSocMacroInspector(r, idx, onJumpLab) {
  const m = r.macros[Math.max(0, Math.min(idx, r.macros.length - 1))];
  if (!m) return;
  state.selectedSocMacroIdx = idx;
  const gatedTag = m.power_gated
    ? `<span style="color:var(--amber);font-weight:700">POWER-GATED (Isolated = 0)</span>`
    : `<span style="color:var(--emerald);font-weight:700">ACTIVE (${m.active_power_mw.toFixed(1)} mW)</span>`;
  document.getElementById("socMacroCard").innerHTML =
    `<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:0.35rem;">` +
    `  <strong style="color:${m.color_hex};font-size:0.82rem;">${m.name}</strong>` +
    `  <button id="socJumpMacroBtn" class="btn" type="button" style="padding:0.2rem 0.5rem;font-size:0.7rem;">Open Lab &rarr;</button>` +
    `</div>` +
    `<div><span style="color:#94a3b8">State     :</span> ${gatedTag}</div>` +
    `<div><span style="color:#94a3b8">Synth     :</span> ${m.std_cells.toLocaleString()} cells · ${m.synth_area_um2.toFixed(1)} &mu;m&sup2; · <strong style="color:var(--cyan)">${m.fmax_ghz.toFixed(2)} GHz</strong></div>` +
    `<div><span style="color:#94a3b8">Sign-Off  :</span> IR Drop <strong style="color:var(--amber)">${m.peak_ir_drop_mv.toFixed(2)} mV</strong> · Peak Temp <strong style="color:var(--rose)">${m.peak_temp_c.toFixed(1)} &deg;C</strong></div>` +
    `<div><span style="color:#94a3b8">SAT Proof :</span> <span style="color:var(--emerald)">${m.sat_proof_ref}</span></div>` +
    `<div><span style="color:#94a3b8">Lean 4    :</span> <span style="color:var(--violet)">${m.lean_section_ref}</span></div>`;
  const jmp = document.getElementById("socJumpMacroBtn");
  if (jmp && onJumpLab) jmp.addEventListener("click", () => onJumpLab(m.web_tab_mode));
}

export function renderSocDieCanvas(r) {
  const canvas = document.getElementById("socDieCanvas");
  if (!canvas) return;
  const ctx = canvas.getContext("2d");
  const W = canvas.width, H = canvas.height;
  const pad = 28;
  const sx = (W - pad * 2) / r.die_width_um;
  const sy = (H - pad * 2) / r.die_height_um;
  const toX = (u) => pad + u * sx;
  const toY = (u) => pad + u * sy;
  const overlay = document.getElementById("socOverlaySelect").value;

  ctx.clearRect(0, 0, W, H);
  ctx.fillStyle = "#070b14";
  ctx.fillRect(0, 0, W, H);

  if (overlay !== "clean") {
    const vals = overlay === "emir" ? r.emir_grid_mv : r.thermal_grid_c;
    const minV = overlay === "emir" ? 0.0 : 35.0;
    const maxV = overlay === "emir" ? Math.max(45.0, r.peak_ir_drop_mv) : Math.max(70.0, r.peak_temp_c);
    const cw = (W - pad * 2) / 16;
    const ch = (H - pad * 2) / 16;
    for (let gy = 0; gy < 16; gy++) {
      for (let gx = 0; gx < 16; gx++) {
        const v = vals[gy * 16 + gx];
        const t = Math.max(0, Math.min(1, (v - minV) / Math.max(1e-6, maxV - minV)));
        const rr = Math.round(20 + t * 230);
        const gg = Math.round(60 + (t < 0.5 ? t * 2 * 130 : (1 - t) * 2 * 130));
        const bb = Math.round(120 * (1 - t) + 24);
        ctx.fillStyle = `rgba(${rr},${gg},${bb},0.34)`;
        ctx.fillRect(pad + gx * cw, pad + gy * ch, cw + 0.6, ch + 0.6);
      }
    }
  }

  ctx.strokeStyle = "rgba(56,189,248,0.55)";
  ctx.lineWidth = 3;
  ctx.strokeRect(pad - 4, pad - 4, W - pad * 2 + 8, H - pad * 2 + 8);

  for (const b of r.buses) {
    const x1 = toX(b.x1_um), y1 = toY(b.y1_um);
    const x2 = toX(b.x2_um), y2 = toY(b.y2_um);
    const xm = (x1 + x2) * 0.5;
    ctx.strokeStyle = b.pass ? "rgba(52,211,153,0.75)" : "rgba(251,113,133,0.9)";
    ctx.lineWidth = 2.2;
    ctx.beginPath();
    ctx.moveTo(x1, y1); ctx.lineTo(xm, y1); ctx.lineTo(xm, y2); ctx.lineTo(x2, y2);
    ctx.stroke();
    if (overlay === "clean") {
      ctx.fillStyle = b.pass ? "#a7f3d0" : "#fecdd3";
      ctx.font = "10px monospace";
      ctx.fillText(`${b.victim_xtalk_mv.toFixed(0)}mV`, xm + 4, (y1 + y2) * 0.5);
    }
  }

  r.macros.forEach((m, idx) => {
    const x = toX(m.x_um), y = toY(m.y_um), w = m.w_um * sx, h = m.h_um * sy;
    const sel = idx === state.selectedSocMacroIdx;
    ctx.fillStyle = m.power_gated ? "rgba(15,23,42,0.82)" : "rgba(15,23,42,0.68)";
    ctx.fillRect(x, y, w, h);
    ctx.strokeStyle = sel ? "#ffffff" : m.color_hex;
    ctx.lineWidth = sel ? 2.8 : 1.6;
    ctx.strokeRect(x, y, w, h);

    if (m.power_gated) {
      ctx.strokeStyle = "rgba(251,191,36,0.35)";
      ctx.lineWidth = 1;
      for (let d = -h; d < w; d += 12) {
        ctx.beginPath();
        ctx.moveTo(x + Math.max(0, d), y + Math.max(0, -d));
        ctx.lineTo(x + Math.min(w, d + h), y + Math.min(h, w - d));
        ctx.stroke();
      }
    }

    ctx.fillStyle = m.color_hex;
    ctx.font = "bold 11.5px monospace";
    ctx.fillText(m.name, x + 7, y + 17);
    ctx.fillStyle = "#cbd5e1";
    ctx.font = "10px monospace";
    ctx.fillText(`${m.std_cells.toLocaleString()} cells · ${m.fmax_ghz.toFixed(2)} GHz`, x + 7, y + 32);
    ctx.fillStyle = m.power_gated ? "#fbbf24" : "#94a3b8";
    ctx.fillText(m.power_gated ? "POWER-GATED (0 V iso)" : `IR ${m.peak_ir_drop_mv.toFixed(1)}mV · ${m.peak_temp_c.toFixed(1)}°C`, x + 7, y + 46);
  });

  for (const b of r.bumps) {
    ctx.beginPath();
    ctx.arc(toX(b.x_um), toY(b.y_um), 3.4, 0, Math.PI * 2);
    ctx.fillStyle = "rgba(248,250,252,0.82)";
    ctx.fill();
    ctx.strokeStyle = "#0ea5e9";
    ctx.lineWidth = 1;
    ctx.stroke();
  }
  document.getElementById("socDieMeta").textContent = `${r.die_width_um.toFixed(0)}x${r.die_height_um.toFixed(0)} um · ${r.bumps.length} C4 bumps · ${overlay.toUpperCase()} overlay`;
}

export function renderSocTapeoutResults(r, onJumpLab) {
  const badge = document.getElementById("socSignoffBadge");
  badge.className = r.signoff_all_pass ? "pill ready" : "pill err";
  badge.textContent = r.signoff_all_pass
    ? "EMIR + THERMAL + CROSSTALK + GDSII v6.0 + NGSPICE: ALL PASS"
    : "SIGN-OFF MARGIN VIOLATION DETECTED (SEE KPIS)";

  document.getElementById("socKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">EMIR Peak IR Drop</div>
      <div class="kpi-val mono" style="color:${r.emir_pass ? "var(--emerald)" : "var(--rose)"}">${r.peak_ir_drop_mv.toFixed(2)} mV</div>
      <div class="kpi-sub mono">Min V<sub>dd</sub> ${r.min_vdd_volts.toFixed(4)} V (limit &le; ${r.emir_limit_mv} mV)</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Peak Junction Temp</div>
      <div class="kpi-val mono" style="color:${r.thermal_pass ? "var(--cyan)" : "var(--rose)"}">${r.peak_temp_c.toFixed(1)} &deg;C</div>
      <div class="kpi-sub mono">Total ${r.total_active_power_mw.toFixed(1)} mW (${r.total_current_ma.toFixed(0)} mA)</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Worst M3/M4 Crosstalk</div>
      <div class="kpi-val mono" style="color:${r.crosstalk_pass ? "var(--emerald)" : "var(--rose)"}">${r.worst_xtalk_mv.toFixed(1)} mV</div>
      <div class="kpi-sub mono">Elmore ${r.worst_bus_elmore_ps.toFixed(1)} ps (${r.ground_shielding ? "GND Shield" : "Unshielded"})</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">Binary GDSII v6.0 + SPICE</div>
      <div class="kpi-val mono" style="color:var(--violet)">${r.gds_byte_len.toLocaleString()} B</div>
      <div class="kpi-sub mono">${r.total_std_cells.toLocaleString()} cells · ${r.gds_boundaries + r.gds_paths} shapes</div>
    </div>
  `;

  renderSocMacroInspector(r, state.selectedSocMacroIdx, onJumpLab);
  renderSocDieCanvas(r);

  const nHdr = `<div style="display:grid;grid-template-columns:165px 54px 96px 76px 76px 78px 72px 1fr;gap:0.35rem;color:#94a3b8;padding-bottom:0.32rem;border-bottom:1px solid #1e293b;font-weight:700;"><span>Foundry Node</span><span>Vdd</span><span>Die Area</span><span>CPU</span><span>Systolic</span><span>Power</span><span>EMIR</span><span>EDP vs 5nm</span></div>`;
  const nRows = (r.node_comparison || []).map((n) => {
    const hi = n.pdk === r.pdk ? "background:rgba(34,211,238,0.10);border-radius:4px;" : "";
    return `<div style="display:grid;grid-template-columns:165px 54px 96px 76px 76px 78px 72px 1fr;gap:0.35rem;padding:0.28rem 0.2rem;border-bottom:1px solid rgba(30,41,59,0.45);${hi}">` +
      `<span style="color:${n.pdk === r.pdk ? "var(--cyan)" : "#f8fafc"};font-weight:700">${n.label}</span>` +
      `<span>${n.vdd_v.toFixed(2)}V</span>` +
      `<span>${Math.round(n.die_area_um2).toLocaleString()} &mu;m&sup2;</span>` +
      `<span style="color:var(--emerald)">${n.cpu_fmax_ghz.toFixed(2)} GHz</span>` +
      `<span style="color:var(--amber)">${n.systolic_fmax_ghz.toFixed(2)} GHz</span>` +
      `<span>${n.total_power_mw.toFixed(0)} mW</span>` +
      `<span>${n.peak_ir_drop_mv.toFixed(1)} mV</span>` +
      `<span style="color:var(--violet);font-weight:700">${n.edp_vs_5nm.toFixed(2)}&times;</span></div>`;
  }).join("");
  document.getElementById("socNodeCompareBox").innerHTML = nHdr + nRows;

  const spiceLines = (r.spice_netlist || "").split("\n");
  document.getElementById("socSpiceMeta").textContent = `${spiceLines.length} SPICE lines · ${r.pdk.toUpperCase()} (${r.vdd_nominal_v.toFixed(2)} V)`;
  document.getElementById("socSpicePreview").textContent = spiceLines.slice(0, 28).join("\n") + `\n... (${spiceLines.length} total lines — click "SPICE .cir" to download full ngspice deck)`;

  const hdr = `<div style="display:grid;grid-template-columns:82px 130px 180px 175px 1fr 74px;gap:0.4rem;color:#94a3b8;padding-bottom:0.35rem;border-bottom:1px solid #1e293b;font-weight:700;"><span>ID</span><span>Domain</span><span>Exhaustive SAT / SPICE</span><span>Lean 4 Proof</span><span>5nm Target</span><span>Status</span></div>`;
  const rows = r.proof_matrix.map((p) => `
    <div style="display:grid;grid-template-columns:82px 130px 180px 175px 1fr 74px;gap:0.4rem;padding:0.28rem 0;border-bottom:1px solid rgba(30,41,59,0.45);">
      <span style="color:var(--cyan);font-weight:700">${p.id}</span>
      <span style="color:#f8fafc">${p.domain}</span>
      <span style="color:#cbd5e1">${p.sat_proof}</span>
      <span style="color:var(--violet)">${p.lean_theorem}</span>
      <span style="color:var(--amber)">${p.fmax_5nm}</span>
      <span style="color:var(--emerald);font-weight:700">${p.status}</span>
    </div>
  `).join("");
  document.getElementById("socProofMatrix").innerHTML = hdr + rows;
}
