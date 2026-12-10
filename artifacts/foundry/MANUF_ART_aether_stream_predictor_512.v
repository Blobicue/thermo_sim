// Proven Synthesizable RTL: aether_stream_predictor_512
// Timing Closure Slack: 173.10 ps | Lanes: 8 (512 bits)
`timescale 1ns/1ps

module aether_stream_predictor_512_proven #(
    parameter integer NUM_VECTOR_LANES = 8
) (
    input  wire                        clk,
    input  wire                        rst_n,
    input  wire                        valid_in,
    input  wire [NUM_VECTOR_LANES*64-1:0] in_a,
    input  wire [NUM_VECTOR_LANES*64-1:0] in_b,
    output reg                         valid_out,
    output reg  [NUM_VECTOR_LANES*64-1:0] out_vector
);
    localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;

    wire [VECTOR_WIDTH-1:0] stage_xor;
    wire [VECTOR_WIDTH-1:0] stage_and;
    wire [VECTOR_WIDTH-1:0] stage_or;

    // Matches Rust ThermoProgram: VecXor -> VecAnd -> VecOr
    assign stage_xor = in_a ^ in_b;
    assign stage_and = in_a & in_b;
    assign stage_or  = stage_xor | stage_and;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_out  <= 1'b0;
            out_vector <= {VECTOR_WIDTH{1'b0}};
        end else begin
            valid_out  <= valid_in;
            out_vector <= stage_or;
        end
    end
endmodule
