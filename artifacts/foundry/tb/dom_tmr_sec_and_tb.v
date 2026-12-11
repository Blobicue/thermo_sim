// ============================================================================
// Co-Simulation Testbench for `dom_tmr_sec_and` (512 Randomized Masked Vectors)
// ============================================================================
`timescale 1ns/1ps

module dom_tmr_sec_and_tb;
    reg        clk, rst_n, valid_in;
    reg  [7:0] a0, a1, b0, b1, z_fresh;
    wire       valid_out, fault_alarm;
    wire [7:0] c0, c1;

    dom_tmr_sec_and dut (
        .clk         (clk),
        .rst_n       (rst_n),
        .valid_in    (valid_in),
        .a0          (a0),
        .a1          (a1),
        .b0          (b0),
        .b1          (b1),
        .z_fresh     (z_fresh),
        .valid_out   (valid_out),
        .c0          (c0),
        .c1          (c1),
        .fault_alarm (fault_alarm)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;
    reg [7:0]  exp;

    function [31:0] xorshift32;
        input [31:0] v;
        reg   [31:0] t;
        begin
            t = v ^ (v << 13);
            t = t ^ (t >> 17);
            xorshift32 = t ^ (t << 5);
        end
    endfunction

    initial begin
        errors = 0;
        lfsr = 32'hD0A7_3101;
        rst_n = 1'b0; valid_in = 1'b0;
        a0 = 8'd0; a1 = 8'd0; b0 = 8'd0; b1 = 8'd0; z_fresh = 8'd0;
        repeat (3) @(posedge clk);
        #1; rst_n = 1'b1;

        for (i = 0; i < 512; i = i + 1) begin
            lfsr = xorshift32(lfsr); a0 = lfsr[7:0];
            lfsr = xorshift32(lfsr); a1 = lfsr[7:0];
            lfsr = xorshift32(lfsr); b0 = lfsr[7:0];
            lfsr = xorshift32(lfsr); b1 = lfsr[7:0];
            lfsr = xorshift32(lfsr); z_fresh = lfsr[7:0];
            exp = (a0 ^ a1) & (b0 ^ b1);
            valid_in = 1'b1;
            @(posedge clk);
            #1; valid_in = 1'b0;
            @(posedge clk);
            #1;
            if (!valid_out || ((c0 ^ c1) !== exp) || (fault_alarm !== 1'b0)) begin
                $display("DOM_TMR_COSIM_FAIL: vec=%0d got=%02x exp=%02x alarm=%b valid=%b",
                         i, c0 ^ c1, exp, fault_alarm, valid_out);
                errors = errors + 1;
            end
        end

        if (errors == 0) begin
            $display("DOM_TMR_COSIM_PASS: 512/512 combined DOM+TMR masked vectors exact with 0 false alarms");
        end else begin
            $display("DOM_TMR_COSIM_FAIL: %0d errors", errors);
            $fatal;
        end
        $finish;
    end
endmodule
