// ============================================================================
// 23rd Exhaustive Yosys SAT Proof: Combined DOM + TMR Fault-Masking & Alarm Miter
// Proves across ALL 2^58 combinations of (a0, a1, b0, b1, z_fresh, fault_copy, f0, f1):
//   1. Single-copy fault masking (0% SDC): corrupting ANY subset of bits in copy A, B, or C
//      preserves exact masked output `c0_voted ^ c1_voted == (a0 ^ a1) & (b0 ^ b1)`.
//   2. Fault-alarm completeness (100% FDR): any non-zero single-copy fault asserts `fault_alarm = 1`.
//   3. Zero false alarms: zero fault guarantees `fault_alarm = 0`.
// ============================================================================

module miter_dom_tmr_sec_and (
    input  wire [7:0] a0,
    input  wire [7:0] a1,
    input  wire [7:0] b0,
    input  wire [7:0] b1,
    input  wire [7:0] z_fresh,
    input  wire [1:0] fault_copy,
    input  wire [7:0] fault_mask_c0,
    input  wire [7:0] fault_mask_c1,
    output wire       miter_fail
);
    // Clean DOM-indep 2-share AND core outputs (identical across copies A, B, C before fault)
    wire [7:0] clean_c0 = (a0 & b0) ^ ((a0 & b1) ^ z_fresh);
    wire [7:0] clean_c1 = (a1 & b1) ^ ((a1 & b0) ^ z_fresh);

    // Inject arbitrary single-copy fault into copy 0 (A), 1 (B), or 2 (C); fault_copy==3 => no fault
    wire [7:0] c0_a = (fault_copy == 2'd0) ? (clean_c0 ^ fault_mask_c0) : clean_c0;
    wire [7:0] c1_a = (fault_copy == 2'd0) ? (clean_c1 ^ fault_mask_c1) : clean_c1;

    wire [7:0] c0_b = (fault_copy == 2'd1) ? (clean_c0 ^ fault_mask_c0) : clean_c0;
    wire [7:0] c1_b = (fault_copy == 2'd1) ? (clean_c1 ^ fault_mask_c1) : clean_c1;

    wire [7:0] c0_c = (fault_copy == 2'd2) ? (clean_c0 ^ fault_mask_c0) : clean_c0;
    wire [7:0] c1_c = (fault_copy == 2'd2) ? (clean_c1 ^ fault_mask_c1) : clean_c1;

    // Bitwise TMR majority voter & hardware discrepancy alarm
    wire [7:0] c0_voted = (c0_a & c0_b) | (c0_a & c0_c) | (c0_b & c0_c);
    wire [7:0] c1_voted = (c1_a & c1_b) | (c1_a & c1_c) | (c1_b & c1_c);
    wire       fault_alarm = (c0_a != c0_b) || (c0_a != c0_c) ||
                             (c1_a != c1_b) || (c1_a != c1_c);

    wire [7:0] expected_and = (a0 ^ a1) & (b0 ^ b1);
    wire       fault_injected = (fault_copy != 2'd3) && ((fault_mask_c0 != 8'd0) || (fault_mask_c1 != 8'd0));

    wire masked_ok = ((c0_voted ^ c1_voted) == expected_and);
    wire alarm_ok  = (fault_alarm == fault_injected);

    assign miter_fail = ~(masked_ok & alarm_ok);
endmodule
