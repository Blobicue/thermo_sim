// ============================================================================
// 17th Exhaustive Yosys SAT Proof: 5nm 2D Mesh XY Deadlock-Free Wormhole Router
// Proves across ALL (valid_in, cur_x, cur_y, dst_x, dst_y) input states:
//   1. Zero flit drop or duplication: `valid_in -> popcount(out_port) == 1`.
//   2. Idle silence: `!valid_in -> out_port == 5'b00000`.
//   3. Exact Local eject: `out_port[4] <-> (valid_in && cur_x==dst_x && cur_y==dst_y)`.
//   4. Strict XY turn-model acyclicity: `cur_x == dst_x -> out_port[1:0] == 2'b00`.
// ============================================================================

module noc_xy_router_comb (
    input  wire       valid_in,
    input  wire [1:0] cur_x,
    input  wire [1:0] cur_y,
    input  wire [1:0] dst_x,
    input  wire [1:0] dst_y,
    output wire [4:0] out_port
);
    wire go_east  = valid_in && (cur_x < dst_x);
    wire go_west  = valid_in && (dst_x < cur_x);
    wire x_eq     = (cur_x == dst_x);
    wire go_north = valid_in && x_eq && (cur_y < dst_y);
    wire go_south = valid_in && x_eq && (dst_y < cur_y);
    wire go_local = valid_in && x_eq && (cur_y == dst_y);
    assign out_port = {go_local, go_south, go_north, go_west, go_east};
endmodule

module miter_noc_xy_router (
    input  wire       valid_in,
    input  wire [1:0] cur_x,
    input  wire [1:0] cur_y,
    input  wire [1:0] dst_x,
    input  wire [1:0] dst_y,
    output wire       miter_fail
);
    wire [4:0] p;
    noc_xy_router_comb dut (
        .valid_in (valid_in),
        .cur_x    (cur_x),
        .cur_y    (cur_y),
        .dst_x    (dst_x),
        .dst_y    (dst_y),
        .out_port (p)
    );

    wire [2:0] cnt = {2'd0, p[0]} + {2'd0, p[1]} + {2'd0, p[2]} + {2'd0, p[3]} + {2'd0, p[4]};
    wire onehot_exact   = valid_in ? (cnt == 3'd1) : (cnt == 3'd0);
    wire local_exact    = (p[4] == (valid_in && (cur_x == dst_x) && (cur_y == dst_y)));
    wire no_y_to_x_turn = (!(cur_x == dst_x)) || (p[1:0] == 2'b00);
    wire no_overshoot   = (!p[0] || (cur_x < dst_x)) &&
                          (!p[1] || (dst_x < cur_x)) &&
                          (!p[2] || (cur_y < dst_y)) &&
                          (!p[3] || (dst_y < cur_y));

    assign miter_fail = ~(onehot_exact & local_exact & no_y_to_x_turn & no_overshoot);
endmodule
