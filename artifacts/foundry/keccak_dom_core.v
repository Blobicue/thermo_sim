// ============================================================================
// thermo_sim v3.4.0 — Parameterized 2-Share Multi-Cycle DOM-Keccak-p[25*W] Core
// Module : keccak_dom_core #(LANE_W=64 -> Keccak-f[1600], LANE_W=8 -> Keccak-p[200])
// Design : 2 cycles/round (48 cycles for full 24-round NIST FIPS 202 SHA3-256):
//          Phase 0: Independent Share-0 / Share-1 Theta + Rho + Pi + Stage-1 DOM Chi
//                   captured in glitch-isolation flip-flops (d00_q, t01_q, d11_q, t10_q)
//          Phase 1: Glitch-free per-domain XOR compression + Iota (Share-0 ONLY!)
// Proofs : SAT-27 (`miter_keccak_dom_round`) + Lean 4 Sec 26/27 + FIPS 202 Co-Sim
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module keccak_dom_core #(
    parameter integer LANE_W     = 64,
    parameter integer NUM_ROUNDS = 24
) (
    input  wire                    clk,
    input  wire                    rst_n,
    input  wire                    start,
    input  wire [25*LANE_W-1:0]    init_s0,
    input  wire [25*LANE_W-1:0]    init_s1,
    input  wire [25*LANE_W-1:0]    z_mask,
    output reg                     busy,
    output reg                     done,
    output reg  [25*LANE_W-1:0]    out_s0,
    output reg  [25*LANE_W-1:0]    out_s1
);
    reg        phase;
    reg [4:0]  round_idx;
    reg [25*LANE_W-1:0] b0_q;
    reg [25*LANE_W-1:0] b1_q;
    reg [25*LANE_W-1:0] d00_q;
    reg [25*LANE_W-1:0] t01_q;
    reg [25*LANE_W-1:0] d11_q;
    reg [25*LANE_W-1:0] t10_q;

    function [LANE_W-1:0] rc_for_round;
        input [4:0] r;
        reg [63:0] full_rc;
        begin
            case (r)
                5'd0:  full_rc = 64'h0000_0000_0000_0001;
                5'd1:  full_rc = 64'h0000_0000_0000_8082;
                5'd2:  full_rc = 64'h8000_0000_0000_808A;
                5'd3:  full_rc = 64'h8000_0000_8000_8000;
                5'd4:  full_rc = 64'h0000_0000_0000_808B;
                5'd5:  full_rc = 64'h0000_0000_8000_0001;
                5'd6:  full_rc = 64'h8000_0000_8000_8081;
                5'd7:  full_rc = 64'h8000_0000_0000_8009;
                5'd8:  full_rc = 64'h0000_0000_0000_008A;
                5'd9:  full_rc = 64'h0000_0000_0000_0088;
                5'd10: full_rc = 64'h0000_0000_8000_8009;
                5'd11: full_rc = 64'h0000_0000_8000_000A;
                5'd12: full_rc = 64'h0000_0000_8000_808B;
                5'd13: full_rc = 64'h8000_0000_0000_008B;
                5'd14: full_rc = 64'h8000_0000_0000_8089;
                5'd15: full_rc = 64'h8000_0000_0000_8003;
                5'd16: full_rc = 64'h8000_0000_0000_8002;
                5'd17: full_rc = 64'h8000_0000_0000_0080;
                5'd18: full_rc = 64'h0000_0000_0000_800A;
                5'd19: full_rc = 64'h8000_0000_8000_000A;
                5'd20: full_rc = 64'h8000_0000_8000_8081;
                5'd21: full_rc = 64'h8000_0000_0000_8080;
                5'd22: full_rc = 64'h0000_0000_8000_0001;
                default: full_rc = 64'h8000_0000_8000_8008;
            endcase
            rc_for_round = full_rc[LANE_W-1:0];
        end
    endfunction

    wire [LANE_W-1:0] s0_lane [0:24];
    wire [LANE_W-1:0] s1_lane [0:24];
    wire [LANE_W-1:0] c0_col  [0:4];
    wire [LANE_W-1:0] c1_col  [0:4];
    wire [LANE_W-1:0] d0_col  [0:4];
    wire [LANE_W-1:0] d1_col  [0:4];
    wire [LANE_W-1:0] th0     [0:24];
    wire [LANE_W-1:0] th1     [0:24];
    wire [LANE_W-1:0] b0_lane [0:24];
    wire [LANE_W-1:0] b1_lane [0:24];
    wire [25*LANE_W-1:0] b0_flat;
    wire [25*LANE_W-1:0] b1_flat;
    wire [25*LANE_W-1:0] d00_w;
    wire [25*LANE_W-1:0] t01_w;
    wire [25*LANE_W-1:0] d11_w;
    wire [25*LANE_W-1:0] t10_w;
    wire [25*LANE_W-1:0] s0_next;
    wire [25*LANE_W-1:0] s1_next;
    wire [LANE_W-1:0]    cur_rc = rc_for_round(round_idx);

    genvar gx, gy;
    generate
        for (gy = 0; gy < 5; gy = gy + 1) begin : g_unpack_y
            for (gx = 0; gx < 5; gx = gx + 1) begin : g_unpack_x
                assign s0_lane[gx + 5*gy] = out_s0[(gx + 5*gy)*LANE_W +: LANE_W];
                assign s1_lane[gx + 5*gy] = out_s1[(gx + 5*gy)*LANE_W +: LANE_W];
            end
        end

        for (gx = 0; gx < 5; gx = gx + 1) begin : g_theta_col
            assign c0_col[gx] = s0_lane[gx] ^ s0_lane[gx+5] ^ s0_lane[gx+10] ^ s0_lane[gx+15] ^ s0_lane[gx+20];
            assign c1_col[gx] = s1_lane[gx] ^ s1_lane[gx+5] ^ s1_lane[gx+10] ^ s1_lane[gx+15] ^ s1_lane[gx+20];
        end
        for (gx = 0; gx < 5; gx = gx + 1) begin : g_theta_d
            localparam integer XP = (gx + 4) % 5;
            localparam integer XN = (gx + 1) % 5;
            assign d0_col[gx] = c0_col[XP] ^ {c0_col[XN][LANE_W-2:0], c0_col[XN][LANE_W-1]};
            assign d1_col[gx] = c1_col[XP] ^ {c1_col[XN][LANE_W-2:0], c1_col[XN][LANE_W-1]};
        end
        for (gy = 0; gy < 5; gy = gy + 1) begin : g_theta_apply_y
            for (gx = 0; gx < 5; gx = gx + 1) begin : g_theta_apply_x
                assign th0[gx + 5*gy] = s0_lane[gx + 5*gy] ^ d0_col[gx];
                assign th1[gx + 5*gy] = s1_lane[gx + 5*gy] ^ d1_col[gx];
            end
        end

        begin : g_rhopi_0
            localparam integer R = 0 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[0] = th0[0];
                assign b1_lane[0] = th1[0];
            end else begin : g_rn
                assign b0_lane[0] = {th0[0][LANE_W-1-R:0], th0[0][LANE_W-1:LANE_W-R]};
                assign b1_lane[0] = {th1[0][LANE_W-1-R:0], th1[0][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_1
            localparam integer R = 1 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[10] = th0[1];
                assign b1_lane[10] = th1[1];
            end else begin : g_rn
                assign b0_lane[10] = {th0[1][LANE_W-1-R:0], th0[1][LANE_W-1:LANE_W-R]};
                assign b1_lane[10] = {th1[1][LANE_W-1-R:0], th1[1][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_2
            localparam integer R = 62 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[20] = th0[2];
                assign b1_lane[20] = th1[2];
            end else begin : g_rn
                assign b0_lane[20] = {th0[2][LANE_W-1-R:0], th0[2][LANE_W-1:LANE_W-R]};
                assign b1_lane[20] = {th1[2][LANE_W-1-R:0], th1[2][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_3
            localparam integer R = 28 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[5] = th0[3];
                assign b1_lane[5] = th1[3];
            end else begin : g_rn
                assign b0_lane[5] = {th0[3][LANE_W-1-R:0], th0[3][LANE_W-1:LANE_W-R]};
                assign b1_lane[5] = {th1[3][LANE_W-1-R:0], th1[3][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_4
            localparam integer R = 27 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[15] = th0[4];
                assign b1_lane[15] = th1[4];
            end else begin : g_rn
                assign b0_lane[15] = {th0[4][LANE_W-1-R:0], th0[4][LANE_W-1:LANE_W-R]};
                assign b1_lane[15] = {th1[4][LANE_W-1-R:0], th1[4][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_5
            localparam integer R = 36 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[16] = th0[5];
                assign b1_lane[16] = th1[5];
            end else begin : g_rn
                assign b0_lane[16] = {th0[5][LANE_W-1-R:0], th0[5][LANE_W-1:LANE_W-R]};
                assign b1_lane[16] = {th1[5][LANE_W-1-R:0], th1[5][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_6
            localparam integer R = 44 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[1] = th0[6];
                assign b1_lane[1] = th1[6];
            end else begin : g_rn
                assign b0_lane[1] = {th0[6][LANE_W-1-R:0], th0[6][LANE_W-1:LANE_W-R]};
                assign b1_lane[1] = {th1[6][LANE_W-1-R:0], th1[6][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_7
            localparam integer R = 6 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[11] = th0[7];
                assign b1_lane[11] = th1[7];
            end else begin : g_rn
                assign b0_lane[11] = {th0[7][LANE_W-1-R:0], th0[7][LANE_W-1:LANE_W-R]};
                assign b1_lane[11] = {th1[7][LANE_W-1-R:0], th1[7][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_8
            localparam integer R = 55 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[21] = th0[8];
                assign b1_lane[21] = th1[8];
            end else begin : g_rn
                assign b0_lane[21] = {th0[8][LANE_W-1-R:0], th0[8][LANE_W-1:LANE_W-R]};
                assign b1_lane[21] = {th1[8][LANE_W-1-R:0], th1[8][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_9
            localparam integer R = 20 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[6] = th0[9];
                assign b1_lane[6] = th1[9];
            end else begin : g_rn
                assign b0_lane[6] = {th0[9][LANE_W-1-R:0], th0[9][LANE_W-1:LANE_W-R]};
                assign b1_lane[6] = {th1[9][LANE_W-1-R:0], th1[9][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_10
            localparam integer R = 3 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[7] = th0[10];
                assign b1_lane[7] = th1[10];
            end else begin : g_rn
                assign b0_lane[7] = {th0[10][LANE_W-1-R:0], th0[10][LANE_W-1:LANE_W-R]};
                assign b1_lane[7] = {th1[10][LANE_W-1-R:0], th1[10][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_11
            localparam integer R = 10 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[17] = th0[11];
                assign b1_lane[17] = th1[11];
            end else begin : g_rn
                assign b0_lane[17] = {th0[11][LANE_W-1-R:0], th0[11][LANE_W-1:LANE_W-R]};
                assign b1_lane[17] = {th1[11][LANE_W-1-R:0], th1[11][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_12
            localparam integer R = 43 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[2] = th0[12];
                assign b1_lane[2] = th1[12];
            end else begin : g_rn
                assign b0_lane[2] = {th0[12][LANE_W-1-R:0], th0[12][LANE_W-1:LANE_W-R]};
                assign b1_lane[2] = {th1[12][LANE_W-1-R:0], th1[12][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_13
            localparam integer R = 25 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[12] = th0[13];
                assign b1_lane[12] = th1[13];
            end else begin : g_rn
                assign b0_lane[12] = {th0[13][LANE_W-1-R:0], th0[13][LANE_W-1:LANE_W-R]};
                assign b1_lane[12] = {th1[13][LANE_W-1-R:0], th1[13][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_14
            localparam integer R = 39 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[22] = th0[14];
                assign b1_lane[22] = th1[14];
            end else begin : g_rn
                assign b0_lane[22] = {th0[14][LANE_W-1-R:0], th0[14][LANE_W-1:LANE_W-R]};
                assign b1_lane[22] = {th1[14][LANE_W-1-R:0], th1[14][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_15
            localparam integer R = 41 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[23] = th0[15];
                assign b1_lane[23] = th1[15];
            end else begin : g_rn
                assign b0_lane[23] = {th0[15][LANE_W-1-R:0], th0[15][LANE_W-1:LANE_W-R]};
                assign b1_lane[23] = {th1[15][LANE_W-1-R:0], th1[15][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_16
            localparam integer R = 45 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[8] = th0[16];
                assign b1_lane[8] = th1[16];
            end else begin : g_rn
                assign b0_lane[8] = {th0[16][LANE_W-1-R:0], th0[16][LANE_W-1:LANE_W-R]};
                assign b1_lane[8] = {th1[16][LANE_W-1-R:0], th1[16][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_17
            localparam integer R = 15 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[18] = th0[17];
                assign b1_lane[18] = th1[17];
            end else begin : g_rn
                assign b0_lane[18] = {th0[17][LANE_W-1-R:0], th0[17][LANE_W-1:LANE_W-R]};
                assign b1_lane[18] = {th1[17][LANE_W-1-R:0], th1[17][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_18
            localparam integer R = 21 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[3] = th0[18];
                assign b1_lane[3] = th1[18];
            end else begin : g_rn
                assign b0_lane[3] = {th0[18][LANE_W-1-R:0], th0[18][LANE_W-1:LANE_W-R]};
                assign b1_lane[3] = {th1[18][LANE_W-1-R:0], th1[18][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_19
            localparam integer R = 8 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[13] = th0[19];
                assign b1_lane[13] = th1[19];
            end else begin : g_rn
                assign b0_lane[13] = {th0[19][LANE_W-1-R:0], th0[19][LANE_W-1:LANE_W-R]};
                assign b1_lane[13] = {th1[19][LANE_W-1-R:0], th1[19][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_20
            localparam integer R = 18 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[14] = th0[20];
                assign b1_lane[14] = th1[20];
            end else begin : g_rn
                assign b0_lane[14] = {th0[20][LANE_W-1-R:0], th0[20][LANE_W-1:LANE_W-R]};
                assign b1_lane[14] = {th1[20][LANE_W-1-R:0], th1[20][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_21
            localparam integer R = 2 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[24] = th0[21];
                assign b1_lane[24] = th1[21];
            end else begin : g_rn
                assign b0_lane[24] = {th0[21][LANE_W-1-R:0], th0[21][LANE_W-1:LANE_W-R]};
                assign b1_lane[24] = {th1[21][LANE_W-1-R:0], th1[21][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_22
            localparam integer R = 61 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[9] = th0[22];
                assign b1_lane[9] = th1[22];
            end else begin : g_rn
                assign b0_lane[9] = {th0[22][LANE_W-1-R:0], th0[22][LANE_W-1:LANE_W-R]};
                assign b1_lane[9] = {th1[22][LANE_W-1-R:0], th1[22][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_23
            localparam integer R = 56 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[19] = th0[23];
                assign b1_lane[19] = th1[23];
            end else begin : g_rn
                assign b0_lane[19] = {th0[23][LANE_W-1-R:0], th0[23][LANE_W-1:LANE_W-R]};
                assign b1_lane[19] = {th1[23][LANE_W-1-R:0], th1[23][LANE_W-1:LANE_W-R]};
            end
        end
        begin : g_rhopi_24
            localparam integer R = 14 % LANE_W;
            if (R == 0) begin : g_r0
                assign b0_lane[4] = th0[24];
                assign b1_lane[4] = th1[24];
            end else begin : g_rn
                assign b0_lane[4] = {th0[24][LANE_W-1-R:0], th0[24][LANE_W-1:LANE_W-R]};
                assign b1_lane[4] = {th1[24][LANE_W-1-R:0], th1[24][LANE_W-1:LANE_W-R]};
            end
        end

        for (gy = 0; gy < 5; gy = gy + 1) begin : g_chi_y
            for (gx = 0; gx < 5; gx = gx + 1) begin : g_chi_x
                localparam integer IDX  = gx + 5*gy;
                localparam integer IDX1 = ((gx + 1) % 5) + 5*gy;
                localparam integer IDX2 = ((gx + 2) % 5) + 5*gy;
                wire [LANE_W-1:0] nb0_1 = ~b0_lane[IDX1];
                wire [LANE_W-1:0] zm    = z_mask[IDX*LANE_W +: LANE_W];
                assign b0_flat[IDX*LANE_W +: LANE_W] = b0_lane[IDX];
                assign b1_flat[IDX*LANE_W +: LANE_W] = b1_lane[IDX];
                assign d00_w[IDX*LANE_W +: LANE_W]   = nb0_1 & b0_lane[IDX2];
                assign t01_w[IDX*LANE_W +: LANE_W]   = (nb0_1 & b1_lane[IDX2]) ^ zm;
                assign d11_w[IDX*LANE_W +: LANE_W]   = b1_lane[IDX1] & b1_lane[IDX2];
                assign t10_w[IDX*LANE_W +: LANE_W]   = (b1_lane[IDX1] & b0_lane[IDX2]) ^ zm;
                if (IDX == 0) begin : g_iota0
                    assign s0_next[IDX*LANE_W +: LANE_W] =
                        b0_q[IDX*LANE_W +: LANE_W] ^ d00_q[IDX*LANE_W +: LANE_W] ^ t01_q[IDX*LANE_W +: LANE_W] ^ cur_rc;
                end else begin : g_no_iota
                    assign s0_next[IDX*LANE_W +: LANE_W] =
                        b0_q[IDX*LANE_W +: LANE_W] ^ d00_q[IDX*LANE_W +: LANE_W] ^ t01_q[IDX*LANE_W +: LANE_W];
                end
                assign s1_next[IDX*LANE_W +: LANE_W] =
                    b1_q[IDX*LANE_W +: LANE_W] ^ d11_q[IDX*LANE_W +: LANE_W] ^ t10_q[IDX*LANE_W +: LANE_W];
            end
        end
    endgenerate

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            busy      <= 1'b0;
            done      <= 1'b0;
            phase     <= 1'b0;
            round_idx <= 5'd0;
            out_s0    <= {25*LANE_W{1'b0}};
            out_s1    <= {25*LANE_W{1'b0}};
            b0_q      <= {25*LANE_W{1'b0}};
            b1_q      <= {25*LANE_W{1'b0}};
            d00_q     <= {25*LANE_W{1'b0}};
            t01_q     <= {25*LANE_W{1'b0}};
            d11_q     <= {25*LANE_W{1'b0}};
            t10_q     <= {25*LANE_W{1'b0}};
        end else begin
            done <= 1'b0;
            if (start && !busy) begin
                busy      <= 1'b1;
                phase     <= 1'b0;
                round_idx <= 5'd0;
                out_s0    <= init_s0;
                out_s1    <= init_s1;
            end else if (busy) begin
                if (!phase) begin
                    // Phase 0: Mandatory Stage-1 DOM glitch-isolation capture
                    b0_q  <= b0_flat;
                    b1_q  <= b1_flat;
                    d00_q <= d00_w;
                    t01_q <= t01_w;
                    d11_q <= d11_w;
                    t10_q <= t10_w;
                    phase <= 1'b1;
                end else begin
                    // Phase 1: Glitch-free per-domain XOR compression + Iota
                    out_s0 <= s0_next;
                    out_s1 <= s1_next;
                    phase  <= 1'b0;
                    if ({27'd0, round_idx} + 32'd1 >= NUM_ROUNDS) begin
                        busy <= 1'b0;
                        done <= 1'b1;
                    end else begin
                        round_idx <= round_idx + 5'd1;
                    end
                end
            end
        end
    end
endmodule
