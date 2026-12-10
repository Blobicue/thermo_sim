//! Physical Violation Errors (First-Principles Failure System)

use super::units::*;

#[derive(Debug, Clone, PartialEq)]
pub enum ThermoSimError {
    /// Attempted to erase information without supplying Landauer's minimum required energy
    LandauerLimitViolation {
        erased_bits: usize,
        supplied_energy: Joules,
        min_required_energy: Joules,
    },

    /// Signal propagation or RC line delay exceeds allowed clock period
    PropagationDelayViolation {
        wire_length: Meters,
        clock_period: Seconds,
        min_rc_delay: Seconds,
    },

    /// Bitline read attempted before differential voltage reached sense amplifier threshold
    SenseAmplifierUnderflow {
        bitline_delta_v: Volts,
        min_threshold: Volts,
    },

    /// Power dissipation exceeds maximum thermal package TDP rating
    ThermalBudgetExceeded {
        dissipated_power: Watts,
        max_allowed_power: Watts,
    },

    /// Sub-threshold swing configured below the Boltzmann Tyranny limit (60 mV/dec at 300K)
    BoltzmannTyrannyViolation {
        configured_swing_mv_per_dec: f64,
        min_physical_swing_mv_per_dec: f64,
    },

    /// Gate-source voltage is insufficient to turn on transistor (V_gs <= V_th)
    InsufficientGateDrive { v_gs: Volts, v_th: Volts },

    /// Switching pulse width is faster than transistor intrinsic gate RC charging delay
    TransistorSwitchingTimeout {
        pulse_width: Seconds,
        intrinsic_delay: Seconds,
    },

    /// Gate oxide electric field exceeds physical dielectric breakdown field (10^7 V/cm)
    DielectricBreakdown {
        electric_field_v_per_cm: f64,
        breakdown_limit_v_per_cm: f64,
    },

    /// Capacitive load ratio exceeds maximum fan-out drive capacity (> 16)
    FanOutOverload {
        fan_out_count: usize,
        max_allowed_fan_out: usize,
    },

    /// Attempted to read L1/L2/L3 cache line faster than its minimum access latency
    CacheReadTimeout {
        read_duration: Seconds,
        min_access_latency: Seconds,
    },

    /// Cache line index exceeds available cache memory size
    CacheLineOutOfBounds {
        requested_index: usize,
        max_valid_index: usize,
    },

    /// Supply voltage dropped below minimum operating threshold due to L*di/dt transient droop
    VoltageDroopBrownout {
        v_dd_droop: Volts,
        min_v_dd_threshold: Volts,
        current_di_dt: f64,
    },

    /// Attempted upper-level execution without satisfying lower-level DAG physics dependencies
    DagDependencyViolation {
        target_node: String,
        missing_prerequisite_node: String,
        reason: String,
    },

    /// Requested host-hardware operation (e.g. raw RWX JIT or privileged RAPL MSR read) is unsupported
    UnsupportedHardwareOperation { operation: String, reason: String },
}

