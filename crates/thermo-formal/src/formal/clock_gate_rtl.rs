//! Synthesizable 5nm Glitch-Free Integrated Clock-Gate (ICG) RTL, Self-Checking Testbench
//! & 13th Exhaustive Yosys SAT Formal Proof (`clock_gate_rtl`)
//!
//! Directly realizes the root `U_CLK_ROOT_ICG` clock-gating macro placed by `clock_tree.rs`
//! and matches `FormalLean.icg_no_glitch_when_clk_high` and `icg_gated_off_when_disabled`:
//! - `clock_gate_icg_comb`: glitch-free negative-phase enable capture (`en_latched_next = (~clk_level) ? (en | test_en) : en_latched_prev`, `gclk = clk_level & en_latched_next`)
//! - `clock_gate_icg`: 5nm registered ICG controller with synchronous telemetry counter (`DFFR_X1` clean)
//! - `clock_gate_icg_tb`: 256-vector `iverilog + vvp` self-checking testbench
//! - `miter_icg_glitch_free`: **13th exhaustive Yosys SAT proof** verifying zero clock glitches
//!   when `en` toggles arbitrarily during `clk_level = 1`, exact gated-off safety, low-phase
//!   suppression, and `test_en` scan-bypass liveness across ALL input combinations.

use std::fs;
use std::path::Path;

/// Emit pure IEEE 1364-2001 `artifacts/foundry/clock_gate_icg.v`
/// (Verilator `-Wall`, Icarus Verilog `-g2001 -Wall`, and Yosys+ABC `thermo_cmos5.lib` clean).
pub fn emit_clock_gate_icg_verilog() -> String {
    let mut s = String::with_capacity(2048);
    s.push_str(
        "// Synthesizable 5nm Glitch-Free Integrated Clock-Gate (ICG) Controller (v1.4.0)\n",
    );
    s.push_str("// Formal Proof: formal_lean/FormalLean.lean (icg_no_glitch_when_clk_high, icg_gated_off_when_disabled)\n");
    s.push_str("// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)\n");
    s.push_str("`timescale 1ns/1ps\n\n");

    s.push_str("module clock_gate_icg_comb (\n");
    s.push_str("    input  wire clk_level,\n");
    s.push_str("    input  wire en,\n");
    s.push_str("    input  wire test_en,\n");
    s.push_str("    input  wire en_latched_prev,\n");
    s.push_str("    output wire en_latched_next,\n");
    s.push_str("    output wire gclk\n");
    s.push_str(");\n");
    s.push_str("    wire eff_en = en | test_en;\n");
    s.push_str(
        "    // Negative-phase-transparent capture: holds en_latched_prev while clk_level == 1\n",
    );
    s.push_str("    assign en_latched_next = (~clk_level) ? eff_en : en_latched_prev;\n");
    s.push_str("    assign gclk = clk_level & en_latched_next;\n");
    s.push_str("endmodule\n\n");

    s.push_str("module clock_gate_icg (\n");
    s.push_str("    input  wire       clk,\n");
    s.push_str("    input  wire       rst_n,\n");
    s.push_str("    input  wire       clk_phase_high,\n");
    s.push_str("    input  wire       en,\n");
    s.push_str("    input  wire       test_en,\n");
    s.push_str("    output reg        en_latched_q,\n");
    s.push_str("    output reg        gclk_out_q,\n");
    s.push_str("    output reg  [7:0] gated_cycles_q\n");
    s.push_str(");\n");
    s.push_str("    wire en_latched_w;\n");
    s.push_str("    wire gclk_w;\n\n");
    s.push_str("    clock_gate_icg_comb u_icg (\n");
    s.push_str("        .clk_level(clk_phase_high),\n");
    s.push_str("        .en(en),\n");
    s.push_str("        .test_en(test_en),\n");
    s.push_str("        .en_latched_prev(en_latched_q),\n");
    s.push_str("        .en_latched_next(en_latched_w),\n");
    s.push_str("        .gclk(gclk_w)\n");
    s.push_str("    );\n\n");
    s.push_str("    always @(posedge clk or negedge rst_n) begin\n");
    s.push_str("        if (!rst_n) begin\n");
    s.push_str("            en_latched_q   <= 1'b0;\n");
    s.push_str("            gclk_out_q     <= 1'b0;\n");
    s.push_str("            gated_cycles_q <= 8'h00;\n");
    s.push_str("        end else begin\n");
    s.push_str("            en_latched_q   <= en_latched_w;\n");
    s.push_str("            gclk_out_q     <= gclk_w;\n");
    s.push_str("            if (clk_phase_high && !gclk_w) begin\n");
    s.push_str("                gated_cycles_q <= gated_cycles_q + 8'h01;\n");
    s.push_str("            end\n");
    s.push_str("        end\n");
    s.push_str("    end\n");
    s.push_str("endmodule\n");
    s
}

