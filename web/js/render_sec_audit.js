// v3.1.0 Hardware Security Verification SDK Renderer:
// 1st + 2nd-Order Bivariate VCD TVLA Heatmap, Combined DOM+TMR Fault Injection Scorecard,
// Live SARIF v2.1.0 / HTML Certificate / JSON Downloads & Copyable GitHub Action YAML.
import { downloadText } from "./state.js";

function escHtml(s) {
  return String(s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function renderT1Plot(svgId, tTrace, maxAbsT, pass) {
  const svg = document.getElementById(svgId);
  if (!svg || !tTrace || !tTrace.length) return;
  const W = 460, H = 165, padL = 36, padR = 14, padT = 16, padB = 22;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const midY = padT + plotH / 2;
  const lim = Math.max(6.0, maxAbsT * 1.15);
  const yOf = (v) => midY - (Math.max(-lim, Math.min(lim, v)) / lim) * (plotH * 0.45);
  const xOf = (i) => padL + (i / Math.max(1, tTrace.length - 1)) * plotW;

  const yPos = yOf(4.5).toFixed(1);
  const yNeg = yOf(-4.5).toFixed(1);
  const pts = tTrace.map((v, i) => `${xOf(i).toFixed(1)},${yOf(v).toFixed(1)}`).join(" ");
  const color = pass ? "#34d399" : "#f43f5e";

  svg.innerHTML = `
    <rect x="${padL}" y="${padT}" width="${plotW}" height="${plotH}" fill="#070d1b" rx="4"/>
    <line x1="${padL}" y1="${midY.toFixed(1)}" x2="${W - padR}" y2="${midY.toFixed(1)}" stroke="#334155" stroke-width="1"/>
    <line x1="${padL}" y1="${yPos}" x2="${W - padR}" y2="${yPos}" stroke="#f59e0b" stroke-dasharray="4,3" stroke-width="1"/>
    <line x1="${padL}" y1="${yNeg}" x2="${W - padR}" y2="${yNeg}" stroke="#f59e0b" stroke-dasharray="4,3" stroke-width="1"/>
    <text x="${padL - 4}" y="${Number(yPos) + 3}" text-anchor="end" fill="#f59e0b" font-size="9">+4.5</text>
    <text x="${padL - 4}" y="${Number(yNeg) + 3}" text-anchor="end" fill="#f59e0b" font-size="9">-4.5</text>
    <polyline fill="none" stroke="${color}" stroke-width="2.4" points="${pts}"/>
    ${tTrace.map((v, i) => `<circle cx="${xOf(i).toFixed(1)}" cy="${yOf(v).toFixed(1)}" r="3" fill="${color}"><title>Bin ${i}: t1=${v.toFixed(2)}</title></circle>`).join("")}
    <text x="${padL}" y="${H - 5}" fill="#94a3b8" font-size="9">Sub-Cycle Bin 0</text>
    <text x="${W - padR}" y="${H - 5}" text-anchor="end" fill="#94a3b8" font-size="9">Bin ${tTrace.length - 1}</text>
  `;
}

function renderBivariateHeatmap(svgId, matrix) {
  const svg = document.getElementById(svgId);
  if (!svg || !matrix || !matrix.length) return;
  const n = matrix.length;
  const padL = 28, padT = 16, size = 148;
  const cell = size / n;
  const cells = [];

  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) {
      const val = Math.abs(matrix[i][j]);
      let fill = "#1e293b";
      if (val >= 10.0) fill = "#ef4444";
      else if (val >= 4.5) fill = "#f59e0b";
      else if (val >= 2.5) fill = "#0ea5e9";
      else if (val >= 1.2) fill = "#1e3a5f";
      const x = padL + j * cell;
      const y = padT + i * cell;
      cells.push(
        `<rect x="${x.toFixed(1)}" y="${y.toFixed(1)}" width="${(cell - 1).toFixed(1)}" height="${(cell - 1).toFixed(1)}" rx="2" fill="${fill}">` +
        `<title>Pair (Bin ${i}, Bin ${j}): |t2| = ${val.toFixed(2)}</title></rect>`
      );
      if (val >= 4.5) {
        cells.push(
          `<text x="${(x + cell / 2).toFixed(1)}" y="${(y + cell / 2 + 3).toFixed(1)}" text-anchor="middle" fill="#fff" font-size="8.5" font-weight="700">${val.toFixed(0)}</text>`
        );
      }
    }
  }
  const labels = [];
  for (let k = 0; k < n; k++) {
    labels.push(`<text x="${(padL + k * cell + cell / 2).toFixed(1)}" y="${padT - 4}" text-anchor="middle" fill="#94a3b8" font-size="8.5">B${k}</text>`);
    labels.push(`<text x="${padL - 5}" y="${(padT + k * cell + cell / 2 + 3).toFixed(1)}" text-anchor="end" fill="#94a3b8" font-size="8.5">B${k}</text>`);
  }

  svg.innerHTML = `
    <rect x="0" y="0" width="240" height="175" fill="#070d1b" rx="6"/>
    ${labels.join("")}
    ${cells.join("")}
    <g transform="translate(184, 24)" font-size="8.5" fill="#cbd5e1">
      <rect x="0" y="0" width="10" height="10" rx="2" fill="#ef4444"/><text x="14" y="9">&ge;10 LEAK</text>
      <rect x="0" y="18" width="10" height="10" rx="2" fill="#f59e0b"/><text x="14" y="27">&ge;4.5 FAIL</text>
      <rect x="0" y="36" width="10" height="10" rx="2" fill="#0ea5e9"/><text x="14" y="45">2.5-4.5</text>
      <rect x="0" y="54" width="10" height="10" rx="2" fill="#1e293b"/><text x="14" y="63">&lt;2.5 SAFE</text>
    </g>
  `;
}

