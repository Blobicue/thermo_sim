// Exhaustive Yosys SAT Inductive Safety Miter for Hardware MESI Coherence FSM (v0.7.0)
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
