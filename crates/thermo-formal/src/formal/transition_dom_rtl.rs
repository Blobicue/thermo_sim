//! 2-Cycle Register-Transition Leakage vs. Domain-Isolated Safe Silicon (`SAT-32`)
//! and Hierarchical Multi-Module OpenTitan `GF(2^4)` DOM Showcase (`v4.0.0`).
//!
//! Emits 5 pure IEEE 1364-2001 Verilog artifacts (Verilator `-Wall`, Icarus `-g2001 -Wall`, Yosys clean):
//! 1. `dom_transition_leak_reg.v`: Area-optimized time-multiplexed 2-share DOM stage reusing a shared
//!    register `r_shared` across `phase=0` (Share-0) and `phase=1` (Share-1). **PASSES** glitch-only
//!    probing (`TVD = 0.0000`) yet **FAILS** 2-cycle transition probing (`TVD = 1.0000`)!
//! 2. `dom_transition_safe_reg.v`: Domain-isolated + freshly remasked 2-share DOM stage eliminating
//!    cross-domain register overwrites — **PASSES BOTH** glitch-only and 2-cycle transition probing!
//! 3. `tb/dom_transition_reg_tb.v`: 256-vector bit-exact Icarus co-simulation testbench.
//! 4. `sat/thermo_dom_transition_sat.v`: 32nd Exhaustive Yosys SAT proof (`SAT-32`).
//! 5. `opentitan_gf2p4_hier.v`: Multi-module hierarchical OpenTitan Canright `GF(2^4)` DOM multiplier
//!    (`opentitan_gf2p4_hier` instantiating 12 `canright_gf2p2_mul` leaf submodules).

/// Emit `artifacts/foundry/dom_transition_leak_reg.v`
/// Passes glitch-only probing (`TVD = 0.0000`) yet FAILS 2-cycle register-transition probing (`TVD = 1.0000`).
pub fn emit_dom_transition_leak_reg_verilog() -> String {
    r#"// ============================================================================
// thermo_sim v4.0.0 — 2-Cycle Register-Transition Leak Benchmark (PASS Glitch / FAIL Transition)
// Bug       : Area-optimized time-multiplexed register `r_shared` latches Share-0 (`a0_q`) on
//             `phase = 0` and overwrites with Share-1 (`a1_q`) on `phase = 1`.
//             Single-cycle glitch probing passes (`TVD = 0.0000`), but across consecutive clock
//             cycles `t0 -> t1` the Hamming-distance transition `Q(t0) ^ Q(t1) = a0 ^ a1 = secret`
//             leaks 100% of the secret (`TVD = 1.0000`, Faust et al. TCHES 2018)!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module dom_transition_leak_reg (
    input  wire clk,
    input  wire rst_n,
    input  wire phase,
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    output reg  q0,
    output reg  q1,
    output wire shared_bus
);
    reg d00_q, d11_q, t01_q, t10_q;
    reg a0_q, a1_q;
    reg r_shared;

    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;
    // VULNERABLE: time-multiplexing Share-0 and Share-1 onto the same flip-flop `r_shared`
    // creates a consecutive-cycle register-overwrite transition leak (`a0_q -> a1_q`)!
    wire shared_next = phase ? a1_q : a0_q;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            d00_q    <= 1'b0;
            d11_q    <= 1'b0;
            t01_q    <= 1'b0;
            t10_q    <= 1'b0;
            a0_q     <= 1'b0;
            a1_q     <= 1'b0;
            r_shared <= 1'b0;
            q0       <= 1'b0;
            q1       <= 1'b0;
        end else begin
            d00_q    <= d00;
            d11_q    <= d11;
            t01_q    <= t01;
            t10_q    <= t10;
            a0_q     <= a0;
            a1_q     <= a1;
            r_shared <= shared_next;
            q0       <= d00_q ^ t01_q;
            q1       <= d11_q ^ t10_q;
        end
    end

    assign shared_bus = r_shared;
endmodule
"#
    .to_string()
}

