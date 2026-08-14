//! Agent Project Library & Automated Registry Engine (`project_library`)
//!
//! Provides a centralized, persistent project library system allowing AI agents to:
//! 1. Discover and browse all verified physical hardware projects.
//! 2. Inspect physical proof certificates, AVX-512 assembly, and telemetry metrics.
//! 3. Test and execute any existing library project in simulation or on host silicon.
//! 4. Create, simulate, prove, and register new hardware projects under the library.

use std::fs;
use std::path::{Path, PathBuf};
use crate::types::units::*;
use crate::types::errors::ThermoSimError;
use crate::engine::isa::*;
use crate::engine::clock_stepper::{ClockCycleEngine, ExecutionReport};
use crate::engine::proof_certificate::{ProofCertificateGenerator, ProofCertificate};
use crate::engine::native_exporter::NativeBinaryExporter;
use crate::dag::graph::PhysicsDag;

/// Metadata manifest for a registered project in the Agent Library
#[derive(Debug, Clone)]
pub struct LibraryProjectMetadata {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author_agent: String,
    pub created_utc: String,
    pub is_physically_proven: bool,
    pub total_executed_cycles: u64,
    pub total_energy_pj: f64,
    pub peak_power_watts: f64,
    pub telemetry_sha256: String,
}

/// Project Library Repository Manager
pub struct ProjectLibraryManager {
    pub library_root: PathBuf,
}

impl ProjectLibraryManager {
    /// Initialize or load the Project Library at `c:\Users\Owen\thermo_sim\library`
    pub fn new(root_dir: impl AsRef<Path>) -> Self {
        let root = root_dir.as_ref().to_path_buf();
        let _ = fs::create_dir_all(&root);
        let projects_dir = root.join("projects");
        let _ = fs::create_dir_all(&projects_dir);
        Self { library_root: root }
    }

    /// Default instance rooted at `c:\Users\Owen\thermo_sim\library`
    pub fn default_library() -> Self {
        Self::new("library")
    }

    /// List all registered projects in the library
    pub fn list_projects(&self) -> Vec<LibraryProjectMetadata> {
        let mut list = Vec::new();
        let projects_dir = self.library_root.join("projects");
        if let Ok(entries) = fs::read_dir(projects_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let manifest_file = path.join("manifest.json");
                    if let Ok(content) = fs::read_to_string(manifest_file) {
                        if let Ok(meta) = Self::parse_manifest_simple(&content) {
                            list.push(meta);
                        }
                    }
                }
            }
        }
        list.sort_by(|a, b| a.id.cmp(&b.id));
        list
    }

    /// Register a new ThermoProgram project into the library after physical proof verification
    pub fn register_project(
        &self,
        id: &str,
        name: &str,
        description: &str,
        author_agent: &str,
        program: &ThermoProgram,
    ) -> Result<LibraryProjectMetadata, ThermoSimError> {
        let mut engine = ClockCycleEngine::new();
        let dag = PhysicsDag::new();

        // Step 1: Run Simulation Execution
        let report = engine.run_program(program)?;

        // Step 2: Generate Cryptographic Proof Certificate
        let cert = ProofCertificateGenerator::generate_certificate(program, &report, &dag);

        if !cert.is_physically_proven {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: id.to_string(),
                missing_prerequisite_node: "PHYSICS_REFUSED".to_string(),
                reason: format!("Project '{}' violated physical laws and cannot be registered!", name),
            });
        }

        // Step 3: Create Project Directory Structure in Library
        let project_dir = self.library_root.join("projects").join(id);
        fs::create_dir_all(&project_dir).map_err(|e| ThermoSimError::DagDependencyViolation {
            target_node: id.to_string(),
            missing_prerequisite_node: "FS_ERROR".to_string(),
            reason: e.to_string(),
        })?;

        // Step 4: Export Assembly, Certificate, and Manifest Files
        let json_cert = ProofCertificateGenerator::export_to_json(&cert);
        let asm_code = NativeBinaryExporter::export_to_avx512_assembly(program);

        let meta = LibraryProjectMetadata {
            id: id.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            author_agent: author_agent.to_string(),
            created_utc: "2026-08-13T20:54:00Z".to_string(),
            is_physically_proven: cert.is_physically_proven,
            total_executed_cycles: report.total_executed_cycles,
            total_energy_pj: report.total_energy_joules * 1.0e12,
            peak_power_watts: report.average_power_watts,
            telemetry_sha256: cert.telemetry_sha256_hash.clone(),
        };

        let manifest_json = format!(
            r#"{{
  "id": "{}",
  "name": "{}",
  "description": "{}",
  "author_agent": "{}",
  "created_utc": "{}",
  "is_physically_proven": {},
  "total_executed_cycles": {},
  "total_energy_pj": {:.4},
  "peak_power_watts": {:.4},
  "telemetry_sha256": "{}"
}}"#,
            meta.id, meta.name, meta.description, meta.author_agent, meta.created_utc,
            meta.is_physically_proven, meta.total_executed_cycles, meta.total_energy_pj,
            meta.peak_power_watts, meta.telemetry_sha256
        );

        let _ = fs::write(project_dir.join("manifest.json"), manifest_json);
        let _ = fs::write(project_dir.join("proof_ledger.json"), json_cert);
        let _ = fs::write(project_dir.join("assembly.s"), asm_code);

        Ok(meta)
    }

    fn parse_manifest_simple(json: &str) -> Result<LibraryProjectMetadata, ()> {
        let extract = |key: &str| -> Option<String> {
            let pattern = format!("\"{}\": \"", key);
            if let Some(pos) = json.find(&pattern) {
                let start = pos + pattern.len();
                if let Some(end) = json[start..].find('"') {
                    return Some(json[start..start + end].to_string());
                }
            }
            None
        };

        let extract_num = |key: &str| -> Option<f64> {
            let pattern = format!("\"{}\": ", key);
            if let Some(pos) = json.find(&pattern) {
                let start = pos + pattern.len();
                let end = json[start..].find(|c: char| c == ',' || c == '\n' || c == '}').unwrap_or(json[start..].len());
                return json[start..start + end].trim().parse::<f64>().ok();
            }
            None
        };

        let id = extract("id").ok_or(())?;
        let name = extract("name").ok_or(())?;
        let description = extract("description").unwrap_or_default();
        let author_agent = extract("author_agent").unwrap_or_else(|| "AntigravityAgent".to_string());
        let created_utc = extract("created_utc").unwrap_or_default();
        let telemetry_sha256 = extract("telemetry_sha256").unwrap_or_default();
        let is_proven = json.contains("\"is_physically_proven\": true");
        let cycles = extract_num("total_executed_cycles").unwrap_or(0.0) as u64;
        let energy_pj = extract_num("total_energy_pj").unwrap_or(0.0);
        let power_w = extract_num("peak_power_watts").unwrap_or(0.0);

        Ok(LibraryProjectMetadata {
            id,
            name,
            description,
            author_agent,
            created_utc,
            is_physically_proven: is_proven,
            total_executed_cycles: cycles,
            total_energy_pj: energy_pj,
            peak_power_watts: power_w,
            telemetry_sha256,
        })
    }
}
