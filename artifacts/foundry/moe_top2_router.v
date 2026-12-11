// ============================================================================
// 5nm Hardware Top-2 of 4 MoE Expert Router & UCIe Chiplet Dispatcher (v2.3.0)
// Pipeline: Stage 1 (pair comparators (0,1) & (2,3)) -> Stage 2 (Top-2 merge)
// Formal Proofs: Lean 4 Section 22 (`moeTop2_distinct_and_valid`, `moeTop2_optimal`)
//                + 21st Exhaustive Yosys 2^32 SAT (`miter_moe_top2_router`)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys+ABC 5nm clean)
// ============================================================================
`timescale 1ns/1ps

module moe_top2_router (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       valid_in,
    input  wire [1:0] src_chiplet,
    input  wire [7:0] score_0,
    input  wire [7:0] score_1,
    input  wire [7:0] score_2,
    input  wire [7:0] score_3,
    output reg        valid_out,
    output reg  [1:0] expert_1,
    output reg  [1:0] expert_2,
    output reg  [7:0] top1_score,
    output reg  [7:0] top2_score,
    output reg  [1:0] ucie_cross_mask
);
    // Stage 1: Signed 8-bit pairwise comparisons (0 vs 1) and (2 vs 3)
    wire signed [7:0] s0_s = score_0;
    wire signed [7:0] s1_s = score_1;
    wire signed [7:0] s2_s = score_2;
    wire signed [7:0] s3_s = score_3;

    wire       g01   = (s0_s >= s1_s);
    wire       g23   = (s2_s >= s3_s);
    wire [1:0] a1_w  = g01 ? 2'd0 : 2'd1;
    wire [1:0] a2_w  = g01 ? 2'd1 : 2'd0;
    wire [7:0] sa1_w = g01 ? score_0 : score_1;
    wire [7:0] sa2_w = g01 ? score_1 : score_0;

    wire [1:0] b1_w  = g23 ? 2'd2 : 2'd3;
    wire [1:0] b2_w  = g23 ? 2'd3 : 2'd2;
    wire [7:0] sb1_w = g23 ? score_2 : score_3;
    wire [7:0] sb2_w = g23 ? score_3 : score_2;

    reg       v_s1;
    reg [1:0] src_s1;
    reg [1:0] a1_q, a2_q, b1_q, b2_q;
    reg [7:0] sa1_q, sa2_q, sb1_q, sb2_q;

    // Stage 2: Merge pair winners & runners-up (exact match to FormalLean.moeTop2)
    wire signed [7:0] sa1_s = sa1_q;
    wire signed [7:0] sa2_s = sa2_q;
    wire signed [7:0] sb1_s = sb1_q;
    wire signed [7:0] sb2_s = sb2_q;

    wire       a_wins = (sa1_s >= sb1_s);
    wire       a2_ge  = (sa2_s >= sb1_s);
    wire       b2_ge  = (sb2_s >= sa1_s);

    wire [1:0] e1_w  = a_wins ? a1_q  : b1_q;
    wire [7:0] t1_w  = a_wins ? sa1_q : sb1_q;
    wire [1:0] e2_w  = a_wins ? (a2_ge ? a2_q  : b1_q)  : (b2_ge ? b2_q  : a1_q);
    wire [7:0] t2_w  = a_wins ? (a2_ge ? sa2_q : sb1_q) : (b2_ge ? sb2_q : sa1_q);
    wire [1:0] u_w   = {(e2_w != src_s1), (e1_w != src_s1)};

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_s1            <= 1'b0;
            src_s1          <= 2'd0;
            a1_q            <= 2'd0;
            a2_q            <= 2'd1;
            b1_q            <= 2'd2;
            b2_q            <= 2'd3;
            sa1_q           <= 8'd0;
            sa2_q           <= 8'd0;
            sb1_q           <= 8'd0;
            sb2_q           <= 8'd0;
            valid_out       <= 1'b0;
            expert_1        <= 2'd0;
            expert_2        <= 2'd1;
            top1_score      <= 8'd0;
            top2_score      <= 8'd0;
            ucie_cross_mask <= 2'b00;
        end else begin
            v_s1            <= valid_in;
            src_s1          <= src_chiplet;
            a1_q            <= a1_w;
            a2_q            <= a2_w;
            b1_q            <= b1_w;
            b2_q            <= b2_w;
            sa1_q           <= sa1_w;
            sa2_q           <= sa2_w;
            sb1_q           <= sb1_w;
            sb2_q           <= sb2_w;

            valid_out       <= v_s1;
            expert_1        <= e1_w;
            expert_2        <= e2_w;
            top1_score      <= t1_w;
            top2_score      <= t2_w;
            ucie_cross_mask <= v_s1 ? u_w : 2'b00;
        end
    end
endmodule
