// ============================================================================
// 15th Exhaustive Yosys SAT Proof: 5nm Systolic INT8xINT8->INT32 Saturating MAC
// Proves across ALL 2^48 input combinations (act[7:0], weight[7:0], psum[31:0]):
//   1. Exact equivalence between the 16+17 split-adder & 2-bit overflow clamp
//      used in `systolic_mac_pe.v` and explicit 33-bit signed threshold clamping.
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
    wire               is_zero_op   = (act_in == 8'sd0) || (weight_in == 8'sd0);
    wire signed [15:0] act_ext      = $signed({{8{act_in[7]}}, act_in});
    wire signed [15:0] w_ext        = $signed({{8{weight_in[7]}}, weight_in});
    wire signed [15:0] prod_c       = is_zero_op ? 16'sd0 : (act_ext * w_ext);

    // Exact 16-bit low + 17-bit signed high split adder matching `systolic_mac_pe.v`
    wire        [16:0] lo_sum_w     = {1'b0, psum_in[15:0]} + {1'b0, prod_c[15:0]};
    wire signed [16:0] hi_psum_ext  = $signed({psum_in[31], psum_in[31:16]});
    wire signed [16:0] hi_prod_ext  = prod_c[15] ? 17'sh1_FFFF : 17'sh0_0000;
    wire signed [16:0] hi_carry_ext = $signed({16'd0, lo_sum_w[16]});
    wire signed [16:0] hi_sum17     = hi_psum_ext + hi_prod_ext + hi_carry_ext;

    wire               pos_ovf      = (~hi_sum17[16]) & hi_sum17[15];
    wire               neg_ovf      = hi_sum17[16] & (~hi_sum17[15]);

    assign psum_out = pos_ovf ? 32'sh7FFF_FFFF :
                      neg_ovf ? 32'sh8000_0000 :
                                $signed({hi_sum17[15:0], lo_sum_w[15:0]});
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

    // Independent golden specification using unsplit 33-bit signed arithmetic & thresholds
    wire signed [15:0] ref_prod = $signed({{8{act_in[7]}}, act_in}) * $signed({{8{weight_in[7]}}, weight_in});
    wire signed [32:0] ref_sum  = $signed({psum_in[31], psum_in}) + $signed({{17{ref_prod[15]}}, ref_prod});
    wire signed [31:0] ref_out  = (ref_sum > 33'sh0_7FFF_FFFF) ? 32'sh7FFF_FFFF :
                                  (ref_sum < 33'sh1_8000_0000) ? 32'sh8000_0000 :
                                                                 ref_sum[31:0];

    // 1. Exact bit-for-bit saturation equivalence (proving 16+17 split adder === 33-bit golden)
    wire sat_match = (dut_out == ref_out);

    // 2. No silent wraparound overflow in either direction
    wire no_pos_wrap = !((ref_prod >= 16'sd0) && (psum_in >= 32'sd0)) || (dut_out >= 32'sd0);
    wire no_neg_wrap = !((ref_prod <= 16'sd0) && (psum_in <  32'sd0)) || (dut_out <  32'sd0);

    // 3. Exact zero-weight gating pass-through
    wire zero_weight_ok = (weight_in != 8'sd0) || (dut_out == psum_in);

    assign miter_fail = ~(sat_match & no_pos_wrap & no_neg_wrap & zero_weight_ok);
endmodule
