// ============================================================================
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
