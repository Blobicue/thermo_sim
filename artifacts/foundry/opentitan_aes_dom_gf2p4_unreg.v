// ============================================================================
// Upstream lowRISC OpenTitan `aes_dom_indep_mul_gf2pn` (NPower=4) — UNREGISTERED
// Provenance: lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00 (Apache-2.0)
//             hw/ip/aes/rtl/aes_sbox_canright_pkg.sv + aes_sbox_dom.sv
// WARNING   : Intentionally omits Stage-1 cross-domain `prim_flop_en` barriers
//             (flattened synthesis pitfall warned in upstream `aes_sbox_dom.sv`).
//             Functionally bit-exact in GF(2^4), but FAILS 5nm glitch-extended probing!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module opentitan_aes_dom_gf2p4_unreg (
    input  wire [3:0] a_x,
    input  wire [3:0] b_x,
    input  wire [3:0] a_y,
    input  wire [3:0] b_y,
    input  wire [3:0] z_0,
    output wire [3:0] a_q,
    output wire [3:0] b_q
);
    // Exact upstream OpenTitan Canright normal-basis GF(2^2) multiply [Omega^2, Omega]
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

    // Exact upstream OpenTitan scale by Omega^2 in GF(2^2)
    function [1:0] aes_scale_omega2_gf2p2;
        input [1:0] g;
        begin
            aes_scale_omega2_gf2p2 = {g[0], g[1] ^ g[0]};
        end
    endfunction

    // Exact upstream OpenTitan Canright normal-basis GF(2^4) multiply [alpha^8, alpha^2]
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

    wire [3:0] mul_ax_ay = aes_mul_gf2p4(a_x, a_y);
    wire [3:0] mul_ax_by = aes_mul_gf2p4(a_x, b_y);
    wire [3:0] mul_bx_ay = aes_mul_gf2p4(b_x, a_y);
    wire [3:0] mul_bx_by = aes_mul_gf2p4(b_x, b_y);

    // GLITCH LEAK: Cross-domain products recombine with inner-domain products
    // in the same combinational cone without Stage-1 flip-flop barriers!
    assign a_q = mul_ax_ay ^ (mul_ax_by ^ z_0);
    assign b_q = mul_bx_by ^ (mul_bx_ay ^ z_0);
endmodule
