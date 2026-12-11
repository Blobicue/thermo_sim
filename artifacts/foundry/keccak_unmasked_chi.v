// ============================================================================
// Unmasked 5-Lane x 8-Bit Keccak-f[1600] Chi Layer (Side-Channel Leak Baseline)
// Pure IEEE 1364-2001 Verilog.
// ============================================================================
`timescale 1ns/1ps

module keccak_unmasked_chi (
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
    assign y0 = a0 ^ ((~a1) & a2);
    assign y1 = a1 ^ ((~a2) & a3);
    assign y2 = a2 ^ ((~a3) & a4);
    assign y3 = a3 ^ ((~a4) & a0);
    assign y4 = a4 ^ ((~a0) & a1);
endmodule