impl std::fmt::Display for ThermoSimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThermoSimError::LandauerLimitViolation {
                erased_bits,
                supplied_energy,
                min_required_energy,
            } => {
                write!(
                    f,
                    "PHYSICS REFUSAL [Landauer Limit]: Erasing {} bits requires >= {:e} J, but only {:e} J was supplied.",
                    erased_bits, min_required_energy.0, supplied_energy.0
                )
            }
            ThermoSimError::PropagationDelayViolation {
                wire_length,
                clock_period,
                min_rc_delay,
            } => {
                write!(
                    f,
                    "PHYSICS REFUSAL [RC Delay]: Wire length {:.3} mm requires min delay {:e} s, but clock period is {:e} s.",
                    wire_length.0 * 1000.0,
                    min_rc_delay.0,
                    clock_period.0
                )
            }
            ThermoSimError::SenseAmplifierUnderflow {
                bitline_delta_v,
                min_threshold,
            } => {
                write!(
                    f,
                    "PHYSICS REFUSAL [Sense Amp Underflow]: Bitline delta V is {:.2} mV, which is below the {:.2} mV threshold.",
                    bitline_delta_v.0 * 1000.0,
                    min_threshold.0 * 1000.0
                )
            }
            ThermoSimError::ThermalBudgetExceeded {
                dissipated_power,
                max_allowed_power,
            } => {
                write!(
                    f,
                    "PHYSICS REFUSAL [Thermal Budget Exceeded]: Power dissipation {:.2} W exceeds max TDP rating of {:.2} W.",
                    dissipated_power.0, max_allowed_power.0
                )
            }
            ThermoSimError::BoltzmannTyrannyViolation {
                configured_swing_mv_per_dec,
                min_physical_swing_mv_per_dec,
            } => {
                write!(
                    f,
                    "SEMICONDUCTOR REFUSAL [Boltzmann Tyranny]: Configured swing {:.2} mV/dec breaks physical limit of {:.2} mV/dec at 300K.",
                    configured_swing_mv_per_dec, min_physical_swing_mv_per_dec
                )
            }
            ThermoSimError::InsufficientGateDrive { v_gs, v_th } => {
                write!(
                    f,
                    "SEMICONDUCTOR REFUSAL [Insufficient Gate Drive]: V_gs ({:.3} V) <= V_th ({:.3} V). Transistor channel cannot open.",
                    v_gs.0, v_th.0
                )
            }
            ThermoSimError::TransistorSwitchingTimeout {
                pulse_width,
                intrinsic_delay,
            } => {
                write!(
                    f,
                    "SEMICONDUCTOR REFUSAL [Switching Timeout]: Pulse width {:e} s is faster than intrinsic gate delay {:e} s.",
                    pulse_width.0, intrinsic_delay.0
                )
            }
            ThermoSimError::DielectricBreakdown {
                electric_field_v_per_cm,
                breakdown_limit_v_per_cm,
            } => {
                write!(
                    f,
                    "SEMICONDUCTOR REFUSAL [Dielectric Breakdown]: Oxide field {:e} V/cm exceeds SiO2 breakdown limit {:e} V/cm.",
                    electric_field_v_per_cm, breakdown_limit_v_per_cm
                )
            }
            ThermoSimError::FanOutOverload {
                fan_out_count,
                max_allowed_fan_out,
            } => {
                write!(
                    f,
                    "CMOS REFUSAL [Fan-Out Overload]: Fan-out load of {} gates exceeds max drive ratio of {}.",
                    fan_out_count, max_allowed_fan_out
                )
            }
            ThermoSimError::CacheReadTimeout {
                read_duration,
                min_access_latency,
            } => {
                write!(
                    f,
                    "MEMORY REFUSAL [Cache Read Timeout]: Read duration {:e} s is faster than cache access latency {:e} s.",
                    read_duration.0, min_access_latency.0
                )
            }
            ThermoSimError::CacheLineOutOfBounds {
                requested_index,
                max_valid_index,
            } => {
                write!(
                    f,
                    "MEMORY REFUSAL [Cache Line Out of Bounds]: Index {} exceeds max valid cache line index {}.",
                    requested_index, max_valid_index
                )
            }
            ThermoSimError::VoltageDroopBrownout {
                v_dd_droop,
                min_v_dd_threshold,
                current_di_dt,
            } => {
                write!(
                    f,
                    "PDN REFUSAL [Voltage Droop Brownout]: Supply voltage sags to {:.3} V (below {:.3} V threshold) under di/dt transient of {:.2e} A/s.",
                    v_dd_droop.0, min_v_dd_threshold.0, current_di_dt
                )
            }
            ThermoSimError::DagDependencyViolation {
                target_node,
                missing_prerequisite_node,
                reason,
            } => {
                write!(
                    f,
                    "DAG CONTRACT REFUSAL [Node: {}]: Missing prerequisite node '{}' — {}",
                    target_node, missing_prerequisite_node, reason
                )
            }
            ThermoSimError::UnsupportedHardwareOperation { operation, reason } => {
                write!(
                    f,
                    "HARDWARE REFUSAL [Unsupported Operation: {}]: {}",
                    operation, reason
                )
            }
        }
    }
}

impl std::error::Error for ThermoSimError {}
