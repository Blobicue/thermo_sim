`timescale 1ns/1ps
module moe_top2_router_tb;
    reg        clk, rst_n, valid_in;
    reg  [1:0] src_chiplet;
    reg  [7:0] score_0, score_1, score_2, score_3;
    wire       valid_out;
    wire [1:0] expert_1, expert_2, ucie_cross_mask;
    wire [7:0] top1_score, top2_score;

    moe_top2_router dut (
        .clk             (clk),
        .rst_n           (rst_n),
        .valid_in        (valid_in),
        .src_chiplet     (src_chiplet),
        .score_0         (score_0),
        .score_1         (score_1),
        .score_2         (score_2),
        .score_3         (score_3),
        .valid_out       (valid_out),
        .expert_1        (expert_1),
        .expert_2        (expert_2),
        .top1_score      (top1_score),
        .top2_score      (top2_score),
        .ucie_cross_mask (ucie_cross_mask)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;

    function signed [7:0] pick_s;
        input [1:0] idx;
        input [7:0] a, b, c, d;
        begin
            case (idx)
                2'd0: pick_s = a;
                2'd1: pick_s = b;
                2'd2: pick_s = c;
                default: pick_s = d;
            endcase
        end
    endfunction

    task run_vec;
        input [1:0] src;
        input [7:0] s0, s1, s2, s3;
        reg signed [7:0] v1, v2, r0, r1, r2, r3;
        begin
            valid_in = 1'b1; src_chiplet = src;
            score_0 = s0; score_1 = s1; score_2 = s2; score_3 = s3;
            @(posedge clk); #1;
            valid_in = 1'b0;
            @(posedge clk); #1;

            v1 = pick_s(expert_1, s0, s1, s2, s3);
            v2 = pick_s(expert_2, s0, s1, s2, s3);
            r0 = s0; r1 = s1; r2 = s2; r3 = s3;
            if (valid_out !== 1'b1 || expert_1 === expert_2 ||
                top1_score !== v1[7:0] || top2_score !== v2[7:0] ||
                v1 < v2 || v1 < r0 || v1 < r1 || v1 < r2 || v1 < r3 ||
                (expert_1 != 2'd0 && v2 < r0) || (expert_1 != 2'd1 && v2 < r1) ||
                (expert_1 != 2'd2 && v2 < r2) || (expert_1 != 2'd3 && v2 < r3) ||
                ucie_cross_mask !== {(expert_2 != src), (expert_1 != src)}) begin
                $display("MOE_ROUTER_COSIM_FAIL: s=(%0d,%0d,%0d,%0d) got e1=%0d(%0d) e2=%0d(%0d)",
                    r0, r1, r2, r3, expert_1, v1, expert_2, v2);
                errors = errors + 1;
            end
        end
    endtask

    initial begin
        errors = 0;
        lfsr = 32'h50E2_2300;
        rst_n = 1'b0; valid_in = 1'b0; src_chiplet = 2'd0;
        score_0 = 8'd0; score_1 = 8'd0; score_2 = 8'd0; score_3 = 8'd0;
        repeat (3) @(posedge clk); #1;
        rst_n = 1'b1; @(posedge clk); #1;

        // Directed tie-breaking & negative signed logit witnesses (matching Lean 4 Sec 22)
        run_vec(2'd0, 8'd10, 8'd42, 8'hFB, 8'd42);     // (10, 42, -5, 42) -> (1, 3)
        run_vec(2'd2, 8'hF6, 8'hFD, 8'hEC, 8'hFF);     // (-10, -3, -20, -1) -> (3, 1)
        run_vec(2'd1, 8'h80, 8'h80, 8'h80, 8'h80);     // all-min tie -> (0, 1)
        run_vec(2'd3, 8'h7F, 8'h7F, 8'h7F, 8'h7F);     // all-max tie -> (0, 1)

        for (i = 0; i < 508; i = i + 1) begin
            lfsr = {lfsr[30:0], lfsr[31] ^ lfsr[21] ^ lfsr[1] ^ lfsr[0]};
            run_vec(i[1:0], lfsr[7:0], lfsr[15:8], lfsr[23:16], lfsr[31:24]);
        end

        if (errors == 0) begin
            $display("MOE_ROUTER_COSIM_PASS: 512 5nm Top-2 MoE hardware expert router vectors verified");
        end else begin
            $display("MOE_ROUTER_COSIM_FAIL: %0d errors detected", errors);
        end
        $finish;
    end
endmodule
