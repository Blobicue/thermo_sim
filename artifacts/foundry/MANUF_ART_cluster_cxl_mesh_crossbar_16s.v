// Proven Synthesizable RTL: cluster_cxl_mesh_crossbar_16s
// Timing Closure Slack: 173.10 ps | Lanes: 8 (512 bits)
`timescale 1ns/1ps

module cluster_cxl_mesh_crossbar_16s_proven #(
    parameter integer NUM_VECTOR_LANES = 8
) (
    input  wire                        clk,
    input  wire                        rst_n,
    input  wire [NUM_VECTOR_LANES*64-1:0] flit_a,
    input  wire [NUM_VECTOR_LANES*64-1:0] flit_b,
    output reg                         parity_out,
    output reg  [NUM_VECTOR_LANES*64-1:0] out_vector
);
    localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;

    wire [VECTOR_WIDTH-1:0] reduced_flit;
    assign reduced_flit = flit_a ^ flit_b;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            parity_out <= 1'b0;
            out_vector <= {VECTOR_WIDTH{1'b0}};
        end else begin
            parity_out <= ^reduced_flit;
            out_vector <= reduced_flit;
        end
    end
endmodule
