//! Physical Model of a 512-bit ZMM Vector Register (D-Flip-Flop Array)

use crate::physics::constants::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

#[derive(Debug, Clone)]
pub struct ZmmRegister512 {
    /// The 512 individual bit states
    pub bits: [bool; 512],
    /// Operating Temperature
    pub temp: Kelvin,
}

impl Default for ZmmRegister512 {
    fn default() -> Self {
        Self {
            bits: [false; 512],
            temp: Kelvin(ROOM_TEMP_KELVIN),
        }
    }
}

impl ZmmRegister512 {
    pub fn new(temp: Kelvin) -> Self {
        Self {
            bits: [false; 512],
            temp,
        }
    }

    /// Overwrite/erase register state with a new 512-bit value, enforcing Landauer Energy verification
    pub fn write_bits(
        &mut self,
        new_bits: [bool; 512],
        energy_supplied: Joules,
    ) -> Result<(), ThermoSimError> {
        let mut modified_bits = 0;
        for i in 0..512 {
            if self.bits[i] != new_bits[i] {
                modified_bits += 1;
            }
        }
        let erased_bits = modified_bits.max(1);

        // Enforce Landauer's thermodynamic limit
        check_landauer_limit(erased_bits, energy_supplied, self.temp)?;

        // Update register state
        self.bits = new_bits;
        Ok(())
    }

    /// Perform a 512-bit SIMD bitwise XOR with another register (VPXORD)
    pub fn simd_xor(&self, rhs: &Self) -> [bool; 512] {
        let mut out = [false; 512];
        for i in 0..512 {
            out[i] = self.bits[i] ^ rhs.bits[i];
        }
        out
    }

    /// Perform a 512-bit SIMD bitwise AND with another register (VPANDD)
    pub fn simd_and(&self, rhs: &Self) -> [bool; 512] {
        let mut out = [false; 512];
        for i in 0..512 {
            out[i] = self.bits[i] & rhs.bits[i];
        }
        out
    }
}