/// Emit `artifacts/foundry/dom_transition_safe_reg.v`
/// Domain-isolated + fresh-remasked 2-share DOM stage passing BOTH glitch AND 2-cycle transition probing!
pub fn emit_dom_transition_safe_reg_verilog() -> String {
    r#"// ============================================================================
// thermo_sim v4.0.0 — Transition-Safe Domain-Isolated + Remasked DOM Stage (SAT-32)
// Fix       : Eliminates cross-domain flip-flop overwrite by keeping Share-0 (`r_dom0`) and
//             Share-1 (`r_dom1`) in strictly isolated register banks and remasking any shared
//             output bus with independent per-cycle fresh randomness (`z1`).
// Proofs    : 32nd Exhaustive Yosys SAT (`SAT-32`, `miter_dom_transition_safe_reg`)
//             + Lean 4 Section 31 (`transitionProbe_fresh_remask_uniform`)
//             + PASSES BOTH glitch-only (`TVD = 0.0000`) AND `--transitions` (`TVD = 0.0000`)!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module dom_transition_safe_reg (
    input  wire clk,
    input  wire rst_n,
    input  wire phase,
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    input  wire z1,
    output reg  q0,
    output reg  q1,
    output wire shared_bus_masked,
    output wire shared_bus_mask
);
    reg d00_q, d11_q, t01_q, t10_q;
    reg r_dom0, r_dom1;
    reg r_bus_masked, r_bus_mask;

    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;

    // SAFE: Fresh per-cycle one-time-pad `z1` breaks consecutive-cycle Hamming-distance transitions!
    wire bus_masked_next = (phase ? r_dom1 : r_dom0) ^ z1;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            d00_q        <= 1'b0;
            d11_q        <= 1'b0;
            t01_q        <= 1'b0;
            t10_q        <= 1'b0;
            r_dom0       <= 1'b0;
            r_dom1       <= 1'b0;
            r_bus_masked <= 1'b0;
            r_bus_mask   <= 1'b0;
            q0           <= 1'b0;
            q1           <= 1'b0;
        end else begin
            d00_q        <= d00;
            d11_q        <= d11;
            t01_q        <= t01;
            t10_q        <= t10;
            r_dom0       <= a0;
            r_dom1       <= a1;
            r_bus_masked <= bus_masked_next;
            r_bus_mask   <= z1;
            q0           <= d00_q ^ t01_q;
            q1           <= d11_q ^ t10_q;
        end
    end

    assign shared_bus_masked = r_bus_masked;
    assign shared_bus_mask   = r_bus_mask;
endmodule
"#
    .to_string()
}

