//! THERMO_SIM Native Host Runner (`run_on_host_cpu`)
//!
//! Executes the 512-bit parallel bit-sliced kernel directly on this machine's physical CPU using
//! runtime-dispatched hardware SIMD intrinsics (AVX-512 / AVX2 on x86_64, NEON on aarch64, or
//! portable scalar fallback), measures real warmup + N-iteration latency/cycle distributions
//! (min / median p50 / p95), checks bit-exact parity against the simulated register result, and
//! reports honest deltas against `ClockCycleEngine` simulation without fabricating matches.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{_mm_lfence, _rdtsc};
use std::hint::black_box;
use std::io::Write;
use std::time::Instant;
use thermo_sim::dag::graph::PhysicsDag;
use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use thermo_sim::engine::proof_certificate::ProofCertificateGenerator;

const WARMUP_ITERS: usize = 512;
const MEASURED_SAMPLES: usize = 1000;
const OPS_PER_WALL_SAMPLE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SimdBackend {
    #[cfg(target_arch = "x86_64")]
    Avx512,
    #[cfg(target_arch = "x86_64")]
    Avx2,
    #[cfg(target_arch = "aarch64")]
    Neon,
    Scalar,
}

impl SimdBackend {
    fn detect() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("avx512f") {
                return Self::Avx512;
            }
            if std::is_x86_feature_detected!("avx2") {
                return Self::Avx2;
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            if std::arch::is_aarch64_feature_detected!("neon") {
                return Self::Neon;
            }
        }
        Self::Scalar
    }

    fn label(self) -> &'static str {
        match self {
            #[cfg(target_arch = "x86_64")]
            Self::Avx512 => "x86_64 AVX-512F (1x 512-bit ZMM)",
            #[cfg(target_arch = "x86_64")]
            Self::Avx2 => "x86_64 AVX2 (2x 256-bit YMM)",
            #[cfg(target_arch = "aarch64")]
            Self::Neon => "aarch64 NEON (4x 128-bit V-regs)",
            Self::Scalar => "Portable Scalar (8x 64-bit GPR)",
        }
    }
}

