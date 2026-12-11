//! `thermo audit` — Unified v2.0.0 Formal Verification & 5nm Tape-Out Audit Dossier CLI.

use std::fs;
use thermo_sim::soc_tapeout::{SocTapeoutConfig, run_soc_tapeout_signoff};

fn print_usage() {
    println!("Usage: thermo audit [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!(
        "  --html <FILE.html>  Write self-contained HTML v2.0.0 verification & tape-out dossier"
    );
    println!("  --json              Print complete JSON audit & proof matrix");
    println!("  -h, --help          Print this help message");
}

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut html_path: Option<String> = None;
    let mut json_mode = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(());
            }
            "--json" => json_mode = true,
            "--html" => {
                i += 1;
                html_path = Some(args.get(i).ok_or("Missing path after --html")?.clone());
            }
            other => return Err(format!("Unknown option for `thermo audit`: '{}'", other).into()),
        }
        i += 1;
    }

    let rep = run_soc_tapeout_signoff(&SocTapeoutConfig::default());

    if let Some(p) = &html_path {
        let html = rep.to_audit_dossier_html();
        fs::write(p, &html)?;
        if !json_mode {
            println!(
                "[+] Wrote v2.0.0 HTML Audit Dossier ({} bytes) -> {}",
                html.len(),
                p
            );
        }
    }

    if json_mode {
        println!("{}", rep.to_json());
        return Ok(());
    }

    println!("================================================================================");
    println!("  THERMO_SIM v2.0.0 — UNIFIED FORMAL VERIFICATION & 5nm TAPE-OUT AUDIT");
    println!("================================================================================");
    println!(
        "  ID         | Domain              | Exhaustive SAT Proof            | Lean 4 Kernel Proof"
    );
    println!(
        "  -----------+---------------------+---------------------------------+-----------------------------"
    );
    for r in &rep.proof_matrix {
        println!(
            "  {:<10} | {:<19} | {:<31} | {}",
            r.id, r.domain, r.sat_proof, r.lean_theorem
        );
    }
    println!("--------------------------------------------------------------------------------");
    println!(
        "  SoC Tape-Out: {} cells | EMIR {:.2} mV | Temp {:.1} C | Xtalk {:.2} mV | GDSII {} B | [{}]",
        rep.total_std_cells,
        rep.peak_ir_drop_mv,
        rep.peak_temp_c,
        rep.worst_xtalk_mv,
        rep.gds_byte_len,
        if rep.signoff_all_pass {
            "ALL VERIFIED"
        } else {
            "CHECK NEEDED"
        }
    );
    println!("================================================================================");
    Ok(())
}
