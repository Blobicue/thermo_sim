//! `thermo audit-pack` CLI subcommand (`v3.7.0`)
//!
//! 1-command Client-Ready Pre-Tapeout Hardware Security Deliverable Packager.
//! Runs live static glitch-extended probing (`--rtl`), 1st+2nd-order gate-level VCD TVLA
//! (`--vcd --labels`), and/or real oscilloscope `.npy`/`.trs`/`.csv` trace analysis (`--trace`),
//! and writes:
//!   - `executive_dossier.html` (print-to-PDF standalone executive report with inline SVG & HMAC seal)
//!   - `findings.sarif`         (SARIF v2.1.0 for GitHub Code Scanning / CI / Jira)
//!   - `attestation.json`       (input + deliverable SHA-256 digests + HMAC-SHA256 seal)
//!   - `remediation.md`         (Markdown engineering handoff notes)
//!   - `SHA256SUMS.txt`         (checksum manifest for every emitted deliverable)

use std::fs;
use std::path::Path;

use thermo_formal::formal::audit_pack::{
    ClientAuditPackInput, generate_client_audit_pack, generate_demo_client_audit_pack,
};
use thermo_sim::engine::proof_certificate::sha256_digest;
use thermo_sim::vcd_tvla::VcdTvlaConfig;

