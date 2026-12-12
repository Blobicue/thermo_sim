// ============================================================================
// thermo_sim v4.1.0 — Parameterized SystemVerilog `generate for` 4-Bit DOM AND
// Uses IEEE 1800-2017 `logic`, `parameter`, `localparam`, `generate for`,
// `always_comb`, and `always_ff`. Verified directly by zero-dep `thermo probe-verify`
// (`TVD = 0.0000` under glitch + `--transitions`), Verilator `--sv -Wall`,
// Icarus `-g2012 -Wall`, Yosys `read_verilog -sv`, and `SAT-33`.
// ============================================================================
`timescale 1ns/1ps

module dom_vec_sv #(
    parameter int W = 4
) (
    input  logic         clk,
    input  logic         rst_n,
    input  logic [W-1:0] a0,
    input  logic [W-1:0] a1,
    input  logic [W-1:0] b0,
    input  logic [W-1:0] b1,
    input  logic [W-1:0] z0,
    output logic [W-1:0] q0,
    output logic [W-1:0] q1
);
    localparam int LAST = W - 1;
    logic [LAST:0] r_d00;
    logic [LAST:0] r_d11;
    logic [LAST:0] r_t01;
    logic [LAST:0] r_t10;

    genvar i;
    generate
        for (i = 0; i < W; i = i + 1) begin : g_lane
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

            always_ff @(posedge clk or negedge rst_n) begin
                if (!rst_n) begin
                    r_d00[i] <= 1'b0;
                    r_d11[i] <= 1'b0;
                    r_t01[i] <= 1'b0;
                    r_t10[i] <= 1'b0;
                end else begin
                    r_d00[i] <= d00_w;
                    r_d11[i] <= d11_w;
                    r_t01[i] <= t01_w;
                    r_t10[i] <= t10_w;
                end
            end

            assign q0[i] = r_d00[i] ^ r_t01[i];
            assign q1[i] = r_d11[i] ^ r_t10[i];
        end
    endgenerate
endmodule
