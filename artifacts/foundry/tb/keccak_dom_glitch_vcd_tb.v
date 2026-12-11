// ============================================================================
// thermo_sim v3.2.0 — Post-Synthesis 5nm Gate-Level Glitch VCD TVLA for Keccak Chi
// Compares post-synth `keccak_unmasked_chi` vs `keccak_dom_chi` across 1,000 cycles!
// ============================================================================
`timescale 1ns/1ps

module keccak_dom_glitch_vcd_tb;
    reg        clk, rst_n, valid_in;
    reg  [7:0] x0, x1, x2, x3, x4;
    reg  [7:0] a0_0, a0_1, a0_2, a0_3, a0_4;
    reg  [7:0] a1_0, a1_1, a1_2, a1_3, a1_4;
    reg  [7:0] z0, z1, z2, z3, z4;

    wire [7:0] u_y0, u_y1, u_y2, u_y3, u_y4;
    wire       d_valid;
    wire [7:0] d_c0_0, d_c0_1, d_c0_2, d_c0_3, d_c0_4;
    wire [7:0] d_c1_0, d_c1_1, d_c1_2, d_c1_3, d_c1_4;

    keccak_unmasked_chi u_keccak_unmasked (
        .a0(x0), .a1(x1), .a2(x2), .a3(x3), .a4(x4),
        .y0(u_y0), .y1(u_y1), .y2(u_y2), .y3(u_y3), .y4(u_y4)
    );

    keccak_dom_chi u_keccak_dom (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a0_0(a0_0), .a0_1(a0_1), .a0_2(a0_2), .a0_3(a0_3), .a0_4(a0_4),
        .a1_0(a1_0), .a1_1(a1_1), .a1_2(a1_2), .a1_3(a1_3), .a1_4(a1_4),
        .z0(z0), .z1(z1), .z2(z2), .z3(z3), .z4(z4),
        .valid_out(d_valid),
        .c0_0(d_c0_0), .c0_1(d_c0_1), .c0_2(d_c0_2), .c0_3(d_c0_3), .c0_4(d_c0_4),
        .c1_0(d_c1_0), .c1_1(d_c1_1), .c1_2(d_c1_2), .c1_3(d_c1_3), .c1_4(d_c1_4)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, lbl_fd;
    reg [31:0] lfsr;
    reg [7:0]  m0, m1, m2, m3, m4;
    reg [7:0]  sx0, sx1, sx2, sx3, sx4;
    reg        is_rand;

    function [31:0] xorshift32;
        input [31:0] s;
        reg   [31:0] t;
        begin
            t = s ^ (s << 13);
            t = t ^ (t >> 17);
            xorshift32 = t ^ (t << 5);
        end
    endfunction

    initial begin
        $dumpfile("/tmp/gate_keccak_chi_ab.vcd");
        $dumpvars(1, u_keccak_unmasked);
        $dumpvars(1, u_keccak_dom);

        lbl_fd = $fopen("/tmp/gate_keccak_tvla_labels.txt", "w");
        lfsr = 32'h4EC5_3201;
        rst_n = 1'b0; valid_in = 1'b0;
        x0=0; x1=0; x2=0; x3=0; x4=0;
        a0_0=0; a0_1=0; a0_2=0; a0_3=0; a0_4=0;
        a1_0=0; a1_1=0; a1_2=0; a1_3=0; a1_4=0;
        z0=0; z1=0; z2=0; z3=0; z4=0;
        repeat (4) @(posedge clk);
        #1; rst_n = 1'b1; valid_in = 1'b1;
        @(posedge clk);

        for (i = 0; i < 1000; i = i + 1) begin
            is_rand = i[0];
            $fwrite(lbl_fd, "%0d\n", is_rand);
            lfsr = xorshift32(lfsr); m0 = lfsr[7:0]; m1 = lfsr[15:8]; m2 = lfsr[23:16]; m3 = lfsr[31:24];
            lfsr = xorshift32(lfsr); m4 = lfsr[7:0]; z0 = lfsr[15:8]; z1 = lfsr[23:16]; z2 = lfsr[31:24];
            lfsr = xorshift32(lfsr); z3 = lfsr[7:0]; z4 = lfsr[15:8];
            lfsr = xorshift32(lfsr);
            sx0 = is_rand ? lfsr[7:0]   : 8'h00;
            sx1 = is_rand ? lfsr[15:8]  : 8'h00;
            sx2 = is_rand ? lfsr[23:16] : 8'h00;
            sx3 = is_rand ? lfsr[31:24] : 8'h00;
            lfsr = xorshift32(lfsr);
            sx4 = is_rand ? lfsr[7:0]   : 8'h00;

            // Precharge in bin 1 (+1ns), evaluate in bin 4 (+3ns) so precharge & eval never collide
            #1;
            x0=0; x1=0; x2=0; x3=0; x4=0;
            a0_0=0; a0_1=0; a0_2=0; a0_3=0; a0_4=0;
            a1_0=0; a1_1=0; a1_2=0; a1_3=0; a1_4=0;
            #2;
            x0 = sx0; x1 = sx1; x2 = sx2; x3 = sx3; x4 = sx4;
            a0_0 = m0; a1_0 = sx0 ^ m0;
            a0_1 = m1; a1_1 = sx1 ^ m1;
            a0_2 = m2; a1_2 = sx2 ^ m2;
            a0_3 = m3; a1_3 = sx3 ^ m3;
            a0_4 = m4; a1_4 = sx4 ^ m4;
            @(posedge clk);
        end

        $fclose(lbl_fd);
        $display("KECCAK_GLITCH_VCD_DONE: 1000 Fixed-vs-Random Keccak chi gate cycles simulated");
        $finish;
    end
endmodule
