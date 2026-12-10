// Behavioral IEEE 1364-2001 Verilog Standard-Cell Simulation Library for thermo_cmos5.lib
// Enables post-synthesis gate-level co-simulation and real per-cell VCD toggle-activity
// power extraction via Icarus Verilog (iverilog + vvp) on Yosys+ABC mapped 5nm netlists.
`timescale 1ns/1ps

module BUF_X1 (
    input  wire A,
    output wire Y
);
    assign Y = A;
endmodule

module INV_X1 (
    input  wire A,
    output wire Y
);
    assign Y = ~A;
endmodule

module NAND2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign Y = ~(A & B);
endmodule

module NOR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign Y = ~(A | B);
endmodule

module AND2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign Y = A & B;
endmodule

module OR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign Y = A | B;
endmodule

module XOR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign Y = A ^ B;
endmodule

module XNOR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign Y = ~(A ^ B);
endmodule

module MUX2_X1 (
    input  wire A,
    input  wire B,
    input  wire S,
    output wire Y
);
    assign Y = S ? B : A;
endmodule

module DFF_X1 (
    input  wire CLK,
    input  wire D,
    output reg  Q
);
    always @(posedge CLK) begin
        Q <= D;
    end
endmodule

module DFFR_X1 (
    input  wire CLK,
    input  wire RST_N,
    input  wire D,
    output reg  Q
);
    always @(posedge CLK or negedge RST_N) begin
        if (!RST_N) begin
            Q <= 1'b0;
        end else begin
            Q <= D;
        end
    end
endmodule
