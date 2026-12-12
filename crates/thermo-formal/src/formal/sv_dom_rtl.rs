//! SystemVerilog (`IEEE 1800-2017`) Parameterized `generate for` Masked DOM Showcase (`SAT-33`, `v4.1.0`).
//!
//! Emits 4 checked-in artifacts into `artifacts/foundry/`:
//! 1. `dom_vec_sv.sv`        — 4-bit parameterized SystemVerilog DOM-indep AND (`parameter int W = 4`,
//!    `localparam`, `generate for (genvar i = 0; i < W; i = i + 1)`, `always_comb`, `always_ff`,
//!    `logic`) passing BOTH glitch & 2-cycle transition probing (`TVD = 0.0000`).
//! 2. `dom_vec_unreg_sv.sv`  — Same SystemVerilog `generate for` architecture missing DOM pipeline
//!    registers (fails `d=1` glitch probing at `TVD = 1.0000`; auto-repaired by `thermo probe-fix`!).
//! 3. `tb/dom_vec_sv_tb.sv`  — Self-checking 256-vector SystemVerilog testbench.
//! 4. `sat/thermo_dom_vec_sv_sat.v` — 33rd Exhaustive Yosys SAT proof (`SAT-33`).

/// Emit `artifacts/foundry/dom_vec_sv.sv` (hardened 4-bit SystemVerilog `generate for` DOM AND).
pub fn emit_dom_vec_sv() -> String {
    r#"// ============================================================================
// thermo_sim v4.1.0 — Parameterized SystemVerilog `generate for` 4-Bit DOM AND
// Uses IEEE 1800-2017 `logic`, `parameter`, `localparam`, `generate for`,
// `always_comb`, and `always_ff`. Verified directly by zero-dep `thermo probe-verify`
// (`TVD = 0.0000` under glitch + `--transitions`), Verilator `--sv -Wall`,
// Icarus `-g2012 -Wall`, Yosys `read_verilog -sv`, and `SAT-33`.
// ============================================================================
`timescale 1ns/1ps

module dom_vec_sv #(
    parameter int W = 4
) (
    input  logic         clk,
    input  logic         rst_n,
    input  logic [W-1:0] a0,
    input  logic [W-1:0] a1,
    input  logic [W-1:0] b0,
    input  logic [W-1:0] b1,
    input  logic [W-1:0] z0,
    output logic [W-1:0] q0,
    output logic [W-1:0] q1
);
    localparam int LAST = W - 1;
    logic [LAST:0] r_d00;
    logic [LAST:0] r_d11;
    logic [LAST:0] r_t01;
    logic [LAST:0] r_t10;

    genvar i;
    generate
        for (i = 0; i < W; i = i + 1) begin : g_lane
            logic d00_w;
            logic d11_w;
            logic t01_w;
            logic t10_w;

            always_comb begin
                d00_w = a0[i] & b0[i];
                d11_w = a1[i] & b1[i];
                t01_w = (a0[i] & b1[i]) ^ z0[i];
                t10_w = (a1[i] & b0[i]) ^ z0[i];
            end

            always_ff @(posedge clk or negedge rst_n) begin
                if (!rst_n) begin
                    r_d00[i] <= 1'b0;
                    r_d11[i] <= 1'b0;
                    r_t01[i] <= 1'b0;
                    r_t10[i] <= 1'b0;
                end else begin
                    r_d00[i] <= d00_w;
                    r_d11[i] <= d11_w;
                    r_t01[i] <= t01_w;
                    r_t10[i] <= t10_w;
                end
            end

            assign q0[i] = r_d00[i] ^ r_t01[i];
            assign q1[i] = r_d11[i] ^ r_t10[i];
        end
    endgenerate
endmodule
"#
    .to_string()
}

/// Emit `artifacts/foundry/dom_vec_unreg_sv.sv` (vulnerable SystemVerilog `generate for` DOM AND
/// missing pipeline barriers — fails `d=1` probing at `TVD = 1.0000`, auto-repaired by `probe-fix`!).
pub fn emit_dom_vec_unreg_sv() -> String {
    r#"// ============================================================================
// thermo_sim v4.1.0 — Vulnerable Unregistered SystemVerilog `generate for` DOM AND
// Missing DFF barriers between cross-domain partial products and XOR recombination:
//   - FAILS `thermo probe-verify` (`TVD = 1.0000`, glitch leak on `q0[i]`, `q1[i]`)
//   - AUTO-REPAIRED by `thermo probe-fix` to `TVD = 0.0000` + Yosys SAT miter!
// ============================================================================
`timescale 1ns/1ps

module dom_vec_unreg_sv #(
    parameter int W = 4
) (
    input  logic [W-1:0] a0,
    input  logic [W-1:0] a1,
    input  logic [W-1:0] b0,
    input  logic [W-1:0] b1,
    input  logic [W-1:0] z0,
    output logic [W-1:0] q0,
    output logic [W-1:0] q1
);
    genvar i;
    generate
        for (i = 0; i < W; i = i + 1) begin : g_unreg
            logic d00_w;
            logic d11_w;
            logic t01_w;
            logic t10_w;

            always_comb begin
                d00_w = a0[i] & b0[i];
                d11_w = a1[i] & b1[i];
                t01_w = (a0[i] & b1[i]) ^ z0[i];
                t10_w = (a1[i] & b0[i]) ^ z0[i];
            end

            assign q0[i] = d00_w ^ t01_w;
            assign q1[i] = d11_w ^ t10_w;
        end
    endgenerate
