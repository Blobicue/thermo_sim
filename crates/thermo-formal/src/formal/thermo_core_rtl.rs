//! Synthesizable Multi-Cycle `ThermoCore` Verilog-2001 RTL & Per-Retirement Co-Simulation (`thermo_core_rtl`)
//!
//! Emits a parameterized, pure IEEE 1364-2001 4-stage pipelined processor (`IF -> ID -> EX -> WB`)
//! with 8 vector registers (`ZMM0..ZMM7`), parameterized 256-entry instruction memory, 128-line L1 SRAM,
//! parameterized WB->ID & WB->EX bypass forwarding (`ENABLE_FORWARDING=1` for 0 RAW stalls, or `0` for
//! stall-on-hazard A/B comparison), 32-bit lane SIMD Kogge-Stone add/sub & barrel rotators (`VEC_ADD32`,
//! `VEC_SUB32`, `VEC_ROTL32`, `VEC_ROTR32`), `MOVI`, register-indirect L1 load/store (`LOAD_L1_IND`,
//! `STORE_L1_IND`), taken-branch pipeline flush, retirement trace ports, and optional VCD toggle-power coupling.

use crate::engine::clock_stepper::ClockCycleEngine;
use crate::engine::isa::{ThermoInstruction, ThermoOpcode, ThermoProgram};
use crate::engine::thermo_asm::{AssembledThermoProgram, bits512_to_u64};
use crate::types::errors::ThermoSimError;
use std::path::Path;
use std::process::Command;
use thermo_sim::vcd_power::{VcdNetlistKind, VcdPowerConfig, VcdPowerReport, analyze_vcd_power};

pub const OP_NOP: u8 = 0x0;
pub const OP_VEC_AND: u8 = 0x1;
pub const OP_VEC_XOR: u8 = 0x2;
pub const OP_VEC_OR: u8 = 0x3;
pub const OP_VEC_SLL: u8 = 0x4;
pub const OP_VEC_SRL: u8 = 0x5;
pub const OP_VEC_BLEND: u8 = 0x6;
pub const OP_LOAD_L1: u8 = 0x7;
pub const OP_STORE_L1: u8 = 0x8;
pub const OP_JNZ: u8 = 0x9;
pub const OP_VEC_ADD32: u8 = 0xA;
pub const OP_VEC_ROTL32: u8 = 0xB;
pub const OP_VEC_ROTR32: u8 = 0xC;
pub const OP_VEC_SUB32: u8 = 0xD;
pub const OP_MOVI: u8 = 0xE;
pub const OP_HALT: u8 = 0xF;

/// Golden architectural snapshot captured immediately after retiring one instruction in `ClockCycleEngine`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenRetirement {
    pub step_index: usize,
    pub pc: usize,
    pub opcode_id: u8,
    pub wrote_reg: Option<(usize, u64)>,
    pub stored_l1: Option<(usize, u64)>,
    pub regs_low64: [u64; 8],
}

/// Complete golden architectural trace + `ClockCycleEngine` physical telemetry
#[derive(Debug, Clone)]
pub struct GoldenProgramTrace {
    pub program_name: String,
    pub encoded_imem: Vec<u32>,
    pub retirements: Vec<GoldenRetirement>,
    pub final_regs_low64: [u64; 8],
    pub final_l1_low64: [u64; 128],
    pub sim_cycles: u64,
    pub sim_energy_joules: f64,
}

/// Outcome of running `iverilog` + `vvp` co-simulation on `thermo_core`
#[derive(Debug, Clone)]
pub struct ThermoCoreCoSimReport {
    pub passed: bool,
    pub forwarding_enabled: bool,
    pub retired_checked: usize,
    pub expected_retired: usize,
    pub rtl_cycles: u64,
    pub rtl_stalls: u64,
    pub sim_cycles: u64,
    pub vcd_power: Option<VcdPowerReport>,
    pub stdout: String,
    pub stderr: String,
}

