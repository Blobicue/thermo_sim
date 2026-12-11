//! Human-Readable `.thermo` Assembly Language Parser & Disassembler (`thermo_asm`)
//!
//! Parses RISC-style `.thermo` assembly source files into executable `ThermoProgram`s
//! with initial L1 SRAM and register seeds, label resolution, and line-numbered diagnostics.
//!
//! Supported syntax:
//! - Comments: `; ...`, `# ...`, `// ...`
//! - Directives:
//!   - `.name "My Program"` (or `.name MyProgram`)
//!   - `.l1 <line_idx> <u64_hex_or_dec>`   (seeds low 64 bits of L1 cache line, zero-extended to 512b)
//!   - `.l2 <line_idx> <u64_hex_or_dec>`   (seeds low 64 bits of L2 cache line, zero-extended to 512b)
//!   - `.reg <r0..r7> <u64_hex_or_dec>`    (seeds low 64 bits of ZMM register, zero-extended to 512b)
//! - Labels: `loop:` (on its own line or before an instruction)
//! - Registers: `r0`..`r7` or `zmm0`..`zmm7` (case-insensitive)
//! - Instructions: `NOP`, `VEC_AND`, `VEC_XOR`, `VEC_OR`, `VEC_SLL`, `VEC_SRL`, `VEC_FMA`,
//!   `VEC_BLEND`, `VEC_ADD32`, `VEC_SUB32`, `VEC_ROTL32`, `VEC_ROTR32`, `MOVI`, `LOAD_L1`,
//!   `LOAD_L1_IND`, `LOAD_L2`, `LOAD_L3`, `STORE_L1`, `STORE_L1_IND`, `JNZ`, `HALT`

use crate::engine::clock_stepper::ClockCycleEngine;
use crate::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use crate::types::errors::ThermoSimError;
use crate::types::units::Joules;
use std::collections::{BTreeMap, HashMap};

/// Initial architectural memory & register seeds declared in a `.thermo` source file
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramSeeds {
    pub l1_lines: BTreeMap<usize, u64>,
    pub l2_lines: BTreeMap<usize, u64>,
    pub registers: BTreeMap<usize, u64>,
}

/// Assembled `.thermo` program ready for `ClockCycleEngine` execution or `ThermoCore` RTL co-sim
#[derive(Debug, Clone)]
pub struct AssembledThermoProgram {
    pub program: ThermoProgram,
    pub seeds: ProgramSeeds,
    pub labels: BTreeMap<String, usize>,
}

/// Line-numbered assembly error
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThermoAsmError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ThermoAsmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ThermoAsmError {}

/// Convert a 64-bit word into a 512-bit register/cache-line payload (lane 0 = word, lanes 1..7 = 0)
pub fn u64_to_bits512(word: u64) -> [bool; 512] {
    let mut bits = [false; 512];
    for (b, slot) in bits.iter_mut().take(64).enumerate() {
        *slot = ((word >> b) & 1) == 1;
    }
    bits
}

/// Extract the low 64-bit word (lane 0) from a 512-bit register/cache-line payload
pub fn bits512_to_u64(bits: &[bool; 512]) -> u64 {
    let mut word = 0u64;
    for (b, &bit) in bits.iter().take(64).enumerate() {
        if bit {
            word |= 1u64 << b;
        }
    }
    word
}

impl AssembledThermoProgram {
    /// Apply all `.l1`, `.l2`, and `.reg` seed directives to a fresh `ClockCycleEngine`
    pub fn apply_seeds_to_engine(
        &self,
        engine: &mut ClockCycleEngine,
    ) -> Result<(), ThermoSimError> {
        for (&line_idx, &word) in &self.seeds.l1_lines {
            engine.processor.cores[0].memory.l1.write_line(
                line_idx,
                u64_to_bits512(word),
                Joules(1.0e-12),
            )?;
        }
        for (&line_idx, &word) in &self.seeds.l2_lines {
            engine.processor.cores[0]
                .memory
                .l2
                .write_line(line_idx, u64_to_bits512(word));
        }
        for (&reg_idx, &word) in &self.seeds.registers {
            engine.processor.cores[0].zmm_registers[reg_idx]
                .write_bits(u64_to_bits512(word), Joules(1.0e-15))?;
        }
        Ok(())
    }

