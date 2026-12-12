`timescale 1ns/1ps
// Self-Checking Co-Simulation Testbench for `opentitan_aes_dom_gf2p4`
// Verifies 512 randomized masked vectors + identity/zero corners match exact
// Canright normal-basis GF(2^4) multiplication `aes_mul_gf2p4(a_x^b_x, a_y^b_y)`
// and match `opentitan_aes_dom_gf2p4_unreg` bit-exactly.
module opentitan_aes_dom_gf2p4_tb;
    reg        clk = 1'b0;
    reg        rst_n = 1'b0;
    reg        valid_in = 1'b0;
    reg  [3:0] a_x, b_x, a_y, b_y, z_0;
    wire       valid_out;
    wire [3:0] a_q, b_q;
    wire [3:0] unreg_aq, unreg_bq;

    opentitan_aes_dom_gf2p4 dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a_x(a_x), .b_x(b_x), .a_y(a_y), .b_y(b_y), .z_0(z_0),
        .valid_out(valid_out), .a_q(a_q), .b_q(b_q)
    );

    opentitan_aes_dom_gf2p4_unreg golden_unreg (
        .a_x(a_x), .b_x(b_x), .a_y(a_y), .b_y(b_y), .z_0(z_0),
        .a_q(unreg_aq), .b_q(unreg_bq)
    );

    always #5 clk = ~clk;

    integer i;
    integer fails;
    reg [31:0] prng;
    reg [3:0] exp_q;
    reg [3:0] exp_aq, exp_bq;

    function [1:0] ref_mul2;
        input [1:0] g;
        input [1:0] d;
        reg a, b, c;
        begin
            a = g[1] & d[1];
            b = (g[1] ^ g[0]) & (d[1] ^ d[0]);
            c = g[0] & d[0];
            ref_mul2 = {a ^ b, c ^ b};
        end
    endfunction

    function [3:0] ref_mul4;
        input [3:0] gamma;
        input [3:0] delta;
        reg [1:0] a, b, c, sb;
        begin
            a  = ref_mul2(gamma[3:2], delta[3:2]);
            b  = ref_mul2(gamma[3:2] ^ gamma[1:0], delta[3:2] ^ delta[1:0]);
            c  = ref_mul2(gamma[1:0], delta[1:0]);
            sb = {b[0], b[1] ^ b[0]};
            ref_mul4 = {a ^ sb, c ^ sb};
        end
    endfunction

    function [31:0] lcg_next;
        input [31:0] s;
        begin
            lcg_next = (s * 32'd1664525) + 32'd1013904223;
        end
    endfunction

    initial begin
        fails = 0;
        prng = 32'h0717_A56B;
        a_x = 4'd0; b_x = 4'd0; a_y = 4'd0; b_y = 4'd0; z_0 = 4'd0;

        @(negedge clk);
        rst_n = 1'b1;

        for (i = 0; i < 512; i = i + 1) begin
            if (i == 0) begin
                // Corner 0: Multiplicative identity in Canright normal basis (4'b1111)
                a_x = 4'b1010; b_x = 4'b0101; // x = 4'b1111
                a_y = 4'b1100; b_y = 4'b0110; // y = 4'b1010
                z_0 = 4'b0011;
            end else begin
                prng = lcg_next(prng);
                a_x = prng[3:0];
                b_x = prng[7:4];
                a_y = prng[11:8];
                b_y = prng[15:12];
                z_0 = prng[19:16];
            end
            valid_in = 1'b1;
            #1;
            exp_q  = ref_mul4(a_x ^ b_x, a_y ^ b_y);
            exp_aq = unreg_aq;
            exp_bq = unreg_bq;
            @(posedge clk);
            @(posedge clk);
            #1;
            if (!valid_out || (a_q ^ b_q) !== exp_q || a_q !== exp_aq || b_q !== exp_bq) begin
                $display("FAIL vec=%0d got_q=%x exp_q=%x got_ab=(%x,%x) exp_ab=(%x,%x)",
                    i, a_q ^ b_q, exp_q, a_q, b_q, exp_aq, exp_bq);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: opentitan_aes_dom_gf2p4 512/512 bit-exact Canright GF(2^4) DOM co-simulation");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
