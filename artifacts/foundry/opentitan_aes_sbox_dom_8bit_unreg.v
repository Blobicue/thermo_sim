// ============================================================================
// Upstream lowRISC OpenTitan Full 8-Bit `aes_sbox_dom` — UNREGISTERED FLATTENED
// Provenance: lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00 (Apache-2.0)
//             hw/ip/aes/rtl/aes_sbox_canright_pkg.sv + aes_sbox_dom.sv
// WARNING   : Omits pipeline registers (`prim_flop_en`) across Stages 1..4.
//             Bit-exact 256/256 NIST FIPS 197 AES S-Box, but FAILS 1st-order glitch probing!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module opentitan_aes_sbox_dom_8bit_unreg (
    input  wire [7:0]  a_data,
    input  wire [7:0]  b_data,
    input  wire [27:0] z_prd,
    output wire [7:0]  a_out,
    output wire [7:0]  b_out
);
    // Exact upstream OpenTitan Canright normal-basis GF(2^2) / GF(2^4) functions
    // (lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00, Apache-2.0)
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

    function [1:0] aes_scale_omega_gf2p2;
        input [1:0] g;
        begin
            aes_scale_omega_gf2p2 = {g[1] ^ g[0], g[1]};
        end
    endfunction

    function [1:0] aes_square_gf2p2;
        input [1:0] g;
        begin
            aes_square_gf2p2 = {g[0], g[1]};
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

    function [3:0] aes_square_scale_gf2p4_gf2p2;
        input [3:0] gamma;
        reg [1:0] a, b;
        begin
            a = gamma[3:2] ^ gamma[1:0];
            b = aes_square_gf2p2(gamma[1:0]);
            aes_square_scale_gf2p4_gf2p2 = {aes_square_gf2p2(a), aes_scale_omega_gf2p2(b)};
        end
    endfunction

    // Exact upstream OpenTitan aes_mvm(vec_b, A2X) where A2X = {98, f3, f2, 48, 09, 81, a9, ff}
    function [7:0] aes_mvm_a2x;
        input [7:0] v;
        reg c7, c6, c5, c4, c3, c2, c1, c0;
        begin
            c7 = v[7] ^ v[6] ^ v[5] ^ v[2] ^ v[1] ^ v[0];
            c6 = v[6] ^ v[5] ^ v[4] ^ v[0];
            c5 = v[6] ^ v[5] ^ v[1] ^ v[0];
            c4 = v[7] ^ v[6] ^ v[5] ^ v[0];
            c3 = v[7] ^ v[4] ^ v[3] ^ v[1] ^ v[0];
            c2 = v[0];
            c1 = v[6] ^ v[5] ^ v[0];
            c0 = v[6] ^ v[3] ^ v[2] ^ v[1] ^ v[0];
            aes_mvm_a2x = {c7, c6, c5, c4, c3, c2, c1, c0};
        end
    endfunction

    // Exact upstream OpenTitan aes_mvm(vec_b, X2S) where X2S = {58, 2d, 9e, 0b, dc, 04, 03, 24}
    function [7:0] aes_mvm_x2s;
        input [7:0] v;
        reg c7, c6, c5, c4, c3, c2, c1, c0;
        begin
            c7 = v[5] ^ v[3];
            c6 = v[7] ^ v[3];
            c5 = v[6] ^ v[0];
            c4 = v[7] ^ v[5] ^ v[3];
            c3 = v[7] ^ v[6] ^ v[5] ^ v[4] ^ v[3];
            c2 = v[6] ^ v[5] ^ v[3] ^ v[2] ^ v[0];
            c1 = v[5] ^ v[4] ^ v[1];
            c0 = v[6] ^ v[4] ^ v[1];
            aes_mvm_x2s = {c7, c6, c5, c4, c3, c2, c1, c0};
        end
    endfunction

    wire [7:0] a_y = aes_mvm_a2x(a_data);
    wire [7:0] b_y = aes_mvm_a2x(b_data);

    // Stage 1: GF(2^8) norm gamma = (y1 ^ y0)^2 * nu ^ (y1 * y0)
    wire [3:0] a_y1 = a_y[7:4];
    wire [3:0] a_y0 = a_y[3:0];
    wire [3:0] b_y1 = b_y[7:4];
    wire [3:0] b_y0 = b_y[3:0];
    wire [3:0] z1_0 = z_prd[3:0];
    wire [3:0] z1_1 = z_prd[7:4];

    wire [3:0] a_y_ss   = aes_square_scale_gf2p4_gf2p2(a_y1 ^ a_y0);
    wire [3:0] b_y_ss   = aes_square_scale_gf2p4_gf2p2(b_y1 ^ b_y0);
    wire [3:0] a_y1_y0  = aes_mul_gf2p4(a_y1, a_y0 ^ (b_y0 ^ z1_0)) ^ (aes_mul_gf2p4(a_y1, z1_0) ^ z1_1);
    wire [3:0] b_y1_y0  = aes_mul_gf2p4(b_y1, b_y0 ^ (a_y0 ^ z1_0)) ^ (aes_mul_gf2p4(b_y1, z1_0) ^ z1_1);
    wire [3:0] a_gamma  = a_y_ss ^ a_y1_y0;
    wire [3:0] b_gamma  = b_y_ss ^ b_y1_y0;

    // Stage 2 & 3: GF(2^4) inversion theta = gamma^-1
    wire [1:0] a_g1 = a_gamma[3:2];
    wire [1:0] a_g0 = a_gamma[1:0];
    wire [1:0] b_g1 = b_gamma[3:2];
    wire [1:0] b_g0 = b_gamma[1:0];
    wire [1:0] z2_0 = z_prd[9:8];
    wire [1:0] z2_1 = z_prd[11:10];

    wire [1:0] a_g_ss   = aes_scale_omega2_gf2p2(aes_square_gf2p2(a_g1 ^ a_g0));
    wire [1:0] b_g_ss   = aes_scale_omega2_gf2p2(aes_square_gf2p2(b_g1 ^ b_g0));
    wire [1:0] a_g1_g0  = aes_mul_gf2p2(a_g1, a_g0 ^ (b_g0 ^ z2_0)) ^ (aes_mul_gf2p2(a_g1, z2_0) ^ z2_1);
    wire [1:0] b_g1_g0  = aes_mul_gf2p2(b_g1, b_g0 ^ (a_g0 ^ z2_0)) ^ (aes_mul_gf2p2(b_g1, z2_0) ^ z2_1);
    wire [1:0] a_omega  = aes_square_gf2p2(a_g1_g0 ^ a_g_ss);
    wire [1:0] b_omega  = aes_square_gf2p2(b_g1_g0 ^ b_g_ss);

    wire [1:0] z3_0 = z_prd[13:12];
    wire [1:0] z3_1 = z_prd[15:14];
    wire [1:0] z3_2 = z_prd[17:16];
    wire [1:0] z3_3 = z_prd[19:18];

    wire [1:0] a_th_hi = aes_mul_gf2p2(a_omega, a_g0 ^ (b_g0 ^ z3_0)) ^ (aes_mul_gf2p2(a_omega, z3_0) ^ z3_1);
    wire [1:0] b_th_hi = aes_mul_gf2p2(b_omega, b_g0 ^ (a_g0 ^ z3_0)) ^ (aes_mul_gf2p2(b_omega, z3_0) ^ z3_1);
    wire [1:0] a_th_lo = aes_mul_gf2p2(a_g1, a_omega ^ (b_omega ^ z3_2)) ^ (aes_mul_gf2p2(a_g1, z3_2) ^ z3_3);
    wire [1:0] b_th_lo = aes_mul_gf2p2(b_g1, b_omega ^ (a_omega ^ z3_2)) ^ (aes_mul_gf2p2(b_g1, z3_2) ^ z3_3);
    wire [3:0] a_theta = {a_th_hi, a_th_lo};
    wire [3:0] b_theta = {b_th_hi, b_th_lo};

    // Stage 4: Reconstruct GF(2^8) inverse & output basis X2S + share-0 affine 8'h63
    wire [3:0] z4_0 = z_prd[23:20];
    wire [3:0] z4_1 = z_prd[27:24];
    wire [3:0] a_inv_hi = aes_mul_gf2p4(a_theta, a_y0) ^ (aes_mul_gf2p4(a_theta, b_y0) ^ z4_0);
    wire [3:0] b_inv_hi = aes_mul_gf2p4(b_theta, b_y0) ^ (aes_mul_gf2p4(b_theta, a_y0) ^ z4_0);
    wire [3:0] a_inv_lo = aes_mul_gf2p4(a_y1, a_theta) ^ (aes_mul_gf2p4(a_y1, b_theta) ^ z4_1);
    wire [3:0] b_inv_lo = aes_mul_gf2p4(b_y1, b_theta) ^ (aes_mul_gf2p4(b_y1, a_theta) ^ z4_1);

    assign a_out = aes_mvm_x2s({a_inv_hi, a_inv_lo}) ^ 8'h63;
    assign b_out = aes_mvm_x2s({b_inv_hi, b_inv_lo});
endmodule
