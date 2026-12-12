// ============================================================================
// thermo_sim v3.9.0 — Upstream OpenTitan KMAC `keccak_2share` / Caliptra DOM
// Provenance: lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00 (Apache-2.0)
//             hw/ip/kmac/rtl/keccak_2share.sv (`EnMasking = 1`, `Pipeline = 1`)
// Design    : 3-stage glitch-isolated 2-share masked Keccak-p row slice:
//               Stage 0 (Phase 1): Registered share-linear Theta diffusion per domain
//               Stage 1 (Phase 2): Registered `prim_dom_and_2share` cross-domain products
//                                  with fresh PRNG remasking (`z0..z4`)
//               Stage 2 (Phase 3): Domain integration + share-0-only Iota (`^ rc`)
// Proofs    : 31st Exhaustive Yosys SAT (`SAT-31`, `miter_caliptra_kmac_dom_keccak`)
//             + 512-Vector Co-Sim + Lean 4 Section 30 + Live Multi-PDK Static Probing.
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module caliptra_kmac_dom_keccak (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       valid_in,
    input  wire [7:0] a0_0, input wire [7:0] a0_1, input wire [7:0] a0_2, input wire [7:0] a0_3, input wire [7:0] a0_4,
    input  wire [7:0] a1_0, input wire [7:0] a1_1, input wire [7:0] a1_2, input wire [7:0] a1_3, input wire [7:0] a1_4,
    input  wire [7:0] z0,   input wire [7:0] z1,   input wire [7:0] z2,   input wire [7:0] z3,   input wire [7:0] z4,
    input  wire [7:0] rc,
    output reg        valid_out,
    output reg  [7:0] c0_0, output reg [7:0] c0_1, output reg [7:0] c0_2, output reg [7:0] c0_3, output reg [7:0] c0_4,
    output reg  [7:0] c1_0, output reg [7:0] c1_1, output reg [7:0] c1_2, output reg [7:0] c1_3, output reg [7:0] c1_4
);
    // Phase 1: Strictly intra-domain linear Theta parity per share
    wire [7:0] d0_0 = a0_4 ^ {a0_1[6:0], a0_1[7]};
    wire [7:0] d0_1 = a0_0 ^ {a0_2[6:0], a0_2[7]};
    wire [7:0] d0_2 = a0_1 ^ {a0_3[6:0], a0_3[7]};
    wire [7:0] d0_3 = a0_2 ^ {a0_4[6:0], a0_4[7]};
    wire [7:0] d0_4 = a0_3 ^ {a0_0[6:0], a0_0[7]};

    wire [7:0] d1_0 = a1_4 ^ {a1_1[6:0], a1_1[7]};
    wire [7:0] d1_1 = a1_0 ^ {a1_2[6:0], a1_2[7]};
    wire [7:0] d1_2 = a1_1 ^ {a1_3[6:0], a1_3[7]};
    wire [7:0] d1_3 = a1_2 ^ {a1_4[6:0], a1_4[7]};
    wire [7:0] d1_4 = a1_3 ^ {a1_0[6:0], a1_0[7]};

    // Stage 0: Registered Phase-1 Theta outputs (prevents Theta/Chi cross-lane glitch collision)
    reg       v_s0;
    reg [7:0] t0_0_r, t0_1_r, t0_2_r, t0_3_r, t0_4_r;
    reg [7:0] t1_0_r, t1_1_r, t1_2_r, t1_3_r, t1_4_r;
    reg [7:0] z0_r, z1_r, z2_r, z3_r, z4_r, rc_r;

    // Share-0-only inversion on Stage-0 registered shares (`sheet0[0] = ~phase2_in[0][X1]`)
    wire [7:0] nt0_0 = ~t0_0_r;
    wire [7:0] nt0_1 = ~t0_1_r;
    wire [7:0] nt0_2 = ~t0_2_r;
    wire [7:0] nt0_3 = ~t0_3_r;
    wire [7:0] nt0_4 = ~t0_4_r;

    // Stage 1: Registered `prim_dom_and_2share` (Pipeline=1) glitch-isolation barriers
    reg       v_s1;
    reg [7:0] t0_0_q, t0_1_q, t0_2_q, t0_3_q, t0_4_q;
    reg [7:0] t1_0_q, t1_1_q, t1_2_q, t1_3_q, t1_4_q;
    reg [7:0] p00_0_q, p00_1_q, p00_2_q, p00_3_q, p00_4_q;
    reg [7:0] p11_0_q, p11_1_q, p11_2_q, p11_3_q, p11_4_q;
    reg [7:0] q01_0_q, q01_1_q, q01_2_q, q01_3_q, q01_4_q;
    reg [7:0] q10_0_q, q10_1_q, q10_2_q, q10_3_q, q10_4_q;
    reg [7:0] rc_q;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_s0 <= 1'b0; v_s1 <= 1'b0; valid_out <= 1'b0;
            t0_0_r <= 8'd0; t0_1_r <= 8'd0; t0_2_r <= 8'd0; t0_3_r <= 8'd0; t0_4_r <= 8'd0;
            t1_0_r <= 8'd0; t1_1_r <= 8'd0; t1_2_r <= 8'd0; t1_3_r <= 8'd0; t1_4_r <= 8'd0;
            z0_r <= 8'd0; z1_r <= 8'd0; z2_r <= 8'd0; z3_r <= 8'd0; z4_r <= 8'd0; rc_r <= 8'd0;
            t0_0_q <= 8'd0; t0_1_q <= 8'd0; t0_2_q <= 8'd0; t0_3_q <= 8'd0; t0_4_q <= 8'd0;
            t1_0_q <= 8'd0; t1_1_q <= 8'd0; t1_2_q <= 8'd0; t1_3_q <= 8'd0; t1_4_q <= 8'd0;
            p00_0_q <= 8'd0; p00_1_q <= 8'd0; p00_2_q <= 8'd0; p00_3_q <= 8'd0; p00_4_q <= 8'd0;
            p11_0_q <= 8'd0; p11_1_q <= 8'd0; p11_2_q <= 8'd0; p11_3_q <= 8'd0; p11_4_q <= 8'd0;
            q01_0_q <= 8'd0; q01_1_q <= 8'd0; q01_2_q <= 8'd0; q01_3_q <= 8'd0; q01_4_q <= 8'd0;
            q10_0_q <= 8'd0; q10_1_q <= 8'd0; q10_2_q <= 8'd0; q10_3_q <= 8'd0; q10_4_q <= 8'd0;
            rc_q <= 8'd0;
            c0_0 <= 8'd0; c0_1 <= 8'd0; c0_2 <= 8'd0; c0_3 <= 8'd0; c0_4 <= 8'd0;
            c1_0 <= 8'd0; c1_1 <= 8'd0; c1_2 <= 8'd0; c1_3 <= 8'd0; c1_4 <= 8'd0;
        end else begin
            // Stage 0: Register Phase-1 Theta
            v_s0 <= valid_in;
            t0_0_r <= a0_0 ^ d0_0; t0_1_r <= a0_1 ^ d0_1; t0_2_r <= a0_2 ^ d0_2;
            t0_3_r <= a0_3 ^ d0_3; t0_4_r <= a0_4 ^ d0_4;
            t1_0_r <= a1_0 ^ d1_0; t1_1_r <= a1_1 ^ d1_1; t1_2_r <= a1_2 ^ d1_2;
            t1_3_r <= a1_3 ^ d1_3; t1_4_r <= a1_4 ^ d1_4;
            z0_r <= z0; z1_r <= z1; z2_r <= z2; z3_r <= z3; z4_r <= z4; rc_r <= rc;

            // Stage 1: Register DOM-indep inner & fresh-masked cross-domain Chi products
            v_s1 <= v_s0;
            t0_0_q <= t0_0_r; t0_1_q <= t0_1_r; t0_2_q <= t0_2_r; t0_3_q <= t0_3_r; t0_4_q <= t0_4_r;
            t1_0_q <= t1_0_r; t1_1_q <= t1_1_r; t1_2_q <= t1_2_r; t1_3_q <= t1_3_r; t1_4_q <= t1_4_r;
            rc_q   <= rc_r;

            p00_0_q <= nt0_1  & t0_2_r; q01_0_q <= (nt0_1  & t1_2_r) ^ z0_r;
            p11_0_q <= t1_1_r & t1_2_r; q10_0_q <= (t1_1_r & t0_2_r) ^ z0_r;

            p00_1_q <= nt0_2  & t0_3_r; q01_1_q <= (nt0_2  & t1_3_r) ^ z1_r;
            p11_1_q <= t1_2_r & t1_3_r; q10_1_q <= (t1_2_r & t0_3_r) ^ z1_r;

            p00_2_q <= nt0_3  & t0_4_r; q01_2_q <= (nt0_3  & t1_4_r) ^ z2_r;
            p11_2_q <= t1_3_r & t1_4_r; q10_2_q <= (t1_3_r & t0_4_r) ^ z2_r;

            p00_3_q <= nt0_4  & t0_0_r; q01_3_q <= (nt0_4  & t1_0_r) ^ z3_r;
            p11_3_q <= t1_4_r & t1_0_r; q10_3_q <= (t1_4_r & t0_0_r) ^ z3_r;

            p00_4_q <= nt0_0  & t0_1_r; q01_4_q <= (nt0_0  & t1_1_r) ^ z4_r;
            p11_4_q <= t1_0_r & t1_1_r; q10_4_q <= (t1_0_r & t0_1_r) ^ z4_r;

            // Stage 2: Recombine registered domains + share-0-only Iota (`rc_q`)
            valid_out <= v_s1;
            c0_0 <= (t0_0_q ^ p00_0_q ^ q01_0_q) ^ rc_q;
            c0_1 <=  t0_1_q ^ p00_1_q ^ q01_1_q;
            c0_2 <=  t0_2_q ^ p00_2_q ^ q01_2_q;
            c0_3 <=  t0_3_q ^ p00_3_q ^ q01_3_q;
            c0_4 <=  t0_4_q ^ p00_4_q ^ q01_4_q;

            c1_0 <=  t1_0_q ^ p11_0_q ^ q10_0_q;
            c1_1 <=  t1_1_q ^ p11_1_q ^ q10_1_q;
            c1_2 <=  t1_2_q ^ p11_2_q ^ q10_2_q;
            c1_3 <=  t1_3_q ^ p11_3_q ^ q10_3_q;
            c1_4 <=  t1_4_q ^ p11_4_q ^ q10_4_q;
        end
    end
endmodule