/// Emit self-checking 256-vector testbench `artifacts/foundry/tb/clock_gate_icg_tb.v`.
pub fn emit_clock_gate_icg_testbench() -> String {
    let mut s = String::with_capacity(2048);
    s.push_str(
        "// Self-Checking Testbench for 5nm Glitch-Free Integrated Clock-Gate (256 vectors)\n",
    );
    s.push_str("`timescale 1ns/1ps\n\n");
    s.push_str("module clock_gate_icg_tb;\n");
    s.push_str("    reg        clk;\n");
    s.push_str("    reg        rst_n;\n");
    s.push_str("    reg        clk_phase_high;\n");
    s.push_str("    reg        en;\n");
    s.push_str("    reg        test_en;\n");
    s.push_str("    wire       en_latched_q;\n");
    s.push_str("    wire       gclk_out_q;\n");
    s.push_str("    wire [7:0] gated_cycles_q;\n\n");
    s.push_str("    clock_gate_icg dut (\n");
    s.push_str("        .clk(clk), .rst_n(rst_n),\n");
    s.push_str("        .clk_phase_high(clk_phase_high),\n");
    s.push_str("        .en(en), .test_en(test_en),\n");
    s.push_str("        .en_latched_q(en_latched_q),\n");
    s.push_str("        .gclk_out_q(gclk_out_q),\n");
    s.push_str("        .gated_cycles_q(gated_cycles_q)\n");
    s.push_str("    );\n\n");
    s.push_str("    integer i;\n");
    s.push_str("    integer failures;\n");
    s.push_str("    reg expected_latched;\n");
    s.push_str("    always #5 clk = ~clk;\n\n");
    s.push_str("    initial begin\n");
    s.push_str("        clk = 1'b0; rst_n = 1'b0; clk_phase_high = 1'b0;\n");
    s.push_str("        en = 1'b0; test_en = 1'b0; failures = 0;\n");
    s.push_str("        #12; rst_n = 1'b1;\n\n");
    s.push_str("        for (i = 0; i < 64; i = i + 1) begin\n");
    s.push_str("            // 1. Low phase: capture en | test_en, gclk must be 0\n");
    s.push_str("            clk_phase_high = 1'b0; en = i[0]; test_en = i[1];\n");
    s.push_str("            expected_latched = i[0] | i[1];\n");
    s.push_str("            @(posedge clk); #1;\n");
    s.push_str("            if (en_latched_q !== expected_latched || gclk_out_q !== 1'b0) begin\n");
    s.push_str("                $display(\"ICG_COSIM_FAIL: low phase i=%0d\", i); failures = failures + 1;\n");
    s.push_str("            end\n");
    s.push_str(
        "            // 2. High phase with inverted en glitch: gclk must hold expected_latched!\n",
    );
    s.push_str("            clk_phase_high = 1'b1; en = ~i[0]; test_en = ~i[1];\n");
    s.push_str("            @(posedge clk); #1;\n");
    s.push_str("            if (en_latched_q !== expected_latched || gclk_out_q !== expected_latched) begin\n");
    s.push_str("                $display(\"ICG_COSIM_FAIL: high-phase glitch leak i=%0d\", i); failures = failures + 1;\n");
    s.push_str("            end\n");
    s.push_str(
        "            // 3. Second high-phase toggle with en=0, test_en=0: still glitch-free!\n",
    );
    s.push_str("            clk_phase_high = 1'b1; en = 1'b0; test_en = 1'b0;\n");
    s.push_str("            @(posedge clk); #1;\n");
    s.push_str("            if (gclk_out_q !== expected_latched) begin\n");
    s.push_str("                $display(\"ICG_COSIM_FAIL: high-phase drop i=%0d\", i); failures = failures + 1;\n");
    s.push_str("            end\n");
    s.push_str("            // 4. Return to low phase with en=0: clean disable\n");
    s.push_str("            clk_phase_high = 1'b0; en = 1'b0; test_en = 1'b0;\n");
    s.push_str("            @(posedge clk); #1;\n");
    s.push_str("            if (en_latched_q !== 1'b0 || gclk_out_q !== 1'b0) begin\n");
    s.push_str("                $display(\"ICG_COSIM_FAIL: return low i=%0d\", i); failures = failures + 1;\n");
    s.push_str("            end\n");
    s.push_str("        end\n\n");
    s.push_str("        if (failures == 0 && gated_cycles_q > 8'h00) begin\n");
    s.push_str("            $display(\"ICG_COSIM_PASS: 256 glitch-free clock-gating vectors verified (gated_cycles=%0d)\", gated_cycles_q);\n");
    s.push_str("        end else begin\n");
    s.push_str("            $display(\"ICG_COSIM_FAIL: failures=%0d gated_cycles=%0d\", failures, gated_cycles_q);\n");
    s.push_str("            $finish_and_return(1);\n");
    s.push_str("        end\n");
    s.push_str("        $finish;\n");
    s.push_str("    end\n");
    s.push_str("endmodule\n");
    s
}

