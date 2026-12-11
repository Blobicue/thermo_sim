// 13th Exhaustive Yosys SAT Formal Proof: Glitch-Free Integrated Clock-Gate (v1.4.0)
// Exhaustively proves across ALL combinations of (clk_level, en_a, en_b, test_en_a, test_en_b, en_latched_prev):
//   1. Toggling en/test_en arbitrarily while clk_level == 1 NEVER changes gclk (zero clock glitches)
//   2. When en_latched_prev == 0 and clk_level == 1, gclk is strictly 0 (gated-off safety)
//   3. Whenever clk_level == 0, gclk is strictly 0 regardless of en/test_en
//   4. When clk_level == 0 and (en | test_en) == 1, en_latched_next == 1 (capture liveness)
`timescale 1ns/1ps

module miter_icg_glitch_free (
    input  wire clk_level,
    input  wire en_a,
    input  wire en_b,
    input  wire test_en_a,
    input  wire test_en_b,
    input  wire en_latched_prev,
    output wire inv_no_glitch_clk_high,
    output wire inv_gated_off_when_disabled,
    output wire inv_gclk_low_when_clk_low,
    output wire inv_capture_liveness,
    output wire all_invariants_hold
);
    wire lat_a, gclk_a;
    wire lat_b, gclk_b;

    clock_gate_icg_comb u_a (
        .clk_level(clk_level), .en(en_a), .test_en(test_en_a),
        .en_latched_prev(en_latched_prev),
        .en_latched_next(lat_a), .gclk(gclk_a)
    );

    clock_gate_icg_comb u_b (
        .clk_level(clk_level), .en(en_b), .test_en(test_en_b),
        .en_latched_prev(en_latched_prev),
        .en_latched_next(lat_b), .gclk(gclk_b)
    );

    assign inv_no_glitch_clk_high = (!clk_level) || ((gclk_a == gclk_b) && (lat_a == lat_b));
    assign inv_gated_off_when_disabled = (!clk_level) || en_latched_prev || (!gclk_a);
    assign inv_gclk_low_when_clk_low = clk_level || (!gclk_a && !gclk_b);
    assign inv_capture_liveness = clk_level || (!(en_a || test_en_a)) || lat_a;
    assign all_invariants_hold =
        inv_no_glitch_clk_high && inv_gated_off_when_disabled &&
        inv_gclk_low_when_clk_low && inv_capture_liveness;
endmodule
