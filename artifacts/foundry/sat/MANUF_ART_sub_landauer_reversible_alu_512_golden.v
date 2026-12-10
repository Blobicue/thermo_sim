`timescale 1ns/1ps
module sub_landauer_reversible_alu_512_golden #(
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
// Golden Toffoli CCNOT spec expressed via De Morgan MUX form
wire [VECTOR_WIDTH-1:0] ctrl = ~((~in_a) | (~in_b));
wire [VECTOR_WIDTH-1:0] gold_c = (in_c & ~ctrl) | (~in_c & ctrl);
always @(posedge clk or negedge rst_n) begin
if (!rst_n) begin
out_a <= {VECTOR_WIDTH{1'b0}};
out_b <= {VECTOR_WIDTH{1'b0}};
out_c <= {VECTOR_WIDTH{1'b0}};
end else begin
out_a <= in_a;
out_b <= in_b;
out_c <= gold_c;
end
end
endmodule
