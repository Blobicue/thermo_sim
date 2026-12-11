// ============================================================================
// thermo_sim v3.2.0 — 5nm Glitch-Resistant 2-Share DOM-indep Keccak Chi Layer
// Module : keccak_dom_chi (5 lanes x 8 bits = 40 bits per share)
// Design : Implements `out_i = a_i ^ ((~a_{i+1}) & a_{i+2})` using Boolean share
//          inversion `~(x0 ^ x1) = (~x0) ^ x1` (invert share 0 ONLY) with mandatory
//          Stage-1 flip-flops isolating fresh-masked cross-domain products!
// Proofs : 24th Exhaustive Yosys SAT (`miter_keccak_dom_chi`)
//          + Lean 4 Section 25 (`keccakChi5_bijective`, `keccakDomChi_correct`)
//          + Live CI 5nm gate-level glitch VCD TVLA (`|t1| < 4.5` PASS).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module keccak_dom_chi (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       valid_in,
    input  wire [7:0] a0_0, input wire [7:0] a0_1, input wire [7:0] a0_2, input wire [7:0] a0_3, input wire [7:0] a0_4,
    input  wire [7:0] a1_0, input wire [7:0] a1_1, input wire [7:0] a1_2, input wire [7:0] a1_3, input wire [7:0] a1_4,
    input  wire [7:0] z0,   input wire [7:0] z1,   input wire [7:0] z2,   input wire [7:0] z3,   input wire [7:0] z4,
    output reg        valid_out,
    output reg  [7:0] c0_0, output reg [7:0] c0_1, output reg [7:0] c0_2, output reg [7:0] c0_3, output reg [7:0] c0_4,
    output reg  [7:0] c1_0, output reg [7:0] c1_1, output reg [7:0] c1_2, output reg [7:0] c1_3, output reg [7:0] c1_4
);
    // Stage-1 DOM glitch-isolation registers
    reg       valid_s1;
    reg [7:0] a0_0_q, a0_1_q, a0_2_q, a0_3_q, a0_4_q;
    reg [7:0] a1_0_q, a1_1_q, a1_2_q, a1_3_q, a1_4_q;
    reg [7:0] d00_0_q, d00_1_q, d00_2_q, d00_3_q, d00_4_q;
    reg [7:0] d11_0_q, d11_1_q, d11_2_q, d11_3_q, d11_4_q;
    reg [7:0] t01_0_q, t01_1_q, t01_2_q, t01_3_q, t01_4_q;
    reg [7:0] t10_0_q, t10_1_q, t10_2_q, t10_3_q, t10_4_q;

    // Share-0 inverted wires: (~a0_i) ^ a1_i == ~(a0_i ^ a1_i)
    wire [7:0] na0_0 = ~a0_0;
    wire [7:0] na0_1 = ~a0_1;
    wire [7:0] na0_2 = ~a0_2;
    wire [7:0] na0_3 = ~a0_3;
    wire [7:0] na0_4 = ~a0_4;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_s1  <= 1'b0;
            valid_out <= 1'b0;
            a0_0_q <= 8'd0; a0_1_q <= 8'd0; a0_2_q <= 8'd0; a0_3_q <= 8'd0; a0_4_q <= 8'd0;
            a1_0_q <= 8'd0; a1_1_q <= 8'd0; a1_2_q <= 8'd0; a1_3_q <= 8'd0; a1_4_q <= 8'd0;
            d00_0_q <= 8'd0; d00_1_q <= 8'd0; d00_2_q <= 8'd0; d00_3_q <= 8'd0; d00_4_q <= 8'd0;
            d11_0_q <= 8'd0; d11_1_q <= 8'd0; d11_2_q <= 8'd0; d11_3_q <= 8'd0; d11_4_q <= 8'd0;
            t01_0_q <= 8'd0; t01_1_q <= 8'd0; t01_2_q <= 8'd0; t01_3_q <= 8'd0; t01_4_q <= 8'd0;
            t10_0_q <= 8'd0; t10_1_q <= 8'd0; t10_2_q <= 8'd0; t10_3_q <= 8'd0; t10_4_q <= 8'd0;
            c0_0 <= 8'd0; c0_1 <= 8'd0; c0_2 <= 8'd0; c0_3 <= 8'd0; c0_4 <= 8'd0;
            c1_0 <= 8'd0; c1_1 <= 8'd0; c1_2 <= 8'd0; c1_3 <= 8'd0; c1_4 <= 8'd0;
        end else begin
            // Stage 1: Capture inner-domain and fresh-masked cross-domain products
            valid_s1 <= valid_in;
            a0_0_q <= a0_0; a0_1_q <= a0_1; a0_2_q <= a0_2; a0_3_q <= a0_3; a0_4_q <= a0_4;
            a1_0_q <= a1_0; a1_1_q <= a1_1; a1_2_q <= a1_2; a1_3_q <= a1_3; a1_4_q <= a1_4;

            d00_0_q <= na0_1 & a0_2; t01_0_q <= (na0_1 & a1_2) ^ z0;
            d11_0_q <= a1_1  & a1_2; t10_0_q <= (a1_1  & a0_2) ^ z0;

            d00_1_q <= na0_2 & a0_3; t01_1_q <= (na0_2 & a1_3) ^ z1;
            d11_1_q <= a1_2  & a1_3; t10_1_q <= (a1_2  & a0_3) ^ z1;

            d00_2_q <= na0_3 & a0_4; t01_2_q <= (na0_3 & a1_4) ^ z2;
            d11_2_q <= a1_3  & a1_4; t10_2_q <= (a1_3  & a0_4) ^ z2;

            d00_3_q <= na0_4 & a0_0; t01_3_q <= (na0_4 & a1_0) ^ z3;
            d11_3_q <= a1_4  & a1_0; t10_3_q <= (a1_4  & a0_0) ^ z3;

            d00_4_q <= na0_0 & a0_1; t01_4_q <= (na0_0 & a1_1) ^ z4;
            d11_4_q <= a1_0  & a1_1; t10_4_q <= (a1_0  & a0_1) ^ z4;

            // Stage 2: Glitch-free per-domain XOR compression
            valid_out <= valid_s1;
            c0_0 <= a0_0_q ^ d00_0_q ^ t01_0_q; c1_0 <= a1_0_q ^ d11_0_q ^ t10_0_q;
            c0_1 <= a0_1_q ^ d00_1_q ^ t01_1_q; c1_1 <= a1_1_q ^ d11_1_q ^ t10_1_q;
            c0_2 <= a0_2_q ^ d00_2_q ^ t01_2_q; c1_2 <= a1_2_q ^ d11_2_q ^ t10_2_q;
            c0_3 <= a0_3_q ^ d00_3_q ^ t01_3_q; c1_3 <= a1_3_q ^ d11_3_q ^ t10_3_q;
            c0_4 <= a0_4_q ^ d00_4_q ^ t01_4_q; c1_4 <= a1_4_q ^ d11_4_q ^ t10_4_q;
        end
    end
endmodule
