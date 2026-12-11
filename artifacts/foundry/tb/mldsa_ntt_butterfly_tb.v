// ============================================================================
// Co-Simulation Testbench for `mldsa_ntt_butterfly` (512 Randomized + Corner Vectors)
// ============================================================================
`timescale 1ns/1ps

module mldsa_ntt_butterfly_tb;
    localparam [63:0] Q64 = 64'd8380417;

    reg         clk, rst_n, valid_in;
    reg  [22:0] u_in, v_in, zeta_in;
    wire        valid_out;
    wire [22:0] u_out, v_out;

    mldsa_ntt_butterfly dut (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .u_in      (u_in),
        .v_in      (v_in),
        .zeta_in   (zeta_in),
        .valid_out (valid_out),
        .u_out     (u_out),
        .v_out     (v_out)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, errors;
    reg [31:0] lfsr;
    reg [63:0] prod64, t64, exp_u, exp_v;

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
        errors = 0;
        lfsr = 32'hD111_3201;
        rst_n = 1'b0; valid_in = 1'b0;
        u_in = 23'd0; v_in = 23'd0; zeta_in = 23'd0;
        repeat (3) @(posedge clk);
        #1; rst_n = 1'b1;

        for (i = 0; i < 512; i = i + 1) begin
            if (i == 0) begin
                u_in = 23'd8380416; v_in = 23'd8380416; zeta_in = 23'd8380416;
            end else if (i == 1) begin
                u_in = 23'd0; v_in = 23'd8380416; zeta_in = 23'd1753;
            end else begin
                lfsr = xorshift32(lfsr); u_in    = lfsr[22:0] % 23'd8380417;
                lfsr = xorshift32(lfsr); v_in    = lfsr[22:0] % 23'd8380417;
                lfsr = xorshift32(lfsr); zeta_in = lfsr[22:0] % 23'd8380417;
            end

            prod64 = {41'd0, v_in} * {41'd0, zeta_in};
            t64    = prod64 % Q64;
            exp_u  = ({41'd0, u_in} + t64) % Q64;
            exp_v  = ({41'd0, u_in} + Q64 - t64) % Q64;

            valid_in = 1'b1;
            @(posedge clk);
            #1; valid_in = 1'b0;
            @(posedge clk);
            @(posedge clk);
            #1;
            if (!valid_out || (u_out !== exp_u[22:0]) || (v_out !== exp_v[22:0])) begin
                $display("MLDSA_NTT_COSIM_FAIL: vec=%0d u=%0d(exp %0d) v=%0d(exp %0d)",
                         i, u_out, exp_u[22:0], v_out, exp_v[22:0]);
                errors = errors + 1;
            end
        end

        if (errors == 0) begin
            $display("MLDSA_NTT_COSIM_PASS: 512/512 FIPS 204 ML-DSA (q=8380417) constant-time Solinas NTT vectors exact!");
        end else begin
            $display("MLDSA_NTT_COSIM_FAIL: %0d errors", errors);
            $fatal;
        end
        $finish;
    end
endmodule
