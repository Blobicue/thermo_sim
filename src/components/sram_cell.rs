//! Physical Model of a 6T-SRAM Storage Cell & Differential Sense Amplifier
//!
//! Models 6T SRAM cell bitline discharge dynamics, column leakage noise from unselected cells,
//! Random Dopant Fluctuation (RDF) SNM degradation, and sense amplifier latching thresholds.

use crate::types::units::*;
use crate::types::errors::ThermoSimError;

/// Minimum differential voltage required for a sense amplifier to latch without noise bitflip (80 mV)
pub const MIN_SENSE_THRESHOLD_VOLTS: f64 = 0.080;

/// Number of unselected cells sharing the same column bitline (512-bit x 2 array)
pub const UNSELECTED_CELLS_PER_COLUMN: usize = 1023;

#[derive(Debug, Clone)]
pub struct SramCell6T {
    /// True if storing bit 1 (1.10V at Node A), False if bit 0 (0.00V at Node A)
    pub node_a_high: bool,
    /// Gate capacitance of storage node (typical ~0.48 fF)
    pub capacitance: Farads,
}

impl Default for SramCell6T {
    fn default() -> Self {
        Self {
            node_a_high: false,
            capacitance: Farads(0.48e-15),
        }
    }
}

impl SramCell6T {
    pub fn new(initial_bit: bool) -> Self {
        Self {
            node_a_high: initial_bit,
            capacitance: Farads(0.48e-15),
        }
    }

    /// Read the bit out onto bitlines, modeling differential voltage swing,
    /// unselected cell column sub-threshold leakage noise, and RDF SNM margin loss.
    pub fn read_bitline(&self, bitline_discharge_time: Seconds) -> Result<bool, ThermoSimError> {
        let i_cell = 50.0e-6; // 50 µA active cell read current
        let c_bitline = 100.0e-15; // 100 fF bitline capacitance
        
        // Raw cell differential discharge voltage
        let raw_delta_v = (i_cell * bitline_discharge_time.0) / c_bitline;
        
        // Sub-threshold leakage current from unselected cells on the shared bitline column (e.g. 5 nA per unselected cell)
        let i_unselected_leakage = 5.0e-9 * (UNSELECTED_CELLS_PER_COLUMN as f64);
        let leakage_v_drop = (i_unselected_leakage * bitline_discharge_time.0) / c_bitline;
        
        // Random Dopant Fluctuation (RDF) Static Noise Margin (SNM) voltage penalty (~10 mV)
        let snm_noise_penalty = 0.010;
        
        let net_delta_v = (raw_delta_v - leakage_v_drop - snm_noise_penalty).max(0.0);

        let delta_v_unit = Volts(net_delta_v);
        let min_threshold = Volts(MIN_SENSE_THRESHOLD_VOLTS);

        if delta_v_unit < min_threshold {
            return Err(ThermoSimError::SenseAmplifierUnderflow {
                bitline_delta_v: delta_v_unit,
                min_threshold,
            });
        }

        Ok(self.node_a_high)
    }
}
