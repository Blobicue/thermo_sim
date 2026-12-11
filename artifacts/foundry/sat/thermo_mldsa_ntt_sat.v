// ============================================================================
// 25th Exhaustive Yosys SAT Proof: FIPS 204 ML-DSA (q = 8380417) Butterfly & Solinas
// Proves across ALL (u, t) in [0, 8380416]^2 and ALL 25-bit x in [0, 33554431]:
//   1. Butterfly outputs strictly lie in [0, 8380416].
//   2. Cooley-Tukey sum & diff conservation: (u'+v') mod q == 2u mod q, (u'-v') mod q == 2t mod q.
//   3. Zero-multiplier 25-bit Solinas fold (`2^23 == 2^13 - 1`) matches exact `x mod 8380417`!
// ============================================================================

module mldsa_solinas_reduce25_comb (
    input  wire [24:0] x,
    output wire [22:0] r_mod_q
);
    localparam [23:0] Q24 = 24'd8380417;
    wire [1:0]  hi = x[24:23];
    wire [22:0] lo = x[22:0];
    /* verilator lint_off UNUSEDSIGNAL */
    wire [23:0] folded = {1'b0, lo} + {9'd0, hi, 13'd0} - {22'd0, hi};
    wire [23:0] red    = (folded >= Q24) ? (folded - Q24) : folded;
    assign r_mod_q = red[22:0];
    /* verilator lint_on UNUSEDSIGNAL */
endmodule

module miter_mldsa_ntt_butterfly (
    input  wire [22:0] u,
    input  wire [22:0] t,
    input  wire [24:0] x_solinas,
    output wire        miter_fail
);
    localparam [22:0] Q23 = 23'd8380417;
    wire in_domain = (u < Q23) && (t < Q23);

    wire [22:0] u_add, v_sub;
    mldsa_mod_add_sub_comb u_bfly (.u(u), .t(t), .u_add(u_add), .v_sub(v_sub));

    wire [22:0] uv_sum, uv_diff;
    mldsa_mod_add_sub_comb u_chk (.u(u_add), .t(v_sub), .u_add(uv_sum), .v_sub(uv_diff));

    wire [22:0] two_u, zero_u;
    mldsa_mod_add_sub_comb u_2u (.u(u), .t(u), .u_add(two_u), .v_sub(zero_u));

    wire [22:0] two_t, zero_t;
    mldsa_mod_add_sub_comb u_2t (.u(t), .t(t), .u_add(two_t), .v_sub(zero_t));

    /* verilator lint_off UNUSEDSIGNAL */
    // Exact 25-bit mod 8380417 golden reference (x < 2^25 = 33554432 < 4*q + 32764 < 5*q)
    wire [24:0] gold_mod =
        (x_solinas >= 25'd33521668) ? (x_solinas - 25'd33521668) :
        (x_solinas >= 25'd25141251) ? (x_solinas - 25'd25141251) :
        (x_solinas >= 25'd16760834) ? (x_solinas - 25'd16760834) :
        (x_solinas >= 25'd8380417)  ? (x_solinas - 25'd8380417)  : x_solinas;

    wire [22:0] solinas_out;
    mldsa_solinas_reduce25_comb u_sol (.x(x_solinas), .r_mod_q(solinas_out));

    wire range_ok = (!in_domain) || ((u_add < Q23) && (v_sub < Q23));
    wire sum_ok   = (!in_domain) || ((uv_sum == two_u) && (zero_u == 23'd0));
    wire diff_ok  = (!in_domain) || ((uv_diff == two_t) && (zero_t == 23'd0));
    wire sol_ok   = (solinas_out == gold_mod[22:0]);
    /* verilator lint_on UNUSEDSIGNAL */

    assign miter_fail = ~(range_ok & sum_ok & diff_ok & sol_ok);
endmodule