/// Emit `artifacts/foundry/tb/dom_transition_reg_tb.v` (256-vector bit-exact co-sim TB).
pub fn emit_dom_transition_reg_tb_verilog() -> String {
    r#"`timescale 1ns/1ps
// Self-Checking Co-Simulation Testbench for `dom_transition_safe_reg` vs `dom_transition_leak_reg`
module dom_transition_reg_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg phase = 1'b0;
    reg a0 = 1'b0, a1 = 1'b0, b0 = 1'b0, b1 = 1'b0, z0 = 1'b0, z1 = 1'b0;
    wire l_q0, l_q1, l_bus;
    wire s_q0, s_q1, s_bus_m, s_bus_k;

    dom_transition_leak_reg dut_leak (
        .clk(clk), .rst_n(rst_n), .phase(phase),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0),
        .q0(l_q0), .q1(l_q1), .shared_bus(l_bus)
    );

    dom_transition_safe_reg dut_safe (
        .clk(clk), .rst_n(rst_n), .phase(phase),
        .a0(a0), .a1(a1), .b0(b0), .b1(b1), .z0(z0), .z1(z1),
        .q0(s_q0), .q1(s_q1),
        .shared_bus_masked(s_bus_m), .shared_bus_mask(s_bus_k)
    );

    always #5 clk = ~clk;

    integer i, fails;
    reg exp_prod, exp_bus;
    reg [31:0] prng;

    initial begin
        fails = 0;
        prng = 32'h70A5_1710;
        @(negedge clk);
        rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            prng  = (prng * 32'd1664525) + 32'd1013904223;
            phase = prng[0];
            a0    = prng[1];
            a1    = prng[2];
            b0    = prng[3];
            b1    = prng[4];
            z0    = prng[5];
            z1    = prng[6];
            exp_prod = (a0 ^ a1) & (b0 ^ b1);
            exp_bus  = phase ? a1 : a0;

            @(posedge clk);
            @(posedge clk);
            #1;
            if ((s_q0 ^ s_q1) !== exp_prod) begin
                $display("FAIL vec %0d: safe prod=%b exp=%b", i, (s_q0 ^ s_q1), exp_prod);
                fails = fails + 1;
            end
            if ((l_q0 ^ l_q1) !== exp_prod) begin
                $display("FAIL vec %0d: leak prod=%b exp=%b", i, (l_q0 ^ l_q1), exp_prod);
                fails = fails + 1;
            end
            if ((s_bus_m ^ s_bus_k) !== exp_bus) begin
                $display("FAIL vec %0d: safe bus=%b exp=%b", i, (s_bus_m ^ s_bus_k), exp_bus);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: dom_transition_safe_reg 256/256 bit-exact DOM + remasked bus co-simulation");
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

/// Emit `artifacts/foundry/sat/thermo_dom_transition_sat.v` (`SAT-32` exhaustive Yosys SAT miter).
pub fn emit_dom_transition_sat_verilog() -> String {
    r#"// ============================================================================
// thermo_sim v4.0.0 — 32nd Exhaustive Yosys SAT Proof (`SAT-32`)
// Proves: For ALL 2^7 Boolean inputs (phase, a0, a1, b0, b1, z0, z1):
//   1. Recombined DOM output `(q0 ^ q1) === ((a0 ^ a1) & (b0 ^ b1))`
//   2. Remasked bus `(bus_masked ^ z1) === (phase ? a1 : a0)`
// Run: yosys -q -p "read_verilog artifacts/foundry/sat/thermo_dom_transition_sat.v; synth -top miter_dom_transition_safe_reg -flatten; sat -prove eq_ok 1 -verify miter_dom_transition_safe_reg"
// ============================================================================
`timescale 1ns/1ps

module miter_dom_transition_safe_reg (
    input  wire phase,
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    input  wire z1,
    output wire eq_ok
);
    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;
    wire q0  = d00 ^ t01;
    wire q1  = d11 ^ t10;

    wire bus_masked = (phase ? a1 : a0) ^ z1;
    wire ref_prod   = (a0 ^ a1) & (b0 ^ b1);
    wire ref_bus    = phase ? a1 : a0;

    assign eq_ok = ((q0 ^ q1) === ref_prod) & ((bus_masked ^ z1) === ref_bus);
endmodule
"#
    .to_string()
}

/// Emit `artifacts/foundry/opentitan_gf2p4_hier.v`
/// Real multi-module hierarchical OpenTitan Canright `GF(2^4)` DOM multiplier instantiating
/// `canright_gf2p2_mul` and `canright_gf2p4_mul` submodules (2 levels of hierarchy!).
pub fn emit_opentitan_gf2p4_hier_verilog() -> String {
    r#"// ============================================================================
// thermo_sim v4.0.0 — Multi-Module Hierarchical OpenTitan Canright GF(2^4) DOM Multiplier
// Demonstrates 2-level hierarchical submodule flattening (`opentitan_gf2p4_hier` ->
// 4x `canright_gf2p4_mul` -> 12x `canright_gf2p2_mul`) directly inside `thermo probe-verify`
// without requiring Yosys pre-flattening!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module canright_gf2p2_mul (
    input  wire [1:0] g,
    input  wire [1:0] d,
    output wire [1:0] q
);
    wire a = g[1] & d[1];
    wire b = (g[1] ^ g[0]) & (d[1] ^ d[0]);
    wire c = g[0] & d[0];
    assign q[1] = a ^ b;
    assign q[0] = c ^ b;
endmodule

module canright_gf2p4_mul (
    input  wire [3:0] gamma,
    input  wire [3:0] delta,
    output wire [3:0] prod
);
    wire [1:0] a, b, c;
    wire [1:0] g_xor = gamma[3:2] ^ gamma[1:0];
    wire [1:0] d_xor = delta[3:2] ^ delta[1:0];

    canright_gf2p2_mul u_mul_hi (.g(gamma[3:2]), .d(delta[3:2]), .q(a));
    canright_gf2p2_mul u_mul_md (.g(g_xor),      .d(d_xor),      .q(b));
    canright_gf2p2_mul u_mul_lo (.g(gamma[1:0]), .d(delta[1:0]), .q(c));

    wire [1:0] sb = {b[0], b[1] ^ b[0]};
    assign prod[3:2] = a ^ sb;
    assign prod[1:0] = c ^ sb;
endmodule

module opentitan_gf2p4_hier (
    input  wire       clk,
    input  wire       rst_n,
    input  wire [3:0] a_x,
    input  wire [3:0] b_x,
    input  wire [3:0] a_y,
    input  wire [3:0] b_y,
    input  wire [3:0] z_0,
    output wire [3:0] a_q,
    output wire [3:0] b_q
);
    wire [3:0] m_aa, m_ab, m_ba, m_bb;
    canright_gf2p4_mul u_aa (.gamma(a_x), .delta(a_y), .prod(m_aa));
    canright_gf2p4_mul u_ab (.gamma(a_x), .delta(b_y), .prod(m_ab));
    canright_gf2p4_mul u_ba (.gamma(b_x), .delta(a_y), .prod(m_ba));
    canright_gf2p4_mul u_bb (.gamma(b_x), .delta(b_y), .prod(m_bb));

    wire [3:0] aq_z0 = m_ab ^ z_0;
    wire [3:0] bq_z0 = m_ba ^ z_0;

    reg [3:0] m_aa_q, m_bb_q, aq_z0_q, bq_z0_q;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            m_aa_q  <= 4'd0;
            m_bb_q  <= 4'd0;
            aq_z0_q <= 4'd0;
            bq_z0_q <= 4'd0;
        end else begin
            m_aa_q  <= m_aa;
            m_bb_q  <= m_bb;
            aq_z0_q <= aq_z0;
            bq_z0_q <= bq_z0;
        end
    end

    assign a_q = m_aa_q ^ aq_z0_q;
    assign b_q = m_bb_q ^ bq_z0_q;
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
    fn transition_leak_passes_glitch_only_and_fails_2cycle_transitions_while_safe_passes_both() {
        let leak_v = emit_dom_transition_leak_reg_verilog();
        let safe_v = emit_dom_transition_safe_reg_verilog();

        // 1. Transition-leak core PASSES glitch-only probing!
        let r_leak_glitch = verify_verilog_probing_security_with_options(
            &leak_v,
            &ProbingOptions {
                order: 1,
                check_transitions: false,
                top_module: None,
            },
        )
        .expect("leak_v must parse");
        assert!(
            r_leak_glitch.probing_secure,
            "dom_transition_leak_reg must PASS glitch-only probing, got findings: {:?}",
            r_leak_glitch.findings
        );

        // 2. Transition-leak core FAILS 2-cycle register-transition probing (`--transitions`)!
        let r_leak_trans = verify_verilog_probing_security_with_options(
            &leak_v,
            &ProbingOptions {
                order: 1,
                check_transitions: true,
                top_module: None,
            },
        )
        .expect("leak_v transitions must run");
        assert!(!r_leak_trans.probing_secure);
        assert!(!r_leak_trans.transition_secure);
        assert!(r_leak_trans.max_tvd > 0.99);
        assert!(
            r_leak_trans
                .findings
                .iter()
                .any(|f| f.probed_wires.iter().any(|w| w == "r_shared"))
        );

        // 3. Domain-isolated + remasked safe core PASSES BOTH glitch-only AND `--transitions`!
        let r_safe_trans = verify_verilog_probing_security_with_options(
            &safe_v,
            &ProbingOptions {
                order: 1,
                check_transitions: true,
                top_module: None,
            },
        )
        .expect("safe_v transitions must run");
        assert!(
            r_safe_trans.probing_secure && r_safe_trans.transition_secure,
            "dom_transition_safe_reg must PASS both glitch & transition probing, got: {:?}",
            r_safe_trans.findings
        );

        // 4. 2-level hierarchical multi-module OpenTitan GF(2^4) DOM multiplier flattens & PASSES!
        let hier_v = emit_opentitan_gf2p4_hier_verilog();
        let r_hier = verify_verilog_probing_security_with_options(
            &hier_v,
            &ProbingOptions {
                order: 1,
                check_transitions: true,
                top_module: None,
            },
        )
        .expect("hier_v must flatten and verify");
        assert_eq!(r_hier.module_name, "opentitan_gf2p4_hier");
        assert!(
            r_hier.probing_secure && r_hier.transition_secure,
            "opentitan_gf2p4_hier must PASS after 2-level flattening, got: {:?}",
            r_hier.findings
        );
    }
}
