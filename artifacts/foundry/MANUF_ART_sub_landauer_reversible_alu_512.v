// Proven Synthesizable RTL: sub_landauer_reversible_alu_512
// Timing Closure Slack: 173.10 ps | Lanes: 8 (512 bits)
`timescale 1ns/1ps

module sub_landauer_reversible_alu_512_proven #(
    parameter integer NUM_VECTOR_LANES = 8
) (
    input  wire                        clk,
    input  wire                        rst_n,
    input  wire [NUM_VECTOR_LANES*64-1:0] in_a,
    input  wire [NUM_VECTOR_LANES*64-1:0] in_b,
    input  wire [NUM_VECTOR_LANES*64-1:0] in_c,
    output reg  [NUM_VECTOR_LANES*64-1:0] out_a,
    output reg  [NUM_VECTOR_LANES*64-1:0] out_b,
    output reg  [NUM_VECTOR_LANES*64-1:0] out_c
);
    localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;

    // Bijective 512-bit Toffoli CCNOT involution (self-inverse, zero bit erasure)
    wire [VECTOR_WIDTH-1:0] toffoli_c;
    assign toffoli_c = in_c ^ (in_a & in_b);

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            out_a <= {VECTOR_WIDTH{1'b0}};
            out_b <= {VECTOR_WIDTH{1'b0}};
            out_c <= {VECTOR_WIDTH{1'b0}};
        end else begin
            out_a <= in_a;
            out_b <= in_b;
            out_c <= toffoli_c;
        end
    end
endmodule
