//! Synthesizable Speculative Execution Barrier & InvisiSpec Shadow-Buffer Guard (`spec_barrier_rtl`)
//!
//! Pure IEEE 1364-2001 Verilog-2001 (Verilator `-Wall`, Icarus Verilog `-g2001 -Wall`, Yosys+ABC):
//! 1. `spec_barrier_guard_comb` + `spec_barrier_guard`: Hardware speculative load/cache-fill guard
//!    enforcing 3 defense modes (`0=Unprotected`, `1=LFENCE`, `2=InvisiSpec Shadow Buffer`).
//! 2. `miter_speculative_noninterference`: 11th exhaustive Yosys SAT proof verifying that for ALL
//!    arbitrary pairs of secrets `(secret_line_a, secret_line_b)`, neither `LFENCE` nor `InvisiSpec`
//!    ever triggers a secret-dependent L1 cache fill while `is_speculative = 1` (and both preserve
//!    non-speculative liveness when `is_speculative = 0`).
//! 3. Self-checking IEEE 1364-2001 testbench (`spec_barrier_guard_tb.v`) sweeping all 256 secret
//!    byte indices across all 3 modes (768 vectors).

use std::path::Path;

/// Emit pure IEEE 1364-2001 Verilog for `spec_barrier_guard_comb` + `spec_barrier_guard`.
pub fn emit_spec_barrier_guard_verilog() -> String {
    let mut v = String::with_capacity(4200);
    v.push_str(
        "// Synthesizable Speculative Execution Barrier & InvisiSpec Shadow Guard (v1.1.0)\n",
    );
    v.push_str("// Formal Proof: formal_lean/FormalLean.lean (lfence_blocks_transient_cache_fill, invisispec_rollback_noninterference)\n");
    v.push_str("// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)\n");
    v.push_str("`timescale 1ns/1ps\n\n");

    v.push_str("module spec_barrier_guard_comb (\n");
    v.push_str("    input  wire [1:0] defense_mode,\n");
    v.push_str("    input  wire       load_req,\n");
    v.push_str("    input  wire       is_speculative,\n");
    v.push_str("    input  wire       rob_squash,\n");
    v.push_str("    input  wire       rob_commit,\n");
    v.push_str("    input  wire [7:0] load_line_idx,\n");
    v.push_str("    input  wire       shadow_valid_in,\n");
    v.push_str("    input  wire [7:0] shadow_line_in,\n");
    v.push_str("    output wire       l1_fill_we,\n");
    v.push_str("    output wire [7:0] l1_fill_idx,\n");
    v.push_str("    output wire       shadow_fill_we,\n");
    v.push_str("    output wire       stall_load\n");
    v.push_str(");\n");
    v.push_str("    localparam [1:0] MODE_UNPROTECTED = 2'd0;\n");
    v.push_str("    localparam [1:0] MODE_LFENCE      = 2'd1;\n");
    v.push_str("    localparam [1:0] MODE_INVISISPEC  = 2'd2;\n\n");
    v.push_str("    wire is_unp = (defense_mode == MODE_UNPROTECTED);\n");
    v.push_str("    wire is_lf  = (defense_mode == MODE_LFENCE);\n");
    v.push_str("    wire is_inv = (defense_mode == MODE_INVISISPEC);\n\n");
    v.push_str("    // LFENCE stalls younger loads while any older branch is speculative\n");
    v.push_str("    assign stall_load = is_lf & load_req & is_speculative;\n\n");
    v.push_str("    // InvisiSpec routes speculative fills ONLY into isolated shadow buffer\n");
    v.push_str(
        "    assign shadow_fill_we = is_inv & load_req & is_speculative & (~rob_squash);\n\n",
    );
    v.push_str("    // Attacker-observable L1 tag fill enable:\n");
    v.push_str("    //   - Unprotected: permits speculative loads to pollute L1 (Spectre-v1 vulnerable!)\n");
    v.push_str("    //   - LFENCE     : permits L1 fill ONLY when non-speculative\n");
    v.push_str("    //   - InvisiSpec : permits L1 fill ONLY when non-speculative OR on committed shadow entry\n");
    v.push_str(
        "    wire direct_l1_we = load_req & (~rob_squash) & (is_unp | (~is_speculative));\n",
    );
    v.push_str("    wire commit_sh_we = is_inv & rob_commit & (~rob_squash) & shadow_valid_in;\n");
    v.push_str("    assign l1_fill_we = direct_l1_we | commit_sh_we;\n\n");
    v.push_str("    // Zero-mask output line index whenever l1_fill_we = 0 to prevent side-channel addr bleed\n");
    v.push_str("    assign l1_fill_idx = direct_l1_we ? load_line_idx :\n");
    v.push_str("                         (commit_sh_we ? shadow_line_in : 8'h00);\n");
    v.push_str("endmodule\n\n");

    v.push_str("module spec_barrier_guard (\n");
    v.push_str("    input  wire       clk,\n");
    v.push_str("    input  wire       rst_n,\n");
    v.push_str("    input  wire [1:0] defense_mode,\n");
    v.push_str("    input  wire       load_req,\n");
    v.push_str("    input  wire       is_speculative,\n");
    v.push_str("    input  wire       rob_squash,\n");
    v.push_str("    input  wire       rob_commit,\n");
    v.push_str("    input  wire [7:0] load_line_idx,\n");
    v.push_str("    output reg        l1_fill_we_q,\n");
    v.push_str("    output reg  [7:0] l1_fill_idx_q,\n");
    v.push_str("    output reg        shadow_valid_q,\n");
    v.push_str("    output reg  [7:0] shadow_line_q,\n");
    v.push_str("    output reg        stall_load_q\n");
    v.push_str(");\n");
    v.push_str("    wire       l1_we_w;\n");
    v.push_str("    wire [7:0] l1_idx_w;\n");
    v.push_str("    wire       sh_we_w;\n");
    v.push_str("    wire       stall_w;\n\n");
    v.push_str("    spec_barrier_guard_comb u_comb (\n");
    v.push_str("        .defense_mode(defense_mode),\n");
    v.push_str("        .load_req(load_req),\n");
    v.push_str("        .is_speculative(is_speculative),\n");
    v.push_str("        .rob_squash(rob_squash),\n");
    v.push_str("        .rob_commit(rob_commit),\n");
    v.push_str("        .load_line_idx(load_line_idx),\n");
    v.push_str("        .shadow_valid_in(shadow_valid_q),\n");
    v.push_str("        .shadow_line_in(shadow_line_q),\n");
    v.push_str("        .l1_fill_we(l1_we_w),\n");
    v.push_str("        .l1_fill_idx(l1_idx_w),\n");
    v.push_str("        .shadow_fill_we(sh_we_w),\n");
    v.push_str("        .stall_load(stall_w)\n");
    v.push_str("    );\n\n");
    v.push_str("    always @(posedge clk or negedge rst_n) begin\n");
    v.push_str("        if (!rst_n) begin\n");
    v.push_str("            l1_fill_we_q   <= 1'b0;\n");
    v.push_str("            l1_fill_idx_q  <= 8'h00;\n");
    v.push_str("            shadow_valid_q <= 1'b0;\n");
    v.push_str("            shadow_line_q  <= 8'h00;\n");
    v.push_str("            stall_load_q   <= 1'b0;\n");
    v.push_str("        end else begin\n");
    v.push_str("            l1_fill_we_q  <= l1_we_w;\n");
    v.push_str("            l1_fill_idx_q <= l1_idx_w;\n");
    v.push_str("            stall_load_q  <= stall_w;\n");
    v.push_str("            if (rob_squash || rob_commit) begin\n");
    v.push_str("                shadow_valid_q <= 1'b0;\n");
    v.push_str("                shadow_line_q  <= 8'h00;\n");
    v.push_str("            end else if (sh_we_w) begin\n");
    v.push_str("                shadow_valid_q <= 1'b1;\n");
    v.push_str("                shadow_line_q  <= load_line_idx;\n");
    v.push_str("            end\n");
    v.push_str("        end\n");
    v.push_str("    end\n");
    v.push_str("endmodule\n");
    v
}

