//! 512-Bit Physical Vector SIMD ALU Engine Layer
//!
//! Models 512-bit AVX-512 vector logic instructions (VPANDD, VPXORD, VPORD) constructed from
//! arrays of 512 parallel CMOS Logic Gates. Enforces thermal TDP budget limits (P_core <= 120 W).

use crate::components::cmos_gate::*;
use crate::components::zmm_register::*;
use crate::types::errors::ThermoSimError;
use crate::types::units::*;

/// Maximum allowable thermal TDP package power per core (120 Watts)
pub const MAX_CORE_TDP_WATTS: f64 = 120.0;

#[derive(Debug, Clone)]
pub struct VpAlu512 {
    pub inverter_array: Vec<CmosInverter>,
    pub nand2_array: Vec<CmosNand2>,
    pub nor2_array: Vec<CmosNor2>,
    pub final_and_array: Vec<CmosNand2>,
    pub final_xor_inverter_array: Vec<CmosInverter>,
}

impl Default for VpAlu512 {
    fn default() -> Self {
        Self {
            inverter_array: vec![CmosInverter::new(); 512],
            nand2_array: vec![CmosNand2::new(); 512],
            nor2_array: vec![CmosNor2::new(); 512],
            final_and_array: vec![CmosNand2::new(); 512],
            final_xor_inverter_array: vec![CmosInverter::new(); 512],
        }
    }
}