    /// Format this assembled program back into canonical `.thermo` assembly source
    pub fn format_assembly(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(".name \"{}\"\n", self.program.name));
        for (&idx, &val) in &self.seeds.l1_lines {
            out.push_str(&format!(".l1 {} 0x{:016X}\n", idx, val));
        }
        for (&idx, &val) in &self.seeds.l2_lines {
            out.push_str(&format!(".l2 {} 0x{:016X}\n", idx, val));
        }
        for (&reg, &val) in &self.seeds.registers {
            out.push_str(&format!(".reg r{} 0x{:016X}\n", reg, val));
        }
        out.push('\n');

        let mut pc_to_labels: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        for (lbl, &pc) in &self.labels {
            pc_to_labels.entry(pc).or_default().push(lbl.as_str());
        }

        for (pc, instr) in self.program.instructions.iter().enumerate() {
            if let Some(lbls) = pc_to_labels.get(&pc) {
                for l in lbls {
                    out.push_str(&format!("{}:\n", l));
                }
            }
            out.push_str("    ");
            out.push_str(&format_opcode(&instr.opcode));
            out.push('\n');
        }
        out
    }
}

fn format_opcode(op: &ThermoOpcode) -> String {
    match op {
        ThermoOpcode::Nop => "NOP".to_string(),
        ThermoOpcode::Lfence => "LFENCE".to_string(),
        ThermoOpcode::VecAnd {
            dest_reg,
            src1_reg,
            src2_reg,
        } => format!("VEC_AND r{}, r{}, r{}", dest_reg, src1_reg, src2_reg),
        ThermoOpcode::VecXor {
            dest_reg,
            src1_reg,
            src2_reg,
        } => format!("VEC_XOR r{}, r{}, r{}", dest_reg, src1_reg, src2_reg),
        ThermoOpcode::VecOr {
            dest_reg,
            src1_reg,
            src2_reg,
        } => format!("VEC_OR r{}, r{}, r{}", dest_reg, src1_reg, src2_reg),
        ThermoOpcode::VecSll {
            dest_reg,
            src_reg,
            shift_bits,
        } => format!("VEC_SLL r{}, r{}, {}", dest_reg, src_reg, shift_bits),
        ThermoOpcode::VecSrl {
            dest_reg,
            src_reg,
            shift_bits,
        } => format!("VEC_SRL r{}, r{}, {}", dest_reg, src_reg, shift_bits),
        ThermoOpcode::VecFma {
            dest_reg,
            src1_reg,
            src2_reg,
            src3_reg,
        } => format!(
            "VEC_FMA r{}, r{}, r{}, r{}",
            dest_reg, src1_reg, src2_reg, src3_reg
        ),
        ThermoOpcode::VecBlend {
            dest_reg,
            src1_reg,
            src2_reg,
            mask_reg,
        } => format!(
            "VEC_BLEND r{}, r{}, r{}, r{}",
            dest_reg, src1_reg, src2_reg, mask_reg
        ),
        ThermoOpcode::VecAdd32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => format!("VEC_ADD32 r{}, r{}, r{}", dest_reg, src1_reg, src2_reg),
        ThermoOpcode::VecRotl32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => format!("VEC_ROTL32 r{}, r{}, {}", dest_reg, src_reg, rot_bits),
        ThermoOpcode::VecRotr32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => format!("VEC_ROTR32 r{}, r{}, {}", dest_reg, src_reg, rot_bits),
        ThermoOpcode::VecSub32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => format!("VEC_SUB32 r{}, r{}, r{}", dest_reg, src1_reg, src2_reg),
        ThermoOpcode::Movi { dest_reg, imm16 } => format!("MOVI r{}, 0x{:04X}", dest_reg, imm16),
        ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => {
            format!("LOAD_L1_IND r{}, r{}", dest_reg, addr_reg)
        }
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
            format!("STORE_L1_IND r{}, r{}", src_reg, addr_reg)
        }
        ThermoOpcode::LoadL1 {
            dest_reg,
            cache_line_idx,
        } => format!("LOAD_L1 r{}, {}", dest_reg, cache_line_idx),
        ThermoOpcode::LoadL2 {
            dest_reg,
            cache_line_idx,
        } => format!("LOAD_L2 r{}, {}", dest_reg, cache_line_idx),
        ThermoOpcode::LoadL3 {
            dest_reg,
            cache_line_idx,
        } => format!("LOAD_L3 r{}, {}", dest_reg, cache_line_idx),
        ThermoOpcode::StoreL1 {
            src_reg,
            cache_line_idx,
        } => format!("STORE_L1 r{}, {}", src_reg, cache_line_idx),
        ThermoOpcode::Jnz { reg, target_pc } => format!("JNZ r{}, {}", reg, target_pc),
        ThermoOpcode::Halt => "HALT".to_string(),
        other => format!("; unsupported {:?}", other),
    }
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            in_quotes = !in_quotes;
        } else if !in_quotes {
            if b == b';' || b == b'#' {
                return &line[..i];
            }
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                return &line[..i];
            }
        }
    }
    line
}

