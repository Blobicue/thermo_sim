// ============================================================================
// thermo_sim v4.2.0 — Self-Checking 256-Vector Co-Sim TB (`dom_synth_sabotage`)
// ============================================================================
`timescale 1ns/1ps

module dom_synth_sabotage_tb;
    reg  clk;
    reg  a0, a1, b0, b1, z0;
    wire q0, q1;

    dom_synth_sabotage u_dut (
        .clk(clk), .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(q0), .q1(q1)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i;
    integer fails;
    reg exp_q;

    initial begin
        a0 = 1'b0; a1 = 1'b0; b0 = 1'b0; b1 = 1'b0; z0 = 1'b0;
        fails = 0;
        @(posedge clk); #1;

        for (i = 0; i < 256; i = i + 1) begin
            a0 = i[0];
            a1 = i[1];
            b0 = i[2];
            b1 = i[3];
            z0 = i[4];
            exp_q = (a0 ^ a1) & (b0 ^ b1);
            @(posedge clk); #1;
            if ((q0 ^ q1) !== exp_q) begin
                $display("DOM_SYNTH_SABOTAGE_COSIM_FAIL: vec %0d got %b exp %b", i, (q0 ^ q1), exp_q);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: dom_synth_sabotage 256/256 bit-exact DOM co-simulation");
        end else begin
            $display("DOM_SYNTH_SABOTAGE_COSIM_FAIL: %0d mismatches", fails);
        end
        $finish;
    end
endmodule
