`timescale 1ns/1ps
// Exhaustive 2^65 Yosys SAT Proof: ThermoCore 5-Stage Kogge-Stone 32-bit Add/Sub Unit
// Proves kogge_stone_addsub32_proven === (sub_mode ? (a - b) : (a + b)) for ALL (a, b, sub_mode).
module kogge_stone_addsub32_proven (
    input  wire [31:0] a,
    input  wire [31:0] b,
    input  wire        sub_mode,
    output wire [31:0] result
);
    wire [31:0] b_eff = sub_mode ? ~b : b;
    wire [31:0] ks_p0 = a ^ b_eff;
    wire [30:0] ks_g0 = a[30:0] & b_eff[30:0];

    wire [30:0] ks_g1 = ks_g0 | (ks_p0[30:0] & {ks_g0[29:0], 1'b0});
    wire [30:0] ks_p1 = ks_p0[30:0] & {ks_p0[29:0], 1'b1};
    wire [30:0] ks_g2 = ks_g1 | (ks_p1 & {ks_g1[28:0], 2'b0});
    wire [30:0] ks_p2 = ks_p1 & {ks_p1[28:0], 2'b11};
    wire [30:0] ks_g3 = ks_g2 | (ks_p2 & {ks_g2[26:0], 4'b0});
    wire [30:0] ks_p3 = ks_p2 & {ks_p2[26:0], 4'hF};
    wire [30:0] ks_g4 = ks_g3 | (ks_p3 & {ks_g3[22:0], 8'b0});
    wire [30:0] ks_p4 = ks_p3 & {ks_p3[22:0], 8'hFF};
    wire [30:0] ks_g5 = ks_g4 | (ks_p4 & {ks_g4[14:0], 16'b0});
    wire [30:0] ks_p5 = ks_p4 & {ks_p4[14:0], 16'hFFFF};

    wire [30:0] ks_carry_hi = ks_g5 | (ks_p5 & {31{sub_mode}});
    assign result = ks_p0 ^ {ks_carry_hi, sub_mode};
endmodule

module kogge_stone_addsub32_golden (
    input  wire [31:0] a,
    input  wire [31:0] b,
    input  wire        sub_mode,
    output wire [31:0] result
);
    assign result = sub_mode ? (a - b) : (a + b);
endmodule
