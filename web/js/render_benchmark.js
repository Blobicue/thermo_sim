// v3.6.0 Public Open-Source Silicon Leakage Benchmark Tab Renderer (zero-build ES module)

function escHtml(s) {
  return String(s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function downloadText(filename, content, mime = "text/plain;charset=utf-8") {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

export function renderBenchmarkResults(r) {
  const cores = Array.isArray(r.cores) ? r.cores : [];
  const expVuln = cores.filter((c) => !c.expected_secure).length || 4;
  const expHard = cores.filter((c) => c.expected_secure).length || 4;

  const badge = document.getElementById("benchmarkBadge");
  if (badge) {
    badge.textContent = r.all_expectations_met
      ? `${r.vulnerable_caught}/${expVuln} LEAKS CAUGHT · ${r.hardened_verified}/${expHard} DOM PASS`
      : "BENCHMARK MISMATCH";
    badge.className = `pill ${r.all_expectations_met ? "ready" : "err"}`;
  }

  const kpi = document.getElementById("benchmarkKpiGrid");
  if (kpi) {
    kpi.innerHTML = [
      { label: "Open-Source Cores Audited", val: `${r.total_cores}`, sub: "OpenTitan 8-bit · KMAC/Caliptra · Sky130 · IHP · 5nm", color: "var(--cyan)" },
      { label: "Vulnerable Baselines Caught", val: `${r.vulnerable_caught} / ${expVuln}`, sub: "TVD = 1.00 & |t1| > 4.5", color: "var(--rose)" },
      { label: "DOM Hardened Verified", val: `${r.hardened_verified} / ${expHard}`, sub: "0 leaking wires & |t1| < 4.5", color: "var(--emerald)" },
      { label: "Glitch VCD Traces / Core", val: `${r.traces_per_core}`, sub: "Live Rust WASM (0 mocks)", color: "var(--violet)" }
    ]
      .map(
        (c) => `<div class="kpi-card">
          <div class="kpi-label">${c.label}</div>
          <div class="kpi-val mono" style="color:${c.color}">${c.val}</div>
          <div class="kpi-sub">${c.sub}</div>
        </div>`
      )
      .join("");
  }

  const tbody = document.getElementById("benchmarkTableBody");
  if (tbody) {
    tbody.innerHTML = (r.cores || [])
      .map(
        (c) => `<tr>
          <td>
            <strong>${escHtml(c.name)}</strong>
            <div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.15rem;">${escHtml(c.reference_source)}</div>
          </td>
          <td class="mono">${escHtml(c.standard)}</td>
          <td>${escHtml(c.protection)}</td>
          <td class="mono">${c.total_gates} / ${c.total_registers}</td>
          <td class="mono" style="color:${c.probing_secure ? "var(--emerald)" : "var(--rose)"};font-weight:700;">${c.probing_max_tvd.toFixed(2)}</td>
          <td class="mono" style="font-size:0.72rem;">${escHtml(c.first_leak_wire)}</td>
          <td class="mono" style="color:${c.tvla_fips_pass ? "var(--emerald)" : "var(--rose)"};font-weight:700;">${c.tvla_max_abs_t1.toFixed(2)}</td>
          <td>
            <span class="pill ${c.overall_pass ? "ready" : "err"}">${c.overall_pass ? "PASS · FIPS" : "FAIL · LEAK"}</span>
          </td>
        </tr>`
      )
      .join("");
  }

  // Render comparative horizontal SVG bar chart of Glitch VCD max |t1| against the 4.5 threshold
  const svg = document.getElementById("plotBenchmarkTvla");
  if (svg && Array.isArray(r.cores)) {
    const maxT = Math.max(10, ...r.cores.map((c) => c.tvla_max_abs_t1));
    const padL = 165;
    const padR = 44;
    const w = 460 - padL - padR;
    const rowH = 22;
    const threshX = padL + (4.5 / maxT) * w;
    const bars = r.cores
      .map((c, idx) => {
        const y = 14 + idx * rowH;
        const bw = Math.max(3, (c.tvla_max_abs_t1 / maxT) * w);
        const col = c.overall_pass ? "#10b981" : "#f43f5e";
        const shortName = `${c.family} (${c.expected_secure ? "DOM" : "Vuln"})`;
        return `
          <text x="${padL - 6}" y="${y + 12}" text-anchor="end" fill="#cbd5e1" font-size="9.5" font-family="monospace">${escHtml(shortName)}</text>
          <rect x="${padL}" y="${y + 2}" width="${bw.toFixed(1)}" height="13" rx="3" fill="${col}" fill-opacity="0.82"></rect>
          <text x="${(padL + bw + 5).toFixed(1)}" y="${y + 12}" fill="${col}" font-size="9.5" font-family="monospace" font-weight="700">|t|=${c.tvla_max_abs_t1.toFixed(2)}</text>
        `;
      })
      .join("");
    svg.innerHTML = `
      <line x1="${threshX.toFixed(1)}" y1="8" x2="${threshX.toFixed(1)}" y2="${16 + r.cores.length * rowH}" stroke="#f59e0b" stroke-dasharray="3,3" stroke-width="1.3"></line>
      <text x="${(threshX + 3).toFixed(1)}" y="11" fill="#f59e0b" font-size="8.5" font-family="monospace">FIPS 4.5</text>
      ${bars}
    `;
  }

  // Populate netlist inspector selector with the 6 benchmark Verilog netlists
  const sel = document.getElementById("benchmarkCoreInspectSelect");
  const codeBox = document.getElementById("benchmarkNetlistPreview");
  if (sel && codeBox && Array.isArray(r.cores)) {
    const prevIdx = Number(sel.value || 0);
    sel.innerHTML = r.cores
      .map((c, i) => `<option value="${i}" ${i === prevIdx ? "selected" : ""}>${escHtml(c.name)}</option>`)
      .join("");
    const active = r.cores[Math.min(prevIdx, r.cores.length - 1)] || r.cores[0];
    if (active) codeBox.textContent = active.verilog_netlist;
  }
}

export function downloadBenchmarkMarkdown(r) {
  const lines = [
    `# Pre-Tapeout Open-Source Silicon Leakage Benchmark (thermo_sim v${r.version})`,
    "",
    `| Core | Standard | Masking | Gates/DFFs | Probing TVD | Glitch VCD max |t1| | Verdict |`,
    `| :--- | :--- | :--- | :---: | :---: | :---: | :---: |`
  ];
  for (const c of r.cores || []) {
    lines.push(
      `| ${c.name} | ${c.standard} | ${c.protection} | ${c.total_gates}/${c.total_registers} | ${c.probing_max_tvd.toFixed(2)} | ${c.tvla_max_abs_t1.toFixed(2)} | ${c.overall_pass ? "PASS (FIPS 140-3)" : "FAIL (GLITCH LEAK)"} |`
    );
  }
  downloadText("thermo_sim_silicon_benchmark.md", lines.join("\n") + "\n", "text/markdown;charset=utf-8");
}
