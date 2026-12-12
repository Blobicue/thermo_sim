`timescale 1ns/1ps
// ============================================================================
// SAT-28: Exhaustive Yosys SAT Proof for 2-Share DOM-indep NIST SP 800-232 Ascon S-Box
// Proves that for ALL 2^15 combinations of (x0[4:0], x1[4:0], z[4:0]),
// the recombined 2-share DOM Ascon S-box (pre-mix + DOM chi + post-mix) is
// algebraically identical to the unmasked NIST SP 800-232 Ascon 5-bit S-box.
// ============================================================================
module miter_ascon_dom_chi (
    input  wire [4:0] x0,
    input  wire [4:0] x1,
    input  wire [4:0] z,
    output wire       eq_ok
);
    // Unmasked secret input s = x0 ^ x1
    wire [4:0] s = x0 ^ x1;
    wire sp0 = s[0] ^ s[4];
    wire sp1 = s[1];
    wire sp2 = s[2] ^ s[1];
    wire sp3 = s[3];
    wire sp4 = s[4] ^ s[3];

    wire sq0 = sp0 ^ ((~sp1) & sp2);
    wire sq1 = sp1 ^ ((~sp2) & sp3);
    wire sq2 = sp2 ^ ((~sp3) & sp4);
    wire sq3 = sp3 ^ ((~sp4) & sp0);
    wire sq4 = sp4 ^ ((~sp0) & sp1);

    wire [4:0] ref_y = {sq4, sq3 ^ sq2, ~sq2, sq1 ^ sq0, sq0 ^ sq4};

    // 2-Share DOM Ascon S-box (exact algebraic structure of `ascon_dom_chi`)
    wire p0_0 = x0[0] ^ x0[4];
    wire p0_1 = x0[1];
    wire p0_2 = x0[2] ^ x0[1];
    wire p0_3 = x0[3];
    wire p0_4 = x0[4] ^ x0[3];

    wire p1_0 = x1[0] ^ x1[4];
    wire p1_1 = x1[1];
    wire p1_2 = x1[2] ^ x1[1];
    wire p1_3 = x1[3];
    wire p1_4 = x1[4] ^ x1[3];

    wire q0_0 = p0_0 ^ ((~p0_1) & p0_2) ^ (((~p0_1) & p1_2) ^ z[0]);
    wire q1_0 = p1_0 ^ (p1_1    & p1_2) ^ ((p1_1    & p0_2) ^ z[0]);

    wire q0_1 = p0_1 ^ ((~p0_2) & p0_3) ^ (((~p0_2) & p1_3) ^ z[1]);
    wire q1_1 = p1_1 ^ (p1_2    & p1_3) ^ ((p1_2    & p0_3) ^ z[1]);

    wire q0_2 = p0_2 ^ ((~p0_3) & p0_4) ^ (((~p0_3) & p1_4) ^ z[2]);
    wire q1_2 = p1_2 ^ (p1_3    & p1_4) ^ ((p1_3    & p0_4) ^ z[2]);

    wire q0_3 = p0_3 ^ ((~p0_4) & p0_0) ^ (((~p0_4) & p1_0) ^ z[3]);
    wire q1_3 = p1_3 ^ (p1_4    & p1_0) ^ ((p1_4    & p0_0) ^ z[3]);

    wire q0_4 = p0_4 ^ ((~p0_0) & p0_1) ^ (((~p0_0) & p1_1) ^ z[4]);
    wire q1_4 = p1_4 ^ (p1_0    & p1_1) ^ ((p1_0    & p0_1) ^ z[4]);

    wire [4:0] c0 = {q0_4, q0_3 ^ q0_2, ~q0_2, q0_1 ^ q0_0, q0_0 ^ q0_4};
    wire [4:0] c1 = {q1_4, q1_3 ^ q1_2,  q1_2, q1_1 ^ q1_0, q1_0 ^ q1_4};

    assign eq_ok = ((c0 ^ c1) == ref_y);
endmodule
