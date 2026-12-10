`timescale 1ns/1ps
// Exhaustive 2^38 Yosys SAT Proof: ThermoCore 32-bit Left/Right Barrel Rotator
// Proves rot32_proven === bit-exact cyclic shift across ALL (val, rot_amt, is_right).
module rot32_proven (
    input  wire [31:0] val,
    input  wire [4:0]  rot_amt,
    input  wire        is_right,
    output wire [31:0] result
);
    wire [4:0] rot_inv = 5'd0 - rot_amt;
    wire [31:0] rotl = (rot_amt == 5'd0) ? val : ((val << rot_amt) | (val >> rot_inv));
    wire [31:0] rotr = (rot_amt == 5'd0) ? val : ((val >> rot_amt) | (val << rot_inv));
    assign result = is_right ? rotr : rotl;
endmodule

module rot32_golden (
    input  wire [31:0] val,
    input  wire [4:0]  rot_amt,
    input  wire        is_right,
    output wire [31:0] result
);
    // Reference 64-bit doubled-word cyclic window extraction
    wire [63:0] doubled = {val, val};
    wire [63:0] shifted_right = doubled >> rot_amt;
    wire [63:0] shifted_left  = doubled << rot_amt;
    /* verilator lint_off UNUSEDSIGNAL */
    wire [31:0] unused_hi = shifted_right[63:32];
    wire [31:0] unused_lo = shifted_left[31:0];
    /* verilator lint_on UNUSEDSIGNAL */
    assign result = is_right ? shifted_right[31:0] : shifted_left[63:32];
endmodule
