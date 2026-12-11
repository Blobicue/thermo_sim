// ============================================================================
// SAT-24: Exhaustive Yosys SAT Proof for 1.58-Bit Ternary CNTFET/ZVS MAC + AD_BAL-Full
// Module : miter_ternary_zvs_mac
// Command: yosys -p "read_verilog artifacts/foundry/sat/thermo_ternary_zvs_sat.v;
//                    prep -top miter_ternary_zvs_mac;
//                    sat -verify -prove trigger 0 -show-inputs -show-outputs"
// Proves across ALL 2^43 (w_pos, w_neg, a8, acc) input states:
//   (1) Exact saturating INT32 balanced-ternary MAC (including -1 * -128 = +128)
//   (2) Zero-weight pass-through (w=0 -> acc_out == acc_in, sat_flag == 0)
//   (3) Sign symmetry: mac(-w, a, acc) == mac(w, -a, acc) for a != -128
//   (4) AD_BAL-Full constant rail weight == 10 (strictly independent of secret w and a8!)
// ============================================================================
`timescale 1ns/1ps

module ternary_zvs_mac_comb (
    input  wire        ad_bal_mode,
    input  wire        w_pos,
    input  wire        w_neg,
    input  wire [7:0]  a8_in,
    input  wire [31:0] acc_in,
    output wire [31:0] acc_out,
    output wire        sat_flag,
    output wire [4:0]  rail_weight
);
    wire is_pos  = w_pos && (!w_neg);
    wire is_neg  = (!w_pos) && w_neg;
    wire is_zero = !(is_pos || is_neg);

    wire signed [8:0] a9_pos = {a8_in[7], a8_in};
    wire signed [8:0] a9_neg = -a9_pos;
    wire signed [8:0] prod_9 = is_pos ? a9_pos : (is_neg ? a9_neg : 9'sd0);

    wire signed [32:0] acc_ext  = {acc_in[31], acc_in};
    wire signed [32:0] prod_ext = {{24{prod_9[8]}}, prod_9};
    wire signed [32:0] sum_33   = acc_ext + prod_ext;

    wire pos_ovf = (!sum_33[32]) && sum_33[31];
    wire neg_ovf = sum_33[32] && (!sum_33[31]);
    wire [31:0] clamped = pos_ovf ? 32'h7FFF_FFFF :
                          neg_ovf ? 32'h8000_0000 : sum_33[31:0];

    assign acc_out  = is_zero ? acc_in : clamped;
    assign sat_flag = (!is_zero) && (pos_ovf || neg_ovf);

    wire w_bal_pos = is_neg || is_zero;
    wire w_bal_neg = is_pos || is_zero;
    wire [3:0] w_quad = ad_bal_mode
        ? {is_pos, is_neg, w_bal_pos, w_bal_neg}
        : (is_zero ? 4'b0000 : {is_pos, is_neg, 2'b00});
    wire [7:0] a_pos = ad_bal_mode ? a8_in : (is_zero ? 8'd0 : a8_in);
    wire [7:0] a_neg = ad_bal_mode ? (~a8_in) : 8'd0;

    assign rail_weight =
        {4'd0, w_quad[0]} + {4'd0, w_quad[1]} + {4'd0, w_quad[2]} + {4'd0, w_quad[3]} +
        {4'd0, a_pos[0]} + {4'd0, a_pos[1]} + {4'd0, a_pos[2]} + {4'd0, a_pos[3]} +
        {4'd0, a_pos[4]} + {4'd0, a_pos[5]} + {4'd0, a_pos[6]} + {4'd0, a_pos[7]} +
        {4'd0, a_neg[0]} + {4'd0, a_neg[1]} + {4'd0, a_neg[2]} + {4'd0, a_neg[3]} +
        {4'd0, a_neg[4]} + {4'd0, a_neg[5]} + {4'd0, a_neg[6]} + {4'd0, a_neg[7]};
endmodule

module miter_ternary_zvs_mac (
    input  wire        w_pos,
    input  wire        w_neg,
    input  wire [7:0]  a8_in,
    input  wire [31:0] acc_in,
    output wire        trigger
);
    wire [31:0] dut_acc_bal, dut_acc_sp;
    wire        dut_sat_bal, dut_sat_sp;
    wire [4:0]  rw_bal, rw_sp;

    // 1. AD_BAL-Full and Sparse-Gated must compute identical arithmetic results
    ternary_zvs_mac_comb u_bal (
        .ad_bal_mode(1'b1), .w_pos(w_pos), .w_neg(w_neg),
        .a8_in(a8_in), .acc_in(acc_in),
        .acc_out(dut_acc_bal), .sat_flag(dut_sat_bal), .rail_weight(rw_bal)
    );
    ternary_zvs_mac_comb u_sp (
        .ad_bal_mode(1'b0), .w_pos(w_pos), .w_neg(w_neg),
        .a8_in(a8_in), .acc_in(acc_in),
        .acc_out(dut_acc_sp), .sat_flag(dut_sat_sp), .rail_weight(rw_sp)
    );

    // 2. Independent golden 34-bit signed arithmetic specification
    wire signed [33:0] g_acc = {{2{acc_in[31]}}, acc_in};
    wire signed [33:0] g_a   = {{26{a8_in[7]}}, a8_in};
    wire signed [33:0] g_sum = (w_pos && !w_neg) ? (g_acc + g_a) :
                               ((!w_pos && w_neg) ? (g_acc - g_a) : g_acc);
    wire g_pos_ovf = (g_sum > 34'sd2147483647);
    wire g_neg_ovf = (g_sum < -34'sd2147483648);
    wire [31:0] g_acc_out = g_pos_ovf ? 32'h7FFF_FFFF :
                            g_neg_ovf ? 32'h8000_0000 : g_sum[31:0];
    wire g_sat_flag = g_pos_ovf || g_neg_ovf;

    // 3. Sign symmetry check: mac(-w, a, acc) == mac(w, -a, acc) for all a8_in != -128
    wire [31:0] sym_neg_w_acc, sym_neg_a_acc;
    wire        sym_s1, sym_s2;
    wire [4:0]  sym_rw1, sym_rw2;
    wire [7:0]  neg_a8 = (~a8_in) + 8'd1;
    ternary_zvs_mac_comb u_neg_w (
        .ad_bal_mode(1'b1), .w_pos(w_neg), .w_neg(w_pos),
        .a8_in(a8_in), .acc_in(acc_in),
        .acc_out(sym_neg_w_acc), .sat_flag(sym_s1), .rail_weight(sym_rw1)
    );
    ternary_zvs_mac_comb u_neg_a (
        .ad_bal_mode(1'b1), .w_pos(w_pos), .w_neg(w_neg),
        .a8_in(neg_a8), .acc_in(acc_in),
        .acc_out(sym_neg_a_acc), .sat_flag(sym_s2), .rail_weight(sym_rw2)
    );

    wire err_mode_eq = (dut_acc_bal !== dut_acc_sp) || (dut_sat_bal !== dut_sat_sp);
    wire err_golden  = (dut_acc_bal !== g_acc_out) || (dut_sat_bal !== g_sat_flag);
    wire err_zero    = (w_pos == w_neg) && ((dut_acc_bal !== acc_in) || dut_sat_bal || (rw_sp !== 5'd0));
    wire err_sym     = (a8_in != 8'h80) && ((sym_neg_w_acc !== sym_neg_a_acc) || (sym_s1 !== sym_s2));
    // Security Invariant: AD_BAL-Full rail weight MUST equal 10 for EVERY (w_pos, w_neg, a8)!
    wire err_adbal   = (rw_bal !== 5'd10) || (sym_rw1 !== 5'd10) || (sym_rw2 !== 5'd10);

    assign trigger = err_mode_eq || err_golden || err_zero || err_sym || err_adbal;
endmodule
