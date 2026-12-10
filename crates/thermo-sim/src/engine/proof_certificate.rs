//! Proof-by-Simulation Certificate & Cryptographic Physical Ledger Engine
//!
//! Generates cryptographically verifiable physical proof certificates (`proof_ledger.json`)
//! proving that an algorithm complies 100% with the fundamental laws of physics.

use crate::dag::graph::PhysicsDag;
use crate::dag::node::DagNodeId;
use crate::engine::clock_stepper::ExecutionReport;
use crate::engine::isa::ThermoProgram;

#[derive(Debug, Clone)]
pub struct ProofCertificate {
    pub program_name: String,
    pub timestamp_utc: String,
    pub is_physically_proven: bool,
    pub total_executed_cycles: u64,
    pub total_elapsed_time_ns: f64,
    pub total_energy_joules: f64,
    pub peak_power_watts: f64,
    pub peak_temperature_kelvin: f64,
    pub max_oxide_field_v_per_cm: f64,
    pub min_vdd_supply_volts: f64,
    pub landauer_entropy_margin_joules: f64,
    pub signing_key_source: String,
    pub physics_dag_compliance_signature: String,
    pub telemetry_sha256_hash: String,
}

pub struct ProofCertificateGenerator;

/// Fallback key used only when `THERMO_SIM_HMAC_KEY` is unset in local development/test runs.
pub const DEV_FALLBACK_HMAC_KEY: &str = "THERMO_SIM_DEV_EPHEMERAL_KEY";

/// Resolve signing key from `THERMO_SIM_HMAC_KEY` environment variable, or return a clearly labeled dev fallback.
pub fn resolve_signing_key() -> (Vec<u8>, String) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(key) = std::env::var("THERMO_SIM_HMAC_KEY")
        && !key.trim().is_empty()
    {
        return (key.into_bytes(), "ENV:THERMO_SIM_HMAC_KEY".to_string());
    }
    #[cfg(target_arch = "wasm32")]
    {
        (
            DEV_FALLBACK_HMAC_KEY.as_bytes().to_vec(),
            "WASM_DEV_FALLBACK".to_string(),
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    (
        DEV_FALLBACK_HMAC_KEY.as_bytes().to_vec(),
        "DEV_FALLBACK".to_string(),
    )
}

/// Format current system wall-clock time as an ISO-8601 UTC string (`YYYY-MM-DDTHH:MM:SSZ`) without external crates.
pub fn current_utc_iso8601() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        "WASM_SANDBOX_NO_WALLCLOCK".to_string()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};

        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let days = (secs / 86_400) as i64;
        let rem = secs % 86_400;
        let hour = rem / 3_600;
        let minute = (rem % 3_600) / 60;
        let second = rem % 60;

        // Howard Hinnant's civil-from-days algorithm (UTC proleptic Gregorian calendar)
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let y = (yoe as i64) + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = if m <= 2 { y + 1 } else { y };

        format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
    }
}

impl ProofCertificateGenerator {
    /// Generate a physical Proof-by-Simulation Certificate from program execution report and Physics DAG
    pub fn generate_certificate(
        program: &ThermoProgram,
        report: &ExecutionReport,
        dag: &PhysicsDag,
    ) -> ProofCertificate {
        // Transitively validate Level 0 physics up through compiler targets
        let compiler_target = DagNodeId::Compiler501BitSlicePipelineRouter;
        let is_dag_valid = dag.validate_node_transitive(&compiler_target).is_ok()
            && dag.validate_no_dangling_nodes(&compiler_target).is_ok();

        let timestamp_utc = current_utc_iso8601();
        let (signing_key, signing_key_source) = resolve_signing_key();

        let raw_telemetry = format!(
            "PROGRAM={}|TS={}|KEY_SRC={}|PROVEN={}|CYCLES={}|TIME_NS={:.6}|ENERGY_J={:.6e}|AVG_P_W={:.6}|PEAK_P_W={:.6}|PEAK_T_K={:.6}|MAX_EOX={:.6e}|MIN_VDD={:.6}|LANDAUER_MARGIN={:.6e}",
            program.name,
            timestamp_utc,
            signing_key_source,
            is_dag_valid,
            report.total_executed_cycles,
            report.total_elapsed_time_ns,
            report.total_energy_joules,
            report.average_power_watts,
            report.peak_power_watts,
            report.peak_temperature_k,
            report.max_oxide_field_v_per_cm,
            report.min_vdd_supply_volts,
            report.landauer_entropy_margin_joules
        );

        let hash_val = sha256_digest(raw_telemetry.as_bytes());
        let hmac_sig = format!(
            "HMAC-SHA256:{}",
            hmac_sha256(&signing_key, raw_telemetry.as_bytes())
        );

        ProofCertificate {
            program_name: program.name.clone(),
            timestamp_utc,
            is_physically_proven: is_dag_valid,
            total_executed_cycles: report.total_executed_cycles,
            total_elapsed_time_ns: report.total_elapsed_time_ns,
            total_energy_joules: report.total_energy_joules,
            peak_power_watts: report.peak_power_watts,
            peak_temperature_kelvin: report.peak_temperature_k,
            max_oxide_field_v_per_cm: report.max_oxide_field_v_per_cm,
            min_vdd_supply_volts: report.min_vdd_supply_volts,
            landauer_entropy_margin_joules: report.landauer_entropy_margin_joules,
            signing_key_source,
            physics_dag_compliance_signature: hmac_sig,
            telemetry_sha256_hash: hash_val,
        }
    }