fn parse_register(tok: &str, line: usize) -> Result<usize, ThermoAsmError> {
    let lower = tok.trim().to_ascii_lowercase();
    let num_str = lower
        .strip_prefix("zmm")
        .or_else(|| lower.strip_prefix('r'))
        .ok_or_else(|| ThermoAsmError {
            line,
            message: format!("expected register r0..r7 or zmm0..zmm7, got '{}'", tok),
        })?;
    let idx = num_str.parse::<usize>().map_err(|_| ThermoAsmError {
        line,
        message: format!("invalid register index in '{}'", tok),
    })?;
    if idx >= 8 {
        return Err(ThermoAsmError {
            line,
            message: format!("register index {} out of range (must be 0..=7)", idx),
        });
    }
    Ok(idx)
}

fn parse_u64_literal(tok: &str, line: usize) -> Result<u64, ThermoAsmError> {
    let clean: String = tok.trim().chars().filter(|&c| c != '_').collect();
    if let Some(hex) = clean
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16).map_err(|_| ThermoAsmError {
            line,
            message: format!("invalid hex literal '{}'", tok),
        })
    } else if let Some(bin) = clean
        .strip_prefix("0b")
        .or_else(|| clean.strip_prefix("0B"))
    {
        u64::from_str_radix(bin, 2).map_err(|_| ThermoAsmError {
            line,
            message: format!("invalid binary literal '{}'", tok),
        })
    } else {
        clean.parse::<u64>().map_err(|_| ThermoAsmError {
            line,
            message: format!("invalid integer literal '{}'", tok),
        })
    }
}

fn parse_usize_literal(tok: &str, line: usize) -> Result<usize, ThermoAsmError> {
    let v = parse_u64_literal(tok, line)?;
    usize::try_from(v).map_err(|_| ThermoAsmError {
        line,
        message: format!("integer '{}' exceeds platform usize", tok),
    })
}

