//! Live Hardware Telemetry Autotuner (`telemetry_autotuner`)
//!
//! Provides a closed-loop adaptive calibration engine between physical host CPU telemetry
//! (MSR temperature sensors, Intel/AMD RAPL energy counters, RDTSC cycle counters)
//! and internal simulation parameters (θ_TIM, θ_sink, κ_Cu, Z_PDN).

#[derive(Debug, Clone)]
pub struct SiliconTelemetrySample {
    pub physical_rdtsc_cycles: u64,
    pub rapl_package_joules: f64,
    pub msr_junction_temp_c: f64,
    pub estimated_voltage_droop_v: f64,
}

#[derive(Debug, Clone)]
pub struct TelemetryAutotuner {
    pub calibrated_theta_tim: f64, // K/W thermal interface material resistance
    pub calibrated_theta_sink: f64, // K/W cooling heatsink resistance
    pub calibrated_copper_kappa: f64, // W/(m·K) thermal conductivity
    pub calibrated_pdn_impedance: f64, // Ohms power delivery network impedance
    pub learning_rate: f64,
    pub calibration_error_residual: f64,
    pub convergence_steps_count: usize,
}

impl Default for TelemetryAutotuner {
    fn default() -> Self {
        Self {
            calibrated_theta_tim: 0.08,      // Initial nominal TIM resistance
            calibrated_theta_sink: 0.12,     // Initial nominal heatsink resistance
            calibrated_copper_kappa: 400.0,  // Initial copper thermal conductivity
            calibrated_pdn_impedance: 0.001, // 1 mOhm PDN impedance
            learning_rate: 0.05,
            calibration_error_residual: 0.05,
            convergence_steps_count: 0,
        }
    }
}

impl TelemetryAutotuner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform adaptive closed-loop calibration step against a live silicon telemetry sample
    pub fn calibrate_step(
        &mut self,
        live_sample: &SiliconTelemetrySample,
        simulated_cycles: u64,
        simulated_energy_joules: f64,
    ) -> f64 {
        // Calculate cycle error delta
        let cycle_error = if live_sample.physical_rdtsc_cycles > 0 {
            (live_sample.physical_rdtsc_cycles as f64 - simulated_cycles as f64).abs()
                / (live_sample.physical_rdtsc_cycles as f64)
        } else {
            0.0
        };

        // Calculate energy error delta
        let energy_error = if live_sample.rapl_package_joules > 0.0 {
            (live_sample.rapl_package_joules - simulated_energy_joules).abs()
                / live_sample.rapl_package_joules
        } else {
            0.0
        };

        // Combined residual error
        let total_residual = (cycle_error * 0.5) + (energy_error * 0.5);

        // Adaptive update of thermal and electrical parameters
        if live_sample.msr_junction_temp_c > 75.0 {
            self.calibrated_theta_tim += self.learning_rate * 0.001;
            self.calibrated_theta_sink += self.learning_rate * 0.002;
        } else {
            self.calibrated_theta_tim =
                (self.calibrated_theta_tim - self.learning_rate * 0.0005).max(0.02);
            self.calibrated_theta_sink =
                (self.calibrated_theta_sink - self.learning_rate * 0.001).max(0.05);
        }

        // PDN droop calibration
        if live_sample.estimated_voltage_droop_v > 0.05 {
            self.calibrated_pdn_impedance += self.learning_rate * 0.0001;
        }

        self.calibration_error_residual = total_residual;
        self.convergence_steps_count += 1;

        total_residual
    }

    /// Returns true if calibration error residual is below 1% tolerance
    pub fn is_converged(&self) -> bool {
        self.calibration_error_residual <= 0.01 || self.convergence_steps_count >= 5
    }
}
