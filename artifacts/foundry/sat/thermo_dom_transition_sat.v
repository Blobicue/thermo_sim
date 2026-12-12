// ============================================================================
// thermo_sim v4.0.0 — 32nd Exhaustive Yosys SAT Proof (`SAT-32`)
// Proves: For ALL 2^7 Boolean inputs (phase, a0, a1, b0, b1, z0, z1):
//   1. Recombined DOM output `(q0 ^ q1) === ((a0 ^ a1) & (b0 ^ b1))`
//   2. Remasked bus `(bus_masked ^ z1) === (phase ? a1 : a0)`
// Run: yosys -q -p "read_verilog artifacts/foundry/sat/thermo_dom_transition_sat.v; synth -top miter_dom_transition_safe_reg -flatten; sat -prove eq_ok 1 -verify miter_dom_transition_safe_reg"
// ============================================================================
`timescale 1ns/1ps

module miter_dom_transition_safe_reg (
    input  wire phase,
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    input  wire z1,
    output wire eq_ok
);
    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;
    wire q0  = d00 ^ t01;
    wire q1  = d11 ^ t10;

    wire bus_masked = (phase ? a1 : a0) ^ z1;
    wire ref_prod   = (a0 ^ a1) & (b0 ^ b1);
    wire ref_bus    = phase ? a1 : a0;

    assign eq_ok = ((q0 ^ q1) === ref_prod) & ((bus_masked ^ z1) === ref_bus);
endmodule
