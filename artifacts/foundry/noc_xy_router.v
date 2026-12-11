// ============================================================================
// 5nm 2D Mesh NoC Deadlock-Free XY Dimension-Order Wormhole Router (v2.2.0)
// Ports: out_port[0]=East, [1]=West, [2]=North, [3]=South, [4]=Local
// Formal Proofs: Lean 4 Section 20 (`nocXy_no_y_to_x_turn`) + 17th Yosys SAT
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys+ABC 5nm clean)
// ============================================================================
`timescale 1ns/1ps

module noc_xy_router (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire [1:0]  cur_x,
    input  wire [1:0]  cur_y,
    input  wire [1:0]  dst_x,
    input  wire [1:0]  dst_y,
    input  wire [31:0] flit_in,
    output reg         valid_out,
    output reg  [4:0]  out_port,
    output reg  [31:0] flit_out,
    output reg         ucie_crossing
);
    // Strict XY Dimension-Order routing logic (X first, then Y, NEVER Y->X)
    wire go_east  = valid_in && (cur_x < dst_x);
    wire go_west  = valid_in && (dst_x < cur_x);
    wire x_eq     = (cur_x == dst_x);
    wire go_north = valid_in && x_eq && (cur_y < dst_y);
    wire go_south = valid_in && x_eq && (dst_y < cur_y);
    wire go_local = valid_in && x_eq && (cur_y == dst_y);

    wire [4:0] port_w = {go_local, go_south, go_north, go_west, go_east};

    // Detect 2.5D UCIe inter-chiplet boundary crossing (x=1<->2 or y=1<->2)
    wire cross_x = (go_east && cur_x == 2'd1) || (go_west && cur_x == 2'd2);
    wire cross_y = (go_north && cur_y == 2'd1) || (go_south && cur_y == 2'd2);
    wire ucie_w  = cross_x || cross_y;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_out     <= 1'b0;
            out_port      <= 5'b00000;
            flit_out      <= 32'd0;
            ucie_crossing <= 1'b0;
        end else begin
            valid_out     <= valid_in;
            out_port      <= port_w;
            flit_out      <= valid_in ? flit_in : 32'd0;
            ucie_crossing <= ucie_w;
        end
    end
endmodule
