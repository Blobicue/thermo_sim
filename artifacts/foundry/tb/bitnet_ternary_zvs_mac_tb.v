`timescale 1ns/1ps
module bitnet_ternary_zvs_mac_tb;
    reg         clk, rst_n, valid_in, ad_bal_mode, w_pos, w_neg;
    reg  [7:0]  a8_in;
    reg  [31:0] acc_in;
    wire        valid_out, sat_flag, zero_skipped;
    wire [31:0] acc_out;
    wire [3:0]  w_rail_quad;
    wire [7:0]  a_rail_pos, a_rail_neg;
    wire [4:0]  rail_weight;

    bitnet_ternary_zvs_mac dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in), .ad_bal_mode(ad_bal_mode),
        .w_pos(w_pos), .w_neg(w_neg), .a8_in(a8_in), .acc_in(acc_in),
        .valid_out(valid_out), .acc_out(acc_out), .sat_flag(sat_flag),
        .zero_skipped(zero_skipped), .w_rail_quad(w_rail_quad),
        .a_rail_pos(a_rail_pos), .a_rail_neg(a_rail_neg), .rail_weight(rail_weight)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;
    integer w_int, a_int;
    reg signed [32:0] ref_sum;
    reg [31:0] exp_acc;
    reg exp_sat;

    task run_vec;
        input        t_bal;
        input        t_wp;
        input        t_wn;
        input [7:0]  t_a8;
        input [31:0] t_acc;
        begin
            ad_bal_mode = t_bal;
            w_pos       = t_wp;
            w_neg       = t_wn;
            a8_in       = t_a8;
            acc_in      = t_acc;
            valid_in    = 1'b1;
            @(posedge clk);
            #1;
            w_int = (t_wp && !t_wn) ? 1 : ((!t_wp && t_wn) ? -1 : 0);
            a_int = $signed(t_a8);
            ref_sum = $signed({t_acc[31], t_acc}) + (w_int * a_int);
            if (ref_sum > 33'sd2147483647) begin
                exp_acc = 32'h7FFF_FFFF;
                exp_sat = (w_int != 0);
            end else if (ref_sum < -33'sd2147483648) begin
                exp_acc = 32'h8000_0000;
                exp_sat = (w_int != 0);
            end else begin
                exp_acc = ref_sum[31:0];
                exp_sat = 1'b0;
            end
            if (valid_out !== 1'b1 || zero_skipped !== (w_int == 0) || acc_out !== exp_acc || sat_flag !== exp_sat) begin
                $display("FAIL vec bal=%0d wp=%0d wn=%0d a=%0d acc=%h got=%h exp=%h",
                         t_bal, t_wp, t_wn, a_int, t_acc, acc_out, exp_acc);
                errors = errors + 1;
            end
            if (t_bal && ((a_rail_pos ^ a_rail_neg) !== 8'hFF || w_rail_quad == 4'd0 || rail_weight !== 5'd10)) begin
                $display("FAIL AD_BAL rail_weight=%0d (expected 10)", rail_weight);
                errors = errors + 1;
            end
            if (!t_bal && w_int == 0 && rail_weight !== 5'd0) begin
                $display("FAIL Sparse w=0 rail_weight=%0d (expected 0)", rail_weight);
                errors = errors + 1;
            end
        end
    endtask

    initial begin
        errors = 0;
        lfsr = 32'hB17E_7391;
        rst_n = 1'b0;
        valid_in = 1'b0;
        ad_bal_mode = 1'b0;
        w_pos = 1'b0;
        w_neg = 1'b0;
        a8_in = 8'd0;
        acc_in = 32'd0;
        repeat (2) @(posedge clk);
        rst_n = 1'b1;

        // Directed saturation & -1 * -128 = +128 edge cases
        run_vec(1'b1, 1'b1, 1'b0, 8'h7F, 32'h7FFF_FFF0);
        run_vec(1'b1, 1'b0, 1'b1, 8'h80, 32'h7FFF_FFC0);
        run_vec(1'b1, 1'b0, 1'b1, 8'h7F, 32'h8000_0010);
        run_vec(1'b1, 1'b0, 1'b0, 8'hAA, 32'h1234_5678);
        run_vec(1'b0, 1'b0, 1'b0, 8'h5A, 32'hCAFE_BABE);
        run_vec(1'b0, 1'b1, 1'b0, 8'h5A, 32'h0000_0010);

        // 512 randomized vectors across both modes
        for (i = 0; i < 512; i = i + 1) begin
            lfsr = {lfsr[30:0], lfsr[31] ^ lfsr[21] ^ lfsr[1] ^ lfsr[0]};
            run_vec(i[0], lfsr[0], lfsr[1], lfsr[9:2], {lfsr[15:0], lfsr[31:16]});
        end

        if (errors == 0) begin
            $display("PASS: bitnet_ternary_zvs_mac_tb (518 vectors, SAT-24 & AD_BAL const-10 exact)");
            $finish;
        end else begin
            $display("FAIL: bitnet_ternary_zvs_mac_tb (%0d errors)", errors);
            $fatal(1);
        end
    end
endmodule
