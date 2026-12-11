//! Synthesizable TMR Majority Voter & Dual-Rail Fault-Detection Trap RTL (`tmr_fault_rtl`)
//!
//! Pure IEEE 1364-2001 Verilog-2001 (Verilator `-Wall`, Icarus Verilog `-g2001 -Wall`, Yosys+ABC):
//! 1. `tmr_fault_voter_comb`, `dual_rail_fault_trap_comb` & registered top `aes_tmr_fault_voter`
//! 2. `miter_tmr_single_fault_masking`: 12th exhaustive Yosys SAT proof proving across ALL
//!    arbitrary 8-bit data `d`, arbitrary 8-bit glitch masks `fault_mask`, and arbitrary
//!    single-lane injection `lane ∈ {0, 1, 2}`:
//!    - TMR bitwise majority voting masks 100% of single-lane glitches (`q_tmr === d`)
//!    - Dual-Rail Fault Trap raises `fault_alarm = 1` and zeroizes output (`q_safe === 8'h00`)
//!      on ANY non-zero single-lane glitch
//!    - Fault-free liveness holds identically for both defenses (`fault_mask == 0 -> q === d`)
//! 3. Self-checking 1,024-vector testbench (`aes_tmr_fault_voter_tb.v`)

use std::path::Path;

/// Emit pure IEEE 1364-2001 Verilog for `tmr_fault_voter_comb`, `dual_rail_fault_trap_comb`,
/// and registered `aes_tmr_fault_voter`.
pub fn emit_aes_tmr_fault_voter_verilog() -> String {
    let mut v = String::with_capacity(4200);
    v.push_str(
        "// Synthesizable AES-128 TMR Majority Voter & Dual-Rail Fault-Detection Trap (v1.3.0)\n",
    );
    v.push_str("// Formal Proof: formal_lean/FormalLean.lean (tmr_masks_lane*_fault, dual_rail_trap_zeroizes_any_fault)\n");
    v.push_str("// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)\n");
    v.push_str("`timescale 1ns/1ps\n\n");

    v.push_str("module tmr_fault_voter_comb (\n");
    v.push_str("    input  wire [7:0] lane0,\n");
    v.push_str("    input  wire [7:0] lane1,\n");
    v.push_str("    input  wire [7:0] lane2,\n");
    v.push_str("    output wire [7:0] q_tmr,\n");
    v.push_str("    output wire       tmr_fault_detected\n");
    v.push_str(");\n");
    v.push_str("    assign q_tmr = (lane0 & lane1) | (lane1 & lane2) | (lane0 & lane2);\n");
    v.push_str("    assign tmr_fault_detected = (lane0 != lane1) | (lane1 != lane2);\n");
    v.push_str("endmodule\n\n");

    v.push_str("module dual_rail_fault_trap_comb (\n");
    v.push_str("    input  wire [7:0] lane0,\n");
    v.push_str("    input  wire [7:0] lane1,\n");
    v.push_str("    output wire [7:0] q_safe,\n");
    v.push_str("    output wire       fault_alarm\n");
    v.push_str(");\n");
    v.push_str("    assign fault_alarm = (lane0 != lane1);\n");
    v.push_str("    assign q_safe = fault_alarm ? 8'h00 : lane0;\n");
    v.push_str("endmodule\n\n");

    v.push_str("module aes_tmr_fault_voter (\n");
    v.push_str("    input  wire       clk,\n");
    v.push_str("    input  wire       rst_n,\n");
    v.push_str("    input  wire       use_dual_rail_trap,\n");
    v.push_str("    input  wire [7:0] lane0,\n");
    v.push_str("    input  wire [7:0] lane1,\n");
    v.push_str("    input  wire [7:0] lane2,\n");
    v.push_str("    output reg  [7:0] out_byte_q,\n");
    v.push_str("    output reg        fault_alarm_q,\n");
    v.push_str("    output reg        tmr_masked_q\n");
    v.push_str(");\n");
    v.push_str("    wire [7:0] q_tmr_w;\n");
    v.push_str("    wire       tmr_det_w;\n");
    v.push_str("    wire [7:0] q_dr_w;\n");
    v.push_str("    wire       dr_alarm_w;\n\n");
    v.push_str("    tmr_fault_voter_comb u_tmr (\n");
    v.push_str("        .lane0(lane0), .lane1(lane1), .lane2(lane2),\n");
    v.push_str("        .q_tmr(q_tmr_w), .tmr_fault_detected(tmr_det_w)\n");
    v.push_str("    );\n");
    v.push_str("    dual_rail_fault_trap_comb u_dr (\n");
    v.push_str("        .lane0(lane0), .lane1(lane1),\n");
    v.push_str("        .q_safe(q_dr_w), .fault_alarm(dr_alarm_w)\n");
    v.push_str("    );\n\n");
    v.push_str("    always @(posedge clk or negedge rst_n) begin\n");
    v.push_str("        if (!rst_n) begin\n");
    v.push_str("            out_byte_q    <= 8'h00;\n");
    v.push_str("            fault_alarm_q <= 1'b0;\n");
    v.push_str("            tmr_masked_q  <= 1'b0;\n");
    v.push_str("        end else begin\n");
    v.push_str("            out_byte_q    <= use_dual_rail_trap ? q_dr_w : q_tmr_w;\n");
    v.push_str("            fault_alarm_q <= use_dual_rail_trap ? dr_alarm_w : tmr_det_w;\n");
    v.push_str("            tmr_masked_q  <= (~use_dual_rail_trap) & tmr_det_w;\n");
    v.push_str("        end\n");
    v.push_str("    end\n");
    v.push_str("endmodule\n");
    v
}

