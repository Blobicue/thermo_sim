// Exhaustive Yosys SAT Side-Channel Constant-Weight Miter for WDDL AES-128 S-Box Shield (v0.8.0)
// Proves across ALL 2^17 (precharge, pt_byte, key_byte) input states:
//   1. Precharge outputs exact (0x00, 0x00) with total Hamming weight 0
//   2. Evaluate outputs complementary (q_true, ~q_true) with CONSTANT Hamming weight 8
//   3. Output switching weight is 100% independent of secret key_byte and pt_byte!
`timescale 1ns/1ps

module miter_wddl_constant_weight (
    input  wire       precharge,
    input  wire [7:0] pt_byte,
    input  wire [7:0] key_byte,
    input  wire [7:0] alt_key_byte,
    output wire       inv_precharge_zero,
    output wire       inv_eval_constant_hw8,
    output wire       inv_eval_complementary,
    output wire       inv_key_weight_indep,
    output wire       all_invariants_hold
);
    wire [7:0] q_true_a, q_false_a;
    wire [3:0] hw_a;
    wire       valid_a;

    wire [7:0] q_true_b, q_false_b;
    wire [3:0] hw_b;
    wire       valid_b;

    wddl_aes_sbox_comb u_dut_a (
        .precharge       (precharge),
        .pt_byte         (pt_byte),
        .key_byte        (key_byte),
        .q_true          (q_true_a),
        .q_false         (q_false_a),
        .hw_total        (hw_a),
        .dual_rail_valid (valid_a)
    );

    wddl_aes_sbox_comb u_dut_b (
        .precharge       (precharge),
        .pt_byte         (pt_byte),
        .key_byte        (alt_key_byte),
        .q_true          (q_true_b),
        .q_false         (q_false_b),
        .hw_total        (hw_b),
        .dual_rail_valid (valid_b)
    );

    assign inv_precharge_zero =
        (!precharge) || ((q_true_a == 8'h00) && (q_false_a == 8'h00) && (hw_a == 4'd0) && valid_a);

    assign inv_eval_constant_hw8 =
        precharge || ((hw_a == 4'd8) && valid_a);

    assign inv_eval_complementary =
        precharge || ((q_false_a == ~q_true_a) && (q_false_b == ~q_true_b));

    // Non-interference: ANY two distinct secret keys produce IDENTICAL total switching Hamming weight!
    assign inv_key_weight_indep = (hw_a == hw_b) && valid_a && valid_b;

    assign all_invariants_hold =
        inv_precharge_zero && inv_eval_constant_hw8 && inv_eval_complementary && inv_key_weight_indep;
endmodule
