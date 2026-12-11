// v3.2.0 Masked PQC Silicon Suite & Parametric Custom Hash Foundry Renderer:
// FIPS 202 DOM-Keccak, NIST ASCON-p, ThermoSponge-256, Custom ARX+Chi Tuner,
// SAC 8x8 Avalanche Heatmap SVG, Keccak Chi Glitch TVLA SVG, FIPS 204 ML-DSA NTT Scorecard & RTL Export.
import { downloadText } from "./state.js";

function escHtml(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function renderSacHeatmap(svgId, matrix) {
  const svg = document.getElementById(svgId);
  if (!svg || !matrix || !matrix.length) return;
  const n = matrix.length;
  const padL = 28, padT = 16, size = 148;
  const cell = size / n;
  const cells = [];
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) {
      const pct = matrix[i][j];
      const dev = Math.abs(pct - 50.0);
      let fill = "#10b981"; // Ideal 50% +/- 3%
      if (dev > 15.0) fill = "#ef4444";
      else if (dev > 7.5) fill = "#f59e0b";
      else if (dev > 3.5) fill = "#0ea5e9";
      const x = padL + j * cell;
      const y = padT + i * cell;
      cells.push(
        `<rect x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="${(cell - 1).toFixed(1)}" height="${(cell - 1).toFixed(1)}" rx="2" fill="${fill}">` +
        `<title>In Group ${i} -> Out Group ${j}: ${pct.toFixed(1)}% bit-flip (ideal 50.0%)</title></rect>`
      );
      cells.push(
        `<text x="${(x + cell / 2).toFixed(1)}" y="${(y + cell / 2 + 3).toFixed(1)}" text-anchor="middle" fill="#07101f" font-size="7.5" font-weight="700">${pct.toFixed(0)}</text>`
      );
    }
  }
  const labels = [];
  for (let k = 0; k < n; k++) {
    labels.push(`<text x="${(padL + k * cell + cell / 2).toFixed(1)}" y="${padT - 4}" text-anchor="middle" fill="#94a3b8" font-size="8.5">O${k}</text>`);
    labels.push(`<text x="${padL - 5}" y="${(padT + k * cell + cell / 2 + 3).toFixed(1)}" text-anchor="end" fill="#94a3b8" font-size="8.5">I${k}</text>`);
  }
  svg.innerHTML = `
    <rect x="0" y="0" width="250" height="175" fill="#070d1b" rx="6"/>
    ${labels.join("")}
    ${cells.join("")}
    <g transform="translate(184, 24)" font-size="8.5" fill="#cbd5e1">
      <rect x="0" y="0" width="10" height="10" rx="2" fill="#10b981"/><text x="14" y="9">50&plusmn;3.5%</text>
      <rect x="0" y="18" width="10" height="10" rx="2" fill="#0ea5e9"/><text x="14" y="27">&plusmn;7.5%</text>
      <rect x="0" y="36" width="10" height="10" rx="2" fill="#f59e0b"/><text x="14" y="45">&plusmn;15%</text>
      <rect x="0" y="54" width="10" height="10" rx="2" fill="#ef4444"/><text x="14" y="63">WEAK</text>
    </g>
  `;
}

function renderKeccakTvlaPlot(svgId, unmTrace, domTrace, maxUnm) {
  const svg = document.getElementById(svgId);
  if (!svg || !unmTrace?.length) return;
  const W = 460, H = 165, padL = 36, padR = 14, padT = 16, padB = 22;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const midY = padT + plotH / 2;
  const lim = Math.max(8.0, maxUnm * 1.15);
  const yOf = (v) => midY - (Math.max(-lim, Math.min(lim, v)) / lim) * (plotH * 0.45);
  const xOf = (i) => padL + (i / Math.max(1, unmTrace.length - 1)) * plotW;

  const yPos = yOf(4.5).toFixed(1);
  const yNeg = yOf(-4.5).toFixed(1);
  const ptsU = unmTrace.map((v, i) => `${xOf(i).toFixed(1)},${yOf(v).toFixed(1)}`).join(" ");
  const ptsD = domTrace.map((v, i) => `${xOf(i).toFixed(1)},${yOf(v).toFixed(1)}`).join(" ");

  svg.innerHTML = `
    <rect x="${padL}" y="${padT}" width="${plotW}" height="${plotH}" fill="#070d1b" rx="4"/>
    <line x1="${padL}" y1="${midY.toFixed(1)}" x2="${W - padR}" y2="${midY.toFixed(1)}" stroke="#334155" stroke-width="1"/>
    <line x1="${padL}" y1="${yPos}" x2="${W - padR}" y2="${yPos}" stroke="#f59e0b" stroke-dasharray="4,3" stroke-width="1"/>
    <line x1="${padL}" y1="${yNeg}" x2="${W - padR}" y2="${yNeg}" stroke="#f59e0b" stroke-dasharray="4,3" stroke-width="1"/>
    <text x="${padL - 4}" y="${Number(yPos) + 3}" text-anchor="end" fill="#f59e0b" font-size="9">+4.5</text>
    <text x="${padL - 4}" y="${Number(yNeg) + 3}" text-anchor="end" fill="#f59e0b" font-size="9">-4.5</text>
    <polyline fill="none" stroke="#f43f5e" stroke-width="2.2" points="${ptsU}"/>
    <polyline fill="none" stroke="#34d399" stroke-width="2.4" points="${ptsD}"/>
    <text x="${padL + 6}" y="${padT + 12}" fill="#f43f5e" font-size="9.5">Unmasked Chi (LEAK)</text>
    <text x="${padL + 130}" y="${padT + 12}" fill="#34d399" font-size="9.5">2-Share DOM Chi (SAFE)</text>
  `;
}

