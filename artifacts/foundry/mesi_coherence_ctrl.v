// Synthesizable Hardware MESI Snooping Coherence Controller (v0.7.0)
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
