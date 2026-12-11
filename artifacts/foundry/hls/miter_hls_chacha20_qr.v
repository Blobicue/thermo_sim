// ============================================================================
// Auto-Generated Yosys SAT Equivalence Miter for `hls_chacha20_qr`
// Proves pipelined HLS RTL === combinational `.th` golden spec across ALL inputs!
// ============================================================================
`timescale 1ns/1ps

module hls_chacha20_qr_golden (
    input  wire [31:0] in_l1_0,
    input  wire [31:0] in_l1_1,
    input  wire [31:0] in_l1_2,
    input  wire [31:0] in_l1_3,
    output wire [31:0] out_l1_4,
    output wire [31:0] out_l1_5,
    output wire [31:0] out_l1_6,
    output wire [31:0] out_l1_7
);
    wire [31:0] g_n5 = (in_l1_0 + in_l1_1);
    wire [31:0] g_n6 = (in_l1_3 ^ g_n5);
    wire [31:0] g_n7 = {g_n6[15:0], g_n6[31:16]};
    wire [31:0] g_n8 = (in_l1_2 + g_n7);
    wire [31:0] g_n9 = (in_l1_1 ^ g_n8);
    wire [31:0] g_n10 = {g_n9[19:0], g_n9[31:20]};
    wire [31:0] g_n11 = (g_n5 + g_n10);
    wire [31:0] g_n12 = (g_n7 ^ g_n11);
    wire [31:0] g_n13 = {g_n12[23:0], g_n12[31:24]};
    wire [31:0] g_n14 = (g_n8 + g_n13);
    wire [31:0] g_n15 = (g_n10 ^ g_n14);
    wire [31:0] g_n16 = {g_n15[24:0], g_n15[31:25]};
    assign out_l1_4 = g_n11;
    assign out_l1_5 = g_n16;
    assign out_l1_6 = g_n14;
    assign out_l1_7 = g_n13;
endmodule

module miter_hls_chacha20_qr (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire [31:0] in_l1_0,
    input  wire [31:0] in_l1_1,
    input  wire [31:0] in_l1_2,
    input  wire [31:0] in_l1_3,
    output wire        miter_fail
);
    wire dut_valid;
    wire [31:0] dut_out_4;
    wire [31:0] gold_comb_4;
    reg  [31:0] gold_d0_4;
    reg  [31:0] gold_d1_4;
    reg  [31:0] gold_d2_4;
    reg  [31:0] gold_d3_4;
    wire [31:0] dut_out_5;
    wire [31:0] gold_comb_5;
    reg  [31:0] gold_d0_5;
    reg  [31:0] gold_d1_5;
    reg  [31:0] gold_d2_5;
    reg  [31:0] gold_d3_5;
    wire [31:0] dut_out_6;
    wire [31:0] gold_comb_6;
    reg  [31:0] gold_d0_6;
    reg  [31:0] gold_d1_6;
    reg  [31:0] gold_d2_6;
    reg  [31:0] gold_d3_6;
    wire [31:0] dut_out_7;
    wire [31:0] gold_comb_7;
    reg  [31:0] gold_d0_7;
    reg  [31:0] gold_d1_7;
    reg  [31:0] gold_d2_7;
    reg  [31:0] gold_d3_7;
    reg         v_d0;
    reg         v_d1;
    reg         v_d2;
    reg         v_d3;

    hls_chacha20_qr u_dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .in_l1_0(in_l1_0),
        .in_l1_1(in_l1_1),
        .in_l1_2(in_l1_2),
        .in_l1_3(in_l1_3),
        .out_l1_4(dut_out_4),
        .out_l1_5(dut_out_5),
        .out_l1_6(dut_out_6),
        .out_l1_7(dut_out_7),
        .valid_out(dut_valid)
    );

    hls_chacha20_qr_golden u_gold (
        .in_l1_0(in_l1_0),
        .in_l1_1(in_l1_1),
        .in_l1_2(in_l1_2),
        .in_l1_3(in_l1_3),
        .out_l1_4(gold_comb_4),
        .out_l1_5(gold_comb_5),
        .out_l1_6(gold_comb_6),
        .out_l1_7(gold_comb_7)
    );

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_d0 <= 1'b0;
            gold_d0_4 <= 32'd0;
            gold_d0_5 <= 32'd0;
            gold_d0_6 <= 32'd0;
            gold_d0_7 <= 32'd0;
            v_d1 <= 1'b0;
            gold_d1_4 <= 32'd0;
            gold_d1_5 <= 32'd0;
            gold_d1_6 <= 32'd0;
            gold_d1_7 <= 32'd0;
            v_d2 <= 1'b0;
            gold_d2_4 <= 32'd0;
            gold_d2_5 <= 32'd0;
            gold_d2_6 <= 32'd0;
            gold_d2_7 <= 32'd0;
            v_d3 <= 1'b0;
            gold_d3_4 <= 32'd0;
            gold_d3_5 <= 32'd0;
            gold_d3_6 <= 32'd0;
            gold_d3_7 <= 32'd0;
        end else begin
            v_d0 <= valid_in;
            gold_d0_4 <= gold_comb_4;
            gold_d0_5 <= gold_comb_5;
            gold_d0_6 <= gold_comb_6;
            gold_d0_7 <= gold_comb_7;
            v_d1 <= v_d0;
            gold_d1_4 <= gold_d0_4;
            gold_d1_5 <= gold_d0_5;
            gold_d1_6 <= gold_d0_6;
            gold_d1_7 <= gold_d0_7;
            v_d2 <= v_d1;
            gold_d2_4 <= gold_d1_4;
            gold_d2_5 <= gold_d1_5;
            gold_d2_6 <= gold_d1_6;
            gold_d2_7 <= gold_d1_7;
            v_d3 <= v_d2;
            gold_d3_4 <= gold_d2_4;
            gold_d3_5 <= gold_d2_5;
            gold_d3_6 <= gold_d2_6;
            gold_d3_7 <= gold_d2_7;
        end
    end

    assign miter_fail = ~((dut_valid == v_d3) && (!v_d3 || (dut_out_4 == gold_d3_4)) && (!v_d3 || (dut_out_5 == gold_d3_5)) && (!v_d3 || (dut_out_6 == gold_d3_6)) && (!v_d3 || (dut_out_7 == gold_d3_7)));
endmodule
