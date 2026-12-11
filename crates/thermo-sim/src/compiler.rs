//! Zero-Dependency High-Level `.th` Compiler & Thermodynamic DAG Instruction Scheduler (`compiler`)
//!
//! Compiles a clean Rust/C-style high-level language (`.th`) directly into executable `.thermo`
//! assembly targeting `ClockCycleEngine` & synthesizable `ThermoCore` RTL:
//! 1. Lexer & recursive-descent AST parser (`program`, `seed l1[...]`, `let`, assignments,
//!    32-bit lane arithmetic/bitwise/rotations, constant & dynamic `l1[expr]`, `if`, `while`, `for`)
//! 2. Constant folding & algebraic identity simplification (matching `FormalLean` soundness proofs)
//! 3. Linear-scan register allocation onto `r0..r5` (with automatic L1 spill slots `L1[112..126]`
//!    and constant pool `L1[96..111]`, preserving `r6`/`r7` as compiler scratch registers)
//! 4. Peephole dead-write elimination (`FormalLean.dead_write_elim_sound`)
//! 5. Exact RAW/WAR/WAW Dependence-DAG Thermodynamic Instruction Scheduler
//!    (`FormalLean.independent_instr_commute`) minimizing RAW hazard stalls & instruction-bus
//!    Hamming switching transitions, with honest A/B `ClockCycleEngine` parity verification.

use crate::engine::clock_stepper::{ClockCycleEngine, ExecutionReport};
use crate::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use crate::engine::thermo_asm::{AssembledThermoProgram, ProgramSeeds, bits512_to_u64};
use crate::types::units::{Hertz, Seconds};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const SCRATCH_A: usize = 6;
const SCRATCH_B: usize = 7;
const CONST_POOL_BASE: usize = 96;
const CONST_POOL_LIMIT: usize = 112;
const SPILL_BASE: usize = 112;
const SPILL_LIMIT: usize = 127;

/// Compiler options for `.th` -> `.thermo` lowering.
#[derive(Debug, Clone)]
pub struct CompileOptions {
    pub enable_constant_folding: bool,
    pub enable_dead_write_elim: bool,
    pub enable_thermo_scheduler: bool,
    /// Automatic Spectre-v1 mitigation: inserts `LFENCE` at the entry of every `if` branch body.
    pub enable_spectre_shield: bool,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            enable_constant_folding: true,
            enable_dead_write_elim: true,
            enable_thermo_scheduler: true,
            enable_spectre_shield: false,
        }
    }
}

/// Statistics collected during compilation & scheduling.
#[derive(Debug, Clone, Default)]
pub struct CompileStats {
    pub constant_folds: usize,
    pub dead_writes_eliminated: usize,
    pub dag_reorderings: usize,
    pub lfences_inserted: usize,
    pub l1_spills_used: usize,
    pub const_pool_entries: usize,
    pub instruction_count: usize,
    pub estimated_bus_hamming_transitions: u32,
}

/// Compiled output ready for `ClockCycleEngine`, `ThermoCore` RTL, or `.thermo` export.
#[derive(Debug, Clone)]
pub struct CompiledProgram {
    pub assembled: AssembledThermoProgram,
    pub assembly_source: String,
    pub stats: CompileStats,
}

/// Honest head-to-head A/B comparison of Unscheduled vs. Thermodynamic DAG-Scheduled compilation.
#[derive(Debug, Clone)]
pub struct CompilerComparisonReport {
    pub program_name: String,
    pub unscheduled: CompiledProgram,
    pub scheduled: CompiledProgram,
    pub unscheduled_report: ExecutionReport,
    pub scheduled_report: ExecutionReport,
    pub cycle_reduction: i64,
    pub energy_saved_pct: f64,
    pub bus_hamming_reduction: i64,
    pub bit_exact_parity: bool,
    pub final_registers_u64: [u64; 8],
    pub final_l1_lines: Vec<(usize, u64)>,
}

/// Line-numbered compiler error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for CompileError {}

// ================================================================================================
// 1. Lexer
// ================================================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Ident(String),
    Number(u64),
    Str(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Semi,
    Comma,
    Eq,
    Plus,
    Minus,
    Caret,
    Amp,
    Pipe,
    Shl,
    Shr,
    Lt,
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    line: usize,
}

fn lex(src: &str) -> Result<Vec<Token>, CompileError> {
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut out = Vec::new();

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // Comments: // or #
        if (ch == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'/') || ch == '#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if ch == '"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\n' {
                    return Err(CompileError {
                        line,
                        message: "Unterminated string literal".to_string(),
                    });
                }
                i += 1;
            }
            if i >= bytes.len() {
                return Err(CompileError {
                    line,
                    message: "Unterminated string literal".to_string(),
                });
            }
            let s = String::from_utf8_lossy(&bytes[start..i]).to_string();
            i += 1;
            out.push(Token {
                kind: TokenKind::Str(s),
                line,
            });
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            if ch == '0' && i + 1 < bytes.len() && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
                i += 2;
                let hex_start = i;
                while i < bytes.len()
                    && ((bytes[i] as char).is_ascii_hexdigit() || bytes[i] == b'_')
                {
                    i += 1;
                }
                let raw: String = std::str::from_utf8(&bytes[hex_start..i])
                    .unwrap_or("")
                    .chars()
                    .filter(|&c| c != '_')
                    .collect();
                let val = u64::from_str_radix(&raw, 16).map_err(|_| CompileError {
                    line,
                    message: format!("Invalid hex literal '0x{}'", raw),
                })?;
                out.push(Token {
                    kind: TokenKind::Number(val),
                    line,
                });
            } else {
                while i < bytes.len() && ((bytes[i] as char).is_ascii_digit() || bytes[i] == b'_') {
                    i += 1;
                }
                let raw: String = std::str::from_utf8(&bytes[start..i])
                    .unwrap_or("")
                    .chars()
                    .filter(|&c| c != '_')
                    .collect();
                let val = raw.parse::<u64>().map_err(|_| CompileError {
                    line,
                    message: format!("Invalid integer literal '{}'", raw),
                })?;
                out.push(Token {
                    kind: TokenKind::Number(val),
                    line,
                });
            }
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_')
            {
                i += 1;
            }
            let ident = String::from_utf8_lossy(&bytes[start..i]).to_string();
            out.push(Token {
                kind: TokenKind::Ident(ident),
                line,
            });
            continue;
        }

        let kind = match ch {
            '(' => {
                i += 1;
                TokenKind::LParen
            }
            ')' => {
                i += 1;
                TokenKind::RParen
            }
            '{' => {
                i += 1;
                TokenKind::LBrace
            }
            '}' => {
                i += 1;
                TokenKind::RBrace
            }
            '[' => {
                i += 1;
                TokenKind::LBracket
            }
            ']' => {
                i += 1;
                TokenKind::RBracket
            }
            ';' => {
                i += 1;
                TokenKind::Semi
            }
            ',' => {
                i += 1;
                TokenKind::Comma
            }
            '=' => {
                i += 1;
                TokenKind::Eq
            }
            '+' => {
                i += 1;
                TokenKind::Plus
            }
            '-' => {
                i += 1;
                TokenKind::Minus
            }
            '^' => {
                i += 1;
                TokenKind::Caret
            }
            '&' => {
                i += 1;
                TokenKind::Amp
            }
            '|' => {
                i += 1;
                TokenKind::Pipe
            }
            '<' if i + 1 < bytes.len() && bytes[i + 1] == b'<' => {
                i += 2;
                TokenKind::Shl
            }
            '>' if i + 1 < bytes.len() && bytes[i + 1] == b'>' => {
                i += 2;
                TokenKind::Shr
            }
            '<' => {
                i += 1;
                TokenKind::Lt
            }
            other => {
                return Err(CompileError {
                    line,
                    message: format!("Unexpected character '{}'", other),
                });
            }
        };
        out.push(Token { kind, line });
    }

    out.push(Token {
        kind: TokenKind::Eof,
        line,
    });
    Ok(out)
}

// ================================================================================================
// 2. AST & Recursive-Descent Parser
// ================================================================================================

