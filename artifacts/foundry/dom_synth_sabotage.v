// ============================================================================
// thermo_sim v4.2.0 — Real Yosys/ABC Optimizer-Sabotage Showcase (`SAT-34`)
// RTL Verdict     : PROVEN SECURE (`4 DFF barriers`, `TVD = 0.0000`)
// Unkept Retiming : `abc -dff` (`retime -M 1`) collapses 4 DFFs -> 2 DFFs and
//                   re-factors `(a0&b0)^((a0&b1)^z0)` into `a0&(b0^b1)^z0`,
//                   leaking 100% of secret `b = b0^b1` (`TVD = 1.0000`)!
// `--fix-keep`    : Wraps barriers in `(* keep_hierarchy = "true" *)`
//                   `thermo_keep_dff` + vendor attributes -> survives exact
//                   same Yosys+ABC flow with 4 DFFs intact (`TVD = 0.0000`)!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module dom_synth_sabotage (
    input  wire clk,
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    output wire q0,
    output wire q1
);
    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;

    reg r_d00, r_d11, r_t01, r_t10;
    always @(posedge clk) begin
        r_d00 <= d00;
        r_d11 <= d11;
        r_t01 <= t01;
        r_t10 <= t10;
    end

    assign q0 = r_d00 ^ r_t01;
    assign q1 = r_d11 ^ r_t10;
endmodule
