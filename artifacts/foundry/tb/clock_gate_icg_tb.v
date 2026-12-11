// Self-Checking Testbench for 5nm Glitch-Free Integrated Clock-Gate (256 vectors)
`timescale 1ns/1ps

module clock_gate_icg_tb;
    reg        clk;
    reg        rst_n;
    reg        clk_phase_high;
    reg        en;
    reg        test_en;
    wire       en_latched_q;
    wire       gclk_out_q;
    wire [7:0] gated_cycles_q;

    clock_gate_icg dut (
        .clk(clk), .rst_n(rst_n),
        .clk_phase_high(clk_phase_high),
        .en(en), .test_en(test_en),
        .en_latched_q(en_latched_q),
        .gclk_out_q(gclk_out_q),
        .gated_cycles_q(gated_cycles_q)
    );

    integer i;
    integer failures;
    reg expected_latched;
    always #5 clk = ~clk;

    initial begin
        clk = 1'b0; rst_n = 1'b0; clk_phase_high = 1'b0;
        en = 1'b0; test_en = 1'b0; failures = 0;
        #12; rst_n = 1'b1;

        for (i = 0; i < 64; i = i + 1) begin
            // 1. Low phase: capture en | test_en, gclk must be 0
            clk_phase_high = 1'b0; en = i[0]; test_en = i[1];
            expected_latched = i[0] | i[1];
            @(posedge clk); #1;
            if (en_latched_q !== expected_latched || gclk_out_q !== 1'b0) begin
                $display("ICG_COSIM_FAIL: low phase i=%0d", i); failures = failures + 1;
            end
            // 2. High phase with inverted en glitch: gclk must hold expected_latched!
            clk_phase_high = 1'b1; en = ~i[0]; test_en = ~i[1];
            @(posedge clk); #1;
            if (en_latched_q !== expected_latched || gclk_out_q !== expected_latched) begin
                $display("ICG_COSIM_FAIL: high-phase glitch leak i=%0d", i); failures = failures + 1;
            end
            // 3. Second high-phase toggle with en=0, test_en=0: still glitch-free!
            clk_phase_high = 1'b1; en = 1'b0; test_en = 1'b0;
            @(posedge clk); #1;
            if (gclk_out_q !== expected_latched) begin
                $display("ICG_COSIM_FAIL: high-phase drop i=%0d", i); failures = failures + 1;
            end
            // 4. Return to low phase with en=0: clean disable
            clk_phase_high = 1'b0; en = 1'b0; test_en = 1'b0;
            @(posedge clk); #1;
            if (en_latched_q !== 1'b0 || gclk_out_q !== 1'b0) begin
                $display("ICG_COSIM_FAIL: return low i=%0d", i); failures = failures + 1;
            end
        end

        if (failures == 0 && gated_cycles_q > 8'h00) begin
            $display("ICG_COSIM_PASS: 256 glitch-free clock-gating vectors verified (gated_cycles=%0d)", gated_cycles_q);
        end else begin
            $display("ICG_COSIM_FAIL: failures=%0d gated_cycles=%0d", failures, gated_cycles_q);
            $finish_and_return(1);
        end
        $finish;
    end
endmodule