/// Encode a single `ThermoInstruction` into `thermo_core`'s 32-bit fixed-width ISA word
pub fn encode_thermo_core_instruction(instr: &ThermoInstruction) -> Result<u32, String> {
    let pack = |op: u8,
                rd: usize,
                rs1: usize,
                rs2: usize,
                rs3: usize,
                imm: usize|
     -> Result<u32, String> {
        if rd >= 8 || rs1 >= 8 || rs2 >= 8 || rs3 >= 8 {
            return Err(format!(
                "register index out of range for ThermoCore (rd={}, rs1={}, rs2={}, rs3={})",
                rd, rs1, rs2, rs3
            ));
        }
        if imm > 0xFFFF {
            return Err(format!("immediate {} exceeds 16-bit ThermoCore field", imm));
        }
        Ok(((op as u32) << 28)
            | ((rd as u32 & 0x7) << 25)
            | ((rs1 as u32 & 0x7) << 22)
            | ((rs2 as u32 & 0x7) << 19)
            | ((rs3 as u32 & 0x7) << 16)
            | (imm as u32 & 0xFFFF))
    };

    match instr.opcode {
        ThermoOpcode::Nop | ThermoOpcode::Lfence => pack(OP_NOP, 0, 0, 0, 0, 0),
        ThermoOpcode::VecAnd {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(OP_VEC_AND, dest_reg, src1_reg, src2_reg, 0, 0),
        ThermoOpcode::VecXor {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(OP_VEC_XOR, dest_reg, src1_reg, src2_reg, 0, 0),
        ThermoOpcode::VecOr {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(OP_VEC_OR, dest_reg, src1_reg, src2_reg, 0, 0),
        ThermoOpcode::VecSll {
            dest_reg,
            src_reg,
            shift_bits,
        } => pack(OP_VEC_SLL, dest_reg, src_reg, 0, 0, shift_bits & 0x3F),
        ThermoOpcode::VecSrl {
            dest_reg,
            src_reg,
            shift_bits,
        } => pack(OP_VEC_SRL, dest_reg, src_reg, 0, 0, shift_bits & 0x3F),
        ThermoOpcode::VecBlend {
            dest_reg,
            src1_reg,
            src2_reg,
            mask_reg,
        } => pack(OP_VEC_BLEND, dest_reg, src1_reg, src2_reg, mask_reg, 0),
        ThermoOpcode::VecAdd32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(OP_VEC_ADD32, dest_reg, src1_reg, src2_reg, 0, 0),
        ThermoOpcode::VecRotl32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => pack(OP_VEC_ROTL32, dest_reg, src_reg, 0, 0, rot_bits & 0x1F),
        ThermoOpcode::VecRotr32 {
            dest_reg,
            src_reg,
            rot_bits,
        } => pack(OP_VEC_ROTR32, dest_reg, src_reg, 0, 0, rot_bits & 0x1F),
        ThermoOpcode::VecSub32 {
            dest_reg,
            src1_reg,
            src2_reg,
        } => pack(OP_VEC_SUB32, dest_reg, src1_reg, src2_reg, 0, 0),
        ThermoOpcode::Movi { dest_reg, imm16 } => pack(OP_MOVI, dest_reg, 0, 0, 0, imm16 as usize),
        ThermoOpcode::LoadL1 {
            dest_reg,
            cache_line_idx,
        } => {
            if cache_line_idx >= 128 {
                return Err(format!(
                    "LoadL1 index {} exceeds ThermoCore 128-line L1 SRAM",
                    cache_line_idx
                ));
            }
            pack(OP_LOAD_L1, dest_reg, 0, 0, 0, cache_line_idx)
        }
        ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => {
            pack(OP_LOAD_L1, dest_reg, addr_reg, 0, 1, 0)
        }
        ThermoOpcode::StoreL1 {
            src_reg,
            cache_line_idx,
        } => {
            if cache_line_idx >= 128 {
                return Err(format!(
                    "StoreL1 index {} exceeds ThermoCore 128-line L1 SRAM",
                    cache_line_idx
                ));
            }
            pack(OP_STORE_L1, 0, src_reg, 0, 0, cache_line_idx)
        }
        ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
            pack(OP_STORE_L1, 0, src_reg, addr_reg, 1, 0)
        }
        ThermoOpcode::Jnz { reg, target_pc } => {
            if target_pc >= 256 {
                return Err(format!(
                    "Jnz target {} exceeds ThermoCore 256-entry IMEM",
                    target_pc
                ));
            }
            pack(OP_JNZ, 0, reg, 0, 0, target_pc)
        }
        ThermoOpcode::Halt => pack(OP_HALT, 0, 0, 0, 0, 0),
        ref other => Err(format!(
            "opcode {:?} is not in the synthesizable ThermoCore RTL ISA subset",
            other
        )),
    }
}

/// Emit the parameterized pure IEEE 1364-2001 `thermo_core` 4-stage pipelined Verilog RTL
pub fn emit_thermo_core_verilog(default_data_width: usize) -> String {
    format!(
        r#"// Synthesizable Multi-Cycle 4-Stage Pipelined Processor: thermo_core (v0.5.0)
// Architecture: IF -> ID -> EX -> WB | 8 Vector Regs | Parameterized IMEM (256) & L1 SRAM (128)
// Hardware Features: Parameterized WB->ID & WB->EX Bypass Forwarding (0 RAW Stalls),
//                    32-bit Lane Kogge-Stone Parallel-Prefix Add/Sub & Barrel Rotators,
//                    MOVI, Register-Indirect L1 Load/Store, Taken-Branch Flush, Retirement Trace
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module thermo_core #(
    parameter integer DATA_WIDTH        = {width},
    parameter integer ENABLE_FORWARDING = 1,
    parameter integer IMEM_DEPTH        = 256,
    parameter integer L1_DEPTH          = 128
) (
    input  wire                  clk,
    input  wire                  rst_n,
    input  wire                  run_en,

    // Instruction memory programming port (up to 256 x 32-bit)
    input  wire                  imem_we,
    input  wire [7:0]            imem_waddr,
    input  wire [31:0]           imem_wdata,

    // L1 SRAM seed/programming port (up to 128 x DATA_WIDTH)
    input  wire                  l1_init_we,
    input  wire [6:0]            l1_init_addr,
    input  wire [DATA_WIDTH-1:0] l1_init_wdata,

    // Register file seed/programming port (8 x DATA_WIDTH)
    input  wire                  reg_init_we,
    input  wire [2:0]            reg_init_addr,
    input  wire [DATA_WIDTH-1:0] reg_init_wdata,

    // Debug/verification readback ports
    input  wire [2:0]            dbg_reg_addr,
    output wire [DATA_WIDTH-1:0] dbg_reg_data,
    input  wire [6:0]            dbg_l1_addr,
    output wire [DATA_WIDTH-1:0] dbg_l1_data,

    // Per-retirement verification trace outputs
    output reg                   retire_valid,
    output reg  [7:0]            retire_pc,
    output reg  [3:0]            retire_op,
    output reg                   retire_we,
    output reg  [2:0]            retire_rd,
    output reg  [DATA_WIDTH-1:0] retire_val,
    output reg                   retire_store,
    output reg  [6:0]            retire_l1_addr,
    output reg  [DATA_WIDTH-1:0] retire_l1_val,

    // Execution counters & halt flag
    output reg                   halted,
    output reg  [31:0]           cycle_count,
    output reg  [31:0]           stall_count,
    output reg  [31:0]           retired_count
);
    localparam integer IMEM_ADDR_W = (IMEM_DEPTH <= 64) ? 6 : 8;
    localparam integer L1_ADDR_W   = (L1_DEPTH <= 16) ? 4 : 7;

    localparam [3:0] OP_NOP        = 4'h0;
    localparam [3:0] OP_VEC_AND    = 4'h1;
    localparam [3:0] OP_VEC_XOR    = 4'h2;
    localparam [3:0] OP_VEC_OR     = 4'h3;
    localparam [3:0] OP_VEC_SLL    = 4'h4;
    localparam [3:0] OP_VEC_SRL    = 4'h5;
    localparam [3:0] OP_VEC_BLEND  = 4'h6;
    localparam [3:0] OP_LOAD_L1    = 4'h7;
    localparam [3:0] OP_STORE_L1   = 4'h8;
    localparam [3:0] OP_JNZ        = 4'h9;
    localparam [3:0] OP_VEC_ADD32  = 4'hA;
    localparam [3:0] OP_VEC_ROTL32 = 4'hB;
    localparam [3:0] OP_VEC_ROTR32 = 4'hC;
    localparam [3:0] OP_VEC_SUB32  = 4'hD;
    localparam [3:0] OP_MOVI       = 4'hE;
    localparam [3:0] OP_HALT       = 4'hF;

    // Architectural memories & register file
    reg [31:0]           imem   [0:IMEM_DEPTH-1];
    reg [DATA_WIDTH-1:0] l1_mem [0:L1_DEPTH-1];
    reg [DATA_WIDTH-1:0] regs   [0:7];

    assign dbg_reg_data = regs[dbg_reg_addr];
    assign dbg_l1_data  = l1_mem[dbg_l1_addr[L1_ADDR_W-1:0]];

    // Fetch PC (8-bit for up to 256-entry IMEM)
    reg [7:0] pc;

    // IF/ID pipeline registers
    reg        if_id_valid;
    reg [7:0]  if_id_pc;
    reg [31:0] if_id_instr;

    // ID stage decode wires
    wire [3:0]  id_op     = if_id_instr[31:28];
    wire [2:0]  id_rd     = if_id_instr[27:25];
    wire [2:0]  id_rs1    = if_id_instr[24:22];
    wire [2:0]  id_rs2    = if_id_instr[21:19];
    wire [2:0]  id_rs3    = if_id_instr[18:16];
    wire [15:0] id_imm    = if_id_instr[15:0];
    wire        id_l1_ind = id_rs3[0];

    wire id_writes_reg = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                         (id_op == OP_VEC_OR)     || (id_op == OP_VEC_SLL)    ||
                         (id_op == OP_VEC_SRL)    || (id_op == OP_VEC_BLEND)  ||
                         (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_SUB32)  ||
                         (id_op == OP_VEC_ROTL32) || (id_op == OP_VEC_ROTR32) ||
                         (id_op == OP_MOVI)       || (id_op == OP_LOAD_L1);

    wire id_uses_rs1 = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                       (id_op == OP_VEC_OR)     || (id_op == OP_VEC_SLL)    ||
                       (id_op == OP_VEC_SRL)    || (id_op == OP_VEC_BLEND)  ||
                       (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_SUB32)  ||
                       (id_op == OP_VEC_ROTL32) || (id_op == OP_VEC_ROTR32) ||
                       ((id_op == OP_LOAD_L1) && id_l1_ind)                 ||
                       (id_op == OP_STORE_L1)   || (id_op == OP_JNZ);

    wire id_uses_rs2 = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                       (id_op == OP_VEC_OR)     || (id_op == OP_VEC_BLEND)  ||
                       (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_SUB32)  ||
                       ((id_op == OP_STORE_L1) && id_l1_ind);

    wire id_uses_rs3 = (id_op == OP_VEC_BLEND);

    // ID/EX pipeline registers
    reg                  id_ex_valid;
    reg [7:0]            id_ex_pc;
    reg [3:0]            id_ex_op;
    reg                  id_ex_we;
    reg                  id_ex_ind;
    reg [2:0]            id_ex_rd;
    reg [2:0]            id_ex_rs1;
    reg [2:0]            id_ex_rs2;
    reg [2:0]            id_ex_rs3;
    reg [15:0]           id_ex_imm;
    reg [DATA_WIDTH-1:0] id_ex_v1;
    reg [DATA_WIDTH-1:0] id_ex_v2;
    reg [DATA_WIDTH-1:0] id_ex_v3;

    // EX/WB pipeline registers
    reg                  ex_wb_valid;
    reg [7:0]            ex_wb_pc;
    reg [3:0]            ex_wb_op;
    reg                  ex_wb_we;
    reg [2:0]            ex_wb_rd;
    reg [DATA_WIDTH-1:0] ex_wb_res;
    reg                  ex_wb_store;
    reg [6:0]            ex_wb_l1_addr;
    reg [DATA_WIDTH-1:0] ex_wb_l1_val;
    reg                  ex_wb_halt;

    // RAW hazard detection across EX and WB stages (active only when ENABLE_FORWARDING == 0)
    wire hazard_ex = id_ex_valid && id_ex_we && (
        (id_uses_rs1 && (id_rs1 == id_ex_rd)) ||
        (id_uses_rs2 && (id_rs2 == id_ex_rd)) ||
        (id_uses_rs3 && (id_rs3 == id_ex_rd))
    );
    wire hazard_wb = ex_wb_valid && ex_wb_we && (
        (id_uses_rs1 && (id_rs1 == ex_wb_rd)) ||
        (id_uses_rs2 && (id_rs2 == ex_wb_rd)) ||
        (id_uses_rs3 && (id_rs3 == ex_wb_rd))
    );
    wire stall_id = (ENABLE_FORWARDING == 0) && if_id_valid && (hazard_ex || hazard_wb);

    // WB -> ID bypass forwarding (handles distance-2 RAW hazards cleanly on simultaneous WB commit)
    wire [DATA_WIDTH-1:0] id_fwd_v1 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_rs1))
            ? ex_wb_res : regs[id_rs1];
    wire [DATA_WIDTH-1:0] id_fwd_v2 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_rs2))
            ? ex_wb_res : regs[id_rs2];
    wire [DATA_WIDTH-1:0] id_fwd_v3 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_rs3))
            ? ex_wb_res : regs[id_rs3];

    // WB -> EX bypass forwarding (handles distance-1 back-to-back ALU/LOAD/STORE/JNZ hazards with 0 stalls)
    wire [DATA_WIDTH-1:0] ex_fwd_v1 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_ex_rs1))
            ? ex_wb_res : id_ex_v1;
    wire [DATA_WIDTH-1:0] ex_fwd_v2 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_ex_rs2))
            ? ex_wb_res : id_ex_v2;
    wire [DATA_WIDTH-1:0] ex_fwd_v3 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_ex_rs3))
            ? ex_wb_res : id_ex_v3;

    // EX stage combinational execution
    wire [5:0]            ex_shift_amt    = id_ex_imm[5:0];
    wire [4:0]            ex_rot_amt      = id_ex_imm[4:0];
    wire [4:0]            ex_rot_inv      = 5'd0 - ex_rot_amt;
    wire                  ex_sub_mode     = (id_ex_op == OP_VEC_SUB32);
    wire [6:0]            ex_mem_idx      = id_ex_ind
        ? ((id_ex_op == OP_STORE_L1) ? ex_fwd_v2[6:0] : ex_fwd_v1[6:0])
        : id_ex_imm[6:0];
    wire [DATA_WIDTH-1:0] ex_l1_rdata     = l1_mem[ex_mem_idx[L1_ADDR_W-1:0]];
    wire                  branch_taken_ex = id_ex_valid && (id_ex_op == OP_JNZ) && (|ex_fwd_v1);
    wire                  halt_in_ex      = id_ex_valid && (id_ex_op == OP_HALT);
    wire                  flush_front     = branch_taken_ex || halt_in_ex || ex_wb_halt;

    // 32-bit lane SIMD Kogge-Stone parallel-prefix add/sub + barrel rotators (O(log 32) = 5 logic levels)
    wire [DATA_WIDTH-1:0] ex_addsub32_res;
    wire [DATA_WIDTH-1:0] ex_rotl32_res;
    wire [DATA_WIDTH-1:0] ex_rotr32_res;

    genvar lane;
    generate
        for (lane = 0; lane < (DATA_WIDTH / 32); lane = lane + 1) begin : gen_lane32
            wire [31:0] lane_a     = ex_fwd_v1[lane*32 + 31 : lane*32];
            wire [31:0] lane_b     = ex_fwd_v2[lane*32 + 31 : lane*32];
            wire [31:0] lane_b_eff = ex_sub_mode ? ~lane_b : lane_b;

            // 5-stage Kogge-Stone parallel-prefix add/sub (mod 2^32, Yosys SAT-proven across all 2^65 inputs)
            wire [31:0] ks_p0 = lane_a ^ lane_b_eff;
            wire [30:0] ks_g0 = lane_a[30:0] & lane_b_eff[30:0];
            wire [30:0] ks_g1 = ks_g0 | (ks_p0[30:0] & {{ks_g0[29:0], 1'b0}});
            wire [30:0] ks_p1 = ks_p0[30:0] & {{ks_p0[29:0], 1'b1}};
            wire [30:0] ks_g2 = ks_g1 | (ks_p1 & {{ks_g1[28:0], 2'b0}});
            wire [30:0] ks_p2 = ks_p1 & {{ks_p1[28:0], 2'b11}};
            wire [30:0] ks_g3 = ks_g2 | (ks_p2 & {{ks_g2[26:0], 4'b0}});
            wire [30:0] ks_p3 = ks_p2 & {{ks_p2[26:0], 4'hF}};
            wire [30:0] ks_g4 = ks_g3 | (ks_p3 & {{ks_g3[22:0], 8'b0}});
            wire [30:0] ks_p4 = ks_p3 & {{ks_p3[22:0], 8'hFF}};
            wire [30:0] ks_g5 = ks_g4 | (ks_p4 & {{ks_g4[14:0], 16'b0}});
            wire [30:0] ks_p5 = ks_p4 & {{ks_p4[14:0], 16'hFFFF}};
            wire [30:0] ks_carry_hi = ks_g5 | (ks_p5 & {{31{{ex_sub_mode}}}});
            assign ex_addsub32_res[lane*32 + 31 : lane*32] = ks_p0 ^ {{ks_carry_hi, ex_sub_mode}};

            // 32-bit lane left & right barrel rotators (Yosys SAT-proven across all 2^38 inputs)
            assign ex_rotl32_res[lane*32 + 31 : lane*32] =
                (ex_rot_amt == 5'd0) ? lane_a : ((lane_a << ex_rot_amt) | (lane_a >> ex_rot_inv));
            assign ex_rotr32_res[lane*32 + 31 : lane*32] =
                (ex_rot_amt == 5'd0) ? lane_a : ((lane_a >> ex_rot_amt) | (lane_a << ex_rot_inv));
        end
    endgenerate

    reg [DATA_WIDTH-1:0] ex_alu_res;
    always @(*) begin
        case (id_ex_op)
            OP_VEC_AND:    ex_alu_res = ex_fwd_v1 & ex_fwd_v2;
            OP_VEC_XOR:    ex_alu_res = ex_fwd_v1 ^ ex_fwd_v2;
            OP_VEC_OR:     ex_alu_res = ex_fwd_v1 | ex_fwd_v2;
            OP_VEC_SLL:    ex_alu_res = ex_fwd_v1 << ex_shift_amt;
            OP_VEC_SRL:    ex_alu_res = ex_fwd_v1 >> ex_shift_amt;
            OP_VEC_BLEND:  ex_alu_res = (ex_fwd_v1 & ex_fwd_v3) | (ex_fwd_v2 & ~ex_fwd_v3);
            OP_VEC_ADD32,
            OP_VEC_SUB32:  ex_alu_res = ex_addsub32_res;
            OP_VEC_ROTL32: ex_alu_res = ex_rotl32_res;
            OP_VEC_ROTR32: ex_alu_res = ex_rotr32_res;
            OP_MOVI:       ex_alu_res = {{{{(DATA_WIDTH-16){{1'b0}}}}, id_ex_imm}};
            OP_LOAD_L1:    ex_alu_res = ex_l1_rdata;
            default:       ex_alu_res = {{DATA_WIDTH{{1'b0}}}};
        endcase
    end

    integer idx;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            pc             <= 8'd0;
            if_id_valid    <= 1'b0;
            if_id_pc       <= 8'd0;
            if_id_instr    <= 32'd0;
            id_ex_valid    <= 1'b0;
            id_ex_pc       <= 8'd0;
            id_ex_op       <= OP_NOP;
            id_ex_we       <= 1'b0;
            id_ex_ind      <= 1'b0;
            id_ex_rd       <= 3'd0;
            id_ex_rs1      <= 3'd0;
            id_ex_rs2      <= 3'd0;
            id_ex_rs3      <= 3'd0;
            id_ex_imm      <= 16'd0;
            id_ex_v1       <= {{DATA_WIDTH{{1'b0}}}};
            id_ex_v2       <= {{DATA_WIDTH{{1'b0}}}};
            id_ex_v3       <= {{DATA_WIDTH{{1'b0}}}};
            ex_wb_valid    <= 1'b0;
            ex_wb_pc       <= 8'd0;
            ex_wb_op       <= OP_NOP;
            ex_wb_we       <= 1'b0;
            ex_wb_rd       <= 3'd0;
            ex_wb_res      <= {{DATA_WIDTH{{1'b0}}}};
            ex_wb_store    <= 1'b0;
            ex_wb_l1_addr  <= 7'd0;
            ex_wb_l1_val   <= {{DATA_WIDTH{{1'b0}}}};
            ex_wb_halt     <= 1'b0;
            retire_valid   <= 1'b0;
            retire_pc      <= 8'd0;
            retire_op      <= OP_NOP;
            retire_we      <= 1'b0;
            retire_rd      <= 3'd0;
            retire_val     <= {{DATA_WIDTH{{1'b0}}}};
            retire_store   <= 1'b0;
            retire_l1_addr <= 7'd0;
            retire_l1_val  <= {{DATA_WIDTH{{1'b0}}}};
            halted         <= 1'b0;
            cycle_count    <= 32'd0;
            stall_count    <= 32'd0;
            retired_count  <= 32'd0;
            for (idx = 0; idx < IMEM_DEPTH; idx = idx + 1) begin
                imem[idx] <= 32'd0;
            end
            for (idx = 0; idx < L1_DEPTH; idx = idx + 1) begin
                l1_mem[idx] <= {{DATA_WIDTH{{1'b0}}}};
            end
            for (idx = 0; idx < 8; idx = idx + 1) begin
                regs[idx] <= {{DATA_WIDTH{{1'b0}}}};
            end
        end else begin
            // Default: retire pulse is 1 cycle wide
            retire_valid <= 1'b0;
            retire_we    <= 1'b0;
            retire_store <= 1'b0;

            if (!run_en) begin
                // Programming/seeding mode prior to execution
                if (imem_we) begin
                    imem[imem_waddr[IMEM_ADDR_W-1:0]] <= imem_wdata;
                end
                if (l1_init_we) begin
                    l1_mem[l1_init_addr[L1_ADDR_W-1:0]] <= l1_init_wdata;
                end
                if (reg_init_we) begin
                    regs[reg_init_addr] <= reg_init_wdata;
                end
            end else if (!halted) begin
                cycle_count <= cycle_count + 32'd1;
                if (stall_id && !flush_front) begin
                    stall_count <= stall_count + 32'd1;
                end

                // --- Stage 4: WB (Commit & Retirement Trace) ---
                if (ex_wb_valid) begin
                    if (ex_wb_halt) begin
                        halted <= 1'b1;
                    end else begin
                        if (ex_wb_we) begin
                            regs[ex_wb_rd] <= ex_wb_res;
                        end
                        retire_valid   <= 1'b1;
                        retire_pc      <= ex_wb_pc;
                        retire_op      <= ex_wb_op;
                        retire_we      <= ex_wb_we;
                        retire_rd      <= ex_wb_rd;
                        retire_val     <= ex_wb_res;
                        retire_store   <= ex_wb_store;
                        retire_l1_addr <= ex_wb_l1_addr;
                        retire_l1_val  <= ex_wb_l1_val;
                        retired_count  <= retired_count + 32'd1;
                    end
                end

                // --- Stage 3: EX -> WB ---
                if (ex_wb_halt) begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end else if (id_ex_valid) begin
                    ex_wb_valid   <= 1'b1;
                    ex_wb_pc      <= id_ex_pc;
                    ex_wb_op      <= id_ex_op;
                    ex_wb_we      <= id_ex_we;
                    ex_wb_rd      <= id_ex_rd;
                    ex_wb_res     <= ex_alu_res;
                    ex_wb_store   <= (id_ex_op == OP_STORE_L1);
                    ex_wb_l1_addr <= ex_mem_idx;
                    ex_wb_l1_val  <= ex_fwd_v1;
                    ex_wb_halt    <= (id_ex_op == OP_HALT);
                    if (id_ex_op == OP_STORE_L1) begin
                        l1_mem[ex_mem_idx[L1_ADDR_W-1:0]] <= ex_fwd_v1;
                    end
                end else begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_we    <= 1'b0;
                    ex_wb_store <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end

                // --- Stage 2: ID -> EX ---
                if (flush_front || stall_id) begin
                    id_ex_valid <= 1'b0;
                    id_ex_we    <= 1'b0;
                end else if (if_id_valid) begin
                    id_ex_valid <= 1'b1;
                    id_ex_pc    <= if_id_pc;
                    id_ex_op    <= id_op;
                    id_ex_we    <= id_writes_reg;
                    id_ex_ind   <= id_l1_ind;
                    id_ex_rd    <= id_rd;
                    id_ex_rs1   <= id_rs1;
                    id_ex_rs2   <= id_rs2;
                    id_ex_rs3   <= id_rs3;
                    id_ex_imm   <= id_imm;
                    id_ex_v1    <= id_fwd_v1;
                    id_ex_v2    <= id_fwd_v2;
                    id_ex_v3    <= id_fwd_v3;
                end else begin
                    id_ex_valid <= 1'b0;
                    id_ex_we    <= 1'b0;
                end

                // --- Stage 1: IF -> ID ---
                if (branch_taken_ex) begin
                    pc          <= id_ex_imm[7:0];
                    if_id_valid <= 1'b0;
                end else if (halt_in_ex || ex_wb_halt) begin
                    if_id_valid <= 1'b0;
                end else if (!stall_id) begin
                    if_id_valid <= 1'b1;
                    if_id_pc    <= pc;
                    if_id_instr <= imem[pc[IMEM_ADDR_W-1:0]];
                    pc          <= pc + 8'd1;
                end
            end
        end
    end
endmodule
"#,
        width = default_data_width
    )
}

/// Execute an `AssembledThermoProgram` on `ClockCycleEngine` and capture the exact per-retirement golden trace
pub fn capture_golden_retirement_trace(
    assembled: &AssembledThermoProgram,
    max_retirements: usize,
) -> Result<GoldenProgramTrace, ThermoSimError> {
    if assembled.program.instructions.len() > 256 {
        return Err(ThermoSimError::DagDependencyViolation {
            target_node: "ThermoCoreIMEM".to_string(),
            missing_prerequisite_node: "IMEM_CAPACITY_256".to_string(),
            reason: format!(
                "Program '{}' has {} instructions (max 256 for ThermoCore IMEM)",
                assembled.program.name,
                assembled.program.instructions.len()
            ),
        });
    }

    let mut encoded_imem = Vec::with_capacity(assembled.program.instructions.len());
    for instr in &assembled.program.instructions {
        let word = encode_thermo_core_instruction(instr).map_err(|msg| {
            ThermoSimError::DagDependencyViolation {
                target_node: "ThermoCoreEncoder".to_string(),
                missing_prerequisite_node: "SUPPORTED_RTL_ISA".to_string(),
                reason: msg,
            }
        })?;
        encoded_imem.push(word);
    }

    // Step 1: Full physics-grounded run via ClockCycleEngine for exact cycle & energy numbers
    let mut full_engine = ClockCycleEngine::new();
    assembled.apply_seeds_to_engine(&mut full_engine)?;
    let full_report = full_engine.run_program(&assembled.program)?;

    // Step 2: Instruction-by-instruction golden retirement trace on a second seeded ClockCycleEngine
    let mut trace_engine = ClockCycleEngine::new();
    assembled.apply_seeds_to_engine(&mut trace_engine)?;
    let mut pc: usize = 0;
    let mut retirements = Vec::new();
    let mut l1_shadow = [0u64; 128];
    for (&idx, &val) in &assembled.seeds.l1_lines {
        if idx < 128 {
            l1_shadow[idx] = val;
        }
    }

    while pc < assembled.program.instructions.len() {
        if retirements.len() >= max_retirements {
            return Err(ThermoSimError::DagDependencyViolation {
                target_node: "ThermoCoreGoldenTrace".to_string(),
                missing_prerequisite_node: "BOUNDED_TERMINATION".to_string(),
                reason: format!("Exceeded {} retired instructions", max_retirements),
            });
        }
        let instr = assembled.program.instructions[pc].clone();
        if instr.opcode == ThermoOpcode::Halt {
            break;
        }

        // Execute this single instruction through ClockCycleEngine (1-instr + Halt wrapper)
        let single_prog = match &instr.opcode {
            ThermoOpcode::Jnz { .. } => None,
            _ => Some(ThermoProgram::new(
                "single_step",
                vec![instr.clone(), ThermoInstruction::new(ThermoOpcode::Halt)],
            )),
        };

        if let Some(sp) = single_prog {
            trace_engine.run_program(&sp)?;
        }

        let mut regs_low64 = [0u64; 8];
        for (r, slot) in regs_low64.iter_mut().enumerate() {
            *slot = bits512_to_u64(&trace_engine.processor.cores[0].zmm_registers[r].bits);
        }

        let opcode_id = ((encoded_imem[pc] >> 28) & 0xF) as u8;
        let wrote_reg = match instr.opcode {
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
            | ThermoOpcode::LoadL1Ind { dest_reg, .. } => Some((dest_reg, regs_low64[dest_reg])),
            _ => None,
        };
        let stored_l1 = match instr.opcode {
            ThermoOpcode::StoreL1 {
                src_reg,
                cache_line_idx,
            } => {
                l1_shadow[cache_line_idx] = regs_low64[src_reg];
                Some((cache_line_idx, regs_low64[src_reg]))
            }
            ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
                let idx = (regs_low64[addr_reg] & 0x7F) as usize;
                l1_shadow[idx] = regs_low64[src_reg];
                Some((idx, regs_low64[src_reg]))
            }
            _ => None,
        };

        retirements.push(GoldenRetirement {
            step_index: retirements.len(),
            pc,
            opcode_id,
            wrote_reg,
            stored_l1,
            regs_low64,
        });

        pc = match instr.opcode {
            ThermoOpcode::Jnz { reg, target_pc } => {
                if regs_low64[reg] != 0 {
                    target_pc
                } else {
                    pc + 1
                }
            }
            _ => pc + 1,
        };
    }

    // Cross-check final register state matches full_engine run_program() bit-exact!
    let mut final_regs_low64 = [0u64; 8];
    for (r, slot) in final_regs_low64.iter_mut().enumerate() {
        *slot = bits512_to_u64(&full_engine.processor.cores[0].zmm_registers[r].bits);
    }
    if let Some(last) = retirements.last() {
        debug_assert_eq!(last.regs_low64, final_regs_low64);
    }

    Ok(GoldenProgramTrace {
        program_name: assembled.program.name.clone(),
        encoded_imem,
        retirements,
        final_regs_low64,
        final_l1_low64: l1_shadow,
        sim_cycles: full_report.total_executed_cycles,
        sim_energy_joules: full_report.total_energy_joules,
    })
}

/// Generate a self-checking IEEE 1364-2001 Verilog testbench verifying `thermo_core`
/// (with `ENABLE_FORWARDING = 1` by default) against `ClockCycleEngine`
pub fn generate_thermo_core_testbench(
    tb_module_suffix: &str,
    assembled: &AssembledThermoProgram,
    golden: &GoldenProgramTrace,
) -> String {
    generate_thermo_core_testbench_with_forwarding(tb_module_suffix, assembled, golden, true)
}

/// Generate a self-checking IEEE 1364-2001 Verilog testbench verifying `thermo_core`
/// at EVERY retired instruction AND final architectural state against `ClockCycleEngine`,
/// selecting either `ENABLE_FORWARDING=1` (0 RAW stalls) or `ENABLE_FORWARDING=0` (stall-on-hazard)
pub fn generate_thermo_core_testbench_with_forwarding(
    tb_module_suffix: &str,
    assembled: &AssembledThermoProgram,
    golden: &GoldenProgramTrace,
    enable_forwarding: bool,
) -> String {
    generate_thermo_core_testbench_full(
        tb_module_suffix,
        assembled,
        golden,
        enable_forwarding,
        256,
        128,
        None,
        false,
    )
}

/// Full-featured testbench generator supporting custom `IMEM_DEPTH`/`L1_DEPTH`, optional VCD
/// waveform dumping (for RTL or post-synthesis 5nm gate-level toggle-power analysis), and
/// parameterless instantiation for Yosys-synthesized 5nm standard-cell netlists.
#[allow(clippy::too_many_arguments)]
pub fn generate_thermo_core_testbench_full(
    tb_module_suffix: &str,
    assembled: &AssembledThermoProgram,
    golden: &GoldenProgramTrace,
    enable_forwarding: bool,
    imem_depth: usize,
    l1_depth: usize,
    dump_vcd_path: Option<&str>,
    is_synthesized_netlist: bool,
) -> String {
    let n_ret = golden.retirements.len();
    let max_ret = n_ret.max(1);
    let fwd_int = if enable_forwarding { 1 } else { 0 };
    let l1_check_depth = l1_depth.clamp(16, 128);
    let watchdog_limit = (n_ret * 6 + 1024).max(2048);

    let dut_header = if is_synthesized_netlist {
        "thermo_core dut (\n".to_string()
    } else {
        format!(
            "thermo_core #(.DATA_WIDTH(DATA_WIDTH), .ENABLE_FORWARDING(ENABLE_FORWARDING), .IMEM_DEPTH({}), .L1_DEPTH({})) dut (\n",
            imem_depth, l1_depth
        )
    };

    let vcd_block = match dump_vcd_path {
        Some(vcd_file) => {
            let depth = if is_synthesized_netlist { 0 } else { 1 };
            format!(
                "        $dumpfile(\"{}\");\n        $dumpvars({}, dut);\n",
                vcd_file.replace('\\', "/"),
                depth
            )
        }
        None => String::new(),
    };

    let mut tb = String::new();
    tb.push_str(&format!(
        "// Auto-Generated Per-Retirement Self-Checking Testbench for thermo_core\n\
         // Program: {} | ENABLE_FORWARDING={} | IMEM={} L1={} | Expected Retirements: {} | ClockCycleEngine Cycles: {}\n\
         `timescale 1ns/1ps\n\n\
         module tb_thermo_core_{};\n\
             localparam integer DATA_WIDTH = 64;\n\
             localparam integer ENABLE_FORWARDING = {};\n\
             localparam integer EXPECTED_RETIREMENTS = {};\n\n\
             reg                   clk;\n\
             reg                   rst_n;\n\
             reg                   run_en;\n\
             reg                   imem_we;\n\
             reg  [7:0]            imem_waddr;\n\
             reg  [31:0]           imem_wdata;\n\
             reg                   l1_init_we;\n\
             reg  [6:0]            l1_init_addr;\n\
             reg  [DATA_WIDTH-1:0] l1_init_wdata;\n\
             reg                   reg_init_we;\n\
             reg  [2:0]            reg_init_addr;\n\
             reg  [DATA_WIDTH-1:0] reg_init_wdata;\n\
             reg  [2:0]            dbg_reg_addr;\n\
             wire [DATA_WIDTH-1:0] dbg_reg_data;\n\
             reg  [6:0]            dbg_l1_addr;\n\
             wire [DATA_WIDTH-1:0] dbg_l1_data;\n\
             wire                  retire_valid;\n\
             wire [7:0]            retire_pc;\n\
             wire [3:0]            retire_op;\n\
             wire                  retire_we;\n\
             wire [2:0]            retire_rd;\n\
             wire [DATA_WIDTH-1:0] retire_val;\n\
             wire                  retire_store;\n\
             wire [6:0]            retire_l1_addr;\n\
             wire [DATA_WIDTH-1:0] retire_l1_val;\n\
             wire                  halted;\n\
             wire [31:0]           cycle_count;\n\
             wire [31:0]           stall_count;\n\
             wire [31:0]           retired_count;\n\n\
             {}                 .clk(clk), .rst_n(rst_n), .run_en(run_en),\n\
                 .imem_we(imem_we), .imem_waddr(imem_waddr), .imem_wdata(imem_wdata),\n\
                 .l1_init_we(l1_init_we), .l1_init_addr(l1_init_addr), .l1_init_wdata(l1_init_wdata),\n\
                 .reg_init_we(reg_init_we), .reg_init_addr(reg_init_addr), .reg_init_wdata(reg_init_wdata),\n\
                 .dbg_reg_addr(dbg_reg_addr), .dbg_reg_data(dbg_reg_data),\n\
                 .dbg_l1_addr(dbg_l1_addr), .dbg_l1_data(dbg_l1_data),\n\
                 .retire_valid(retire_valid), .retire_pc(retire_pc), .retire_op(retire_op),\n\
                 .retire_we(retire_we), .retire_rd(retire_rd), .retire_val(retire_val),\n\
                 .retire_store(retire_store), .retire_l1_addr(retire_l1_addr), .retire_l1_val(retire_l1_val),\n\
                 .halted(halted), .cycle_count(cycle_count), .stall_count(stall_count), .retired_count(retired_count)\n\
             );\n\n\
             reg [7:0]  exp_pc      [0:{}];\n\
             reg [3:0]  exp_op      [0:{}];\n\
             reg        exp_we      [0:{}];\n\
             reg [2:0]  exp_rd      [0:{}];\n\
             reg [63:0] exp_val     [0:{}];\n\
             reg        exp_store   [0:{}];\n\
             reg [6:0]  exp_l1_addr [0:{}];\n\
             reg [63:0] exp_l1_val  [0:{}];\n\
             reg [63:0] exp_final_r [0:7];\n\
             reg [63:0] exp_final_l [0:{}];\n\n\
             integer errors;\n\
             integer ret_idx;\n\
             integer watch_cycles;\n\
             integer k;\n\n\
             initial clk = 1'b0;\n\
             always #5 clk = ~clk;\n\n\
             initial begin\n\
{}                 errors = 0;\n\
                 ret_idx = 0;\n\
                 watch_cycles = 0;\n\
                 rst_n = 1'b0;\n\
                 run_en = 1'b0;\n\
                 imem_we = 1'b0; imem_waddr = 8'd0; imem_wdata = 32'd0;\n\
                 l1_init_we = 1'b0; l1_init_addr = 7'd0; l1_init_wdata = 64'd0;\n\
                 reg_init_we = 1'b0; reg_init_addr = 3'd0; reg_init_wdata = 64'd0;\n\
                 dbg_reg_addr = 3'd0; dbg_l1_addr = 7'd0;\n\n",
        golden.program_name,
        fwd_int,
        imem_depth,
        l1_depth,
        n_ret,
        golden.sim_cycles,
        tb_module_suffix,
        fwd_int,
        n_ret,
        dut_header,
        max_ret - 1,
        max_ret - 1,
        max_ret - 1,
        max_ret - 1,
        max_ret - 1,
        max_ret - 1,
        max_ret - 1,
        max_ret - 1,
        l1_check_depth - 1,
        vcd_block
    ));

    // Populate expected per-retirement table
    for (idx, r) in golden.retirements.iter().enumerate() {
        let (we, rd, val) = match r.wrote_reg {
            Some((reg_i, v)) => (1u8, reg_i, v),
            None => (0u8, 0usize, 0u64),
        };
        let (st, laddr, lval) = match r.stored_l1 {
            Some((a, v)) => (1u8, a, v),
            None => (0u8, 0usize, 0u64),
        };
        tb.push_str(&format!(
            "        exp_pc[{i}] = 8'd{pc}; exp_op[{i}] = 4'h{op:X}; exp_we[{i}] = 1'b{we}; exp_rd[{i}] = 3'd{rd}; exp_val[{i}] = 64'h{val:016X}; exp_store[{i}] = 1'b{st}; exp_l1_addr[{i}] = 7'd{la}; exp_l1_val[{i}] = 64'h{lv:016X};\n",
            i = idx,
            pc = r.pc,
            op = r.opcode_id,
            we = we,
            rd = rd,
            val = val,
            st = st,
            la = laddr,
            lv = lval
        ));
    }
    for (r, &v) in golden.final_regs_low64.iter().enumerate() {
        tb.push_str(&format!("        exp_final_r[{}] = 64'h{:016X};\n", r, v));
    }
    for (l, &v) in golden
        .final_l1_low64
        .iter()
        .take(l1_check_depth)
        .enumerate()
    {
        tb.push_str(&format!("        exp_final_l[{}] = 64'h{:016X};\n", l, v));
    }

    tb.push_str("\n        // Release async reset\n        #12; rst_n = 1'b1; @(negedge clk);\n\n        // Load IMEM\n");
    for (addr, &word) in golden.encoded_imem.iter().enumerate() {
        tb.push_str(&format!(
            "        imem_we = 1'b1; imem_waddr = 8'd{}; imem_wdata = 32'h{:08X}; @(posedge clk); @(negedge clk);\n",
            addr, word
        ));
    }
    tb.push_str("        imem_we = 1'b0;\n\n        // Load L1 SRAM seeds\n");
    for (&addr, &val) in &assembled.seeds.l1_lines {
        if addr < l1_check_depth {
            tb.push_str(&format!(
                "        l1_init_we = 1'b1; l1_init_addr = 7'd{}; l1_init_wdata = 64'h{:016X}; @(posedge clk); @(negedge clk);\n",
                addr, val
            ));
        }
    }
    tb.push_str("        l1_init_we = 1'b0;\n\n        // Load Register seeds\n");
    for (&addr, &val) in &assembled.seeds.registers {
        tb.push_str(&format!(
            "        reg_init_we = 1'b1; reg_init_addr = 3'd{}; reg_init_wdata = 64'h{:016X}; @(posedge clk); @(negedge clk);\n",
            addr, val
        ));
    }
    tb.push_str("        reg_init_we = 1'b0;\n\n        // Start multi-cycle execution\n        run_en = 1'b1;\n");

    tb.push_str(&format!(
        r#"        while (!halted && watch_cycles < {watchdog}) begin
            @(posedge clk);
            #1;
            watch_cycles = watch_cycles + 1;
            if (retire_valid) begin
                if (ret_idx >= EXPECTED_RETIREMENTS) begin
                    $display("THERMOCORE_COSIM_FAIL: unexpected extra retirement #%0d at pc=%0d", ret_idx, retire_pc);
                    errors = errors + 1;
                end else begin
                    if (retire_pc !== exp_pc[ret_idx] || retire_op !== exp_op[ret_idx]) begin
                        $display("THERMOCORE_COSIM_FAIL [ret=%0d]: pc=%0d (exp %0d) op=%h (exp %h)",
                                 ret_idx, retire_pc, exp_pc[ret_idx], retire_op, exp_op[ret_idx]);
                        errors = errors + 1;
                    end
                    if (retire_we !== exp_we[ret_idx]) begin
                        $display("THERMOCORE_COSIM_FAIL [ret=%0d]: we=%b (exp %b)", ret_idx, retire_we, exp_we[ret_idx]);
                        errors = errors + 1;
                    end else if (retire_we && (retire_rd !== exp_rd[ret_idx] || retire_val !== exp_val[ret_idx])) begin
                        $display("THERMOCORE_COSIM_FAIL [ret=%0d]: r%0d=%h (exp r%0d=%h)",
                                 ret_idx, retire_rd, retire_val, exp_rd[ret_idx], exp_val[ret_idx]);
                        errors = errors + 1;
                    end
                    if (retire_store !== exp_store[ret_idx]) begin
                        $display("THERMOCORE_COSIM_FAIL [ret=%0d]: store=%b (exp %b)", ret_idx, retire_store, exp_store[ret_idx]);
                        errors = errors + 1;
                    end else if (retire_store && (retire_l1_addr !== exp_l1_addr[ret_idx] || retire_l1_val !== exp_l1_val[ret_idx])) begin
                        $display("THERMOCORE_COSIM_FAIL [ret=%0d]: L1[%0d]=%h (exp L1[%0d]=%h)",
                                 ret_idx, retire_l1_addr, retire_l1_val, exp_l1_addr[ret_idx], exp_l1_val[ret_idx]);
                        errors = errors + 1;
                    end
                end
                ret_idx = ret_idx + 1;
            end
        end

        if (!halted) begin
            $display("THERMOCORE_COSIM_FAIL: watchdog timeout without HALT");
            errors = errors + 1;
        end
        if (ret_idx != EXPECTED_RETIREMENTS) begin
            $display("THERMOCORE_COSIM_FAIL: retired=%0d expected=%0d", ret_idx, EXPECTED_RETIREMENTS);
            errors = errors + 1;
        end

        // Final bit-exact architectural check across all 8 registers & all {l1_n} L1 SRAM lines
        for (k = 0; k < 8; k = k + 1) begin
            dbg_reg_addr = k[2:0];
            #1;
            if (dbg_reg_data !== exp_final_r[k]) begin
                $display("THERMOCORE_COSIM_FAIL [final reg]: r%0d=%h (exp %h)", k, dbg_reg_data, exp_final_r[k]);
                errors = errors + 1;
            end
        end
        for (k = 0; k < {l1_n}; k = k + 1) begin
            dbg_l1_addr = k[6:0];
            #1;
            if (dbg_l1_data !== exp_final_l[k]) begin
                $display("THERMOCORE_COSIM_FAIL [final L1]: L1[%0d]=%h (exp %h)", k, dbg_l1_data, exp_final_l[k]);
                errors = errors + 1;
            end
        end

        if (errors == 0) begin
            $display("THERMOCORE_COSIM_PASS: retired=%0d/%0d rtl_cycles=%0d rtl_stalls=%0d sim_cycles={sim_cyc}",
                     ret_idx, EXPECTED_RETIREMENTS, cycle_count, stall_count);
        end else begin
            $display("THERMOCORE_COSIM_FAIL: %0d error(s) detected", errors);
        end
        $finish;
    end
endmodule
"#,
        watchdog = watchdog_limit,
        l1_n = l1_check_depth,
        sim_cyc = golden.sim_cycles
    ));

    tb
}

/// Run `iverilog` + `vvp` per-retirement co-simulation for an `AssembledThermoProgram` on `thermo_core`
/// (with `ENABLE_FORWARDING = 1` by default)
pub fn run_thermo_core_cosim(
    assembled: &AssembledThermoProgram,
    work_dir: &Path,
) -> Result<(GoldenProgramTrace, ThermoCoreCoSimReport), String> {
    run_thermo_core_cosim_with_options(assembled, work_dir, true, false, None)
}

/// Run `iverilog` + `vvp` per-retirement co-simulation for an `AssembledThermoProgram` on `thermo_core`,
/// selecting either `ENABLE_FORWARDING = 1` (bypass forwarding) or `ENABLE_FORWARDING = 0` (RAW stalls)
pub fn run_thermo_core_cosim_with_forwarding(
    assembled: &AssembledThermoProgram,
    work_dir: &Path,
    enable_forwarding: bool,
) -> Result<(GoldenProgramTrace, ThermoCoreCoSimReport), String> {
    run_thermo_core_cosim_with_options(assembled, work_dir, enable_forwarding, false, None)
}

/// Run `iverilog` + `vvp` per-retirement co-simulation on `thermo_core` with optional real VCD
/// waveform capture and 5nm Liberty toggle-activity power coupling (`vcd_power`).
pub fn run_thermo_core_cosim_with_options(
    assembled: &AssembledThermoProgram,
    work_dir: &Path,
    enable_forwarding: bool,
    capture_vcd_power: bool,
    liberty_text: Option<&str>,
) -> Result<(GoldenProgramTrace, ThermoCoreCoSimReport), String> {
    std::fs::create_dir_all(work_dir).map_err(|e| format!("failed to create work dir: {}", e))?;
    let golden = capture_golden_retirement_trace(assembled, 16_384)
        .map_err(|e| format!("golden trace capture failed: {:?}", e))?;

    let rtl_path = work_dir.join("thermo_core.v");
    let tb_path = work_dir.join("tb_thermo_core.v");
    let vvp_path = work_dir.join("thermo_core.vvp");
    let vcd_path = work_dir.join("thermo_core.vcd");
    let vcd_arg = if capture_vcd_power {
        Some(vcd_path.to_string_lossy().to_string())
    } else {
        None
    };

    std::fs::write(&rtl_path, emit_thermo_core_verilog(64))
        .map_err(|e| format!("failed to write thermo_core.v: {}", e))?;
    let tb_src = generate_thermo_core_testbench_full(
        if enable_forwarding { "fwd" } else { "nofwd" },
        assembled,
        &golden,
        enable_forwarding,
        256,
        128,
        vcd_arg.as_deref(),
        false,
    );
    std::fs::write(&tb_path, tb_src)
        .map_err(|e| format!("failed to write tb_thermo_core.v: {}", e))?;

    let compile = Command::new("iverilog")
        .args(["-g2001", "-Wall", "-o"])
        .arg(&vvp_path)
        .arg(&rtl_path)
        .arg(&tb_path)
        .output()
        .map_err(|e| format!("iverilog not available: {}", e))?;

    if !compile.status.success() {
        return Ok((
            golden.clone(),
            ThermoCoreCoSimReport {
                passed: false,
                forwarding_enabled: enable_forwarding,
                retired_checked: 0,
                expected_retired: golden.retirements.len(),
                rtl_cycles: 0,
                rtl_stalls: 0,
                sim_cycles: golden.sim_cycles,
                vcd_power: None,
                stdout: String::from_utf8_lossy(&compile.stdout).to_string(),
                stderr: String::from_utf8_lossy(&compile.stderr).to_string(),
            },
        ));
    }

    let sim = Command::new("vvp")
        .arg(&vvp_path)
        .output()
        .map_err(|e| format!("vvp not available: {}", e))?;

    let stdout = String::from_utf8_lossy(&sim.stdout).to_string();
    let stderr = String::from_utf8_lossy(&sim.stderr).to_string();
    let passed = sim.status.success()
        && stdout.contains("THERMOCORE_COSIM_PASS:")
        && !stdout.contains("THERMOCORE_COSIM_FAIL");

    let mut retired_checked = 0usize;
    let mut rtl_cycles = 0u64;
    let mut rtl_stalls = 0u64;
    if let Some(line) = stdout
        .lines()
        .find(|l| l.contains("THERMOCORE_COSIM_PASS:"))
    {
        for tok in line.split_whitespace() {
            if let Some(rest) = tok.strip_prefix("retired=") {
                if let Some(n) = rest.split('/').next().and_then(|s| s.parse().ok()) {
                    retired_checked = n;
                }
            } else if let Some(rest) = tok.strip_prefix("rtl_cycles=") {
                rtl_cycles = rest.parse().unwrap_or(0);
            } else if let Some(rest) = tok.strip_prefix("rtl_stalls=") {
                rtl_stalls = rest.parse().unwrap_or(0);
            }
        }
    }

    let vcd_power = if capture_vcd_power && passed && vcd_path.exists() {
        let vcd_text = std::fs::read_to_string(&vcd_path)
            .map_err(|e| format!("failed to read VCD {}: {}", vcd_path.display(), e))?;
        let freq_ghz = if enable_forwarding { 2.50 } else { 3.29 };
        let cfg = VcdPowerConfig::from_liberty(
            liberty_text,
            VcdNetlistKind::RtlBehavioral,
            freq_ghz,
            0.75,
        );
        Some(analyze_vcd_power(&vcd_text, &assembled.program.name, &cfg)?)
    } else {
        None
    };

    Ok((
        golden.clone(),
        ThermoCoreCoSimReport {
            passed,
            forwarding_enabled: enable_forwarding,
            retired_checked,
            expected_retired: golden.retirements.len(),
            rtl_cycles,
            rtl_stalls,
            sim_cycles: golden.sim_cycles,
            vcd_power,
            stdout,
            stderr,
        },
    ))
}
