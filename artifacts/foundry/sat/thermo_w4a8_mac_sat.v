// ============================================================================
// 20th Exhaustive Yosys SAT Proof: 5nm W4A8 Fused INT4 Dequant + Saturating MAC
// Proves across ALL 2^48 (w4[3:0], s4[3:0], a8[7:0], acc[31:0]) input states:
//   1. Exact bit-for-bit parity between split-adder 5nm MAC & 33-bit golden spec.
//   2. Zero silent INT32 wraparound overflow (exact +/-INT32 clamping).
//   3. Zero-weight / zero-scale skip preserves `acc_in` untouched with `sat = 0`.
// ============================================================================

module w4a8_dequant_mac_comb (
    input  wire [3:0]  w4_in,
    input  wire [3:0]  s4_in,
    input  wire [7:0]  a8_in,
    input  wire [31:0] acc_in,
    output wire [31:0] acc_out,
    output wire        sat_flag
);
    wire signed [4:0]  w4_s     = {w4_in[3], w4_in};
    wire signed [4:0]  s4_s     = {1'b0, s4_in};
    wire signed [9:0]  deq_full = w4_s * s4_s;
    wire signed [7:0]  w_deq    = deq_full[7:0];
    wire signed [7:0]  a8_s     = a8_in;
    wire               zskip    = (w4_in == 4'd0) || (s4_in == 4'd0);
    wire signed [15:0] prod     = zskip ? 16'sd0 : (w_deq * a8_s);
    wire        [31:0] prod_ext = {{16{prod[15]}}, prod};

    wire [16:0] lo_sum  = {1'b0, acc_in[15:0]} + {1'b0, prod_ext[15:0]};
    wire [15:0] hi_sum  = acc_in[31:16] + prod_ext[31:16] + {15'd0, lo_sum[16]};
    wire [31:0] raw_sum = {hi_sum, lo_sum[15:0]};

    wire pos_ovf = (!acc_in[31]) && (!prod_ext[31]) && raw_sum[31];
    wire neg_ovf = acc_in[31] && prod_ext[31] && (!raw_sum[31]);
    wire [31:0] clamped = pos_ovf ? 32'h7FFF_FFFF :
                          neg_ovf ? 32'h8000_0000 : raw_sum;

    assign acc_out  = zskip ? acc_in : clamped;
    assign sat_flag = (!zskip) && (pos_ovf || neg_ovf);
endmodule

module miter_w4a8_dequant_mac (
    input  wire [3:0]  w4_in,
    input  wire [3:0]  s4_in,
    input  wire [7:0]  a8_in,
    input  wire [31:0] acc_in,
    output wire        miter_fail
);
    wire [31:0] dut_acc;
    wire        dut_sat;

    w4a8_dequant_mac_comb dut (
        .w4_in    (w4_in),
        .s4_in    (s4_in),
        .a8_in    (a8_in),
        .acc_in   (acc_in),
        .acc_out  (dut_acc),
        .sat_flag (dut_sat)
    );

    // Independent 33-bit exact signed golden reference
    wire signed [32:0] g_w4  = {{29{w4_in[3]}}, w4_in};
    wire signed [32:0] g_s4  = {29'd0, s4_in};
    wire signed [32:0] g_a8  = {{25{a8_in[7]}}, a8_in};
    wire signed [32:0] g_acc = {acc_in[31], acc_in};
    wire signed [32:0] g_sum = g_acc + (g_w4 * g_s4 * g_a8);

    wire g_pos_ovf = (g_sum > 33'sd2147483647);
    wire g_neg_ovf = (g_sum < -33'sd2147483648);
    wire [31:0] g_out = g_pos_ovf ? 32'h7FFF_FFFF :
                        g_neg_ovf ? 32'h8000_0000 : g_sum[31:0];
    wire g_sat = g_pos_ovf || g_neg_ovf;

    wire zskip_ok = !((w4_in == 4'd0) || (s4_in == 4'd0)) || ((dut_acc == acc_in) && !dut_sat);
    wire exact_ok = (dut_acc == g_out) && (dut_sat == g_sat);

    assign miter_fail = ~(exact_ok & zskip_ok);
endmodule