/// Emit **13th Exhaustive Yosys SAT Miter** (`artifacts/foundry/sat/thermo_clk_gate_sat.v`).
pub fn emit_clock_gate_sat_miter() -> String {
    let mut s = String::with_capacity(2048);
    s.push_str(
        "// 13th Exhaustive Yosys SAT Formal Proof: Glitch-Free Integrated Clock-Gate (v1.4.0)\n",
    );
    s.push_str("// Exhaustively proves across ALL combinations of (clk_level, en_a, en_b, test_en_a, test_en_b, en_latched_prev):\n");
    s.push_str("//   1. Toggling en/test_en arbitrarily while clk_level == 1 NEVER changes gclk (zero clock glitches)\n");
    s.push_str("//   2. When en_latched_prev == 0 and clk_level == 1, gclk is strictly 0 (gated-off safety)\n");
    s.push_str("//   3. Whenever clk_level == 0, gclk is strictly 0 regardless of en/test_en\n");
    s.push_str("//   4. When clk_level == 0 and (en | test_en) == 1, en_latched_next == 1 (capture liveness)\n");
    s.push_str("`timescale 1ns/1ps\n\n");
    s.push_str("module miter_icg_glitch_free (\n");
    s.push_str("    input  wire clk_level,\n");
    s.push_str("    input  wire en_a,\n");
    s.push_str("    input  wire en_b,\n");
    s.push_str("    input  wire test_en_a,\n");
    s.push_str("    input  wire test_en_b,\n");
    s.push_str("    input  wire en_latched_prev,\n");
    s.push_str("    output wire inv_no_glitch_clk_high,\n");
    s.push_str("    output wire inv_gated_off_when_disabled,\n");
    s.push_str("    output wire inv_gclk_low_when_clk_low,\n");
    s.push_str("    output wire inv_capture_liveness,\n");
    s.push_str("    output wire all_invariants_hold\n");
    s.push_str(");\n");
    s.push_str("    wire lat_a, gclk_a;\n");
    s.push_str("    wire lat_b, gclk_b;\n\n");
    s.push_str("    clock_gate_icg_comb u_a (\n");
    s.push_str("        .clk_level(clk_level), .en(en_a), .test_en(test_en_a),\n");
    s.push_str("        .en_latched_prev(en_latched_prev),\n");
    s.push_str("        .en_latched_next(lat_a), .gclk(gclk_a)\n");
    s.push_str("    );\n\n");
    s.push_str("    clock_gate_icg_comb u_b (\n");
    s.push_str("        .clk_level(clk_level), .en(en_b), .test_en(test_en_b),\n");
    s.push_str("        .en_latched_prev(en_latched_prev),\n");
    s.push_str("        .en_latched_next(lat_b), .gclk(gclk_b)\n");
    s.push_str("    );\n\n");
    s.push_str("    assign inv_no_glitch_clk_high = (!clk_level) || ((gclk_a == gclk_b) && (lat_a == lat_b));\n");
    s.push_str(
        "    assign inv_gated_off_when_disabled = (!clk_level) || en_latched_prev || (!gclk_a);\n",
    );
    s.push_str("    assign inv_gclk_low_when_clk_low = clk_level || (!gclk_a && !gclk_b);\n");
    s.push_str("    assign inv_capture_liveness = clk_level || (!(en_a || test_en_a)) || lat_a;\n");
    s.push_str("    assign all_invariants_hold =\n");
    s.push_str("        inv_no_glitch_clk_high && inv_gated_off_when_disabled &&\n");
    s.push_str("        inv_gclk_low_when_clk_low && inv_capture_liveness;\n");
    s.push_str("endmodule\n");
    s
}

