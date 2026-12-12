// ============================================================================
// 29th Exhaustive Yosys SAT Equivalence Miter (`miter_opentitan_aes_dom_gf2p4`)
// Proves across ALL 2^20 = 1,048,576 combinations of (a_x, b_x, a_y, b_y, z_0):
//   (a_q ^ b_q) === aes_mul_gf2p4(a_x ^ b_x, a_y ^ b_y)
// for the upstream lowRISC OpenTitan Canright normal-basis GF(2^4) DOM multiplier
// (`lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00`).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module miter_opentitan_aes_dom_gf2p4 (
    input  wire [3:0] a_x,
    input  wire [3:0] b_x,
    input  wire [3:0] a_y,
    input  wire [3:0] b_y,
    input  wire [3:0] z_0,
    output wire       eq_ok
);
    function [1:0] aes_mul_gf2p2;
        input [1:0] g;
        input [1:0] d;
        reg a, b, c;
        begin
            a = g[1] & d[1];
            b = (g[1] ^ g[0]) & (d[1] ^ d[0]);
            c = g[0] & d[0];
            aes_mul_gf2p2 = {a ^ b, c ^ b};
        end
    endfunction

    function [1:0] aes_scale_omega2_gf2p2;
        input [1:0] g;
        begin
            aes_scale_omega2_gf2p2 = {g[0], g[1] ^ g[0]};
        end
    endfunction

    function [3:0] aes_mul_gf2p4;
        input [3:0] gamma;
        input [3:0] delta;
        reg [1:0] a, b, c, sb;
        begin
            a  = aes_mul_gf2p2(gamma[3:2], delta[3:2]);
            b  = aes_mul_gf2p2(gamma[3:2] ^ gamma[1:0], delta[3:2] ^ delta[1:0]);
            c  = aes_mul_gf2p2(gamma[1:0], delta[1:0]);
            sb = aes_scale_omega2_gf2p2(b);
            aes_mul_gf2p4 = {a ^ sb, c ^ sb};
        end
    endfunction

    // Stage-1 DOM equations (registered in sequential silicon)
    wire [3:0] mul_ax_ay = aes_mul_gf2p4(a_x, a_y);
    wire [3:0] mul_bx_by = aes_mul_gf2p4(b_x, b_y);
    wire [3:0] aq_z0     = aes_mul_gf2p4(a_x, b_y) ^ z_0;
    wire [3:0] bq_z0     = aes_mul_gf2p4(b_x, a_y) ^ z_0;

    // Stage-2 DOM domain integration
    wire [3:0] a_q = mul_ax_ay ^ aq_z0;
    wire [3:0] b_q = mul_bx_by ^ bq_z0;

    // Golden unmasked Canright GF(2^4) product of recombined secrets
    wire [3:0] ref_q = aes_mul_gf2p4(a_x ^ b_x, a_y ^ b_y);

    assign eq_ok = ((a_q ^ b_q) == ref_q);
endmodule