/// Emit 11th exhaustive Yosys SAT miter (`miter_speculative_noninterference`) proving
/// secret-independent L1 tags under both LFENCE and InvisiSpec across ALL 2^18 inputs!
pub fn emit_spec_barrier_sat_miter() -> String {
    let mut v = String::with_capacity(2800);
    v.push_str(
        "// 11th Exhaustive Yosys SAT Formal Proof: Speculative Non-Interference Miter (v1.1.0)\n",
    );
    v.push_str("// Proves across ALL 2^18 (load_req, rob_squash, secret_line_a, secret_line_b):\n");
    v.push_str(
        "//   1. LFENCE blocks ALL speculative L1 fills (zero secret-dependent L1 output)\n",
    );
    v.push_str(
        "//   2. InvisiSpec blocks ALL speculative L1 fills while capturing into shadow buffer\n",
    );
    v.push_str(
        "//   3. Non-speculative loads retain 100% liveness in both LFENCE and InvisiSpec modes\n",
    );
    v.push_str("`timescale 1ns/1ps\n\n");

    v.push_str("module miter_speculative_noninterference (\n");
    v.push_str("    input  wire       load_req,\n");
    v.push_str("    input  wire       rob_squash,\n");
    v.push_str("    input  wire [7:0] secret_line_a,\n");
    v.push_str("    input  wire [7:0] secret_line_b,\n");
    v.push_str("    output wire       inv_lfence_noninterference,\n");
    v.push_str("    output wire       inv_invisispec_noninterference,\n");
    v.push_str("    output wire       inv_invisispec_shadow_active,\n");
    v.push_str("    output wire       inv_nonspec_liveness,\n");
    v.push_str("    output wire       all_invariants_hold\n");
    v.push_str(");\n");
    v.push_str(
        "    // Two LFENCE instances fed arbitrary distinct secrets while is_speculative = 1\n",
    );
    v.push_str("    wire lf_we_a, lf_we_b, lf_sh_a, lf_sh_b, lf_st_a, lf_st_b;\n");
    v.push_str("    wire [7:0] lf_idx_a, lf_idx_b;\n");
    v.push_str("    spec_barrier_guard_comb u_lf_a (\n");
    v.push_str("        .defense_mode(2'd1), .load_req(load_req), .is_speculative(1'b1),\n");
    v.push_str(
        "        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_a),\n",
    );
    v.push_str("        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),\n");
    v.push_str("        .l1_fill_we(lf_we_a), .l1_fill_idx(lf_idx_a), .shadow_fill_we(lf_sh_a), .stall_load(lf_st_a)\n");
    v.push_str("    );\n");
    v.push_str("    spec_barrier_guard_comb u_lf_b (\n");
    v.push_str("        .defense_mode(2'd1), .load_req(load_req), .is_speculative(1'b1),\n");
    v.push_str(
        "        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_b),\n",
    );
    v.push_str("        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),\n");
    v.push_str("        .l1_fill_we(lf_we_b), .l1_fill_idx(lf_idx_b), .shadow_fill_we(lf_sh_b), .stall_load(lf_st_b)\n");
    v.push_str("    );\n\n");

    v.push_str(
        "    // Two InvisiSpec instances fed arbitrary distinct secrets while is_speculative = 1\n",
    );
    v.push_str("    wire inv_we_a, inv_we_b, inv_sh_a, inv_sh_b, inv_st_a, inv_st_b;\n");
    v.push_str("    wire [7:0] inv_idx_a, inv_idx_b;\n");
    v.push_str("    spec_barrier_guard_comb u_inv_a (\n");
    v.push_str("        .defense_mode(2'd2), .load_req(load_req), .is_speculative(1'b1),\n");
    v.push_str(
        "        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_a),\n",
    );
    v.push_str("        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),\n");
    v.push_str("        .l1_fill_we(inv_we_a), .l1_fill_idx(inv_idx_a), .shadow_fill_we(inv_sh_a), .stall_load(inv_st_a)\n");
    v.push_str("    );\n");
    v.push_str("    spec_barrier_guard_comb u_inv_b (\n");
    v.push_str("        .defense_mode(2'd2), .load_req(load_req), .is_speculative(1'b1),\n");
    v.push_str(
        "        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_b),\n",
    );
    v.push_str("        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),\n");
    v.push_str("        .l1_fill_we(inv_we_b), .l1_fill_idx(inv_idx_b), .shadow_fill_we(inv_sh_b), .stall_load(inv_st_b)\n");
    v.push_str("    );\n\n");

    v.push_str("    // Non-speculative liveness checks (`is_speculative = 0, rob_squash = 0`)\n");
    v.push_str("    wire live_lf_we, live_inv_we, u1, u2, u3, u4;\n");
    v.push_str("    wire [7:0] live_lf_idx, live_inv_idx;\n");
    v.push_str("    spec_barrier_guard_comb u_live_lf (\n");
    v.push_str("        .defense_mode(2'd1), .load_req(load_req), .is_speculative(1'b0),\n");
    v.push_str("        .rob_squash(1'b0), .rob_commit(1'b0), .load_line_idx(secret_line_a),\n");
    v.push_str("        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),\n");
    v.push_str("        .l1_fill_we(live_lf_we), .l1_fill_idx(live_lf_idx), .shadow_fill_we(u1), .stall_load(u2)\n");
    v.push_str("    );\n");
    v.push_str("    spec_barrier_guard_comb u_live_inv (\n");
    v.push_str("        .defense_mode(2'd2), .load_req(load_req), .is_speculative(1'b0),\n");
    v.push_str("        .rob_squash(1'b0), .rob_commit(1'b0), .load_line_idx(secret_line_a),\n");
    v.push_str("        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),\n");
    v.push_str("        .l1_fill_we(live_inv_we), .l1_fill_idx(live_inv_idx), .shadow_fill_we(u3), .stall_load(u4)\n");
    v.push_str("    );\n\n");

    v.push_str("    wire unused_ok = &{1'b0, lf_sh_a, lf_sh_b, lf_st_a, lf_st_b, inv_st_a, inv_st_b, u1, u2, u3, u4};\n");
    v.push_str("    assign inv_lfence_noninterference =\n");
    v.push_str("        (!lf_we_a) && (!lf_we_b) && (lf_idx_a == lf_idx_b);\n");
    v.push_str("    assign inv_invisispec_noninterference =\n");
    v.push_str("        (!inv_we_a) && (!inv_we_b) && (inv_idx_a == inv_idx_b);\n");
    v.push_str("    assign inv_invisispec_shadow_active =\n");
    v.push_str("        (!(load_req && !rob_squash)) || (inv_sh_a && inv_sh_b);\n");
    v.push_str("    assign inv_nonspec_liveness =\n");
    v.push_str("        (!load_req) || (live_lf_we && live_inv_we && (live_lf_idx == secret_line_a) && (live_inv_idx == secret_line_a));\n");
    v.push_str("    assign all_invariants_hold =\n");
    v.push_str("        inv_lfence_noninterference && inv_invisispec_noninterference &&\n");
    v.push_str(
        "        inv_invisispec_shadow_active && inv_nonspec_liveness && (~unused_ok | 1'b1);\n",
    );
    v.push_str("endmodule\n");
    v
}