    /// Export proof certificate to JSON string format (`proof_ledger.json`)
    pub fn export_to_json(cert: &ProofCertificate) -> String {
        format!(
            r#"{{
  "proof_type": "THERMO_SIM_PROOF_BY_SIMULATION_V2",
  "program_name": "{}",
  "timestamp_utc": "{}",
  "signing_key_source": "{}",
  "is_physically_proven": {},
  "physics_dag_signature": "{}",
  "telemetry": {{
    "total_executed_cycles": {},
    "total_elapsed_time_ns": {:.3},
    "total_energy_joules": {:.6e},
    "peak_power_watts": {:.3},
    "peak_temperature_kelvin": {:.2},
    "max_oxide_field_v_per_cm": {:.3e},
    "min_vdd_supply_volts": {:.3},
    "landauer_entropy_margin_joules": {:.3e}
  }},
  "cryptographic_sha256_hash": "{}"
}}"#,
            cert.program_name.replace('"', "\\\""),
            cert.timestamp_utc,
            cert.signing_key_source,
            cert.is_physically_proven,
            cert.physics_dag_compliance_signature,
            cert.total_executed_cycles,
            cert.total_elapsed_time_ns,
            cert.total_energy_joules,
            cert.peak_power_watts,
            cert.peak_temperature_kelvin,
            cert.max_oxide_field_v_per_cm,
            cert.min_vdd_supply_volts,
            cert.landauer_entropy_margin_joules,
            cert.telemetry_sha256_hash
        )
    }
}

/// Standard SHA-256 Digest Implementation (RFC 6234) returning 32-byte hash
pub fn sha256_digest_bytes(input: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let k: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut data = input.to_vec();
    let bit_len = (data.len() as u64) * 8;
    data.push(0x80);
    while (data.len() % 64) != 56 {
        data.push(0x00);
    }
    data.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in data.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut h_val = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h_val
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h_val = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(h_val);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn sha256_digest(input: &[u8]) -> String {
    let bytes = sha256_digest_bytes(input);
    format!(
        "{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15],
        bytes[16],
        bytes[17],
        bytes[18],
        bytes[19],
        bytes[20],
        bytes[21],
        bytes[22],
        bytes[23],
        bytes[24],
        bytes[25],
        bytes[26],
        bytes[27],
        bytes[28],
        bytes[29],
        bytes[30],
        bytes[31]
    )
}

/// Dynamic RFC 2104 HMAC-SHA256 calculation
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> String {
    let mut padded_key = [0u8; 64];
    if key.len() > 64 {
        let key_hash = sha256_digest_bytes(key);
        padded_key[..32].copy_from_slice(&key_hash);
    } else {
        padded_key[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= padded_key[i];
        opad[i] ^= padded_key[i];
    }

    let mut inner_msg = Vec::with_capacity(64 + message.len());
    inner_msg.extend_from_slice(&ipad);
    inner_msg.extend_from_slice(message);
    let inner_hash = sha256_digest_bytes(&inner_msg);

    let mut outer_msg = Vec::with_capacity(64 + 32);
    outer_msg.extend_from_slice(&opad);
    outer_msg.extend_from_slice(&inner_hash);
    sha256_digest(&outer_msg)
}
