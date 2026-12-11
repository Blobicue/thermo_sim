// 12th Exhaustive Yosys SAT Formal Proof: TMR Masking & Dual-Rail Fault Trap (v1.3.0)
// Exhaustively proves across ALL 2^18 (data_byte, fault_mask, fault_lane):
//   1. Single-lane fault on lane 0/1/2 is 100% masked by TMR (`q_tmr === data_byte`)
//   2. Any non-zero single-lane fault raises `tmr_fault_detected = 1`
//   3. Dual-Rail Trap detects ANY non-zero glitch on lane 0 or 1 and zeroizes `q_safe = 0`
//   4. Fault-free liveness holds for both defenses when `fault_mask == 0`
`timescale 1ns/1ps

module miter_tmr_single_fault_masking (
    input  wire [7:0] data_byte,
    input  wire [7:0] fault_mask,
    input  wire [1:0] fault_lane,
    output wire       inv_tmr_masks_single_fault,
    output wire       inv_tmr_flags_single_fault,
    output wire       inv_dual_rail_traps_single_fault,
    output wire       inv_fault_free_liveness,
    output wire       all_invariants_hold
);
    // Map 2-bit selector to valid single lane {0, 1, 2} (3 maps to lane 0)
    wire [7:0] l0 = (fault_lane == 2'd0 || fault_lane == 2'd3) ? (data_byte ^ fault_mask) : data_byte;
    wire [7:0] l1 = (fault_lane == 2'd1) ? (data_byte ^ fault_mask) : data_byte;
    wire [7:0] l2 = (fault_lane == 2'd2) ? (data_byte ^ fault_mask) : data_byte;

    wire [7:0] q_tmr;
    wire       tmr_det;
    tmr_fault_voter_comb u_tmr (
        .lane0(l0), .lane1(l1), .lane2(l2),
        .q_tmr(q_tmr), .tmr_fault_detected(tmr_det)
    );

    // Dual-Rail Trap: inject single-lane fault into rail 0 or rail 1
    wire [7:0] dr0 = (!fault_lane[0]) ? (data_byte ^ fault_mask) : data_byte;
    wire [7:0] dr1 = ( fault_lane[0]) ? (data_byte ^ fault_mask) : data_byte;
    wire [7:0] q_safe;
    wire       dr_alarm;
    dual_rail_fault_trap_comb u_dr (
        .lane0(dr0), .lane1(dr1),
        .q_safe(q_safe), .fault_alarm(dr_alarm)
    );

    wire has_fault = (fault_mask != 8'h00);
    assign inv_tmr_masks_single_fault = (q_tmr == data_byte);
    assign inv_tmr_flags_single_fault = (tmr_det == has_fault);
    assign inv_dual_rail_traps_single_fault =
        (!has_fault) || (dr_alarm && (q_safe == 8'h00));
    assign inv_fault_free_liveness =
        has_fault || ((q_tmr == data_byte) && (!tmr_det) && (q_safe == data_byte) && (!dr_alarm));
    assign all_invariants_hold =
        inv_tmr_masks_single_fault && inv_tmr_flags_single_fault &&
        inv_dual_rail_traps_single_fault && inv_fault_free_liveness;
endmodule
