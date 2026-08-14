//! Algorithmic Thermodynamic Complexity Engine (`thermo_complexity`)
//!
//! Classifies computational algorithms by their irreducible physical entropy generation (ΔS)
//! and Joule dissipation curve K_thermo(P) over input size N, unifying physics and computational complexity.

pub const BOLTZMANN_K: f64 = 1.380649e-23;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermoComplexityClass {
    SubLandauerReversible, // ΔS = 0, E(N) -> 0
    PThermodynamic,        // E(N) in O(N^k) Joules
    NPThermodynamic,       // E(N) in O(2^N) Joules
    ExpThermodynamic,      // E(N) in O(2^(2^N)) Joules
}

#[derive(Debug, Clone)]
pub struct ComplexityMetrics {
    pub complexity_class: ThermoComplexityClass,
    pub input_size_n: usize,
    pub total_erased_bits: u64,
    pub physical_entropy_joules_per_kelvin: f64,
    pub total_dissipated_energy_joules: f64,
}

#[derive(Debug, Clone)]
pub struct ThermodynamicComplexityAnalyzer {
    pub ambient_temperature_k: f64,
    pub total_analyzed_algorithms_count: usize,
}

impl Default for ThermodynamicComplexityAnalyzer {
    fn default() -> Self {
        Self {
            ambient_temperature_k: 300.0,
            total_analyzed_algorithms_count: 0,
        }
    }
}

impl ThermodynamicComplexityAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Analyze the thermodynamic energy & entropy scaling curve for an algorithm
    pub fn analyze_algorithm_complexity(
        &mut self,
        class: ThermoComplexityClass,
        input_size_n: usize,
    ) -> ComplexityMetrics {
        let (erased_bits, dissipated_joules) = match class {
            ThermoComplexityClass::SubLandauerReversible => {
                (0u64, 1.2e-18 * (input_size_n as f64))
            }
            ThermoComplexityClass::PThermodynamic => {
                let n = input_size_n as f64;
                let bits = (n * (n.max(2.0)).log2()) as u64;
                let energy = (bits as f64) * 2.87e-21 + (n * 1.5e-12);
                (bits, energy)
            }
            ThermoComplexityClass::NPThermodynamic => {
                let n = (input_size_n.min(30)) as f64;
                let bits = (2.0f64.powf(n)) as u64;
                let energy = (bits as f64) * 2.87e-21 + (bits as f64 * 3.5e-14);
                (bits, energy)
            }
            ThermoComplexityClass::ExpThermodynamic => {
                let n = (input_size_n.min(15)) as f64;
                let bits = (2.0f64.powf(2.0f64.powf(n.min(5.0)))) as u64;
                let energy = (bits as f64) * 2.87e-21;
                (bits, energy)
            }
        };

        let entropy_j_per_k = (erased_bits as f64) * BOLTZMANN_K * std::f64::consts::LN_2;
        self.total_analyzed_algorithms_count += 1;

        ComplexityMetrics {
            complexity_class: class,
            input_size_n,
            total_erased_bits: erased_bits,
            physical_entropy_joules_per_kelvin: entropy_j_per_k,
            total_dissipated_energy_joules: dissipated_joules,
        }
    }
}
