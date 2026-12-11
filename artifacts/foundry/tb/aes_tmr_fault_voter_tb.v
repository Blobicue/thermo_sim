// Self-Checking Testbench for AES TMR Majority Voter & Dual-Rail Fault Trap (1024 vectors)
`timescale 1ns/1ps

module aes_tmr_fault_voter_tb;
    reg        clk;
    reg        rst_n;
    reg        use_dual_rail_trap;
    reg  [7:0] lane0;
    reg  [7:0] lane1;
    reg  [7:0] lane2;
    wire [7:0] out_byte_q;
    wire       fault_alarm_q;
    wire       tmr_masked_q;

    aes_tmr_fault_voter dut (
        .clk(clk), .rst_n(rst_n), .use_dual_rail_trap(use_dual_rail_trap),
        .lane0(lane0), .lane1(lane1), .lane2(lane2),
        .out_byte_q(out_byte_q), .fault_alarm_q(fault_alarm_q), .tmr_masked_q(tmr_masked_q)
    );

    integer i;
    integer failures;
    reg [7:0] fmask;
    always #5 clk = ~clk;

    initial begin
        clk = 1'b0; rst_n = 1'b0; use_dual_rail_trap = 1'b0;
        lane0 = 8'h00; lane1 = 8'h00; lane2 = 8'h00; failures = 0;
        #12; rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            fmask = (i[7:0] ^ 8'hA5) | 8'h01;
            // 1. TMR masks lane0 fault
            use_dual_rail_trap = 1'b0; lane0 = i[7:0] ^ fmask; lane1 = i[7:0]; lane2 = i[7:0];
            @(posedge clk); #1;
            if (out_byte_q !== i[7:0] || tmr_masked_q !== 1'b1) begin
                $display("TMR_COSIM_FAIL: lane0 i=%0d", i); failures = failures + 1;
            end
            // 2. TMR masks lane1 fault
            lane0 = i[7:0]; lane1 = i[7:0] ^ fmask; lane2 = i[7:0];
            @(posedge clk); #1;
            if (out_byte_q !== i[7:0] || tmr_masked_q !== 1'b1) begin
                $display("TMR_COSIM_FAIL: lane1 i=%0d", i); failures = failures + 1;
            end
            // 3. Dual-Rail Trap detects & zeroizes fault
            use_dual_rail_trap = 1'b1; lane0 = i[7:0] ^ fmask; lane1 = i[7:0]; lane2 = i[7:0];
            @(posedge clk); #1;
            if (out_byte_q !== 8'h00 || fault_alarm_q !== 1'b1) begin
                $display("TMR_COSIM_FAIL: dual_rail fault i=%0d", i); failures = failures + 1;
            end
            // 4. Dual-Rail fault-free pass
            lane0 = i[7:0]; lane1 = i[7:0];
            @(posedge clk); #1;
            if (out_byte_q !== i[7:0] || fault_alarm_q !== 1'b0) begin
                $display("TMR_COSIM_FAIL: dual_rail clean i=%0d", i); failures = failures + 1;
            end
        end

        if (failures == 0) begin
            $display("TMR_COSIM_PASS: 1024 fault-injection voter & trap vectors verified");
        end else begin
            $display("TMR_COSIM_FAIL: %0d failures", failures);
            $finish_and_return(1);
        end
        $finish;
    end
endmodule