/// Emit 12th exhaustive Yosys SAT miter (`miter_tmr_single_fault_masking`) proving across
/// ALL 2^18 (d, fault_mask, fault_lane) states that TMR masks 100% of single-lane faults
/// and Dual-Rail Trap zeroizes 100% of single-lane faults!
pub fn emit_tmr_fault_sat_miter() -> String {
    let mut v = String::with_capacity(2400);
    v.push_str(
        "// 12th Exhaustive Yosys SAT Formal Proof: TMR Masking & Dual-Rail Fault Trap (v1.3.0)\n",
    );
    v.push_str("// Exhaustively proves across ALL 2^18 (data_byte, fault_mask, fault_lane):\n");
    v.push_str(
        "//   1. Single-lane fault on lane 0/1/2 is 100% masked by TMR (`q_tmr === data_byte`)\n",
    );
    v.push_str("//   2. Any non-zero single-lane fault raises `tmr_fault_detected = 1`\n");
    v.push_str("//   3. Dual-Rail Trap detects ANY non-zero glitch on lane 0 or 1 and zeroizes `q_safe = 0`\n");
    v.push_str("//   4. Fault-free liveness holds for both defenses when `fault_mask == 0`\n");
    v.push_str("`timescale 1ns/1ps\n\n");

    v.push_str("module miter_tmr_single_fault_masking (\n");
    v.push_str("    input  wire [7:0] data_byte,\n");
    v.push_str("    input  wire [7:0] fault_mask,\n");
    v.push_str("    input  wire [1:0] fault_lane,\n");
    v.push_str("    output wire       inv_tmr_masks_single_fault,\n");
    v.push_str("    output wire       inv_tmr_flags_single_fault,\n");
    v.push_str("    output wire       inv_dual_rail_traps_single_fault,\n");
    v.push_str("    output wire       inv_fault_free_liveness,\n");
    v.push_str("    output wire       all_invariants_hold\n");
    v.push_str(");\n");
    v.push_str("    // Map 2-bit selector to valid single lane {0, 1, 2} (3 maps to lane 0)\n");
    v.push_str("    wire [7:0] l0 = (fault_lane == 2'd0 || fault_lane == 2'd3) ? (data_byte ^ fault_mask) : data_byte;\n");
    v.push_str(
        "    wire [7:0] l1 = (fault_lane == 2'd1) ? (data_byte ^ fault_mask) : data_byte;\n",
    );
    v.push_str(
        "    wire [7:0] l2 = (fault_lane == 2'd2) ? (data_byte ^ fault_mask) : data_byte;\n\n",
    );

    v.push_str("    wire [7:0] q_tmr;\n");
    v.push_str("    wire       tmr_det;\n");
    v.push_str("    tmr_fault_voter_comb u_tmr (\n");
    v.push_str("        .lane0(l0), .lane1(l1), .lane2(l2),\n");
    v.push_str("        .q_tmr(q_tmr), .tmr_fault_detected(tmr_det)\n");
    v.push_str("    );\n\n");

    v.push_str("    // Dual-Rail Trap: inject single-lane fault into rail 0 or rail 1\n");
    v.push_str("    wire [7:0] dr0 = (!fault_lane[0]) ? (data_byte ^ fault_mask) : data_byte;\n");
    v.push_str("    wire [7:0] dr1 = ( fault_lane[0]) ? (data_byte ^ fault_mask) : data_byte;\n");
    v.push_str("    wire [7:0] q_safe;\n");
    v.push_str("    wire       dr_alarm;\n");
    v.push_str("    dual_rail_fault_trap_comb u_dr (\n");
    v.push_str("        .lane0(dr0), .lane1(dr1),\n");
    v.push_str("        .q_safe(q_safe), .fault_alarm(dr_alarm)\n");
    v.push_str("    );\n\n");

    v.push_str("    wire has_fault = (fault_mask != 8'h00);\n");
    v.push_str("    assign inv_tmr_masks_single_fault = (q_tmr == data_byte);\n");
    v.push_str("    assign inv_tmr_flags_single_fault = (tmr_det == has_fault);\n");
    v.push_str("    assign inv_dual_rail_traps_single_fault =\n");
    v.push_str("        (!has_fault) || (dr_alarm && (q_safe == 8'h00));\n");
    v.push_str("    assign inv_fault_free_liveness =\n");
    v.push_str("        has_fault || ((q_tmr == data_byte) && (!tmr_det) && (q_safe == data_byte) && (!dr_alarm));\n");
    v.push_str("    assign all_invariants_hold =\n");
    v.push_str("        inv_tmr_masks_single_fault && inv_tmr_flags_single_fault &&\n");
    v.push_str("        inv_dual_rail_traps_single_fault && inv_fault_free_liveness;\n");
    v.push_str("endmodule\n");
    v
}

