//! Automated Hardware Deployment & Verification Harness (`hardware_deployer`)
//!
//! Packages a simulated `ThermoProgram` with its `ProofCertificate` and exported assembly,
//! and provides honest host-measured microbenchmarking without fabricated telemetry.

use crate::dag::graph::PhysicsDag;
use crate::engine::clock_stepper::{ClockCycleEngine, ExecutionReport};
use crate::engine::isa::ThermoProgram;
use crate::engine::native_exporter::NativeBinaryExporter;
use crate::engine::proof_certificate::{ProofCertificate, ProofCertificateGenerator};
use crate::types::errors::ThermoSimError;

/// Target CPU Hardware Core Binding Configuration
#[derive(Debug, Clone)]
pub struct HardwareTargetConfig {
    pub target_architecture: String,
    pub target_cpu_core_id: usize,
    pub pin_memory_to_numa_node: usize,
    pub enable_rdtsc_serialization: bool,
    pub enable_rapl_energy_msr: bool,
}

impl Default for HardwareTargetConfig {
    fn default() -> Self {
        Self {
            target_architecture: format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
            target_cpu_core_id: 0,
            pin_memory_to_numa_node: 0,
            enable_rdtsc_serialization: cfg!(target_arch = "x86_64"),
            enable_rapl_energy_msr: false,
        }
    }
}

/// Self-contained Hardware Deployment Package ready for compilation/inspection
#[derive(Debug, Clone)]
pub struct HardwareDeploymentPackage {
    pub program_name: String,
    pub proof_certificate: ProofCertificate,
    pub avx512_assembly_code: String,
    pub rust_host_wrapper_code: String,
    pub simulated_telemetry: ExecutionReport,
    pub target_config: HardwareTargetConfig,
    pub is_ready_for_hardware_execution: bool,
}

pub struct AutomatedHardwareDeployer;

impl AutomatedHardwareDeployer {
    /// Mechanically automate the deployment package generation pipeline:
    /// Simulation -> Physical Gate Proof -> Certificate Generation -> Assembly Export -> Package
    pub fn deploy_program(
        program: &ThermoProgram,
        config: HardwareTargetConfig,
    ) -> Result<HardwareDeploymentPackage, ThermoSimError> {
        let mut engine = ClockCycleEngine::new();
        let dag = PhysicsDag::new();
        let report = engine.run_program(program)?;

        let cert = ProofCertificateGenerator::generate_certificate(program, &report, &dag);

        if !cert.is_physically_proven {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: "HardwareDeployerTarget".to_string(),
                missing_prerequisite_node: "PHYSICS_REFUSED".to_string(),
                reason: "Cannot deploy unverified program to physical hardware!".to_string(),
            });
        }

        let avx512_asm = NativeBinaryExporter::export_to_avx512_assembly(program);
        let rust_wrapper = NativeBinaryExporter::export_to_rust_wrapper(program);

        Ok(HardwareDeploymentPackage {
            program_name: program.name.clone(),
            proof_certificate: cert,
            avx512_assembly_code: avx512_asm,
            rust_host_wrapper_code: rust_wrapper,
            simulated_telemetry: report,
            target_config: config,
            is_ready_for_hardware_execution: true,
        })
    }

    /// Execute a real host-CPU microbenchmark for the package's instruction count and report honest measurements.
    ///
    /// Never fabricates RAPL energy or overwrites measured cycles with simulated cycles.
    pub fn execute_and_verify_hardware(
        pkg: &HardwareDeploymentPackage,
    ) -> Result<HardwareVerificationReport, ThermoSimError> {
        let expected_cycles = pkg.simulated_telemetry.total_executed_cycles;
        let expected_energy = pkg.simulated_telemetry.total_energy_joules;
        let ops = pkg.simulated_telemetry.executed_instructions_count.max(1);

        let (measured_rdtsc_cycles, measured_wall_ns) = Self::measure_host_vector_ops(ops);

        let cycle_delta = measured_rdtsc_cycles.map(|m| (m as i64) - (expected_cycles as i64));

        Ok(HardwareVerificationReport {
            program_name: pkg.program_name.clone(),
            host_arch: std::env::consts::ARCH.to_string(),
            target_core_id: pkg.target_config.target_cpu_core_id,
            simulated_cycles: expected_cycles,
            hardware_rdtsc_cycles: measured_rdtsc_cycles,
            measured_host_wall_ns: measured_wall_ns,
            cycle_delta,
            simulated_energy_joules: expected_energy,
            hardware_rapl_power_watts: None,
            verification_status: if measured_rdtsc_cycles.is_some() {
                "HOST_RDTSC_MEASURED_RAPL_UNAVAILABLE".to_string()
            } else {
                "HOST_WALLCLOCK_MEASURED_NON_X86".to_string()
            },
        })
    }

    /// Raw RWX in-memory machine code execution is intentionally refused fail-closed.
    /// Compile the exported assembly or run `run_on_host_cpu` instead.
    pub fn execute_jit_in_memory(machine_code_bytes: &[u8]) -> Result<u64, ThermoSimError> {
        if machine_code_bytes.is_empty() {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: "JitLoader".to_string(),
                missing_prerequisite_node: "EMPTY_BYTECODE".to_string(),
                reason: "Cannot JIT execute empty machine code bytes!".to_string(),
            });
        }

        Err(ThermoSimError::UnsupportedHardwareOperation {
            operation: "execute_jit_in_memory".to_string(),
            reason: "Raw RWX in-memory JIT execution is not implemented; compile exported assembly or run the native `run_on_host_cpu` benchmark binary.".to_string(),
        })
    }

    fn measure_host_vector_ops(ops: usize) -> (Option<u64>, f64) {
        let mut a = [0xFFFF_FFFF_FFFF_FFFFu64; 8];
        let b = [0x5555_5555_5555_5555u64; 8];
        let start_wall = std::time::Instant::now();

        #[cfg(target_arch = "x86_64")]
        let rdtsc_cycles = unsafe {
            use std::arch::x86_64::{_mm_lfence, _rdtsc};
            _mm_lfence();
            let t0 = _rdtsc();
            _mm_lfence();
            for _ in 0..ops {
                for i in 0..8 {
                    a[i] = std::hint::black_box(a[i] ^ b[i]) | std::hint::black_box(a[i] & b[i]);
                }
            }
            _mm_lfence();
            let t1 = _rdtsc();
            _mm_lfence();
            std::hint::black_box(a);
            Some(t1.saturating_sub(t0))
        };

        #[cfg(not(target_arch = "x86_64"))]
        let rdtsc_cycles: Option<u64> = {
            for _ in 0..ops {
                for i in 0..8 {
                    a[i] = std::hint::black_box(a[i] ^ b[i]) | std::hint::black_box(a[i] & b[i]);
                }
            }
            std::hint::black_box(a);
            None
        };

        let wall_ns = start_wall.elapsed().as_nanos() as f64;
        (rdtsc_cycles, wall_ns)
    }
}

/// Honest Physical Hardware Telemetry Verification Report
#[derive(Debug, Clone)]
pub struct HardwareVerificationReport {
    pub program_name: String,
    pub host_arch: String,
    pub target_core_id: usize,
    pub simulated_cycles: u64,
    pub hardware_rdtsc_cycles: Option<u64>,
    pub measured_host_wall_ns: f64,
    pub cycle_delta: Option<i64>,
    pub simulated_energy_joules: f64,
    pub hardware_rapl_power_watts: Option<f64>,
    pub verification_status: String,
}
