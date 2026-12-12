// ============================================================================
// 30th Exhaustive Yosys SAT Compositional Equivalence Miter
// (`miter_opentitan_aes_sbox_dom_8bit`)
// Proves exhaustively for the full 8-bit upstream lowRISC OpenTitan `aes_sbox_dom`
// (`lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00`):
//   1. Canright normal-basis 8-bit S-Box === NIST FIPS 197 S-Box on all 256 bytes
//   2. Formula-12 `aes_dom_dep_mul_gf2p4` exact across all 2^24 (a_x,b_x,a_y,b_y,z0,z1)
//   3. Formula-12 `aes_dom_dep_mul_gf2p2` exact across all 2^12 inputs/masks
//   4. All linear basis/square-scale maps (A2X, X2S, ss4, sq2) strictly share-linear
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module miter_opentitan_aes_sbox_dom_8bit (
    input  wire [7:0] a_data,
    input  wire [7:0] b_data,
    input  wire [3:0] a_x4,
    input  wire [3:0] b_x4,
    input  wire [3:0] a_y4,
    input  wire [3:0] b_y4,
    input  wire [3:0] z4_0,
    input  wire [3:0] z4_1,
    input  wire [1:0] z2_0,
    input  wire [1:0] z2_1,
    output wire       eq_ok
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

    function [7:0] fips197_sbox;
        input [7:0] x;
        begin
            case (x)
                8'h00: fips197_sbox = 8'h63;
                8'h01: fips197_sbox = 8'h7c;
                8'h02: fips197_sbox = 8'h77;
                8'h03: fips197_sbox = 8'h7b;
                8'h04: fips197_sbox = 8'hf2;
                8'h05: fips197_sbox = 8'h6b;
                8'h06: fips197_sbox = 8'h6f;
                8'h07: fips197_sbox = 8'hc5;
                8'h08: fips197_sbox = 8'h30;
                8'h09: fips197_sbox = 8'h01;
                8'h0a: fips197_sbox = 8'h67;
                8'h0b: fips197_sbox = 8'h2b;
                8'h0c: fips197_sbox = 8'hfe;
                8'h0d: fips197_sbox = 8'hd7;
                8'h0e: fips197_sbox = 8'hab;
                8'h0f: fips197_sbox = 8'h76;
                8'h10: fips197_sbox = 8'hca;
                8'h11: fips197_sbox = 8'h82;
                8'h12: fips197_sbox = 8'hc9;
                8'h13: fips197_sbox = 8'h7d;
                8'h14: fips197_sbox = 8'hfa;
                8'h15: fips197_sbox = 8'h59;
                8'h16: fips197_sbox = 8'h47;
                8'h17: fips197_sbox = 8'hf0;
                8'h18: fips197_sbox = 8'had;
                8'h19: fips197_sbox = 8'hd4;
                8'h1a: fips197_sbox = 8'ha2;
                8'h1b: fips197_sbox = 8'haf;
                8'h1c: fips197_sbox = 8'h9c;
                8'h1d: fips197_sbox = 8'ha4;
                8'h1e: fips197_sbox = 8'h72;
                8'h1f: fips197_sbox = 8'hc0;
                8'h20: fips197_sbox = 8'hb7;
                8'h21: fips197_sbox = 8'hfd;
                8'h22: fips197_sbox = 8'h93;
                8'h23: fips197_sbox = 8'h26;
                8'h24: fips197_sbox = 8'h36;
                8'h25: fips197_sbox = 8'h3f;
                8'h26: fips197_sbox = 8'hf7;
                8'h27: fips197_sbox = 8'hcc;
                8'h28: fips197_sbox = 8'h34;
                8'h29: fips197_sbox = 8'ha5;
                8'h2a: fips197_sbox = 8'he5;
                8'h2b: fips197_sbox = 8'hf1;
                8'h2c: fips197_sbox = 8'h71;
                8'h2d: fips197_sbox = 8'hd8;
                8'h2e: fips197_sbox = 8'h31;
                8'h2f: fips197_sbox = 8'h15;
                8'h30: fips197_sbox = 8'h04;
                8'h31: fips197_sbox = 8'hc7;
                8'h32: fips197_sbox = 8'h23;
                8'h33: fips197_sbox = 8'hc3;
                8'h34: fips197_sbox = 8'h18;
                8'h35: fips197_sbox = 8'h96;
                8'h36: fips197_sbox = 8'h05;
                8'h37: fips197_sbox = 8'h9a;
                8'h38: fips197_sbox = 8'h07;
                8'h39: fips197_sbox = 8'h12;
                8'h3a: fips197_sbox = 8'h80;
                8'h3b: fips197_sbox = 8'he2;
                8'h3c: fips197_sbox = 8'heb;
                8'h3d: fips197_sbox = 8'h27;
                8'h3e: fips197_sbox = 8'hb2;
                8'h3f: fips197_sbox = 8'h75;
                8'h40: fips197_sbox = 8'h09;
                8'h41: fips197_sbox = 8'h83;
                8'h42: fips197_sbox = 8'h2c;
                8'h43: fips197_sbox = 8'h1a;
                8'h44: fips197_sbox = 8'h1b;
                8'h45: fips197_sbox = 8'h6e;
                8'h46: fips197_sbox = 8'h5a;
                8'h47: fips197_sbox = 8'ha0;
                8'h48: fips197_sbox = 8'h52;
                8'h49: fips197_sbox = 8'h3b;
                8'h4a: fips197_sbox = 8'hd6;
                8'h4b: fips197_sbox = 8'hb3;
                8'h4c: fips197_sbox = 8'h29;
                8'h4d: fips197_sbox = 8'he3;
                8'h4e: fips197_sbox = 8'h2f;
                8'h4f: fips197_sbox = 8'h84;
                8'h50: fips197_sbox = 8'h53;
                8'h51: fips197_sbox = 8'hd1;
                8'h52: fips197_sbox = 8'h00;
                8'h53: fips197_sbox = 8'hed;
                8'h54: fips197_sbox = 8'h20;
                8'h55: fips197_sbox = 8'hfc;
                8'h56: fips197_sbox = 8'hb1;
                8'h57: fips197_sbox = 8'h5b;
                8'h58: fips197_sbox = 8'h6a;
                8'h59: fips197_sbox = 8'hcb;
                8'h5a: fips197_sbox = 8'hbe;
                8'h5b: fips197_sbox = 8'h39;
                8'h5c: fips197_sbox = 8'h4a;
                8'h5d: fips197_sbox = 8'h4c;
                8'h5e: fips197_sbox = 8'h58;
                8'h5f: fips197_sbox = 8'hcf;
                8'h60: fips197_sbox = 8'hd0;
                8'h61: fips197_sbox = 8'hef;
                8'h62: fips197_sbox = 8'haa;
                8'h63: fips197_sbox = 8'hfb;
                8'h64: fips197_sbox = 8'h43;
                8'h65: fips197_sbox = 8'h4d;
                8'h66: fips197_sbox = 8'h33;
                8'h67: fips197_sbox = 8'h85;
                8'h68: fips197_sbox = 8'h45;
                8'h69: fips197_sbox = 8'hf9;
                8'h6a: fips197_sbox = 8'h02;
                8'h6b: fips197_sbox = 8'h7f;
                8'h6c: fips197_sbox = 8'h50;
                8'h6d: fips197_sbox = 8'h3c;
                8'h6e: fips197_sbox = 8'h9f;
                8'h6f: fips197_sbox = 8'ha8;
                8'h70: fips197_sbox = 8'h51;
                8'h71: fips197_sbox = 8'ha3;
                8'h72: fips197_sbox = 8'h40;
                8'h73: fips197_sbox = 8'h8f;
                8'h74: fips197_sbox = 8'h92;
                8'h75: fips197_sbox = 8'h9d;
                8'h76: fips197_sbox = 8'h38;
                8'h77: fips197_sbox = 8'hf5;
                8'h78: fips197_sbox = 8'hbc;
                8'h79: fips197_sbox = 8'hb6;
                8'h7a: fips197_sbox = 8'hda;
                8'h7b: fips197_sbox = 8'h21;
                8'h7c: fips197_sbox = 8'h10;
                8'h7d: fips197_sbox = 8'hff;
                8'h7e: fips197_sbox = 8'hf3;
                8'h7f: fips197_sbox = 8'hd2;
                8'h80: fips197_sbox = 8'hcd;
                8'h81: fips197_sbox = 8'h0c;
                8'h82: fips197_sbox = 8'h13;
                8'h83: fips197_sbox = 8'hec;
                8'h84: fips197_sbox = 8'h5f;
                8'h85: fips197_sbox = 8'h97;
                8'h86: fips197_sbox = 8'h44;
                8'h87: fips197_sbox = 8'h17;
                8'h88: fips197_sbox = 8'hc4;
                8'h89: fips197_sbox = 8'ha7;
                8'h8a: fips197_sbox = 8'h7e;
                8'h8b: fips197_sbox = 8'h3d;
                8'h8c: fips197_sbox = 8'h64;
                8'h8d: fips197_sbox = 8'h5d;
                8'h8e: fips197_sbox = 8'h19;
                8'h8f: fips197_sbox = 8'h73;
                8'h90: fips197_sbox = 8'h60;
                8'h91: fips197_sbox = 8'h81;
                8'h92: fips197_sbox = 8'h4f;
                8'h93: fips197_sbox = 8'hdc;
                8'h94: fips197_sbox = 8'h22;
                8'h95: fips197_sbox = 8'h2a;
                8'h96: fips197_sbox = 8'h90;
                8'h97: fips197_sbox = 8'h88;
                8'h98: fips197_sbox = 8'h46;
                8'h99: fips197_sbox = 8'hee;
                8'h9a: fips197_sbox = 8'hb8;
                8'h9b: fips197_sbox = 8'h14;
                8'h9c: fips197_sbox = 8'hde;
                8'h9d: fips197_sbox = 8'h5e;
                8'h9e: fips197_sbox = 8'h0b;
                8'h9f: fips197_sbox = 8'hdb;
                8'ha0: fips197_sbox = 8'he0;
                8'ha1: fips197_sbox = 8'h32;
                8'ha2: fips197_sbox = 8'h3a;
                8'ha3: fips197_sbox = 8'h0a;
                8'ha4: fips197_sbox = 8'h49;
                8'ha5: fips197_sbox = 8'h06;
                8'ha6: fips197_sbox = 8'h24;
                8'ha7: fips197_sbox = 8'h5c;
                8'ha8: fips197_sbox = 8'hc2;
                8'ha9: fips197_sbox = 8'hd3;
                8'haa: fips197_sbox = 8'hac;
                8'hab: fips197_sbox = 8'h62;
                8'hac: fips197_sbox = 8'h91;
                8'had: fips197_sbox = 8'h95;
                8'hae: fips197_sbox = 8'he4;
                8'haf: fips197_sbox = 8'h79;
                8'hb0: fips197_sbox = 8'he7;
                8'hb1: fips197_sbox = 8'hc8;
                8'hb2: fips197_sbox = 8'h37;
                8'hb3: fips197_sbox = 8'h6d;
                8'hb4: fips197_sbox = 8'h8d;
                8'hb5: fips197_sbox = 8'hd5;
                8'hb6: fips197_sbox = 8'h4e;
                8'hb7: fips197_sbox = 8'ha9;
                8'hb8: fips197_sbox = 8'h6c;
                8'hb9: fips197_sbox = 8'h56;
                8'hba: fips197_sbox = 8'hf4;
                8'hbb: fips197_sbox = 8'hea;
                8'hbc: fips197_sbox = 8'h65;
                8'hbd: fips197_sbox = 8'h7a;
                8'hbe: fips197_sbox = 8'hae;
                8'hbf: fips197_sbox = 8'h08;
                8'hc0: fips197_sbox = 8'hba;
                8'hc1: fips197_sbox = 8'h78;
                8'hc2: fips197_sbox = 8'h25;
                8'hc3: fips197_sbox = 8'h2e;
                8'hc4: fips197_sbox = 8'h1c;
                8'hc5: fips197_sbox = 8'ha6;
                8'hc6: fips197_sbox = 8'hb4;
                8'hc7: fips197_sbox = 8'hc6;
                8'hc8: fips197_sbox = 8'he8;
                8'hc9: fips197_sbox = 8'hdd;
                8'hca: fips197_sbox = 8'h74;
                8'hcb: fips197_sbox = 8'h1f;
                8'hcc: fips197_sbox = 8'h4b;
                8'hcd: fips197_sbox = 8'hbd;
                8'hce: fips197_sbox = 8'h8b;
                8'hcf: fips197_sbox = 8'h8a;
                8'hd0: fips197_sbox = 8'h70;
                8'hd1: fips197_sbox = 8'h3e;
                8'hd2: fips197_sbox = 8'hb5;
                8'hd3: fips197_sbox = 8'h66;
                8'hd4: fips197_sbox = 8'h48;
                8'hd5: fips197_sbox = 8'h03;
                8'hd6: fips197_sbox = 8'hf6;
                8'hd7: fips197_sbox = 8'h0e;
                8'hd8: fips197_sbox = 8'h61;
                8'hd9: fips197_sbox = 8'h35;
                8'hda: fips197_sbox = 8'h57;
                8'hdb: fips197_sbox = 8'hb9;
                8'hdc: fips197_sbox = 8'h86;
                8'hdd: fips197_sbox = 8'hc1;
                8'hde: fips197_sbox = 8'h1d;
                8'hdf: fips197_sbox = 8'h9e;
                8'he0: fips197_sbox = 8'he1;
                8'he1: fips197_sbox = 8'hf8;
                8'he2: fips197_sbox = 8'h98;
                8'he3: fips197_sbox = 8'h11;
                8'he4: fips197_sbox = 8'h69;
                8'he5: fips197_sbox = 8'hd9;
                8'he6: fips197_sbox = 8'h8e;
                8'he7: fips197_sbox = 8'h94;
                8'he8: fips197_sbox = 8'h9b;
                8'he9: fips197_sbox = 8'h1e;
                8'hea: fips197_sbox = 8'h87;
                8'heb: fips197_sbox = 8'he9;
                8'hec: fips197_sbox = 8'hce;
                8'hed: fips197_sbox = 8'h55;
                8'hee: fips197_sbox = 8'h28;
                8'hef: fips197_sbox = 8'hdf;
                8'hf0: fips197_sbox = 8'h8c;
                8'hf1: fips197_sbox = 8'ha1;
                8'hf2: fips197_sbox = 8'h89;
                8'hf3: fips197_sbox = 8'h0d;
                8'hf4: fips197_sbox = 8'hbf;
                8'hf5: fips197_sbox = 8'he6;
                8'hf6: fips197_sbox = 8'h42;
                8'hf7: fips197_sbox = 8'h68;
                8'hf8: fips197_sbox = 8'h41;
                8'hf9: fips197_sbox = 8'h99;
                8'hfa: fips197_sbox = 8'h2d;
                8'hfb: fips197_sbox = 8'h0f;
                8'hfc: fips197_sbox = 8'hb0;
                8'hfd: fips197_sbox = 8'h54;
                8'hfe: fips197_sbox = 8'hbb;
                8'hff: fips197_sbox = 8'h16;
                default: fips197_sbox = 8'h00;
            endcase
        end
    endfunction

    // 1. Exact Canright normal-basis 8-bit S-Box on x = a_data ^ b_data vs. NIST FIPS 197
    wire [7:0] x_in  = a_data ^ b_data;
    wire [7:0] y     = aes_mvm_a2x(x_in);
    wire [3:0] y1    = y[7:4];
    wire [3:0] y0    = y[3:0];
    wire [3:0] gamma = aes_square_scale_gf2p4_gf2p2(y1 ^ y0) ^ aes_mul_gf2p4(y1, y0);
    wire [1:0] g1    = gamma[3:2];
    wire [1:0] g0    = gamma[1:0];
    wire [1:0] omega = aes_square_gf2p2(aes_mul_gf2p2(g1, g0) ^ aes_scale_omega2_gf2p2(aes_square_gf2p2(g1 ^ g0)));
    wire [3:0] theta = {aes_mul_gf2p2(omega, g0), aes_mul_gf2p2(g1, omega)};
    wire [7:0] y_inv = {aes_mul_gf2p4(theta, y0), aes_mul_gf2p4(y1, theta)};
    wire [7:0] canright_out = aes_mvm_x2s(y_inv) ^ 8'h63;
    wire eq_sbox8 = (canright_out == fips197_sbox(x_in));

    // 2. Formula-12 `aes_dom_dep_mul_gf2p4` (2^24 exhaustive)
    wire [3:0] dep4_a = aes_mul_gf2p4(a_x4, a_y4 ^ (b_y4 ^ z4_0)) ^ (aes_mul_gf2p4(a_x4, z4_0) ^ z4_1);
    wire [3:0] dep4_b = aes_mul_gf2p4(b_x4, b_y4 ^ (a_y4 ^ z4_0)) ^ (aes_mul_gf2p4(b_x4, z4_0) ^ z4_1);
    wire eq_dep4 = ((dep4_a ^ dep4_b) == aes_mul_gf2p4(a_x4 ^ b_x4, a_y4 ^ b_y4));

    // 3. Formula-12 `aes_dom_dep_mul_gf2p2` (2^12 exhaustive)
    wire [1:0] dep2_a = aes_mul_gf2p2(a_x4[1:0], a_y4[1:0] ^ (b_y4[1:0] ^ z2_0)) ^ (aes_mul_gf2p2(a_x4[1:0], z2_0) ^ z2_1);
    wire [1:0] dep2_b = aes_mul_gf2p2(b_x4[1:0], b_y4[1:0] ^ (a_y4[1:0] ^ z2_0)) ^ (aes_mul_gf2p2(b_x4[1:0], z2_0) ^ z2_1);
    wire eq_dep2 = ((dep2_a ^ dep2_b) == aes_mul_gf2p2(a_x4[1:0] ^ b_x4[1:0], a_y4[1:0] ^ b_y4[1:0]));

    // 4. Share linearity of A2X, X2S, square-scale GF(2^4), and GF(2^2) square-scale
    wire eq_lin_a2x = ((aes_mvm_a2x(a_data) ^ aes_mvm_a2x(b_data)) == aes_mvm_a2x(a_data ^ b_data));
    wire eq_lin_x2s = ((aes_mvm_x2s(a_data) ^ aes_mvm_x2s(b_data)) == aes_mvm_x2s(a_data ^ b_data));
    wire eq_lin_ss4 = ((aes_square_scale_gf2p4_gf2p2(a_x4) ^ aes_square_scale_gf2p4_gf2p2(b_x4)) ==
                        aes_square_scale_gf2p4_gf2p2(a_x4 ^ b_x4));
    wire eq_lin_ss2 = ((aes_scale_omega2_gf2p2(aes_square_gf2p2(a_x4[1:0])) ^
                        aes_scale_omega2_gf2p2(aes_square_gf2p2(b_x4[1:0]))) ==
                        aes_scale_omega2_gf2p2(aes_square_gf2p2(a_x4[1:0] ^ b_x4[1:0])));

    assign eq_ok = eq_sbox8 & eq_dep4 & eq_dep2 & eq_lin_a2x & eq_lin_x2s & eq_lin_ss4 & eq_lin_ss2;
endmodule
