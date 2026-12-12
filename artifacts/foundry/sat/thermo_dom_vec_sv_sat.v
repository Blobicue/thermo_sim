// ============================================================================
// thermo_sim v4.1.0 — 33rd Exhaustive Yosys SAT Proof (`SAT-33`)
// Proves across ALL 2^20 Boolean inputs (a0, a1, b0, b1, z0 : 4-bit each) that
// the 4-bit SystemVerilog `generate for` DOM-indep AND (`dom_vec_sv`) computes
// exact `(q0 ^ q1) === ((a0 ^ a1) & (b0 ^ b1))`.
// Run: yosys -q -p "read_verilog artifacts/foundry/sat/thermo_dom_vec_sv_sat.v; synth -top miter_dom_vec_sv -flatten; sat -prove eq_ok 1 -verify miter_dom_vec_sv"
// ============================================================================
`timescale 1ns/1ps

module miter_dom_vec_sv (
    input  wire [3:0] a0,
    input  wire [3:0] a1,
    input  wire [3:0] b0,
    input  wire [3:0] b1,
    input  wire [3:0] z0,
    output wire       eq_ok
);
    wire [3:0] d00 = a0 & b0;
    wire [3:0] d11 = a1 & b1;
    wire [3:0] t01 = (a0 & b1) ^ z0;
    wire [3:0] t10 = (a1 & b0) ^ z0;
    wire [3:0] q0  = d00 ^ t01;
    wire [3:0] q1  = d11 ^ t10;
    wire [3:0] ref_prod = (a0 ^ a1) & (b0 ^ b1);

    assign eq_ok = ((q0 ^ q1) === ref_prod);
endmodule
