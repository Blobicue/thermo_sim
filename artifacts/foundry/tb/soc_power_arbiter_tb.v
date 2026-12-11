// ============================================================================
// Self-Checking 512-Vector Co-Simulation Testbench for `soc_power_arbiter`
// Exhaustively checks all 256 (req[3:0], pwr_gate[3:0]) states x 2 data patterns:
//   - One-hot mutual exclusion (`popcount(grant) <= 1`)
//   - Power-gated domains never receive grant and clamp isolated bus to 0
//   - Work-conserving liveness and exact shared bus routing
// ============================================================================
`timescale 1ns/1ps

module soc_power_arbiter_tb;
    reg         clk;
    reg         rst_n;
    reg  [3:0]  req;
    reg  [3:0]  pwr_gate;
    reg  [31:0] bus_in_0;
    reg  [31:0] bus_in_1;
    reg  [31:0] bus_in_2;
    reg  [31:0] bus_in_3;
    wire [3:0]  grant;
    wire [31:0] iso_bus_0;
    wire [31:0] iso_bus_1;
    wire [31:0] iso_bus_2;
    wire [31:0] iso_bus_3;
    wire [31:0] shared_bus_out;
    wire        bus_valid;

    soc_power_arbiter dut (
        .clk            (clk),
        .rst_n          (rst_n),
        .req            (req),
        .pwr_gate       (pwr_gate),
        .bus_in_0       (bus_in_0),
        .bus_in_1       (bus_in_1),
        .bus_in_2       (bus_in_2),
        .bus_in_3       (bus_in_3),
        .grant          (grant),
        .iso_bus_0      (iso_bus_0),
        .iso_bus_1      (iso_bus_1),
        .iso_bus_2      (iso_bus_2),
        .iso_bus_3      (iso_bus_3),
        .shared_bus_out (shared_bus_out),
        .bus_valid      (bus_valid)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer r_i, p_i, pat;
    integer errors;
    reg [3:0]  exp_elig;
    reg [3:0]  exp_grant;
    reg [31:0] exp_shared;
    reg [2:0]  popcnt;

    initial begin
        rst_n    = 1'b0;
        req      = 4'd0;
        pwr_gate = 4'd0;
        bus_in_0 = 32'd0;
        bus_in_1 = 32'd0;
        bus_in_2 = 32'd0;
        bus_in_3 = 32'd0;
        errors   = 0;

        repeat (3) @(posedge clk);
        #1;
        rst_n = 1'b1;
        @(posedge clk);
        #1;

        for (pat = 0; pat < 2; pat = pat + 1) begin
            bus_in_0 = (pat == 0) ? 32'hCAFE_0000 : 32'h1122_3344;
            bus_in_1 = (pat == 0) ? 32'hBEEF_1111 : 32'h5566_7788;
            bus_in_2 = (pat == 0) ? 32'hFEED_2222 : 32'h99AA_BBCC;
            bus_in_3 = (pat == 0) ? 32'hDEAD_3333 : 32'hDDEE_FF01;

            for (r_i = 0; r_i < 16; r_i = r_i + 1) begin
                for (p_i = 0; p_i < 16; p_i = p_i + 1) begin
                    req      = r_i[3:0];
                    pwr_gate = p_i[3:0];
                    @(posedge clk);
                    #1;

                    exp_elig = req & (~pwr_gate);
                    if (exp_elig[0])      begin exp_grant = 4'b0001; exp_shared = bus_in_0; end
                    else if (exp_elig[1]) begin exp_grant = 4'b0010; exp_shared = bus_in_1; end
                    else if (exp_elig[2]) begin exp_grant = 4'b0100; exp_shared = bus_in_2; end
                    else if (exp_elig[3]) begin exp_grant = 4'b1000; exp_shared = bus_in_3; end
                    else                  begin exp_grant = 4'b0000; exp_shared = 32'd0;    end

                    popcnt = {2'd0, grant[0]} + {2'd0, grant[1]} + {2'd0, grant[2]} + {2'd0, grant[3]};
                    if (popcnt > 3'd1 ||
                        grant !== exp_grant ||
                        ((grant & pwr_gate) !== 4'b0000) ||
                        (pwr_gate[0] && iso_bus_0 !== 32'd0) ||
                        (pwr_gate[1] && iso_bus_1 !== 32'd0) ||
                        (pwr_gate[2] && iso_bus_2 !== 32'd0) ||
                        (pwr_gate[3] && iso_bus_3 !== 32'd0) ||
                        shared_bus_out !== exp_shared ||
                        bus_valid !== (|exp_grant)) begin
                        $display("FAIL req=%b pg=%b | grant=%b exp=%b shared=%h exp_s=%h",
                                 req, pwr_gate, grant, exp_grant, shared_bus_out, exp_shared);
                        errors = errors + 1;
                    end
                end
            end
        end

        if (errors == 0) begin
            $display("SOC_ARBITER_COSIM_PASS: 512 4-domain SoC power-gate isolation & one-hot arbiter vectors verified");
        end else begin
            $display("SOC_ARBITER_COSIM_FAIL: %0d errors detected", errors);
            $fatal(1);
        end
        $finish;
    end
endmodule
