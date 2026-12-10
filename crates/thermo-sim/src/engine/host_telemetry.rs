//! Native OS & ISA Hardware Telemetry Probes + Sim-to-Real Calibration (`host_telemetry`)
//!
//! Reads real architectural and OS performance/energy counters where available:
//! - `x86_64`: serialized `_rdtsc()` (`lfence; rdtsc; lfence`)
//! - `aarch64`: architectural virtual counter `CNTVCT_EL0` & frequency `CNTFRQ_EL0`
//! - `windows`: Win32 `QueryPerformanceCounter` / `QueryPerformanceFrequency`
//! - `linux`: Intel/AMD RAPL sysfs (`/sys/class/powercap/intel-rapl:0/energy_uj`) and
//!   `perf_event_paranoid` capability probe
//!
//! Strictly fail-closed (GAP-01): unavailable or unprivileged counters always return `None`
//! with an explicit reason string rather than fabricated estimates.

#[cfg(not(target_arch = "wasm32"))]
use crate::engine::clock_stepper::ClockCycleEngine;
#[cfg(not(target_arch = "wasm32"))]
use crate::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use crate::json_util::{escape_json_string, extract_json_number, extract_json_string};
use crate::types::errors::ThermoSimError;
#[cfg(not(target_arch = "wasm32"))]
use std::hint::black_box;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// High-resolution hardware/OS counter snapshot
#[derive(Debug, Clone)]
pub struct HardwareCounterInfo {
    pub isa_counter_name: &'static str,
    pub isa_counter_available: bool,
    pub isa_counter_freq_hz: Option<u64>,
    pub os_timer_name: &'static str,
    pub os_timer_freq_hz: Option<u64>,
    pub rapl_available: bool,
    pub rapl_status: String,
    pub perf_status: String,
}

/// Real RAPL energy counter sample (Linux `/sys/class/powercap/intel-rapl:0/energy_uj`)
#[derive(Debug, Clone, Copy)]
pub struct RaplSample {
    pub energy_uj: u64,
    pub max_range_uj: u64,
}

/// Probe the host's native ISA and OS telemetry capabilities honestly
pub fn probe_host_telemetry() -> HardwareCounterInfo {
    #[cfg(target_arch = "x86_64")]
    let (isa_name, isa_avail, isa_freq) = ("x86_64 RDTSC (lfence-serialized)", true, None);

    #[cfg(target_arch = "aarch64")]
    let (isa_name, isa_avail, isa_freq) = {
        let freq = read_aarch64_cntfrq();
        ("aarch64 CNTVCT_EL0 (isb-serialized)", true, Some(freq))
    };

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let (isa_name, isa_avail, isa_freq) = ("None (std::time::Instant fallback)", false, None);

    #[cfg(windows)]
    let (os_timer_name, os_timer_freq_hz) = (
        "Windows QueryPerformanceCounter",
        read_windows_qpc_frequency(),
    );

    #[cfg(target_os = "linux")]
    let (os_timer_name, os_timer_freq_hz) =
        ("Linux CLOCK_MONOTONIC (Instant)", Some(1_000_000_000));

    #[cfg(not(any(windows, target_os = "linux")))]
    let (os_timer_name, os_timer_freq_hz) = ("OS Monotonic Clock (Instant)", Some(1_000_000_000));

    let (rapl_available, rapl_status) = probe_rapl_status();
    let perf_status = probe_perf_status();

    HardwareCounterInfo {
        isa_counter_name: isa_name,
        isa_counter_available: isa_avail,
        isa_counter_freq_hz: isa_freq,
        os_timer_name,
        os_timer_freq_hz,
        rapl_available,
        rapl_status,
        perf_status,
    }
}

