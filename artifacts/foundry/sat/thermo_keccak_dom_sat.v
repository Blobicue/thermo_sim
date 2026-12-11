// ============================================================================
// 24th Exhaustive Yosys SAT Proof: FIPS 202 DOM-Masked Keccak Chi & Bijectivity
// Proves across ALL Boolean share combinations & fresh masks:
//   1. 5-lane x 8-bit 2-share DOM chi reconstructs exact `a_i ^ ((~a_{i+1}) & a_{i+2})`.
//   2. 5-bit Keccak chi is strictly bijective (injective on 5-bit rows: chi(p)==chi(q) -> p==q).
// ============================================================================

module keccak_chi5_comb (
    input  wire [4:0] a,
    output wire [4:0] y
);
    assign y[0] = a[0] ^ ((~a[1]) & a[2]);
    assign y[1] = a[1] ^ ((~a[2]) & a[3]);
    assign y[2] = a[2] ^ ((~a[3]) & a[4]);
    assign y[3] = a[3] ^ ((~a[4]) & a[0]);
    assign y[4] = a[4] ^ ((~a[0]) & a[1]);
endmodule

module miter_keccak_dom_chi (
    input  wire [7:0] a0_0, input wire [7:0] a0_1, input wire [7:0] a0_2, input wire [7:0] a0_3, input wire [7:0] a0_4,
    input  wire [7:0] a1_0, input wire [7:0] a1_1, input wire [7:0] a1_2, input wire [7:0] a1_3, input wire [7:0] a1_4,
    input  wire [7:0] z0,   input wire [7:0] z1,   input wire [7:0] z2,   input wire [7:0] z3,   input wire [7:0] z4,
    input  wire [4:0] bij_p,
    input  wire [4:0] bij_q,
    output wire       miter_fail
);
    wire [7:0] x0 = a0_0 ^ a1_0;
    wire [7:0] x1 = a0_1 ^ a1_1;
    wire [7:0] x2 = a0_2 ^ a1_2;
    wire [7:0] x3 = a0_3 ^ a1_3;
    wire [7:0] x4 = a0_4 ^ a1_4;

    wire [7:0] g0 = x0 ^ ((~x1) & x2);
    wire [7:0] g1 = x1 ^ ((~x2) & x3);
    wire [7:0] g2 = x2 ^ ((~x3) & x4);
    wire [7:0] g3 = x3 ^ ((~x4) & x0);
    wire [7:0] g4 = x4 ^ ((~x0) & x1);

    wire [7:0] c0_0 = a0_0 ^ ((~a0_1) & a0_2) ^ (((~a0_1) & a1_2) ^ z0);
    wire [7:0] c1_0 = a1_0 ^ (a1_1 & a1_2)    ^ ((a1_1 & a0_2) ^ z0);
    wire [7:0] c0_1 = a0_1 ^ ((~a0_2) & a0_3) ^ (((~a0_2) & a1_3) ^ z1);
    wire [7:0] c1_1 = a1_1 ^ (a1_2 & a1_3)    ^ ((a1_2 & a0_3) ^ z1);
    wire [7:0] c0_2 = a0_2 ^ ((~a0_3) & a0_4) ^ (((~a0_3) & a1_4) ^ z2);
    wire [7:0] c1_2 = a1_2 ^ (a1_3 & a1_4)    ^ ((a1_3 & a0_4) ^ z2);
    wire [7:0] c0_3 = a0_3 ^ ((~a0_4) & a0_0) ^ (((~a0_4) & a1_0) ^ z3);
    wire [7:0] c1_3 = a1_3 ^ (a1_4 & a1_0)    ^ ((a1_4 & a0_0) ^ z3);
    wire [7:0] c0_4 = a0_4 ^ ((~a0_0) & a0_1) ^ (((~a0_0) & a1_1) ^ z4);
    wire [7:0] c1_4 = a1_4 ^ (a1_0 & a1_1)    ^ ((a1_0 & a0_1) ^ z4);

    wire dom_ok = ((c0_0 ^ c1_0) == g0) && ((c0_1 ^ c1_1) == g1) &&
                  ((c0_2 ^ c1_2) == g2) && ((c0_3 ^ c1_3) == g3) &&
                  ((c0_4 ^ c1_4) == g4);

    wire [4:0] yp, yq;
    keccak_chi5_comb u_p (.a(bij_p), .y(yp));
    keccak_chi5_comb u_q (.a(bij_q), .y(yq));
    wire bij_ok = (yp != yq) || (bij_p == bij_q);

    assign miter_fail = ~(dom_ok & bij_ok);
endmodule
