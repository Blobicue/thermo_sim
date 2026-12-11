`timescale 1ns/1ps
module hls_chacha20_qr_tb;
    reg clk, rst_n, valid_in;
    reg  [31:0] in_l1_0;
    reg  [31:0] in_l1_1;
    reg  [31:0] in_l1_2;
    reg  [31:0] in_l1_3;
    wire [31:0] out_l1_4;
    wire [31:0] out_l1_5;
    wire [31:0] out_l1_6;
    wire [31:0] out_l1_7;
    wire valid_out;

    hls_chacha20_qr dut (.clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .in_l1_0(in_l1_0),
        .in_l1_1(in_l1_1),
        .in_l1_2(in_l1_2),
        .in_l1_3(in_l1_3),
        .out_l1_4(out_l1_4),
        .out_l1_5(out_l1_5),
        .out_l1_6(out_l1_6),
        .out_l1_7(out_l1_7),
        .valid_out(valid_out));

    initial clk = 1'b0; always #5 clk = ~clk;
    initial begin
        rst_n = 1'b0; valid_in = 1'b0;
        in_l1_0 = 32'd0;
        in_l1_1 = 32'd0;
        in_l1_2 = 32'd0;
        in_l1_3 = 32'd0;
        repeat (3) @(posedge clk); #1; rst_n = 1'b1; @(posedge clk); #1;
        valid_in = 1'b1;
        in_l1_0 = 32'h11111111;
        in_l1_1 = 32'h01020304;
        in_l1_2 = 32'h9B8D6F43;
        in_l1_3 = 32'h01234567;
        @(posedge clk); #1; valid_in = 1'b0;
        repeat (3) begin @(posedge clk); #1; end
        if (valid_out === 1'b1 && out_l1_4 === 32'hEA2A92F4 && out_l1_5 === 32'hCB1CF8CE && out_l1_6 === 32'h4581472E && out_l1_7 === 32'h5881C4BB) begin
            $display("HLS_COSIM_PASS: hls_chacha20_qr verified bit-exact in 4 pipeline stages");
        end else begin
            $display("HLS_COSIM_FAIL: mismatch on hls_chacha20_qr");
        end
        $finish;
    end
endmodule
