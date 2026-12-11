// v3.2.0 16th Live Lab Renderer: 1.58-Bit Balanced-Ternary CNTFET/ZVS Accelerator
// & Honest 3-Way Security-vs-Energy TVLA (Binary CMOS vs Sparse-Gated ZVS vs AD_BAL-Full)
import { downloadText } from "./state.js";

function renderTernaryEnergySvg(r) {
  const svg = document.getElementById("plotTernaryPareto");
  if (!svg) return;
  const tiers = r.tiers || [];
  const W = 460, H = 180, padL = 108, padR = 68, padT = 26, padB = 18;
  const barH = 30, gap = 16;
  const maxE = Math.max(...tiers.map((t) => t.total_energy_fj_per_mac), 10);
  // Log-like sqrt compression so both 2,360 fJ INT8 and 77 fJ Sparse ZVS remain clearly legible
  const xLen = (v) => (Math.sqrt(Math.max(0, v)) / Math.sqrt(maxE)) * (W - padL - padR);

  let html = "";
  html += `<text x="${padL}" y="14" fill="#22d3ee" font-size="9" font-family="monospace">■ Compute</text>`;
  html += `<text x="${padL + 74}" y="14" fill="#a78bfa" font-size="9" font-family="monospace">■ SRAM</text>`;
  html += `<text x="${padL + 132}" y="14" fill="#f59e0b" font-size="9" font-family="monospace">■ ZVS Bus</text>`;
  html += `<text x="${padL + 206}" y="14" fill="#34d399" font-size="9" font-family="monospace">■ AD_BAL Shield</text>`;

  const shortNames = ["Binary INT8", "Sparse ZVS", "AD_BAL-Full"];
  tiers.forEach((t, i) => {
    const y = padT + i * (barH + gap);
    const totalW = Math.max(8, xLen(t.total_energy_fj_per_mac));
    const tot = Math.max(1e-6, t.total_energy_fj_per_mac);
    const wC = totalW * (t.compute_mac_fj / tot);
    const wS = totalW * (t.sram_weight_fj / tot);
    const wB = totalW * (t.inter_pe_bus_fj / tot);
    const wSec = totalW * (t.security_overhead_fj / tot);
    const lblCol = t.fips_tvla_pass ? "#34d399" : i === 1 ? "#f59e0b" : "#fb7185";
    html += `<text x="${padL - 8}" y="${y + 19}" fill="${lblCol}" font-size="10" font-weight="bold" font-family="monospace" text-anchor="end">${shortNames[i] || t.id}</text>`;
    html += `<rect x="${padL}" y="${y}" width="${wC.toFixed(1)}" height="${barH}" fill="#22d3ee"/>`;
    html += `<rect x="${(padL + wC).toFixed(1)}" y="${y}" width="${wS.toFixed(1)}" height="${barH}" fill="#a78bfa"/>`;
    html += `<rect x="${(padL + wC + wS).toFixed(1)}" y="${y}" width="${Math.max(1.5, wB).toFixed(1)}" height="${barH}" fill="#f59e0b"/>`;
    if (wSec > 0.4) {
      html += `<rect x="${(padL + wC + wS + wB).toFixed(1)}" y="${y}" width="${wSec.toFixed(1)}" height="${barH}" fill="#34d399"/>`;
    }
    html += `<text x="${(padL + totalW + 6).toFixed(1)}" y="${y + 13}" fill="#f8fafc" font-size="9.5" font-family="monospace">${t.total_energy_fj_per_mac.toFixed(1)} fJ</text>`;
    html += `<text x="${(padL + totalW + 6).toFixed(1)}" y="${y + 25}" fill="${lblCol}" font-size="8.5" font-family="monospace">${t.energy_win_vs_int8_x.toFixed(1)}&times; · ${t.fips_tvla_pass ? "PASS" : "FAIL"}</text>`;
  });

  svg.innerHTML = html;
  document.getElementById("ternaryParetoMeta").textContent =
    `Sparse ${r.sparse_vs_int8_win_x.toFixed(1)}x (FAIL) vs AD_BAL-Full ${r.adbal_vs_int8_win_x.toFixed(1)}x (${r.adbal_security_tax_x.toFixed(2)}x tax)`;
}

