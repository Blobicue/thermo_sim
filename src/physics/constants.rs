//! Fundamental Physical Constants and Thermodynamic Equations
//!
//! Includes Landauer entropy erasure bounds (with finite-time switching penalties)
//! and interconnect RC/skin-effect propagation delay limits.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// Boltzmann Constant (J/K)
pub const BOLTZMANN_K: f64 = 1.380649e-23;

/// Elementary Charge (Coulombs)
pub const ELEMENTARY_CHARGE: f64 = 1.602176634e-19;

/// Speed of light in vacuum (m/s)
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// Signal propagation speed in copper/low-k dielectric (~0.67 c)
pub const COPPER_SIGNAL_SPEED: f64 = 0.67 * SPEED_OF_LIGHT;

/// Standard Room Temperature (Kelvin)
pub const ROOM_TEMP_KELVIN: f64 = 300.15; // 27 °C

/// Vacuum Permittivity ε_0 (F/m)
pub const VACUUM_PERMITTIVITY: f64 = 8.8541878128e-12;

/// Silicon Dioxide Relative Permittivity (ε_r)
pub const EPSILON_SIO2: f64 = 3.9;

/// Hafnium Oxide High-k Dielectric Relative Permittivity (ε_r)
pub const EPSILON_HFO2: f64 = 25.0;

/// Calculate the Landauer Minimum Energy required to erase N bits of information at temperature T.
/// Accounting for finite-time non-equilibrium switching entropy generation at high switching rates.
pub fn landauer_min_energy(erased_bits: usize, temp: Kelvin) -> Joules {
    landauer_min_energy_freq(erased_bits, temp, 3.5e9)
}

/// Calculate Landauer minimum energy with explicit switching frequency dependence.
pub fn landauer_min_energy_freq(erased_bits: usize, temp: Kelvin, freq_hz: f64) -> Joules {
    let quasistatic_e_per_bit = BOLTZMANN_K * temp.0 * std::f64::consts::LN_2;
    // Finite-time switching penalty factor: scaling with switching frequency
    let finite_time_factor = 1.0 + (freq_hz * 1.0e-10); // ~1.35x at 3.5 GHz
    Joules(quasistatic_e_per_bit * (erased_bits as f64) * finite_time_factor)
}


/// Verify if a proposed energy allocation satisfies Landauer's Principle at a given switching frequency
pub fn check_landauer_limit_freq(
    erased_bits: usize,
    supplied_energy: Joules,
    temp: Kelvin,
    freq_hz: f64,
) -> Result<(), ThermoSimError> {
    let min_required = landauer_min_energy_freq(erased_bits, temp, freq_hz);
    if supplied_energy < min_required {
        Err(ThermoSimError::LandauerLimitViolation {
            erased_bits,
            supplied_energy,
            min_required_energy: min_required,
        })
    } else {
        Ok(())
    }
}

/// Verify if a proposed energy allocation satisfies Landauer's Principle
pub fn check_landauer_limit(
    erased_bits: usize,
    supplied_energy: Joules,
    temp: Kelvin,
) -> Result<(), ThermoSimError> {
    check_landauer_limit_freq(erased_bits, supplied_energy, temp, 3.5e9)
}

/// Calculate minimum RC propagation delay across an interconnect wire of given length.
/// Incorporates repeater buffer insertion (linearizing delay scaling) and THz skin-effect high-frequency resistance.
pub fn check_rc_propagation_delay(
    length: Meters,
    clock_period: Seconds,
) -> Result<(), ThermoSimError> {
    let length_mm = length.0 * 1000.0;
    
    // High-frequency skin-effect resistance scaling R(f) ~ R_0 * (1 + 0.15 * sqrt(f_GHz))
    let freq_ghz = (1.0 / clock_period.0.max(1.0e-13)) / 1.0e9;
    let skin_effect_mult = 1.0 + 0.15 * freq_ghz.sqrt();
    let r_wire = 100.0 * length_mm * skin_effect_mult; // Ohms
    let c_wire = 0.2e-12 * length_mm; // Farads
    
    // Repeater-buffered interconnect delay scaling: linear delay per segment
    // tau_buffered = 2.5 * sqrt(r_gate * c_gate * r_wire * c_wire)
    let r_gate = 500.0; // 5nm FinFET driver resistance (Ohms)
    let c_gate = 1.0e-15; // 5nm FinFET gate capacitance (Farads)
    
    let tau_delay = 2.5 * (r_gate * c_gate * r_wire * c_wire).sqrt();
    let min_delay = Seconds(tau_delay);

    if clock_period < min_delay {
        Err(ThermoSimError::PropagationDelayViolation {
            wire_length: length,
            clock_period,
            min_rc_delay: min_delay,
        })
    } else {
        Ok(())
    }
}