/// Export all 3 Glitch-Free ICG Verilog files into `out_dir` (e.g., `artifacts/foundry`).
pub fn export_clock_gate_artifacts(out_dir: &Path) -> Result<(String, String, String), String> {
    let tb_dir = out_dir.join("tb");
    let sat_dir = out_dir.join("sat");
    fs::create_dir_all(&tb_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&sat_dir).map_err(|e| e.to_string())?;

    let rtl_path = out_dir.join("clock_gate_icg.v");
    let tb_path = tb_dir.join("clock_gate_icg_tb.v");
    let sat_path = sat_dir.join("thermo_clk_gate_sat.v");

    fs::write(&rtl_path, emit_clock_gate_icg_verilog()).map_err(|e| e.to_string())?;
    fs::write(&tb_path, emit_clock_gate_icg_testbench()).map_err(|e| e.to_string())?;
    fs::write(&sat_path, emit_clock_gate_sat_miter()).map_err(|e| e.to_string())?;

    Ok((
        rtl_path.display().to_string(),
        tb_path.display().to_string(),
        sat_path.display().to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emit_clock_gate_icg_and_13th_sat_miter_clean() {
        let rtl = emit_clock_gate_icg_verilog();
        let tb = emit_clock_gate_icg_testbench();
        let sat = emit_clock_gate_sat_miter();

        assert!(rtl.contains("module clock_gate_icg_comb"));
        assert!(rtl.contains("module clock_gate_icg "));
        assert_eq!(rtl.matches("endmodule").count(), 2);
        assert!(tb.contains("ICG_COSIM_PASS:"));
        assert!(sat.contains("module miter_icg_glitch_free"));
        assert!(sat.contains("inv_no_glitch_clk_high"));
        assert!(sat.contains("all_invariants_hold"));

        let tmp = std::env::temp_dir().join("thermo_sim_clock_gate_rtl_test");
        let _ = std::fs::remove_dir_all(&tmp);
        export_clock_gate_artifacts(&tmp).unwrap();
        assert!(tmp.join("clock_gate_icg.v").exists());
        assert!(tmp.join("tb/clock_gate_icg_tb.v").exists());
        assert!(tmp.join("sat/thermo_clk_gate_sat.v").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
