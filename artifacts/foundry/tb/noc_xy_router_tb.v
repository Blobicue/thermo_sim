// ============================================================================
// Self-Checking 512-Vector Co-Simulation Testbench for `noc_xy_router`
// Exhaustively verifies all 256 (cur_x, cur_y, dst_x, dst_y) x 2 valid states.
// ============================================================================
`timescale 1ns/1ps

module noc_xy_router_tb;
    reg         clk;
    reg         rst_n;
    reg         valid_in;
    reg  [1:0]  cur_x, cur_y, dst_x, dst_y;
    reg  [31:0] flit_in;
    wire        valid_out;
    wire [4:0]  out_port;
    wire [31:0] flit_out;
    wire        ucie_crossing;

    noc_xy_router dut (
        .clk           (clk),
        .rst_n         (rst_n),
        .valid_in      (valid_in),
        .cur_x         (cur_x),
        .cur_y         (cur_y),
        .dst_x         (dst_x),
        .dst_y         (dst_y),
        .flit_in       (flit_in),
        .valid_out     (valid_out),
        .out_port      (out_port),
        .flit_out      (flit_out),
        .ucie_crossing (ucie_crossing)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer cx, cy, dx, dy, v_i, errors;
    reg [4:0] exp_port;
    reg [2:0] popcnt;

    initial begin
        rst_n = 1'b0; valid_in = 1'b0;
        cur_x = 0; cur_y = 0; dst_x = 0; dst_y = 0; flit_in = 32'd0;
        errors = 0;
        repeat (3) @(posedge clk);
        #1;
        rst_n = 1'b1;
        @(posedge clk);
        #1;

        for (v_i = 0; v_i < 2; v_i = v_i + 1) begin
            for (cx = 0; cx < 4; cx = cx + 1) begin
                for (cy = 0; cy < 4; cy = cy + 1) begin
                    for (dx = 0; dx < 4; dx = dx + 1) begin
                        for (dy = 0; dy < 4; dy = dy + 1) begin
                            valid_in = v_i[0];
                            cur_x    = cx[1:0];
                            cur_y    = cy[1:0];
                            dst_x    = dx[1:0];
                            dst_y    = dy[1:0];
                            flit_in  = {16'hA55A, cx[1:0], cy[1:0], dx[1:0], dy[1:0], 8'h3C};
                            @(posedge clk);
                            #1;

                            if (!v_i[0])           exp_port = 5'b00000;
                            else if (cx < dx)      exp_port = 5'b00001;
                            else if (dx < cx)      exp_port = 5'b00010;
                            else if (cy < dy)      exp_port = 5'b00100;
                            else if (dy < cy)      exp_port = 5'b01000;
                            else                   exp_port = 5'b10000;

                            popcnt = {2'd0, out_port[0]} + {2'd0, out_port[1]} + {2'd0, out_port[2]} +
                                     {2'd0, out_port[3]} + {2'd0, out_port[4]};

                            if (out_port !== exp_port ||
                                (v_i[0] && popcnt !== 3'd1) ||
                                (!v_i[0] && popcnt !== 3'd0) ||
                                (cx == dx && (out_port[0] || out_port[1]))) begin
                                $display("FAIL v=%b (%0d,%0d)->(%0d,%0d) got=%b exp=%b",
                                         v_i[0], cx, cy, dx, dy, out_port, exp_port);
                                errors = errors + 1;
                            end
                        end
                    end
                end
            end
        end

        if (errors == 0) begin
            $display("NOC_ROUTER_COSIM_PASS: 512 4x4 2D mesh XY deadlock-free router vectors verified");
        end else begin
            $display("NOC_ROUTER_COSIM_FAIL: %0d errors detected", errors);
            $fatal(1);
        end
        $finish;
    end
endmodule
