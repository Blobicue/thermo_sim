`timescale 1ns/1ps
// Exhaustive 2^(3*64*NUM_VECTOR_LANES) SAT Involution Proof Miter
// Proves Toffoli(Toffoli(in_a, in_b, in_c)) === (in_a, in_b, in_c) for ALL bit vectors.
module miter_sub_landauer_reversible_alu_512_involution #(
parameter integer NUM_VECTOR_LANES = 8
) (
input  wire                        clk,
input  wire                        rst_n,
input  wire [NUM_VECTOR_LANES*64-1:0] in_a,
input  wire [NUM_VECTOR_LANES*64-1:0] in_b,
input  wire [NUM_VECTOR_LANES*64-1:0] in_c,
output wire                        involution_holds
);
localparam integer W = NUM_VECTOR_LANES * 64;
wire [W-1:0] mid_a, mid_b, mid_c;
wire [W-1:0] fin_a, fin_b, fin_c;
reg  [W-1:0] ref_a_d1, ref_b_d1, ref_c_d1;
reg  [W-1:0] ref_a_d2, ref_b_d2, ref_c_d2;

sub_landauer_reversible_alu_512_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) stage1 (
.clk(clk), .rst_n(rst_n),
.in_a(in_a), .in_b(in_b), .in_c(in_c),
.out_a(mid_a), .out_b(mid_b), .out_c(mid_c)
);

sub_landauer_reversible_alu_512_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) stage2 (
.clk(clk), .rst_n(rst_n),
.in_a(mid_a), .in_b(mid_b), .in_c(mid_c),
.out_a(fin_a), .out_b(fin_b), .out_c(fin_c)
);

// 2-cycle reference delay line matching stage1 + stage2 latency
always @(posedge clk or negedge rst_n) begin
if (!rst_n) begin
ref_a_d1 <= {W{1'b0}}; ref_b_d1 <= {W{1'b0}}; ref_c_d1 <= {W{1'b0}};
ref_a_d2 <= {W{1'b0}}; ref_b_d2 <= {W{1'b0}}; ref_c_d2 <= {W{1'b0}};
end else begin
ref_a_d1 <= in_a;     ref_b_d1 <= in_b;     ref_c_d1 <= in_c;
ref_a_d2 <= ref_a_d1; ref_b_d2 <= ref_b_d1; ref_c_d2 <= ref_c_d1;
end
end

assign involution_holds = (fin_a == ref_a_d2) && (fin_b == ref_b_d2) && (fin_c == ref_c_d2);
endmodule
