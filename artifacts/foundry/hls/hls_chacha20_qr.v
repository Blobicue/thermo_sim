// ============================================================================
// Auto-Synthesized 5nm Pipelined HLS Accelerator from ThermoLang (.th)
// Source Kernel : ChaCha20 Quarter-Round (.th)
// Pipeline      : 4 ASAP stages, Initiation Interval (II) = 1
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys+ABC clean)
// ============================================================================
`timescale 1ns/1ps

module hls_chacha20_qr (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire [31:0] in_l1_0,
    input  wire [31:0] in_l1_1,
    input  wire [31:0] in_l1_2,
    input  wire [31:0] in_l1_3,
    output reg  [31:0] out_l1_4,
    output reg  [31:0] out_l1_5,
    output reg  [31:0] out_l1_6,
    output reg  [31:0] out_l1_7,
    output reg         valid_out
);
    reg [2:0] valid_pipe;
    reg [31:0] r_n2_s1;
    reg [31:0] r_n3_s1;
    reg [31:0] r_n5_s1;
    reg [31:0] r_n5_s2;
    reg [31:0] r_n7_s1;
    reg [31:0] r_n7_s2;
    reg [31:0] r_n8_s2;
    reg [31:0] r_n8_s3;
    reg [31:0] r_n10_s2;
    reg [31:0] r_n10_s3;
    reg [31:0] r_n11_s3;
    reg [31:0] r_n13_s3;

    wire [31:0] w_n5 = (in_l1_0 + in_l1_1);
    wire [31:0] w_n6 = (in_l1_3 ^ w_n5);
    wire [31:0] w_n7 = {w_n6[15:0], w_n6[31:16]};
    wire [31:0] w_n8 = (r_n3_s1 + r_n7_s1);
    wire [31:0] w_n9 = (r_n2_s1 ^ w_n8);
    wire [31:0] w_n10 = {w_n9[19:0], w_n9[31:20]};
    wire [31:0] w_n11 = (r_n5_s2 + r_n10_s2);
    wire [31:0] w_n12 = (r_n7_s2 ^ w_n11);
    wire [31:0] w_n13 = {w_n12[23:0], w_n12[31:24]};
    wire [31:0] w_n14 = (r_n8_s3 + r_n13_s3);
    wire [31:0] w_n15 = (r_n10_s3 ^ w_n14);
    wire [31:0] w_n16 = {w_n15[24:0], w_n15[31:25]};

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_pipe <= 3'd0;
            valid_out <= 1'b0;
            r_n2_s1 <= 32'd0;
            r_n3_s1 <= 32'd0;
            r_n5_s1 <= 32'd0;
            r_n5_s2 <= 32'd0;
            r_n7_s1 <= 32'd0;
            r_n7_s2 <= 32'd0;
            r_n8_s2 <= 32'd0;
            r_n8_s3 <= 32'd0;
            r_n10_s2 <= 32'd0;
            r_n10_s3 <= 32'd0;
            r_n11_s3 <= 32'd0;
            r_n13_s3 <= 32'd0;
            out_l1_4 <= 32'd0;
            out_l1_5 <= 32'd0;
            out_l1_6 <= 32'd0;
            out_l1_7 <= 32'd0;
        end else begin
            valid_pipe <= {valid_pipe[1:0], valid_in};
            valid_out <= valid_pipe[2];
            r_n2_s1 <= in_l1_1;
            r_n3_s1 <= in_l1_2;
            r_n5_s1 <= w_n5;
            r_n5_s2 <= r_n5_s1;
            r_n7_s1 <= w_n7;
            r_n7_s2 <= r_n7_s1;
            r_n8_s2 <= w_n8;
            r_n8_s3 <= r_n8_s2;
            r_n10_s2 <= w_n10;
            r_n10_s3 <= r_n10_s2;
            r_n11_s3 <= w_n11;
            r_n13_s3 <= w_n13;
            out_l1_4 <= r_n11_s3;
            out_l1_5 <= w_n16;
            out_l1_6 <= w_n14;
            out_l1_7 <= r_n13_s3;
        end
    end
endmodule
