`timescale 1ns/1ps
// Self-Checking Co-Simulation Testbench for `dom_transition_safe_reg` vs `dom_transition_leak_reg`
module dom_transition_reg_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg phase = 1'b0;
    reg a0 = 1'b0, a1 = 1'b0, b0 = 1'b0, b1 = 1'b0, z0 = 1'b0, z1 = 1'b0;
    wire l_q0, l_q1, l_bus;
    wire s_q0, s_q1, s_bus_m, s_bus_k;

    dom_transition_leak_reg dut_leak (
        .clk(clk), .rst_n(rst_n), .phase(phase),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(l_q0), .q1(l_q1), .shared_bus(l_bus)
    );

    dom_transition_safe_reg dut_safe (
        .clk(clk), .rst_n(rst_n), .phase(phase),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0), .z1(z1),
        .q0(s_q0), .q1(s_q1),
        .shared_bus_masked(s_bus_m), .shared_bus_mask(s_bus_k)
    );

    always #5 clk = ~clk;

    integer i, fails;
    reg exp_prod, exp_bus;
    reg [31:0] prng;

    initial begin
        fails = 0;
        prng = 32'h70A5_1710;
        @(negedge clk);
        rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            prng  = (prng * 32'd1664525) + 32'd1013904223;
            phase = prng[0];
            a0    = prng[1];
            a1    = prng[2];
            b0    = prng[3];
            b1    = prng[4];
            z0    = prng[5];
            z1    = prng[6];
            exp_prod = (a0 ^ a1) & (b0 ^ b1);
            exp_bus  = phase ? a1 : a0;

            @(posedge clk);
            @(posedge clk);
            #1;
            if ((s_q0 ^ s_q1) !== exp_prod) begin
                $display("FAIL vec %0d: safe prod=%b exp=%b", i, (s_q0 ^ s_q1), exp_prod);
                fails = fails + 1;
            end
            if ((l_q0 ^ l_q1) !== exp_prod) begin
                $display("FAIL vec %0d: leak prod=%b exp=%b", i, (l_q0 ^ l_q1), exp_prod);
                fails = fails + 1;
            end
            if ((s_bus_m ^ s_bus_k) !== exp_bus) begin
                $display("FAIL vec %0d: safe bus=%b exp=%b", i, (s_bus_m ^ s_bus_k), exp_bus);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: dom_transition_safe_reg 256/256 bit-exact DOM + remasked bus co-simulation");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
