// ============================================================================
// 21st Exhaustive Yosys SAT Proof: 5nm Hardware Top-2 of 4 MoE Expert Router
// Proves across ALL 2^32 signed 8-bit gating logit vectors (s0, s1, s2, s3):
//   1. Strict distinctness: `e1 != e2` (never dispatches duplicate experts).
//   2. Global Top-2 optimality: `score[e1] >= score[e2] >= score[k]` for all `k != e1`.
//   3. Output score integrity: `top1_score == score[e1]` and `top2_score == score[e2]`.
// ============================================================================

module moe_top2_comb (
    input  wire [7:0] score_0,
    input  wire [7:0] score_1,
    input  wire [7:0] score_2,
    input  wire [7:0] score_3,
    output wire [1:0] expert_1,
    output wire [1:0] expert_2,
    output wire [7:0] top1_score,
    output wire [7:0] top2_score
);
    wire signed [7:0] s0_s = score_0;
    wire signed [7:0] s1_s = score_1;
    wire signed [7:0] s2_s = score_2;
    wire signed [7:0] s3_s = score_3;

    wire       g01   = (s0_s >= s1_s);
    wire       g23   = (s2_s >= s3_s);
    wire [1:0] a1    = g01 ? 2'd0 : 2'd1;
    wire [1:0] a2    = g01 ? 2'd1 : 2'd0;
    wire [7:0] sa1   = g01 ? score_0 : score_1;
    wire [7:0] sa2   = g01 ? score_1 : score_0;
    wire [1:0] b1    = g23 ? 2'd2 : 2'd3;
    wire [1:0] b2    = g23 ? 2'd3 : 2'd2;
    wire [7:0] sb1   = g23 ? score_2 : score_3;
    wire [7:0] sb2   = g23 ? score_3 : score_2;

    wire signed [7:0] sa1_s = sa1;
    wire signed [7:0] sa2_s = sa2;
    wire signed [7:0] sb1_s = sb1;
    wire signed [7:0] sb2_s = sb2;

    wire a_wins = (sa1_s >= sb1_s);
    wire a2_ge  = (sa2_s >= sb1_s);
    wire b2_ge  = (sb2_s >= sa1_s);

    assign expert_1   = a_wins ? a1  : b1;
    assign top1_score = a_wins ? sa1 : sb1;
    assign expert_2   = a_wins ? (a2_ge ? a2  : b1)  : (b2_ge ? b2  : a1);
    assign top2_score = a_wins ? (a2_ge ? sa2 : sb1) : (b2_ge ? sb2 : sa1);
endmodule

module miter_moe_top2_router (
    input  wire [7:0] score_0,
    input  wire [7:0] score_1,
    input  wire [7:0] score_2,
    input  wire [7:0] score_3,
    output wire       miter_fail
);
    wire [1:0] e1, e2;
    wire [7:0] t1, t2;

    moe_top2_comb dut (
        .score_0    (score_0),
        .score_1    (score_1),
        .score_2    (score_2),
        .score_3    (score_3),
        .expert_1   (e1),
        .expert_2   (e2),
        .top1_score (t1),
        .top2_score (t2)
    );

    wire [7:0] mux1 = (e1 == 2'd0) ? score_0 :
                      (e1 == 2'd1) ? score_1 :
                      (e1 == 2'd2) ? score_2 : score_3;
    wire [7:0] mux2 = (e2 == 2'd0) ? score_0 :
                      (e2 == 2'd1) ? score_1 :
                      (e2 == 2'd2) ? score_2 : score_3;

    wire signed [7:0] v1 = mux1;
    wire signed [7:0] v2 = mux2;
    wire signed [7:0] r0 = score_0;
    wire signed [7:0] r1 = score_1;
    wire signed [7:0] r2 = score_2;
    wire signed [7:0] r3 = score_3;

    wire distinct_ok = (e1 != e2);
    wire score_eq_ok = (t1 == mux1) && (t2 == mux2);
    wire top1_max_ok = (v1 >= v2) && (v1 >= r0) && (v1 >= r1) && (v1 >= r2) && (v1 >= r3);
    wire top2_opt_ok = ((e1 == 2'd0) || (v2 >= r0)) &&
                       ((e1 == 2'd1) || (v2 >= r1)) &&
                       ((e1 == 2'd2) || (v2 >= r2)) &&
                       ((e1 == 2'd3) || (v2 >= r3));

    assign miter_fail = ~(distinct_ok & score_eq_ok & top1_max_ok & top2_opt_ok);
endmodule
