//! Reversible Logic Gates & Sub-Landauer Adiabatic Clocking Primitives (`reversible_gate`)
//!
//! Models information-preserving bijective quantum/classical logic gates (Fredkin CSWAP, Toffoli CCNOT)
//! and Bennett adiabatic charge recovery pipelines, operating below the standard irreversible Landauer erasure floor.

use crate::types::units::{Joules, Kelvin};
use std::f64::consts::LN_2;

pub const BOLTZMANN_K: f64 = 1.380649e-23;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReversibleGateType {
    FredkinCSwap,   // Controlled SWAP (conserves Hamming weight of 1s and 0s)
    ToffoliCCNot,   // Controlled-Controlled NOT (universal reversible gate)
    FeynmanCNot,    // Controlled NOT (reversible fan-out / XOR)
    BennettClocking,// Adiabatic reversible charge recovery
}

#[derive(Debug, Clone)]
pub struct ReversibleGateEngine {
    pub temperature_k: Kelvin,
    pub adiabatic_recovery_efficiency: f64, // e.g. 95% charge recovery
    pub total_erased_bits_count: u64,
}

impl Default for ReversibleGateEngine {
    fn default() -> Self {
        Self {
            temperature_k: Kelvin(300.0),
            adiabatic_recovery_efficiency: 0.95,
            total_erased_bits_count: 0,
        }
    }
}

impl ReversibleGateEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Calculate the thermodynamic entropy generation / erasure energy in Joules
    /// For reversible gates, ΔS = 0 and Landauer erasure cost is exactly 0.0 Joules.
    pub fn calculate_erasure_dissipation(&mut self, is_reversible: bool, erased_bits: u64) -> Joules {
        if is_reversible {
            // Information is conserved bijectively -> Zero Landauer dissipation!
            Joules(0.0)
        } else {
            self.total_erased_bits_count += erased_bits;
            let landauer_limit_per_bit = BOLTZMANN_K * self.temperature_k.0 * LN_2;
            Joules(landauer_limit_per_bit * (erased_bits as f64))
        }
    }

    /// Execute 512-bit Fredkin Controlled SWAP (CSWAP)
    /// If control bit is true, swaps bit_a and bit_b. Conserves total Hamming weight.
    pub fn execute_fredkin_cswap_512(
        &mut self,
        control: &[bool; 512],
        a: &mut [bool; 512],
        b: &mut [bool; 512],
    ) -> (Joules, bool) {
        for i in 0..512 {
            if control[i] {
                let temp = a[i];
                a[i] = b[i];
                b[i] = temp;
            }
        }
        // Dissipates only adiabatic resistance losses, 0.0 Landauer bit erasure
        let adiabatic_loss = Joules(1.5e-16 * (1.0 - self.adiabatic_recovery_efficiency));
        (adiabatic_loss, true)
    }

    /// Execute 512-bit Toffoli Controlled-Controlled NOT (CCNOT)
    /// c = c ^ (a & b). Bijective and self-inverse.
    pub fn execute_toffoli_ccnot_512(
        &mut self,
        a: &[bool; 512],
        b: &[bool; 512],
        target_c: &mut [bool; 512],
    ) -> (Joules, bool) {
        for i in 0..512 {
            target_c[i] ^= a[i] && b[i];
        }
        let adiabatic_loss = Joules(2.1e-16 * (1.0 - self.adiabatic_recovery_efficiency));
        (adiabatic_loss, true)
    }
}
