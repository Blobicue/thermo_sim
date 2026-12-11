// Self-Checking Testbench for 5nm FIPS 203 ML-KEM NTT Butterfly (1024 vectors)
`timescale 1ns/1ps

module kyber_ntt_butterfly_tb;
    reg         clk;
    reg         rst_n;
    reg         valid_in;
    reg  [11:0] a_in;
    reg  [11:0] b_in;
    reg  [11:0] zeta_in;
    wire        valid_out_q;
    wire [11:0] u_out_q;
    wire [11:0] v_out_q;

    kyber_ntt_butterfly dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a_in(a_in), .b_in(b_in), .zeta_in(zeta_in),
        .valid_out_q(valid_out_q), .u_out_q(u_out_q), .v_out_q(v_out_q)
    );

    integer i;
    integer failures;
    integer a_val, b_val, z_val, t_exp, u_exp, v_exp;
    reg [11:0] zetas [0:7];
    always #5 clk = ~clk;

    initial begin
        zetas[0] = 12'd17;   zetas[1] = 12'd1729; zetas[2] = 12'd2580; zetas[3] = 12'd3289;
        zetas[4] = 12'd2642; zetas[5] = 12'd630;  zetas[6] = 12'd1897; zetas[7] = 12'd3328;
        clk = 1'b0; rst_n = 1'b0; valid_in = 1'b0;
        a_in = 12'd0; b_in = 12'd0; zeta_in = 12'd0; failures = 0;
        #12; rst_n = 1'b1;

        for (i = 0; i < 1024; i = i + 1) begin
            a_val = (i * 137 + 19) % 3329;
            b_val = (i * 997 + 3328) % 3329;
            z_val = zetas[i & 7];
            a_in = a_val[11:0]; b_in = b_val[11:0]; zeta_in = z_val[11:0]; valid_in = 1'b1;
            @(posedge clk); #1; // Stage 1 latched
            valid_in = 1'b0;
            @(posedge clk); #1; // Stage 2 latched
            @(posedge clk); #1; // Stage 3 latched
            @(posedge clk); #1; // Stage 4 latched
            @(posedge clk); #1; // Stage 5 latched
            @(posedge clk); #1; // Stage 6 output
            t_exp = (b_val * z_val) % 3329;
            u_exp = (a_val + t_exp) % 3329;
            v_exp = (a_val + 3329 - t_exp) % 3329;
            if (valid_out_q !== 1'b1 || u_out_q !== u_exp[11:0] || v_out_q !== v_exp[11:0]) begin
                $display("KYBER_NTT_COSIM_FAIL: i=%0d a=%0d b=%0d z=%0d got=(%0d,%0d) exp=(%0d,%0d)",
                         i, a_val, b_val, z_val, u_out_q, v_out_q, u_exp, v_exp);
                failures = failures + 1;
            end
        end

        if (failures == 0) begin
            $display("KYBER_NTT_COSIM_PASS: 1024 FIPS 203 ML-KEM Barrett butterfly vectors verified (exact 6-cycle CT)");
        end else begin
            $display("KYBER_NTT_COSIM_FAIL: %0d failures", failures);
            $finish_and_return(1);
        end
        $finish;
    end
endmodule
