`timescale 1ns/1ps
module w4a8_dequant_mac_tb;
    reg         clk, rst_n, valid_in;
    reg  [3:0]  w4_in, s4_in;
    reg  [7:0]  a8_in;
    reg  [31:0] acc_in;
    wire        valid_out, sat_flag, zero_skipped;
    wire [31:0] acc_out;

    w4a8_dequant_mac dut (
        .clk          (clk),
        .rst_n        (rst_n),
        .valid_in     (valid_in),
        .w4_in        (w4_in),
        .s4_in        (s4_in),
        .a8_in        (a8_in),
        .acc_in       (acc_in),
        .valid_out    (valid_out),
        .acc_out      (acc_out),
        .sat_flag     (sat_flag),
        .zero_skipped (zero_skipped)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;
    reg signed [32:0] exp_sum;
    reg [31:0] exp_acc;
    reg        exp_sat;
    reg        exp_zskip;
    reg signed [4:0] w4_s, s4_s;
    reg signed [7:0] a8_s;
    reg signed [31:0] acc_s;

    task run_vec;
        input [3:0]  tw4;
        input [3:0]  ts4;
        input [7:0]  ta8;
        input [31:0] tacc;
        begin
            valid_in = 1'b1;
            w4_in    = tw4;
            s4_in    = ts4;
            a8_in    = ta8;
            acc_in   = tacc;
            @(posedge clk); #1;
            valid_in = 1'b0;
            repeat (3) begin @(posedge clk); #1; end

            w4_s  = {tw4[3], tw4};
            s4_s  = {1'b0, ts4};
            a8_s  = ta8;
            acc_s = tacc;
            exp_zskip = (tw4 == 4'd0) || (ts4 == 4'd0);
            exp_sum = $signed({acc_s[31], acc_s}) + ($signed(w4_s) * $signed(s4_s) * $signed(a8_s));
            if (exp_sum > 33'sd2147483647) begin
                exp_acc = 32'h7FFF_FFFF;
                exp_sat = 1'b1;
            end else if (exp_sum < -33'sd2147483648) begin
                exp_acc = 32'h8000_0000;
                exp_sat = 1'b1;
            end else begin
                exp_acc = exp_sum[31:0];
                exp_sat = 1'b0;
            end

            if (valid_out !== 1'b1 || acc_out !== exp_acc || sat_flag !== exp_sat || zero_skipped !== exp_zskip) begin
                $display("W4A8_MAC_COSIM_FAIL: w4=%0h s4=%0h a8=%0h acc=%0h got=%0h (sat=%b z=%b) exp=%0h (sat=%b z=%b)",
                    tw4, ts4, ta8, tacc, acc_out, sat_flag, zero_skipped, exp_acc, exp_sat, exp_zskip);
                errors = errors + 1;
            end
        end
    endtask

    initial begin
        errors = 0;
        lfsr = 32'hA48F_2301;
        rst_n = 1'b0; valid_in = 1'b0;
        w4_in = 4'd0; s4_in = 4'd0; a8_in = 8'd0; acc_in = 32'd0;
        repeat (3) @(posedge clk); #1;
        rst_n = 1'b1; @(posedge clk); #1;

        // Directed edge cases: Lean 4 witnesses, positive/negative saturation, zero-weight & zero-scale
        run_vec(4'h9, 4'd12, 8'd100, 32'd500);          // -7 * 12 * 100 + 500 = -7900
        run_vec(4'h7, 4'd15, 8'd127, 32'h7FFF_FFF8);    // +INT32 saturation
        run_vec(4'h8, 4'd15, 8'd127, 32'h8000_0008);    // -INT32 saturation (-8 * 15 * 127)
        run_vec(4'h0, 4'd15, 8'h80,  32'h1234_5678);    // zero weight skip
        run_vec(4'h7, 4'd0,  8'h7F,  32'hDEAD_BEEF);    // zero scale skip

        for (i = 0; i < 507; i = i + 1) begin
            lfsr = {lfsr[30:0], lfsr[31] ^ lfsr[21] ^ lfsr[1] ^ lfsr[0]};
            run_vec(lfsr[3:0], lfsr[7:4], lfsr[15:8],
                (i % 16 == 0) ? 32'h7FFF_F000 :
                (i % 16 == 1) ? 32'h8000_1000 : {lfsr[15:0], lfsr[31:16]});
        end

        if (errors == 0) begin
            $display("W4A8_MAC_COSIM_PASS: 512 5nm W4A8 fused INT4-dequant saturating MAC vectors verified");
        end else begin
            $display("W4A8_MAC_COSIM_FAIL: %0d errors detected", errors);
        end
        $finish;
    end
endmodule