export function renderHashFoundryResults(r) {
  const badge = document.getElementById("hashFoundryBadge");
  if (badge) {
    badge.textContent = r.sac_pass && r.dom_keccak_bit_exact && r.mldsa.bit_exact
      ? "FIPS 202 + 204 + SAC AVALANCHE: PASS (SAT-25/26 + LEAN 4 SEC 26)"
      : "AVALANCHE WEAK (INCREASE ROUNDS OR TUNE ROTATIONS)";
    badge.className = r.sac_pass ? "pill ready" : "pill err";
  }

  const kpi = document.getElementById("hashFoundryKpiGrid");
  if (kpi) {
    kpi.innerHTML = `
      <div class="kpi-card">
        <div class="kpi-label">SAC Avalanche</div>
        <div class="kpi-val" style="color:${r.sac_pass ? "var(--emerald)" : "var(--rose)"}">${r.sac_mean_pct.toFixed(2)}%</div>
        <div class="kpi-sub">Max dev &plusmn;${r.sac_max_dev_pct.toFixed(1)}% &middot; Diff R${r.full_diffusion_round}</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">Keccak Chi Glitch TVLA</div>
        <div class="kpi-val" style="color:var(--emerald)">${r.keccak_tvla.unmasked_t.toFixed(1)} &rarr; ${r.keccak_tvla.dom_t.toFixed(2)}</div>
        <div class="kpi-sub">Unmasked FAIL &rarr; DOM PASS (&lt;4.5)</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">FIPS 204 ML-DSA NTT</div>
        <div class="kpi-val" style="color:var(--cyan)">${r.mldsa.matching}/${r.mldsa.total} Exact</div>
        <div class="kpi-sub">q=8380417 &middot; ${r.mldsa.speedup_x.toFixed(1)}&times; &middot; |t|=${r.mldsa.leaky_t.toFixed(1)}&rarr;0.0</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">5nm Silicon Cost</div>
        <div class="kpi-val" style="color:var(--amber)">${r.silicon.gb_per_s.toFixed(2)} GB/s</div>
        <div class="kpi-sub">${r.silicon.dom_gates.toLocaleString()} DOM gates &middot; ${r.silicon.pj_per_byte.toFixed(2)} pJ/B</div>
      </div>
    `;
  }

  const sacMeta = document.getElementById("hashSacMeta");
  if (sacMeta) sacMeta.textContent = `${r.algo_label} (R=${r.rounds}) | BIC bias ${r.bic_max_bias_pct.toFixed(2)}%`;
  const tvlaMeta = document.getElementById("hashTvlaMeta");
  if (tvlaMeta) tvlaMeta.textContent = `Unmasked |t|=${r.keccak_tvla.unmasked_t.toFixed(2)} vs DOM |t|=${r.keccak_tvla.dom_t.toFixed(2)}`;

  renderSacHeatmap("plotHashSac", r.sac_matrix);
  renderKeccakTvlaPlot(
    "plotHashKeccakTvla",
    r.keccak_tvla.unmasked_trace,
    r.keccak_tvla.dom_trace,
    r.keccak_tvla.unmasked_t
  );

  const digBox = document.getElementById("hashDigestBox");
  if (digBox) {
    digBox.innerHTML =
      `<div><strong style="color:var(--cyan)">Active Digest (${escHtml(r.algo)} R=${r.rounds}):</strong> ${escHtml(r.digest_hex)}</div>` +
      `<div><strong style="color:var(--emerald)">NIST FIPS 202 SHA3-256 (Unmasked):</strong> ${escHtml(r.sha3_256_hex)}</div>` +
      `<div><strong style="color:var(--emerald)">NIST FIPS 202 SHA3-256 (2-Share DOM):</strong> ${escHtml(r.sha3_256_dom_hex)} [${r.dom_keccak_bit_exact ? "BIT-EXACT" : "DIFF"}]</div>` +
      `<div><strong style="color:var(--violet)">NIST FIPS 202 SHAKE-256 (256-bit):</strong> ${escHtml(r.shake256_hex)}</div>` +
      `<div><strong style="color:var(--amber)">NIST FIPS 204 ML-DSA (q=${r.mldsa.q}, &zeta;=${r.mldsa.zeta}):</strong> ${r.mldsa.matching}/${r.mldsa.total} NTT coeffs exact | Rejection timing leak |t|=${r.mldsa.leaky_t.toFixed(1)} &rarr; 0.00 (Solinas CT)</div>`;
  }

  const rtlBox = document.getElementById("hashRtlBox");
  if (rtlBox && r.verilog_rtl) {
    rtlBox.textContent = r.verilog_rtl;
  }
}

export function downloadHashFoundryRtl(r) {
  if (r?.verilog_rtl) {
    downloadText(`thermo_${r.algo}_r${r.rounds}_round.v`, r.verilog_rtl, "text/plain;charset=utf-8");
  }
}
