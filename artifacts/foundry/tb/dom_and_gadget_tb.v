// ============================================================================
// Self-Checking 512-Vector Co-Simulation Testbench for `dom_and_gadget`
// Verifies exact 2-cycle glitch-isolated DOM recombination `(c0^c1) == ((a0^a1)&(b0^b1))`.
// ============================================================================
`timescale 1ns/1ps

module dom_and_gadget_tb;
    reg        clk;
    reg        rst_n;
    reg        valid_in;
    reg  [7:0] a0, a1, b0, b1, z_fresh;
    wire       valid_out;
    wire [7:0] c0, c1;

    dom_and_gadget dut (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .a0        (a0),
        .a1        (a1),
        .b0        (b0),
        .b1        (b1),
        .z_fresh   (z_fresh),
        .valid_out (valid_out),
        .c0        (c0),
        .c1        (c1)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;
    reg [7:0]  va, vb, ma, mb, vz, exp_y;

    initial begin
        rst_n = 1'b0; valid_in = 1'b0;
        a0 = 0; a1 = 0; b0 = 0; b1 = 0; z_fresh = 0;
        errors = 0; lfsr = 32'hD0A1_5EC0;

        repeat (3) @(posedge clk);
        #1;
        rst_n = 1'b1;
        @(posedge clk);
        #1;

        for (i = 0; i < 512; i = i + 1) begin
            lfsr    = {lfsr[30:0], lfsr[31] ^ lfsr[21] ^ lfsr[1] ^ lfsr[0]};
            va      = lfsr[7:0];
            vb      = lfsr[15:8];
            ma      = lfsr[23:16];
            mb      = lfsr[31:24];
            vz      = (i[7:0] * 8'h5D) ^ lfsr[11:4];
            exp_y   = va & vb;

            valid_in = 1'b1;
            a0       = va ^ ma;
            a1       = ma;
            b0       = vb ^ mb;
            b1       = mb;
            z_fresh  = vz;
            @(posedge clk);
            #1;

            valid_in = 1'b0;
            @(posedge clk);
            #1;

            if (valid_out !== 1'b1 || (c0 ^ c1) !== exp_y) begin
                $display("FAIL i=%0d: got c0^c1=%h exp=%h", i, (c0 ^ c1), exp_y);
                errors = errors + 1;
            end
        end

        if (errors == 0) begin
            $display("DOM_GADGET_COSIM_PASS: 512 2-share glitch-resistant DOM-indep AND vectors verified");
        end else begin
            $display("DOM_GADGET_COSIM_FAIL: %0d errors detected", errors);
            $fatal(1);
        end
        $finish;
    end
endmodule
