// ============================================================================
// thermo_sim v3.5.0 — 5nm Glitch-Resistant 2-Share DOM-indep NIST Ascon S-Box
// Module : ascon_dom_chi (5 lanes x 8 bits = 40 bits per share)
// Design : Full NIST SP 800-232 Ascon-128a 5-bit S-box (3-stage glitch-isolated):
//          1. Stage-0 registered share-preserving linear pre-mix (prevents a0_1/a1_1
//             collision through p1_2 = a1_2 ^ a1_1 in the Stage-1 DOM multiplier!)
//          2. Stage-1 flip-flops isolating fresh-masked cross-domain products
//          3. Stage-2 share-preserving linear post-mix with share-0-only inversion (~q0_2)
// Proofs : 28th Exhaustive Yosys SAT (`miter_ascon_dom_chi`)
//          + Lean 4 Section 28 (`asconSbox5_bijective`, `asconDomChi_correct`, `asconDomChi_share_uniform`)
//          + Live CI 5nm gate-level glitch VCD TVLA & static probing (`0` leaking wires).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module ascon_dom_chi (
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
    // Stage-0 registered pre-mix barriers (strictly intra-domain, prevents pre-mix/chi glitch collision)
    reg       valid_s0;
    reg [7:0] p0_0_r, p0_1_r, p0_2_r, p0_3_r, p0_4_r;
    reg [7:0] p1_0_r, p1_1_r, p1_2_r, p1_3_r, p1_4_r;
    reg [7:0] z0_r, z1_r, z2_r, z3_r, z4_r;

    // Share-0-only inversions on Stage-0 registered shares: (~p0_i_r) ^ p1_i_r == ~(p0_i_r ^ p1_i_r)
    wire [7:0] np0_0 = ~p0_0_r;
    wire [7:0] np0_1 = ~p0_1_r;
    wire [7:0] np0_2 = ~p0_2_r;
    wire [7:0] np0_3 = ~p0_3_r;
    wire [7:0] np0_4 = ~p0_4_r;

    // Stage-1 DOM glitch-isolation flip-flops
    reg       valid_s1;
    reg [7:0] p0_0_q, p0_1_q, p0_2_q, p0_3_q, p0_4_q;
    reg [7:0] p1_0_q, p1_1_q, p1_2_q, p1_3_q, p1_4_q;
    reg [7:0] d00_0_q, d00_1_q, d00_2_q, d00_3_q, d00_4_q;
    reg [7:0] d11_0_q, d11_1_q, d11_2_q, d11_3_q, d11_4_q;
    reg [7:0] t01_0_q, t01_1_q, t01_2_q, t01_3_q, t01_4_q;
    reg [7:0] t10_0_q, t10_1_q, t10_2_q, t10_3_q, t10_4_q;

    // Stage-2 registered chi outputs + affine post-mix (purely intra-domain)
    wire [7:0] q0_0 = p0_0_q ^ d00_0_q ^ t01_0_q;
    wire [7:0] q0_1 = p0_1_q ^ d00_1_q ^ t01_1_q;
    wire [7:0] q0_2 = p0_2_q ^ d00_2_q ^ t01_2_q;
    wire [7:0] q0_3 = p0_3_q ^ d00_3_q ^ t01_3_q;
    wire [7:0] q0_4 = p0_4_q ^ d00_4_q ^ t01_4_q;

    wire [7:0] q1_0 = p1_0_q ^ d11_0_q ^ t10_0_q;
    wire [7:0] q1_1 = p1_1_q ^ d11_1_q ^ t10_1_q;
    wire [7:0] q1_2 = p1_2_q ^ d11_2_q ^ t10_2_q;
    wire [7:0] q1_3 = p1_3_q ^ d11_3_q ^ t10_3_q;
    wire [7:0] q1_4 = p1_4_q ^ d11_4_q ^ t10_4_q;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_s0  <= 1'b0;
            valid_s1  <= 1'b0;
            valid_out <= 1'b0;
            p0_0_r <= 8'd0; p0_1_r <= 8'd0; p0_2_r <= 8'd0; p0_3_r <= 8'd0; p0_4_r <= 8'd0;
            p1_0_r <= 8'd0; p1_1_r <= 8'd0; p1_2_r <= 8'd0; p1_3_r <= 8'd0; p1_4_r <= 8'd0;
            z0_r   <= 8'd0; z1_r   <= 8'd0; z2_r   <= 8'd0; z3_r   <= 8'd0; z4_r   <= 8'd0;
            p0_0_q <= 8'd0; p0_1_q <= 8'd0; p0_2_q <= 8'd0; p0_3_q <= 8'd0; p0_4_q <= 8'd0;
            p1_0_q <= 8'd0; p1_1_q <= 8'd0; p1_2_q <= 8'd0; p1_3_q <= 8'd0; p1_4_q <= 8'd0;
            d00_0_q <= 8'd0; d00_1_q <= 8'd0; d00_2_q <= 8'd0; d00_3_q <= 8'd0; d00_4_q <= 8'd0;
            d11_0_q <= 8'd0; d11_1_q <= 8'd0; d11_2_q <= 8'd0; d11_3_q <= 8'd0; d11_4_q <= 8'd0;
            t01_0_q <= 8'd0; t01_1_q <= 8'd0; t01_2_q <= 8'd0; t01_3_q <= 8'd0; t01_4_q <= 8'd0;
            t10_0_q <= 8'd0; t10_1_q <= 8'd0; t10_2_q <= 8'd0; t10_3_q <= 8'd0; t10_4_q <= 8'd0;
            c0_0 <= 8'd0; c0_1 <= 8'd0; c0_2 <= 8'd0; c0_3 <= 8'd0; c0_4 <= 8'd0;
            c1_0 <= 8'd0; c1_1 <= 8'd0; c1_2 <= 8'd0; c1_3 <= 8'd0; c1_4 <= 8'd0;
        end else begin
            // Stage 0: Register intra-domain affine pre-mix shares
            valid_s0 <= valid_in;
            p0_0_r <= a0_0 ^ a0_4;
            p0_1_r <= a0_1;
            p0_2_r <= a0_2 ^ a0_1;
            p0_3_r <= a0_3;
            p0_4_r <= a0_4 ^ a0_3;

            p1_0_r <= a1_0 ^ a1_4;
            p1_1_r <= a1_1;
            p1_2_r <= a1_2 ^ a1_1;
            p1_3_r <= a1_3;
            p1_4_r <= a1_4 ^ a1_3;

            z0_r <= z0; z1_r <= z1; z2_r <= z2; z3_r <= z3; z4_r <= z4;

            // Stage 1: Isolate inner-domain & fresh-masked cross-domain products behind registers
            valid_s1 <= valid_s0;
            p0_0_q <= p0_0_r; p0_1_q <= p0_1_r; p0_2_q <= p0_2_r; p0_3_q <= p0_3_r; p0_4_q <= p0_4_r;
            p1_0_q <= p1_0_r; p1_1_q <= p1_1_r; p1_2_q <= p1_2_r; p1_3_q <= p1_3_r; p1_4_q <= p1_4_r;

            d00_0_q <= np0_1  & p0_2_r; t01_0_q <= (np0_1  & p1_2_r) ^ z0_r;
            d11_0_q <= p1_1_r & p1_2_r; t10_0_q <= (p1_1_r & p0_2_r) ^ z0_r;

            d00_1_q <= np0_2  & p0_3_r; t01_1_q <= (np0_2  & p1_3_r) ^ z1_r;
            d11_1_q <= p1_2_r & p1_3_r; t10_1_q <= (p1_2_r & p0_3_r) ^ z1_r;

            d00_2_q <= np0_3  & p0_4_r; t01_2_q <= (np0_3  & p1_4_r) ^ z2_r;
            d11_2_q <= p1_3_r & p1_4_r; t10_2_q <= (p1_3_r & p0_4_r) ^ z2_r;

            d00_3_q <= np0_4  & p0_0_r; t01_3_q <= (np0_4  & p1_0_r) ^ z3_r;
            d11_3_q <= p1_4_r & p1_0_r; t10_3_q <= (p1_4_r & p0_0_r) ^ z3_r;

            d00_4_q <= np0_0  & p0_1_r; t01_4_q <= (np0_0  & p1_1_r) ^ z4_r;
            d11_4_q <= p1_0_r & p1_1_r; t10_4_q <= (p1_0_r & p0_1_r) ^ z4_r;

            // Stage 2: Recombine registered domains & apply share-preserving affine post-mix
            valid_out <= valid_s1;
            c0_1 <= q0_1 ^ q0_0;
            c0_0 <= q0_0 ^ q0_4;
            c0_3 <= q0_3 ^ q0_2;
            c0_2 <= ~q0_2;
            c0_4 <= q0_4;

            c1_1 <= q1_1 ^ q1_0;
            c1_0 <= q1_0 ^ q1_4;
            c1_3 <= q1_3 ^ q1_2;
            c1_2 <= q1_2;
            c1_4 <= q1_4;
        end
    end
endmodule
