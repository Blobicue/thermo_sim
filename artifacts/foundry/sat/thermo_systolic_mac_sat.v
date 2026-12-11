// ============================================================================
// 15th Exhaustive Yosys SAT Proof: 5nm Systolic INT8xINT8->INT32 Saturating MAC
// Proves across ALL 2^48 input combinations (act[7:0], weight[7:0], psum[31:0]):
//   1. Exact equivalence between 2-bit overflow-flag saturation (`systolic_mac_pe`)
//      and explicit 33-bit signed threshold clamping (`[-2^31, 2^31 - 1]`).
//   2. Zero silent wraparound overflow:
//      - `prod >= 0 && psum >= 0  ==>  psum_out >= 0`
//      - `prod <= 0 && psum <  0  ==>  psum_out <  0`
//   3. Exact zero-weight pass-through: `weight == 0  ==>  psum_out == psum_in`.
// ============================================================================

module systolic_mac_comb (
    input  wire signed [7:0]  act_in,
    input  wire signed [7:0]  weight_in,
    input  wire signed [31:0] psum_in,
    output wire signed [31:0] psum_out
);
    wire               is_zero_op = (act_in == 8'sd0) || (weight_in == 8'sd0);
    wire signed [15:0] act_ext    = $signed({{8{act_in[7]}}, act_in});
    wire signed [15:0] w_ext      = $signed({{8{weight_in[7]}}, weight_in});
    wire signed [15:0] prod_c     = is_zero_op ? 16'sd0 : (act_ext * w_ext);
    wire signed [32:0] sum33      = $signed({psum_in[31], psum_in}) + $signed({{17{prod_c[15]}}, prod_c});
    wire               pos_ovf    = (~sum33[32]) & sum33[31];
    wire               neg_ovf    = sum33[32] & (~sum33[31]);

    assign psum_out = pos_ovf ? 32'sh7FFF_FFFF :
                      neg_ovf ? 32'sh8000_0000 :
                                sum33[31:0];
endmodule

module miter_systolic_mac_pe (
    input  wire signed [7:0]  act_in,
    input  wire signed [7:0]  weight_in,
    input  wire signed [31:0] psum_in,
    output wire               miter_fail
);
    wire signed [31:0] dut_out;
    systolic_mac_comb dut (
        .act_in    (act_in),
        .weight_in (weight_in),
        .psum_in   (psum_in),
        .psum_out  (dut_out)
    );

    // Independent golden specification using explicit signed 33-bit bounds
    wire signed [15:0] ref_prod = $signed({{8{act_in[7]}}, act_in}) * $signed({{8{weight_in[7]}}, weight_in});
    wire signed [32:0] ref_sum  = $signed({psum_in[31], psum_in}) + $signed({{17{ref_prod[15]}}, ref_prod});
    wire signed [31:0] ref_out  = (ref_sum > 33'sh0_7FFF_FFFF) ? 32'sh7FFF_FFFF :
                                  (ref_sum < 33'sh1_8000_0000) ? 32'sh8000_0000 :
                                                                 ref_sum[31:0];

    // 1. Exact bit-for-bit saturation equivalence
    wire sat_match = (dut_out == ref_out);

    // 2. No silent wraparound overflow in either direction
    wire no_pos_wrap = !((ref_prod >= 16'sd0) && (psum_in >= 32'sd0)) || (dut_out >= 32'sd0);
    wire no_neg_wrap = !((ref_prod <= 16'sd0) && (psum_in <  32'sd0)) || (dut_out <  32'sd0);

    // 3. Exact zero-weight gating pass-through
    wire zero_weight_ok = (weight_in != 8'sd0) || (dut_out == psum_in);

    assign miter_fail = ~(sat_match & no_pos_wrap & no_neg_wrap & zero_weight_ok);
endmodule
