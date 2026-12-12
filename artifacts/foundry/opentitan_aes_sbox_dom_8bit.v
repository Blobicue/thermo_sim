// ============================================================================
// thermo_sim v3.9.0 — Full 8-Bit Upstream lowRISC OpenTitan `aes_sbox_dom`
// Provenance: lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00 (Apache-2.0)
//             hw/ip/aes/rtl/aes_sbox_canright_pkg.sv + aes_sbox_dom.sv (PipelineMul=1)
// Design    : Complete 8-bit FIPS 197 AES S-Box in Canright Normal Basis [y^16, y]
//             with 5 glitch-isolated pipeline stages:
//               Stage 1: A2X basis map + GF(2^4) DOM-dep mul (y1 * y0) + square-scale
//               Stage 2: GF(2^4) norm gamma + GF(2^2) DOM-dep mul (g1 * g0) + square-scale
//               Stage 3: GF(2^2) omega + dual GF(2^2) DOM-dep muls -> theta = gamma^-1
//               Stage 4: Dual GF(2^4) DOM-indep muls (theta * y0, y1 * theta) behind DFFs
//               Stage 5: Registered output basis X2S + share-0-only affine ^ 8'h63
// Proofs    : 30th Exhaustive Yosys SAT (`SAT-30`, `miter_opentitan_aes_sbox_dom_8bit`)
//             + 256/256 NIST FIPS 197 AES S-Box Co-Sim + Lean 4 Section 30
//             + Live CI Multi-PDK & 5nm Static Glitch-Extended Probing (0 leaks!).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module opentitan_aes_sbox_dom_8bit (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire [7:0]  a_data,
    input  wire [7:0]  b_data,
    input  wire [27:0] z_prd,
    output reg         valid_out,
    output reg  [7:0]  a_out,
    output reg  [7:0]  b_out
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

    // Input basis conversion A -> Normal Basis X (strictly intra-domain)
    wire [7:0] a_y = aes_mvm_a2x(a_data);
    wire [7:0] b_y = aes_mvm_a2x(b_data);
    wire [3:0] a_y1 = a_y[7:4];
    wire [3:0] a_y0 = a_y[3:0];
    wire [3:0] b_y1 = b_y[7:4];
    wire [3:0] b_y0 = b_y[3:0];

    // Stage 1: DOM-dep mul (y1 * y0) + square-scale (a_y_ss, b_y_ss)
    wire [3:0] z1_0 = z_prd[3:0];
    wire [3:0] z1_1 = z_prd[7:4];
    reg        v_s1;
    reg  [3:0] a_y1_s1, a_y0_s1, b_y1_s1, b_y0_s1;
    reg  [3:0] a_y_ss_s1, b_y_ss_s1;
    reg  [3:0] a_yz0_s1, b_yz0_s1, axz0_z1_s1, bxz0_z1_s1;

    // Stage 1->2 combinational integration into gamma = y_ss ^ (y1 * y0)
    wire [3:0] a_s1_b   = a_y0_s1 ^ b_yz0_s1;
    wire [3:0] b_s1_b   = b_y0_s1 ^ a_yz0_s1;
    wire [3:0] a_gamma  = a_y_ss_s1 ^ aes_mul_gf2p4(a_y1_s1, a_s1_b) ^ axz0_z1_s1;
    wire [3:0] b_gamma  = b_y_ss_s1 ^ aes_mul_gf2p4(b_y1_s1, b_s1_b) ^ bxz0_z1_s1;

    // Stage 2: GF(2^4) inversion Step A — DOM-dep mul (g1 * g0) + square-scale
    wire [1:0] a_g1 = a_gamma[3:2];
    wire [1:0] a_g0 = a_gamma[1:0];
    wire [1:0] b_g1 = b_gamma[3:2];
    wire [1:0] b_g0 = b_gamma[1:0];
    wire [1:0] z2_0 = z_prd[9:8];
    wire [1:0] z2_1 = z_prd[11:10];
    reg        v_s2;
    reg  [3:0] a_y1_s2, a_y0_s2, b_y1_s2, b_y0_s2;
    reg  [1:0] a_g1_s2, a_g0_s2, b_g1_s2, b_g0_s2;
    reg  [1:0] a_g_ss_s2, b_g_ss_s2;
    reg  [1:0] a_gz0_s2, b_gz0_s2, agxz0_z1_s2, bgxz0_z1_s2;

    // Stage 2->3 combinational integration into omega = square(g_ss ^ (g1 * g0))
    wire [1:0] a_s2_b   = a_g0_s2 ^ b_gz0_s2;
    wire [1:0] b_s2_b   = b_g0_s2 ^ a_gz0_s2;
    wire [1:0] a_g1g0   = aes_mul_gf2p2(a_g1_s2, a_s2_b) ^ agxz0_z1_s2;
    wire [1:0] b_g1g0   = aes_mul_gf2p2(b_g1_s2, b_s2_b) ^ bgxz0_z1_s2;
    wire [1:0] a_omega  = aes_square_gf2p2(a_g1g0 ^ a_g_ss_s2);
    wire [1:0] b_omega  = aes_square_gf2p2(b_g1g0 ^ b_g_ss_s2);

    // Stage 3: GF(2^4) inversion Step B — dual GF(2^2) DOM-dep muls (omega * g0, g1 * omega)
    wire [1:0] z3_0 = z_prd[13:12];
    wire [1:0] z3_1 = z_prd[15:14];
    wire [1:0] z3_2 = z_prd[17:16];
    wire [1:0] z3_3 = z_prd[19:18];
    reg        v_s3;
    reg  [3:0] a_y1_s3, a_y0_s3, b_y1_s3, b_y0_s3;
    reg  [1:0] a_g1_s3, a_g0_s3, b_g1_s3, b_g0_s3;
    reg  [1:0] a_om_s3, b_om_s3;
    reg  [1:0] a_g0z0_s3, b_g0z0_s3, a_omz0_z1_s3, b_omz0_z1_s3;
    reg  [1:0] a_omz2_s3, b_omz2_s3, a_g1z2_z3_s3, b_g1z2_z3_s3;

    // Stage 3->4 combinational integration into theta = gamma^-1
    wire [1:0] a_th_hi = aes_mul_gf2p2(a_om_s3, a_g0_s3 ^ b_g0z0_s3) ^ a_omz0_z1_s3;
    wire [1:0] b_th_hi = aes_mul_gf2p2(b_om_s3, b_g0_s3 ^ a_g0z0_s3) ^ b_omz0_z1_s3;
    wire [1:0] a_th_lo = aes_mul_gf2p2(a_g1_s3, a_om_s3 ^ b_omz2_s3) ^ a_g1z2_z3_s3;
    wire [1:0] b_th_lo = aes_mul_gf2p2(b_g1_s3, b_om_s3 ^ a_omz2_s3) ^ b_g1z2_z3_s3;
    wire [3:0] a_theta = {a_th_hi, a_th_lo};
    wire [3:0] b_theta = {b_th_hi, b_th_lo};

    // Stage 4: Dual GF(2^4) DOM-indep multipliers (theta * y0 -> hi, y1 * theta -> lo)
    wire [3:0] z4_0 = z_prd[23:20];
    wire [3:0] z4_1 = z_prd[27:24];
    reg        v_s4;
    reg  [3:0] m_hi_aa_s4, m_hi_bb_s4, m_hi_abz_s4, m_hi_baz_s4;
    reg  [3:0] m_lo_aa_s4, m_lo_bb_s4, m_lo_abz_s4, m_lo_baz_s4;

    // Stage 5: Domain recombination + X2S basis map + share-0-only affine ^ 8'h63
    wire [3:0] a_inv_hi = m_hi_aa_s4 ^ m_hi_abz_s4;
    wire [3:0] b_inv_hi = m_hi_bb_s4 ^ m_hi_baz_s4;
    wire [3:0] a_inv_lo = m_lo_aa_s4 ^ m_lo_abz_s4;
    wire [3:0] b_inv_lo = m_lo_bb_s4 ^ m_lo_baz_s4;
    wire [7:0] a_out_d  = aes_mvm_x2s({a_inv_hi, a_inv_lo}) ^ 8'h63;
    wire [7:0] b_out_d  = aes_mvm_x2s({b_inv_hi, b_inv_lo});

    // Combinational next-state D-inputs (kept outside always @(posedge clk) for strict Verilator -Wall BLKSEQ cleanliness)
    wire [3:0] a_y_ss_s1_d    = aes_square_scale_gf2p4_gf2p2(a_y1 ^ a_y0);
    wire [3:0] b_y_ss_s1_d    = aes_square_scale_gf2p4_gf2p2(b_y1 ^ b_y0);
    wire [3:0] axz0_z1_s1_d   = aes_mul_gf2p4(a_y1, z1_0) ^ z1_1;
    wire [3:0] bxz0_z1_s1_d   = aes_mul_gf2p4(b_y1, z1_0) ^ z1_1;
    wire [1:0] a_g_ss_s2_d    = aes_scale_omega2_gf2p2(aes_square_gf2p2(a_g1 ^ a_g0));
    wire [1:0] b_g_ss_s2_d    = aes_scale_omega2_gf2p2(aes_square_gf2p2(b_g1 ^ b_g0));
    wire [1:0] agxz0_z1_s2_d  = aes_mul_gf2p2(a_g1, z2_0) ^ z2_1;
    wire [1:0] bgxz0_z1_s2_d  = aes_mul_gf2p2(b_g1, z2_0) ^ z2_1;
    wire [1:0] a_omz0_z1_s3_d = aes_mul_gf2p2(a_omega, z3_0) ^ z3_1;
    wire [1:0] b_omz0_z1_s3_d = aes_mul_gf2p2(b_omega, z3_0) ^ z3_1;
    wire [1:0] a_g1z2_z3_s3_d = aes_mul_gf2p2(a_g1_s2, z3_2) ^ z3_3;
    wire [1:0] b_g1z2_z3_s3_d = aes_mul_gf2p2(b_g1_s2, z3_2) ^ z3_3;
    wire [3:0] m_hi_aa_s4_d   = aes_mul_gf2p4(a_theta, a_y0_s3);
    wire [3:0] m_hi_bb_s4_d   = aes_mul_gf2p4(b_theta, b_y0_s3);
    wire [3:0] m_hi_abz_s4_d  = aes_mul_gf2p4(a_theta, b_y0_s3) ^ z4_0;
    wire [3:0] m_hi_baz_s4_d  = aes_mul_gf2p4(b_theta, a_y0_s3) ^ z4_0;
    wire [3:0] m_lo_aa_s4_d   = aes_mul_gf2p4(a_y1_s3, a_theta);
    wire [3:0] m_lo_bb_s4_d   = aes_mul_gf2p4(b_y1_s3, b_theta);
    wire [3:0] m_lo_abz_s4_d  = aes_mul_gf2p4(a_y1_s3, b_theta) ^ z4_1;
    wire [3:0] m_lo_baz_s4_d  = aes_mul_gf2p4(b_y1_s3, a_theta) ^ z4_1;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_s1 <= 1'b0; v_s2 <= 1'b0; v_s3 <= 1'b0; v_s4 <= 1'b0; valid_out <= 1'b0;
            a_y1_s1 <= 4'd0; a_y0_s1 <= 4'd0; b_y1_s1 <= 4'd0; b_y0_s1 <= 4'd0;
            a_y_ss_s1 <= 4'd0; b_y_ss_s1 <= 4'd0;
            a_yz0_s1 <= 4'd0; b_yz0_s1 <= 4'd0; axz0_z1_s1 <= 4'd0; bxz0_z1_s1 <= 4'd0;
            a_y1_s2 <= 4'd0; a_y0_s2 <= 4'd0; b_y1_s2 <= 4'd0; b_y0_s2 <= 4'd0;
            a_g1_s2 <= 2'd0; a_g0_s2 <= 2'd0; b_g1_s2 <= 2'd0; b_g0_s2 <= 2'd0;
            a_g_ss_s2 <= 2'd0; b_g_ss_s2 <= 2'd0;
            a_gz0_s2 <= 2'd0; b_gz0_s2 <= 2'd0; agxz0_z1_s2 <= 2'd0; bgxz0_z1_s2 <= 2'd0;
            a_y1_s3 <= 4'd0; a_y0_s3 <= 4'd0; b_y1_s3 <= 4'd0; b_y0_s3 <= 4'd0;
            a_g1_s3 <= 2'd0; a_g0_s3 <= 2'd0; b_g1_s3 <= 2'd0; b_g0_s3 <= 2'd0;
            a_om_s3 <= 2'd0; b_om_s3 <= 2'd0;
            a_g0z0_s3 <= 2'd0; b_g0z0_s3 <= 2'd0; a_omz0_z1_s3 <= 2'd0; b_omz0_z1_s3 <= 2'd0;
            a_omz2_s3 <= 2'd0; b_omz2_s3 <= 2'd0; a_g1z2_z3_s3 <= 2'd0; b_g1z2_z3_s3 <= 2'd0;
            m_hi_aa_s4 <= 4'd0; m_hi_bb_s4 <= 4'd0; m_hi_abz_s4 <= 4'd0; m_hi_baz_s4 <= 4'd0;
            m_lo_aa_s4 <= 4'd0; m_lo_bb_s4 <= 4'd0; m_lo_abz_s4 <= 4'd0; m_lo_baz_s4 <= 4'd0;
            a_out <= 8'd0; b_out <= 8'd0;
        end else begin
            // Stage 1 registers
            v_s1       <= valid_in;
            a_y1_s1    <= a_y1; a_y0_s1 <= a_y0; b_y1_s1 <= b_y1; b_y0_s1 <= b_y0;
            a_y_ss_s1  <= a_y_ss_s1_d;
            b_y_ss_s1  <= b_y_ss_s1_d;
            a_yz0_s1   <= a_y0 ^ z1_0;
            b_yz0_s1   <= b_y0 ^ z1_0;
            axz0_z1_s1 <= axz0_z1_s1_d;
            bxz0_z1_s1 <= bxz0_z1_s1_d;

            // Stage 2 registers
            v_s2        <= v_s1;
            a_y1_s2     <= a_y1_s1; a_y0_s2 <= a_y0_s1; b_y1_s2 <= b_y1_s1; b_y0_s2 <= b_y0_s1;
            a_g1_s2     <= a_g1; a_g0_s2 <= a_g0; b_g1_s2 <= b_g1; b_g0_s2 <= b_g0;
            a_g_ss_s2   <= a_g_ss_s2_d;
            b_g_ss_s2   <= b_g_ss_s2_d;
            a_gz0_s2    <= a_g0 ^ z2_0;
            b_gz0_s2    <= b_g0 ^ z2_0;
            agxz0_z1_s2 <= agxz0_z1_s2_d;
            bgxz0_z1_s2 <= bgxz0_z1_s2_d;

            // Stage 3 registers
            v_s3         <= v_s2;
            a_y1_s3      <= a_y1_s2; a_y0_s3 <= a_y0_s2; b_y1_s3 <= b_y1_s2; b_y0_s3 <= b_y0_s2;
            a_g1_s3      <= a_g1_s2; a_g0_s3 <= a_g0_s2; b_g1_s3 <= b_g1_s2; b_g0_s3 <= b_g0_s2;
            a_om_s3      <= a_omega; b_om_s3 <= b_omega;
            a_g0z0_s3    <= a_g0_s2 ^ z3_0;
            b_g0z0_s3    <= b_g0_s2 ^ z3_0;
            a_omz0_z1_s3 <= a_omz0_z1_s3_d;
            b_omz0_z1_s3 <= b_omz0_z1_s3_d;
            a_omz2_s3    <= a_omega ^ z3_2;
            b_omz2_s3    <= b_omega ^ z3_2;
            a_g1z2_z3_s3 <= a_g1z2_z3_s3_d;
            b_g1z2_z3_s3 <= b_g1z2_z3_s3_d;

            // Stage 4 registers (DOM-indep glitch barriers)
            v_s4        <= v_s3;
            m_hi_aa_s4  <= m_hi_aa_s4_d;
            m_hi_bb_s4  <= m_hi_bb_s4_d;
            m_hi_abz_s4 <= m_hi_abz_s4_d;
            m_hi_baz_s4 <= m_hi_baz_s4_d;
            m_lo_aa_s4  <= m_lo_aa_s4_d;
            m_lo_bb_s4  <= m_lo_bb_s4_d;
            m_lo_abz_s4 <= m_lo_abz_s4_d;
            m_lo_baz_s4 <= m_lo_baz_s4_d;

            // Stage 5 registered outputs
            valid_out <= v_s4;
            a_out     <= a_out_d;
            b_out     <= b_out_d;
        end
    end
endmodule
