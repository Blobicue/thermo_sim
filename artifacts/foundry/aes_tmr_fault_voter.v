// Synthesizable AES-128 TMR Majority Voter & Dual-Rail Fault-Detection Trap (v1.3.0)
// Formal Proof: formal_lean/FormalLean.lean (tmr_masks_lane*_fault, dual_rail_trap_zeroizes_any_fault)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module tmr_fault_voter_comb (
    input  wire [7:0] lane0,
    input  wire [7:0] lane1,
    input  wire [7:0] lane2,
    output wire [7:0] q_tmr,
    output wire       tmr_fault_detected
);
    assign q_tmr = (lane0 & lane1) | (lane1 & lane2) | (lane0 & lane2);
    assign tmr_fault_detected = (lane0 != lane1) | (lane1 != lane2);
endmodule

module dual_rail_fault_trap_comb (
    input  wire [7:0] lane0,
    input  wire [7:0] lane1,
    output wire [7:0] q_safe,
    output wire       fault_alarm
);
    assign fault_alarm = (lane0 != lane1);
    assign q_safe = fault_alarm ? 8'h00 : lane0;
endmodule

module aes_tmr_fault_voter (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       use_dual_rail_trap,
    input  wire [7:0] lane0,
    input  wire [7:0] lane1,
    input  wire [7:0] lane2,
    output reg  [7:0] out_byte_q,
    output reg        fault_alarm_q,
    output reg        tmr_masked_q
);
    wire [7:0] q_tmr_w;
    wire       tmr_det_w;
    wire [7:0] q_dr_w;
    wire       dr_alarm_w;

    tmr_fault_voter_comb u_tmr (
        .lane0(lane0), .lane1(lane1), .lane2(lane2),
        .q_tmr(q_tmr_w), .tmr_fault_detected(tmr_det_w)
    );
    dual_rail_fault_trap_comb u_dr (
        .lane0(lane0), .lane1(lane1),
        .q_safe(q_dr_w), .fault_alarm(dr_alarm_w)
    );

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            out_byte_q    <= 8'h00;
            fault_alarm_q <= 1'b0;
            tmr_masked_q  <= 1'b0;
        end else begin
            out_byte_q    <= use_dual_rail_trap ? q_dr_w : q_tmr_w;
            fault_alarm_q <= use_dual_rail_trap ? dr_alarm_w : tmr_det_w;
            tmr_masked_q  <= (~use_dual_rail_trap) & tmr_det_w;
        end
    end
endmodule
