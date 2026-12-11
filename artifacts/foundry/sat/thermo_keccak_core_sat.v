// ============================================================================
// 27th Exhaustive Yosys SAT Proof (SAT-27): Full-Round 2-Share DOM Keccak-p[200]
// Proves theta + rho + pi + DOM-indep chi + iota (Share-0 RC only) recombines
// identically to golden unmasked Keccak-p[200] across ALL 2^608 states!
// ============================================================================
`timescale 1ns/1ps

module miter_keccak_dom_round (
    input  wire [199:0] s0,
    input  wire [199:0] s1,
    input  wire [199:0] z_mask,
    input  wire [7:0]   rc,
    output wire         miter_fail
);
    wire [199:0] sg = s0 ^ s1;
    wire [7:0] l0 [0:24]; wire [7:0] l1 [0:24]; wire [7:0] lg [0:24];
    wire [7:0] c0 [0:4];  wire [7:0] c1 [0:4];  wire [7:0] cg [0:4];
    wire [7:0] d0 [0:4];  wire [7:0] d1 [0:4];  wire [7:0] dg [0:4];
    wire [7:0] t0 [0:24]; wire [7:0] t1 [0:24]; wire [7:0] tg [0:24];
    wire [7:0] b0 [0:24]; wire [7:0] b1 [0:24]; wire [7:0] bg [0:24];
    wire [199:0] out0;    wire [199:0] out1;    wire [199:0] outg;

    genvar gx, gy;
    generate
        for (gy = 0; gy < 5; gy = gy + 1) begin : g_u_y
            for (gx = 0; gx < 5; gx = gx + 1) begin : g_u_x
                assign l0[gx + 5*gy] = s0[(gx + 5*gy)*8 +: 8];
                assign l1[gx + 5*gy] = s1[(gx + 5*gy)*8 +: 8];
                assign lg[gx + 5*gy] = sg[(gx + 5*gy)*8 +: 8];
            end
        end
        for (gx = 0; gx < 5; gx = gx + 1) begin : g_tc
            assign c0[gx] = l0[gx] ^ l0[gx+5] ^ l0[gx+10] ^ l0[gx+15] ^ l0[gx+20];
            assign c1[gx] = l1[gx] ^ l1[gx+5] ^ l1[gx+10] ^ l1[gx+15] ^ l1[gx+20];
            assign cg[gx] = lg[gx] ^ lg[gx+5] ^ lg[gx+10] ^ lg[gx+15] ^ lg[gx+20];
        end
        for (gx = 0; gx < 5; gx = gx + 1) begin : g_td
            localparam integer XP = (gx + 4) % 5;
            localparam integer XN = (gx + 1) % 5;
            assign d0[gx] = c0[XP] ^ {c0[XN][6:0], c0[XN][7]};
            assign d1[gx] = c1[XP] ^ {c1[XN][6:0], c1[XN][7]};
            assign dg[gx] = cg[XP] ^ {cg[XN][6:0], cg[XN][7]};
        end
        for (gy = 0; gy < 5; gy = gy + 1) begin : g_ta_y
            for (gx = 0; gx < 5; gx = gx + 1) begin : g_ta_x
                assign t0[gx + 5*gy] = l0[gx + 5*gy] ^ d0[gx];
                assign t1[gx + 5*gy] = l1[gx + 5*gy] ^ d1[gx];
                assign tg[gx + 5*gy] = lg[gx + 5*gy] ^ dg[gx];
            end
        end
        assign b0[0] = t0[0]; assign b1[0] = t1[0]; assign bg[0] = tg[0];
        assign b0[10] = {t0[1][6:0], t0[1][7:7]}; assign b1[10] = {t1[1][6:0], t1[1][7:7]}; assign bg[10] = {tg[1][6:0], tg[1][7:7]};
        assign b0[20] = {t0[2][1:0], t0[2][7:2]}; assign b1[20] = {t1[2][1:0], t1[2][7:2]}; assign bg[20] = {tg[2][1:0], tg[2][7:2]};
        assign b0[5] = {t0[3][3:0], t0[3][7:4]}; assign b1[5] = {t1[3][3:0], t1[3][7:4]}; assign bg[5] = {tg[3][3:0], tg[3][7:4]};
        assign b0[15] = {t0[4][4:0], t0[4][7:5]}; assign b1[15] = {t1[4][4:0], t1[4][7:5]}; assign bg[15] = {tg[4][4:0], tg[4][7:5]};
        assign b0[16] = {t0[5][3:0], t0[5][7:4]}; assign b1[16] = {t1[5][3:0], t1[5][7:4]}; assign bg[16] = {tg[5][3:0], tg[5][7:4]};
        assign b0[1] = {t0[6][3:0], t0[6][7:4]}; assign b1[1] = {t1[6][3:0], t1[6][7:4]}; assign bg[1] = {tg[6][3:0], tg[6][7:4]};
        assign b0[11] = {t0[7][1:0], t0[7][7:2]}; assign b1[11] = {t1[7][1:0], t1[7][7:2]}; assign bg[11] = {tg[7][1:0], tg[7][7:2]};
        assign b0[21] = {t0[8][0:0], t0[8][7:1]}; assign b1[21] = {t1[8][0:0], t1[8][7:1]}; assign bg[21] = {tg[8][0:0], tg[8][7:1]};
        assign b0[6] = {t0[9][3:0], t0[9][7:4]}; assign b1[6] = {t1[9][3:0], t1[9][7:4]}; assign bg[6] = {tg[9][3:0], tg[9][7:4]};
        assign b0[7] = {t0[10][4:0], t0[10][7:5]}; assign b1[7] = {t1[10][4:0], t1[10][7:5]}; assign bg[7] = {tg[10][4:0], tg[10][7:5]};
        assign b0[17] = {t0[11][5:0], t0[11][7:6]}; assign b1[17] = {t1[11][5:0], t1[11][7:6]}; assign bg[17] = {tg[11][5:0], tg[11][7:6]};
        assign b0[2] = {t0[12][4:0], t0[12][7:5]}; assign b1[2] = {t1[12][4:0], t1[12][7:5]}; assign bg[2] = {tg[12][4:0], tg[12][7:5]};
        assign b0[12] = {t0[13][6:0], t0[13][7:7]}; assign b1[12] = {t1[13][6:0], t1[13][7:7]}; assign bg[12] = {tg[13][6:0], tg[13][7:7]};
        assign b0[22] = {t0[14][0:0], t0[14][7:1]}; assign b1[22] = {t1[14][0:0], t1[14][7:1]}; assign bg[22] = {tg[14][0:0], tg[14][7:1]};
        assign b0[23] = {t0[15][6:0], t0[15][7:7]}; assign b1[23] = {t1[15][6:0], t1[15][7:7]}; assign bg[23] = {tg[15][6:0], tg[15][7:7]};
        assign b0[8] = {t0[16][2:0], t0[16][7:3]}; assign b1[8] = {t1[16][2:0], t1[16][7:3]}; assign bg[8] = {tg[16][2:0], tg[16][7:3]};
        assign b0[18] = {t0[17][0:0], t0[17][7:1]}; assign b1[18] = {t1[17][0:0], t1[17][7:1]}; assign bg[18] = {tg[17][0:0], tg[17][7:1]};
        assign b0[3] = {t0[18][2:0], t0[18][7:3]}; assign b1[3] = {t1[18][2:0], t1[18][7:3]}; assign bg[3] = {tg[18][2:0], tg[18][7:3]};
        assign b0[13] = t0[19]; assign b1[13] = t1[19]; assign bg[13] = tg[19];
        assign b0[14] = {t0[20][5:0], t0[20][7:6]}; assign b1[14] = {t1[20][5:0], t1[20][7:6]}; assign bg[14] = {tg[20][5:0], tg[20][7:6]};
        assign b0[24] = {t0[21][5:0], t0[21][7:6]}; assign b1[24] = {t1[21][5:0], t1[21][7:6]}; assign bg[24] = {tg[21][5:0], tg[21][7:6]};
        assign b0[9] = {t0[22][2:0], t0[22][7:3]}; assign b1[9] = {t1[22][2:0], t1[22][7:3]}; assign bg[9] = {tg[22][2:0], tg[22][7:3]};
        assign b0[19] = t0[23]; assign b1[19] = t1[23]; assign bg[19] = tg[23];
        assign b0[4] = {t0[24][1:0], t0[24][7:2]}; assign b1[4] = {t1[24][1:0], t1[24][7:2]}; assign bg[4] = {tg[24][1:0], tg[24][7:2]};
        for (gy = 0; gy < 5; gy = gy + 1) begin : g_chi_y
            for (gx = 0; gx < 5; gx = gx + 1) begin : g_chi_x
                localparam integer IDX  = gx + 5*gy;
                localparam integer IDX1 = ((gx + 1) % 5) + 5*gy;
                localparam integer IDX2 = ((gx + 2) % 5) + 5*gy;
                wire [7:0] zm   = z_mask[IDX*8 +: 8];
                wire [7:0] o0_c = b0[IDX] ^ ((~b0[IDX1]) & b0[IDX2]) ^ (((~b0[IDX1]) & b1[IDX2]) ^ zm);
                wire [7:0] o1_c = b1[IDX] ^ (b1[IDX1] & b1[IDX2]) ^ ((b1[IDX1] & b0[IDX2]) ^ zm);
                wire [7:0] og_c = bg[IDX] ^ ((~bg[IDX1]) & bg[IDX2]);
                if (IDX == 0) begin : g_i0
                    assign out0[7:0] = o0_c ^ rc;
                    assign outg[7:0] = og_c ^ rc;
                end else begin : g_in
                    assign out0[IDX*8 +: 8] = o0_c;
                    assign outg[IDX*8 +: 8] = og_c;
                end
                assign out1[IDX*8 +: 8] = o1_c;
            end
        end
    endgenerate
    assign miter_fail = ((out0 ^ out1) !== outg);
endmodule
