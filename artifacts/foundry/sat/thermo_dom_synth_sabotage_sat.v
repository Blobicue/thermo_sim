// ============================================================================
// thermo_sim v4.2.0 — 34th Exhaustive Yosys SAT Proof (`SAT-34`)
// Proves across ALL 2^5 Boolean inputs (a0, a1, b0, b1, z0) that:
//   1. `dom_synth_sabotage` DOM output `(q0 ^ q1) === ((a0 ^ a1) & (b0 ^ b1))`
//   2. ABC's sabotaging Boolean re-factoring `(a0 & (b0 ^ b1)) ^ z0` is 100%
//      functionally IDENTICAL to `(a0 & b0) ^ ((a0 & b1) ^ z0)` — proving why
//      pure functional equivalence checkers CANNOT catch optimizer sabotage
//      and why `thermo synthesis-audit` is required!
// Run: yosys -q -p "read_verilog artifacts/foundry/sat/thermo_dom_synth_sabotage_sat.v; synth -top miter_dom_synth_sabotage -flatten; sat -prove eq_ok 1 -verify miter_dom_synth_sabotage"
// ============================================================================
`timescale 1ns/1ps

module miter_dom_synth_sabotage (
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    output wire eq_ok
);
    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;
    wire q0_dom = d00 ^ t01;
    wire q1_dom = d11 ^ t10;

    // ABC's sabotaged re-factoring (exposes secret `b = b0 ^ b1` on a single wire!)
    wire b_secret_leak = b0 ^ b1;
    wire q0_sabotaged  = (a0 & b_secret_leak) ^ z0;
    wire q1_sabotaged  = (a1 & b_secret_leak) ^ z0;

    wire ref_prod = (a0 ^ a1) & (b0 ^ b1);
    assign eq_ok = ((q0_dom ^ q1_dom) === ref_prod)
                 & (q0_dom === q0_sabotaged)
                 & (q1_dom === q1_sabotaged);
endmodule
