// ============================================================================
// Self-Checking 1024-Vector Co-Simulation Testbench for `systolic_mac_pe`
// Verifies exact 2-cycle wavefront latency, signed INT8 corners, zero-weight
// gating, and INT32 positive/negative saturation bounds.
// ============================================================================
`timescale 1ns/1ps

module systolic_mac_pe_tb;
    reg                clk;
    reg                rst_n;
    reg                load_w;
    reg                valid_in;
    reg  signed [7:0]  weight_in;
    reg  signed [7:0]  act_in;
    reg  signed [31:0] psum_in;
    wire               valid_out;
    wire signed [7:0]  act_out;
    wire signed [31:0] psum_out;

    systolic_mac_pe dut (
        .clk       (clk),
        .rst_n     (rst_n),
        .load_w    (load_w),
        .valid_in  (valid_in),
        .weight_in (weight_in),
        .act_in    (act_in),
        .psum_in   (psum_in),
        .valid_out (valid_out),
        .act_out   (act_out),
        .psum_out  (psum_out)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer vec;
    integer errors;
    reg [31:0] lfsr;

    reg signed [7:0]  v_act;
    reg signed [7:0]  v_w;
    reg signed [31:0] v_psum;
    reg signed [15:0] ref_prod;
    reg signed [32:0] ref_sum;
    reg signed [31:0] exp_psum;

    task run_one_mac;
        input signed [7:0]  t_w;
        input signed [7:0]  t_a;
        input signed [31:0] t_p;
        begin
            // Compute exact golden saturating INT32 reference
            ref_prod = $signed({{8{t_a[7]}}, t_a}) * $signed({{8{t_w[7]}}, t_w});
            ref_sum  = $signed({t_p[31], t_p}) + $signed({{17{ref_prod[15]}}, ref_prod});
            if (ref_sum > 33'sh0_7FFF_FFFF)
                exp_psum = 32'sh7FFF_FFFF;
            else if (ref_sum < 33'sh1_8000_0000)
                exp_psum = 32'sh8000_0000;
            else
                exp_psum = ref_sum[31:0];

            // Load stationary weight on cycle 0
            load_w    = 1'b1;
            weight_in = t_w;
            valid_in  = 1'b0;
            act_in    = 8'sd0;
            psum_in   = 32'sd0;
            @(posedge clk);
            #1;

            // Present activation and partial sum on cycle 1
            load_w    = 1'b0;
            valid_in  = 1'b1;
            act_in    = t_a;
            psum_in   = t_p;
            @(posedge clk);
            #1;

            // Stage 1 -> Stage 2 transition (cycle 2)
            valid_in  = 1'b0;
            act_in    = 8'sd0;
            psum_in   = 32'sd0;
            @(posedge clk);
            #1;

            // Exact 2-cycle wavefront check
            if (valid_out !== 1'b1 || act_out !== t_a || psum_out !== exp_psum) begin
                $display("FAIL vec=%0d: w=%0d a=%0d p=%0d | got valid=%b a=%0d p=%0d, exp p=%0d",
                         vec, t_w, t_a, t_p, valid_out, act_out, psum_out, exp_psum);
                errors = errors + 1;
            end
        end
    endtask

    initial begin
        rst_n     = 1'b0;
        load_w    = 1'b0;
        valid_in  = 1'b0;
        weight_in = 8'sd0;
        act_in    = 8'sd0;
        psum_in   = 32'sd0;
        errors    = 0;
        lfsr      = 32'h5157_011C;

        repeat (3) @(posedge clk);
        #1;
        rst_n = 1'b1;
        @(posedge clk);
        #1;

        for (vec = 0; vec < 1024; vec = vec + 1) begin
            // Advance Galois LFSR
            lfsr = {lfsr[30:0], lfsr[31] ^ lfsr[21] ^ lfsr[1] ^ lfsr[0]};
            if (vec == 0) begin
                // Positive saturation corner
                v_w = 8'sd127; v_act = 8'sd127; v_psum = 32'sh7FFF_FFF0;
            end else if (vec == 1) begin
                // Negative saturation corner
                v_w = -8'sd128; v_act = 8'sd127; v_psum = 32'sh8000_0010;
            end else if (vec == 2) begin
                // Max positive product (-128 * -128 = +16384) saturating INT32_MAX
                v_w = -8'sd128; v_act = -8'sd128; v_psum = 32'sh7FFF_FF00;
            end else if (vec == 3) begin
                // Zero-weight pass-through at INT32_MIN
                v_w = 8'sd0; v_act = -8'sd128; v_psum = 32'sh8000_0000;
            end else if (vec == 4) begin
                // Zero-activation pass-through at INT32_MAX
                v_w = 8'sd127; v_act = 8'sd0; v_psum = 32'sh7FFF_FFFF;
            end else if (vec < 64) begin
                // Stress saturation neighborhood
                v_w    = lfsr[7:0];
                v_act  = lfsr[15:8];
                v_psum = lfsr[16] ? (32'sh7FFF_FFFF - {20'd0, lfsr[27:16]}) :
                                    (32'sh8000_0000 + {20'd0, lfsr[27:16]});
            end else begin
                v_w    = lfsr[7:0];
                v_act  = lfsr[15:8];
                v_psum = lfsr ^ (vec * 32'h9E37_79B9);
            end
            run_one_mac(v_w, v_act, v_psum);
        end

        if (errors == 0) begin
            $display("SYSTOLIC_MAC_COSIM_PASS: 1024 signed INT8xINT8->INT32 saturating MAC vectors verified (exact 2-cycle wavefront)");
        end else begin
            $display("SYSTOLIC_MAC_COSIM_FAIL: %0d errors detected", errors);
            $fatal(1);
        end
        $finish;
    end
endmodule
