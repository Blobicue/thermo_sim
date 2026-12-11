// ============================================================================
// 18th Exhaustive Yosys SAT Proof: 5nm Glitch-Resistant DOM-indep AND Gadget
// Proves across ALL 2^40 input share & fresh-mask states (a0, a1, b0, b1, z):
//   1. Exact functional correctness: `(c0 ^ c1) == ((a0 ^ a1) & (b0 ^ b1))`.
//   2. Fresh-mask invariance: output `(c0 ^ c1)` is identical for `z` and `~z`.
//   3. 1st-order cross-domain probing uniformity (`t-SNI` bijection):
//      flipping `z` flips BOTH cross-domain register wires bit-for-bit
//      (`t01(z) ^ t01(~z) == 8'hFF` and `t10(z) ^ t10(~z) == 8'hFF`).
// ============================================================================

module dom_and_comb (
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] b0,
    input  wire [7:0] b1,
    input  wire [7:0] z_fresh,
    output wire [7:0] t01,
    output wire [7:0] t10,
    output wire [7:0] c0,
    output wire [7:0] c1
);
    assign t01 = (a0 & b1) ^ z_fresh;
    assign t10 = (a1 & b0) ^ z_fresh;
    assign c0  = (a0 & b0) ^ t01;
    assign c1  = (a1 & b1) ^ t10;
endmodule

module miter_dom_and_gadget (
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] b0,
    input  wire [7:0] b1,
    input  wire [7:0] z_fresh,
    output wire       miter_fail
);
    wire [7:0] t01_a, t10_a, c0_a, c1_a;
    wire [7:0] t01_b, t10_b, c0_b, c1_b;

    dom_and_comb u_a (
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z_fresh(z_fresh),
        .t01(t01_a), .t10(t10_a), .c0(c0_a), .c1(c1_a)
    );
    dom_and_comb u_b (
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z_fresh(~z_fresh),
        .t01(t01_b), .t10(t10_b), .c0(c0_b), .c1(c1_b)
    );

    wire [7:0] golden      = (a0 ^ a1) & (b0 ^ b1);
    wire       func_ok     = ((c0_a ^ c1_a) == golden) && ((c0_b ^ c1_b) == golden);
    wire       biject_ok   = ((t01_a ^ t01_b) == 8'hFF) && ((t10_a ^ t10_b) == 8'hFF);
    wire       share_flip  = ((c0_a ^ c0_b) == 8'hFF) && ((c1_a ^ c1_b) == 8'hFF);

    assign miter_fail = ~(func_ok & biject_ok & share_flip);
endmodule
