// ============================================================================
// 5nm Glitch-Resistant Domain-Oriented Masking (DOM-indep) 8-Bit AND Gadget (v2.2.0)
// Stage 1: Independent inner-domain (a0&b0, a1&b1) & fresh-masked cross-domain
//          terms ((a0&b1)^z, (a1&b0)^z) captured in flip-flops to block glitches!
// Stage 2: Glitch-free domain recombination c0 = d00^t01, c1 = d11^t10
// Formal Proofs: Lean 4 Section 21 (`domAnd_correct`, `dom_cross_term_first_order_uniform`)
//                + 18th Exhaustive Yosys SAT (`miter_dom_and_gadget`, 2^40 states)
// ============================================================================
`timescale 1ns/1ps

module dom_and_gadget (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       valid_in,
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] b0,
    input  wire [7:0] b1,
    input  wire [7:0] z_fresh,
    output reg        valid_out,
    output reg  [7:0] c0,
    output reg  [7:0] c1
);
    // Stage 1 glitch-isolation registers (mandatory DOM synchronization barrier!)
    reg       valid_s1;
    reg [7:0] d00_q;
    reg [7:0] d11_q;
    reg [7:0] t01_q;
    reg [7:0] t10_q;

    wire [7:0] d00_w = a0 & b0;
    wire [7:0] d11_w = a1 & b1;
    wire [7:0] t01_w = (a0 & b1) ^ z_fresh;
    wire [7:0] t10_w = (a1 & b0) ^ z_fresh;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_s1  <= 1'b0;
            d00_q     <= 8'd0;
            d11_q     <= 8'd0;
            t01_q     <= 8'd0;
            t10_q     <= 8'd0;
            valid_out <= 1'b0;
            c0        <= 8'd0;
            c1        <= 8'd0;
        end else begin
            // Stage 1: Capture masked cross-domain wires before XOR compression
            valid_s1  <= valid_in;
            d00_q     <= d00_w;
            d11_q     <= d11_w;
            t01_q     <= t01_w;
            t10_q     <= t10_w;

            // Stage 2: Glitch-free domain recombination
            valid_out <= valid_s1;
            c0        <= d00_q ^ t01_q;
            c1        <= d11_q ^ t10_q;
        end
    end
endmodule