#[inline(never)]
fn kernel_scalar(a: &[u64; 8], b: &[u64; 8], out: &mut [u64; 8]) {
    for i in 0..8 {
        let xor_res = a[i] ^ b[i];
        let and_res = a[i] & b[i];
        out[i] = xor_res | and_res;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
unsafe fn kernel_avx512(a: &[u64; 8], b: &[u64; 8], out: &mut [u64; 8]) {
    use std::arch::x86_64::{
        _mm512_and_si512, _mm512_loadu_si512, _mm512_or_si512, _mm512_storeu_si512,
        _mm512_xor_si512,
    };
    unsafe {
        let va = _mm512_loadu_si512(a.as_ptr().cast());
        let vb = _mm512_loadu_si512(b.as_ptr().cast());
        let vxor = _mm512_xor_si512(va, vb);
        let vand = _mm512_and_si512(va, vb);
        let vor = _mm512_or_si512(vxor, vand);
        _mm512_storeu_si512(out.as_mut_ptr().cast(), vor);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn kernel_avx2(a: &[u64; 8], b: &[u64; 8], out: &mut [u64; 8]) {
    use std::arch::x86_64::{
        _mm256_and_si256, _mm256_loadu_si256, _mm256_or_si256, _mm256_storeu_si256,
        _mm256_xor_si256,
    };
    unsafe {
        for half in [0usize, 4usize] {
            let va = _mm256_loadu_si256(a.as_ptr().add(half).cast());
            let vb = _mm256_loadu_si256(b.as_ptr().add(half).cast());
            let vxor = _mm256_xor_si256(va, vb);
            let vand = _mm256_and_si256(va, vb);
            let vor = _mm256_or_si256(vxor, vand);
            _mm256_storeu_si256(out.as_mut_ptr().add(half).cast(), vor);
        }
    }
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn kernel_neon(a: &[u64; 8], b: &[u64; 8], out: &mut [u64; 8]) {
    use std::arch::aarch64::{vandq_u64, veorq_u64, vld1q_u64, vorrq_u64, vst1q_u64};
    unsafe {
        for lane in [0usize, 2, 4, 6] {
            let va = vld1q_u64(a.as_ptr().add(lane));
            let vb = vld1q_u64(b.as_ptr().add(lane));
            let vxor = veorq_u64(va, vb);
            let vand = vandq_u64(va, vb);
            let vor = vorrq_u64(vxor, vand);
            vst1q_u64(out.as_mut_ptr().add(lane), vor);
        }
    }
}

#[inline(never)]
fn execute_kernel(backend: SimdBackend, a: &[u64; 8], b: &[u64; 8], out: &mut [u64; 8]) {
    match backend {
        #[cfg(target_arch = "x86_64")]
        SimdBackend::Avx512 => unsafe { kernel_avx512(a, b, out) },
        #[cfg(target_arch = "x86_64")]
        SimdBackend::Avx2 => unsafe { kernel_avx2(a, b, out) },
        #[cfg(target_arch = "aarch64")]
        SimdBackend::Neon => unsafe { kernel_neon(a, b, out) },
        SimdBackend::Scalar => kernel_scalar(a, b, out),
    }
}

fn percentile_u64(sorted: &[u64], pct: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (((sorted.len() - 1) as f64) * pct).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn percentile_f64(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (((sorted.len() - 1) as f64) * pct).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn bits_to_u64_words(bits: &[bool; 512]) -> [u64; 8] {
    let mut words = [0u64; 8];
    for (w_idx, word) in words.iter_mut().enumerate() {
        let mut acc = 0u64;
        for b in 0..64 {
            if bits[w_idx * 64 + b] {
                acc |= 1u64 << b;
            }
        }
        *word = acc;
    }
    words
}

fn u64_words_to_bits(words: &[u64; 8]) -> [bool; 512] {
    let mut bits = [false; 512];
    for (w_idx, &word) in words.iter().enumerate() {
        for b in 0..64 {
            bits[w_idx * 64 + b] = ((word >> b) & 1) == 1;
        }
    }
    bits
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("===============================================================================");
    println!("   THERMO_SIM HARDWARE RUNNER — REAL HOST CPU SIMD TELEMETRY & PARITY CHECK");
    println!(
        "   Host Target: {} / {}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    let backend = SimdBackend::detect();
    println!("   SIMD Backend: {}", backend.label());
    println!("===============================================================================\n");
    std::io::stdout().flush().unwrap();

    // Seed identical 512-bit operands in both the simulator and the host CPU
    let operand_a = [0xFFFF_FFFF_FFFF_FFFFu64; 8];
    let operand_b = [0x5555_5555_5555_5555u64; 8];

    // Step 1: Run Physics-Grounded Simulation
    let mut engine = ClockCycleEngine::new();
    let dag = PhysicsDag::new();
    engine.processor.cores[0].memory.l1.write_line(
        0,
        u64_words_to_bits(&operand_a),
        thermo_sim::Joules(1.0e-12),
    )?;
    engine.processor.cores[0]
        .memory
        .l2
        .write_line(1, u64_words_to_bits(&operand_b));

    let calc_program = ThermoProgram::new(
        "Bit-Sliced 512-Channel Primitive Gate Calculator",
        vec![
            ThermoInstruction::new(ThermoOpcode::LoadL1 {
                dest_reg: 0,
                cache_line_idx: 0,
            }),
            ThermoInstruction::new(ThermoOpcode::LoadL2 {
                dest_reg: 1,
                cache_line_idx: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecXor {
                dest_reg: 2,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecAnd {
                dest_reg: 3,
                src1_reg: 0,
                src2_reg: 1,
            }),
            ThermoInstruction::new(ThermoOpcode::VecOr {
                dest_reg: 4,
                src1_reg: 2,
                src2_reg: 3,
            }),
            ThermoInstruction::new(ThermoOpcode::StoreL1 {
                src_reg: 4,
                cache_line_idx: 2,
            }),
            ThermoInstruction::new(ThermoOpcode::Halt),
        ],
    );

    let report = engine.run_program(&calc_program)?;
    let cert = ProofCertificateGenerator::generate_certificate(&calc_program, &report, &dag);
    let sim_output_words = bits_to_u64_words(&engine.processor.cores[0].zmm_registers[4].bits);

    println!("[SIMULATION] Proof-by-Simulation Certificate Generated.");
    println!(
        "  Simulated Cycles:    {} cycles ({:.3} ns @ 4.20 GHz model)",
        report.total_executed_cycles, report.total_elapsed_time_ns
    );
    println!(
        "  Simulated Energy:    {:.4} pJ (Peak Power: {:.4} W, Min V_DD: {:.4} V)",
        report.total_energy_joules * 1.0e12,
        report.peak_power_watts,
        report.min_vdd_supply_volts
    );
    println!("  Telemetry SHA-256:   {}", cert.telemetry_sha256_hash);
    println!("  Signing Key Source:  {}\n", cert.signing_key_source);

    // Step 2: Warmup + Measured Execution on Physical Host CPU
    let mut output_res = [0u64; 8];
    for _ in 0..WARMUP_ITERS {
        execute_kernel(
            backend,
            black_box(&operand_a),
            black_box(&operand_b),
            black_box(&mut output_res),
        );
    }

    // Wall-clock latency distribution (portable across x86_64, aarch64, etc.)
    let mut wall_ns_per_op = Vec::with_capacity(MEASURED_SAMPLES);
    for _ in 0..MEASURED_SAMPLES {
        let start = Instant::now();
        for _ in 0..OPS_PER_WALL_SAMPLE {
            execute_kernel(
                backend,
                black_box(&operand_a),
                black_box(&operand_b),
                black_box(&mut output_res),
            );
        }
        let elapsed_ns = start.elapsed().as_nanos() as f64;
        wall_ns_per_op.push(elapsed_ns / (OPS_PER_WALL_SAMPLE as f64));
    }
    wall_ns_per_op.sort_by(|x, y| x.total_cmp(y));

    let wall_min_ns = wall_ns_per_op[0];
    let wall_p50_ns = percentile_f64(&wall_ns_per_op, 0.50);
    let wall_p95_ns = percentile_f64(&wall_ns_per_op, 0.95);

    // Serialized hardware RDTSC cycle distribution on x86_64
    #[cfg(target_arch = "x86_64")]
    let rdtsc_stats: Option<(u64, u64, u64)> = {
        let mut cycle_samples = Vec::with_capacity(MEASURED_SAMPLES);
        for _ in 0..MEASURED_SAMPLES {
            let cyc = unsafe {
                _mm_lfence();
                let start = _rdtsc();
                _mm_lfence();
                execute_kernel(
                    backend,
                    black_box(&operand_a),
                    black_box(&operand_b),
                    black_box(&mut output_res),
                );
                _mm_lfence();
                let end = _rdtsc();
                _mm_lfence();
                end.saturating_sub(start)
            };
            cycle_samples.push(cyc);
        }
        cycle_samples.sort_unstable();
        Some((
            cycle_samples[0],
            percentile_u64(&cycle_samples, 0.50),
            percentile_u64(&cycle_samples, 0.95),
        ))
    };

    #[cfg(not(target_arch = "x86_64"))]
    let rdtsc_stats: Option<(u64, u64, u64)> = {
        // Keep helper referenced so clippy stays clean on non-x86_64 targets
        let _ = percentile_u64(&[0], 0.5);
        None
    };

    // Step 3: Bit-Exact Parity Check against Reference & Simulated Register
    let mut expected_words = [0u64; 8];
    kernel_scalar(&operand_a, &operand_b, &mut expected_words);
    let parity_vs_ref = output_res == expected_words;
    let parity_vs_sim = output_res == sim_output_words;

    println!("-------------------------------------------------------------------------------");
    println!(
        " HOST BENCHMARK RESULTS ({} warmup, {} measured samples)",
        WARMUP_ITERS, MEASURED_SAMPLES
    );
    println!("-------------------------------------------------------------------------------");
    println!("  SIMD Backend Used:     {}", backend.label());
    println!(
        "  Host Wall Latency/Op:  min = {:.3} ns | median (p50) = {:.3} ns | p95 = {:.3} ns",
        wall_min_ns, wall_p50_ns, wall_p95_ns
    );
    match rdtsc_stats {
        Some((min_c, p50_c, p95_c)) => {
            let delta_cycles = p50_c as i64 - report.total_executed_cycles as i64;
            println!(
                "  Host RDTSC Cycles/Op:  min = {} | median (p50) = {} | p95 = {} cycles",
                min_c, p50_c, p95_c
            );
            println!(
                "  Delta vs Simulation:   {:+} cycles (host p50 {} vs sim {} cycles; sim includes L1/L2 loads, RAW stalls & store)",
                delta_cycles, p50_c, report.total_executed_cycles
            );
        }
        None => {
            println!(
                "  Host RDTSC Cycles/Op:  N/A (x86_64 RDTSC unavailable on {} host)",
                std::env::consts::ARCH
            );
        }
    }
    let delta_ns = wall_p50_ns - report.total_elapsed_time_ns;
    println!(
        "  Time Delta vs Sim:     {:+.3} ns (host p50 {:.3} ns vs sim {:.3} ns)",
        delta_ns, wall_p50_ns, report.total_elapsed_time_ns
    );
    println!("  Host RAPL Energy:      Unavailable (requires OS MSR/RAPL privileges)");
    println!("  Output Word [0]:       0x{:016X}", output_res[0]);
    println!("  Output Word [7]:       0x{:016X}", output_res[7]);
    println!(
        "  Bit-Exact Parity:      vs Reference = {} | vs Simulated ZMM4 = {}",
        parity_vs_ref, parity_vs_sim
    );

    if !parity_vs_ref || !parity_vs_sim {
        return Err("Bit-exact parity check FAILED between host SIMD kernel and simulator!".into());
    }

    println!("\n===============================================================================");
    println!("   HOST RUN COMPLETE: BIT-EXACT PARITY VERIFIED (HONEST DELTA REPORTED ABOVE)");
    println!("===============================================================================");

    Ok(())
}
