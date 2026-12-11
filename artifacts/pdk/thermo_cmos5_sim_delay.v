// Delay-Annotated IEEE 1364-2001 5nm Standard-Cell Glitch Simulation Library (v3.0.0)
// Realistic unequal gate propagation delays (matching thermo_cmos5.lib & ngspice .TRAN sweeps)
// so Icarus Verilog (`iverilog -g2001`) models physical combinational glitches in gate-level VCDs!
`timescale 1ns/1ps

module BUF_X1 (
    input  wire A,
    output wire Y
);
    assign #0.009 Y = A;
endmodule

module INV_X1 (
    input  wire A,
    output wire Y
);
    assign #0.008 Y = ~A;
endmodule

module NAND2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign #0.012 Y = ~(A & B);
endmodule

module NOR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign #0.014 Y = ~(A | B);
endmodule

module AND2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign #0.016 Y = A & B;
endmodule

module OR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign #0.018 Y = A | B;
endmodule

module XOR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign #0.025 Y = A ^ B;
endmodule

module XNOR2_X1 (
    input  wire A,
    input  wire B,
    output wire Y
);
    assign #0.027 Y = ~(A ^ B);
endmodule

module MUX2_X1 (
    input  wire A,
    input  wire B,
    input  wire S,
    output wire Y
);
    assign #0.021 Y = S ? B : A;
endmodule

module DFF_X1 (
    input  wire CLK,
    input  wire D,
    output reg  Q
);
    always @(posedge CLK) begin
        Q <= #0.015 D;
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
            Q <= #0.010 1'b0;
        end else begin
            Q <= #0.015 D;
        end
    end
endmodule