/// Read the native serialized ISA hardware counter (`RDTSC` on x86_64, `CNTVCT_EL0` on aarch64)
#[inline(always)]
pub fn read_isa_counter() -> Option<u64> {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::{_mm_lfence, _rdtsc};
        unsafe {
            _mm_lfence();
            let t = _rdtsc();
            _mm_lfence();
            Some(t)
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        Some(read_aarch64_cntvct())
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        None
    }
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn read_aarch64_cntvct() -> u64 {
    let val: u64;
    unsafe {
        core::arch::asm!(
            "isb",
            "mrs {}, cntvct_el0",
            out(reg) val,
            options(nostack, nomem, preserves_flags)
        );
    }
    val
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn read_aarch64_cntfrq() -> u64 {
    let val: u64;
    unsafe {
        core::arch::asm!(
            "mrs {}, cntfrq_el0",
            out(reg) val,
            options(nostack, nomem, preserves_flags)
        );
    }
    val
}

#[cfg(windows)]
mod win_qpc {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn QueryPerformanceCounter(lp_performance_count: *mut i64) -> i32;
        pub fn QueryPerformanceFrequency(lp_frequency: *mut i64) -> i32;
    }
}

/// Read Windows `QueryPerformanceCounter` ticks (returns `None` on non-Windows)
pub fn read_windows_qpc() -> Option<u64> {
    #[cfg(windows)]
    {
        let mut count: i64 = 0;
        let ok = unsafe { win_qpc::QueryPerformanceCounter(&mut count) };
        if ok != 0 && count >= 0 {
            Some(count as u64)
        } else {
            None
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read Windows `QueryPerformanceFrequency` in Hz (returns `None` on non-Windows)
pub fn read_windows_qpc_frequency() -> Option<u64> {
    #[cfg(windows)]
    {
        let mut freq: i64 = 0;
        let ok = unsafe { win_qpc::QueryPerformanceFrequency(&mut freq) };
        if ok != 0 && freq > 0 {
            Some(freq as u64)
        } else {
            None
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Read Linux Intel/AMD RAPL package energy counter in microjoules when readable
pub fn read_linux_rapl() -> Option<RaplSample> {
    #[cfg(target_os = "linux")]
    {
        let energy_str =
            std::fs::read_to_string("/sys/class/powercap/intel-rapl:0/energy_uj").ok()?;
        let energy_uj = energy_str.trim().parse::<u64>().ok()?;
        let max_range_uj =
            std::fs::read_to_string("/sys/class/powercap/intel-rapl:0/max_energy_range_uj")
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(u64::MAX);
        Some(RaplSample {
            energy_uj,
            max_range_uj,
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Compute delta energy in Joules between two RAPL readings, accounting for counter wraparound
pub fn rapl_delta_joules(start: RaplSample, end: RaplSample) -> f64 {
    let delta_uj = if end.energy_uj >= start.energy_uj {
        end.energy_uj - start.energy_uj
    } else {
        start
            .max_range_uj
            .saturating_sub(start.energy_uj)
            .saturating_add(end.energy_uj)
    };
    (delta_uj as f64) * 1.0e-6
}

fn probe_rapl_status() -> (bool, String) {
    #[cfg(target_os = "linux")]
    {
        let path = "/sys/class/powercap/intel-rapl:0/energy_uj";
        match std::fs::read_to_string(path) {
            Ok(val) if val.trim().parse::<u64>().is_ok() => {
                (true, format!("Available ({} readable)", path))
            }
            Ok(_) => (
                false,
                format!("Unavailable ({} returned non-numeric data)", path),
            ),
            Err(e) => (false, format!("Unavailable ({}: {})", path, e.kind())),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        (
            false,
            format!(
                "Unavailable (Linux powercap RAPL not present on {})",
                std::env::consts::OS
            ),
        )
    }
}

fn probe_perf_status() -> String {
    #[cfg(target_os = "linux")]
    {
        match std::fs::read_to_string("/proc/sys/kernel/perf_event_paranoid") {
            Ok(v) => {
                let level = v.trim();
                format!(
                    "perf_event_paranoid={} (fail-closed if > 1 without CAP_PERFMON)",
                    level
                )
            }
            Err(e) => format!(
                "Unavailable (/proc/sys/kernel/perf_event_paranoid: {})",
                e.kind()
            ),
        }
    }
    #[cfg(windows)]
    {
        "Windows QPC active (kernel MSR/PMU requires elevated driver)".to_string()
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        format!("OS monotonic clock active on {}", std::env::consts::OS)
    }
}

/// One measured calibration point pairing `ClockCycleEngine` simulation with host execution
#[derive(Debug, Clone)]
pub struct CalibrationPoint {
    pub workload_name: String,
    pub vector_ops: usize,
    pub sim_cycles: u64,
    pub sim_elapsed_ns: f64,
    pub sim_energy_pj: f64,
    pub host_p50_ns: f64,
    pub host_p95_ns: f64,
    pub host_counter_p50_ticks: Option<u64>,
    pub host_rapl_watts: Option<f64>,
    pub raw_residual_ns: f64,
    pub fitted_predicted_ns: f64,
    pub calibrated_residual_ns: f64,
}

/// Persistable Sim-to-Real Calibration Profile produced by `thermo calibrate --save <file>`
/// and consumed by `thermo run --calibration <file>` to predict host execution latency.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationProfile {
    pub host_arch: String,
    pub host_os: String,
    pub ols_slope_alpha: f64,
    pub ols_intercept_beta_ns: f64,
    pub calibrated_rmse_ns: f64,
    pub r_squared: f64,
}

impl CalibrationProfile {
    /// Extract a persistable calibration profile from a freshly measured `CalibrationReport`
    pub fn from_report(report: &CalibrationReport) -> Self {
        Self {
            host_arch: report.host_arch.clone(),
            host_os: report.host_os.clone(),
            ols_slope_alpha: report.ols_slope_alpha,
            ols_intercept_beta_ns: report.ols_intercept_beta_ns,
            calibrated_rmse_ns: report.calibrated_rmse_ns,
            r_squared: report.r_squared,
        }
    }

    /// Predict expected wall-clock execution time in nanoseconds on the calibrated host
    pub fn predict_host_ns(&self, sim_elapsed_ns: f64) -> f64 {
        (self.ols_slope_alpha * sim_elapsed_ns + self.ols_intercept_beta_ns).max(0.0)
    }

    /// Serialize to RFC 8259 JSON
    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"schema\": \"thermo_sim_calibration_v1\",\n  \"host_arch\": \"{}\",\n  \"host_os\": \"{}\",\n  \"ols_slope_alpha\": {:.9},\n  \"ols_intercept_beta_ns\": {:.9},\n  \"calibrated_rmse_ns\": {:.9},\n  \"r_squared\": {:.9}\n}}\n",
            escape_json_string(&self.host_arch),
            escape_json_string(&self.host_os),
            self.ols_slope_alpha,
            self.ols_intercept_beta_ns,
            self.calibrated_rmse_ns,
            self.r_squared
        )
    }

    /// Parse a calibration profile from JSON (strictly fail-closed on missing or non-finite fields)
    pub fn from_json(json: &str) -> Result<Self, String> {
        let host_arch = extract_json_string(json, "host_arch")
            .ok_or_else(|| "missing string field 'host_arch'".to_string())?;
        let host_os = extract_json_string(json, "host_os")
            .ok_or_else(|| "missing string field 'host_os'".to_string())?;
        let ols_slope_alpha = extract_json_number(json, "ols_slope_alpha")
            .ok_or_else(|| "missing numeric field 'ols_slope_alpha'".to_string())?;
        let ols_intercept_beta_ns = extract_json_number(json, "ols_intercept_beta_ns")
            .ok_or_else(|| "missing numeric field 'ols_intercept_beta_ns'".to_string())?;
        let calibrated_rmse_ns = extract_json_number(json, "calibrated_rmse_ns")
            .ok_or_else(|| "missing numeric field 'calibrated_rmse_ns'".to_string())?;
        let r_squared = extract_json_number(json, "r_squared")
            .ok_or_else(|| "missing numeric field 'r_squared'".to_string())?;

        if !ols_slope_alpha.is_finite()
            || !ols_intercept_beta_ns.is_finite()
            || !calibrated_rmse_ns.is_finite()
            || !r_squared.is_finite()
        {
            return Err("calibration profile contains non-finite numeric values".to_string());
        }

        Ok(Self {
            host_arch,
            host_os,
            ols_slope_alpha,
            ols_intercept_beta_ns,
            calibrated_rmse_ns,
            r_squared,
        })
    }

    /// Save calibration profile to disk
    pub fn save_to_file(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create directory: {}", e))?;
        }
        std::fs::write(path, self.to_json())
            .map_err(|e| format!("failed to write {}: {}", path.display(), e))
    }

    /// Load calibration profile from disk
    pub fn load_from_file(path: &std::path::Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
        Self::from_json(&content)
    }
}

/// Honest Sim-to-Real Calibration Report with raw and OLS-fitted residual statistics
#[derive(Debug, Clone)]
pub struct CalibrationReport {
    pub host_arch: String,
    pub host_os: String,
    pub telemetry_probe: HardwareCounterInfo,
    pub points: Vec<CalibrationPoint>,
    pub raw_rmse_ns: f64,
    pub raw_max_abs_error_ns: f64,
    pub ols_slope_alpha: f64,
    pub ols_intercept_beta_ns: f64,
    pub calibrated_rmse_ns: f64,
    pub r_squared: f64,
}

impl CalibrationReport {
    /// Export the calibration report as clean RFC 8259 JSON
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        out.push_str(&format!(
            "  \"host_arch\": \"{}\",\n",
            escape_json_string(&self.host_arch)
        ));
        out.push_str(&format!(
            "  \"host_os\": \"{}\",\n",
            escape_json_string(&self.host_os)
        ));
        out.push_str(&format!(
            "  \"isa_counter\": \"{}\",\n",
            escape_json_string(self.telemetry_probe.isa_counter_name)
        ));
        out.push_str(&format!(
            "  \"os_timer\": \"{}\",\n",
            escape_json_string(self.telemetry_probe.os_timer_name)
        ));
        out.push_str(&format!(
            "  \"rapl_available\": {},\n",
            self.telemetry_probe.rapl_available
        ));
        out.push_str(&format!(
            "  \"rapl_status\": \"{}\",\n",
            escape_json_string(&self.telemetry_probe.rapl_status)
        ));
        out.push_str(&format!("  \"raw_rmse_ns\": {:.6},\n", self.raw_rmse_ns));
        out.push_str(&format!(
            "  \"raw_max_abs_error_ns\": {:.6},\n",
            self.raw_max_abs_error_ns
        ));
        out.push_str(&format!(
            "  \"ols_slope_alpha\": {:.6},\n",
            self.ols_slope_alpha
        ));
        out.push_str(&format!(
            "  \"ols_intercept_beta_ns\": {:.6},\n",
            self.ols_intercept_beta_ns
        ));
        out.push_str(&format!(
            "  \"calibrated_rmse_ns\": {:.6},\n",
            self.calibrated_rmse_ns
        ));
        out.push_str(&format!("  \"r_squared\": {:.6},\n", self.r_squared));
        out.push_str("  \"points\": [\n");
        for (idx, p) in self.points.iter().enumerate() {
            let comma = if idx + 1 < self.points.len() { "," } else { "" };
            let ticks_json = p
                .host_counter_p50_ticks
                .map(|t| t.to_string())
                .unwrap_or_else(|| "null".to_string());
            let rapl_json = p
                .host_rapl_watts
                .map(|w| format!("{:.6}", w))
                .unwrap_or_else(|| "null".to_string());
            out.push_str(&format!(
                "    {{\"workload\": \"{}\", \"vector_ops\": {}, \"sim_cycles\": {}, \"sim_elapsed_ns\": {:.6}, \"sim_energy_pj\": {:.6}, \"host_p50_ns\": {:.6}, \"host_p95_ns\": {:.6}, \"host_counter_p50_ticks\": {}, \"host_rapl_watts\": {}, \"raw_residual_ns\": {:.6}, \"calibrated_residual_ns\": {:.6}}}{}\n",
                escape_json_string(&p.workload_name),
                p.vector_ops,
                p.sim_cycles,
                p.sim_elapsed_ns,
                p.sim_energy_pj,
                p.host_p50_ns,
                p.host_p95_ns,
                ticks_json,
                rapl_json,
                p.raw_residual_ns,
                p.calibrated_residual_ns,
                comma
            ));
        }
        out.push_str("  ]\n}\n");
        out
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[inline(never)]
fn run_host_vector_chain(ops: usize, seed_a: &[u64; 8], seed_b: &[u64; 8]) -> [u64; 8] {
    let mut acc = *seed_a;
    let b = *seed_b;
    for step in 0..ops {
        match step % 3 {
            0 => {
                for i in 0..8 {
                    acc[i] ^= b[i];
                }
            }
            1 => {
                for i in 0..8 {
                    acc[i] &= b[i];
                }
            }
            _ => {
                for i in 0..8 {
                    acc[i] |= b[i];
                }
            }
        }
        acc = black_box(acc);
    }
    acc
}

#[cfg(not(target_arch = "wasm32"))]
fn percentile_f64(sorted: &[f64], pct: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (((sorted.len() - 1) as f64) * pct).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

#[cfg(not(target_arch = "wasm32"))]
fn percentile_u64(sorted: &[u64], pct: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (((sorted.len() - 1) as f64) * pct).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

/// Run the full multi-point Sim-to-Real Calibration Suite comparing `ClockCycleEngine`
/// predictions against real host microbenchmark latency/counter/RAPL measurements.
#[cfg(target_arch = "wasm32")]
pub fn run_calibration_suite(
    _samples_per_point: usize,
) -> Result<CalibrationReport, ThermoSimError> {
    Err(ThermoSimError::UnsupportedHardwareOperation {
        operation: "run_calibration_suite".to_string(),
        reason: "Host hardware counters and monotonic timers are unavailable in bare wasm32-unknown-unknown.".to_string(),
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_calibration_suite(
    samples_per_point: usize,
) -> Result<CalibrationReport, ThermoSimError> {
    let samples = samples_per_point.max(16);
    let batch_reps = 128usize;
    let probe = probe_host_telemetry();
    let op_counts = [1usize, 2, 4, 8, 16, 32];

    let seed_a = [0xFFFF_FFFF_FFFF_FFFFu64; 8];
    let seed_b = [0x5555_5555_5555_5555u64; 8];

    // Warmup host CPU caches and frequency governor
    for _ in 0..256 {
        black_box(run_host_vector_chain(
            8,
            black_box(&seed_a),
            black_box(&seed_b),
        ));
    }

    let mut raw_points = Vec::with_capacity(op_counts.len());

    for &ops in &op_counts {
        // 1. Build matching ThermoProgram for ClockCycleEngine
        let mut instrs = Vec::with_capacity(ops + 1);
        for step in 0..ops {
            let dest = (step % 4) + 2;
            let src1 = if step == 0 { 0 } else { ((step - 1) % 4) + 2 };
            let op = match step % 3 {
                0 => ThermoOpcode::VecXor {
                    dest_reg: dest,
                    src1_reg: src1,
                    src2_reg: 1,
                },
                1 => ThermoOpcode::VecAnd {
                    dest_reg: dest,
                    src1_reg: src1,
                    src2_reg: 1,
                },
                _ => ThermoOpcode::VecOr {
                    dest_reg: dest,
                    src1_reg: src1,
                    src2_reg: 1,
                },
            };
            instrs.push(ThermoInstruction::new(op));
        }
        instrs.push(ThermoInstruction::new(ThermoOpcode::Halt));
        let prog = ThermoProgram::new(&format!("calib_vec_chain_{}ops", ops), instrs);

        let mut engine = ClockCycleEngine::new();
        let sim_report = engine.run_program(&prog)?;

        // 2. Measure real host wall-clock latency + ISA counter ticks + optional Linux RAPL
        let mut wall_ns_samples = Vec::with_capacity(samples);
        let mut tick_samples = Vec::with_capacity(samples);

        let rapl_start = read_linux_rapl();
        let rapl_wall_start = Instant::now();

        for _ in 0..samples {
            let t0_ticks = read_isa_counter();
            let t0 = Instant::now();
            for _ in 0..batch_reps {
                black_box(run_host_vector_chain(
                    ops,
                    black_box(&seed_a),
                    black_box(&seed_b),
                ));
            }
            let dt_ns = t0.elapsed().as_nanos() as f64 / (batch_reps as f64);
            let t1_ticks = read_isa_counter();

            wall_ns_samples.push(dt_ns);
            if let (Some(a), Some(b)) = (t0_ticks, t1_ticks) {
                tick_samples.push(b.saturating_sub(a) / (batch_reps as u64));
            }
        }

        let rapl_end = read_linux_rapl();
        let rapl_elapsed_s = rapl_wall_start.elapsed().as_secs_f64();
        let host_rapl_watts = match (rapl_start, rapl_end) {
            (Some(s), Some(e)) if rapl_elapsed_s > 0.0 => {
                Some(rapl_delta_joules(s, e) / rapl_elapsed_s)
            }
            _ => None,
        };

        wall_ns_samples.sort_by(|a, b| a.total_cmp(b));
        tick_samples.sort_unstable();

        let host_p50_ns = percentile_f64(&wall_ns_samples, 0.50);
        let host_p95_ns = percentile_f64(&wall_ns_samples, 0.95);
        let host_counter_p50_ticks = if tick_samples.is_empty() {
            None
        } else {
            Some(percentile_u64(&tick_samples, 0.50))
        };

        let raw_residual_ns = host_p50_ns - sim_report.total_elapsed_time_ns;

        raw_points.push(CalibrationPoint {
            workload_name: format!("vec_chain_{}ops", ops),
            vector_ops: ops,
            sim_cycles: sim_report.total_executed_cycles,
            sim_elapsed_ns: sim_report.total_elapsed_time_ns,
            sim_energy_pj: sim_report.total_energy_joules * 1.0e12,
            host_p50_ns,
            host_p95_ns,
            host_counter_p50_ticks,
            host_rapl_watts,
            raw_residual_ns,
            fitted_predicted_ns: 0.0,
            calibrated_residual_ns: 0.0,
        });
    }

    // 3. Ordinary Least Squares linear calibration: host_ns = alpha * sim_ns + beta
    let n = raw_points.len() as f64;
    let mean_x = raw_points.iter().map(|p| p.sim_elapsed_ns).sum::<f64>() / n;
    let mean_y = raw_points.iter().map(|p| p.host_p50_ns).sum::<f64>() / n;
    let sxx: f64 = raw_points
        .iter()
        .map(|p| (p.sim_elapsed_ns - mean_x).powi(2))
        .sum();
    let sxy: f64 = raw_points
        .iter()
        .map(|p| (p.sim_elapsed_ns - mean_x) * (p.host_p50_ns - mean_y))
        .sum();

    let alpha = if sxx > 1e-18 { sxy / sxx } else { 1.0 };
    let beta = mean_y - alpha * mean_x;

    let mut raw_sq_err = 0.0_f64;
    let mut raw_max_abs = 0.0_f64;
    let mut cal_sq_err = 0.0_f64;
    let mut ss_tot = 0.0_f64;

    for p in &mut raw_points {
        raw_sq_err += p.raw_residual_ns.powi(2);
        raw_max_abs = raw_max_abs.max(p.raw_residual_ns.abs());

        let pred = alpha * p.sim_elapsed_ns + beta;
        p.fitted_predicted_ns = pred;
        p.calibrated_residual_ns = p.host_p50_ns - pred;
        cal_sq_err += p.calibrated_residual_ns.powi(2);
        ss_tot += (p.host_p50_ns - mean_y).powi(2);
    }

    let raw_rmse_ns = (raw_sq_err / n).sqrt();
    let calibrated_rmse_ns = (cal_sq_err / n).sqrt();
    let r_squared = if ss_tot > 1e-18 {
        (1.0 - (cal_sq_err / ss_tot)).clamp(0.0, 1.0)
    } else {
        1.0
    };

    Ok(CalibrationReport {
        host_arch: std::env::consts::ARCH.to_string(),
        host_os: std::env::consts::OS.to_string(),
        telemetry_probe: probe,
        points: raw_points,
        raw_rmse_ns,
        raw_max_abs_error_ns: raw_max_abs,
        ols_slope_alpha: alpha,
        ols_intercept_beta_ns: beta,
        calibrated_rmse_ns,
        r_squared,
    })
}
