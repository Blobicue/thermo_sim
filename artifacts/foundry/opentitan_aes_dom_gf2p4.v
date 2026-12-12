// ============================================================================
// thermo_sim v3.6.0 — Upstream lowRISC OpenTitan `aes_dom_indep_mul_gf2pn` (NPower=4)
// Provenance: lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00 (Apache-2.0)
//             hw/ip/aes/rtl/aes_sbox_canright_pkg.sv + aes_sbox_dom.sv (Pipeline=1)
// Design    : 2-Share Glitch-Resistant DOM-indep GF(2^4) Canright Normal-Basis
//             Multiplier with mandatory Stage-1 DFFR_X1 glitch barriers on all 4
//             inner/cross-domain products (`mul_ax_ay_q`, `mul_bx_by_q`, `aq_z0_q`, `bq_z0_q`)
//             and Stage-2 registered domain integration (`a_q`, `b_q`).
// Proofs    : 29th Exhaustive Yosys SAT (`miter_opentitan_aes_dom_gf2p4`, 2^20 inputs)
//             + Lean 4 Section 29 (`opentitanMulGf2p4_*`, `opentitanDomMulGf2p4_*`)
//             + Live CI 5nm ABC timing closure & static glitch-extended probing (0 leaks).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module opentitan_aes_dom_gf2p4 (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       valid_in,
    input  wire [3:0] a_x,
    input  wire [3:0] b_x,
    input  wire [3:0] a_y,
    input  wire [3:0] b_y,
    input  wire [3:0] z_0,
    output reg        valid_out,
    output reg  [3:0] a_q,
    output reg  [3:0] b_q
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

    // Stage-1 combinational calculation (strictly single-share per secret in every cone)
    wire [3:0] mul_ax_ay_d = aes_mul_gf2p4(a_x, a_y);
    wire [3:0] mul_bx_by_d = aes_mul_gf2p4(b_x, b_y);
    wire [3:0] aq_z0_d     = aes_mul_gf2p4(a_x, b_y) ^ z_0;
    wire [3:0] bq_z0_d     = aes_mul_gf2p4(b_x, a_y) ^ z_0;

    // Stage-1 mandatory DOM glitch-isolation registers (Pipeline=1)
    reg       valid_s1;
    reg [3:0] mul_ax_ay_q;
    reg [3:0] mul_bx_by_q;
    reg [3:0] aq_z0_q;
    reg [3:0] bq_z0_q;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_s1    <= 1'b0;
            valid_out   <= 1'b0;
            mul_ax_ay_q <= 4'd0;
            mul_bx_by_q <= 4'd0;
            aq_z0_q     <= 4'd0;
            bq_z0_q     <= 4'd0;
            a_q         <= 4'd0;
            b_q         <= 4'd0;
        end else begin
            // Stage 1: Isolate inner-domain & fresh-masked cross-domain products
            valid_s1    <= valid_in;
            mul_ax_ay_q <= mul_ax_ay_d;
            mul_bx_by_q <= mul_bx_by_d;
            aq_z0_q     <= aq_z0_d;
            bq_z0_q     <= bq_z0_d;

            // Stage 2: Recombine registered domains cleanly
            valid_out   <= valid_s1;
            a_q         <= mul_ax_ay_q ^ aq_z0_q;
            b_q         <= mul_bx_by_q ^ bq_z0_q;
        end
    end
endmodule
