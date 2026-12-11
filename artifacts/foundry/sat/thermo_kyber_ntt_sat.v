// 14th Exhaustive Yosys SAT Formal Proof: FIPS 203 ML-KEM NTT Butterfly & Barrett (v1.5.0)
// Exhaustively proves across ALL (a, t) in [0, 3328]^2 and ALL x in [0, 16383]:
//   1. Constant-time butterfly outputs u_add, v_sub strictly lie in [0, 3328]
//   2. Cooley-Tukey sum conservation: mod_add(u_add, v_sub) === mod_add(a, a) (2a mod 3329)
//   3. Cooley-Tukey diff conservation / bijectivity: mod_sub(u_add, v_sub) === mod_add(t, t) (2t mod 3329)
//   4. Constant-time 14-bit Barrett reduction matches exact x mod 3329 across ALL 2^14 inputs
`timescale 1ns/1ps

// Constant-time 14-bit Barrett reduction: exact x % 3329 for all x in [0, 16383]
module kyber_barrett_reduce14_comb (
    input  wire [13:0] x,
    output wire [11:0] r_mod_q
);
    /* verilator lint_off UNUSEDSIGNAL */
    wire [29:0] mul_barrett = {16'd0, x} * 30'd20158;
    wire [3:0]  q_hat = mul_barrett[29:26];
    wire [15:0] q_mul = {12'd0, q_hat} * 16'd3329;
    wire [15:0] rem_0 = {2'd0, x} - q_mul;
    wire [15:0] rem_1 = (rem_0 >= 16'd3329) ? (rem_0 - 16'd3329) : rem_0;
    assign r_mod_q = rem_1[11:0];
    /* verilator lint_on UNUSEDSIGNAL */
endmodule

module miter_kyber_butterfly_ct (
    input  wire [11:0] a,
    input  wire [11:0] t,
    input  wire [13:0] x_barrett,
    output wire        inv_range_safe,
    output wire        inv_butterfly_sum_2a,
    output wire        inv_butterfly_diff_2t,
    output wire        inv_barrett14_exact,
    output wire        all_invariants_hold
);
    wire in_domain = (a < 12'd3329) && (t < 12'd3329);

    wire [11:0] u_add, v_sub;
    kyber_mod_add_sub_comb u_bfly (
        .a(a), .t(t), .u_add(u_add), .v_sub(v_sub)
    );

    // Check conservation laws: (u + v) mod q == (a + a) mod q, (u - v) mod q == (t + t) mod q
    wire [11:0] uv_sum, uv_diff;
    kyber_mod_add_sub_comb u_check_uv (
        .a(u_add), .t(v_sub), .u_add(uv_sum), .v_sub(uv_diff)
    );
    wire [11:0] two_a, _unused_a;
    kyber_mod_add_sub_comb u_two_a (
        .a(a), .t(a), .u_add(two_a), .v_sub(_unused_a)
    );
    wire [11:0] two_t, _unused_t;
    kyber_mod_add_sub_comb u_two_t (
        .a(t), .t(t), .u_add(two_t), .v_sub(_unused_t)
    );

    // Exact 14-bit mod 3329 golden specification via 4-range subtraction (0..16383 < 5*3329=16645)
    /* verilator lint_off UNUSEDSIGNAL */
    wire [13:0] gold_mod14 =
        (x_barrett >= 14'd13316) ? (x_barrett - 14'd13316) :
        (x_barrett >= 14'd9987)  ? (x_barrett - 14'd9987)  :
        (x_barrett >= 14'd6658)  ? (x_barrett - 14'd6658)  :
        (x_barrett >= 14'd3329)  ? (x_barrett - 14'd3329)  : x_barrett;
    wire [11:0] barrett_out;
    kyber_barrett_reduce14_comb u_barrett (
        .x(x_barrett), .r_mod_q(barrett_out)
    );
    assign inv_range_safe = (!in_domain) || ((u_add < 12'd3329) && (v_sub < 12'd3329));
    assign inv_butterfly_sum_2a = (!in_domain) || ((uv_sum == two_a) && (_unused_a == 12'd0));
    assign inv_butterfly_diff_2t = (!in_domain) || ((uv_diff == two_t) && (_unused_t == 12'd0));
    assign inv_barrett14_exact = (barrett_out == gold_mod14[11:0]);
    /* verilator lint_on UNUSEDSIGNAL */
    assign all_invariants_hold =
        inv_range_safe && inv_butterfly_sum_2a && inv_butterfly_diff_2t && inv_barrett14_exact;
endmodule
