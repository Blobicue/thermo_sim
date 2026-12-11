// ============================================================================
// Co-Simulation Testbench for `keccak_dom_chi` (512 Randomized 40-Bit Vectors)
// ============================================================================
`timescale 1ns/1ps

module keccak_dom_chi_tb;
    reg        clk, rst_n, valid_in;
    reg  [7:0] a0_0, a0_1, a0_2, a0_3, a0_4;
    reg  [7:0] a1_0, a1_1, a1_2, a1_3, a1_4;
    reg  [7:0] z0, z1, z2, z3, z4;
    wire       valid_out;
    wire [7:0] c0_0, c0_1, c0_2, c0_3, c0_4;
    wire [7:0] c1_0, c1_1, c1_2, c1_3, c1_4;

    keccak_dom_chi dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a0_0(a0_0), .a0_1(a0_1), .a0_2(a0_2), .a0_3(a0_3), .a0_4(a0_4),
        .a1_0(a1_0), .a1_1(a1_1), .a1_2(a1_2), .a1_3(a1_3), .a1_4(a1_4),
        .z0(z0), .z1(z1), .z2(z2), .z3(z3), .z4(z4),
        .valid_out(valid_out),
        .c0_0(c0_0), .c0_1(c0_1), .c0_2(c0_2), .c0_3(c0_3), .c0_4(c0_4),
        .c1_0(c1_0), .c1_1(c1_1), .c1_2(c1_2), .c1_3(c1_3), .c1_4(c1_4)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;
    reg [7:0]  x0, x1, x2, x3, x4;
    reg [7:0]  e0, e1, e2, e3, e4;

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
        lfsr = 32'h4EC2_3201;
        rst_n = 1'b0; valid_in = 1'b0;
        a0_0=0; a0_1=0; a0_2=0; a0_3=0; a0_4=0;
        a1_0=0; a1_1=0; a1_2=0; a1_3=0; a1_4=0;
        z0=0; z1=0; z2=0; z3=0; z4=0;
        repeat (3) @(posedge clk);
        #1; rst_n = 1'b1;

        for (i = 0; i < 512; i = i + 1) begin
            lfsr = xorshift32(lfsr); a0_0 = lfsr[7:0]; lfsr = xorshift32(lfsr); a1_0 = lfsr[7:0];
            lfsr = xorshift32(lfsr); a0_1 = lfsr[7:0]; lfsr = xorshift32(lfsr); a1_1 = lfsr[7:0];
            lfsr = xorshift32(lfsr); a0_2 = lfsr[7:0]; lfsr = xorshift32(lfsr); a1_2 = lfsr[7:0];
            lfsr = xorshift32(lfsr); a0_3 = lfsr[7:0]; lfsr = xorshift32(lfsr); a1_3 = lfsr[7:0];
            lfsr = xorshift32(lfsr); a0_4 = lfsr[7:0]; lfsr = xorshift32(lfsr); a1_4 = lfsr[7:0];
            lfsr = xorshift32(lfsr); z0 = lfsr[7:0]; z1 = lfsr[15:8]; z2 = lfsr[23:16]; z3 = lfsr[31:24];
            lfsr = xorshift32(lfsr); z4 = lfsr[7:0];

            x0 = a0_0 ^ a1_0; x1 = a0_1 ^ a1_1; x2 = a0_2 ^ a1_2; x3 = a0_3 ^ a1_3; x4 = a0_4 ^ a1_4;
            e0 = x0 ^ ((~x1) & x2);
            e1 = x1 ^ ((~x2) & x3);
            e2 = x2 ^ ((~x3) & x4);
            e3 = x3 ^ ((~x4) & x0);
            e4 = x4 ^ ((~x0) & x1);

            valid_in = 1'b1;
            @(posedge clk);
            #1; valid_in = 1'b0;
            @(posedge clk);
            #1;
            if (!valid_out ||
                ((c0_0 ^ c1_0) !== e0) || ((c0_1 ^ c1_1) !== e1) ||
                ((c0_2 ^ c1_2) !== e2) || ((c0_3 ^ c1_3) !== e3) ||
                ((c0_4 ^ c1_4) !== e4)) begin
                $display("KECCAK_DOM_COSIM_FAIL: vec=%0d", i);
                errors = errors + 1;
            end
        end

        if (errors == 0) begin
            $display("KECCAK_DOM_COSIM_PASS: 512/512 40-bit 2-share DOM Keccak chi vectors exact!");
        end else begin
            $display("KECCAK_DOM_COSIM_FAIL: %0d errors", errors);
            $fatal;
        end
        $finish;
    end
endmodule
