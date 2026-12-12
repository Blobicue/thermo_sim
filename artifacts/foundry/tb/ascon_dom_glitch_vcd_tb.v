`timescale 1ps/1ps
// Post-Synthesis 5nm Delay-Annotated Gate-Level Glitch VCD TVLA Testbench
// Compares synthesized `ascon_unmasked_chi` vs. `ascon_dom_chi` side-by-side.
module ascon_dom_glitch_vcd_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg valid_in = 1'b0;
    reg tvla_class = 1'b0;

    reg [7:0] u_a0, u_a1, u_a2, u_a3, u_a4;
    wire [7:0] u_y0, u_y1, u_y2, u_y3, u_y4;

    reg [7:0] a0_0, a0_1, a0_2, a0_3, a0_4;
    reg [7:0] a1_0, a1_1, a1_2, a1_3, a1_4;
    reg [7:0] z0, z1, z2, z3, z4;
    wire valid_out;
    wire [7:0] c0_0, c0_1, c0_2, c0_3, c0_4;
    wire [7:0] c1_0, c1_1, c1_2, c1_3, c1_4;

    ascon_unmasked_chi u_unmasked (
        .a0(u_a0), .a1(u_a1), .a2(u_a2), .a3(u_a3), .a4(u_a4),
        .y0(u_y0), .y1(u_y1), .y2(u_y2), .y3(u_y3), .y4(u_y4)
    );

    ascon_dom_chi u_dom (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a0_0(a0_0), .a0_1(a0_1), .a0_2(a0_2), .a0_3(a0_3), .a0_4(a0_4),
        .a1_0(a1_0), .a1_1(a1_1), .a1_2(a1_2), .a1_3(a1_3), .a1_4(a1_4),
        .z0(z0), .z1(z1), .z2(z2), .z3(z3), .z4(z4),
        .valid_out(valid_out),
        .c0_0(c0_0), .c0_1(c0_1), .c0_2(c0_2), .c0_3(c0_3), .c0_4(c0_4),
        .c1_0(c1_0), .c1_1(c1_1), .c1_2(c1_2), .c1_3(c1_3), .c1_4(c1_4)
    );

    integer i;
    reg [31:0] prng;
    reg [7:0] s0, s1, s2, s3, s4;
    reg [7:0] m0, m1, m2, m3, m4;

    function [31:0] next_rng;
        input [31:0] x;
        begin
            next_rng = (x * 32'd1664525) + 32'd1013904223;
        end
    endfunction

    initial begin
        $dumpfile("ascon_dom_glitch.vcd");
        $dumpvars(0, ascon_dom_glitch_vcd_tb);

        prng = 32'h5A5C_0001;
        rst_n = 1'b0;
        clk = 1'b0;
        valid_in = 1'b0;
        u_a0 = 0; u_a1 = 0; u_a2 = 0; u_a3 = 0; u_a4 = 0;
        a0_0 = 0; a0_1 = 0; a0_2 = 0; a0_3 = 0; a0_4 = 0;
        a1_0 = 0; a1_1 = 0; a1_2 = 0; a1_3 = 0; a1_4 = 0;
        z0 = 0; z1 = 0; z2 = 0; z3 = 0; z4 = 0;
        #200; clk = 1'b1; #200; clk = 1'b0;
        rst_n = 1'b1;

        for (i = 0; i < 600; i = i + 1) begin
            tvla_class = i[0];
            if (tvla_class == 1'b0) begin
                // Fixed high-activity class
                s0 = 8'hFF; s1 = 8'h00; s2 = 8'hFF; s3 = 8'h00; s4 = 8'hFF;
            end else begin
                prng = next_rng(prng); s0 = prng[31:24]; s1 = prng[23:16];
                prng = next_rng(prng); s2 = prng[31:24]; s3 = prng[23:16]; s4 = prng[15:8];
            end

            prng = next_rng(prng); m0 = prng[31:24]; m1 = prng[23:16]; z0 = prng[15:8];
            prng = next_rng(prng); m2 = prng[31:24]; m3 = prng[23:16]; z1 = prng[15:8];
            prng = next_rng(prng); m4 = prng[31:24]; z2 = prng[23:16]; z3 = prng[15:8];
            prng = next_rng(prng); z4 = prng[31:24];

            u_a0 = s0; u_a1 = s1; u_a2 = s2; u_a3 = s3; u_a4 = s4;
            a0_0 = s0 ^ m0; a1_0 = m0;
            a0_1 = s1 ^ m1; a1_1 = m1;
            a0_2 = s2 ^ m2; a1_2 = m2;
            a0_3 = s3 ^ m3; a1_3 = m3;
            a0_4 = s4 ^ m4; a1_4 = m4;
            valid_in = 1'b1;

            #500; clk = 1'b1;
            #500; clk = 1'b0;
        end
        $finish;
    end
endmodule
