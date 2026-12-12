// ============================================================================
// NIST SP 800-232 Ascon-128a Unmasked 5-Lane x 8-Bit S-Box (SCA Leak Baseline)
// Pure IEEE 1364-2001 Verilog.
// ============================================================================
`timescale 1ns/1ps

module ascon_unmasked_chi (
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] a2,
    input  wire [7:0] a3,
    input  wire [7:0] a4,
    output wire [7:0] y0,
    output wire [7:0] y1,
    output wire [7:0] y2,
    output wire [7:0] y3,
    output wire [7:0] y4
);
    // Affine pre-mix
    wire [7:0] p0 = a0 ^ a4;
    wire [7:0] p1 = a1;
    wire [7:0] p2 = a2 ^ a1;
    wire [7:0] p3 = a3;
    wire [7:0] p4 = a4 ^ a3;

    // Nonlinear 5-bit chi layer
    wire [7:0] q0 = p0 ^ ((~p1) & p2);
    wire [7:0] q1 = p1 ^ ((~p2) & p3);
    wire [7:0] q2 = p2 ^ ((~p3) & p4);
    wire [7:0] q3 = p3 ^ ((~p4) & p0);
    wire [7:0] q4 = p4 ^ ((~p0) & p1);

    // Affine post-mix
    assign y1 = q1 ^ q0;
    assign y0 = q0 ^ q4;
    assign y3 = q3 ^ q2;
    assign y2 = ~q2;
    assign y4 = q4;
endmodule
