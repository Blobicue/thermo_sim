// ============================================================================
// 5nm Heterogeneous AI+PQC SoC Power-Domain Isolation & Priority Bus Arbiter (v2.0.0)
// Domains: [0]=ThermoCore+MESI, [1]=WDDL AES, [2]=FIPS 203 ML-KEM NTT, [3]=Systolic AI
// Formal Proofs: Lean 4 Section 18 (`socArbGrant_*`) + 16th Exhaustive Yosys SAT
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys+ABC 5nm clean)
// ============================================================================
`timescale 1ns/1ps

module soc_power_arbiter (
    input  wire        clk,
    input  wire        rst_n,
    input  wire [3:0]  req,
    input  wire [3:0]  pwr_gate,
    input  wire [31:0] bus_in_0,
    input  wire [31:0] bus_in_1,
    input  wire [31:0] bus_in_2,
    input  wire [31:0] bus_in_3,
    output reg  [3:0]  grant,
    output reg  [31:0] iso_bus_0,
    output reg  [31:0] iso_bus_1,
    output reg  [31:0] iso_bus_2,
    output reg  [31:0] iso_bus_3,
    output reg  [31:0] shared_bus_out,
    output reg         bus_valid
);
    // Eligible requests: strictly mask out power-gated domains
    wire [3:0] elig = req & (~pwr_gate);

    // Fixed-priority one-hot grant encoder
    wire [3:0] grant_w;
    assign grant_w[0] = elig[0];
    assign grant_w[1] = (~elig[0]) & elig[1];
    assign grant_w[2] = (~elig[0]) & (~elig[1]) & elig[2];
    assign grant_w[3] = (~elig[0]) & (~elig[1]) & (~elig[2]) & elig[3];

    // Power-domain isolation clamps (force 0 whenever domain is power-gated)
    wire [31:0] iso_0_w = pwr_gate[0] ? 32'd0 : bus_in_0;
    wire [31:0] iso_1_w = pwr_gate[1] ? 32'd0 : bus_in_1;
    wire [31:0] iso_2_w = pwr_gate[2] ? 32'd0 : bus_in_2;
    wire [31:0] iso_3_w = pwr_gate[3] ? 32'd0 : bus_in_3;

    // One-hot isolated bus multiplexer
    wire [31:0] shared_w = grant_w[0] ? iso_0_w :
                           grant_w[1] ? iso_1_w :
                           grant_w[2] ? iso_2_w :
                           grant_w[3] ? iso_3_w :
                                        32'd0;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            grant          <= 4'b0000;
            iso_bus_0      <= 32'd0;
            iso_bus_1      <= 32'd0;
            iso_bus_2      <= 32'd0;
            iso_bus_3      <= 32'd0;
            shared_bus_out <= 32'd0;
            bus_valid      <= 1'b0;
        end else begin
            grant          <= grant_w;
            iso_bus_0      <= iso_0_w;
            iso_bus_1      <= iso_1_w;
            iso_bus_2      <= iso_2_w;
            iso_bus_3      <= iso_3_w;
            shared_bus_out <= shared_w;
            bus_valid      <= |grant_w;
        end
    end
endmodule
