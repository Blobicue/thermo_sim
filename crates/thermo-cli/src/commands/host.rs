//! THERMO_SIM Native Host Runner (`run_on_host_cpu`)
//!
//! Executes the 512-bit parallel bit-sliced kernel directly on this machine's physical CPU using
//! runtime-dispatched hardware SIMD intrinsics (AVX-512 / AVX2 on x86_64, NEON on aarch64, or
//! portable scalar fallback), measures real warmup + N-iteration latency/cycle distributions
//! (min / median p50 / p95), checks bit-exact parity against the simulated register result, and
//! reports honest deltas against `ClockCycleEngine` simulation without fabricating matches.

use std::hint::black_box;
use std::io::Write;
use std::time::Instant;
use thermo_sim::dag::graph::PhysicsDag;
use thermo_sim::engine::clock_stepper::ClockCycleEngine;
use thermo_sim::engine::host_telemetry::{
    CalibrationProfile, probe_host_telemetry, rapl_delta_joules, read_isa_counter, read_linux_rapl,
    run_calibration_suite,
};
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

pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if args.iter().any(|a| a == "--calibrate" || a == "calibrate") {
        let json_mode = args.iter().any(|a| a == "--json");
        let save_path = args
            .iter()
            .position(|a| a == "--save")
            .and_then(|pos| args.get(pos + 1))
            .cloned();
        let report = run_calibration_suite(200)?;
        if let Some(ref path_str) = save_path {
            let profile = CalibrationProfile::from_report(&report);
            profile
                .save_to_file(std::path::Path::new(path_str))
                .map_err(|e| format!("Failed to save calibration profile: {}", e))?;
            if !json_mode {
                println!("[+] Saved calibration profile to {}", path_str);
            }
        }
        if json_mode {
            println!("{}", report.to_json());
            return Ok(());
        }
        println!("===============================================================================");
        println!("   THERMO_SIM SIM-TO-REAL CALIBRATION REPORT (HONEST RMSE & RESIDUALS)");
        println!(
            "   Host: {} / {} | ISA Counter: {}",
            report.host_arch, report.host_os, report.telemetry_probe.isa_counter_name
        );
        println!(
            "   OS Timer: {} | RAPL: {}",
            report.telemetry_probe.os_timer_name, report.telemetry_probe.rapl_status
        );
        println!("===============================================================================");
        println!(
            "{:<18} {:>7} {:>10} {:>11} {:>11} {:>11} {:>11}",
            "Workload", "SimCyc", "Sim(ns)", "HostP50(ns)", "RawErr(ns)", "CalErr(ns)", "Ticks"
        );
        for p in &report.points {
            let ticks = p
                .host_counter_p50_ticks
                .map(|t| t.to_string())
                .unwrap_or_else(|| "N/A".to_string());
            println!(
                "{:<18} {:>7} {:>10.3} {:>11.3} {:>+11.3} {:>+11.3} {:>11}",
                p.workload_name,
                p.sim_cycles,
                p.sim_elapsed_ns,
                p.host_p50_ns,
                p.raw_residual_ns,
                p.calibrated_residual_ns,
                ticks
            );
        }
        println!("-------------------------------------------------------------------------------");
        println!(
            "  Raw Model RMSE:        {:.3} ns (Max Abs Error: {:.3} ns)",
            report.raw_rmse_ns, report.raw_max_abs_error_ns
        );
        println!(
            "  OLS Linear Fit:        host_ns = {:.4} * sim_ns {:+.4} ns",
            report.ols_slope_alpha, report.ols_intercept_beta_ns
        );
        println!(
            "  Calibrated RMSE:       {:.3} ns | R^2 = {:.4}",
            report.calibrated_rmse_ns, report.r_squared
        );
        println!("===============================================================================");
        return Ok(());
    }

    let probe = probe_host_telemetry();
    println!("===============================================================================");
    println!("   THERMO_SIM HARDWARE RUNNER — REAL HOST CPU SIMD TELEMETRY & PARITY CHECK");
    println!(
        "   Host Target:  {} / {}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    let backend = SimdBackend::detect();
    println!("   SIMD Backend: {}", backend.label());
    println!("   ISA Counter:  {}", probe.isa_counter_name);
    if let Some(hz) = probe.os_timer_freq_hz {
        println!("   OS Timer:     {} ({} Hz)", probe.os_timer_name, hz);
    } else {
        println!("   OS Timer:     {}", probe.os_timer_name);
    }
    println!("   RAPL Status:  {}", probe.rapl_status);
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

    // Serialized native ISA counter distribution (RDTSC on x86_64, CNTVCT_EL0 on aarch64)
    let rapl_start = read_linux_rapl();
    let rapl_wall_start = Instant::now();
    let isa_stats: Option<(u64, u64, u64)> = if probe.isa_counter_available {
        let mut tick_samples = Vec::with_capacity(MEASURED_SAMPLES);
        for _ in 0..MEASURED_SAMPLES {
            let start = read_isa_counter();
            for _ in 0..OPS_PER_WALL_SAMPLE {
                execute_kernel(
                    backend,
                    black_box(&operand_a),
                    black_box(&operand_b),
                    black_box(&mut output_res),
                );
            }
            let end = read_isa_counter();
            if let (Some(s), Some(e)) = (start, end) {
                tick_samples.push(e.saturating_sub(s));
            }
        }
        tick_samples.sort_unstable();
        if tick_samples.is_empty() {
            None
        } else {
            Some((
                tick_samples[0],
                percentile_u64(&tick_samples, 0.50),
                percentile_u64(&tick_samples, 0.95),
            ))
        }
    } else {
        let _ = percentile_u64(&[0], 0.5);
        None
    };
    let rapl_end = read_linux_rapl();
    let rapl_elapsed_s = rapl_wall_start.elapsed().as_secs_f64();
    let measured_rapl_watts = match (rapl_start, rapl_end) {
        (Some(s), Some(e)) if rapl_elapsed_s > 0.0 => {
            Some(rapl_delta_joules(s, e) / rapl_elapsed_s)
        }
        _ => None,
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
    match isa_stats {
        Some((min_c, p50_c, p95_c)) => {
            let p50_per_op = (p50_c as f64) / (OPS_PER_WALL_SAMPLE as f64);
            println!(
                "  ISA Counter ({}): batch={} ops -> min = {} | p50 = {} ({:.2} ticks/op) | p95 = {}",
                probe.isa_counter_name, OPS_PER_WALL_SAMPLE, min_c, p50_c, p50_per_op, p95_c
            );
            if cfg!(target_arch = "x86_64") {
                let delta_cycles = p50_per_op - (report.total_executed_cycles as f64);
                println!(
                    "  Delta vs Simulation:   {:+.2} cycles/op (host p50 {:.2} vs sim {} cycles)",
                    delta_cycles, p50_per_op, report.total_executed_cycles
                );
            } else if let Some(freq_hz) = probe.isa_counter_freq_hz {
                let counter_ns = (p50_per_op / (freq_hz as f64)) * 1.0e9;
                println!(
                    "  Counter Derived Time:  {:.3} ns/op (@ CNTFRQ = {} Hz)",
                    counter_ns, freq_hz
                );
            }
        }
        None => {
            println!(
                "  ISA Counter:           Unavailable on {} host",
                std::env::consts::ARCH
            );
        }
    }
    let delta_ns = wall_p50_ns - report.total_elapsed_time_ns;
    println!(
        "  Time Delta vs Sim:     {:+.3} ns (host p50 {:.3} ns vs sim {:.3} ns)",
        delta_ns, wall_p50_ns, report.total_elapsed_time_ns
    );
    match measured_rapl_watts {
        Some(w) => println!(
            "  Host RAPL Package Pwr: {:.3} W (measured via sysfs powercap)",
            w
        ),
        None => println!("  Host RAPL Energy:      {}", probe.rapl_status),
    }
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
