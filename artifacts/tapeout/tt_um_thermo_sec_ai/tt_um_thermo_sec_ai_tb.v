`timescale 1ns/1ps
module tt_um_thermo_sec_ai_tb;
    reg  [7:0] ui_in, uio_in;
    wire [7:0] uo_out, uio_out, uio_oe;
    reg        ena, clk, rst_n;

    tt_um_thermo_sec_ai dut (
        .ui_in   (ui_in),
        .uo_out  (uo_out),
        .uio_in  (uio_in),
        .uio_out (uio_out),
        .uio_oe  (uio_oe),
        .ena     (ena),
        .clk     (clk),
        .rst_n   (rst_n)
    );

    initial clk = 1'b0;
    always #10 clk = ~clk;

    integer errors;
    reg [7:0] lo_b, hi_b;

    task wr_reg;
        input [1:0] mode;
        input [2:0] addr;
        input [7:0] val;
        begin
            ui_in  = val;
            uio_in = {1'b0, 1'b0, 1'b1, addr, mode};
            @(posedge clk); #1;
            uio_in = {1'b0, 1'b0, 1'b0, 3'd0, mode};
        end
    endtask

    initial begin
        errors = 0;
        ena = 1'b1; rst_n = 1'b0; ui_in = 8'd0; uio_in = 8'd0;
        repeat (3) @(posedge clk); #1;
        rst_n = 1'b1; @(posedge clk); #1;

        // 0. Check safe zero-contention uio_oe == 0 and ena=0 isolation
        if (uio_oe !== 8'h00 || uio_out !== 8'h00) errors = errors + 1;
        ena = 1'b0; #1;
        if (uo_out !== 8'h00) errors = errors + 1;
        ena = 1'b1; #1;

        // 1. Mode 0: DOM-AND (a0=0xA5, a1=0x0F -> a=0xAA; b0=0x3C, b1=0x55 -> b=0x69; z=0x77)
        // Expected (c0 ^ c1) = 0xAA & 0x69 = 0x28
        wr_reg(2'd0, 3'd0, 8'hA5);
        wr_reg(2'd0, 3'd1, 8'h0F);
        wr_reg(2'd0, 3'd2, 8'h3C);
        wr_reg(2'd0, 3'd3, 8'h55);
        wr_reg(2'd0, 3'd4, 8'h77);
        uio_in = {1'b0, 1'b1, 1'b0, 3'd0, 2'd0};
        @(posedge clk); #1;
        uio_in = {1'b0, 1'b0, 1'b0, 3'd0, 2'd0};
        @(posedge clk); #1;
        lo_b = uo_out;
        uio_in = {1'b1, 1'b0, 1'b0, 3'd0, 2'd0}; #1;
        hi_b = uo_out;
        if ((lo_b ^ hi_b) !== (8'hAA & 8'h69)) begin
            $display("SHUTTLE_ASIC_COSIM_FAIL: Mode 0 DOM mismatch got=%02h^%02h", lo_b, hi_b);
            errors = errors + 1;
        end

        // 2. Mode 1: W4A8 MAC (w4=3, s4=4 -> op0=0x43, a8=10, acc=100 -> 3*4*10+100 = 220 = 0xDC)
        wr_reg(2'd1, 3'd0, 8'h43);
        wr_reg(2'd1, 3'd1, 8'd10);
        wr_reg(2'd1, 3'd2, 8'd100);
        wr_reg(2'd1, 3'd3, 8'd0);
        wr_reg(2'd1, 3'd4, 8'd0);
        wr_reg(2'd1, 3'd5, 8'd0);
        uio_in = {1'b0, 1'b1, 1'b0, 3'd0, 2'd1};
        @(posedge clk); #1;
        uio_in = {1'b0, 1'b0, 1'b0, 3'd0, 2'd1};
        repeat (3) begin @(posedge clk); #1; end
        if (uo_out !== 8'd220) begin
            $display("SHUTTLE_ASIC_COSIM_FAIL: Mode 1 W4A8 mismatch got=%0d exp=220", uo_out);
            errors = errors + 1;
        end

        // 3. Mode 2: MoE Top-2 Router (scores: 10, 42, -5, 42 -> e1=1, e2=3, src=0 -> ucie=2'b11)
        wr_reg(2'd2, 3'd0, 8'd10);
        wr_reg(2'd2, 3'd1, 8'd42);
        wr_reg(2'd2, 3'd2, 8'hFB);
        wr_reg(2'd2, 3'd3, 8'd42);
        wr_reg(2'd2, 3'd4, 8'd0);
        uio_in = {1'b0, 1'b1, 1'b0, 3'd0, 2'd2};
        @(posedge clk); #1;
        uio_in = {1'b0, 1'b0, 1'b0, 3'd0, 2'd2};
        @(posedge clk); #1;
        if (uo_out[3:0] !== {2'd3, 2'd1} || uo_out[5:4] !== 2'b11) begin
            $display("SHUTTLE_ASIC_COSIM_FAIL: Mode 2 MoE mismatch got=%02h", uo_out);
            errors = errors + 1;
        end

        // 4. Mode 3: 2D Mesh NoC XY Router (cur=(1,2), dst=(3,0) -> East + UCIe crossing!)
        // op0 = {dst_y=0, dst_x=3, cur_y=2, cur_x=1} = 8'b00_11_10_01 = 8'h39
        wr_reg(2'd3, 3'd0, 8'h39);
        uio_in = {1'b0, 1'b1, 1'b0, 3'd0, 2'd3};
        @(posedge clk); #1;
        uio_in = {1'b0, 1'b0, 1'b0, 3'd0, 2'd3};
        if (uo_out[4:0] !== 5'b00001 || uo_out[5] !== 1'b1 || uo_out[6] !== 1'b1) begin
            $display("SHUTTLE_ASIC_COSIM_FAIL: Mode 3 NoC mismatch got=%02h", uo_out);
            errors = errors + 1;
        end

        if (errors == 0) begin
            $display("SHUTTLE_ASIC_COSIM_PASS: All 4 TinyTapeout ASIC modes (DOM, W4A8, MoE, NoC XY) + isolation verified!");
        end else begin
            $display("SHUTTLE_ASIC_COSIM_FAIL: %0d errors detected", errors);
        end
        $finish;
    end
endmodule
