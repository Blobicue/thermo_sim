`timescale 1ns/1ps
module nic_100gbe_packet_classifier_golden #(
parameter integer NUM_VECTOR_LANES = 8
) (
input  wire                        clk,
input  wire                        rst_n,
input  wire [NUM_VECTOR_LANES*64-1:0] header_bits,
input  wire [NUM_VECTOR_LANES*64-1:0] rule_mask,
output reg                         match_hit,
output reg  [NUM_VECTOR_LANES*64-1:0] out_vector
);
localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;
wire [VECTOR_WIDTH-1:0] masked = ~((~header_bits) | (~rule_mask));
always @(posedge clk or negedge rst_n) begin
if (!rst_n) begin
match_hit  <= 1'b0;
out_vector <= {VECTOR_WIDTH{1'b0}};
end else begin
match_hit  <= (masked != {VECTOR_WIDTH{1'b0}});
out_vector <= masked;
end
end
endmodule
