// thermo_sim Commercial Verification IP & Pre-Tapeout Audit Funnel Controller
// Zero external dependencies. Edit FUNNEL_CONFIG below to connect your live Cal.com,
// Formspree/Web3Forms/Loops webhook, or public pricing in seconds with zero rebuilds.

export const FUNNEL_CONFIG = {
  // Primary contact email (used for mailto: fallback & NDA scoping brief)
  contactEmail: "owencruise1@gmail.com",
  // Live Cal.com booking URL (wires all [data-booking-cta] buttons on services.html)
  bookingUrl: "https://cal.com/blobicue",
  // Post-NDA Client Vault URL (swap to your live Fly.io / custom HTTPS URL once deployed, e.g. "https://thermo-vault.fly.dev")
  vaultUrl: "https://github.com/Blobicue/thermo_vault",
  // Optional: paste your live Formspree / Web3Forms / Loops endpoint URL for one-click server submission
  formEndpoint: "",
  // Toggle true to display explicit starting prices on Tier 2 / Tier 3 cards
  showPublicPricing: false,
  pricing: {
    diagnosticPilot: "Starting at $3,500",
    customIpRetainer: "Starting at $12,000"
  }
};

function getUtmAttribution() {
  const params = new URLSearchParams(window.location.search);
  const keys = ["utm_source", "utm_medium", "utm_campaign", "utm_content", "ref"];
  const utm = {};
  for (const k of keys) {
    const v = params.get(k);
    if (v) utm[k] = v;
  }
  return utm;
}

const PLATFORM_META = {
  fpga: {
    label: "FPGA (Xilinx / Lattice / Intel / ChipWhisperer)",
    baseDays: 4,
    note: "Includes post-synthesis netlist probing + real oscilloscope (.npy/.trs/.csv) TVLA, SNR/NICV & CPA."
  },
  tinytapeout: {
    label: "TinyTapeout / Sky130 / IHP Open MPW Shuttle",
    baseDays: 5,
    note: "Includes shuttle mux isolation SAT proof, delay-annotated glitch VCD TVLA & open-source PDK sign-off."
  },
  asic_mpw: {
    label: "Commercial ASIC MPW (28nm – 5nm FinFET / HSM / IoT SoC)",
    baseDays: 7,
    note: "Includes Yosys/Liberty static glitch-probing audit, 1st+2nd-order bivariate TVLA, gate-level FI & FIPS 140-3 dossier."
  }
};

const DEPTH_META = {
  tvla1: {
    label: "1st-Order Glitch TVLA + Real Trace SCA",
    extraDays: 0,
    deliverables: [
      "1st-order Welch t-test TVLA on post-synth VCD or .npy/.trs/.csv captures",
      "Mangard SNR / NICV point-of-interest leakage localization + 256-key CPA check",
      "HMAC-SHA256 sealed HTML Compliance Certificate + SARIF v2.1.0 report"
    ]
  },
  probing_d2: {
    label: "2nd-Order Bivariate TVLA + Static Glitch-Extended Probing",
    extraDays: 2,
    deliverables: [
      "Static d=1 & d=2 glitch-extended robust probing verification on gate-level netlist (exact TVD per wire)",
      "1st & 2nd-order bivariate centered-product TVLA catching cross-share synthesis leaks",
      "Pinpointed failing gate/wire SARIF v2.1.0 findings + register-barrier remediation patch guide",
      "Reusable GitHub Actions CI gate configuration (uses: Blobicue/thermo_sim@v3.4.0)"
    ]
  },
  full_formal: {
    label: "Full SCA + Gate-Level FI + Exhaustive Yosys SAT & Lean 4 Proof Pack",
    extraDays: 5,
    deliverables: [
      "Static glitch-probing + 1st/2nd-order VCD & oscilloscope trace TVLA + CPA verification",
      "Post-synthesis force/release Gate-Level Fault Injection campaign (SDC / FDR / DOM+TMR hardening)",
      "Exhaustive Yosys SAT equivalence/masking miters + machine-checked Lean 4 kernel theorems (0 sorry)",
      "Executive Pre-Tapeout Audit Dossier (HTML + SARIF + JSON) & live remediation walkthrough"
    ]
  }
};