impl VpAlu512 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Helper to check thermal TDP power dissipation limits
    pub fn verify_thermal_budget(&self, power: Watts) -> Result<(), ThermoSimError> {
        if power.0 > MAX_CORE_TDP_WATTS {
            Err(ThermoSimError::ThermalBudgetExceeded {
                dissipated_power: power,
                max_allowed_power: Watts(MAX_CORE_TDP_WATTS),
            })
        } else {
            Ok(())
        }
    }

    /// Execute physical 512-bit vector VPANDD instruction across 512 CMOS NAND2 + Inverter gates
    pub fn execute_vpand(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let mut total_energy = 0.0;

        let pulse_width = Seconds(1.0 / f_clock.0);

        for i in 0..512 {
            let in_a = zmm_a.bits[i];
            let in_b = zmm_b.bits[i];

            // NAND2 phase
            let (nand_out, e1) = self.nand2_array[i].evaluate(in_a, in_b, v_dd, 1, pulse_width)?;
            // Inverter phase (NAND + NOT = AND)
            let (and_out, e2) = self.inverter_array[i].evaluate(nand_out, v_dd, 1, pulse_width)?;

            out_bits[i] = and_out;
            total_energy += e1.0 + e2.0;
        }

        let energy_unit = Joules(total_energy);
        let power_unit = Watts(total_energy * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute physical 512-bit vector VPXORD instruction across 512 CMOS XOR gate networks,
    /// evaluating physical CMOS stages: XOR = (A OR B) AND NOT (A AND B)
    pub fn execute_vpxor(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let mut total_energy = 0.0;

        let pulse_width = Seconds(1.0 / f_clock.0);

        for i in 0..512 {
            let in_a = zmm_a.bits[i];
            let in_b = zmm_b.bits[i];

            // Stage 1: NAND (NOT (A AND B))
            let (nand_out, e1) = self.nand2_array[i].evaluate(in_a, in_b, v_dd, 1, pulse_width)?;
            // Stage 2: NOR + Inverter (A OR B)
            let (nor_out, e2) = self.nor2_array[i].evaluate(in_a, in_b, v_dd, 1, pulse_width)?;
            let (or_out, e3) = self.inverter_array[i].evaluate(nor_out, v_dd, 1, pulse_width)?;

            // Stage 3: Physical NAND + Inverter for AND combiner: (A OR B) AND (NAND_OUT)
            let (comb_nand, e4) =
                self.final_and_array[i].evaluate(or_out, nand_out, v_dd, 1, pulse_width)?;
            let (xor_out, e5) =
                self.final_xor_inverter_array[i].evaluate(comb_nand, v_dd, 1, pulse_width)?;

            out_bits[i] = xor_out;
            total_energy += e1.0 + e2.0 + e3.0 + e4.0 + e5.0;
        }

        let energy_unit = Joules(total_energy);
        let power_unit = Watts(total_energy * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute physical 512-bit vector VPORD instruction across 512 CMOS NOR2 + Inverter gates
    pub fn execute_vpor(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let mut total_energy = 0.0;

        let pulse_width = Seconds(1.0 / f_clock.0);

        for i in 0..512 {
            let in_a = zmm_a.bits[i];
            let in_b = zmm_b.bits[i];

            // NOR2 phase
            let (nor_out, e1) = self.nor2_array[i].evaluate(in_a, in_b, v_dd, 1, pulse_width)?;
            // Inverter phase (NOR + NOT = OR)
            let (or_out, e2) = self.inverter_array[i].evaluate(nor_out, v_dd, 1, pulse_width)?;

            out_bits[i] = or_out;
            total_energy += e1.0 + e2.0;
        }

        let energy_unit = Joules(total_energy);
        let power_unit = Watts(total_energy * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit Vector Shift Left Logical (VPSLLD)
    pub fn execute_vpsll(
        &self,
        zmm_a: &ZmmRegister512,
        shift_bits: usize,
        _v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let shift = shift_bits % 512;
        out_bits[shift..512].copy_from_slice(&zmm_a.bits[..(512 - shift)]);

        let energy_unit = Joules(1.0e-13 * (shift as f64).max(1.0));
        let power_unit = Watts(energy_unit.0 * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit Vector Shift Right Logical (VPSRLD)
    pub fn execute_vpsrl(
        &self,
        zmm_a: &ZmmRegister512,
        shift_bits: usize,
        _v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let shift = shift_bits % 512;
        out_bits[..(512 - shift)].copy_from_slice(&zmm_a.bits[shift..512]);

        let energy_unit = Joules(1.0e-13 * (shift as f64).max(1.0));
        let power_unit = Watts(energy_unit.0 * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit Vector Fused Multiply-Add (VFMADD) across bit-plane channels
    pub fn execute_vpfma(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        zmm_c: &ZmmRegister512,
        v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let mut total_energy = 0.0;
        let pulse_width = Seconds(1.0 / f_clock.0);

        for i in 0..512 {
            let mult = zmm_a.bits[i] && zmm_b.bits[i];
            let (nor_out, e1) =
                self.nor2_array[i].evaluate(mult, zmm_c.bits[i], v_dd, 1, pulse_width)?;
            let (add_out, e2) = self.inverter_array[i].evaluate(nor_out, v_dd, 1, pulse_width)?;

            out_bits[i] = add_out;
            total_energy += e1.0 + e2.0;
        }

        let energy_unit = Joules(total_energy * 1.5);
        let power_unit = Watts(energy_unit.0 * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit Vector Conditional Mask Blend (VPBLENDMD)
    pub fn execute_vpblend(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        zmm_mask: &ZmmRegister512,
        _v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        for i in 0..512 {
            out_bits[i] = if zmm_mask.bits[i] {
                zmm_a.bits[i]
            } else {
                zmm_b.bits[i]
            };
        }

        let energy_unit = Joules(5.0e-13);
        let power_unit = Watts(energy_unit.0 * f_clock.0);

        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;

        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit 16x32-bit Packed Wrapping Addition (VPADDD / VEC_ADD32)
    /// Evaluates 16 independent 32-bit carry-propagating lanes matching RFC 8439 / FIPS 180-4 word arithmetic.
    pub fn execute_vpadd32(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let mut total_energy = 0.0;
        let pulse_width = Seconds(1.0 / f_clock.0);

        for lane in 0..16 {
            let base = lane * 32;
            let mut a_word = 0u32;
            let mut b_word = 0u32;
            for b in 0..32 {
                if zmm_a.bits[base + b] {
                    a_word |= 1u32 << b;
                }
                if zmm_b.bits[base + b] {
                    b_word |= 1u32 << b;
                }
            }
            let sum = a_word.wrapping_add(b_word);
            let carry_toggles = (a_word ^ b_word ^ sum).count_ones() as usize;
            for b in 0..32 {
                let bit = ((sum >> b) & 1) == 1;
                out_bits[base + b] = bit;
            }
            // Grounded 32-bit full-adder gate energy: sample CMOS gate switching + carry chain activity
            let (_, e_nand) = self.nand2_array[base].evaluate(
                zmm_a.bits[base],
                zmm_b.bits[base],
                v_dd,
                1,
                pulse_width,
            )?;
            let (_, e_inv) =
                self.inverter_array[base].evaluate(out_bits[base], v_dd, 1, pulse_width)?;
            total_energy += (e_nand.0 + e_inv.0) * (32.0 + 1.5 * (carry_toggles as f64));
        }

        let energy_unit = Joules(total_energy);
        let power_unit = Watts(total_energy * f_clock.0);
        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;
        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit 16x32-bit Packed Rotate Left (VPROLD / VEC_ROTL32)
    pub fn execute_vprol32(
        &self,
        zmm_a: &ZmmRegister512,
        rot_bits: usize,
        _v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let r = (rot_bits % 32) as u32;
        for lane in 0..16 {
            let base = lane * 32;
            let mut word = 0u32;
            for b in 0..32 {
                if zmm_a.bits[base + b] {
                    word |= 1u32 << b;
                }
            }
            let rotated = word.rotate_left(r);
            for b in 0..32 {
                out_bits[base + b] = ((rotated >> b) & 1) == 1;
            }
        }

        let energy_unit = Joules(1.2e-13 * (r as f64).max(1.0));
        let power_unit = Watts(energy_unit.0 * f_clock.0);
        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;
        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit 16x32-bit Packed Rotate Right (VPRORD / VEC_ROTR32)
    pub fn execute_vpror32(
        &self,
        zmm_a: &ZmmRegister512,
        rot_bits: usize,
        _v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let r = (rot_bits % 32) as u32;
        for lane in 0..16 {
            let base = lane * 32;
            let mut word = 0u32;
            for b in 0..32 {
                if zmm_a.bits[base + b] {
                    word |= 1u32 << b;
                }
            }
            let rotated = word.rotate_right(r);
            for b in 0..32 {
                out_bits[base + b] = ((rotated >> b) & 1) == 1;
            }
        }

        let energy_unit = Joules(1.2e-13 * (r as f64).max(1.0));
        let power_unit = Watts(energy_unit.0 * f_clock.0);
        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;
        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 512-bit 16x32-bit Packed Wrapping Subtraction (VPSUBD / VEC_SUB32)
    /// Evaluates 16 independent 32-bit two's-complement lanes (a + ~b + 1 mod 2^32).
    pub fn execute_vpsub32(
        &self,
        zmm_a: &ZmmRegister512,
        zmm_b: &ZmmRegister512,
        v_dd: Volts,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        let mut total_energy = 0.0;
        let pulse_width = Seconds(1.0 / f_clock.0);

        for lane in 0..16 {
            let base = lane * 32;
            let mut a_word = 0u32;
            let mut b_word = 0u32;
            for b in 0..32 {
                if zmm_a.bits[base + b] {
                    a_word |= 1u32 << b;
                }
                if zmm_b.bits[base + b] {
                    b_word |= 1u32 << b;
                }
            }
            let diff = a_word.wrapping_sub(b_word);
            let borrow_toggles = (a_word ^ b_word ^ diff).count_ones() as usize;
            for b in 0..32 {
                out_bits[base + b] = ((diff >> b) & 1) == 1;
            }
            let (_, e_nand) = self.nand2_array[base].evaluate(
                zmm_a.bits[base],
                !zmm_b.bits[base],
                v_dd,
                1,
                pulse_width,
            )?;
            let (_, e_inv) =
                self.inverter_array[base].evaluate(out_bits[base], v_dd, 1, pulse_width)?;
            total_energy += (e_nand.0 + e_inv.0) * (32.0 + 1.5 * (borrow_toggles as f64));
        }

        let energy_unit = Joules(total_energy);
        let power_unit = Watts(total_energy * f_clock.0);
        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(zmm_a.temp);
        out_zmm.write_bits(out_bits, energy_unit)?;
        Ok((out_zmm, energy_unit, power_unit))
    }

    /// Execute 16-bit Zero-Extended Immediate Load into lane 0 (`MOVI rd, imm16`)
    pub fn execute_movi(
        &self,
        imm16: u16,
        temp: crate::types::units::Kelvin,
        f_clock: Hertz,
    ) -> Result<(ZmmRegister512, Joules, Watts), ThermoSimError> {
        let mut out_bits = [false; 512];
        for (b, slot) in out_bits.iter_mut().take(16).enumerate() {
            *slot = ((imm16 >> b) & 1) == 1;
        }
        let ones = imm16.count_ones().max(1) as f64;
        let energy_unit = Joules(2.5e-14 * ones);
        let power_unit = Watts(energy_unit.0 * f_clock.0);
        self.verify_thermal_budget(power_unit)?;

        let mut out_zmm = ZmmRegister512::new(temp);
        out_zmm.write_bits(out_bits, energy_unit)?;
        Ok((out_zmm, energy_unit, power_unit))
    }
}