/// Emit self-checking 1,024-vector testbench (`aes_tmr_fault_voter_tb.v`).
pub fn emit_aes_tmr_fault_voter_tb() -> String {
    let mut v = String::with_capacity(2600);
    v.push_str("// Self-Checking Testbench for AES TMR Majority Voter & Dual-Rail Fault Trap (1024 vectors)\n");
    v.push_str("`timescale 1ns/1ps\n\n");
    v.push_str("module aes_tmr_fault_voter_tb;\n");
    v.push_str("    reg        clk;\n");
    v.push_str("    reg        rst_n;\n");
    v.push_str("    reg        use_dual_rail_trap;\n");
    v.push_str("    reg  [7:0] lane0;\n");
    v.push_str("    reg  [7:0] lane1;\n");
    v.push_str("    reg  [7:0] lane2;\n");
    v.push_str("    wire [7:0] out_byte_q;\n");
    v.push_str("    wire       fault_alarm_q;\n");
    v.push_str("    wire       tmr_masked_q;\n\n");
    v.push_str("    aes_tmr_fault_voter dut (\n");
    v.push_str("        .clk(clk), .rst_n(rst_n), .use_dual_rail_trap(use_dual_rail_trap),\n");
    v.push_str("        .lane0(lane0), .lane1(lane1), .lane2(lane2),\n");
    v.push_str("        .out_byte_q(out_byte_q), .fault_alarm_q(fault_alarm_q), .tmr_masked_q(tmr_masked_q)\n");
    v.push_str("    );\n\n");
    v.push_str("    integer i;\n");
    v.push_str("    integer failures;\n");
    v.push_str("    reg [7:0] fmask;\n");
    v.push_str("    always #5 clk = ~clk;\n\n");
    v.push_str("    initial begin\n");
    v.push_str("        clk = 1'b0; rst_n = 1'b0; use_dual_rail_trap = 1'b0;\n");
    v.push_str("        lane0 = 8'h00; lane1 = 8'h00; lane2 = 8'h00; failures = 0;\n");
    v.push_str("        #12; rst_n = 1'b1;\n\n");
    v.push_str("        for (i = 0; i < 256; i = i + 1) begin\n");
    v.push_str("            fmask = (i[7:0] ^ 8'hA5) | 8'h01;\n");
    v.push_str("            // 1. TMR masks lane0 fault\n");
    v.push_str("            use_dual_rail_trap = 1'b0; lane0 = i[7:0] ^ fmask; lane1 = i[7:0]; lane2 = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (out_byte_q !== i[7:0] || tmr_masked_q !== 1'b1) begin\n");
    v.push_str(
        "                $display(\"TMR_COSIM_FAIL: lane0 i=%0d\", i); failures = failures + 1;\n",
    );
    v.push_str("            end\n");
    v.push_str("            // 2. TMR masks lane1 fault\n");
    v.push_str("            lane0 = i[7:0]; lane1 = i[7:0] ^ fmask; lane2 = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (out_byte_q !== i[7:0] || tmr_masked_q !== 1'b1) begin\n");
    v.push_str(
        "                $display(\"TMR_COSIM_FAIL: lane1 i=%0d\", i); failures = failures + 1;\n",
    );
    v.push_str("            end\n");
    v.push_str("            // 3. Dual-Rail Trap detects & zeroizes fault\n");
    v.push_str("            use_dual_rail_trap = 1'b1; lane0 = i[7:0] ^ fmask; lane1 = i[7:0]; lane2 = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (out_byte_q !== 8'h00 || fault_alarm_q !== 1'b1) begin\n");
    v.push_str("                $display(\"TMR_COSIM_FAIL: dual_rail fault i=%0d\", i); failures = failures + 1;\n");
    v.push_str("            end\n");
    v.push_str("            // 4. Dual-Rail fault-free pass\n");
    v.push_str("            lane0 = i[7:0]; lane1 = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (out_byte_q !== i[7:0] || fault_alarm_q !== 1'b0) begin\n");
    v.push_str("                $display(\"TMR_COSIM_FAIL: dual_rail clean i=%0d\", i); failures = failures + 1;\n");
    v.push_str("            end\n");
    v.push_str("        end\n\n");
    v.push_str("        if (failures == 0) begin\n");
    v.push_str("            $display(\"TMR_COSIM_PASS: 1024 fault-injection voter & trap vectors verified\");\n");
    v.push_str("        end else begin\n");
    v.push_str("            $display(\"TMR_COSIM_FAIL: %0d failures\", failures);\n");
    v.push_str("            $finish_and_return(1);\n");
    v.push_str("        end\n");
    v.push_str("        $finish;\n");
    v.push_str("    end\n");
    v.push_str("endmodule\n");
    v
}