function computeScope() {
  const platform = document.getElementById("estPlatform")?.value || "asic_mpw";
  const depth = document.getElementById("estDepth")?.value || "probing_d2";
  const blockCount = Number(document.getElementById("estBlocks")?.value || 2);
  const timeline = document.getElementById("estTimeline")?.value || "30-90 days";

  const selectedDomains = Array.from(
    document.querySelectorAll("input[name='estDomain']:checked")
  ).map((el) => el.value);
  if (selectedDomains.length === 0) selectedDomains.push("Masked Crypto / PQC");

  const p = PLATFORM_META[platform] || PLATFORM_META.asic_mpw;
  const d = DEPTH_META[depth] || DEPTH_META.probing_d2;
  const totalDays = p.baseDays + d.extraDays + Math.max(0, blockCount - 1) * 2;
  const recommendedTier =
    depth === "full_formal" || blockCount >= 4
      ? "Tier 3 — Custom Verified IP & Full Pre-Tapeout Sign-Off"
      : "Tier 2 — Fixed-Fee Pre-Tapeout Diagnostic Pilot";

  return {
    platform: p.label,
    platformNote: p.note,
    depth: d.label,
    blockCount,
    domains: selectedDomains,
    timeline,
    totalDays,
    recommendedTier,
    deliverables: d.deliverables
  };
}

function buildScopingBriefText(scope, utm) {
  const name = document.getElementById("leadName")?.value?.trim() || "(Your Name)";
  const email = document.getElementById("leadEmail")?.value?.trim() || "(Your Work Email)";
  const company = document.getElementById("leadCompany")?.value?.trim() || "(Team / Organization)";
  const notes = document.getElementById("leadNotes")?.value?.trim() || "Requesting mutual NDA & diagnostic scope confirmation.";
  const utmEntries = Object.entries(utm);
  const utmLine = utmEntries.length
    ? utmEntries.map(([k, v]) => `${k}=${v}`).join(", ")
    : "direct";

  return [
    "=== THERMO_SIM PRE-TAPEOUT SECURITY VERIFICATION BRIEF ===",
    `Contact      : ${name} <${email}> (${company})`,
    `Recommended  : ${scope.recommendedTier}`,
    `Platform     : ${scope.platform}`,
    `RTL / Trace  : ${scope.blockCount} block(s) — ${scope.domains.join(", ")}`,
    `Audit Depth  : ${scope.depth}`,
    `Target Window: ${scope.timeline} (est. ${scope.totalDays} business days)`,
    `Attribution  : ${utmLine}`,
    `Notes        : ${notes}`,
    "=========================================================="
  ].join("\n");
}

function renderScopeSummary(utm) {
  const scope = computeScope();
  const tierEl = document.getElementById("estTierOut");
  const daysEl = document.getElementById("estDaysOut");
  const noteEl = document.getElementById("estNoteOut");
  const listEl = document.getElementById("estDeliverablesOut");
  const briefEl = document.getElementById("scopingBriefPreview");

  if (tierEl) tierEl.textContent = scope.recommendedTier;
  if (daysEl) daysEl.textContent = `~${scope.totalDays} business days · ${scope.blockCount} block${scope.blockCount > 1 ? "s" : ""}`;
  if (noteEl) noteEl.textContent = scope.platformNote;
  if (listEl) {
    listEl.innerHTML = scope.deliverables
      .map((item) => `<li>${item}</li>`)
      .join("");
  }
  if (briefEl) {
    briefEl.textContent = buildScopingBriefText(scope, utm);
  }
  return scope;
}