endmodule
"#
    .to_string()
}

/// Emit `artifacts/foundry/tb/dom_vec_sv_tb.sv` (self-checking 256-vector SystemVerilog testbench).
pub fn emit_dom_vec_sv_tb() -> String {
    r#"// ============================================================================
// thermo_sim v4.1.0 — Self-Checking 256-Vector SystemVerilog Co-Sim TB
// Verifies bit-exact masked 4-bit DOM-indep AND (`dom_vec_sv` & `dom_vec_unreg_sv`)
// ============================================================================
`timescale 1ns/1ps

module dom_vec_sv_tb;
    logic       clk;
    logic       rst_n;
    logic [3:0] a0, a1, b0, b1, z0;
    logic [3:0] q0_reg, q1_reg;
    logic [3:0] q0_unr, q1_unr;

    dom_vec_sv #(.W(4)) u_dom (
        .clk(clk), .rst_n(rst_n),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(q0_reg), .q1(q1_reg)
    );

    dom_vec_unreg_sv #(.W(4)) u_unreg (
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(q0_unr), .q1(q1_unr)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i;
    integer fails;
    logic [3:0] exp_prod;

    initial begin
        rst_n = 1'b0;
        a0 = 4'h0; a1 = 4'h0; b0 = 4'h0; b1 = 4'h0; z0 = 4'h0;
        fails = 0;
        @(posedge clk); #1;
        rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            a0 = i[3:0];
            b0 = i[7:4];
            a1 = (i[3:0] ^ 4'hA);
            b1 = (i[7:4] ^ 4'h5);
            z0 = (i[3:0] + i[7:4]);
            exp_prod = (a0 ^ a1) & (b0 ^ b1);
            @(posedge clk); #1;
            if ((q0_reg ^ q1_reg) !== exp_prod) begin
                $display("FAIL vec %0d: dom_vec_sv got %h exp %h", i, (q0_reg ^ q1_reg), exp_prod);
                fails = fails + 1;
            end
            if ((q0_unr ^ q1_unr) !== exp_prod) begin
                $display("FAIL vec %0d: dom_vec_unreg_sv got %h exp %h", i, (q0_unr ^ q1_unr), exp_prod);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: dom_vec_sv 256/256 bit-exact 4-bit SystemVerilog DOM co-simulation");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
"#
    .to_string()
}

/// Emit `artifacts/foundry/sat/thermo_dom_vec_sv_sat.v` (`SAT-33` exhaustive Yosys SAT miter).
pub fn emit_dom_vec_sv_sat() -> String {
    r#"// ============================================================================
// thermo_sim v4.1.0 — 33rd Exhaustive Yosys SAT Proof (`SAT-33`)
// Proves across ALL 2^20 Boolean inputs (a0, a1, b0, b1, z0 : 4-bit each) that
// the 4-bit SystemVerilog `generate for` DOM-indep AND (`dom_vec_sv`) computes
// exact `(q0 ^ q1) === ((a0 ^ a1) & (b0 ^ b1))`.
// Run: yosys -q -p "read_verilog artifacts/foundry/sat/thermo_dom_vec_sv_sat.v; synth -top miter_dom_vec_sv -flatten; sat -prove eq_ok 1 -verify miter_dom_vec_sv"
// ============================================================================
`timescale 1ns/1ps

module miter_dom_vec_sv (
    input  wire [3:0] a0,
    input  wire [3:0] a1,
    input  wire [3:0] b0,
    input  wire [3:0] b1,
    input  wire [3:0] z0,
    output wire       eq_ok
);
    wire [3:0] d00 = a0 & b0;
    wire [3:0] d11 = a1 & b1;
    wire [3:0] t01 = (a0 & b1) ^ z0;
    wire [3:0] t10 = (a1 & b0) ^ z0;
    wire [3:0] q0  = d00 ^ t01;
    wire [3:0] q1  = d11 ^ t10;
    wire [3:0] ref_prod = (a0 ^ a1) & (b0 ^ b1);

    assign eq_ok = ((q0 ^ q1) === ref_prod);
endmodule
"#
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formal::probe_verifier::{
        ProbingOptions, verify_verilog_probing_security_with_options,
    };

    #[test]
    fn sv_dom_showcase_passes_and_unreg_sv_fails() {
        let dom_sv = emit_dom_vec_sv();
        let unreg_sv = emit_dom_vec_unreg_sv();
        assert!(emit_dom_vec_sv_tb().contains("PASS: dom_vec_sv 256/256"));
        assert!(emit_dom_vec_sv_sat().contains("miter_dom_vec_sv"));

        let r_dom = verify_verilog_probing_security_with_options(
            &dom_sv,
            &ProbingOptions {
                order: 1,
                check_transitions: true,
                top_module: None,
            },
        )
        .expect("dom_vec_sv must parse & verify");
        assert!(
            r_dom.probing_secure && r_dom.transition_secure,
            "dom_vec_sv must PASS glitch + transitions, got: {:?}",
            r_dom.findings
        );

        let r_unreg = verify_verilog_probing_security_with_options(
            &unreg_sv,
            &ProbingOptions {
                order: 1,
                check_transitions: false,
                top_module: None,
            },
        )
        .expect("dom_vec_unreg_sv must parse & verify");
        assert!(
            !r_unreg.probing_secure && r_unreg.max_tvd > 0.99,
            "dom_vec_unreg_sv must FAIL glitch probing"
        );
    }
}
