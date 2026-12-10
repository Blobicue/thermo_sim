use crate::physics::constants::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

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
    /// Per-cell Random Dopant Fluctuation (RDF) SNM degradation variance (Volts)
    pub rdf_snm_penalty: Volts,
}

impl Default for SramCell6T {
    fn default() -> Self {
        Self {
            node_a_high: false,
            capacitance: Farads(0.48e-15),
            rdf_snm_penalty: Volts(0.010),
        }
    }
}

impl SramCell6T {
    pub fn new(initial_bit: bool) -> Self {
        Self {
            node_a_high: initial_bit,
            capacitance: Farads(0.48e-15),
            rdf_snm_penalty: Volts(0.010),
        }
    }

    /// Read the bit out onto bitlines, modeling differential voltage swing, Johnson-Nyquist thermal noise,
    /// unselected cell column sub-threshold leakage noise, RDF SNM margin loss, and read disturb.
    pub fn read_bitline_temp(
        &self,
        bitline_discharge_time: Seconds,
        temp: Kelvin,
    ) -> Result<bool, ThermoSimError> {
        let i_cell = 52.0e-6; // 52 µA active cell read current
        let c_bitline = 100.0e-15; // 100 fF bitline capacitance

        // Effective cell wordline activation pulse width (200 ps nominal)
        let cell_pulse_width = bitline_discharge_time.0.min(0.20e-9);

        // Raw cell differential discharge voltage
        let raw_delta_v = (i_cell * cell_pulse_width) / c_bitline;

        // Sub-threshold leakage current from unselected cells on the shared bitline column (e.g. 5 nA per unselected cell)
        let i_unselected_leakage =
            5.0e-9 * (UNSELECTED_CELLS_PER_COLUMN as f64) * (temp.0 / 300.15).powi(2);
        let leakage_v_drop = (i_unselected_leakage * cell_pulse_width) / c_bitline;

        // Johnson-Nyquist thermal noise RMS voltage: V_n = sqrt(4 * k_B * T * R_bitline * Delta_f)
        let r_bitline = 150.0; // 150 Ohm bitline resistance
        let delta_f = 0.5 / cell_pulse_width.max(1.0e-12);
        let v_thermal_noise = (4.0 * BOLTZMANN_K * temp.0 * r_bitline * delta_f).sqrt();

        // Per-cell Random Dopant Fluctuation (RDF) Static Noise Margin (SNM) voltage penalty
        let snm_noise_penalty = self.rdf_snm_penalty.0;

        let net_delta_v =
            (raw_delta_v - leakage_v_drop - v_thermal_noise - snm_noise_penalty).max(0.0);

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

    pub fn read_bitline(&self, bitline_discharge_time: Seconds) -> Result<bool, ThermoSimError> {
        self.read_bitline_temp(bitline_discharge_time, Kelvin(ROOM_TEMP_KELVIN))
    }
}
