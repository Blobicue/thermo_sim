//! Synthesizable Dual-Core `ThermoCore` RTL SoC + Hardware MESI Snooping Coherence Controller
//! (`thermo_cluster_soc_rtl`)
//!
//! Pure IEEE 1364-2001 Verilog-2001 (Verilator `-Wall`, Icarus Verilog `-g2001 -Wall`, Yosys+ABC):
//! 1. `mesi_line_fsm` + `mesi_coherence_ctrl`: Hardware 2-core MESI snooping coherence controller
//!    with fair round-robin bus arbitration, write-invalidate (`BusRdX`), Modified->Shared dirty
//!    writeback intervention (`BusRd` snooping), and sticky hardware SWMR assertion monitor.
//! 2. `thermo_core_tile` + `thermo_cluster_soc`: Dual-core 4-stage pipelined `ThermoCore` cluster
//!    with private per-core L1 (`0..COHERENT_BASE_ADDR-1`), hardware-coherent shared L1/L2 window
//!    (`COHERENT_BASE_ADDR..L1_DEPTH-1`), Shared L2 backing SRAM, and live MESI snooping bus.
//! 3. `thermo_mesi_coherence_sat`: Exhaustive Yosys SAT formal miter proving inductive SWMR safety,
//!    bus grant mutual exclusion, write-invalidate completeness, and M->S writeback intervention
//!    across ALL reachable states and bus inputs.
//! 4. Self-checking dual-core RTL co-simulation testbench generator + `iverilog`/`vvp` runner
//!    with optional VCD toggle-activity power coupling into the 2x4 CCD thermal mesh.

use crate::engine::thermo_asm::{AssembledThermoProgram, bits512_to_u64};
use crate::formal::thermo_core_rtl::{
    capture_golden_retirement_trace, encode_thermo_core_instruction,
};
use crate::types::errors::ThermoSimError;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use thermo_sim::vcd_power::{VcdNetlistKind, VcdPowerConfig, VcdPowerReport, analyze_vcd_power};

/// Default boundary separating private per-core L1 lines (`0..95`) from hardware-coherent
/// shared memory (`96..127`, 32 lines = 2 KB shared coherent window).
pub const DEFAULT_COHERENT_BASE_ADDR: usize = 96;

/// Result of running `iverilog + vvp` dual-core RTL co-simulation on `thermo_cluster_soc.v`.
#[derive(Debug, Clone)]
pub struct DualCoreSocCoSimReport {
    pub passed: bool,
    pub core0_cycles: u64,
    pub core1_cycles: u64,
    pub core0_retired: u64,
    pub core1_retired: u64,
    pub core0_mem_stalls: u64,
    pub core1_mem_stalls: u64,
    pub mesi_bus_txns: u64,
    pub mesi_invalidations: u64,
    pub mesi_interventions: u64,
    pub swmr_violation: bool,
    pub vcd_power: Option<VcdPowerReport>,
    pub stdout: String,
    pub stderr: String,
}

