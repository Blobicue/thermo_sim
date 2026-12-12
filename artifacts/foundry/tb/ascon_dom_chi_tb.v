`timescale 1ns/1ps
// Self-Checking Co-Simulation Testbench for `ascon_dom_chi` (NIST SP 800-232 Ascon S-Box)
// Verifies 512 randomized masked vectors match `ascon_unmasked_chi` bit-exactly.
module ascon_dom_chi_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg valid_in = 1'b0;
    reg [7:0] a0_0, a0_1, a0_2, a0_3, a0_4;
    reg [7:0] a1_0, a1_1, a1_2, a1_3, a1_4;
    reg [7:0] z0, z1, z2, z3, z4;
    wire valid_out;
    wire [7:0] c0_0, c0_1, c0_2, c0_3, c0_4;
    wire [7:0] c1_0, c1_1, c1_2, c1_3, c1_4;

    wire [7:0] ref_y0, ref_y1, ref_y2, ref_y3, ref_y4;

    ascon_dom_chi dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a0_0(a0_0), .a0_1(a0_1), .a0_2(a0_2), .a0_3(a0_3), .a0_4(a0_4),
        .a1_0(a1_0), .a1_1(a1_1), .a1_2(a1_2), .a1_3(a1_3), .a1_4(a1_4),
        .z0(z0), .z1(z1), .z2(z2), .z3(z3), .z4(z4),
        .valid_out(valid_out),
        .c0_0(c0_0), .c0_1(c0_1), .c0_2(c0_2), .c0_3(c0_3), .c0_4(c0_4),
        .c1_0(c1_0), .c1_1(c1_1), .c1_2(c1_2), .c1_3(c1_3), .c1_4(c1_4)
    );

    ascon_unmasked_chi golden (
        .a0(a0_0 ^ a1_0), .a1(a0_1 ^ a1_1), .a2(a0_2 ^ a1_2),
        .a3(a0_3 ^ a1_3), .a4(a0_4 ^ a1_4),
        .y0(ref_y0), .y1(ref_y1), .y2(ref_y2), .y3(ref_y3), .y4(ref_y4)
    );

    always #5 clk = ~clk;

    integer i;
    integer fails;
    reg [31:0] prng;
    reg [7:0] exp0, exp1, exp2, exp3, exp4;

    function [31:0] lcg_next;
        input [31:0] s;
        begin
            lcg_next = (s * 32'd1664525) + 32'd1013904223;
        end
    endfunction

    initial begin
        fails = 0;
        prng = 32'hA5C0_2321;
        a0_0 = 0; a0_1 = 0; a0_2 = 0; a0_3 = 0; a0_4 = 0;
        a1_0 = 0; a1_1 = 0; a1_2 = 0; a1_3 = 0; a1_4 = 0;
        z0 = 0; z1 = 0; z2 = 0; z3 = 0; z4 = 0;

        @(negedge clk);
        rst_n = 1'b1;

        for (i = 0; i < 512; i = i + 1) begin
            prng = lcg_next(prng); a0_0 = prng[23:16]; a1_0 = prng[15:8]; z0 = prng[7:0];
            prng = lcg_next(prng); a0_1 = prng[23:16]; a1_1 = prng[15:8]; z1 = prng[7:0];
            prng = lcg_next(prng); a0_2 = prng[23:16]; a1_2 = prng[15:8]; z2 = prng[7:0];
            prng = lcg_next(prng); a0_3 = prng[23:16]; a1_3 = prng[15:8]; z3 = prng[7:0];
            prng = lcg_next(prng); a0_4 = prng[23:16]; a1_4 = prng[15:8]; z4 = prng[7:0];
            valid_in = 1'b1;
            #1;
            exp0 = ref_y0; exp1 = ref_y1; exp2 = ref_y2; exp3 = ref_y3; exp4 = ref_y4;
            @(posedge clk);
            @(posedge clk);
            @(posedge clk);
            #1;
            if (!valid_out ||
                (c0_0 ^ c1_0) !== exp0 ||
                (c0_1 ^ c1_1) !== exp1 ||
                (c0_2 ^ c1_2) !== exp2 ||
                (c0_3 ^ c1_3) !== exp3 ||
                (c0_4 ^ c1_4) !== exp4) begin
                $display("FAIL vec=%0d got=%02x%02x%02x%02x%02x exp=%02x%02x%02x%02x%02x",
                    i,
                    c0_0 ^ c1_0, c0_1 ^ c1_1, c0_2 ^ c1_2, c0_3 ^ c1_3, c0_4 ^ c1_4,
                    exp0, exp1, exp2, exp3, exp4);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: ascon_dom_chi 512/512 bit-exact NIST SP 800-232 S-box co-simulation");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
