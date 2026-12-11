`timescale 1ns/1ps
// Example external customer 2-share DOM-registered AND core
module my_dom_core (
    input  wire       clk,
    input  wire       rst_n,
    input  wire [7:0] a0, a1, b0, b1, z_fresh,
    output reg  [7:0] c0, c1
);
    reg [7:0] d00_q, d11_q, t01_q, t10_q;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            d00_q <= 8'd0; d11_q <= 8'd0; t01_q <= 8'd0; t10_q <= 8'd0;
            c0 <= 8'd0; c1 <= 8'd0;
        end else begin
            d00_q <= a0 & b0;
            d11_q <= a1 & b1;
            t01_q <= (a0 & b1) ^ z_fresh;
            t10_q <= (a1 & b0) ^ z_fresh;
            c0    <= d00_q ^ t01_q;
            c1    <= d11_q ^ t10_q;
        end
    end
endmodule