/// Emit pure IEEE 1364-2001 Verilog for `mesi_line_fsm` + `mesi_coherence_ctrl`.
///
/// Encoding matches `FormalLean.MesiState`:
/// - `2'b00` = `I` (Invalid)
/// - `2'b01` = `S` (Shared)
/// - `2'b10` = `E` (Exclusive)
/// - `2'b11` = `M` (Modified)
pub fn emit_mesi_coherence_ctrl_verilog() -> String {
    r#"// Synthesizable Hardware MESI Snooping Coherence Controller (v0.7.0)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
// Formal Specification: formal_lean/FormalLean.lean (mesi_swmr_preserved, mesi_data_coherence_preserved)
`timescale 1ns/1ps

// Single-line combinational MESI arbiter & next-state transition unit (SAT-verified exhaustively)
module mesi_line_fsm (
    input  wire [1:0] s0_in,
    input  wire [1:0] s1_in,
    input  wire       c0_req,
    input  wire       c0_wr,
    input  wire       c1_req,
    input  wire       c1_wr,
    input  wire       prio_core1,
    output reg        grant_c0,
    output reg        grant_c1,
    output reg  [1:0] s0_next,
    output reg  [1:0] s1_next,
    output reg        bus_wb_c0,
    output reg        bus_wb_c1,
    output reg        bus_inv_c0,
    output reg        bus_inv_c1,
    output reg        bus_fwd_c0_to_c1,
    output reg        bus_fwd_c1_to_c0,
    output wire       swmr_ok_next
);
    localparam [1:0] ST_I = 2'b00;
    localparam [1:0] ST_S = 2'b01;
    localparam [1:0] ST_E = 2'b10;
    localparam [1:0] ST_M = 2'b11;

    always @(*) begin
        // Default: idle, preserve states, no bus side effects
        grant_c0         = 1'b0;
        grant_c1         = 1'b0;
        s0_next          = s0_in;
        s1_next          = s1_in;
        bus_wb_c0        = 1'b0;
        bus_wb_c1        = 1'b0;
        bus_inv_c0       = 1'b0;
        bus_inv_c1       = 1'b0;
        bus_fwd_c0_to_c1 = 1'b0;
        bus_fwd_c1_to_c0 = 1'b0;

        // Fair 2-way bus arbitration (mutually exclusive grants)
        if (c0_req && (!c1_req || !prio_core1)) begin
            grant_c0 = 1'b1;
            if (c0_wr) begin
                // Core 0 BusRdX (Write-Invalidate): Core 0 -> M, Core 1 -> I
                s0_next = ST_M;
                s1_next = ST_I;
                if (s1_in != ST_I) begin
                    bus_inv_c1 = 1'b1;
                end
            end else if (s0_in == ST_I) begin
                // Core 0 BusRd (Read Miss)
                if (s1_in == ST_M) begin
                    // Hardware Modified -> Shared writeback intervention (C1 -> L2 + C0)
                    s0_next          = ST_S;
                    s1_next          = ST_S;
                    bus_wb_c1        = 1'b1;
                    bus_fwd_c1_to_c0 = 1'b1;
                end else if ((s1_in == ST_E) || (s1_in == ST_S)) begin
                    // Shared clean snooping fill from L2
                    s0_next = ST_S;
                    s1_next = ST_S;
                end else begin
                    // Clean Exclusive fill from L2
                    s0_next = ST_E;
                    s1_next = ST_I;
                end
            end
        end else if (c1_req) begin
            grant_c1 = 1'b1;
            if (c1_wr) begin
                // Core 1 BusRdX (Write-Invalidate): Core 1 -> M, Core 0 -> I
                s1_next = ST_M;
                s0_next = ST_I;
                if (s0_in != ST_I) begin
                    bus_inv_c0 = 1'b1;
                end
            end else if (s1_in == ST_I) begin
                // Core 1 BusRd (Read Miss)
                if (s0_in == ST_M) begin
                    // Hardware Modified -> Shared writeback intervention (C0 -> L2 + C1)
                    s0_next          = ST_S;
                    s1_next          = ST_S;
                    bus_wb_c0        = 1'b1;
                    bus_fwd_c0_to_c1 = 1'b1;
                end else if ((s0_in == ST_E) || (s0_in == ST_S)) begin
                    // Shared clean snooping fill from L2
                    s0_next = ST_S;
                    s1_next = ST_S;
                end else begin
                    // Clean Exclusive fill from L2
                    s0_next = ST_I;
                    s1_next = ST_E;
                end
            end
        end
    end

    // Single-Writer / Multiple-Reader (SWMR) hardware safety predicate
    assign swmr_ok_next =
        !((s0_next == ST_M) && (s1_next != ST_I)) &&
        !((s0_next == ST_E) && (s1_next != ST_I)) &&
        !((s1_next == ST_M) && (s0_next != ST_I)) &&
        !((s1_next == ST_E) && (s0_next != ST_I));
endmodule

// Multi-line MESI Directory & Snooping Bus Controller
module mesi_coherence_ctrl #(
    parameter integer LINE_COUNT = 32,
    parameter integer ADDR_WIDTH = 5
) (
    input  wire                  clk,
    input  wire                  rst_n,

    // Core 0 coherent bus port
    input  wire                  c0_req,
    input  wire                  c0_wr,
    input  wire [ADDR_WIDTH-1:0] c0_addr,
    output wire [1:0]            c0_state_out,
    output wire                  c0_grant,

    // Core 1 coherent bus port
    input  wire                  c1_req,
    input  wire                  c1_wr,
    input  wire [ADDR_WIDTH-1:0] c1_addr,
    output wire [1:0]            c1_state_out,
    output wire                  c1_grant,

    // Snooping data-path control outputs (for Shared L2 & cross-core refill mux)
    output wire                  bus_active,
    output wire [ADDR_WIDTH-1:0] bus_addr,
    output wire                  bus_wb_c0,
    output wire                  bus_wb_c1,
    output wire                  bus_fwd_c0_to_c1,
    output wire                  bus_fwd_c1_to_c0,
    output wire                  c0_refill_en,
    output wire                  c1_refill_en,

    // Debug state readback port
    input  wire [ADDR_WIDTH-1:0] dbg_line_addr,
    output wire [1:0]            dbg_c0_state,
    output wire [1:0]            dbg_c1_state,

    // Hardware coherence telemetry & sticky SWMR safety alarm
    output reg  [31:0]           mesi_bus_txns,
    output reg  [31:0]           mesi_invalidations,
    output reg  [31:0]           mesi_interventions,
    output reg                   swmr_violation_sticky
);
    localparam [1:0] ST_I = 2'b00;

    reg [1:0] state_c0 [0:LINE_COUNT-1];
    reg [1:0] state_c1 [0:LINE_COUNT-1];
    reg       prio_core1;

    assign c0_state_out = state_c0[c0_addr];
    assign c1_state_out = state_c1[c1_addr];
    assign dbg_c0_state = state_c0[dbg_line_addr];
    assign dbg_c1_state = state_c1[dbg_line_addr];

    // Select active target line address from winning core (round-robin on simultaneous request)
    wire c0_wins_arb = c0_req && (!c1_req || !prio_core1);
    wire [ADDR_WIDTH-1:0] active_addr = c0_wins_arb ? c0_addr : c1_addr;

    wire [1:0] cur_s0 = state_c0[active_addr];
    wire [1:0] cur_s1 = state_c1[active_addr];
    wire [1:0] nxt_s0;
    wire [1:0] nxt_s1;
    wire       inv_c0;
    wire       inv_c1;
    wire       swmr_ok_next;

    // Mask non-selected core's request into the single-line FSM when addresses differ
    wire fsm_c0_req = c0_wins_arb ? c0_req : 1'b0;
    wire fsm_c1_req = c0_wins_arb ? 1'b0   : c1_req;

    mesi_line_fsm u_fsm (
        .s0_in            (cur_s0),
        .s1_in            (cur_s1),
        .c0_req           (fsm_c0_req),
        .c0_wr            (c0_wr),
        .c1_req           (fsm_c1_req),
        .c1_wr            (c1_wr),
        .prio_core1       (prio_core1),
        .grant_c0         (c0_grant),
        .grant_c1         (c1_grant),
        .s0_next          (nxt_s0),
        .s1_next          (nxt_s1),
        .bus_wb_c0        (bus_wb_c0),
        .bus_wb_c1        (bus_wb_c1),
        .bus_inv_c0       (inv_c0),
        .bus_inv_c1       (inv_c1),
        .bus_fwd_c0_to_c1 (bus_fwd_c0_to_c1),
        .bus_fwd_c1_to_c0 (bus_fwd_c1_to_c0),
        .swmr_ok_next     (swmr_ok_next)
    );

    assign bus_active   = c0_grant || c1_grant;
    assign bus_addr     = active_addr;
    assign c0_refill_en = c0_grant && !c0_wr && (cur_s0 == ST_I);
    assign c1_refill_en = c1_grant && !c1_wr && (cur_s1 == ST_I);

    integer idx;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            prio_core1            <= 1'b0;
            mesi_bus_txns         <= 32'd0;
            mesi_invalidations    <= 32'd0;
            mesi_interventions    <= 32'd0;
            swmr_violation_sticky <= 1'b0;
            for (idx = 0; idx < LINE_COUNT; idx = idx + 1) begin
                state_c0[idx] <= ST_I;
                state_c1[idx] <= ST_I;
            end
        end else begin
            if (bus_active) begin
                state_c0[active_addr] <= nxt_s0;
                state_c1[active_addr] <= nxt_s1;
                mesi_bus_txns         <= mesi_bus_txns + 32'd1;

                if (inv_c0 || inv_c1) begin
                    mesi_invalidations <= mesi_invalidations + 32'd1;
                end
                if (bus_wb_c0 || bus_wb_c1) begin
                    mesi_interventions <= mesi_interventions + 32'd1;
                end
                if (!swmr_ok_next) begin
                    swmr_violation_sticky <= 1'b1;
                end

                // Flip fair round-robin priority whenever both cores contend simultaneously
                if (c0_req && c1_req) begin
                    prio_core1 <= ~prio_core1;
                end
            end
        end
    end
endmodule
"#
    .to_string()
}

/// Emit pure IEEE 1364-2001 Verilog for `thermo_core_tile` + `thermo_cluster_soc`.
///
/// Instantiates two 4-stage pipelined `thermo_core_tile` processors sharing:
/// - `mesi_coherence_ctrl` (hardware snooping MESI directory + round-robin bus arbiter)
/// - Shared L2 backing SRAM (`COHERENT_LINES x DATA_WIDTH`)
/// - Cross-core dirty writeback intervention & write-invalidate data path
pub fn emit_thermo_cluster_soc_verilog() -> String {
    r#"// Synthesizable Dual-Core Coherent SoC: thermo_cluster_soc (v0.7.0)
// Architecture: 2x 4-stage pipelined thermo_core_tile + Hardware MESI Snooping Controller + Shared L2 SRAM
// Memory Map:
//   - L1[0 .. COHERENT_BASE_ADDR-1]          : Private per-core L1 SRAM (0-stall local access)
//   - L1[COHERENT_BASE_ADDR .. L1_DEPTH-1]   : Hardware MESI-coherent shared window backed by Shared L2 SRAM
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module thermo_core_tile #(
    parameter integer DATA_WIDTH         = 64,
    parameter integer ENABLE_FORWARDING  = 1,
    parameter integer IMEM_DEPTH         = 256,
    parameter integer L1_DEPTH           = 128,
    parameter [6:0]   COHERENT_BASE_ADDR = 7'd96,
    parameter integer COH_ADDR_W         = 5
) (
    input  wire                  clk,
    input  wire                  rst_n,
    input  wire                  run_en,

    // Instruction memory programming port
    input  wire                  imem_we,
    input  wire [7:0]            imem_waddr,
    input  wire [31:0]           imem_wdata,

    // Private L1 seed/programming port
    input  wire                  l1_init_we,
    input  wire [6:0]            l1_init_addr,
    input  wire [DATA_WIDTH-1:0] l1_init_wdata,

    // Register seed/programming port
    input  wire                  reg_init_we,
    input  wire [2:0]            reg_init_addr,
    input  wire [DATA_WIDTH-1:0] reg_init_wdata,

    // Hardware MESI snooping bus interface
    output wire                  coh_req,
    output wire                  coh_wr,
    output wire [COH_ADDR_W-1:0] coh_addr,
    input  wire [1:0]            coh_state_in,
    input  wire                  coh_grant,

    // Snooping read port (for peer M->S dirty writeback intervention) & L1 refill write port
    input  wire [COH_ADDR_W-1:0] snoop_raddr,
    output wire [DATA_WIDTH-1:0] snoop_rdata,
    input  wire                  refill_we,
    input  wire [COH_ADDR_W-1:0] refill_addr,
    input  wire [DATA_WIDTH-1:0] refill_wdata,

    // Debug/verification readback ports
    input  wire [2:0]            dbg_reg_addr,
    output wire [DATA_WIDTH-1:0] dbg_reg_data,
    input  wire [6:0]            dbg_l1_addr,
    output wire [DATA_WIDTH-1:0] dbg_l1_data,

    // Execution & coherence stall telemetry
    output reg                   halted,
    output reg  [31:0]           cycle_count,
    output reg  [31:0]           stall_count,
    output reg  [31:0]           mem_stall_count,
    output reg  [31:0]           retired_count
);
    localparam integer IMEM_ADDR_W = (IMEM_DEPTH <= 32) ? 5 : ((IMEM_DEPTH <= 64) ? 6 : 8);
    localparam integer L1_ADDR_W   = (L1_DEPTH <= 16) ? 4 : 7;
    localparam [1:0]   MESI_I      = 2'b00;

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

    reg [31:0]           imem   [0:IMEM_DEPTH-1];
    reg [DATA_WIDTH-1:0] l1_mem [0:L1_DEPTH-1];
    reg [DATA_WIDTH-1:0] regs   [0:7];

    assign dbg_reg_data = regs[dbg_reg_addr];
    assign dbg_l1_data  = l1_mem[dbg_l1_addr[L1_ADDR_W-1:0]];

    // Snooping L1 line index mapping: COHERENT_BASE_ADDR + snoop_raddr / refill_addr
    wire [6:0] snoop_full_idx  = COHERENT_BASE_ADDR + {{(7-COH_ADDR_W){1'b0}}, snoop_raddr};
    wire [6:0] refill_full_idx = COHERENT_BASE_ADDR + {{(7-COH_ADDR_W){1'b0}}, refill_addr};
    assign snoop_rdata = l1_mem[snoop_full_idx[L1_ADDR_W-1:0]];

    // Fetch PC
    reg [7:0] pc;

    // IF/ID pipeline registers
    reg        if_id_valid;
    reg [31:0] if_id_instr;

    // ID decode wires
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
    reg                  ex_wb_we;
    reg [2:0]            ex_wb_rd;
    reg [DATA_WIDTH-1:0] ex_wb_res;
    reg                  ex_wb_halt;

    // Bypass forwarding (WB->ID and WB->EX)
    wire wb_fwd_active = (ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we;
    wire [DATA_WIDTH-1:0] id_fwd_v1 = (wb_fwd_active && (ex_wb_rd == id_rs1)) ? ex_wb_res : regs[id_rs1];
    wire [DATA_WIDTH-1:0] id_fwd_v2 = (wb_fwd_active && (ex_wb_rd == id_rs2)) ? ex_wb_res : regs[id_rs2];
    wire [DATA_WIDTH-1:0] id_fwd_v3 = (wb_fwd_active && (ex_wb_rd == id_rs3)) ? ex_wb_res : regs[id_rs3];

    wire [DATA_WIDTH-1:0] ex_fwd_v1 = (wb_fwd_active && (ex_wb_rd == id_ex_rs1)) ? ex_wb_res : id_ex_v1;
    wire [DATA_WIDTH-1:0] ex_fwd_v2 = (wb_fwd_active && (ex_wb_rd == id_ex_rs2)) ? ex_wb_res : id_ex_v2;
    wire [DATA_WIDTH-1:0] ex_fwd_v3 = (wb_fwd_active && (ex_wb_rd == id_ex_rs3)) ? ex_wb_res : id_ex_v3;

    // RAW hazard stall (0 when ENABLE_FORWARDING=1)
    wire raw_ex_hit = id_ex_valid && id_ex_we && (
        (id_uses_rs1 && (id_rs1 == id_ex_rd)) ||
        (id_uses_rs2 && (id_rs2 == id_ex_rd)) ||
        (id_uses_rs3 && (id_rs3 == id_ex_rd))
    );
    wire raw_wb_hit = ex_wb_valid && ex_wb_we && (
        (id_uses_rs1 && (id_rs1 == ex_wb_rd)) ||
        (id_uses_rs2 && (id_rs2 == ex_wb_rd)) ||
        (id_uses_rs3 && (id_rs3 == ex_wb_rd))
    );
    wire stall_id = if_id_valid && (ENABLE_FORWARDING == 0) && (raw_ex_hit || raw_wb_hit);

    // Effective L1 address & hardware MESI coherence request logic
    wire [6:0] ex_mem_idx = id_ex_ind
        ? ((id_ex_op == OP_STORE_L1) ? ex_fwd_v2[6:0] : ex_fwd_v1[6:0])
        : id_ex_imm[6:0];
    wire ex_is_load     = id_ex_valid && (id_ex_op == OP_LOAD_L1);
    wire ex_is_store    = id_ex_valid && (id_ex_op == OP_STORE_L1);
    wire ex_is_coherent = (ex_mem_idx >= COHERENT_BASE_ADDR);

    // COHERENT_BASE_ADDR is aligned to (1 << COH_ADDR_W), so low COH_ADDR_W bits are exact line offset
    assign coh_addr = ex_mem_idx[COH_ADDR_W-1:0];

    // Coherent Read Miss: request BusRd when in MESI_I; stall until filled on next cycle
    // Coherent Write: always serialize via BusRdX so bus order is strictly sequentially consistent
    wire coh_read_miss = run_en && !halted && ex_is_load && ex_is_coherent && (coh_state_in == MESI_I);
    wire coh_write_req = run_en && !halted && ex_is_store && ex_is_coherent;

    assign coh_req = coh_read_miss || coh_write_req;
    assign coh_wr  = coh_write_req;

    // Stall EX pipeline when waiting on a coherent read fill OR waiting for write bus grant
    wire coh_stall = coh_read_miss || (coh_write_req && !coh_grant);

    // 32-bit Lane SIMD Kogge-Stone Parallel-Prefix Add/Sub & Barrel Rotators (matches thermo_core.v)
    wire [5:0]            ex_shift_amt = id_ex_imm[5:0];
    wire [4:0]            ex_rot_amt   = id_ex_imm[4:0];
    wire [4:0]            ex_rot_inv   = 5'd0 - ex_rot_amt;
    wire                  ex_sub_mode  = (id_ex_op == OP_VEC_SUB32);
    wire [DATA_WIDTH-1:0] ex_addsub32_res;
    wire [DATA_WIDTH-1:0] ex_rotl32_res;
    wire [DATA_WIDTH-1:0] ex_rotr32_res;

    genvar lane;
    generate
        for (lane = 0; lane < (DATA_WIDTH / 32); lane = lane + 1) begin : gen_lane32
            wire [31:0] lane_a     = ex_fwd_v1[lane*32 + 31 : lane*32];
            wire [31:0] lane_b     = ex_fwd_v2[lane*32 + 31 : lane*32];
            wire [31:0] lane_b_eff = ex_sub_mode ? ~lane_b : lane_b;

            wire [31:0] ks_p0 = lane_a ^ lane_b_eff;
            wire [30:0] ks_g0 = lane_a[30:0] & lane_b_eff[30:0];
            wire [30:0] ks_g1 = ks_g0 | (ks_p0[30:0] & {ks_g0[29:0], 1'b0});
            wire [30:0] ks_p1 = ks_p0[30:0] & {ks_p0[29:0], 1'b1};
            wire [30:0] ks_g2 = ks_g1 | (ks_p1 & {ks_g1[28:0], 2'b0});
            wire [30:0] ks_p2 = ks_p1 & {ks_p1[28:0], 2'b11};
            wire [30:0] ks_g3 = ks_g2 | (ks_p2 & {ks_g2[26:0], 4'b0});
            wire [30:0] ks_p3 = ks_p2 & {ks_p2[26:0], 4'hF};
            wire [30:0] ks_g4 = ks_g3 | (ks_p3 & {ks_g3[22:0], 8'b0});
            wire [30:0] ks_p4 = ks_p3 & {ks_p3[22:0], 8'hFF};
            wire [30:0] ks_g5 = ks_g4 | (ks_p4 & {ks_g4[14:0], 16'b0});
            wire [30:0] ks_p5 = ks_p4 & {ks_p4[14:0], 16'hFFFF};
            wire [30:0] ks_carry_hi = ks_g5 | (ks_p5 & {31{ex_sub_mode}});
            assign ex_addsub32_res[lane*32 + 31 : lane*32] = ks_p0 ^ {ks_carry_hi, ex_sub_mode};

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
            OP_MOVI:       ex_alu_res = {{(DATA_WIDTH-16){1'b0}}, id_ex_imm};
            OP_LOAD_L1:    ex_alu_res = l1_mem[ex_mem_idx[L1_ADDR_W-1:0]];
            default:       ex_alu_res = {DATA_WIDTH{1'b0}};
        endcase
    end

    wire branch_taken_ex = id_ex_valid && !coh_stall && (id_ex_op == OP_JNZ) && (|ex_fwd_v1);
    wire halt_in_ex      = id_ex_valid && !coh_stall && (id_ex_op == OP_HALT);
    wire flush_front     = branch_taken_ex || halt_in_ex || ex_wb_halt;

    integer idx;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            pc              <= 8'd0;
            if_id_valid     <= 1'b0;
            if_id_instr     <= 32'd0;
            id_ex_valid     <= 1'b0;
            id_ex_op        <= OP_NOP;
            id_ex_we        <= 1'b0;
            id_ex_ind       <= 1'b0;
            id_ex_rd        <= 3'd0;
            id_ex_rs1       <= 3'd0;
            id_ex_rs2       <= 3'd0;
            id_ex_rs3       <= 3'd0;
            id_ex_imm       <= 16'd0;
            id_ex_v1        <= {DATA_WIDTH{1'b0}};
            id_ex_v2        <= {DATA_WIDTH{1'b0}};
            id_ex_v3        <= {DATA_WIDTH{1'b0}};
            ex_wb_valid     <= 1'b0;
            ex_wb_we        <= 1'b0;
            ex_wb_rd        <= 3'd0;
            ex_wb_res       <= {DATA_WIDTH{1'b0}};
            ex_wb_halt      <= 1'b0;
            halted          <= 1'b0;
            cycle_count     <= 32'd0;
            stall_count     <= 32'd0;
            mem_stall_count <= 32'd0;
            retired_count   <= 32'd0;
            for (idx = 0; idx < IMEM_DEPTH; idx = idx + 1) begin
                imem[idx] <= 32'd0;
            end
            for (idx = 0; idx < L1_DEPTH; idx = idx + 1) begin
                l1_mem[idx] <= {DATA_WIDTH{1'b0}};
            end
            for (idx = 0; idx < 8; idx = idx + 1) begin
                regs[idx] <= {DATA_WIDTH{1'b0}};
            end
        end else begin
            // Hardware MESI snooping L1 refill write (active when coherence controller fills a miss)
            if (refill_we) begin
                l1_mem[refill_full_idx[L1_ADDR_W-1:0]] <= refill_wdata;
            end

            if (!run_en) begin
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
                if (coh_stall) begin
                    mem_stall_count <= mem_stall_count + 32'd1;
                end else if (stall_id && !flush_front) begin
                    stall_count <= stall_count + 32'd1;
                end

                // --- Stage 4: WB (Always drains cleanly even during EX coh_stall) ---
                if (ex_wb_valid) begin
                    if (ex_wb_halt) begin
                        halted <= 1'b1;
                    end else begin
                        if (ex_wb_we) begin
                            regs[ex_wb_rd] <= ex_wb_res;
                        end
                        retired_count <= retired_count + 32'd1;
                    end
                end

                // --- Stage 3: EX -> WB ---
                if (coh_stall) begin
                    // Freeze EX in place; bubble WB and capture any WB->EX forwarded operands before WB clears
                    ex_wb_valid <= 1'b0;
                    ex_wb_we    <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                    id_ex_v1    <= ex_fwd_v1;
                    id_ex_v2    <= ex_fwd_v2;
                    id_ex_v3    <= ex_fwd_v3;
                end else if (ex_wb_halt) begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end else if (id_ex_valid) begin
                    ex_wb_valid <= 1'b1;
                    ex_wb_we    <= id_ex_we;
                    ex_wb_rd    <= id_ex_rd;
                    ex_wb_res   <= ex_alu_res;
                    ex_wb_halt  <= (id_ex_op == OP_HALT);
                    if (id_ex_op == OP_STORE_L1) begin
                        l1_mem[ex_mem_idx[L1_ADDR_W-1:0]] <= ex_fwd_v1;
                    end
                end else begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_we    <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end

                // --- Stage 2: ID -> EX ---
                if (!coh_stall) begin
                    if (flush_front || stall_id) begin
                        id_ex_valid <= 1'b0;
                        id_ex_we    <= 1'b0;
                    end else if (if_id_valid) begin
                        id_ex_valid <= 1'b1;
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
                end

                // --- Stage 1: IF -> ID ---
                if (!coh_stall) begin
                    if (branch_taken_ex) begin
                        pc          <= id_ex_imm[7:0];
                        if_id_valid <= 1'b0;
                    end else if (halt_in_ex || ex_wb_halt) begin
                        if_id_valid <= 1'b0;
                    end else if (!stall_id) begin
                        if_id_valid <= 1'b1;
                        if_id_instr <= imem[pc[IMEM_ADDR_W-1:0]];
                        pc          <= pc + 8'd1;
                    end
                end
            end
        end
    end
endmodule

// Dual-Core Coherent SoC Top-Level Module
module thermo_cluster_soc #(
    parameter integer DATA_WIDTH         = 64,
    parameter integer ENABLE_FORWARDING  = 1,
    parameter integer IMEM_DEPTH         = 256,
    parameter integer L1_DEPTH           = 128,
    parameter [6:0]   COHERENT_BASE_ADDR = 7'd96,
    parameter integer COH_LINE_COUNT     = 32,
    parameter integer COH_ADDR_W         = 5
) (
    input  wire                  clk,
    input  wire                  rst_n,
    input  wire                  run_en,

    // Core 0 programming ports
    input  wire                  c0_imem_we,
    input  wire [7:0]            c0_imem_waddr,
    input  wire [31:0]           c0_imem_wdata,
    input  wire                  c0_l1_init_we,
    input  wire [6:0]            c0_l1_init_addr,
    input  wire [DATA_WIDTH-1:0] c0_l1_init_wdata,
    input  wire                  c0_reg_init_we,
    input  wire [2:0]            c0_reg_init_addr,
    input  wire [DATA_WIDTH-1:0] c0_reg_init_wdata,

    // Core 1 programming ports
    input  wire                  c1_imem_we,
    input  wire [7:0]            c1_imem_waddr,
    input  wire [31:0]           c1_imem_wdata,
    input  wire                  c1_l1_init_we,
    input  wire [6:0]            c1_l1_init_addr,
    input  wire [DATA_WIDTH-1:0] c1_l1_init_wdata,
    input  wire                  c1_reg_init_we,
    input  wire [2:0]            c1_reg_init_addr,
    input  wire [DATA_WIDTH-1:0] c1_reg_init_wdata,

    // Shared L2 coherent backing SRAM seed port
    input  wire                  l2_init_we,
    input  wire [COH_ADDR_W-1:0] l2_init_addr,
    input  wire [DATA_WIDTH-1:0] l2_init_wdata,

    // Debug readback ports
    input  wire [2:0]            dbg_reg_addr,
    output wire [DATA_WIDTH-1:0] dbg_c0_reg_data,
    output wire [DATA_WIDTH-1:0] dbg_c1_reg_data,
    input  wire [6:0]            dbg_l1_addr,
    output wire [DATA_WIDTH-1:0] dbg_c0_l1_data,
    output wire [DATA_WIDTH-1:0] dbg_c1_l1_data,
    input  wire [COH_ADDR_W-1:0] dbg_l2_addr,
    output wire [DATA_WIDTH-1:0] dbg_l2_data,
    output wire [1:0]            dbg_mesi_c0_state,
    output wire [1:0]            dbg_mesi_c1_state,

    // Cluster execution & hardware MESI telemetry
    output wire                  both_halted,
    output wire [31:0]           c0_cycle_count,
    output wire [31:0]           c1_cycle_count,
    output wire [31:0]           c0_retired_count,
    output wire [31:0]           c1_retired_count,
    output wire [31:0]           c0_stall_count,
    output wire [31:0]           c1_stall_count,
    output wire [31:0]           c0_mem_stall_count,
    output wire [31:0]           c1_mem_stall_count,
    output wire                  mesi_bus_active,
    output wire [31:0]           mesi_bus_txns,
    output wire [31:0]           mesi_invalidations,
    output wire [31:0]           mesi_interventions,
    output wire                  swmr_violation_sticky
);
    // Shared L2 backing SRAM for coherent shared addresses [COHERENT_BASE_ADDR .. L1_DEPTH-1]
    reg [DATA_WIDTH-1:0] l2_mem [0:COH_LINE_COUNT-1];
    assign dbg_l2_data = l2_mem[dbg_l2_addr];

    wire                  c0_req, c0_wr, c0_grant;
    wire                  c1_req, c1_wr, c1_grant;
    wire [COH_ADDR_W-1:0] c0_addr, c1_addr;
    wire [1:0]            c0_state_out, c1_state_out;

    wire [COH_ADDR_W-1:0] bus_addr;
    wire                  bus_wb_c0, bus_wb_c1;
    wire                  bus_fwd_c0_to_c1, bus_fwd_c1_to_c0;
    wire                  c0_refill_en, c1_refill_en;

    wire [DATA_WIDTH-1:0] c0_snoop_rdata;
    wire [DATA_WIDTH-1:0] c1_snoop_rdata;
    wire [DATA_WIDTH-1:0] l2_rdata = l2_mem[bus_addr];

    // Cross-core snooping refill data MUX (dirty peer intervention overrides Shared L2)
    wire [DATA_WIDTH-1:0] c0_refill_data = bus_fwd_c1_to_c0 ? c1_snoop_rdata : l2_rdata;
    wire [DATA_WIDTH-1:0] c1_refill_data = bus_fwd_c0_to_c1 ? c0_snoop_rdata : l2_rdata;

    wire c0_halted, c1_halted;
    assign both_halted = c0_halted && c1_halted;

    // Shared L2 writeback on hardware M->S snooping intervention + programming mode seed
    integer i;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            for (i = 0; i < COH_LINE_COUNT; i = i + 1) begin
                l2_mem[i] <= {DATA_WIDTH{1'b0}};
            end
        end else if (!run_en) begin
            if (l2_init_we) begin
                l2_mem[l2_init_addr] <= l2_init_wdata;
            end
        end else begin
            if (bus_wb_c0) begin
                l2_mem[bus_addr] <= c0_snoop_rdata;
            end else if (bus_wb_c1) begin
                l2_mem[bus_addr] <= c1_snoop_rdata;
            end
        end
    end

    mesi_coherence_ctrl #(
        .LINE_COUNT (COH_LINE_COUNT),
        .ADDR_WIDTH (COH_ADDR_W)
    ) u_mesi_ctrl (
        .clk                   (clk),
        .rst_n                 (rst_n),
        .c0_req                (c0_req),
        .c0_wr                 (c0_wr),
        .c0_addr               (c0_addr),
        .c0_state_out          (c0_state_out),
        .c0_grant              (c0_grant),
        .c1_req                (c1_req),
        .c1_wr                 (c1_wr),
        .c1_addr               (c1_addr),
        .c1_state_out          (c1_state_out),
        .c1_grant              (c1_grant),
        .bus_active            (mesi_bus_active),
        .bus_addr              (bus_addr),
        .bus_wb_c0             (bus_wb_c0),
        .bus_wb_c1             (bus_wb_c1),
        .bus_fwd_c0_to_c1      (bus_fwd_c0_to_c1),
        .bus_fwd_c1_to_c0      (bus_fwd_c1_to_c0),
        .c0_refill_en          (c0_refill_en),
        .c1_refill_en          (c1_refill_en),
        .dbg_line_addr         (dbg_l2_addr),
        .dbg_c0_state          (dbg_mesi_c0_state),
        .dbg_c1_state          (dbg_mesi_c1_state),
        .mesi_bus_txns         (mesi_bus_txns),
        .mesi_invalidations    (mesi_invalidations),
        .mesi_interventions    (mesi_interventions),
        .swmr_violation_sticky (swmr_violation_sticky)
    );

    thermo_core_tile #(
        .DATA_WIDTH         (DATA_WIDTH),
        .ENABLE_FORWARDING  (ENABLE_FORWARDING),
        .IMEM_DEPTH         (IMEM_DEPTH),
        .L1_DEPTH           (L1_DEPTH),
        .COHERENT_BASE_ADDR (COHERENT_BASE_ADDR),
        .COH_ADDR_W         (COH_ADDR_W)
    ) u_core0 (
        .clk             (clk),
        .rst_n           (rst_n),
        .run_en          (run_en),
        .imem_we         (c0_imem_we),
        .imem_waddr      (c0_imem_waddr),
        .imem_wdata      (c0_imem_wdata),
        .l1_init_we      (c0_l1_init_we),
        .l1_init_addr    (c0_l1_init_addr),
        .l1_init_wdata   (c0_l1_init_wdata),
        .reg_init_we     (c0_reg_init_we),
        .reg_init_addr   (c0_reg_init_addr),
        .reg_init_wdata  (c0_reg_init_wdata),
        .coh_req         (c0_req),
        .coh_wr          (c0_wr),
        .coh_addr        (c0_addr),
        .coh_state_in    (c0_state_out),
        .coh_grant       (c0_grant),
        .snoop_raddr     (bus_addr),
        .snoop_rdata     (c0_snoop_rdata),
        .refill_we       (c0_refill_en),
        .refill_addr     (bus_addr),
        .refill_wdata    (c0_refill_data),
        .dbg_reg_addr    (dbg_reg_addr),
        .dbg_reg_data    (dbg_c0_reg_data),
        .dbg_l1_addr     (dbg_l1_addr),
        .dbg_l1_data     (dbg_c0_l1_data),
        .halted          (c0_halted),
        .cycle_count     (c0_cycle_count),
        .stall_count     (c0_stall_count),
        .mem_stall_count (c0_mem_stall_count),
        .retired_count   (c0_retired_count)
    );

    thermo_core_tile #(
        .DATA_WIDTH         (DATA_WIDTH),
        .ENABLE_FORWARDING  (ENABLE_FORWARDING),
        .IMEM_DEPTH         (IMEM_DEPTH),
        .L1_DEPTH           (L1_DEPTH),
        .COHERENT_BASE_ADDR (COHERENT_BASE_ADDR),
        .COH_ADDR_W         (COH_ADDR_W)
    ) u_core1 (
        .clk             (clk),
        .rst_n           (rst_n),
        .run_en          (run_en),
        .imem_we         (c1_imem_we),
        .imem_waddr      (c1_imem_waddr),
        .imem_wdata      (c1_imem_wdata),
        .l1_init_we      (c1_l1_init_we),
        .l1_init_addr    (c1_l1_init_addr),
        .l1_init_wdata   (c1_l1_init_wdata),
        .reg_init_we     (c1_reg_init_we),
        .reg_init_addr   (c1_reg_init_addr),
        .reg_init_wdata  (c1_reg_init_wdata),
        .coh_req         (c1_req),
        .coh_wr          (c1_wr),
        .coh_addr        (c1_addr),
        .coh_state_in    (c1_state_out),
        .coh_grant       (c1_grant),
        .snoop_raddr     (bus_addr),
        .snoop_rdata     (c1_snoop_rdata),
        .refill_we       (c1_refill_en),
        .refill_addr     (bus_addr),
        .refill_wdata    (c1_refill_data),
        .dbg_reg_addr    (dbg_reg_addr),
        .dbg_reg_data    (dbg_c1_reg_data),
        .dbg_l1_addr     (dbg_l1_addr),
        .dbg_l1_data     (dbg_c1_l1_data),
        .halted          (c1_halted),
        .cycle_count     (c1_cycle_count),
        .stall_count     (c1_stall_count),
        .mem_stall_count (c1_mem_stall_count),
        .retired_count   (c1_retired_count)
    );
endmodule
"#
    .to_string()
}

/// Emit exhaustive Yosys SAT inductive safety miter for `mesi_line_fsm` (`mesi_coherence_ctrl.v`).
///
/// Proves across ALL input/state combinations (`sat -prove all_invariants_hold 1 -verify`):
/// 1. Inductive SWMR safety: `swmr_in -> swmr_next`
/// 2. Strict bus grant mutual exclusion: `!(grant_c0 && grant_c1)`
/// 3. Write-invalidate completeness: `grant_c0 && c0_wr -> (s0_next == M && s1_next == I)` and symmetric
/// 4. Exact M->S dirty writeback intervention:
///    `grant_c1 && !c1_wr && s1_in == I && s0_in == M -> (s0_next == S && s1_next == S && bus_wb_c0 && bus_fwd_c0_to_c1)`
///    and symmetric for Core 0 read miss against Core 1 Modified!
pub fn emit_mesi_coherence_sat_verilog() -> String {
    r#"// Exhaustive Yosys SAT Inductive Safety Miter for Hardware MESI Coherence FSM (v0.7.0)
// Proves SWMR, Bus Grant Mutual Exclusion, Write-Invalidate, and M->S Dirty Writeback Intervention
// across ALL reachable states and bus request combinations.
`timescale 1ns/1ps

module miter_mesi_coherence_swmr (
    input  wire [1:0] s0_in,
    input  wire [1:0] s1_in,
    input  wire       c0_req,
    input  wire       c0_wr,
    input  wire       c1_req,
    input  wire       c1_wr,
    input  wire       prio_core1,
    output wire       inv_swmr_preserved,
    output wire       inv_grant_mutex,
    output wire       inv_write_invalidate,
    output wire       inv_m_to_s_intervention,
    output wire       all_invariants_hold
);
    localparam [1:0] ST_I = 2'b00;
    localparam [1:0] ST_S = 2'b01;
    localparam [1:0] ST_E = 2'b10;
    localparam [1:0] ST_M = 2'b11;

    wire       grant_c0, grant_c1;
    wire [1:0] s0_next, s1_next;
    wire       bus_wb_c0, bus_wb_c1;
    wire       bus_inv_c0, bus_inv_c1;
    wire       bus_fwd_c0_to_c1, bus_fwd_c1_to_c0;
    wire       swmr_ok_next;

    mesi_line_fsm u_dut (
        .s0_in            (s0_in),
        .s1_in            (s1_in),
        .c0_req           (c0_req),
        .c0_wr            (c0_wr),
        .c1_req           (c1_req),
        .c1_wr            (c1_wr),
        .prio_core1       (prio_core1),
        .grant_c0         (grant_c0),
        .grant_c1         (grant_c1),
        .s0_next          (s0_next),
        .s1_next          (s1_next),
        .bus_wb_c0        (bus_wb_c0),
        .bus_wb_c1        (bus_wb_c1),
        .bus_inv_c0       (bus_inv_c0),
        .bus_inv_c1       (bus_inv_c1),
        .bus_fwd_c0_to_c1 (bus_fwd_c0_to_c1),
        .bus_fwd_c1_to_c0 (bus_fwd_c1_to_c0),
        .swmr_ok_next     (swmr_ok_next)
    );

    // Pre-condition: input state (s0_in, s1_in) satisfies SWMR
    wire swmr_in =
        !((s0_in == ST_M) && (s1_in != ST_I)) &&
        !((s0_in == ST_E) && (s1_in != ST_I)) &&
        !((s1_in == ST_M) && (s0_in != ST_I)) &&
        !((s1_in == ST_E) && (s0_in != ST_I));

    // Property 1: Inductive SWMR preservation
    assign inv_swmr_preserved = (!swmr_in) || swmr_ok_next;

    // Property 2: Bus grant strict mutual exclusion
    assign inv_grant_mutex = !(grant_c0 && grant_c1);

    // Property 3: Write-invalidate completeness & invalidation pulse accuracy
    wire c0_wr_ok = !(grant_c0 && c0_wr) ||
        ((s0_next == ST_M) && (s1_next == ST_I) && (bus_inv_c1 == (s1_in != ST_I)));
    wire c1_wr_ok = !(grant_c1 && c1_wr) ||
        ((s1_next == ST_M) && (s0_next == ST_I) && (bus_inv_c0 == (s0_in != ST_I)));
    assign inv_write_invalidate = c0_wr_ok && c1_wr_ok;

    // Property 4: Dirty M->S snooping writeback intervention completeness
    wire c1_intervene_ok = !(grant_c1 && !c1_wr && (s1_in == ST_I) && (s0_in == ST_M)) ||
        ((s0_next == ST_S) && (s1_next == ST_S) && bus_wb_c0 && bus_fwd_c0_to_c1);
    wire c0_intervene_ok = !(grant_c0 && !c0_wr && (s0_in == ST_I) && (s1_in == ST_M)) ||
        ((s0_next == ST_S) && (s1_next == ST_S) && bus_wb_c1 && bus_fwd_c1_to_c0);
    assign inv_m_to_s_intervention = c1_intervene_ok && c0_intervene_ok;

    assign all_invariants_hold =
        inv_swmr_preserved && inv_grant_mutex && inv_write_invalidate && inv_m_to_s_intervention;
endmodule
"#
    .to_string()
}

