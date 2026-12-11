// ============================================================================
// thermo_sim v3.2.0 — FIPS 204 ML-DSA (Dilithium, q = 8380417) Constant-Time NTT Butterfly
// Module : mldsa_ntt_butterfly
// Design : Exact 2-step Solinas reduction exploiting `2^23 == 2^13 - 1 (mod 8380417)`
//          with 2-stage pipeline (Stage 1: 23x23 mul + Solinas fold; Stage 2: mod add/sub).
//          Zero secret-dependent branches or hardware dividers (timing-side-channel immune).
// Proofs : 25th Exhaustive Yosys SAT (`miter_mldsa_ntt_butterfly`)
//          + Lean 4 Section 25 (`mldsaPrime_identity`, `mldsaButterfly_conservation`).
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module mldsa_mod_add_sub_comb (
    input  wire [22:0] u,
    input  wire [22:0] t,
    output wire [22:0] u_add,
    output wire [22:0] v_sub
);
    localparam [23:0] Q24 = 24'd8380417;

    /* verilator lint_off UNUSEDSIGNAL */
    wire [23:0] sum_raw = {1'b0, u} + {1'b0, t};
    wire [23:0] sum_red = (sum_raw >= Q24) ? (sum_raw - Q24) : sum_raw;
    wire [23:0] dif_raw = (u >= t) ? ({1'b0, u} - {1'b0, t}) : ({1'b0, u} + Q24 - {1'b0, t});

    assign u_add = sum_red[22:0];
    assign v_sub = dif_raw[22:0];
    /* verilator lint_on UNUSEDSIGNAL */
endmodule

module mldsa_ntt_butterfly (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire [22:0] u_in,
    input  wire [22:0] v_in,
    input  wire [22:0] zeta_in,
    output reg         valid_out,
    output reg  [22:0] u_out,
    output reg  [22:0] v_out
);
    localparam [23:0] Q24 = 24'd8380417;

    // Stage 1: Constant-time 23x23 multiply + exact Solinas reduction (2^23 == 2^13 - 1 mod q)
    wire [45:0] prod = v_in * zeta_in;
    wire [22:0] l1   = prod[22:0];
    wire [22:0] h1   = prod[45:23];
    wire [9:0]  l2   = h1[9:0];
    wire [12:0] h2   = h1[22:10];

    // t1 = l1 + (l2 << 13) + (h2 << 13) - h2 - h1 (guaranteed >= 0 and < 10*q)
    wire [26:0] pos_term = {4'd0, l1} + {4'd0, l2, 13'd0} + {1'b0, h2, 13'd0};
    wire [26:0] neg_term = {4'd0, h1} + {14'd0, h2};
    wire [26:0] t1       = pos_term - neg_term;

    // Fold top 4 bits (hi3 in 0..9) using 2^23 == 2^13 - 1 -> t2 in [0, 2*q)
    wire [3:0]  hi3 = t1[26:23];
    wire [22:0] lo3 = t1[22:0];
    /* verilator lint_off UNUSEDSIGNAL */
    wire [23:0] t2  = {1'b0, lo3} + {7'd0, hi3, 13'd0} - {20'd0, hi3};
    wire [23:0] t_mod_q = (t2 >= Q24) ? (t2 - Q24) : t2;
    /* verilator lint_on UNUSEDSIGNAL */

    reg        v_s1;
    reg [22:0] u_s1;
    reg [22:0] t_s1;

    wire [22:0] u_next, v_next;
    mldsa_mod_add_sub_comb u_addsub (
        .u     (u_s1),
        .t     (t_s1),
        .u_add (u_next),
        .v_sub (v_next)
    );

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_s1      <= 1'b0;
            u_s1      <= 23'd0;
            t_s1      <= 23'd0;
            valid_out <= 1'b0;
            u_out     <= 23'd0;
            v_out     <= 23'd0;
        end else begin
            v_s1      <= valid_in;
            u_s1      <= u_in;
            t_s1      <= t_mod_q[22:0];
            valid_out <= v_s1;
            u_out     <= u_next;
            v_out     <= v_next;
        end
    end
endmodule
