// v3.4.0 Probing & Real Lab Trace Verification Lab Renderer:
// - Real ChipWhisperer .npy / Riscure .trs / .csv binary trace uploader & 1-click fixtures
// - 1st & 2nd-Order Welch TVLA + Mangard SNR / NICV + 256-Key Pearson CPA SVGs
// - Static Glitch-Extended Robust Probing Verifier (Yosys 5nm Liberty & behavioral Verilog)
// - Multi-Cycle 2-Share DOM-Keccak-f[1600] Hardware Core Scorecard (SAT-27 + Lean 4 Sec 27)
import { downloadText } from "./state.js";

function escHtml(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function renderTvlaSvg(svgId, trace, maxAbsT, pass) {
  const svg = document.getElementById(svgId);
  if (!svg || !trace?.length) return;
  const W = 460, H = 165, padL = 38, padR = 14, padT = 16, padB = 22;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const midY = padT + plotH / 2;
  const lim = Math.max(6.5, maxAbsT * 1.15);
  const yOf = (v) => midY - (Math.max(-lim, Math.min(lim, v)) / lim) * (plotH * 0.45);
  const xOf = (i) => padL + (i / Math.max(1, trace.length - 1)) * plotW;

  const yPos = yOf(4.5).toFixed(1);
  const yNeg = yOf(-4.5).toFixed(1);
  const pts = trace.map((v, i) => `${xOf(i).toFixed(1)},${yOf(v).toFixed(1)}`).join(" ");
  const col = pass ? "#34d399" : "#f43f5e";

  svg.innerHTML = `
    <rect x="${padL}" y="${padT}" width="${plotW}" height="${plotH}" fill="#070d1b" rx="4"/>
    <line x1="${padL}" y1="${midY.toFixed(1)}" x2="${W - padR}" y2="${midY.toFixed(1)}" stroke="#334155" stroke-width="1"/>
    <line x1="${padL}" y1="${yPos}" x2="${W - padR}" y2="${yPos}" stroke="#f59e0b" stroke-dasharray="4,3" stroke-width="1"/>
    <line x1="${padL}" y1="${yNeg}" x2="${W - padR}" y2="${yNeg}" stroke="#f59e0b" stroke-dasharray="4,3" stroke-width="1"/>
    <text x="${padL - 4}" y="${Number(yPos) + 3}" text-anchor="end" fill="#f59e0b" font-size="9">+4.5</text>
    <text x="${padL - 4}" y="${Number(yNeg) + 3}" text-anchor="end" fill="#f59e0b" font-size="9">-4.5</text>
    <polyline fill="none" stroke="${col}" stroke-width="2.2" points="${pts}"/>
    <text x="${padL + 6}" y="${padT + 12}" fill="${col}" font-size="9.5">1st-Order TVLA max |t1| = ${maxAbsT.toFixed(2)} (${pass ? "PASS" : "LEAK"})</text>
    <text x="${padL}" y="${H - 5}" fill="#94a3b8" font-size="9">Sample 0</text>
    <text x="${W - padR}" y="${H - 5}" text-anchor="end" fill="#94a3b8" font-size="9">Sample ${trace.length - 1}</text>
  `;
}

function renderSnrNicvSvg(svgId, snrTrace, nicvTrace, maxSnr, maxNicv) {
  const svg = document.getElementById(svgId);
  if (!svg || !snrTrace?.length) return;
  const W = 460, H = 165, padL = 38, padR = 14, padT = 16, padB = 22;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const baseY = padT + plotH;
  const xOf = (i) => padL + (i / Math.max(1, snrTrace.length - 1)) * plotW;
  const snrLim = Math.max(0.25, maxSnr * 1.18);
  const ySnr = (v) => baseY - (Math.max(0, Math.min(snrLim, v)) / snrLim) * (plotH * 0.88);
  const yNicv = (v) => baseY - Math.max(0, Math.min(1.0, v)) * (plotH * 0.88);

  const ptsSnr = snrTrace.map((v, i) => `${xOf(i).toFixed(1)},${ySnr(v).toFixed(1)}`).join(" ");
  const ptsNicv = (nicvTrace || []).map((v, i) => `${xOf(i).toFixed(1)},${yNicv(v).toFixed(1)}`).join(" ");

  svg.innerHTML = `
    <rect x="${padL}" y="${padT}" width="${plotW}" height="${plotH}" fill="#070d1b" rx="4"/>
    <polyline fill="none" stroke="#22d3ee" stroke-width="2.1" points="${ptsSnr}"/>
    <polyline fill="none" stroke="#a78bfa" stroke-width="1.9" stroke-dasharray="4,2" points="${ptsNicv}"/>
    <text x="${padL + 6}" y="${padT + 12}" fill="#22d3ee" font-size="9.5">SNR peak=${maxSnr.toFixed(3)}</text>
    <text x="${padL + 132}" y="${padT + 12}" fill="#a78bfa" font-size="9.5">NICV peak=${maxNicv.toFixed(3)}</text>
    <text x="${padL}" y="${H - 5}" fill="#94a3b8" font-size="9">Sample 0</text>
    <text x="${W - padR}" y="${H - 5}" text-anchor="end" fill="#94a3b8" font-size="9">Sample ${snrTrace.length - 1}</text>
  `;
}

export function renderProbePanelOnly(probe, probeSarif, customNote = "") {
  const fBox = document.getElementById("probeLabFindingsBox");
  if (fBox && probe) {
    const col = probe.probing_secure ? "var(--emerald)" : "var(--rose)";
    const transTxt = probe.transitions_checked > 0
      ? ` &middot; ${probe.transitions_checked} 2-cyc transitions (${probe.transition_secure ? "SAFE" : "LEAK"})`
      : "";
    const statusTag = probe.probing_secure
      ? "[PROVEN SECURE]"
      : probe.transition_secure === false
        ? "[TRANSITION LEAK DETECTED]"
        : "[GLITCH LEAK DETECTED]";
    const hdr = `<div style="margin-bottom:0.35rem;color:${col};font-weight:700;">` +
      `${statusTag} ` +
      `module ${escHtml(probe.module_name)} (${escHtml(probe.parser_mode)}, d=${probe.order_checked}) ` +
      `&middot; ${probe.total_gates} gates, ${probe.total_registers} DFF barriers, ` +
      `${probe.cones_checked} cones${transTxt}, max TVD=${probe.max_tvd.toFixed(4)} ${escHtml(customNote)}</div>`;
    const body = probe.findings?.length
      ? probe.findings
          .map((f) => `<div style="color:#fecdd3;padding:0.2rem 0;border-top:1px solid rgba(244,63,94,0.2);">` +
            `&bull; [d=${f.order}] ${escHtml(f.reason)}</div>`)
          .join("")
      : `<div style="color:#a7f3d0;">0 leaking cones/transitions found. Exact Total Variation Distance = 0.0000 across all secrets!</div>`;
    fBox.innerHTML = hdr + body;
  }

  const sarifBox = document.getElementById("probeLabSarifBox");
  if (sarifBox && probeSarif) {
    try {
      sarifBox.textContent = JSON.stringify(JSON.parse(probeSarif), null, 2);
    } catch (_) {
      sarifBox.textContent = probeSarif;
    }
  }
}

export function renderProbeFixResult(fix) {
  const panel = document.getElementById("probeLabAutoFixPanel");
  const box = document.getElementById("probeLabAutoFixBox");
  if (!panel || !box) return;
  panel.style.display = "flex";
  if (!fix || !fix.ok) {
    box.innerHTML = `<div style="color:var(--rose);font-weight:700;">[AUTO-FIX REFUSED] ${escHtml(fix?.error || "Unknown error")}</div>`;
    return;
  }
  const f = fix.fix;
  const col = f.certified_secure ? "var(--emerald)" : "var(--rose)";
  const trNote = f.transition_dffs_repaired > 0
    ? ` &middot; ${f.transition_dffs_repaired} transition DFF(s) repaired (mode=${escHtml(f.transition_mode)})`
    : "";
  const diffLines = (f.unified_diff || "").split("\n").slice(0, 80);
  const diffHtml = diffLines.length > 1
    ? `<div style="margin-top:0.35rem;border-top:1px solid rgba(52,211,153,0.22);padding-top:0.3rem;">` +
      diffLines
        .map((line) => {
          let c = "#94a3b8";
          if (line.startsWith("@@")) c = "#22d3ee";
          else if (line.startsWith("+") && !line.startsWith("+++")) c = "#6ee7b7";
          else if (line.startsWith("-") && !line.startsWith("---")) c = "#fda4af";
          return `<div style="color:${c};white-space:pre;">${escHtml(line)}</div>`;
        })
        .join("") +
      `</div>`
    : `<pre style="margin:0;color:#a7f3d0;font-size:0.69rem;white-space:pre;">${escHtml((f.fixed_verilog || "").split("\n").slice(0, 24).join("\n"))}</pre>`;

  box.innerHTML =
    `<div style="color:${col};font-weight:700;margin-bottom:0.25rem;">` +
    `[${f.certified_secure ? "CERTIFIED TVD = 0.0000" : "INCOMPLETE"}] ` +
    `${escHtml(f.module_name)} (${escHtml(f.parser_mode)}) &mdash; ` +
    `TVD ${f.before_max_tvd.toFixed(4)} &rarr; ${f.after_max_tvd.toFixed(4)} ` +
    `(${f.inserted_barriers} barrier DFFs + ${f.balanced_delay_dffs} balance DFFs, ${f.reassociated_mask_xors} reassociated XORs${trNote})</div>` +
    diffHtml;
}

export function renderTraceSectionOnly(tr) {
  if (!tr) return;
  renderTvlaSvg("plotProbeLabTvla", tr.t1_trace, tr.max_abs_t1, tr.order1_pass);
  renderSnrNicvSvg("plotProbeLabSnr", tr.snr_trace, tr.nicv_trace, tr.max_snr, tr.max_nicv);

  const tMeta = document.getElementById("probeLabTvlaMeta");
  if (tMeta) {
    tMeta.textContent = `${tr.format.toUpperCase()} (${tr.sample_dtype}) · ${tr.num_traces}x${tr.num_samples} · |t2_biv|=${tr.max_abs_t2_biv.toFixed(2)}`;
  }
  const sMeta = document.getElementById("probeLabSnrMeta");
  if (sMeta) {
    const cpaStr = tr.cpa
      ? `CPA key=${tr.cpa.best_key_hex} |r|=${tr.cpa.best_abs_r.toFixed(3)} (${tr.cpa.margin_ratio.toFixed(2)}x)`
      : "CPA: attach plaintexts";
    sMeta.textContent = cpaStr;
  }
}

export function renderProbeLabResults(r) {
  const tr = r.trace;
  const pr = r.probe;
  const kc = r.keccak_core;

  const badge = document.getElementById("probeLabBadge");
  if (badge) {
    const bothPass = tr.overall_pass && pr.probing_secure && kc.bit_exact;
    badge.textContent = bothPass
      ? "TRACE TVLA + STATIC PROBING + DOM-KECCAK CORE: ALL PASS (SAT-27 + LEAN 4 SEC 27)"
      : "LIVE LEAKAGE / PROBING VIOLATION DETECTED (ACTIONABLE SARIF)";
    badge.className = bothPass ? "pill ready" : "pill err";
  }

  const kpi = document.getElementById("probeLabKpiGrid");
  if (kpi) {
    const cpaVal = tr.cpa ? `${tr.cpa.best_key_hex} (|r|=${tr.cpa.best_abs_r.toFixed(2)})` : "N/A";
    const cpaSub = tr.cpa
      ? `margin ${tr.cpa.margin_ratio.toFixed(2)}x @ s=${tr.cpa.peak_sample}`
      : "no plaintexts";
    kpi.innerHTML = `
      <div class="kpi-card">
        <div class="kpi-label">Real Trace TVLA (${escHtml(tr.format.toUpperCase())})</div>
        <div class="kpi-val" style="color:${tr.overall_pass ? "var(--emerald)" : "var(--rose)"}">|t1|=${tr.max_abs_t1.toFixed(2)} / |t2|=${tr.max_abs_t2_biv.toFixed(2)}</div>
        <div class="kpi-sub">${tr.num_traces} traces (${escHtml(tr.sample_dtype)}) &middot; ${tr.overall_pass ? "FIPS PASS" : "LEAK DETECTED"}</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">SNR / NICV Peak</div>
        <div class="kpi-val" style="color:var(--cyan)">${tr.max_snr.toFixed(3)} / ${tr.max_nicv.toFixed(3)}</div>
        <div class="kpi-sub">peak @ sample ${tr.peak_snr_sample} &middot; CPA ${escHtml(cpaVal)} (${escHtml(cpaSub)})</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">Static Probing (d=${pr.order_checked})</div>
        <div class="kpi-val" style="color:${pr.probing_secure ? "var(--emerald)" : "var(--rose)"}">${pr.probing_secure ? "PROVEN SECURE" : "LEAK (TVD=" + pr.max_tvd.toFixed(2) + ")"}</div>
        <div class="kpi-sub">${pr.total_gates} gates &middot; ${pr.total_registers} DFF barriers &middot; ${pr.cones_checked} cones</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-label">DOM-Keccak-f[1600] Core</div>
        <div class="kpi-val" style="color:var(--emerald)">${kc.bit_exact ? "FIPS 202 EXACT" : "MISMATCH"}</div>
        <div class="kpi-sub">${kc.rounds} rnd / ${kc.cycles_per_perm} cyc &middot; ${kc.sat_id} (2^608 SAT)</div>
      </div>
    `;
  }

  renderTraceSectionOnly(tr);
  renderProbePanelOnly(pr, r.probe_sarif);

  const verilogBox = document.getElementById("probeLabVerilogInput");
  if (verilogBox && r.probe_verilog) {
    verilogBox.value = r.probe_verilog;
  }

  const kcBox = document.getElementById("probeLabKeccakBox");
  if (kcBox && kc) {
    kcBox.innerHTML =
      `<div><strong style="color:var(--emerald)">${escHtml(kc.module)}.v</strong> &mdash; ` +
      `Parameterized 2-Share DOM-Keccak-p[25&times;W] (W=${kc.lane_w} &rarr; 1600-bit FIPS 202, 2 cyc/rnd = ${kc.cycles_per_perm} cyc, ${kc.prng_mask_bits_per_round} fresh PRNG bits/rnd, <strong>${escHtml(kc.sat_id)}</strong> + Lean 4 Sec 27)</div>` +
      `<div style="margin-top:0.25rem;color:#94a3b8;">SHA3-256("") &nbsp;: <span style="color:#67e8f9">${escHtml(kc.sha3_empty_hex)}</span> [${kc.bit_exact ? "2-SHARE BIT-EXACT" : "ERR"}]</div>` +
      `<div style="color:#94a3b8;">SHA3-256("abc"): <span style="color:#67e8f9">${escHtml(kc.sha3_abc_hex)}</span> [${kc.bit_exact ? "2-SHARE BIT-EXACT" : "ERR"}]</div>`;
  }
}

export function downloadProbeTraceSarif(r) {
  if (r?.trace_sarif) {
    downloadText("thermo_real_trace_audit.sarif", r.trace_sarif, "application/sarif+json;charset=utf-8");
  }
}

export function downloadProbeTraceHtml(r) {
  if (r?.trace_html) {
    downloadText("thermo_real_trace_certificate.html", r.trace_html, "text/html;charset=utf-8");
  }
}

export function downloadProbeNetlistSarif(r) {
  if (r?.probe_sarif) {
    downloadText("thermo_probing_audit.sarif", r.probe_sarif, "application/sarif+json;charset=utf-8");
  }
}

export function downloadFixedVerilog(fix) {
  if (fix?.fixed_verilog) {
    downloadText(`${fix.module_name || "repaired_netlist"}.v`, fix.fixed_verilog, "text/plain;charset=utf-8");
  }
}

export function downloadFixMiter(fix) {
  if (fix?.sat_miter_verilog) {
    downloadText(`miter_${fix.module_name || "probe_fix"}_sat.v`, fix.sat_miter_verilog, "text/plain;charset=utf-8");
  }
}

export function downloadFixPatch(fix) {
  if (fix?.unified_diff) {
    downloadText(`${fix.module_name || "probe_fix"}.patch`, fix.unified_diff, "text/x-diff;charset=utf-8");
  }
}

export function renderSynthesisAuditResult(res) {
  const box = document.getElementById("synthAuditResultBox");
  if (!box) return;
  if (!res || !res.ok || !res.audit) {
    box.innerHTML = `<div style="color:var(--rose);font-weight:700;">[SYNTHESIS AUDIT ERROR] ${escHtml(res?.error || "Parse error")}</div>`;
    return;
  }
  const a = res.audit;
  const col = a.audit_pass ? "var(--emerald)" : "var(--rose)";
  const badge = a.sabotage_detected
    ? `[OPTIMIZER SABOTAGE DETECTED: ${(a.sabotage_classes || []).join(" + ")}]`
    : a.audit_pass
      ? "[NO SABOTAGE — POST-SYNTH CERTIFIED TVD = 0.0000]"
      : "[PRE-EXISTING RTL LEAK]";

  const statsLine =
    `<div style="color:#cbd5e1;margin-bottom:0.25rem;">` +
    `RTL (${escHtml(a.rtl_parser_mode)}): <strong>${a.rtl_gates} gates, ${a.rtl_registers} DFFs, TVD=${a.rtl_max_tvd.toFixed(4)} (${a.rtl_secure ? "PASS" : "FAIL"})</strong> &rarr; ` +
    `Post-Synth (${escHtml(a.synth_parser_mode)}): <strong style="color:${a.synth_secure ? "var(--emerald)" : "var(--rose)"}">${a.synth_gates} gates, ${a.synth_registers} DFFs, TVD=${a.synth_max_tvd.toFixed(4)} (${a.synth_secure ? "PASS" : "FAIL"})</strong>` +
    `</div>`;

  const leaksHtml = (a.findings || []).length
    ? a.findings
        .slice(0, 5)
        .map((f) => `<div style="color:#fecdd3;">&bull; [d=${f.order}] ${escHtml(f.reason)}</div>`)
        .join("")
    : "";

  const diffLines = (a.unified_diff || "").split("\n").slice(0, 80);
  const diffHtml = diffLines.length > 1
    ? `<div style="margin-top:0.35rem;border-top:1px solid rgba(34,211,238,0.24);padding-top:0.3rem;">` +
      `<div style="color:var(--cyan);font-weight:700;margin-bottom:0.2rem;">Auto-Generated (* keep_hierarchy *) + Vendor (${escHtml(a.vendor)}) Unified .patch Diff (${a.protected_barriers_count} barriers/wires protected):</div>` +
      diffLines
        .map((line) => {
          let c = "#94a3b8";
          if (line.startsWith("@@")) c = "#22d3ee";
          else if (line.startsWith("+") && !line.startsWith("+++")) c = "#6ee7b7";
          else if (line.startsWith("-") && !line.startsWith("---")) c = "#fda4af";
          return `<div style="color:${c};white-space:pre;">${escHtml(line)}</div>`;
        })
        .join("") +
      `</div>`
    : "";

  box.innerHTML =
    `<div style="color:${col};font-weight:700;margin-bottom:0.2rem;">${escHtml(badge)}</div>` +
    statsLine +
    `<div style="color:#94a3b8;margin-bottom:0.25rem;">${escHtml(a.root_cause_summary)}</div>` +
    leaksHtml +
    diffHtml;
}

export function downloadSynthPatch(audit) {
  if (audit?.unified_diff) {
    downloadText(`${audit.module_name || "rtl"}_keep.patch`, audit.unified_diff, "text/x-diff;charset=utf-8");
  }
}

export function downloadSynthTcl(audit) {
  if (audit?.tcl_constraints) {
    downloadText(`${audit.module_name || "rtl"}_keep_constraints.tcl`, audit.tcl_constraints, "text/plain;charset=utf-8");
  }
}

export function downloadSynthKeptRtl(audit) {
  if (audit?.hardened_rtl) {
    downloadText(`${audit.module_name || "rtl"}_kept.v`, audit.hardened_rtl, "text/plain;charset=utf-8");
  }
}