/// Emit a self-checking IEEE 1364-2001 testbench for `thermo_cluster_soc` running two `.thermo`
/// workloads concurrently across Core 0 & Core 1.
///
/// Supports BOTH:
/// - Independent concurrent crypto (e.g. SHA-256 on Core 0 + ChaCha20 on Core 1), checking exact
///   final registers & L1 cache lines against `ClockCycleEngine` golden traces!
/// - Shared-memory producer-consumer coherence workloads (via `expected_c0_l1` / `expected_c1_l1`
///   / `expected_l2` / `min_invalidations` / `min_interventions` assertions) + always asserting
///   `swmr_violation_sticky == 0`!
#[allow(clippy::too_many_arguments)]
pub fn emit_dual_core_soc_testbench(
    core0_prog: &AssembledThermoProgram,
    core1_prog: &AssembledThermoProgram,
    l2_seeds: &BTreeMap<usize, u64>,
    expected_c0_l1: &BTreeMap<usize, u64>,
    expected_c1_l1: &BTreeMap<usize, u64>,
    expected_l2: &BTreeMap<usize, u64>,
    min_invalidations: u64,
    min_interventions: u64,
    vcd_dump_path: Option<&str>,
) -> Result<String, String> {
    let mut c0_imem = Vec::with_capacity(core0_prog.program.instructions.len());
    for instr in &core0_prog.program.instructions {
        c0_imem.push(encode_thermo_core_instruction(instr)?);
    }
    let mut c1_imem = Vec::with_capacity(core1_prog.program.instructions.len());
    for instr in &core1_prog.program.instructions {
        c1_imem.push(encode_thermo_core_instruction(instr)?);
    }

    let mut tb = String::new();
    tb.push_str("`timescale 1ns/1ps\n");
    tb.push_str("module tb_thermo_cluster_soc;\n");
    tb.push_str("    reg        clk;\n");
    tb.push_str("    reg        rst_n;\n");
    tb.push_str("    reg        run_en;\n");
    tb.push_str("    reg        c0_imem_we, c0_l1_init_we, c0_reg_init_we;\n");
    tb.push_str("    reg [7:0]  c0_imem_waddr;\n");
    tb.push_str("    reg [31:0] c0_imem_wdata;\n");
    tb.push_str("    reg [6:0]  c0_l1_init_addr;\n");
    tb.push_str("    reg [63:0] c0_l1_init_wdata, c0_reg_init_wdata;\n");
    tb.push_str("    reg [2:0]  c0_reg_init_addr;\n");
    tb.push_str("    reg        c1_imem_we, c1_l1_init_we, c1_reg_init_we;\n");
    tb.push_str("    reg [7:0]  c1_imem_waddr;\n");
    tb.push_str("    reg [31:0] c1_imem_wdata;\n");
    tb.push_str("    reg [6:0]  c1_l1_init_addr;\n");
    tb.push_str("    reg [63:0] c1_l1_init_wdata, c1_reg_init_wdata;\n");
    tb.push_str("    reg [2:0]  c1_reg_init_addr;\n");
    tb.push_str("    reg        l2_init_we;\n");
    tb.push_str("    reg [4:0]  l2_init_addr;\n");
    tb.push_str("    reg [63:0] l2_init_wdata;\n");
    tb.push_str("    reg [2:0]  dbg_reg_addr;\n");
    tb.push_str("    reg [6:0]  dbg_l1_addr;\n");
    tb.push_str("    reg [4:0]  dbg_l2_addr;\n");
    tb.push_str("    wire [63:0] dbg_c0_reg_data, dbg_c1_reg_data;\n");
    tb.push_str("    wire [63:0] dbg_c0_l1_data, dbg_c1_l1_data, dbg_l2_data;\n");
    tb.push_str("    wire [1:0]  dbg_mesi_c0_state, dbg_mesi_c1_state;\n");
    tb.push_str("    wire        both_halted, swmr_violation_sticky;\n");
    tb.push_str("    wire [31:0] c0_cycle_count, c1_cycle_count;\n");
    tb.push_str("    wire [31:0] c0_retired_count, c1_retired_count;\n");
    tb.push_str("    wire [31:0] c0_stall_count, c1_stall_count;\n");
    tb.push_str("    wire [31:0] c0_mem_stall_count, c1_mem_stall_count;\n");
    tb.push_str("    wire        mesi_bus_active;\n");
    tb.push_str("    wire [31:0] mesi_bus_txns, mesi_invalidations, mesi_interventions;\n\n");

    tb.push_str("    thermo_cluster_soc u_soc (\n");
    tb.push_str("        .clk(clk), .rst_n(rst_n), .run_en(run_en),\n");
    tb.push_str("        .c0_imem_we(c0_imem_we), .c0_imem_waddr(c0_imem_waddr), .c0_imem_wdata(c0_imem_wdata),\n");
    tb.push_str("        .c0_l1_init_we(c0_l1_init_we), .c0_l1_init_addr(c0_l1_init_addr), .c0_l1_init_wdata(c0_l1_init_wdata),\n");
    tb.push_str("        .c0_reg_init_we(c0_reg_init_we), .c0_reg_init_addr(c0_reg_init_addr), .c0_reg_init_wdata(c0_reg_init_wdata),\n");
    tb.push_str("        .c1_imem_we(c1_imem_we), .c1_imem_waddr(c1_imem_waddr), .c1_imem_wdata(c1_imem_wdata),\n");
    tb.push_str("        .c1_l1_init_we(c1_l1_init_we), .c1_l1_init_addr(c1_l1_init_addr), .c1_l1_init_wdata(c1_l1_init_wdata),\n");
    tb.push_str("        .c1_reg_init_we(c1_reg_init_we), .c1_reg_init_addr(c1_reg_init_addr), .c1_reg_init_wdata(c1_reg_init_wdata),\n");
    tb.push_str("        .l2_init_we(l2_init_we), .l2_init_addr(l2_init_addr), .l2_init_wdata(l2_init_wdata),\n");
    tb.push_str("        .dbg_reg_addr(dbg_reg_addr), .dbg_c0_reg_data(dbg_c0_reg_data), .dbg_c1_reg_data(dbg_c1_reg_data),\n");
    tb.push_str("        .dbg_l1_addr(dbg_l1_addr), .dbg_c0_l1_data(dbg_c0_l1_data), .dbg_c1_l1_data(dbg_c1_l1_data),\n");
    tb.push_str("        .dbg_l2_addr(dbg_l2_addr), .dbg_l2_data(dbg_l2_data),\n");
    tb.push_str(
        "        .dbg_mesi_c0_state(dbg_mesi_c0_state), .dbg_mesi_c1_state(dbg_mesi_c1_state),\n",
    );
    tb.push_str("        .both_halted(both_halted),\n");
    tb.push_str("        .c0_cycle_count(c0_cycle_count), .c1_cycle_count(c1_cycle_count),\n");
    tb.push_str(
        "        .c0_retired_count(c0_retired_count), .c1_retired_count(c1_retired_count),\n",
    );
    tb.push_str("        .c0_stall_count(c0_stall_count), .c1_stall_count(c1_stall_count),\n");
    tb.push_str("        .c0_mem_stall_count(c0_mem_stall_count), .c1_mem_stall_count(c1_mem_stall_count),\n");
    tb.push_str("        .mesi_bus_active(mesi_bus_active),\n");
    tb.push_str(
        "        .mesi_bus_txns(mesi_bus_txns), .mesi_invalidations(mesi_invalidations),\n",
    );
    tb.push_str("        .mesi_interventions(mesi_interventions), .swmr_violation_sticky(swmr_violation_sticky)\n");
    tb.push_str("    );\n\n");

    tb.push_str("    always #1 clk = ~clk;\n");
    tb.push_str("    integer errors, timeout;\n\n");
    tb.push_str("    initial begin\n");
    if let Some(vcd) = vcd_dump_path {
        tb.push_str(&format!("        $dumpfile(\"{}\");\n", vcd));
        tb.push_str("        $dumpvars(0, u_soc);\n");
    }
    tb.push_str("        clk = 0; rst_n = 0; run_en = 0; errors = 0; timeout = 0;\n");
    tb.push_str("        c0_imem_we = 0; c0_l1_init_we = 0; c0_reg_init_we = 0;\n");
    tb.push_str("        c1_imem_we = 0; c1_l1_init_we = 0; c1_reg_init_we = 0;\n");
    tb.push_str("        l2_init_we = 0; dbg_reg_addr = 0; dbg_l1_addr = 0; dbg_l2_addr = 0;\n");
    tb.push_str("        c0_imem_waddr = 0; c0_imem_wdata = 0; c0_l1_init_addr = 0; c0_l1_init_wdata = 0; c0_reg_init_addr = 0; c0_reg_init_wdata = 0;\n");
    tb.push_str("        c1_imem_waddr = 0; c1_imem_wdata = 0; c1_l1_init_addr = 0; c1_l1_init_wdata = 0; c1_reg_init_addr = 0; c1_reg_init_wdata = 0;\n");
    tb.push_str("        l2_init_addr = 0; l2_init_wdata = 0;\n");
    tb.push_str("        #4 rst_n = 1;\n");

    // Program Core 0 IMEM, private L1, and registers
    for (pc, &word) in c0_imem.iter().enumerate() {
        tb.push_str(&format!(
            "        @(negedge clk); c0_imem_we = 1; c0_imem_waddr = 8'd{}; c0_imem_wdata = 32'h{:08X}; @(posedge clk); #1;\n",
            pc, word
        ));
    }
    tb.push_str("        @(negedge clk); c0_imem_we = 0;\n");

    for (&idx, &val) in &core0_prog.seeds.l1_lines {
        if idx < DEFAULT_COHERENT_BASE_ADDR {
            tb.push_str(&format!(
                "        @(negedge clk); c0_l1_init_we = 1; c0_l1_init_addr = 7'd{}; c0_l1_init_wdata = 64'h{:016X}; @(posedge clk); #1;\n",
                idx, val
            ));
        }
    }
    tb.push_str("        @(negedge clk); c0_l1_init_we = 0;\n");

    for (&reg, &val) in &core0_prog.seeds.registers {
        tb.push_str(&format!(
            "        @(negedge clk); c0_reg_init_we = 1; c0_reg_init_addr = 3'd{}; c0_reg_init_wdata = 64'h{:016X}; @(posedge clk); #1;\n",
            reg, val
        ));
    }
    tb.push_str("        @(negedge clk); c0_reg_init_we = 0;\n");

    // Program Core 1 IMEM, private L1, and registers
    for (pc, &word) in c1_imem.iter().enumerate() {
        tb.push_str(&format!(
            "        @(negedge clk); c1_imem_we = 1; c1_imem_waddr = 8'd{}; c1_imem_wdata = 32'h{:08X}; @(posedge clk); #1;\n",
            pc, word
        ));
    }
    tb.push_str("        @(negedge clk); c1_imem_we = 0;\n");

    for (&idx, &val) in &core1_prog.seeds.l1_lines {
        if idx < DEFAULT_COHERENT_BASE_ADDR {
            tb.push_str(&format!(
                "        @(negedge clk); c1_l1_init_we = 1; c1_l1_init_addr = 7'd{}; c1_l1_init_wdata = 64'h{:016X}; @(posedge clk); #1;\n",
                idx, val
            ));
        }
    }
    tb.push_str("        @(negedge clk); c1_l1_init_we = 0;\n");

    for (&reg, &val) in &core1_prog.seeds.registers {
        tb.push_str(&format!(
            "        @(negedge clk); c1_reg_init_we = 1; c1_reg_init_addr = 3'd{}; c1_reg_init_wdata = 64'h{:016X}; @(posedge clk); #1;\n",
            reg, val
        ));
    }
    tb.push_str("        @(negedge clk); c1_reg_init_we = 0;\n");

    // Seed Shared L2 backing SRAM (from explicit l2_seeds or any coherent-range L1 seed)
    let mut merged_l2 = l2_seeds.clone();
    for (&idx, &val) in &core0_prog.seeds.l1_lines {
        if idx >= DEFAULT_COHERENT_BASE_ADDR {
            merged_l2.insert(idx - DEFAULT_COHERENT_BASE_ADDR, val);
        }
    }
    for (&idx, &val) in &core1_prog.seeds.l1_lines {
        if idx >= DEFAULT_COHERENT_BASE_ADDR {
            merged_l2.insert(idx - DEFAULT_COHERENT_BASE_ADDR, val);
        }
    }
    for (&offset, &val) in &merged_l2 {
        tb.push_str(&format!(
            "        @(negedge clk); l2_init_we = 1; l2_init_addr = 5'd{}; l2_init_wdata = 64'h{:016X}; @(posedge clk); #1;\n",
            offset & 0x1F,
            val
        ));
    }
    tb.push_str("        @(negedge clk); l2_init_we = 0;\n\n");

    // Execute both cores concurrently until both_halted
    tb.push_str("        @(negedge clk); run_en = 1;\n");
    tb.push_str("        while (!both_halted && timeout < 60000) begin\n");
    tb.push_str("            @(posedge clk); #1;\n");
    tb.push_str("            if (swmr_violation_sticky) begin\n");
    tb.push_str("                $display(\"SOC_COSIM_FAIL: hardware SWMR violation asserted at c0_cyc=%0d\", c0_cycle_count);\n");
    tb.push_str("                errors = errors + 1;\n");
    tb.push_str("            end\n");
    tb.push_str("            timeout = timeout + 1;\n");
    tb.push_str("        end\n");
    tb.push_str("        if (!both_halted) begin\n");
    tb.push_str("            $display(\"SOC_COSIM_FAIL: timeout waiting for both_halted\");\n");
    tb.push_str("            errors = errors + 1;\n");
    tb.push_str("        end\n\n");

    // Check expected Core 0 L1 lines
    for (&idx, &exp) in expected_c0_l1 {
        tb.push_str(&format!(
            "        dbg_l1_addr = 7'd{}; #1;\n        if (dbg_c0_l1_data !== 64'h{:016X}) begin\n            $display(\"SOC_COSIM_FAIL: C0 L1[{}] got=0x%016X exp=0x{:016X}\", dbg_c0_l1_data);\n            errors = errors + 1;\n        end\n",
            idx, exp, idx, exp
        ));
    }
    // Check expected Core 1 L1 lines
    for (&idx, &exp) in expected_c1_l1 {
        tb.push_str(&format!(
            "        dbg_l1_addr = 7'd{}; #1;\n        if (dbg_c1_l1_data !== 64'h{:016X}) begin\n            $display(\"SOC_COSIM_FAIL: C1 L1[{}] got=0x%016X exp=0x{:016X}\", dbg_c1_l1_data);\n            errors = errors + 1;\n        end\n",
            idx, exp, idx, exp
        ));
    }
    // Check expected Shared L2 lines
    for (&offset, &exp) in expected_l2 {
        tb.push_str(&format!(
            "        dbg_l2_addr = 5'd{}; #1;\n        if (dbg_l2_data !== 64'h{:016X}) begin\n            $display(\"SOC_COSIM_FAIL: L2[{}] got=0x%016X exp=0x{:016X}\", dbg_l2_data);\n            errors = errors + 1;\n        end\n",
            offset & 0x1F,
            exp,
            offset & 0x1F,
            exp
        ));
    }

    if min_invalidations > 0 {
        tb.push_str(&format!(
            "        if (mesi_invalidations < 32'd{}) begin\n            $display(\"SOC_COSIM_FAIL: mesi_invalidations=%0d < expected min {}\", mesi_invalidations);\n            errors = errors + 1;\n        end\n",
            min_invalidations, min_invalidations
        ));
    }
    if min_interventions > 0 {
        tb.push_str(&format!(
            "        if (mesi_interventions < 32'd{}) begin\n            $display(\"SOC_COSIM_FAIL: mesi_interventions=%0d < expected min {}\", mesi_interventions);\n            errors = errors + 1;\n        end\n",
            min_interventions, min_interventions
        ));
    }

    tb.push_str("        if (errors == 0) begin\n");
    tb.push_str("            $display(\"SOC_COSIM_PASS: c0_cyc=%0d c1_cyc=%0d c0_ret=%0d c1_ret=%0d c0_mstall=%0d c1_mstall=%0d bus_txns=%0d inv=%0d interv=%0d swmr_viol=%0d\",\n");
    tb.push_str(
        "                c0_cycle_count, c1_cycle_count, c0_retired_count, c1_retired_count,\n",
    );
    tb.push_str("                c0_mem_stall_count, c1_mem_stall_count, mesi_bus_txns, mesi_invalidations,\n");
    tb.push_str("                mesi_interventions, swmr_violation_sticky);\n");
    tb.push_str("        end else begin\n");
    tb.push_str("            $display(\"SOC_COSIM_FAIL: %0d mismatch(es)\", errors);\n");
    tb.push_str("        end\n");
    tb.push_str("        $finish;\n");
    tb.push_str("    end\n");
    tb.push_str("endmodule\n");

    Ok(tb)
}