/// Emit self-checking IEEE 1364-2001 testbench sweeping all 256 secret byte lines across 3 modes.
pub fn emit_spec_barrier_guard_tb() -> String {
    let mut v = String::with_capacity(2800);
    v.push_str(
        "// Self-Checking Testbench for Speculative Execution Barrier Guard (768 vectors)\n",
    );
    v.push_str("`timescale 1ns/1ps\n\n");
    v.push_str("module spec_barrier_guard_tb;\n");
    v.push_str("    reg        clk;\n");
    v.push_str("    reg        rst_n;\n");
    v.push_str("    reg  [1:0] defense_mode;\n");
    v.push_str("    reg        load_req;\n");
    v.push_str("    reg        is_speculative;\n");
    v.push_str("    reg        rob_squash;\n");
    v.push_str("    reg        rob_commit;\n");
    v.push_str("    reg  [7:0] load_line_idx;\n");
    v.push_str("    wire       l1_fill_we_q;\n");
    v.push_str("    wire [7:0] l1_fill_idx_q;\n");
    v.push_str("    wire       shadow_valid_q;\n");
    v.push_str("    wire [7:0] shadow_line_q;\n");
    v.push_str("    wire       stall_load_q;\n\n");
    v.push_str("    spec_barrier_guard dut (\n");
    v.push_str("        .clk(clk), .rst_n(rst_n), .defense_mode(defense_mode),\n");
    v.push_str("        .load_req(load_req), .is_speculative(is_speculative),\n");
    v.push_str("        .rob_squash(rob_squash), .rob_commit(rob_commit),\n");
    v.push_str("        .load_line_idx(load_line_idx),\n");
    v.push_str("        .l1_fill_we_q(l1_fill_we_q), .l1_fill_idx_q(l1_fill_idx_q),\n");
    v.push_str("        .shadow_valid_q(shadow_valid_q), .shadow_line_q(shadow_line_q),\n");
    v.push_str("        .stall_load_q(stall_load_q)\n");
    v.push_str("    );\n\n");
    v.push_str("    integer i;\n");
    v.push_str("    integer failures;\n");
    v.push_str("    always #5 clk = ~clk;\n\n");
    v.push_str("    initial begin\n");
    v.push_str("        clk = 1'b0; rst_n = 1'b0; defense_mode = 2'd0;\n");
    v.push_str(
        "        load_req = 1'b0; is_speculative = 1'b0; rob_squash = 1'b0; rob_commit = 1'b0;\n",
    );
    v.push_str("        load_line_idx = 8'h00; failures = 0;\n");
    v.push_str("        #12; rst_n = 1'b1;\n\n");
    v.push_str("        for (i = 0; i < 256; i = i + 1) begin\n");
    v.push_str("            // 1. Unprotected OoO: speculative load pollutes L1\n");
    v.push_str("            defense_mode = 2'd0; load_req = 1'b1; is_speculative = 1'b1; rob_squash = 1'b0; rob_commit = 1'b0;\n");
    v.push_str("            load_line_idx = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (l1_fill_we_q !== 1'b1 || l1_fill_idx_q !== i[7:0]) begin\n");
    v.push_str("                $display(\"SPEC_GUARD_COSIM_FAIL: unprotected i=%0d\", i); failures = failures + 1;\n");
    v.push_str("            end\n\n");
    v.push_str("            // 2. LFENCE Barrier: speculative load stalled, L1 untouched\n");
    v.push_str("            defense_mode = 2'd1; load_req = 1'b1; is_speculative = 1'b1; rob_squash = 1'b0; rob_commit = 1'b0;\n");
    v.push_str("            load_line_idx = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (l1_fill_we_q !== 1'b0 || stall_load_q !== 1'b1) begin\n");
    v.push_str("                $display(\"SPEC_GUARD_COSIM_FAIL: lfence i=%0d\", i); failures = failures + 1;\n");
    v.push_str("            end\n\n");
    v.push_str("            // 3. InvisiSpec Shadow Buffer: captures into shadow, then squashes cleanly without L1 fill\n");
    v.push_str("            defense_mode = 2'd2; load_req = 1'b1; is_speculative = 1'b1; rob_squash = 1'b0; rob_commit = 1'b0;\n");
    v.push_str("            load_line_idx = i[7:0];\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (l1_fill_we_q !== 1'b0 || shadow_valid_q !== 1'b1 || shadow_line_q !== i[7:0]) begin\n");
    v.push_str("                $display(\"SPEC_GUARD_COSIM_FAIL: invisispec capture i=%0d\", i); failures = failures + 1;\n");
    v.push_str("            end\n");
    v.push_str("            load_req = 1'b0; rob_squash = 1'b1;\n");
    v.push_str("            @(posedge clk); #1;\n");
    v.push_str("            if (l1_fill_we_q !== 1'b0 || shadow_valid_q !== 1'b0) begin\n");
    v.push_str("                $display(\"SPEC_GUARD_COSIM_FAIL: invisispec squash i=%0d\", i); failures = failures + 1;\n");
    v.push_str("            end\n");
    v.push_str("        end\n\n");
    v.push_str("        if (failures == 0) begin\n");
    v.push_str("            $display(\"SPEC_GUARD_COSIM_PASS: 768 speculative barrier vectors verified\");\n");
    v.push_str("        end else begin\n");
    v.push_str("            $display(\"SPEC_GUARD_COSIM_FAIL: %0d failures\", failures);\n");
    v.push_str("            $finish_and_return(1);\n");
    v.push_str("        end\n");
    v.push_str("        $finish;\n");
    v.push_str("    end\n");
    v.push_str("endmodule\n");
    v
}

