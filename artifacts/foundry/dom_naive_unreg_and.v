// ============================================================================
// Naive Unregistered 2-Share Masked 8-Bit AND (Deliberate Glitch-Leak Baseline)
// Functionally identical to `dom_and_gadget.v`, but OMITS the Stage-1 glitch
// isolation flip-flops so Yosys+ABC maps `c0 = (a0&b0) ^ ((a0&b1)^z)` directly
// to unequal-delay combinational 5nm gates — leaking under real VCD glitch TVLA!
// Pure IEEE 1364-2001 Verilog.
// ============================================================================
`timescale 1ns/1ps

module dom_naive_unreg_and (
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] b0,
    input  wire [7:0] b1,
    input  wire [7:0] z_fresh,
    output wire [7:0] c0,
    output wire [7:0] c1
);
    wire [7:0] d00    = a0 & b0;
    wire [7:0] d01    = a0 & b1;
    wire [7:0] d11    = a1 & b1;
    wire [7:0] d10    = a1 & b0;
    // Missing DOM Stage-1 synchronization barrier: combinational recombination of
    // (a0&b0) ^ (a0&b1) = a0 & b_secret prior to fresh mask z_fresh causes both
    // synthesis factoring and unequal-delay CMOS glitches that leak in 1st-order TVLA!
    wire [7:0] cross0 = d00 ^ d01;
    wire [7:0] cross1 = d11 ^ d10;

    assign c0 = cross0 ^ z_fresh;
    assign c1 = cross1 ^ z_fresh;
endmodule