function renderTernaryTvlaSvg(r) {
  const svg = document.getElementById("plotTernaryTvla");
  if (!svg) return;
  const tiers = r.tiers || [];
  if (tiers.length < 3) return;
  const [tBin, tSp, tAb] = tiers;
  const W = 460, H = 180, padL = 44, padR = 14, padT = 24, padB = 24;
  const plotW = W - padL - padR, plotH = H - padT - padB;
  const maxAbs = Math.max(12, tBin.max_abs_t, tSp.max_abs_t, tAb.max_abs_t, 6) * 1.1;
  const n = Math.max(2, tSp.t_trace.length);
  const xFor = (i) => padL + (i / (n - 1)) * plotW;
  const yFor = (v) => padT + (0.5 - v / (2 * maxAbs)) * plotH;

  let html = "";
  for (const tick of [-maxAbs, -4.5, 0, 4.5, maxAbs]) {
    const y = yFor(tick);
    const isThr = Math.abs(Math.abs(tick) - 4.5) < 0.1;
    html += `<line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="${isThr ? "#fb7185" : "#1e293b"}" stroke-dasharray="${isThr ? "4 3" : "none"}" stroke-width="${isThr ? "1.3" : "1"}"/>`;
    html += `<text x="${padL - 5}" y="${(y + 3).toFixed(1)}" fill="${isThr ? "#fb7185" : "#64748b"}" font-size="8.5" font-family="monospace" text-anchor="end">${tick.toFixed(1)}</text>`;
  }
  const poly = (arr, col, sw, dash = "") =>
    `<polyline points="${arr.map((v, i) => `${xFor(i).toFixed(1)},${yFor(v).toFixed(1)}`).join(" ")}" fill="none" stroke="${col}" stroke-width="${sw}" ${dash ? `stroke-dasharray="${dash}"` : ""}/>`;

  html += poly(tBin.t_trace, "#94a3b8", 1.6, "4 2");
  html += poly(tSp.t_trace, "#fb7185", 2.2);
  html += poly(tAb.t_trace, tAb.fips_tvla_pass ? "#34d399" : "#f59e0b", 2.6);

  html += `<text x="${padL + 4}" y="13" fill="#94a3b8" font-size="8.8" font-family="monospace">INT8 (|t|=${tBin.max_abs_t.toFixed(1)})</text>`;
  html += `<text x="${padL + 115}" y="13" fill="#fb7185" font-size="8.8" font-family="monospace">Sparse ZVS (|t|=${tSp.max_abs_t.toFixed(1)} FAIL)</text>`;
  html += `<text x="${padL + 275}" y="13" fill="${tAb.fips_tvla_pass ? "#34d399" : "#f59e0b"}" font-size="8.8" font-family="monospace">AD_BAL (|t|=${tAb.max_abs_t.toFixed(2)} ${tAb.fips_tvla_pass ? "PASS" : "FAIL"})</text>`;
  html += `<text x="${W / 2}" y="${H - 6}" fill="#64748b" font-size="8.5" font-family="monospace" text-anchor="middle">4-Phase ZVS Sub-Cycle Power Bin (0..15) · FIPS 140-3 ±4.5 Threshold</text>`;

  svg.innerHTML = html;
  document.getElementById("ternaryTvlaMeta").textContent =
    `${r.tvla_traces.toLocaleString()} Fixed/Random cycles · V_MID drift ${r.vmid_drift_mv.toFixed(0)} mV`;
}