export function renderSecAuditResults(r) {
  const badge = document.getElementById("secAuditBadge");
  if (badge) {
    badge.textContent = r.overall_pass
      ? "FIPS 140-3 / ISO 17825: PASS (SAT-23 + LEAN 4 SEC 24)"
      : "FIPS 140-3 GATE: LEAKAGE DETECTED (ACTIONABLE SARIF)";
    badge.className = r.overall_pass ? "pill ready" : "pill err";
  }

  const kpi = document.getElementById("secAuditKpiGrid");
  if (kpi) {
    kpi.innerHTML = `
      <div class="kpi-card">
        <div class="kpi-label">1st-Order Glitch TVLA</div>
        <div class="kpi-val" style="color:${r.tvla1.fips_pass ? "var(--emerald)" : "var(--rose)"}">|t1| = ${r.tvla1.max_abs_t.toFixed(2)}</div>
        <div class="kpi-sub">${r.tvla1.fips_pass ? "PASS (&lt; 4.5)" : "FAIL (&ge; 4.5)"} &middot; bin ${r.tvla1.peak_bin}</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">2nd-Order Bivariate TVLA</div>
        <div class="kpi-val" style="color:${r.tvla2.fips_order2_pass ? "var(--emerald)" : "var(--rose)"}">|t2| = ${r.tvla2.max_abs_t2_biv.toFixed(2)}</div>
        <div class="kpi-sub">${r.tvla2.fips_order2_pass ? "PASS (&lt; 4.5)" : "FAIL @ (" + r.tvla2.peak_pair[0] + "," + r.tvla2.peak_pair[1] + ")"} &middot; uni ${r.tvla2.max_abs_t2_uni.toFixed(2)}</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">Hardened DOM+TMR FI</div>
        <div class="kpi-val" style="color:var(--emerald)">${r.fi_hardened.sdc_pct.toFixed(1)}% SDC</div>
        <div class="kpi-sub">${r.fi_hardened.fdr_pct.toFixed(1)}% FDR (${r.fi_hardened.alarms}/${r.fi_hardened.faults} alarms)</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">HMAC-SHA256 Seal</div>
        <div class="kpi-val mono" style="font-size:0.86rem;color:var(--cyan)">${r.hmac_sha256_seal.slice(0, 14)}&hellip;</div>
        <div class="kpi-sub">SARIF v2.1.0 &middot; ${r.findings_count} findings</div>
      </div>
    `;
  }

  const t1Meta = document.getElementById("secAuditT1Meta");
  if (t1Meta) t1Meta.textContent = `${r.target} | max |t1| = ${r.tvla1.max_abs_t.toFixed(2)}`;
  const t2Meta = document.getElementById("secAuditT2Meta");
  if (t2Meta) t2Meta.textContent = `Peak pair (${r.tvla2.peak_pair[0]}, ${r.tvla2.peak_pair[1]}) | |t2| = ${r.tvla2.max_abs_t2_biv.toFixed(2)}`;

  renderT1Plot("plotSecAuditT1", r.tvla1.t_trace, r.tvla1.max_abs_t, r.tvla1.fips_pass);
  renderBivariateHeatmap("plotSecAuditHeatmap", r.tvla2.biv_matrix);

  const tierTbl = document.getElementById("secAuditTierTable");
  if (tierTbl && r.tiers) {
    tierTbl.innerHTML = r.tiers.map((t) => {
      const c1 = t.order1_pass ? "var(--emerald)" : "var(--rose)";
      const c2 = t.order2_pass ? "var(--emerald)" : "var(--rose)";
      return `<div style="display:grid;grid-template-columns:2.2fr 0.9fr 0.9fr 1fr;gap:0.4rem;padding:0.28rem 0;border-bottom:1px solid rgba(148,163,184,0.12);">
        <span>${escHtml(t.label)}</span>
        <span style="color:${c1};font-weight:700;">|t1|=${t.max_abs_t1.toFixed(2)} ${t.order1_pass ? "PASS" : "FAIL"}</span>
        <span style="color:${c2};font-weight:700;">|t2|=${t.max_abs_t2_biv.toFixed(2)} ${t.order2_pass ? "PASS" : "FAIL"}</span>
        <span style="color:var(--text-secondary);">glitches=${t.glitch_toggles}</span>
      </div>`;
    }).join("");
  }

  const fiTbl = document.getElementById("secAuditFiTable");
  if (fiTbl) {
    const rows = [r.fi_unshielded, r.fi_hardened];
    fiTbl.innerHTML = rows.map((f) => {
      const col = f.pass ? "var(--emerald)" : "var(--rose)";
      return `<div style="display:grid;grid-template-columns:2fr 0.8fr 1fr 1fr 0.7fr;gap:0.4rem;padding:0.28rem 0;border-bottom:1px solid rgba(148,163,184,0.12);">
        <span>${escHtml(f.design)}</span>
        <span>${f.faults} FI</span>
        <span style="color:${f.sdc === 0 ? "var(--emerald)" : "var(--rose)"};font-weight:700;">SDC ${f.sdc} (${f.sdc_pct.toFixed(1)}%)</span>
        <span style="color:${f.fdr_pct >= 99.9 ? "var(--emerald)" : "var(--amber)"};">FDR ${f.fdr_pct.toFixed(1)}%</span>
        <span style="color:${col};font-weight:700;">${f.pass ? "PASS" : "FAIL"}</span>
      </div>`;
    }).join("");
  }

  const sarifBox = document.getElementById("secAuditSarifBox");
  if (sarifBox && r.sarif_text) {
    try {
      sarifBox.textContent = JSON.stringify(JSON.parse(r.sarif_text), null, 2);
    } catch (_) {
      sarifBox.textContent = r.sarif_text;
    }
  }
}

export function downloadSecAuditSarif(r) {
  if (r?.sarif_text) {
    downloadText("thermo_sec_audit.sarif", r.sarif_text, "application/sarif+json;charset=utf-8");
  }
}

export function downloadSecAuditHtml(r) {
  if (r?.html_text) {
    downloadText("thermo_sec_audit_certificate.html", r.html_text, "text/html;charset=utf-8");
  }
}

export const GITHUB_ACTION_YAML_SNIPPET = `- name: Run thermo_sim Hardware Security Audit Gate
  uses: Blobicue/thermo_sim@v3.4.0
  with:
    vcd: build/gate_sim.vcd
    labels: build/tvla_labels.txt
    scope: u_dom
    tvla-order: '2'
    rtl: rtl/dom_tmr_sec_and.v
    upload-sarif: 'true'`;
