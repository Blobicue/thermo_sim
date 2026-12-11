`timescale 1ns/1ps
module my_dom_tb;
    reg clk, rst_n;
    reg [7:0] a0, a1, b0, b1, z_fresh;
    wire [7:0] c0, c1;

    my_dom_core dut (
        .clk(clk), .rst_n(rst_n),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z_fresh(z_fresh),
        .c0(c0), .c1(c1)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, fd;
    reg [31:0] lfsr;
    reg [7:0] sa, sb, ma, mb, mz;
    reg is_rand;

    function [31:0] xs32;
        input [31:0] s;
        reg [31:0] t;
        begin
            t = s ^ (s << 13); t = t ^ (t >> 17); xs32 = t ^ (t << 5);
        end
    endfunction

    initial begin
        $dumpfile("/tmp/sim.vcd");
        $dumpvars(1, dut);
        fd = $fopen("/tmp/tvla_labels.txt", "w");
        lfsr = 32'hCAFE_3201;
        rst_n = 1'b0; a0=0; a1=0; b0=0; b1=0; z_fresh=0;
        repeat (4) @(posedge clk);
        #1; rst_n = 1'b1;
        @(posedge clk);
        for (i = 0; i < 600; i = i + 1) begin
            is_rand = i[0];
            $fwrite(fd, "%0d\n", is_rand);
            lfsr = xs32(lfsr); ma = lfsr[7:0]; mb = lfsr[15:8]; mz = lfsr[23:16];
            lfsr = xs32(lfsr); sa = is_rand ? lfsr[7:0] : 8'h00; sb = is_rand ? lfsr[15:8] : 8'h00;
            #1; a0=0; a1=0; b0=0; b1=0; z_fresh=0;
            #2; a0 = ma; a1 = sa ^ ma; b0 = mb; b1 = sb ^ mb; z_fresh = mz;
            @(posedge clk);
        end
        $fclose(fd);
        $finish;
    end
endmodule
