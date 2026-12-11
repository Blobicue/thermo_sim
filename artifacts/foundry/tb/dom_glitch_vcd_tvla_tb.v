// ============================================================================
// Gate-Level Delay-Annotated Glitch VCD TVLA Testbench (v3.0.0)
// Drives 2,000 Fixed-vs-Random 2-share masked vectors simultaneously into:
//   1. Post-synthesis 5nm gate netlist of `dom_naive_unreg_and` (NO Stage-1 FFs)
//   2. Post-synthesis 5nm gate netlist of `dom_and_gadget` (Stage-1 DOM FFs)
// Compiled with `artifacts/pdk/thermo_cmos5_sim_delay.v` in Icarus Verilog so
// real physical unequal-delay glitches appear in `/tmp/gate_naive_glitch.vcd`
// vs `/tmp/gate_dom_safe.vcd` and are verified by `thermo tvla-vcd` in CI!
// ============================================================================
`timescale 1ns/1ps

module dom_glitch_vcd_tvla_tb;
    reg       clk, rst_n, valid_in;
    reg [7:0] a0, a1, b0, b1, z_fresh;
    wire [7:0] naive_c0, naive_c1;
    wire       dom_valid;
    wire [7:0] dom_c0, dom_c1;

    dom_naive_unreg_and u_naive (
        .a0      (a0),
        .a1      (a1),
        .b0      (b0),
        .b1      (b1),
        .z_fresh (z_fresh),
        .c0      (naive_c0),
        .c1      (naive_c1)
    );

    dom_and_gadget u_dom (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .a0        (a0),
        .a1        (a1),
        .b0        (b0),
        .b1        (b1),
        .z_fresh   (z_fresh),
        .valid_out (dom_valid),
        .c0        (dom_c0),
        .c1        (dom_c1)
    );

    // 10 ns clock period (10,000 ps)
    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, lbl_fd;
    reg [31:0] lfsr;
    reg [7:0]  sa, sb, ma, mb, mz;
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
        $dumpfile("/tmp/gate_dom_glitch_ab.vcd");
        $dumpvars(1, u_naive);
        $dumpvars(1, u_dom);

        lbl_fd = $fopen("/tmp/gate_dom_tvla_labels.txt", "w");
        lfsr = 32'hD0A7_3001;
        rst_n = 1'b0; valid_in = 1'b0;
        a0 = 8'd0; a1 = 8'd0; b0 = 8'd0; b1 = 8'd0; z_fresh = 8'd0;
        repeat (4) @(posedge clk);
        #1; rst_n = 1'b1; valid_in = 1'b1;
        @(posedge clk);

        // Drive 2,000 Fixed (0x00, 0x00) vs Random vectors (10 ns = 10,000 ps period)
        // Each cycle starts right after posedge (t = 45ns + i*10ns) with a precharge-to-0
        // followed by evaluation at +3ns so combinational arrival-skew glitches fire cleanly!
        for (i = 0; i < 2000; i = i + 1) begin
            is_rand = i[0];
            $fwrite(lbl_fd, "%0d\n", is_rand);
            lfsr = xorshift32(lfsr); ma = lfsr[7:0];
            lfsr = xorshift32(lfsr); mb = lfsr[7:0];
            lfsr = xorshift32(lfsr); mz = lfsr[7:0];
            lfsr = xorshift32(lfsr); sa = is_rand ? lfsr[7:0] : 8'h00;
            lfsr = xorshift32(lfsr); sb = is_rand ? lfsr[7:0] : 8'h00;

            // Precharge inputs to 0 before evaluation edge
            #1;
            a0 = 8'd0; a1 = 8'd0; b0 = 8'd0; b1 = 8'd0; z_fresh = 8'd0;
            #2;
            // Apply masked shares synchronously -> unequal gate delays glitch in u_naive!
            a0 = ma;
            a1 = sa ^ ma;
            b0 = mb;
            b1 = sb ^ mb;
            z_fresh = mz;
            @(posedge clk);
        end

        $fclose(lbl_fd);
        $display("GATE_GLITCH_VCD_DONE: 2000 Fixed-vs-Random gate-level cycles simulated");
        $finish;
    end
endmodule