/// Run dual-core concurrent independent RTL co-simulation on `thermo_cluster_soc.v`
/// (verifying both cores against independent `ClockCycleEngine` golden traces + optional VCD power).
pub fn run_dual_core_independent_cosim(
    core0_prog: &AssembledThermoProgram,
    core1_prog: &AssembledThermoProgram,
    work_dir: &Path,
    capture_vcd_power: bool,
) -> Result<DualCoreSocCoSimReport, ThermoSimError> {
    let g0 = capture_golden_retirement_trace(core0_prog, 20_000)?;
    let g1 = capture_golden_retirement_trace(core1_prog, 20_000)?;

    let mut exp_c0 = BTreeMap::new();
    let mut exp_c1 = BTreeMap::new();
    for idx in 0..DEFAULT_COHERENT_BASE_ADDR {
        if g0.final_l1_low64[idx] != 0 {
            exp_c0.insert(idx, g0.final_l1_low64[idx]);
        }
        if g1.final_l1_low64[idx] != 0 {
            exp_c1.insert(idx, g1.final_l1_low64[idx]);
        }
    }

    run_dual_core_soc_cosim_custom(
        core0_prog,
        core1_prog,
        &BTreeMap::new(),
        &exp_c0,
        &exp_c1,
        &BTreeMap::new(),
        0,
        0,
        work_dir,
        capture_vcd_power,
    )
}