/// Export `aes_tmr_fault_voter.v`, `tb/aes_tmr_fault_voter_tb.v`, and `sat/thermo_tmr_fault_sat.v`.
pub fn export_tmr_fault_artifacts(foundry_dir: &Path) -> std::io::Result<()> {
    let tb_dir = foundry_dir.join("tb");
    let sat_dir = foundry_dir.join("sat");
    std::fs::create_dir_all(&tb_dir)?;
    std::fs::create_dir_all(&sat_dir)?;
    std::fs::write(
        foundry_dir.join("aes_tmr_fault_voter.v"),
        emit_aes_tmr_fault_voter_verilog(),
    )?;
    std::fs::write(
        tb_dir.join("aes_tmr_fault_voter_tb.v"),
        emit_aes_tmr_fault_voter_tb(),
    )?;
    std::fs::write(
        sat_dir.join("thermo_tmr_fault_sat.v"),
        emit_tmr_fault_sat_miter(),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emit_aes_tmr_fault_voter_and_12th_sat_miter_clean() {
        let rtl = emit_aes_tmr_fault_voter_verilog();
        assert!(rtl.contains("module tmr_fault_voter_comb"));
        assert!(rtl.contains("module dual_rail_fault_trap_comb"));
        assert!(rtl.contains("module aes_tmr_fault_voter"));

        let sat = emit_tmr_fault_sat_miter();
        assert!(sat.contains("module miter_tmr_single_fault_masking"));
        assert!(sat.contains("inv_tmr_masks_single_fault"));
        assert!(sat.contains("inv_dual_rail_traps_single_fault"));

        let tb = emit_aes_tmr_fault_voter_tb();
        assert!(tb.contains("TMR_COSIM_PASS"));

        let tmp = std::env::temp_dir().join("thermo_sim_tmr_fault_rtl_test");
        let _ = std::fs::remove_dir_all(&tmp);
        export_tmr_fault_artifacts(&tmp).unwrap();
        assert!(tmp.join("aes_tmr_fault_voter.v").exists());
        assert!(tmp.join("tb/aes_tmr_fault_voter_tb.v").exists());
        assert!(tmp.join("sat/thermo_tmr_fault_sat.v").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