export function renderTernaryResults(r) {
  const tiers = r.tiers || [];
  if (tiers.length < 3) return;
  const [tBin, tSp, tAb] = tiers;

  document.getElementById("ternaryKpiGrid").innerHTML = `
    <div class="kpi-card">
      <div class="kpi-label">Sparse-Gated ZVS Energy</div>
      <div class="kpi-val mono" style="color:var(--amber)">${r.sparse_vs_int8_win_x.toFixed(2)}&times; vs INT8</div>
      <div class="kpi-sub mono">${tSp.total_energy_fj_per_mac.toFixed(1)} fJ/MAC · TVLA |t|=${tSp.max_abs_t.toFixed(1)} (FAIL!)</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">AD_BAL-Full Secure ZVS</div>
      <div class="kpi-val mono" style="color:${tAb.fips_tvla_pass ? "var(--emerald)" : "var(--rose)"}">${r.adbal_vs_int8_win_x.toFixed(2)}&times; vs INT8</div>
      <div class="kpi-sub mono">${tAb.total_energy_fj_per_mac.toFixed(1)} fJ/MAC · ${r.adbal_security_tax_x.toFixed(2)}&times; shield tax</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">AD_BAL-Full FIPS 140-3 TVLA</div>
      <div class="kpi-val mono" style="color:${tAb.fips_tvla_pass ? "var(--emerald)" : "var(--rose)"}">|t| = ${tAb.max_abs_t.toFixed(2)} (${tAb.fips_tvla_pass ? "PASS" : "FAIL"})</div>
      <div class="kpi-sub mono">Limit &lt; 4.5 · Const Rail Weight = 10 Proven</div>
    </div>
    <div class="kpi-card">
      <div class="kpi-label">1,008-Op BitNet Transformer</div>
      <div class="kpi-val mono" style="color:var(--cyan)">${r.transformer_1008op_adbal_pj.toFixed(1)} pJ</div>
      <div class="kpi-sub mono">INT8 ${r.transformer_1008op_int8_pj.toFixed(0)} pJ · Sparse ${r.transformer_1008op_sparse_pj.toFixed(1)} pJ</div>
    </div>
  `;

  document.getElementById("ternaryTableBox").innerHTML = tiers
    .map((t) => {
      const badge = t.fips_tvla_pass
        ? `<span style="color:#34d399;font-weight:700;">PASS</span>`
        : `<span style="color:#fb7185;font-weight:700;">FAIL</span>`;
      return `<div>[${badge}] <strong>${t.label}</strong> &mdash; <strong>${t.total_energy_fj_per_mac.toFixed(2)} fJ/MAC</strong> (${t.energy_win_vs_int8_x.toFixed(2)}&times; vs INT8) · Compute ${t.compute_mac_fj.toFixed(1)} + SRAM ${t.sram_weight_fj.toFixed(1)} + Bus ${t.inter_pe_bus_fj.toFixed(1)} + Shield ${t.security_overhead_fj.toFixed(1)} fJ · Max |t| = <strong>${t.max_abs_t.toFixed(2)}</strong> (${t.verdict})</div>`;
    })
    .join("") +
    `<div style="margin-top:0.4rem;color:#94a3b8;">Formal Invariants: MAC Exact (${r.mac_vectors_verified} vecs) = <strong style="color:#34d399">${r.mac_exact_pass}</strong> · SAT-24 &amp; Lean 4 Sec 25 AD_BAL Const-10 = <strong style="color:#34d399">${r.adbal_const_weight_verified}</strong> · Sparse w=0 Leakage Witness = <strong style="color:#f59e0b">${r.sparse_leak_witness_verified}</strong></div>`;

  renderTernaryEnergySvg(r);
  renderTernaryTvlaSvg(r);

  const pre = document.getElementById("ternarySpiceDeckPreview");
  if (pre) pre.textContent = r.spice_deck || "";
}

export function downloadTernarySpiceDeck(r) {
  if (r?.spice_deck) {
    downloadText("ternary_zvs_3tier.cir", r.spice_deck, "text/plain;charset=utf-8");
  }
}