/// Run custom dual-core RTL co-simulation (e.g. shared-memory MESI producer-consumer with explicit
/// expected L1/L2 outputs and minimum hardware invalidation/intervention assertions).
#[allow(clippy::too_many_arguments)]
pub fn run_dual_core_soc_cosim_custom(
    core0_prog: &AssembledThermoProgram,
    core1_prog: &AssembledThermoProgram,
    l2_seeds: &BTreeMap<usize, u64>,
    expected_c0_l1: &BTreeMap<usize, u64>,
    expected_c1_l1: &BTreeMap<usize, u64>,
    expected_l2: &BTreeMap<usize, u64>,
    min_invalidations: u64,
    min_interventions: u64,
    work_dir: &Path,
    capture_vcd_power: bool,
) -> Result<DualCoreSocCoSimReport, ThermoSimError> {
    std::fs::create_dir_all(work_dir).map_err(|e| {
        ThermoSimError::UnsupportedHardwareOperation {
            operation: "run_dual_core_soc_cosim".to_string(),
            reason: format!("Failed to create work dir: {}", e),
        }
    })?;

    let mesi_path = work_dir.join("mesi_coherence_ctrl.v");
    let soc_path = work_dir.join("thermo_cluster_soc.v");
    let tb_path = work_dir.join("tb_thermo_cluster_soc.v");
    let vvp_path = work_dir.join("thermo_cluster_soc.vvp");
    let vcd_path = work_dir.join("thermo_cluster_soc.vcd");
    let vcd_str = if capture_vcd_power {
        Some(vcd_path.to_string_lossy().replace('\\', "/"))
    } else {
        None
    };

    std::fs::write(&mesi_path, emit_mesi_coherence_ctrl_verilog()).map_err(|e| {
        ThermoSimError::UnsupportedHardwareOperation {
            operation: "run_dual_core_soc_cosim".to_string(),
            reason: format!("Failed to write mesi_coherence_ctrl.v: {}", e),
        }
    })?;
    std::fs::write(&soc_path, emit_thermo_cluster_soc_verilog()).map_err(|e| {
        ThermoSimError::UnsupportedHardwareOperation {
            operation: "run_dual_core_soc_cosim".to_string(),
            reason: format!("Failed to write thermo_cluster_soc.v: {}", e),
        }
    })?;

    let tb_src = emit_dual_core_soc_testbench(
        core0_prog,
        core1_prog,
        l2_seeds,
        expected_c0_l1,
        expected_c1_l1,
        expected_l2,
        min_invalidations,
        min_interventions,
        vcd_str.as_deref(),
    )
    .map_err(|msg| ThermoSimError::UnsupportedHardwareOperation {
        operation: "emit_dual_core_soc_testbench".to_string(),
        reason: msg,
    })?;
    std::fs::write(&tb_path, tb_src).map_err(|e| ThermoSimError::UnsupportedHardwareOperation {
        operation: "run_dual_core_soc_cosim".to_string(),
        reason: format!("Failed to write testbench: {}", e),
    })?;

    let compile = Command::new("iverilog")
        .arg("-g2001")
        .arg("-Wall")
        .arg("-o")
        .arg(&vvp_path)
        .arg(&mesi_path)
        .arg(&soc_path)
        .arg(&tb_path)
        .output()
        .map_err(|e| ThermoSimError::UnsupportedHardwareOperation {
            operation: "iverilog".to_string(),
            reason: format!("iverilog not available on PATH: {}", e),
        })?;

    if !compile.status.success() {
        return Err(ThermoSimError::UnsupportedHardwareOperation {
            operation: "iverilog".to_string(),
            reason: format!(
                "iverilog compilation failed:\n{}",
                String::from_utf8_lossy(&compile.stderr)
            ),
        });
    }

    let sim = Command::new("vvp").arg(&vvp_path).output().map_err(|e| {
        ThermoSimError::UnsupportedHardwareOperation {
            operation: "vvp".to_string(),
            reason: format!("vvp not available on PATH: {}", e),
        }
    })?;

    let stdout = String::from_utf8_lossy(&sim.stdout).to_string();
    let stderr = String::from_utf8_lossy(&sim.stderr).to_string();
    let passed = sim.status.success()
        && stdout.contains("SOC_COSIM_PASS:")
        && !stdout.contains("SOC_COSIM_FAIL");

    let extract = |key: &str| -> u64 {
        let needle = format!("{}=", key);
        stdout
            .split_whitespace()
            .find_map(|tok| tok.strip_prefix(&needle))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
    };

    let vcd_power = if capture_vcd_power && vcd_path.exists() {
        let vcd_text = std::fs::read_to_string(&vcd_path).map_err(|e| {
            ThermoSimError::UnsupportedHardwareOperation {
                operation: "analyze_vcd_power".to_string(),
                reason: format!("Failed to read VCD '{}': {}", vcd_path.display(), e),
            }
        })?;
        let cfg = VcdPowerConfig::from_liberty(None, VcdNetlistKind::RtlBehavioral, 4.2, 1.10);
        let report = analyze_vcd_power(&vcd_text, "thermo_cluster_soc", &cfg).map_err(|msg| {
            ThermoSimError::UnsupportedHardwareOperation {
                operation: "analyze_vcd_power".to_string(),
                reason: msg,
            }
        })?;
        Some(report)
    } else {
        None
    };

    let _ = bits512_to_u64; // keep import clean when only golden helpers used

    Ok(DualCoreSocCoSimReport {
        passed,
        core0_cycles: extract("c0_cyc"),
        core1_cycles: extract("c1_cyc"),
        core0_retired: extract("c0_ret"),
        core1_retired: extract("c1_ret"),
        core0_mem_stalls: extract("c0_mstall"),
        core1_mem_stalls: extract("c1_mstall"),
        mesi_bus_txns: extract("bus_txns"),
        mesi_invalidations: extract("inv"),
        mesi_interventions: extract("interv"),
        swmr_violation: extract("swmr_viol") != 0,
        vcd_power,
        stdout,
        stderr,
    })
}

