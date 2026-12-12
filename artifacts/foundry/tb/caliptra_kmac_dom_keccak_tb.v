`timescale 1ns/1ps
// Self-Checking Co-Simulation Testbench for `caliptra_kmac_dom_keccak`
// Verifies 512 randomized masked vectors match `caliptra_kmac_unmasked_keccak` bit-exactly.
module caliptra_kmac_dom_keccak_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg valid_in = 1'b0;
    reg [7:0] a0_0, a0_1, a0_2, a0_3, a0_4;
    reg [7:0] a1_0, a1_1, a1_2, a1_3, a1_4;
    reg [7:0] z0, z1, z2, z3, z4, rc;
    wire valid_out;
    wire [7:0] c0_0, c0_1, c0_2, c0_3, c0_4;
    wire [7:0] c1_0, c1_1, c1_2, c1_3, c1_4;
    wire [7:0] ref_o0, ref_o1, ref_o2, ref_o3, ref_o4;

    caliptra_kmac_dom_keccak dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a0_0(a0_0), .a0_1(a0_1), .a0_2(a0_2), .a0_3(a0_3), .a0_4(a0_4),
        .a1_0(a1_0), .a1_1(a1_1), .a1_2(a1_2), .a1_3(a1_3), .a1_4(a1_4),
        .z0(z0), .z1(z1), .z2(z2), .z3(z3), .z4(z4), .rc(rc),
        .valid_out(valid_out),
        .c0_0(c0_0), .c0_1(c0_1), .c0_2(c0_2), .c0_3(c0_3), .c0_4(c0_4),
        .c1_0(c1_0), .c1_1(c1_1), .c1_2(c1_2), .c1_3(c1_3), .c1_4(c1_4)
    );

    caliptra_kmac_unmasked_keccak golden (
        .s0(a0_0 ^ a1_0), .s1(a0_1 ^ a1_1), .s2(a0_2 ^ a1_2),
        .s3(a0_3 ^ a1_3), .s4(a0_4 ^ a1_4), .rc(rc),
        .o0(ref_o0), .o1(ref_o1), .o2(ref_o2), .o3(ref_o3), .o4(ref_o4)
    );

    always #5 clk = ~clk;

    integer i, fails;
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
        prng = 32'hC411_97EA;
        a0_0 = 0; a0_1 = 0; a0_2 = 0; a0_3 = 0; a0_4 = 0;
        a1_0 = 0; a1_1 = 0; a1_2 = 0; a1_3 = 0; a1_4 = 0;
        z0 = 0; z1 = 0; z2 = 0; z3 = 0; z4 = 0; rc = 8'h01;

        @(negedge clk);
        rst_n = 1'b1;

        for (i = 0; i < 512; i = i + 1) begin
            prng = lcg_next(prng); a0_0 = prng[23:16]; a1_0 = prng[15:8]; z0 = prng[7:0];
            prng = lcg_next(prng); a0_1 = prng[23:16]; a1_1 = prng[15:8]; z1 = prng[7:0];
            prng = lcg_next(prng); a0_2 = prng[23:16]; a1_2 = prng[15:8]; z2 = prng[7:0];
            prng = lcg_next(prng); a0_3 = prng[23:16]; a1_3 = prng[15:8]; z3 = prng[7:0];
            prng = lcg_next(prng); a0_4 = prng[23:16]; a1_4 = prng[15:8]; z4 = prng[7:0];
            prng = lcg_next(prng); rc   = prng[7:0];
            valid_in = 1'b1;
            #1;
            exp0 = ref_o0; exp1 = ref_o1; exp2 = ref_o2; exp3 = ref_o3; exp4 = ref_o4;
            @(posedge clk);
            @(posedge clk);
            @(posedge clk);
            #1;
            if (!valid_out ||
                (c0_0 ^ c1_0) !== exp0 || (c0_1 ^ c1_1) !== exp1 ||
                (c0_2 ^ c1_2) !== exp2 || (c0_3 ^ c1_3) !== exp3 || (c0_4 ^ c1_4) !== exp4) begin
                $display("FAIL vec=%0d", i);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: caliptra_kmac_dom_keccak 512/512 bit-exact OpenTitan KMAC 2-share co-simulation");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