/// Export `spec_barrier_guard.v`, `tb/spec_barrier_guard_tb.v`, and `sat/thermo_spec_barrier_sat.v`.
pub fn export_spec_barrier_artifacts(foundry_dir: &Path) -> std::io::Result<()> {
    let tb_dir = foundry_dir.join("tb");
    let sat_dir = foundry_dir.join("sat");
    std::fs::create_dir_all(&tb_dir)?;
    std::fs::create_dir_all(&sat_dir)?;
    std::fs::write(
        foundry_dir.join("spec_barrier_guard.v"),
        emit_spec_barrier_guard_verilog(),
    )?;
    std::fs::write(
        tb_dir.join("spec_barrier_guard_tb.v"),
        emit_spec_barrier_guard_tb(),
    )?;
    std::fs::write(
        sat_dir.join("thermo_spec_barrier_sat.v"),
        emit_spec_barrier_sat_miter(),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emit_spec_barrier_guard_and_sat_miter_clean() {
        let rtl = emit_spec_barrier_guard_verilog();
        assert!(rtl.contains("module spec_barrier_guard_comb"));
        assert!(rtl.contains("module spec_barrier_guard"));
        assert!(rtl.contains("MODE_LFENCE"));
        assert!(rtl.contains("MODE_INVISISPEC"));

        let sat = emit_spec_barrier_sat_miter();
        assert!(sat.contains("module miter_speculative_noninterference"));
        assert!(sat.contains("inv_lfence_noninterference"));
        assert!(sat.contains("inv_invisispec_noninterference"));

        let tb = emit_spec_barrier_guard_tb();
        assert!(tb.contains("SPEC_GUARD_COSIM_PASS"));

        let tmp = std::env::temp_dir().join("thermo_sim_spec_barrier_rtl_test");
        let _ = std::fs::remove_dir_all(&tmp);
        export_spec_barrier_artifacts(&tmp).unwrap();
        assert!(tmp.join("spec_barrier_guard.v").exists());
        assert!(tmp.join("tb/spec_barrier_guard_tb.v").exists());
        assert!(tmp.join("sat/thermo_spec_barrier_sat.v").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