function wireFunnelPage() {
  const utm = getUtmAttribution();
  const utmBadge = document.getElementById("utmBadge");
  if (utmBadge && Object.keys(utm).length > 0) {
    utmBadge.textContent = `Campaign: ${Object.entries(utm)
      .map(([k, v]) => `${k}=${v}`)
      .join(" · ")}`;
    utmBadge.style.display = "inline-flex";
  }

  // Optional pricing visibility toggle from FUNNEL_CONFIG
  const p2 = document.getElementById("tier2PriceTag");
  const p3 = document.getElementById("tier3PriceTag");
  if (FUNNEL_CONFIG.showPublicPricing) {
    if (p2) p2.textContent = FUNNEL_CONFIG.pricing.diagnosticPilot;
    if (p3) p3.textContent = FUNNEL_CONFIG.pricing.customIpRetainer;
  }

  // Wire booking buttons if FUNNEL_CONFIG.bookingUrl is set
  const bookingBtns = document.querySelectorAll("[data-booking-cta]");
  bookingBtns.forEach((btn) => {
    if (FUNNEL_CONFIG.bookingUrl) {
      btn.setAttribute("href", FUNNEL_CONFIG.bookingUrl);
      btn.setAttribute("target", "_blank");
      btn.setAttribute("rel", "noopener");
    }
  });
  const vaultBtns = document.querySelectorAll("[data-vault-cta]");
  vaultBtns.forEach((btn) => {
    if (FUNNEL_CONFIG.vaultUrl) {
      btn.setAttribute("href", FUNNEL_CONFIG.vaultUrl);
      btn.setAttribute("target", "_blank");
      btn.setAttribute("rel", "noopener");
    }
  });

  // Live estimator listeners
  const sync = () => renderScopeSummary(utm);
  for (const id of ["estPlatform", "estDepth", "estBlocks", "estTimeline", "leadName", "leadEmail", "leadCompany", "leadNotes"]) {
    const el = document.getElementById(id);
    if (el) {
      el.addEventListener("input", sync);
      el.addEventListener("change", sync);
    }
  }
  document.querySelectorAll("input[name='estDomain']").forEach((cb) => {
    cb.addEventListener("change", sync);
  });
  const blockSlider = document.getElementById("estBlocks");
  const blockVal = document.getElementById("estBlocksVal");
  if (blockSlider && blockVal) {
    blockSlider.addEventListener("input", () => {
      blockVal.textContent = `${blockSlider.value} block${Number(blockSlider.value) > 1 ? "s" : ""}`;
    });
  }

  // Copy NDA Scoping Brief button
  const copyBtn = document.getElementById("copyBriefBtn");
  if (copyBtn) {
    copyBtn.addEventListener("click", async () => {
      const brief = buildScopingBriefText(computeScope(), utm);
      try {
        if (navigator.clipboard?.writeText) {
          await navigator.clipboard.writeText(brief);
        }
      } catch (_) {}
      const orig = copyBtn.textContent;
      copyBtn.textContent = "Copied NDA Scoping Brief!";
      setTimeout(() => {
        copyBtn.textContent = orig;
      }, 1800);
    });
  }

  // Lead-capture / Scoping Form Submit (supports Formspree/Loops webhook OR instant mailto: + copy)
  const form = document.getElementById("scopingForm");
  const statusEl = document.getElementById("formStatusMsg");
  if (form) {
    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      const scope = computeScope();
      const brief = buildScopingBriefText(scope, utm);
      const email = document.getElementById("leadEmail")?.value?.trim() || "";
      if (!email || !email.includes("@")) {
        if (statusEl) {
          statusEl.textContent = "Please enter a valid work email address.";
          statusEl.style.color = "var(--rose)";
        }
        return;
      }

      if (FUNNEL_CONFIG.formEndpoint) {
        try {
          const resp = await fetch(FUNNEL_CONFIG.formEndpoint, {
            method: "POST",
            headers: { "Content-Type": "application/json", Accept: "application/json" },
            body: JSON.stringify({
              email,
              name: document.getElementById("leadName")?.value?.trim() || "",
              company: document.getElementById("leadCompany")?.value?.trim() || "",
              scope,
              brief,
              utm
            })
          });
          if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
          if (statusEl) {
            statusEl.textContent = "Scoping brief received! Expect an NDA & diagnostic calendar reply within 1 business day.";
            statusEl.style.color = "var(--emerald)";
          }
          return;
        } catch (err) {
          if (statusEl) {
            statusEl.textContent = `Webhook unavailable (${err.message}); brief copied to clipboard & mail draft ready below.`;
            statusEl.style.color = "var(--amber)";
          }
        }
      }

      try {
        if (navigator.clipboard?.writeText) {
          await navigator.clipboard.writeText(brief);
        }
      } catch (_) {}
      const subject = encodeURIComponent(
        `[thermo_sim Audit Inquiry] ${scope.platform} — ${scope.blockCount} block(s)`
      );
      const body = encodeURIComponent(brief);
      const mailtoHref = `mailto:${FUNNEL_CONFIG.contactEmail}?subject=${subject}&body=${body}`;
      if (statusEl) {
        statusEl.innerHTML =
          `NDA scoping brief generated &amp; copied! ` +
          `<a href="${mailtoHref}" style="color:var(--cyan);text-decoration:underline;">Open pre-filled email draft</a>` +
          ` or paste directly into your preferred channel.`;
        statusEl.style.color = "var(--emerald)";
      }
    });
  }

  // Initial render
  sync();
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", wireFunnelPage);
} else {
  wireFunnelPage();
}
