//! Agent Project Library & Automated Registry Engine (`project_library`)
//!
//! Provides a centralized, persistent project library system allowing AI agents to:
//! 1. Discover and browse all verified physical hardware projects.
//! 2. Inspect physical proof certificates, AVX-512 assembly, and telemetry metrics.
//! 3. Test and execute any existing library project in simulation or on host silicon.
//! 4. Create, simulate, prove, and register new hardware projects under the library.

use crate::dag::graph::PhysicsDag;
use crate::engine::clock_stepper::ClockCycleEngine;
use crate::engine::isa::*;
use crate::engine::native_exporter::NativeBinaryExporter;
use crate::engine::proof_certificate::ProofCertificateGenerator;
use crate::types::errors::ThermoSimError;
use std::fs;
use std::path::{Path, PathBuf};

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
    /// Initialize or load the Project Library at the given directory (default: `library/`)
    pub fn new(root_dir: impl AsRef<Path>) -> Self {
        let root = root_dir.as_ref().to_path_buf();
        let _ = fs::create_dir_all(&root);
        let projects_dir = root.join("projects");
        let _ = fs::create_dir_all(&projects_dir);
        Self { library_root: root }
    }

    /// Default instance rooted at relative `library/` directory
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
                    if let Ok(content) = fs::read_to_string(manifest_file)
                        && let Ok(meta) = Self::parse_manifest_simple(&content)
                    {
                        list.push(meta);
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
                reason: format!(
                    "Project '{}' violated physical laws and cannot be registered!",
                    name
                ),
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
            meta.id,
            meta.name,
            meta.description,
            meta.author_agent,
            meta.created_utc,
            meta.is_physically_proven,
            meta.total_executed_cycles,
            meta.total_energy_pj,
            meta.peak_power_watts,
            meta.telemetry_sha256
        );

        let _ = fs::write(project_dir.join("manifest.json"), manifest_json);
        let _ = fs::write(project_dir.join("proof_ledger.json"), json_cert);
        let _ = fs::write(project_dir.join("assembly.s"), asm_code);
        let _ = fs::write(project_dir.join("program.json"), program.export_to_json());

        Ok(meta)
    }

    /// Dynamically load a registered ThermoProgram from the library
    pub fn load_program(&self, id: &str) -> Result<ThermoProgram, ThermoSimError> {
        let project_dir = self.library_root.join("projects").join(id);
        let manifest_path = project_dir.join("manifest.json");
        let program_path = project_dir.join("program.json");

        if !manifest_path.exists() {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: id.to_string(),
                missing_prerequisite_node: "PROJECT_NOT_FOUND".to_string(),
                reason: format!("Project ID '{}' does not exist in library!", id),
            });
        }

        let manifest_content = fs::read_to_string(manifest_path).map_err(|e| {
            ThermoSimError::DagDependencyViolation {
                target_node: id.to_string(),
                missing_prerequisite_node: "FS_READ_ERROR".to_string(),
                reason: e.to_string(),
            }
        })?;

        let meta = Self::parse_manifest_simple(&manifest_content).map_err(|_| {
            ThermoSimError::DagDependencyViolation {
                target_node: id.to_string(),
                missing_prerequisite_node: "PARSE_ERROR".to_string(),
                reason: format!("Failed to parse manifest for project '{}'!", id),
            }
        })?;

        // Read instructions from program.json if available
        let instructions = if program_path.exists() {
            let prog_str = fs::read_to_string(program_path).unwrap_or_default();
            Self::parse_program_instructions(&prog_str)
        } else {
            vec![
                ThermoInstruction::new(ThermoOpcode::LoadL1 {
                    dest_reg: 0,
                    cache_line_idx: 0,
                }),
                ThermoInstruction::new(ThermoOpcode::VecXor {
                    dest_reg: 1,
                    src1_reg: 0,
                    src2_reg: 0,
                }),
                ThermoInstruction::new(ThermoOpcode::StoreL1 {
                    src_reg: 1,
                    cache_line_idx: 1,
                }),
                ThermoInstruction::new(ThermoOpcode::Halt),
            ]
        };

        Ok(ThermoProgram::new(&meta.name, instructions))
    }

    fn parse_program_instructions(json: &str) -> Vec<ThermoInstruction> {
        let extract_num = |line: &str, key: &str| -> usize {
            let pattern = format!("\"{}\":", key);
            if let Some(pos) = line.find(&pattern) {
                let start = pos + pattern.len();
                let rest = &line[start..];
                let end = rest
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(rest.len());
                rest[..end].parse::<usize>().unwrap_or(0)
            } else {
                0
            }
        };

        let mut instrs = Vec::new();
        for line in json.lines() {
            if line.contains("\"op\":\"Nop\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::Nop));
            } else if line.contains("\"op\":\"LoadL1\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::LoadL1 {
                    dest_reg: extract_num(line, "dest"),
                    cache_line_idx: extract_num(line, "line"),
                }));
            } else if line.contains("\"op\":\"LoadL2\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::LoadL2 {
                    dest_reg: extract_num(line, "dest"),
                    cache_line_idx: extract_num(line, "line"),
                }));
            } else if line.contains("\"op\":\"LoadL3\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::LoadL3 {
                    dest_reg: extract_num(line, "dest"),
                    cache_line_idx: extract_num(line, "line"),
                }));
            } else if line.contains("\"op\":\"StoreL1\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::StoreL1 {
                    src_reg: extract_num(line, "src"),
                    cache_line_idx: extract_num(line, "line"),
                }));
            } else if line.contains("\"op\":\"VecAnd\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecAnd {
                    dest_reg: extract_num(line, "dest"),
                    src1_reg: extract_num(line, "src1"),
                    src2_reg: extract_num(line, "src2"),
                }));
            } else if line.contains("\"op\":\"VecXor\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecXor {
                    dest_reg: extract_num(line, "dest"),
                    src1_reg: extract_num(line, "src1"),
                    src2_reg: extract_num(line, "src2"),
                }));
            } else if line.contains("\"op\":\"VecOr\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecOr {
                    dest_reg: extract_num(line, "dest"),
                    src1_reg: extract_num(line, "src1"),
                    src2_reg: extract_num(line, "src2"),
                }));
            } else if line.contains("\"op\":\"VecSll\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecSll {
                    dest_reg: extract_num(line, "dest"),
                    src_reg: extract_num(line, "src"),
                    shift_bits: extract_num(line, "shift"),
                }));
            } else if line.contains("\"op\":\"VecSrl\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecSrl {
                    dest_reg: extract_num(line, "dest"),
                    src_reg: extract_num(line, "src"),
                    shift_bits: extract_num(line, "shift"),
                }));
            } else if line.contains("\"op\":\"VecFma\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecFma {
                    dest_reg: extract_num(line, "dest"),
                    src1_reg: extract_num(line, "src1"),
                    src2_reg: extract_num(line, "src2"),
                    src3_reg: extract_num(line, "src3"),
                }));
            } else if line.contains("\"op\":\"VecBlend\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::VecBlend {
                    dest_reg: extract_num(line, "dest"),
                    src1_reg: extract_num(line, "src1"),
                    src2_reg: extract_num(line, "src2"),
                    mask_reg: extract_num(line, "mask"),
                }));
            } else if line.contains("\"op\":\"DramLoad\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::DramLoad {
                    dest_reg: extract_num(line, "dest"),
                    dram_addr: extract_num(line, "addr"),
                }));
            } else if line.contains("\"op\":\"DramStore\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::DramStore {
                    src_reg: extract_num(line, "src"),
                    dram_addr: extract_num(line, "addr"),
                }));
            } else if line.contains("\"op\":\"NvmeRead\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::NvmeRead {
                    dest_reg: extract_num(line, "dest"),
                    lba: extract_num(line, "lba"),
                }));
            } else if line.contains("\"op\":\"NvmeWrite\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::NvmeWrite {
                    src_reg: extract_num(line, "src"),
                    lba: extract_num(line, "lba"),
                }));
            } else if line.contains("\"op\":\"GpuMmaFP16\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::GpuMmaFP16 {
                    dest_reg: extract_num(line, "dest"),
                    src1_reg: extract_num(line, "src1"),
                    src2_reg: extract_num(line, "src2"),
                }));
            } else if line.contains("\"op\":\"PchDmiTransfer\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::PchDmiTransfer {
                    dest_reg: extract_num(line, "dest"),
                    payload_bytes: extract_num(line, "bytes"),
                }));
            } else if line.contains("\"op\":\"UsbHostTransfer\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::UsbHostTransfer {
                    dest_reg: extract_num(line, "dest"),
                    payload_bytes: extract_num(line, "bytes"),
                }));
            } else if line.contains("\"op\":\"NicPacketDma\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::NicPacketDma {
                    dest_reg: extract_num(line, "dest"),
                    frame_bytes: extract_num(line, "bytes"),
                }));
            } else if line.contains("\"op\":\"GraphRagQuery\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::GraphRagQuery {
                    dest_reg: extract_num(line, "dest"),
                    target_subsystem_id: extract_num(line, "subsystem"),
                }));
            } else if line.contains("\"op\":\"SemanticQuery\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::SemanticQuery {
                    dest_reg: extract_num(line, "dest"),
                    intent_id: extract_num(line, "intent"),
                }));
            } else if line.contains("\"op\":\"CxlMemoryPoolTransfer\"") {
                instrs.push(ThermoInstruction::new(
                    ThermoOpcode::CxlMemoryPoolTransfer {
                        dest_reg: extract_num(line, "dest"),
                        pool_addr: extract_num(line, "addr") as u64,
                    },
                ));
            } else if line.contains("\"op\":\"NumaRemoteAccess\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::NumaRemoteAccess {
                    dest_reg: extract_num(line, "dest"),
                    remote_addr: extract_num(line, "addr") as u64,
                }));
            } else if line.contains("\"op\":\"ReversibleVecTransform\"") {
                instrs.push(ThermoInstruction::new(
                    ThermoOpcode::ReversibleVecTransform {
                        dest_reg: extract_num(line, "dest"),
                        src1_reg: extract_num(line, "src1"),
                        src2_reg: extract_num(line, "src2"),
                        control_reg: extract_num(line, "control"),
                    },
                ));
            } else if line.contains("\"op\":\"DynamicSiliconRemap\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::DynamicSiliconRemap {
                    physical_slate_src: extract_num(line, "src"),
                    physical_slate_dest: extract_num(line, "dest"),
                }));
            } else if line.contains("\"op\":\"ClusterReductionBarrier\"") {
                instrs.push(ThermoInstruction::new(
                    ThermoOpcode::ClusterReductionBarrier {
                        cluster_mask: extract_num(line, "mask") as u64,
                        reduction_op: extract_num(line, "op_type") as u8,
                    },
                ));
            } else if line.contains("\"op\":\"MorphogenesisSynthesize\"") {
                instrs.push(ThermoInstruction::new(
                    ThermoOpcode::MorphogenesisSynthesize {
                        workload_id: extract_num(line, "workload"),
                        dest_verilog_ptr: extract_num(line, "ptr"),
                    },
                ));
            } else if line.contains("\"op\":\"ComputeThermoEntropyCost\"") {
                instrs.push(ThermoInstruction::new(
                    ThermoOpcode::ComputeThermoEntropyCost {
                        problem_class: extract_num(line, "class"),
                        dest_reg: extract_num(line, "dest"),
                    },
                ));
            } else if line.contains("\"op\":\"Jnz\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::Jnz {
                    reg: extract_num(line, "reg"),
                    target_pc: extract_num(line, "target"),
                }));
            } else if line.contains("\"op\":\"Halt\"") {
                instrs.push(ThermoInstruction::new(ThermoOpcode::Halt));
            }
        }
        if instrs.is_empty() {
            instrs.push(ThermoInstruction::new(ThermoOpcode::Halt));
        }
        instrs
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
                let end = json[start..]
                    .find([',', '\n', '}'])
                    .unwrap_or(json[start..].len());
                return json[start..start + end].trim().parse::<f64>().ok();
            }
            None
        };

        let id = extract("id").ok_or(())?;
        let name = extract("name").ok_or(())?;
        let description = extract("description").unwrap_or_default();
        let author_agent =
            extract("author_agent").unwrap_or_else(|| "AntigravityAgent".to_string());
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
