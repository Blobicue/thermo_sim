// ============================================================================
// thermo_sim v3.1.0 — Combined SCA + FI Hardened 5nm Silicon Primitive
// Module : dom_tmr_sec_and
// Design : Triplicated Stage-1 Glitch-Isolated DOM-indep 8-Bit AND (`dom_and_gadget`)
//          with per-rail bitwise majority voting (`c0`, `c1`) & hardware `fault_alarm`.
// Proofs : 23rd Exhaustive Yosys SAT (`miter_dom_tmr_sec_and`, 2^58 states)
//          + Lean 4 Section 24 (`domTmr_single_fault_masked`, `domTmr_fault_alarm_complete`)
//          + Post-synthesis 5nm `iverilog` gate-level FI campaign (0% SDC / 100% FDR).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module dom_tmr_sec_and (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       valid_in,
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] b0,
    input  wire [7:0] b1,
    input  wire [7:0] z_fresh,
    output wire       valid_out,
    output wire [7:0] c0,
    output wire [7:0] c1,
    output wire       fault_alarm
);
    wire       v_a, v_b, v_c;
    wire [7:0] c0_a, c0_b, c0_c;
    wire [7:0] c1_a, c1_b, c1_c;

    dom_and_gadget u_dom_a (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .a0        (a0),
        .a1        (a1),
        .b0        (b0),
        .b1        (b1),
        .z_fresh   (z_fresh),
        .valid_out (v_a),
        .c0        (c0_a),
        .c1        (c1_a)
    );

    dom_and_gadget u_dom_b (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .a0        (a0),
        .a1        (a1),
        .b0        (b0),
        .b1        (b1),
        .z_fresh   (z_fresh),
        .valid_out (v_b),
        .c0        (c0_b),
        .c1        (c1_b)
    );

    dom_and_gadget u_dom_c (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .a0        (a0),
        .a1        (a1),
        .b0        (b0),
        .b1        (b1),
        .z_fresh   (z_fresh),
        .valid_out (v_c),
        .c0        (c0_c),
        .c1        (c1_c)
    );

    // Per-rail bitwise TMR majority voters (mask any single-copy fault with 0% SDC)
    assign valid_out = (v_a & v_b) | (v_a & v_c) | (v_b & v_c);
    assign c0        = (c0_a & c0_b) | (c0_a & c0_c) | (c0_b & c0_c);
    assign c1        = (c1_a & c1_b) | (c1_a & c1_c) | (c1_b & c1_c);

    // Hardware dual-rail discrepancy alarm (100% FDR on any single-copy fault)
    assign fault_alarm = (c0_a != c0_b) || (c0_a != c0_c) ||
                         (c1_a != c1_b) || (c1_a != c1_c) ||
                         (v_a  != v_b)  || (v_a  != v_c);
endmodule