#[derive(Debug, Clone)]
enum Expr {
    Const(u64),
    Var(String),
    LoadL1(Box<Expr>),
    BinOp {
        op: BinOpKind,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Rotl32(Box<Expr>, u8),
    Rotr32(Box<Expr>, u8),
    Shl(Box<Expr>, u8),
    Shr(Box<Expr>, u8),
    Blend(Box<Expr>, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinOpKind {
    Add32,
    Sub32,
    Xor,
    And,
    Or,
}

#[derive(Debug, Clone)]
enum Stmt {
    Let {
        name: String,
        expr: Expr,
    },
    Assign {
        name: String,
        expr: Expr,
    },
    StoreL1 {
        addr: Expr,
        val: Expr,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    ForRange {
        var: String,
        start: u64,
        end: u64,
        body: Vec<Stmt>,
    },
    IfNonZero {
        cond: Expr,
        body: Vec<Stmt>,
    },
    Lfence,
}

struct AstProgram {
    name: String,
    seeds: ProgramSeeds,
    stmts: Vec<Stmt>,
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, expected: TokenKind, label: &str) -> Result<(), CompileError> {
        let t = self.advance();
        if t.kind == expected {
            Ok(())
        } else {
            Err(CompileError {
                line: t.line,
                message: format!("Expected {}, found {:?}", label, t.kind),
            })
        }
    }

    fn expect_ident(&mut self, label: &str) -> Result<String, CompileError> {
        let t = self.advance();
        match t.kind {
            TokenKind::Ident(s) => Ok(s),
            other => Err(CompileError {
                line: t.line,
                message: format!("Expected {}, found {:?}", label, other),
            }),
        }
    }

    fn expect_number(&mut self, label: &str) -> Result<u64, CompileError> {
        let t = self.advance();
        match t.kind {
            TokenKind::Number(n) => Ok(n),
            other => Err(CompileError {
                line: t.line,
                message: format!("Expected {}, found {:?}", label, other),
            }),
        }
    }

    fn parse_program(&mut self) -> Result<AstProgram, CompileError> {
        let mut name = "ThermoLangProgram".to_string();
        let mut seeds = ProgramSeeds::default();
        let mut stmts = Vec::new();

        while self.peek().kind != TokenKind::Eof {
            match &self.peek().kind {
                TokenKind::Ident(kw) if kw == "program" => {
                    self.advance();
                    let t = self.advance();
                    match t.kind {
                        TokenKind::Str(s) | TokenKind::Ident(s) => name = s,
                        other => {
                            return Err(CompileError {
                                line: t.line,
                                message: format!("Expected program name string, found {:?}", other),
                            });
                        }
                    }
                    self.expect(TokenKind::Semi, "';'")?;
                }
                TokenKind::Ident(kw) if kw == "seed" => {
                    self.advance();
                    let target = self.expect_ident("'l1' or 'reg'")?;
                    self.expect(TokenKind::LBracket, "'['")?;
                    let idx = self.expect_number("seed index")? as usize;
                    self.expect(TokenKind::RBracket, "']'")?;
                    self.expect(TokenKind::Eq, "'='")?;
                    let val = self.expect_number("seed value")?;
                    self.expect(TokenKind::Semi, "';'")?;
                    if target.eq_ignore_ascii_case("l1") {
                        if idx >= 128 {
                            return Err(CompileError {
                                line: self.peek().line,
                                message: format!("L1 seed index {} out of range 0..127", idx),
                            });
                        }
                        seeds.l1_lines.insert(idx, val);
                    } else if target.eq_ignore_ascii_case("reg") {
                        if idx >= 8 {
                            return Err(CompileError {
                                line: self.peek().line,
                                message: format!("Register seed index {} out of range 0..7", idx),
                            });
                        }
                        seeds.registers.insert(idx, val);
                    } else {
                        return Err(CompileError {
                            line: self.peek().line,
                            message: format!(
                                "Unknown seed target '{}'; use l1[...] or reg[...]",
                                target
                            ),
                        });
                    }
                }
                _ => {
                    stmts.push(self.parse_stmt()?);
                }
            }
        }

        Ok(AstProgram { name, seeds, stmts })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, CompileError> {
        self.expect(TokenKind::LBrace, "'{'")?;
        let mut stmts = Vec::new();
        while self.peek().kind != TokenKind::RBrace && self.peek().kind != TokenKind::Eof {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(TokenKind::RBrace, "'}'")?;
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, CompileError> {
        let t = self.peek().clone();
        match &t.kind {
            TokenKind::Ident(kw) if kw == "let" => {
                self.advance();
                let name = self.expect_ident("variable name")?;
                self.expect(TokenKind::Eq, "'='")?;
                let expr = self.parse_expr()?;
                self.expect(TokenKind::Semi, "';'")?;
                Ok(Stmt::Let { name, expr })
            }
            TokenKind::Ident(kw) if kw == "while" => {
                self.advance();
                self.expect(TokenKind::LParen, "'('")?;
                let cond = self.parse_expr()?;
                self.expect(TokenKind::RParen, "')'")?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            TokenKind::Ident(kw) if kw == "if" => {
                self.advance();
                self.expect(TokenKind::LParen, "'('")?;
                let cond = self.parse_expr()?;
                self.expect(TokenKind::RParen, "')'")?;
                let body = self.parse_block()?;
                Ok(Stmt::IfNonZero { cond, body })
            }
            TokenKind::Ident(kw) if kw.eq_ignore_ascii_case("lfence") => {
                self.advance();
                self.expect(TokenKind::LParen, "'('")?;
                self.expect(TokenKind::RParen, "')'")?;
                self.expect(TokenKind::Semi, "';'")?;
                Ok(Stmt::Lfence)
            }
            TokenKind::Ident(kw) if kw == "for" => {
                // Syntax: for (i = 0; i < 8; i = i + 1) { ... }
                self.advance();
                self.expect(TokenKind::LParen, "'('")?;
                let var = self.expect_ident("loop variable")?;
                self.expect(TokenKind::Eq, "'='")?;
                let start = self.expect_number("loop start")?;
                self.expect(TokenKind::Semi, "';'")?;
                let var2 = self.expect_ident("loop variable in bound")?;
                if var2 != var {
                    return Err(CompileError {
                        line: t.line,
                        message: format!("Loop bound variable '{}' must match '{}'", var2, var),
                    });
                }
                self.expect(TokenKind::Lt, "'<'")?;
                let end = self.expect_number("loop end bound")?;
                self.expect(TokenKind::Semi, "';'")?;
                let var3 = self.expect_ident("loop variable in step")?;
                if var3 != var {
                    return Err(CompileError {
                        line: t.line,
                        message: format!("Loop step variable '{}' must match '{}'", var3, var),
                    });
                }
                self.expect(TokenKind::Eq, "'='")?;
                let var4 = self.expect_ident("loop variable in step RHS")?;
                if var4 != var {
                    return Err(CompileError {
                        line: t.line,
                        message: format!("Loop step must have form `{0} = {0} + 1`", var),
                    });
                }
                self.expect(TokenKind::Plus, "'+'")?;
                let step = self.expect_number("step increment")?;
                if step != 1 {
                    return Err(CompileError {
                        line: t.line,
                        message: "Only unit step (`i = i + 1`) is supported in `for` loops"
                            .to_string(),
                    });
                }
                self.expect(TokenKind::RParen, "')'")?;
                let body = self.parse_block()?;
                Ok(Stmt::ForRange {
                    var,
                    start,
                    end,
                    body,
                })
            }
            TokenKind::Ident(kw) if kw.eq_ignore_ascii_case("l1") => {
                self.advance();
                self.expect(TokenKind::LBracket, "'['")?;
                let addr = self.parse_expr()?;
                self.expect(TokenKind::RBracket, "']'")?;
                self.expect(TokenKind::Eq, "'='")?;
                let val = self.parse_expr()?;
                self.expect(TokenKind::Semi, "';'")?;
                Ok(Stmt::StoreL1 { addr, val })
            }
            TokenKind::Ident(_) => {
                let name = self.expect_ident("variable name")?;
                self.expect(TokenKind::Eq, "'='")?;
                let expr = self.parse_expr()?;
                self.expect(TokenKind::Semi, "';'")?;
                Ok(Stmt::Assign { name, expr })
            }
            other => Err(CompileError {
                line: t.line,
                message: format!("Unexpected token {:?} at start of statement", other),
            }),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, CompileError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, CompileError> {
        let mut lhs = self.parse_xor()?;
        while self.peek().kind == TokenKind::Pipe {
            self.advance();
            let rhs = self.parse_xor()?;
            lhs = Expr::BinOp {
                op: BinOpKind::Or,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_xor(&mut self) -> Result<Expr, CompileError> {
        let mut lhs = self.parse_and()?;
        while self.peek().kind == TokenKind::Caret {
            self.advance();
            let rhs = self.parse_and()?;
            lhs = Expr::BinOp {
                op: BinOpKind::Xor,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, CompileError> {
        let mut lhs = self.parse_add()?;
        while self.peek().kind == TokenKind::Amp {
            self.advance();
            let rhs = self.parse_add()?;
            lhs = Expr::BinOp {
                op: BinOpKind::And,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<Expr, CompileError> {
        let mut lhs = self.parse_shift()?;
        loop {
            match self.peek().kind {
                TokenKind::Plus => {
                    self.advance();
                    let rhs = self.parse_shift()?;
                    lhs = Expr::BinOp {
                        op: BinOpKind::Add32,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    };
                }
                TokenKind::Minus => {
                    self.advance();
                    let rhs = self.parse_shift()?;
                    lhs = Expr::BinOp {
                        op: BinOpKind::Sub32,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    };
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_shift(&mut self) -> Result<Expr, CompileError> {
        let mut lhs = self.parse_primary()?;
        loop {
            match self.peek().kind {
                TokenKind::Shl => {
                    self.advance();
                    let n = self.expect_number("constant shift amount")? as u8;
                    lhs = Expr::Shl(Box::new(lhs), n & 63);
                }
                TokenKind::Shr => {
                    self.advance();
                    let n = self.expect_number("constant shift amount")? as u8;
                    lhs = Expr::Shr(Box::new(lhs), n & 63);
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_primary(&mut self) -> Result<Expr, CompileError> {
        let t = self.advance();
        match t.kind {
            TokenKind::Number(n) => Ok(Expr::Const(n)),
            TokenKind::LParen => {
                let inner = self.parse_expr()?;
                self.expect(TokenKind::RParen, "')'")?;
                Ok(inner)
            }
            TokenKind::Ident(name) => {
                if name.eq_ignore_ascii_case("l1") && self.peek().kind == TokenKind::LBracket {
                    self.advance();
                    let addr = self.parse_expr()?;
                    self.expect(TokenKind::RBracket, "']'")?;
                    return Ok(Expr::LoadL1(Box::new(addr)));
                }
                if self.peek().kind == TokenKind::LParen {
                    self.advance();
                    match name.to_ascii_lowercase().as_str() {
                        "rotl32" => {
                            let val = self.parse_expr()?;
                            self.expect(TokenKind::Comma, "','")?;
                            let rot = self.expect_number("rotation bits")? as u8;
                            self.expect(TokenKind::RParen, "')'")?;
                            return Ok(Expr::Rotl32(Box::new(val), rot & 31));
                        }
                        "rotr32" => {
                            let val = self.parse_expr()?;
                            self.expect(TokenKind::Comma, "','")?;
                            let rot = self.expect_number("rotation bits")? as u8;
                            self.expect(TokenKind::RParen, "')'")?;
                            return Ok(Expr::Rotr32(Box::new(val), rot & 31));
                        }
                        "shl" => {
                            let val = self.parse_expr()?;
                            self.expect(TokenKind::Comma, "','")?;
                            let sh = self.expect_number("shift bits")? as u8;
                            self.expect(TokenKind::RParen, "')'")?;
                            return Ok(Expr::Shl(Box::new(val), sh & 63));
                        }
                        "shr" => {
                            let val = self.parse_expr()?;
                            self.expect(TokenKind::Comma, "','")?;
                            let sh = self.expect_number("shift bits")? as u8;
                            self.expect(TokenKind::RParen, "')'")?;
                            return Ok(Expr::Shr(Box::new(val), sh & 63));
                        }
                        "blend" => {
                            let a = self.parse_expr()?;
                            self.expect(TokenKind::Comma, "','")?;
                            let b = self.parse_expr()?;
                            self.expect(TokenKind::Comma, "','")?;
                            let m = self.parse_expr()?;
                            self.expect(TokenKind::RParen, "')'")?;
                            return Ok(Expr::Blend(Box::new(a), Box::new(b), Box::new(m)));
                        }
                        _ => {
                            return Err(CompileError {
                                line: t.line,
                                message: format!(
                                    "Unknown intrinsic '{}'. Supported: rotl32, rotr32, shl, shr, blend",
                                    name
                                ),
                            });
                        }
                    }
                }
                Ok(Expr::Var(name))
            }
            other => Err(CompileError {
                line: t.line,
                message: format!("Expected expression, found {:?}", other),
            }),
        }
    }
}

// ================================================================================================
// 3. Constant Folding & Algebraic Simplification
// ================================================================================================

fn add32(a: u64, b: u64) -> u64 {
    let lo = (a as u32).wrapping_add(b as u32) as u64;
    let hi = ((a >> 32) as u32).wrapping_add((b >> 32) as u32) as u64;
    (hi << 32) | lo
}

fn sub32(a: u64, b: u64) -> u64 {
    let lo = (a as u32).wrapping_sub(b as u32) as u64;
    let hi = ((a >> 32) as u32).wrapping_sub((b >> 32) as u32) as u64;
    (hi << 32) | lo
}

fn rotl32(a: u64, r: u8) -> u64 {
    let s = (r & 31) as u32;
    let lo = (a as u32).rotate_left(s) as u64;
    let hi = ((a >> 32) as u32).rotate_left(s) as u64;
    (hi << 32) | lo
}

fn rotr32(a: u64, r: u8) -> u64 {
    let s = (r & 31) as u32;
    let lo = (a as u32).rotate_right(s) as u64;
    let hi = ((a >> 32) as u32).rotate_right(s) as u64;
    (hi << 32) | lo
}

fn fold_expr(e: Expr, folds: &mut usize) -> Expr {
    match e {
        Expr::Const(v) => Expr::Const(v),
        Expr::Var(v) => Expr::Var(v),
        Expr::LoadL1(a) => Expr::LoadL1(Box::new(fold_expr(*a, folds))),
        Expr::Rotl32(x, r) => {
            let fx = fold_expr(*x, folds);
            if r == 0 {
                *folds += 1;
                return fx;
            }
            if let Expr::Const(v) = fx {
                *folds += 1;
                Expr::Const(rotl32(v, r))
            } else {
                Expr::Rotl32(Box::new(fx), r)
            }
        }
        Expr::Rotr32(x, r) => {
            let fx = fold_expr(*x, folds);
            if r == 0 {
                *folds += 1;
                return fx;
            }
            if let Expr::Const(v) = fx {
                *folds += 1;
                Expr::Const(rotr32(v, r))
            } else {
                Expr::Rotr32(Box::new(fx), r)
            }
        }
        Expr::Shl(x, s) => {
            let fx = fold_expr(*x, folds);
            if s == 0 {
                *folds += 1;
                return fx;
            }
            if let Expr::Const(v) = fx {
                *folds += 1;
                Expr::Const(v.wrapping_shl(s as u32))
            } else {
                Expr::Shl(Box::new(fx), s)
            }
        }
        Expr::Shr(x, s) => {
            let fx = fold_expr(*x, folds);
            if s == 0 {
                *folds += 1;
                return fx;
            }
            if let Expr::Const(v) = fx {
                *folds += 1;
                Expr::Const(v.wrapping_shr(s as u32))
            } else {
                Expr::Shr(Box::new(fx), s)
            }
        }
        Expr::Blend(a, b, m) => Expr::Blend(
            Box::new(fold_expr(*a, folds)),
            Box::new(fold_expr(*b, folds)),
            Box::new(fold_expr(*m, folds)),
        ),
        Expr::BinOp { op, lhs, rhs } => {
            let fl = fold_expr(*lhs, folds);
            let fr = fold_expr(*rhs, folds);
            match (&fl, &fr) {
                (Expr::Const(a), Expr::Const(b)) => {
                    *folds += 1;
                    let val = match op {
                        BinOpKind::Add32 => add32(*a, *b),
                        BinOpKind::Sub32 => sub32(*a, *b),
                        BinOpKind::Xor => a ^ b,
                        BinOpKind::And => a & b,
                        BinOpKind::Or => a | b,
                    };
                    Expr::Const(val)
                }
                (Expr::Var(a), Expr::Var(b)) if a == b && op == BinOpKind::Xor => {
                    *folds += 1;
                    Expr::Const(0)
                }
                (_, Expr::Const(0))
                    if matches!(
                        op,
                        BinOpKind::Add32 | BinOpKind::Sub32 | BinOpKind::Xor | BinOpKind::Or
                    ) =>
                {
                    *folds += 1;
                    fl
                }
                (Expr::Const(0), _)
                    if matches!(op, BinOpKind::Add32 | BinOpKind::Xor | BinOpKind::Or) =>
                {
                    *folds += 1;
                    fr
                }
                (_, Expr::Const(0)) | (Expr::Const(0), _) if op == BinOpKind::And => {
                    *folds += 1;
                    Expr::Const(0)
                }
                _ => Expr::BinOp {
                    op,
                    lhs: Box::new(fl),
                    rhs: Box::new(fr),
                },
            }
        }
    }
}

fn fold_stmts(stmts: Vec<Stmt>, folds: &mut usize) -> Vec<Stmt> {
    stmts
        .into_iter()
        .map(|s| match s {
            Stmt::Let { name, expr } => Stmt::Let {
                name,
                expr: fold_expr(expr, folds),
            },
            Stmt::Assign { name, expr } => Stmt::Assign {
                name,
                expr: fold_expr(expr, folds),
            },
            Stmt::StoreL1 { addr, val } => Stmt::StoreL1 {
                addr: fold_expr(addr, folds),
                val: fold_expr(val, folds),
            },
            Stmt::While { cond, body } => Stmt::While {
                cond: fold_expr(cond, folds),
                body: fold_stmts(body, folds),
            },
            Stmt::ForRange {
                var,
                start,
                end,
                body,
            } => Stmt::ForRange {
                var,
                start,
                end,
                body: fold_stmts(body, folds),
            },
            Stmt::IfNonZero { cond, body } => Stmt::IfNonZero {
                cond: fold_expr(cond, folds),
                body: fold_stmts(body, folds),
            },
            Stmt::Lfence => Stmt::Lfence,
        })
        .collect()
}

// ================================================================================================
// 4. Lowering & Register Allocation (r0..r5 + L1 Spill Slots + Constant Pool)
// ================================================================================================

#[derive(Debug, Clone, Copy)]
enum VarLoc {
    Reg(usize),
    SpillL1(usize),
}

#[derive(Debug, Clone)]
enum SymbolicItem {
    Label(String),
    Instr(ThermoOpcode),
    JnzLabel { reg: usize, label: String },
}

struct Lowerer {
    seeds: ProgramSeeds,
    vars: HashMap<String, VarLoc>,
    next_reg: usize,
    next_spill: usize,
    const_pool: HashMap<u64, usize>,
    next_const_slot: usize,
    next_label_id: usize,
    enable_spectre_shield: bool,
    lfences_inserted: usize,
    items: Vec<SymbolicItem>,
}

impl Lowerer {
    fn new(seeds: ProgramSeeds, enable_spectre_shield: bool) -> Self {
        Self {
            seeds,
            vars: HashMap::new(),
            next_reg: 0,
            next_spill: SPILL_BASE,
            const_pool: HashMap::new(),
            next_const_slot: CONST_POOL_BASE,
            next_label_id: 0,
            enable_spectre_shield,
            lfences_inserted: 0,
            items: Vec::new(),
        }
    }

    fn fresh_label(&mut self, prefix: &str) -> String {
        let id = self.next_label_id;
        self.next_label_id += 1;
        format!("{}_{}", prefix, id)
    }

    fn alloc_var(&mut self, name: &str) -> Result<VarLoc, CompileError> {
        if let Some(&loc) = self.vars.get(name) {
            return Ok(loc);
        }
        if self.next_reg < SCRATCH_A {
            let r = self.next_reg;
            self.next_reg += 1;
            let loc = VarLoc::Reg(r);
            self.vars.insert(name.to_string(), loc);
            Ok(loc)
        } else if self.next_spill < SPILL_LIMIT {
            let slot = self.next_spill;
            self.next_spill += 1;
            let loc = VarLoc::SpillL1(slot);
            self.vars.insert(name.to_string(), loc);
            Ok(loc)
        } else {
            Err(CompileError {
                line: 0,
                message: format!(
                    "Out of register & L1 spill slots while allocating '{}'",
                    name
                ),
            })
        }
    }

    fn emit_const(&mut self, val: u64, dest: usize) -> Result<(), CompileError> {
        if val <= 0xFFFF {
            self.items.push(SymbolicItem::Instr(ThermoOpcode::Movi {
                dest_reg: dest,
                imm16: val as u16,
            }));
            return Ok(());
        }
        let slot = if let Some(&s) = self.const_pool.get(&val) {
            s
        } else {
            while self.next_const_slot < CONST_POOL_LIMIT
                && self.seeds.l1_lines.contains_key(&self.next_const_slot)
            {
                self.next_const_slot += 1;
            }
            if self.next_const_slot >= CONST_POOL_LIMIT {
                return Err(CompileError {
                    line: 0,
                    message: "Exceeded 16-entry large-constant pool in L1[96..111]".to_string(),
                });
            }
            let s = self.next_const_slot;
            self.next_const_slot += 1;
            self.seeds.l1_lines.insert(s, val);
            self.const_pool.insert(val, s);
            s
        };
        self.items.push(SymbolicItem::Instr(ThermoOpcode::LoadL1 {
            dest_reg: dest,
            cache_line_idx: slot,
        }));
        Ok(())
    }

    /// Evaluate `expr` into `dest`, returning the register holding the result.
    /// If `expr` is already a register-resident variable and `allow_alias` is true, returns its register directly!
    fn lower_expr_to(
        &mut self,
        expr: &Expr,
        dest: usize,
        allow_alias: bool,
    ) -> Result<usize, CompileError> {
        match expr {
            Expr::Const(v) => {
                self.emit_const(*v, dest)?;
                Ok(dest)
            }
            Expr::Var(name) => match self.vars.get(name).copied() {
                Some(VarLoc::Reg(r)) => {
                    if allow_alias || r == dest {
                        Ok(r)
                    } else {
                        // Copy r -> dest via `VEC_OR dest, r, r`
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::VecOr {
                            dest_reg: dest,
                            src1_reg: r,
                            src2_reg: r,
                        }));
                        Ok(dest)
                    }
                }
                Some(VarLoc::SpillL1(slot)) => {
                    self.items.push(SymbolicItem::Instr(ThermoOpcode::LoadL1 {
                        dest_reg: dest,
                        cache_line_idx: slot,
                    }));
                    Ok(dest)
                }
                None => Err(CompileError {
                    line: 0,
                    message: format!("Undefined variable '{}'", name),
                }),
            },
            Expr::LoadL1(addr_expr) => {
                if let Expr::Const(idx) = **addr_expr {
                    self.items.push(SymbolicItem::Instr(ThermoOpcode::LoadL1 {
                        dest_reg: dest,
                        cache_line_idx: (idx as usize) & 0x7F,
                    }));
                } else {
                    let addr_reg = self.lower_expr_to(addr_expr, SCRATCH_B, true)?;
                    self.items
                        .push(SymbolicItem::Instr(ThermoOpcode::LoadL1Ind {
                            dest_reg: dest,
                            addr_reg,
                        }));
                }
                Ok(dest)
            }
            Expr::Rotl32(inner, r) => {
                let s = self.lower_expr_to(inner, dest, true)?;
                self.items
                    .push(SymbolicItem::Instr(ThermoOpcode::VecRotl32 {
                        dest_reg: dest,
                        src_reg: s,
                        rot_bits: *r as usize,
                    }));
                Ok(dest)
            }
            Expr::Rotr32(inner, r) => {
                let s = self.lower_expr_to(inner, dest, true)?;
                self.items
                    .push(SymbolicItem::Instr(ThermoOpcode::VecRotr32 {
                        dest_reg: dest,
                        src_reg: s,
                        rot_bits: *r as usize,
                    }));
                Ok(dest)
            }
            Expr::Shl(inner, sh) => {
                let s = self.lower_expr_to(inner, dest, true)?;
                self.items.push(SymbolicItem::Instr(ThermoOpcode::VecSll {
                    dest_reg: dest,
                    src_reg: s,
                    shift_bits: *sh as usize,
                }));
                Ok(dest)
            }
            Expr::Shr(inner, sh) => {
                let s = self.lower_expr_to(inner, dest, true)?;
                self.items.push(SymbolicItem::Instr(ThermoOpcode::VecSrl {
                    dest_reg: dest,
                    src_reg: s,
                    shift_bits: *sh as usize,
                }));
                Ok(dest)
            }
            Expr::BinOp { op, lhs, rhs } => {
                // Evaluate LHS into SCRATCH_A (or alias if reg var), RHS into SCRATCH_B (or alias)
                let r1 = self.lower_expr_to(lhs, SCRATCH_A, true)?;
                let rhs_tmp = if r1 == SCRATCH_B {
                    SCRATCH_A
                } else {
                    SCRATCH_B
                };
                let r2 = self.lower_expr_to(rhs, rhs_tmp, true)?;
                let opcode = match op {
                    BinOpKind::Add32 => ThermoOpcode::VecAdd32 {
                        dest_reg: dest,
                        src1_reg: r1,
                        src2_reg: r2,
                    },
                    BinOpKind::Sub32 => ThermoOpcode::VecSub32 {
                        dest_reg: dest,
                        src1_reg: r1,
                        src2_reg: r2,
                    },
                    BinOpKind::Xor => ThermoOpcode::VecXor {
                        dest_reg: dest,
                        src1_reg: r1,
                        src2_reg: r2,
                    },
                    BinOpKind::And => ThermoOpcode::VecAnd {
                        dest_reg: dest,
                        src1_reg: r1,
                        src2_reg: r2,
                    },
                    BinOpKind::Or => ThermoOpcode::VecOr {
                        dest_reg: dest,
                        src1_reg: r1,
                        src2_reg: r2,
                    },
                };
                self.items.push(SymbolicItem::Instr(opcode));
                Ok(dest)
            }
            Expr::Blend(a, b, m) => {
                let ra = self.lower_expr_to(a, SCRATCH_A, true)?;
                let rb = self.lower_expr_to(b, SCRATCH_B, true)?;
                let rm = self.lower_expr_to(m, dest, true)?;
                self.items.push(SymbolicItem::Instr(ThermoOpcode::VecBlend {
                    dest_reg: dest,
                    src1_reg: ra,
                    src2_reg: rb,
                    mask_reg: rm,
                }));
                Ok(dest)
            }
        }
    }

    fn lower_stmts(&mut self, stmts: &[Stmt]) -> Result<(), CompileError> {
        for s in stmts {
            self.lower_stmt(s)?;
        }
        Ok(())
    }

    fn lower_stmt(&mut self, stmt: &Stmt) -> Result<(), CompileError> {
        match stmt {
            Stmt::Let { name, expr } | Stmt::Assign { name, expr } => {
                let loc = self.alloc_var(name)?;
                match loc {
                    VarLoc::Reg(r) => {
                        let _ = self.lower_expr_to(expr, r, false)?;
                    }
                    VarLoc::SpillL1(slot) => {
                        let r = self.lower_expr_to(expr, SCRATCH_A, true)?;
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::StoreL1 {
                            src_reg: r,
                            cache_line_idx: slot,
                        }));
                    }
                }
            }
            Stmt::StoreL1 { addr, val } => {
                let vreg = self.lower_expr_to(val, SCRATCH_A, true)?;
                if let Expr::Const(idx) = *addr {
                    self.items.push(SymbolicItem::Instr(ThermoOpcode::StoreL1 {
                        src_reg: vreg,
                        cache_line_idx: (idx as usize) & 0x7F,
                    }));
                } else {
                    let areg = self.lower_expr_to(addr, SCRATCH_B, true)?;
                    self.items
                        .push(SymbolicItem::Instr(ThermoOpcode::StoreL1Ind {
                            src_reg: vreg,
                            addr_reg: areg,
                        }));
                }
            }
            Stmt::While { cond, body } => {
                let lbl_top = self.fresh_label("while_top");
                let lbl_body = self.fresh_label("while_body");
                let lbl_end = self.fresh_label("while_end");
                self.items.push(SymbolicItem::Label(lbl_top.clone()));
                let creg = self.lower_expr_to(cond, SCRATCH_A, true)?;
                self.items.push(SymbolicItem::JnzLabel {
                    reg: creg,
                    label: lbl_body.clone(),
                });
                // Fall-through when cond == 0 -> unconditional jump to lbl_end via MOVI SCRATCH_A, 1 + JNZ
                self.emit_const(1, SCRATCH_A)?;
                self.items.push(SymbolicItem::JnzLabel {
                    reg: SCRATCH_A,
                    label: lbl_end.clone(),
                });
                self.items.push(SymbolicItem::Label(lbl_body));
                self.lower_stmts(body)?;
                self.emit_const(1, SCRATCH_A)?;
                self.items.push(SymbolicItem::JnzLabel {
                    reg: SCRATCH_A,
                    label: lbl_top,
                });
                self.items.push(SymbolicItem::Label(lbl_end));
            }
            Stmt::IfNonZero { cond, body } => {
                let lbl_then = self.fresh_label("if_then");
                let lbl_end = self.fresh_label("if_end");
                let creg = self.lower_expr_to(cond, SCRATCH_A, true)?;
                self.items.push(SymbolicItem::JnzLabel {
                    reg: creg,
                    label: lbl_then.clone(),
                });
                self.emit_const(1, SCRATCH_A)?;
                self.items.push(SymbolicItem::JnzLabel {
                    reg: SCRATCH_A,
                    label: lbl_end.clone(),
                });
                self.items.push(SymbolicItem::Label(lbl_then));
                if self.enable_spectre_shield {
                    self.items.push(SymbolicItem::Instr(ThermoOpcode::Lfence));
                    self.lfences_inserted += 1;
                }
                self.lower_stmts(body)?;
                self.items.push(SymbolicItem::Label(lbl_end));
            }
            Stmt::Lfence => {
                self.items.push(SymbolicItem::Instr(ThermoOpcode::Lfence));
                self.lfences_inserted += 1;
            }
            Stmt::ForRange {
                var,
                start,
                end,
                body,
            } => {
                if start >= end {
                    return Ok(());
                }
                let iters = end - start;
                let var_loc = self.alloc_var(var)?;
                let cnt_name = format!("__for_cnt_{}", self.next_label_id);
                let cnt_loc = self.alloc_var(&cnt_name)?;

                // Initialize loop variable = start and countdown = end - start
                match var_loc {
                    VarLoc::Reg(r) => self.emit_const(*start, r)?,
                    VarLoc::SpillL1(s) => {
                        self.emit_const(*start, SCRATCH_A)?;
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::StoreL1 {
                            src_reg: SCRATCH_A,
                            cache_line_idx: s,
                        }));
                    }
                }
                match cnt_loc {
                    VarLoc::Reg(r) => self.emit_const(iters, r)?,
                    VarLoc::SpillL1(s) => {
                        self.emit_const(iters, SCRATCH_A)?;
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::StoreL1 {
                            src_reg: SCRATCH_A,
                            cache_line_idx: s,
                        }));
                    }
                }

                let lbl_loop = self.fresh_label("for_loop");
                self.items.push(SymbolicItem::Label(lbl_loop.clone()));
                self.lower_stmts(body)?;

                // var = var + 1
                self.emit_const(1, SCRATCH_B)?;
                match var_loc {
                    VarLoc::Reg(r) => {
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::VecAdd32 {
                            dest_reg: r,
                            src1_reg: r,
                            src2_reg: SCRATCH_B,
                        }));
                    }
                    VarLoc::SpillL1(s) => {
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::LoadL1 {
                            dest_reg: SCRATCH_A,
                            cache_line_idx: s,
                        }));
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::VecAdd32 {
                            dest_reg: SCRATCH_A,
                            src1_reg: SCRATCH_A,
                            src2_reg: SCRATCH_B,
                        }));
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::StoreL1 {
                            src_reg: SCRATCH_A,
                            cache_line_idx: s,
                        }));
                    }
                }

                // cnt = cnt - 1; JNZ cnt, lbl_loop
                match cnt_loc {
                    VarLoc::Reg(r) => {
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::VecSub32 {
                            dest_reg: r,
                            src1_reg: r,
                            src2_reg: SCRATCH_B,
                        }));
                        self.items.push(SymbolicItem::JnzLabel {
                            reg: r,
                            label: lbl_loop,
                        });
                    }
                    VarLoc::SpillL1(s) => {
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::LoadL1 {
                            dest_reg: SCRATCH_A,
                            cache_line_idx: s,
                        }));
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::VecSub32 {
                            dest_reg: SCRATCH_A,
                            src1_reg: SCRATCH_A,
                            src2_reg: SCRATCH_B,
                        }));
                        self.items.push(SymbolicItem::Instr(ThermoOpcode::StoreL1 {
                            src_reg: SCRATCH_A,
                            cache_line_idx: s,
                        }));
                        self.items.push(SymbolicItem::JnzLabel {
                            reg: SCRATCH_A,
                            label: lbl_loop,
                        });
                    }
                }
            }
        }
        Ok(())
    }
}

// ================================================================================================
// 5. Peephole Dead-Write Elimination & Thermodynamic DAG Instruction Scheduler
// ================================================================================================

fn opcode_write_reg(op: &ThermoOpcode) -> Option<usize> {
    match op {
        ThermoOpcode::VecAnd { dest_reg, .. }
        | ThermoOpcode::VecXor { dest_reg, .. }
        | ThermoOpcode::VecOr { dest_reg, .. }
        | ThermoOpcode::VecSll { dest_reg, .. }
        | ThermoOpcode::VecSrl { dest_reg, .. }
        | ThermoOpcode::VecBlend { dest_reg, .. }
        | ThermoOpcode::VecAdd32 { dest_reg, .. }
        | ThermoOpcode::VecSub32 { dest_reg, .. }
        | ThermoOpcode::VecRotl32 { dest_reg, .. }
        | ThermoOpcode::VecRotr32 { dest_reg, .. }
        | ThermoOpcode::Movi { dest_reg, .. }
        | ThermoOpcode::LoadL1 { dest_reg, .. }
        | ThermoOpcode::LoadL1Ind { dest_reg, .. } => Some(*dest_reg),
        _ => None,
    }
}

fn opcode_read_regs(op: &ThermoOpcode) -> Vec<usize> {
    match op {
        ThermoOpcode::VecAnd {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecXor {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecOr {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecAdd32 {
            src1_reg, src2_reg, ..
        }
        | ThermoOpcode::VecSub32 {
            src1_reg, src2_reg, ..
        } => vec![*src1_reg, *src2_reg],
        ThermoOpcode::VecBlend {
            src1_reg,
            src2_reg,
            mask_reg,
            ..
        } => vec![*src1_reg, *src2_reg, *mask_reg],
        ThermoOpcode::VecSll { src_reg, .. }
        | ThermoOpcode::VecSrl { src_reg, .. }
        | ThermoOpcode::VecRotl32 { src_reg, .. }
        | ThermoOpcode::VecRotr32 { src_reg, .. }
        | ThermoOpcode::LoadL1Ind {
            addr_reg: src_reg, ..
        }
        | ThermoOpcode::StoreL1 { src_reg, .. }
        | ThermoOpcode::Jnz { reg: src_reg, .. } => vec![*src_reg],
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => vec![*src_reg, *addr_reg],
        _ => Vec::new(),
    }
}

fn opcode_is_memory(op: &ThermoOpcode) -> bool {
    matches!(
        op,
        ThermoOpcode::LoadL1 { .. }
            | ThermoOpcode::LoadL1Ind { .. }
            | ThermoOpcode::StoreL1 { .. }
            | ThermoOpcode::StoreL1Ind { .. }
    )
}

fn opcode_is_pure_reg_write(op: &ThermoOpcode) -> bool {
    opcode_write_reg(op).is_some() && !opcode_is_memory(op)
}

/// Canonical 32-bit instruction encoding proxy for instruction-bus Hamming transition estimation.
fn instruction_bus_word(op: &ThermoOpcode) -> u32 {
    let pack = |id: u32, rd: usize, r1: usize, r2: usize, imm: u32| -> u32 {
        (id << 28)
            | ((rd as u32 & 7) << 25)
            | ((r1 as u32 & 7) << 22)
            | ((r2 as u32 & 7) << 19)
            | (imm & 0xFFFF)
    };
    match op {
        ThermoOpcode::Nop => 0,
        ThermoOpcode::VecAnd {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(1, *dest_reg, *src1_reg, *src2_reg, 0),
        ThermoOpcode::VecXor {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(2, *dest_reg, *src1_reg, *src2_reg, 0),
        ThermoOpcode::VecOr {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(3, *dest_reg, *src1_reg, *src2_reg, 0),
        ThermoOpcode::VecSll {
            dest_reg,
            src_reg,
            shift_bits,
        } => pack(4, *dest_reg, *src_reg, 0, *shift_bits as u32),
        ThermoOpcode::VecSrl {
            dest_reg,
            src_reg,
            shift_bits,
        } => pack(5, *dest_reg, *src_reg, 0, *shift_bits as u32),
        ThermoOpcode::VecBlend {
            dest_reg,
            src1_reg,
            src2_reg,
            ..
        } => pack(6, *dest_reg, *src1_reg, *src2_reg, 0),
        ThermoOpcode::LoadL1 {
            dest_reg,
            cache_line_idx,
        } => pack(7, *dest_reg, 0, 0, *cache_line_idx as u32),
        ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => pack(7, *dest_reg, *addr_reg, 0, 1 << 16),
        ThermoOpcode::StoreL1 {
            src_reg,
            cache_line_idx,
        } => pack(8, 0, *src_reg, 0, *cache_line_idx as u32),
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => pack(8, 0, *src_reg, *addr_reg, 1 << 16),
        ThermoOpcode::Jnz { reg, target_pc } => pack(9, 0, *reg, 0, *target_pc as u32),
        ThermoOpcode::VecAdd32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(10, *dest_reg, *src1_reg, *src2_reg, 0),
        ThermoOpcode::VecRotl32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => pack(11, *dest_reg, *src_reg, 0, *rot_bits as u32),
        ThermoOpcode::VecRotr32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => pack(12, *dest_reg, *src_reg, 0, *rot_bits as u32),
        ThermoOpcode::VecSub32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(13, *dest_reg, *src1_reg, *src2_reg, 0),
        ThermoOpcode::Movi { dest_reg, imm16 } => pack(14, *dest_reg, 0, 0, *imm16 as u32),
        ThermoOpcode::Halt => pack(15, 0, 0, 0, 0),
        _ => 0,
    }
}

fn measure_bus_hamming(instrs: &[ThermoInstruction]) -> u32 {
    let mut prev = 0u32;
    let mut total = 0u32;
    for ins in instrs {
        let w = instruction_bus_word(&ins.opcode);
        total += (prev ^ w).count_ones();
        prev = w;
    }
    total
}

/// Eliminate immediately overwritten dead writes inside a basic block (`FormalLean.dead_write_elim_sound`).
fn eliminate_dead_writes_block(
    block: Vec<ThermoOpcode>,
    eliminated: &mut usize,
) -> Vec<ThermoOpcode> {
    let mut cur = block;
    loop {
        let mut changed = false;
        let mut next = Vec::with_capacity(cur.len());
        let mut i = 0;
        while i < cur.len() {
            if i + 1 < cur.len()
                && opcode_is_pure_reg_write(&cur[i])
                && let Some(rd1) = opcode_write_reg(&cur[i])
                && opcode_write_reg(&cur[i + 1]) == Some(rd1)
                && !opcode_read_regs(&cur[i + 1]).contains(&rd1)
            {
                *eliminated += 1;
                changed = true;
                i += 1;
                continue;
            }
            next.push(cur[i].clone());
            i += 1;
        }
        cur = next;
        if !changed {
            break;
        }
    }
    cur
}

/// Exact RAW/WAR/WAW Dependence-DAG Thermodynamic List Scheduler (`FormalLean.independent_instr_commute`).
///
/// Selects among ready DAG instructions to:
/// 1. Avoid pipeline RAW hazard stalls against the last 2 scheduled instructions (cuts cycles + leakage)
/// 2. Minimize consecutive instruction-bus Hamming transitions (`prev_word ^ cand_word`)
fn schedule_basic_block_thermo(
    block: Vec<ThermoOpcode>,
    reorderings: &mut usize,
) -> Vec<ThermoOpcode> {
    let n = block.len();
    if n <= 1 {
        return block;
    }

    // Build exact RAW, WAR, WAW & conservative memory dependence DAG
    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut indeg: Vec<usize> = vec![0; n];

    for u in 0..n {
        let u_wr = opcode_write_reg(&block[u]);
        let u_rd = opcode_read_regs(&block[u]);
        let u_mem = opcode_is_memory(&block[u]);
        let u_store = matches!(
            block[u],
            ThermoOpcode::StoreL1 { .. } | ThermoOpcode::StoreL1Ind { .. }
        );

        for v in (u + 1)..n {
            let v_wr = opcode_write_reg(&block[v]);
            let v_rd = opcode_read_regs(&block[v]);
            let v_mem = opcode_is_memory(&block[v]);
            let v_store = matches!(
                block[v],
                ThermoOpcode::StoreL1 { .. } | ThermoOpcode::StoreL1Ind { .. }
            );

            let raw = u_wr.is_some_and(|r| v_rd.contains(&r));
            let war = v_wr.is_some_and(|r| u_rd.contains(&r));
            let waw = u_wr.is_some() && u_wr == v_wr;
            let mem_dep = (u_store && v_mem) || (u_mem && v_store);
            let barrier_dep = matches!(block[u], ThermoOpcode::Lfence)
                || matches!(block[v], ThermoOpcode::Lfence);

            if raw || war || waw || mem_dep || barrier_dep {
                succ[u].push(v);
                indeg[v] += 1;
            }
        }
    }

    let mut ready: BTreeSet<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut out_order: Vec<usize> = Vec::with_capacity(n);
    let mut last_dest: Option<usize> = None;
    let mut prev2_dest: Option<usize> = None;
    let mut prev_bus_word: u32 = 0;

    while !ready.is_empty() {
        let mut best_idx = *ready.iter().next().unwrap();
        let mut best_cost = u64::MAX;

        for &cand in &ready {
            let op = &block[cand];
            let reads = opcode_read_regs(op);

            // 1. Primary term: eliminate RAW pipeline stalls (2-cycle EX / 1-cycle MEM hazard window)
            let raw_penalty: u64 = if last_dest.is_some_and(|r| reads.contains(&r)) {
                2_000
            } else if prev2_dest.is_some_and(|r| reads.contains(&r)) {
                1_000
            } else {
                0
            };

            // 2. Secondary term: minimize consecutive instruction-bus Hamming bit flips
            let cand_word = instruction_bus_word(op);
            let hamming_penalty = (prev_bus_word ^ cand_word).count_ones() as u64 * 10;

            // 3. Tertiary tie-breaker: preserve original source order for determinism
            let cost = raw_penalty + hamming_penalty + (cand as u64);
            if cost < best_cost {
                best_cost = cost;
                best_idx = cand;
            }
        }

        ready.remove(&best_idx);
        out_order.push(best_idx);

        prev2_dest = last_dest;
        last_dest = opcode_write_reg(&block[best_idx]);
        prev_bus_word = instruction_bus_word(&block[best_idx]);

        for &v in &succ[best_idx] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                ready.insert(v);
            }
        }
    }

    for (pos, &orig_idx) in out_order.iter().enumerate() {
        if pos != orig_idx {
            *reorderings += 1;
        }
    }

    out_order.into_iter().map(|i| block[i].clone()).collect()
}

fn transform_symbolic_blocks(
    items: Vec<SymbolicItem>,
    opts: &CompileOptions,
    stats: &mut CompileStats,
) -> Vec<SymbolicItem> {
    let mut out = Vec::with_capacity(items.len());
    let mut block: Vec<ThermoOpcode> = Vec::new();

    let flush_block = |blk: &mut Vec<ThermoOpcode>,
                       dst: &mut Vec<SymbolicItem>,
                       opts: &CompileOptions,
                       stats: &mut CompileStats| {
        if blk.is_empty() {
            return;
        }
        let mut ops = std::mem::take(blk);
        if opts.enable_dead_write_elim {
            ops = eliminate_dead_writes_block(ops, &mut stats.dead_writes_eliminated);
        }
        if opts.enable_thermo_scheduler {
            ops = schedule_basic_block_thermo(ops, &mut stats.dag_reorderings);
        }
        for op in ops {
            dst.push(SymbolicItem::Instr(op));
        }
    };

    for item in items {
        match item {
            SymbolicItem::Instr(op) => block.push(op),
            barrier @ (SymbolicItem::Label(_) | SymbolicItem::JnzLabel { .. }) => {
                flush_block(&mut block, &mut out, opts, stats);
                out.push(barrier);
            }
        }
    }
    flush_block(&mut block, &mut out, opts, stats);
    out
}

/// Compile high-level `.th` source code into an executable `CompiledProgram` (`.thermo` + AST/DAG stats).
pub fn compile_thermo_lang(
    src: &str,
    opts: &CompileOptions,
) -> Result<CompiledProgram, CompileError> {
    let tokens = lex(src)?;
    let mut parser = Parser::new(tokens);
    let mut ast = parser.parse_program()?;

    let mut stats = CompileStats::default();
    if opts.enable_constant_folding {
        ast.stmts = fold_stmts(ast.stmts, &mut stats.constant_folds);
    }

    let mut lowerer = Lowerer::new(ast.seeds, opts.enable_spectre_shield);
    lowerer.lower_stmts(&ast.stmts)?;
    stats.lfences_inserted = lowerer.lfences_inserted;
    stats.l1_spills_used = lowerer.next_spill - SPILL_BASE;
    stats.const_pool_entries = lowerer.const_pool.len();

    let transformed = transform_symbolic_blocks(lowerer.items, opts, &mut stats);

    // Resolve symbolic labels -> concrete PC indices
    let mut labels: BTreeMap<String, usize> = BTreeMap::new();
    let mut pc = 0usize;
    for item in &transformed {
        match item {
            SymbolicItem::Label(name) => {
                labels.insert(name.clone(), pc);
            }
            SymbolicItem::Instr(_) | SymbolicItem::JnzLabel { .. } => {
                pc += 1;
            }
        }
    }

    let mut instructions: Vec<ThermoInstruction> = Vec::with_capacity(pc + 1);
    for item in transformed {
        match item {
            SymbolicItem::Label(_) => {}
            SymbolicItem::Instr(op) => instructions.push(ThermoInstruction::new(op)),
            SymbolicItem::JnzLabel { reg, label } => {
                let target_pc = *labels.get(&label).ok_or_else(|| CompileError {
                    line: 0,
                    message: format!("Internal compiler error: unresolved label '{}'", label),
                })?;
                instructions.push(ThermoInstruction::new(ThermoOpcode::Jnz { reg, target_pc }));
            }
        }
    }
    instructions.push(ThermoInstruction::new(ThermoOpcode::Halt));

    stats.instruction_count = instructions.len();
    stats.estimated_bus_hamming_transitions = measure_bus_hamming(&instructions);

    let assembled = AssembledThermoProgram {
        program: ThermoProgram::new(&ast.name, instructions),
        seeds: lowerer.seeds,
        labels,
    };
    let assembly_source = assembled.format_assembly();

    Ok(CompiledProgram {
        assembled,
        assembly_source,
        stats,
    })
}

/// Compile `.th` source twice (Unscheduled vs. Thermodynamic DAG-Scheduled), execute both on
/// `ClockCycleEngine`, verify 100% bit-exact register & L1 parity, and report honest physical deltas.
pub fn compile_and_compare_th(src: &str) -> Result<CompilerComparisonReport, String> {
    let unsched_opts = CompileOptions {
        enable_constant_folding: true,
        enable_dead_write_elim: true,
        enable_thermo_scheduler: false,
        enable_spectre_shield: false,
    };
    let sched_opts = CompileOptions::default();

    let unscheduled = compile_thermo_lang(src, &unsched_opts).map_err(|e| e.to_string())?;
    let scheduled = compile_thermo_lang(src, &sched_opts).map_err(|e| e.to_string())?;

    let mut e1 = ClockCycleEngine::new();
    unscheduled
        .assembled
        .apply_seeds_to_engine(&mut e1)
        .map_err(|e| format!("Seed error (unscheduled): {}", e))?;
    let unscheduled_report = e1
        .run_program(&unscheduled.assembled.program)
        .map_err(|e| format!("Sim error (unscheduled): {}", e))?;

    let mut e2 = ClockCycleEngine::new();
    scheduled
        .assembled
        .apply_seeds_to_engine(&mut e2)
        .map_err(|e| format!("Seed error (scheduled): {}", e))?;
    let scheduled_report = e2
        .run_program(&scheduled.assembled.program)
        .map_err(|e| format!("Sim error (scheduled): {}", e))?;

    let mut regs1 = [0u64; 8];
    let mut regs2 = [0u64; 8];
    for r in 0..8 {
        regs1[r] = bits512_to_u64(&e1.processor.cores[0].zmm_registers[r].bits);
        regs2[r] = bits512_to_u64(&e2.processor.cores[0].zmm_registers[r].bits);
    }

    let mut l1_parity = true;
    let mut final_l1_lines = Vec::new();
    for idx in 0..128usize {
        let v1 = e1.processor.cores[0]
            .memory
            .l1
            .read_line(idx, Seconds(1.0e-8), Hertz(4.2e9))
            .map(|(b, _)| bits512_to_u64(&b))
            .unwrap_or(0);
        let v2 = e2.processor.cores[0]
            .memory
            .l1
            .read_line(idx, Seconds(1.0e-8), Hertz(4.2e9))
            .map(|(b, _)| bits512_to_u64(&b))
            .unwrap_or(0);
        if v1 != v2 {
            l1_parity = false;
        }
        if v2 != 0 && idx < SPILL_BASE {
            final_l1_lines.push((idx, v2));
        }
    }

    let bit_exact_parity = (regs1 == regs2) && l1_parity;
    let cycle_reduction = (unscheduled_report.total_executed_cycles as i64)
        - (scheduled_report.total_executed_cycles as i64);
    let e_base = unscheduled_report.total_energy_joules.max(1.0e-24);
    let energy_saved_pct =
        ((unscheduled_report.total_energy_joules - scheduled_report.total_energy_joules) / e_base)
            * 100.0;
    let bus_hamming_reduction = (unscheduled.stats.estimated_bus_hamming_transitions as i64)
        - (scheduled.stats.estimated_bus_hamming_transitions as i64);

    Ok(CompilerComparisonReport {
        program_name: scheduled.assembled.program.name.clone(),
        unscheduled,
        scheduled,
        unscheduled_report,
        scheduled_report,
        cycle_reduction,
        energy_saved_pct,
        bus_hamming_reduction,
        bit_exact_parity,
        final_registers_u64: regs2,
        final_l1_lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_chacha20_quarter_round_exact_rfc8439() {
        let src = r#"
            program "ChaCha20 QR High-Level";
            seed l1[0] = 0x11111111;
            seed l1[1] = 0x01020304;
            seed l1[2] = 0x9b8d6f43;
            seed l1[3] = 0x01234567;

            let a = l1[0];
            let b = l1[1];
            let c = l1[2];
            let d = l1[3];

            a = a + b;
            d = rotl32(d ^ a, 16);
            c = c + d;
            b = rotl32(b ^ c, 12);
            a = a + b;
            d = rotl32(d ^ a, 8);
            c = c + d;
            b = rotl32(b ^ c, 7);

            l1[4] = a;
            l1[5] = b;
            l1[6] = c;
            l1[7] = d;
        "#;

        let cmp = compile_and_compare_th(src).expect("compile & run ChaCha20 QR .th");
        assert!(cmp.bit_exact_parity);
        let l1: HashMap<usize, u64> = cmp.final_l1_lines.into_iter().collect();
        assert_eq!(l1.get(&4).copied(), Some(0xEA2A_92F4));
        assert_eq!(l1.get(&5).copied(), Some(0xCB1C_F8CE));
        assert_eq!(l1.get(&6).copied(), Some(0x4581_472E));
        assert_eq!(l1.get(&7).copied(), Some(0x5881_C4BB));
    }

    #[test]
    fn test_compile_for_loop_dynamic_l1_and_constant_folding() {
        let src = r#"
            program "Dynamic Loop Sum";
            seed l1[0] = 0x00000010;
            seed l1[1] = 0x00000020;
            seed l1[2] = 0x00000030;
            seed l1[3] = 0x00000040;

            let acc = 0 + (5 ^ 5);
            for (i = 0; i < 4; i = i + 1) {
                let v = l1[i];
                acc = acc + v;
            }
            l1[10] = acc;
        "#;

        let cmp = compile_and_compare_th(src).expect("compile & run loop .th");
        assert!(cmp.bit_exact_parity);
        assert!(cmp.scheduled.stats.constant_folds >= 2);
        let l1: HashMap<usize, u64> = cmp.final_l1_lines.into_iter().collect();
        assert_eq!(l1.get(&10).copied(), Some(0x0000_00A0));
    }

    #[test]
    fn test_thermo_scheduler_reduces_cycles_on_independent_chains() {
        let src = r#"
            program "Parallel Chains";
            seed l1[0] = 0x13579BDF;
            seed l1[1] = 0x2468ACE0;
            seed l1[2] = 0xCAFEBABE;
            seed l1[3] = 0xDEADBEEF;

            let a = l1[0];
            let b = l1[1];
            let c = l1[2];
            let d = l1[3];

            // Dependent chain 1 (back-to-back RAW hazards when unscheduled)
            a = a + 7;
            a = rotl32(a, 5);
            a = a ^ 0x3333;
            // Independent chain 2
            b = b + 9;
            b = rotr32(b, 3);
            b = b ^ 0x5555;
            // Independent chain 3
            c = c + 11;
            c = rotl32(c, 7);
            c = c ^ 0x7777;
            // Independent chain 4
            d = d + 13;
            d = rotr32(d, 11);
            d = d ^ 0x9999;

            l1[10] = a;
            l1[11] = b;
            l1[12] = c;
            l1[13] = d;
        "#;

        let cmp = compile_and_compare_th(src).expect("compile & compare parallel chains");
        assert!(cmp.bit_exact_parity);
        assert!(cmp.scheduled.stats.dag_reorderings > 0);
        assert!(
            cmp.cycle_reduction > 0,
            "Expected Thermodynamic DAG scheduler to eliminate RAW hazard stalls (unsched={} vs sched={})",
            cmp.unscheduled_report.total_executed_cycles,
            cmp.scheduled_report.total_executed_cycles
        );
    }
}
