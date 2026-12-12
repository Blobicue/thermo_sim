// ============================================================================
// thermo_sim v4.1.0 — Vulnerable Unregistered SystemVerilog `generate for` DOM AND
// Missing DFF barriers between cross-domain partial products and XOR recombination:
//   - FAILS `thermo probe-verify` (`TVD = 1.0000`, glitch leak on `q0[i]`, `q1[i]`)
//   - AUTO-REPAIRED by `thermo probe-fix` to `TVD = 0.0000` + Yosys SAT miter!
// ============================================================================
`timescale 1ns/1ps

module dom_vec_unreg_sv #(
    parameter int W = 4
) (
    input  logic [W-1:0] a0,
    input  logic [W-1:0] a1,
    input  logic [W-1:0] b0,
    input  logic [W-1:0] b1,
    input  logic [W-1:0] z0,
    output logic [W-1:0] q0,
    output logic [W-1:0] q1
);
    genvar i;
    generate
        for (i = 0; i < W; i = i + 1) begin : g_unreg
            logic d00_w;
            logic d11_w;
            logic t01_w;
            logic t10_w;

            always_comb begin
                d00_w = a0[i] & b0[i];
                d11_w = a1[i] & b1[i];
                t01_w = (a0[i] & b1[i]) ^ z0[i];
                t10_w = (a1[i] & b0[i]) ^ z0[i];
            end

            assign q0[i] = d00_w ^ t01_w;
            assign q1[i] = d11_w ^ t10_w;
        end
    endgenerate
endmodule
