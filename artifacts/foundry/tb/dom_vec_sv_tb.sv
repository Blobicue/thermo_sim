// ============================================================================
// thermo_sim v4.1.0 — Self-Checking 256-Vector SystemVerilog Co-Sim TB
// Verifies bit-exact masked 4-bit DOM-indep AND (`dom_vec_sv` & `dom_vec_unreg_sv`)
// ============================================================================
`timescale 1ns/1ps

module dom_vec_sv_tb;
    logic       clk;
    logic       rst_n;
    logic [3:0] a0, a1, b0, b1, z0;
    logic [3:0] q0_reg, q1_reg;
    logic [3:0] q0_unr, q1_unr;

    dom_vec_sv #(.W(4)) u_dom (
        .clk(clk), .rst_n(rst_n),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(q0_reg), .q1(q1_reg)
    );

    dom_vec_unreg_sv #(.W(4)) u_unreg (
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(q0_unr), .q1(q1_unr)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i;
    integer fails;
    logic [3:0] exp_prod;

    initial begin
        rst_n = 1'b0;
        a0 = 4'h0; a1 = 4'h0; b0 = 4'h0; b1 = 4'h0; z0 = 4'h0;
        fails = 0;
        @(posedge clk); #1;
        rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            a0 = i[3:0];
            b0 = i[7:4];
            a1 = (i[3:0] ^ 4'hA);
            b1 = (i[7:4] ^ 4'h5);
            z0 = (i[3:0] + i[7:4]);
            exp_prod = (a0 ^ a1) & (b0 ^ b1);
            @(posedge clk); #1;
            if ((q0_reg ^ q1_reg) !== exp_prod) begin
                $display("FAIL vec %0d: dom_vec_sv got %h exp %h", i, (q0_reg ^ q1_reg), exp_prod);
                fails = fails + 1;
            end
            if ((q0_unr ^ q1_unr) !== exp_prod) begin
                $display("FAIL vec %0d: dom_vec_unreg_sv got %h exp %h", i, (q0_unr ^ q1_unr), exp_prod);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: dom_vec_sv 256/256 bit-exact 4-bit SystemVerilog DOM co-simulation");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