fn tokenize_operands(rest: &str) -> Vec<&str> {
    rest.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Assemble a `.thermo` text assembly string into an executable `AssembledThermoProgram`
pub fn parse_thermo_assembly(source: &str) -> Result<AssembledThermoProgram, ThermoAsmError> {
    let mut name = "Untitled Thermo Program".to_string();
    let mut seeds = ProgramSeeds::default();
    let mut labels_map: HashMap<String, usize> = HashMap::new();
    let mut ordered_labels: BTreeMap<String, usize> = BTreeMap::new();

    // Pass 1: Collect directives, labels, and raw instruction lines
    let mut raw_instr_lines: Vec<(usize, String)> = Vec::new();

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let mut s = strip_comment(raw_line).trim();
        if s.is_empty() {
            continue;
        }

        // Handle directives starting with '.'
        if s.starts_with('.') {
            let mut parts = s.splitn(2, char::is_whitespace);
            let directive = parts.next().unwrap_or("").to_ascii_lowercase();
            let rest = parts.next().unwrap_or("").trim();
            match directive.as_str() {
                ".name" => {
                    let unquoted = rest
                        .strip_prefix('"')
                        .and_then(|r| r.strip_suffix('"'))
                        .unwrap_or(rest);
                    if unquoted.is_empty() {
                        return Err(ThermoAsmError {
                            line: line_no,
                            message: ".name directive requires a non-empty name".to_string(),
                        });
                    }
                    name = unquoted.to_string();
                }
                ".l1" => {
                    let ops = tokenize_operands(rest);
                    if ops.len() != 2 {
                        return Err(ThermoAsmError {
                            line: line_no,
                            message: ".l1 expects `<line_idx> <value>`".to_string(),
                        });
                    }
                    let line_idx = parse_usize_literal(ops[0], line_no)?;
                    if line_idx >= 128 {
                        return Err(ThermoAsmError {
                            line: line_no,
                            message: format!(
                                ".l1 index {} out of range (must be 0..=127)",
                                line_idx
                            ),
                        });
                    }
                    let val = parse_u64_literal(ops[1], line_no)?;
                    seeds.l1_lines.insert(line_idx, val);
                }
                ".l2" => {
                    let ops = tokenize_operands(rest);
                    if ops.len() != 2 {
                        return Err(ThermoAsmError {
                            line: line_no,
                            message: ".l2 expects `<line_idx> <value>`".to_string(),
                        });
                    }
                    let line_idx = parse_usize_literal(ops[0], line_no)?;
                    let val = parse_u64_literal(ops[1], line_no)?;
                    seeds.l2_lines.insert(line_idx, val);
                }
                ".reg" => {
                    let ops = tokenize_operands(rest);
                    if ops.len() != 2 {
                        return Err(ThermoAsmError {
                            line: line_no,
                            message: ".reg expects `<r0..r7> <value>`".to_string(),
                        });
                    }
                    let reg_idx = parse_register(ops[0], line_no)?;
                    let val = parse_u64_literal(ops[1], line_no)?;
                    seeds.registers.insert(reg_idx, val);
                }
                other => {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: format!("unknown directive '{}'", other),
                    });
                }
            }
            continue;
        }

        // Handle one or more `label:` prefixes
        loop {
            if let Some(colon_pos) = s.find(':') {
                let candidate = s[..colon_pos].trim();
                let valid_label = !candidate.is_empty()
                    && candidate
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_');
                if valid_label {
                    let pc = raw_instr_lines.len();
                    if labels_map.contains_key(candidate) {
                        return Err(ThermoAsmError {
                            line: line_no,
                            message: format!("duplicate label '{}'", candidate),
                        });
                    }
                    labels_map.insert(candidate.to_string(), pc);
                    ordered_labels.insert(candidate.to_string(), pc);
                    s = s[colon_pos + 1..].trim();
                    if s.is_empty() {
                        break;
                    }
                    continue;
                }
            }
            break;
        }

        if !s.is_empty() {
            raw_instr_lines.push((line_no, s.to_string()));
        }
    }

    if raw_instr_lines.is_empty() {
        return Err(ThermoAsmError {
            line: 1,
            message: "program contains no instructions".to_string(),
        });
    }

    // Pass 2: Decode instructions with resolved labels
    let mut instructions = Vec::with_capacity(raw_instr_lines.len());
    for (line_no, instr_str) in raw_instr_lines {
        let mut parts = instr_str.splitn(2, char::is_whitespace);
        let mnemonic = parts.next().unwrap_or("").to_ascii_uppercase();
        let ops = tokenize_operands(parts.next().unwrap_or(""));

        let opcode = match mnemonic.as_str() {
            "NOP" => {
                if !ops.is_empty() {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "NOP takes 0 operands".to_string(),
                    });
                }
                ThermoOpcode::Nop
            }
            "LFENCE" => {
                if !ops.is_empty() {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "LFENCE takes 0 operands".to_string(),
                    });
                }
                ThermoOpcode::Lfence
            }
            "HALT" => {
                if !ops.is_empty() {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "HALT takes 0 operands".to_string(),
                    });
                }
                ThermoOpcode::Halt
            }
            "VEC_AND" | "AND" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_AND expects 3 operands: rd, rs1, rs2".to_string(),
                    });
                }
                ThermoOpcode::VecAnd {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                }
            }
            "VEC_XOR" | "XOR" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_XOR expects 3 operands: rd, rs1, rs2".to_string(),
                    });
                }
                ThermoOpcode::VecXor {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                }
            }
            "VEC_OR" | "OR" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_OR expects 3 operands: rd, rs1, rs2".to_string(),
                    });
                }
                ThermoOpcode::VecOr {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                }
            }
            "VEC_SLL" | "SLL" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_SLL expects 3 operands: rd, rs1, shift_bits".to_string(),
                    });
                }
                ThermoOpcode::VecSll {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src_reg: parse_register(ops[1], line_no)?,
                    shift_bits: parse_usize_literal(ops[2], line_no)?,
                }
            }
            "VEC_SRL" | "SRL" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_SRL expects 3 operands: rd, rs1, shift_bits".to_string(),
                    });
                }
                ThermoOpcode::VecSrl {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src_reg: parse_register(ops[1], line_no)?,
                    shift_bits: parse_usize_literal(ops[2], line_no)?,
                }
            }
            "VEC_FMA" | "FMA" => {
                if ops.len() != 4 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_FMA expects 4 operands: rd, rs1, rs2, rs3".to_string(),
                    });
                }
                ThermoOpcode::VecFma {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                    src3_reg: parse_register(ops[3], line_no)?,
                }
            }
            "VEC_BLEND" | "BLEND" => {
                if ops.len() != 4 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_BLEND expects 4 operands: rd, rs1, rs2, rmask".to_string(),
                    });
                }
                ThermoOpcode::VecBlend {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                    mask_reg: parse_register(ops[3], line_no)?,
                }
            }
            "VEC_ADD32" | "ADD32" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_ADD32 expects 3 operands: rd, rs1, rs2".to_string(),
                    });
                }
                ThermoOpcode::VecAdd32 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                }
            }
            "VEC_ROTL32" | "ROTL32" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_ROTL32 expects 3 operands: rd, rs1, rot_bits".to_string(),
                    });
                }
                ThermoOpcode::VecRotl32 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src_reg: parse_register(ops[1], line_no)?,
                    rot_bits: parse_usize_literal(ops[2], line_no)?,
                }
            }
            "VEC_ROTR32" | "ROTR32" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_ROTR32 expects 3 operands: rd, rs1, rot_bits".to_string(),
                    });
                }
                ThermoOpcode::VecRotr32 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src_reg: parse_register(ops[1], line_no)?,
                    rot_bits: parse_usize_literal(ops[2], line_no)?,
                }
            }
            "VEC_SUB32" | "SUB32" => {
                if ops.len() != 3 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "VEC_SUB32 expects 3 operands: rd, rs1, rs2".to_string(),
                    });
                }
                ThermoOpcode::VecSub32 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    src1_reg: parse_register(ops[1], line_no)?,
                    src2_reg: parse_register(ops[2], line_no)?,
                }
            }
            "MOVI" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "MOVI expects 2 operands: rd, imm16".to_string(),
                    });
                }
                let raw = parse_u64_literal(ops[1], line_no)?;
                if raw > 0xFFFF {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: format!("MOVI immediate {} exceeds 16-bit range (0..=65535)", raw),
                    });
                }
                ThermoOpcode::Movi {
                    dest_reg: parse_register(ops[0], line_no)?,
                    imm16: raw as u16,
                }
            }
            "LOAD_L1_IND" | "LD_IND" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "LOAD_L1_IND expects 2 operands: rd, r_addr".to_string(),
                    });
                }
                ThermoOpcode::LoadL1Ind {
                    dest_reg: parse_register(ops[0], line_no)?,
                    addr_reg: parse_register(ops[1], line_no)?,
                }
            }
            "STORE_L1_IND" | "ST_IND" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "STORE_L1_IND expects 2 operands: rs, r_addr".to_string(),
                    });
                }
                ThermoOpcode::StoreL1Ind {
                    src_reg: parse_register(ops[0], line_no)?,
                    addr_reg: parse_register(ops[1], line_no)?,
                }
            }
            "LOAD_L1" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "LOAD_L1 expects 2 operands: rd, cache_line_idx".to_string(),
                    });
                }
                ThermoOpcode::LoadL1 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    cache_line_idx: parse_usize_literal(ops[1], line_no)?,
                }
            }
            "LOAD_L2" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "LOAD_L2 expects 2 operands: rd, cache_line_idx".to_string(),
                    });
                }
                ThermoOpcode::LoadL2 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    cache_line_idx: parse_usize_literal(ops[1], line_no)?,
                }
            }
            "LOAD_L3" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "LOAD_L3 expects 2 operands: rd, cache_line_idx".to_string(),
                    });
                }
                ThermoOpcode::LoadL3 {
                    dest_reg: parse_register(ops[0], line_no)?,
                    cache_line_idx: parse_usize_literal(ops[1], line_no)?,
                }
            }
            "STORE_L1" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "STORE_L1 expects 2 operands: rs, cache_line_idx".to_string(),
                    });
                }
                ThermoOpcode::StoreL1 {
                    src_reg: parse_register(ops[0], line_no)?,
                    cache_line_idx: parse_usize_literal(ops[1], line_no)?,
                }
            }
            "JNZ" => {
                if ops.len() != 2 {
                    return Err(ThermoAsmError {
                        line: line_no,
                        message: "JNZ expects 2 operands: rs, label_or_pc".to_string(),
                    });
                }
                let reg = parse_register(ops[0], line_no)?;
                let target_pc = if let Some(&pc) = labels_map.get(ops[1]) {
                    pc
                } else {
                    parse_usize_literal(ops[1], line_no).map_err(|_| ThermoAsmError {
                        line: line_no,
                        message: format!("unresolved jump target label '{}'", ops[1]),
                    })?
                };
                ThermoOpcode::Jnz { reg, target_pc }
            }
            other => {
                return Err(ThermoAsmError {
                    line: line_no,
                    message: format!("unknown opcode '{}'", other),
                });
            }
        };
        instructions.push(ThermoInstruction::new(opcode));
    }

    Ok(AssembledThermoProgram {
        program: ThermoProgram::new(&name, instructions),
        seeds,
        labels: ordered_labels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thermo_asm_parse_execute_and_roundtrip() {
        let src = r#"
            ; Bit-sliced ALU + branch test
            .name "Test ASM Program"
            .l1 0 0x0F0F_0F0F_F0F0_F0F0
            .l1 1 0x5555_5555_AAAA_AAAA
            .reg r7 0x0000_0000_0000_0008

            LOAD_L1  r0, 0
            LOAD_L1  r1, 1
        loop:
            VEC_XOR  r2, r0, r1
            VEC_SRL  r7, r7, 1
            JNZ      r7, loop
            STORE_L1 r2, 2
            HALT
        "#;

        let asm = parse_thermo_assembly(src).unwrap();
        assert_eq!(asm.program.name, "Test ASM Program");
        assert_eq!(asm.program.instructions.len(), 7);
        assert_eq!(asm.labels.get("loop"), Some(&2));
        assert_eq!(asm.seeds.l1_lines.get(&0), Some(&0x0F0F_0F0F_F0F0_F0F0));
        assert_eq!(asm.seeds.registers.get(&7), Some(&8));

        let mut engine = ClockCycleEngine::new();
        asm.apply_seeds_to_engine(&mut engine).unwrap();
        let report = engine.run_program(&asm.program).unwrap();
        assert!(report.executed_instructions_count >= 12);
        assert_eq!(
            bits512_to_u64(&engine.processor.cores[0].zmm_registers[2].bits),
            0x0F0F_0F0F_F0F0_F0F0 ^ 0x5555_5555_AAAA_AAAA
        );
        assert_eq!(
            bits512_to_u64(&engine.processor.cores[0].zmm_registers[7].bits),
            0
        );

        // Round-trip format & re-parse
        let formatted = asm.format_assembly();
        let reparsed = parse_thermo_assembly(&formatted).unwrap();
        assert_eq!(
            reparsed.program.instructions.len(),
            asm.program.instructions.len()
        );
    }

    #[test]
    fn test_thermo_asm_rejects_bad_syntax_and_unknown_labels() {
        let bad_label = "JNZ r0, missing_label\nHALT\n";
        let err = parse_thermo_assembly(bad_label).unwrap_err();
        assert_eq!(err.line, 1);
        assert!(err.message.contains("missing_label"));

        let bad_reg = "VEC_XOR r9, r0, r1\nHALT\n";
        let err2 = parse_thermo_assembly(bad_reg).unwrap_err();
        assert_eq!(err2.line, 1);
        assert!(err2.message.contains("out of range"));
    }
}