fn parse_label_file(path: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut labels = Vec::new();
    for tok in text.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        if tok.is_empty() {
            continue;
        }
        if tok == "0" || tok.eq_ignore_ascii_case("fixed") || tok.eq_ignore_ascii_case("f") {
            labels.push(0);
        } else if tok == "1"
            || tok.eq_ignore_ascii_case("random")
            || tok.eq_ignore_ascii_case("rand")
            || tok.eq_ignore_ascii_case("r")
        {
            labels.push(1);
        }
    }
    if labels.is_empty() {
        return Err(format!("No 0/1 TVLA labels parsed from {}", path).into());
    }
    Ok(labels)
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut client_name = "Client Silicon Team".to_string();
    let mut engagement_id = "THERMO-DIAG-001".to_string();
    let mut auditor = "Owen Cruise (Blobicue · thermo_sim)".to_string();
    let mut room_id: Option<String> = None;
    let mut sas: Option<String> = None;
    let mut rtl_path: Option<String> = None;
    let mut vcd_path: Option<String> = None;
    let mut vcd_labels_path: Option<String> = None;
    let mut trace_path: Option<String> = None;
    let mut trace_labels_path: Option<String> = None;
    let mut probe_order: u8 = 1;
    let mut period_ps: u64 = 10_000;
    let mut offset_ps: u64 = 0;
    let mut bins: usize = 16;
    let mut scope: Option<String> = None;
    let mut out_dir = "thermo_audit_pack".to_string();
    let mut demo = false;
    let mut fips_gate = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--client" if i + 1 < args.len() => {
                client_name = args[i + 1].clone();
                i += 2;
            }
            "--engagement" if i + 1 < args.len() => {
                engagement_id = args[i + 1].clone();
                i += 2;
            }
            "--auditor" if i + 1 < args.len() => {
                auditor = args[i + 1].clone();
                i += 2;
            }
            "--room-id" if i + 1 < args.len() => {
                room_id = Some(args[i + 1].clone());
                i += 2;
            }
            "--sas" if i + 1 < args.len() => {
                sas = Some(args[i + 1].clone());
                i += 2;
            }
            "--rtl" if i + 1 < args.len() => {
                rtl_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--probe-order" if i + 1 < args.len() => {
                probe_order = args[i + 1].parse().unwrap_or(1);
                i += 2;
            }
            "--vcd" if i + 1 < args.len() => {
                vcd_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--labels" if i + 1 < args.len() => {
                vcd_labels_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--trace" if i + 1 < args.len() => {
                trace_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--trace-labels" if i + 1 < args.len() => {
                trace_labels_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--period-ps" if i + 1 < args.len() => {
                period_ps = args[i + 1].parse().unwrap_or(10_000);
                i += 2;
            }
            "--offset-ps" if i + 1 < args.len() => {
                offset_ps = args[i + 1].parse().unwrap_or(0);
                i += 2;
            }
            "--bins" if i + 1 < args.len() => {
                bins = args[i + 1].parse().unwrap_or(16);
                i += 2;
            }
            "--scope" if i + 1 < args.len() => {
                scope = Some(args[i + 1].clone());
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_dir = args[i + 1].clone();
                i += 2;
            }
            "--demo" => {
                demo = true;
                i += 1;
            }
            "--fips-gate" => {
                fips_gate = true;
                i += 1;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: thermo audit-pack --client <NAME> [--engagement <ID>] [--rtl <file.v>] [--probe-order 1|2] [--vcd <file.vcd> --labels <lbl.txt>] [--trace <file.npy|.trs|.csv>] [--room-id <tv-...> --sas <words>] [--demo] [--fips-gate] --out <dir>"
                );
                return Ok(());
            }
            _ => {
                i += 1;
            }
        }
    }

    let output = if demo || (rtl_path.is_none() && vcd_path.is_none() && trace_path.is_none()) {
        generate_demo_client_audit_pack(&client_name, &engagement_id)?
    } else {
        let rtl_text = match &rtl_path {
            Some(p) => Some(fs::read_to_string(p)?),
            None => None,
        };
        let vcd_text = match &vcd_path {
            Some(p) => Some(fs::read_to_string(p)?),
            None => None,
        };
        let vcd_lbls = match &vcd_labels_path {
            Some(p) => Some(parse_label_file(p)?),
            None => None,
        };
        let trace_bytes = match &trace_path {
            Some(p) => Some(fs::read(p)?),
            None => None,
        };
        let trace_lbls = match &trace_labels_path {
            Some(p) => Some(parse_label_file(p)?),
            None => None,
        };

        let basename = |p: &Option<String>| {
            p.as_deref().map(|s| {
                Path::new(s)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(s)
                    .to_string()
            })
        };

        let inp = ClientAuditPackInput {
            client_name: client_name.clone(),
            engagement_id: engagement_id.clone(),
            auditor,
            room_id,
            safety_number_sas: sas,
            probe_order,
            rtl_filename: basename(&rtl_path),
            rtl_source: rtl_text.as_deref(),
            vcd_filename: basename(&vcd_path),
            vcd_source: vcd_text.as_deref(),
            vcd_labels: vcd_lbls.as_deref(),
            vcd_config: VcdTvlaConfig {
                period_units: period_ps,
                start_offset_units: offset_ps,
                bins_per_cycle: bins,
                scope_filter: scope,
            },
            trace_filename: basename(&trace_path),
            trace_bytes: trace_bytes.as_deref(),
            trace_labels: trace_lbls.as_deref(),
        };
        generate_client_audit_pack(&inp)?
    };

    let dir = Path::new(&out_dir);
    fs::create_dir_all(dir)?;

    let html_path = dir.join("executive_dossier.html");
    let sarif_path = dir.join("findings.sarif");
    let att_path = dir.join("attestation.json");
    let rem_path = dir.join("remediation.md");
    let sums_path = dir.join("SHA256SUMS.txt");

    fs::write(&html_path, &output.executive_dossier_html)?;
    fs::write(&sarif_path, &output.findings_sarif)?;
    fs::write(&att_path, &output.attestation_json)?;
    fs::write(&rem_path, &output.remediation_md)?;

    let sums = format!(
        "{}  executive_dossier.html\n{}  findings.sarif\n{}  attestation.json\n{}  remediation.md\n",
        sha256_digest(output.executive_dossier_html.as_bytes()),
        sha256_digest(output.findings_sarif.as_bytes()),
        sha256_digest(output.attestation_json.as_bytes()),
        sha256_digest(output.remediation_md.as_bytes()),
    );
    fs::write(&sums_path, sums)?;

    println!("================================================================================");
    println!(
        " thermo_sim v{} Client Audit Pack Generated -> {}",
        output.tool_version, out_dir
    );
    println!("================================================================================");
    println!(
        "  Client       : {} ({})",
        output.client_name, output.engagement_id
    );
    println!("  Verdict      : {}", output.summary_line);
    println!("  HMAC Seal    : {}", output.hmac_sha256_seal);
    println!("  Deliverables :");
    println!("    - {}", html_path.display());
    println!("    - {}", sarif_path.display());
    println!("    - {}", att_path.display());
    println!("    - {}", rem_path.display());
    println!("    - {}", sums_path.display());

    if fips_gate && !output.overall_pass {
        return Err(
            "FAIL-CLOSED: Client Audit Pack detected blocking security findings (--fips-gate)"
                .into(),
        );
    }
    Ok(())
}
