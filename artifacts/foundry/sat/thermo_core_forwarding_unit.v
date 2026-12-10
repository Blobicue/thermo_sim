`timescale 1ns/1ps
// Exhaustive Yosys SAT Proof: ThermoCore Cascaded WB->ID & WB->EX Bypass Forwarding Priority
// Proves that for any register file value `rf_val`, older WB commit (i0), and younger WB commit (i1),
// the cascaded bypass network selects the exact sequential architectural register value.
module forwarding_unit_proven (
    input  wire [63:0] rf_val,
    input  wire        i0_valid,
    input  wire        i0_we,
    input  wire [2:0]  i0_rd,
    input  wire [63:0] i0_val,
    input  wire        i1_valid,
    input  wire        i1_we,
    input  wire [2:0]  i1_rd,
    input  wire [63:0] i1_val,
    input  wire [2:0]  rs,
    output wire [63:0] ex_operand
);
    // Stage 2 (WB -> ID): latches older instruction i0 if committing to rs
    wire [63:0] id_fwd = (i0_valid && i0_we && (i0_rd == rs)) ? i0_val : rf_val;
    // Stage 3 (WB -> EX): younger instruction i1 strictly overrides id_fwd if writing rs
    assign ex_operand  = (i1_valid && i1_we && (i1_rd == rs)) ? i1_val : id_fwd;
endmodule

module forwarding_unit_golden (
    input  wire [63:0] rf_val,
    input  wire        i0_valid,
    input  wire        i0_we,
    input  wire [2:0]  i0_rd,
    input  wire [63:0] i0_val,
    input  wire        i1_valid,
    input  wire        i1_we,
    input  wire [2:0]  i1_rd,
    input  wire [63:0] i1_val,
    input  wire [2:0]  rs,
    output reg  [63:0] ex_operand
);
    // Sequential architectural specification: execute i0, then execute i1, then read rs
    reg [63:0] arch_reg;
    always @(*) begin
        arch_reg = rf_val;
        if (i0_valid && i0_we && (i0_rd == rs)) begin
            arch_reg = i0_val;
        end
        if (i1_valid && i1_we && (i1_rd == rs)) begin
            arch_reg = i1_val;
        end
        ex_operand = arch_reg;
    end
endmodule