/// Write checked-in SoC RTL & SAT miter artifacts to `artifacts/foundry/` and `artifacts/foundry/sat/`.
pub fn export_soc_rtl_and_sat_artifacts(repo_root: &Path) -> Result<Vec<String>, String> {
    let foundry_dir = repo_root.join("artifacts/foundry");
    let sat_dir = foundry_dir.join("sat");
    std::fs::create_dir_all(&sat_dir).map_err(|e| e.to_string())?;

    let mesi_path = foundry_dir.join("mesi_coherence_ctrl.v");
    let soc_path = foundry_dir.join("thermo_cluster_soc.v");
    let sat_path = sat_dir.join("thermo_mesi_coherence_sat.v");

    std::fs::write(&mesi_path, emit_mesi_coherence_ctrl_verilog()).map_err(|e| e.to_string())?;
    std::fs::write(&soc_path, emit_thermo_cluster_soc_verilog()).map_err(|e| e.to_string())?;
    std::fs::write(&sat_path, emit_mesi_coherence_sat_verilog()).map_err(|e| e.to_string())?;

    Ok(vec![
        mesi_path.display().to_string(),
        soc_path.display().to_string(),
        sat_path.display().to_string(),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formal::sc_verilog_verifier::IndependentVerilogVerifier;

    #[test]
    fn test_emit_mesi_and_dual_core_soc_verilog_passes_structural_verifier() {
        let mesi_v = emit_mesi_coherence_ctrl_verilog();
        let soc_v = emit_thermo_cluster_soc_verilog();
        let sat_v = emit_mesi_coherence_sat_verilog();

        let mesi_report = IndependentVerilogVerifier::validate_verilog_rtl(&mesi_v);
        assert!(
            mesi_report.is_valid,
            "mesi_coherence_ctrl.v structural check failed: {:?}",
            mesi_report.diagnostics
        );

        let soc_report = IndependentVerilogVerifier::validate_verilog_rtl(&soc_v);
        assert!(
            soc_report.is_valid,
            "thermo_cluster_soc.v structural check failed: {:?}",
            soc_report.diagnostics
        );

        let sat_report = IndependentVerilogVerifier::validate_verilog_rtl(&sat_v);
        assert!(
            sat_report.is_valid,
            "thermo_mesi_coherence_sat.v structural check failed: {:?}",
            sat_report.diagnostics
        );

        assert!(mesi_v.contains("swmr_ok_next"));
        assert!(soc_v.contains("module thermo_cluster_soc"));
        assert!(sat_v.contains("all_invariants_hold"));
    }
}
