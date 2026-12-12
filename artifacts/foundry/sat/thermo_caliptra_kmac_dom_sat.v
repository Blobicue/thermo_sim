// ============================================================================
// 31st Exhaustive Yosys SAT Equivalence Miter (`miter_caliptra_kmac_dom_keccak`)
// Proves across ALL 2^128 input/share/mask/RC combinations for 8-bit lanes:
//   (c0_k ^ c1_k) === unmasked_theta_chi_iota(a0 ^ a1, rc)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module miter_caliptra_kmac_dom_keccak (
    input  wire [7:0] a0_0, input wire [7:0] a0_1, input wire [7:0] a0_2, input wire [7:0] a0_3, input wire [7:0] a0_4,
    input  wire [7:0] a1_0, input wire [7:0] a1_1, input wire [7:0] a1_2, input wire [7:0] a1_3, input wire [7:0] a1_4,
    input  wire [7:0] z0,   input wire [7:0] z1,   input wire [7:0] z2,   input wire [7:0] z3,   input wire [7:0] z4,
    input  wire [7:0] rc,
    output wire       eq_ok
);
    // Masked Theta per share
    wire [7:0] t0_0 = a0_0 ^ a0_4 ^ {a0_1[6:0], a0_1[7]};
    wire [7:0] t0_1 = a0_1 ^ a0_0 ^ {a0_2[6:0], a0_2[7]};
    wire [7:0] t0_2 = a0_2 ^ a0_1 ^ {a0_3[6:0], a0_3[7]};
    wire [7:0] t0_3 = a0_3 ^ a0_2 ^ {a0_4[6:0], a0_4[7]};
    wire [7:0] t0_4 = a0_4 ^ a0_3 ^ {a0_0[6:0], a0_0[7]};

    wire [7:0] t1_0 = a1_0 ^ a1_4 ^ {a1_1[6:0], a1_1[7]};
    wire [7:0] t1_1 = a1_1 ^ a1_0 ^ {a1_2[6:0], a1_2[7]};
    wire [7:0] t1_2 = a1_2 ^ a1_1 ^ {a1_3[6:0], a1_3[7]};
    wire [7:0] t1_3 = a1_3 ^ a1_2 ^ {a1_4[6:0], a1_4[7]};
    wire [7:0] t1_4 = a1_4 ^ a1_3 ^ {a1_0[6:0], a1_0[7]};

    // Masked DOM Chi + share-0-only Iota
    wire [7:0] c0_0 = (t0_0 ^ ((~t0_1) & t0_2) ^ (((~t0_1) & t1_2) ^ z0)) ^ rc;
    wire [7:0] c1_0 =  t1_0 ^ (t1_1 & t1_2) ^ ((t1_1 & t0_2) ^ z0);
    wire [7:0] c0_1 =  t0_1 ^ ((~t0_2) & t0_3) ^ (((~t0_2) & t1_3) ^ z1);
    wire [7:0] c1_1 =  t1_1 ^ (t1_2 & t1_3) ^ ((t1_2 & t0_3) ^ z1);
    wire [7:0] c0_2 =  t0_2 ^ ((~t0_3) & t0_4) ^ (((~t0_3) & t1_4) ^ z2);
    wire [7:0] c1_2 =  t1_2 ^ (t1_3 & t1_4) ^ ((t1_3 & t0_4) ^ z2);
    wire [7:0] c0_3 =  t0_3 ^ ((~t0_4) & t0_0) ^ (((~t0_4) & t1_0) ^ z3);
    wire [7:0] c1_3 =  t1_3 ^ (t1_4 & t1_0) ^ ((t1_4 & t0_0) ^ z3);
    wire [7:0] c0_4 =  t0_4 ^ ((~t0_0) & t0_1) ^ (((~t0_0) & t1_1) ^ z4);
    wire [7:0] c1_4 =  t1_4 ^ (t1_0 & t1_1) ^ ((t1_0 & t0_1) ^ z4);

    // Golden unmasked reference
    wire [7:0] r0, r1, r2, r3, r4;
    caliptra_kmac_unmasked_keccak u_ref (
        .s0(a0_0 ^ a1_0), .s1(a0_1 ^ a1_1), .s2(a0_2 ^ a1_2),
        .s3(a0_3 ^ a1_3), .s4(a0_4 ^ a1_4), .rc(rc),
        .o0(r0), .o1(r1), .o2(r2), .o3(r3), .o4(r4)
    );

    assign eq_ok = ((c0_0 ^ c1_0) == r0) &
                   ((c0_1 ^ c1_1) == r1) &
                   ((c0_2 ^ c1_2) == r2) &
                   ((c0_3 ^ c1_3) == r3) &
                   ((c0_4 ^ c1_4) == r4);
endmodule
