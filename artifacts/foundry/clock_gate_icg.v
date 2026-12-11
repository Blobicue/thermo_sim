// Synthesizable 5nm Glitch-Free Integrated Clock-Gate (ICG) Controller (v1.4.0)
// Formal Proof: formal_lean/FormalLean.lean (icg_no_glitch_when_clk_high, icg_gated_off_when_disabled)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module clock_gate_icg_comb (
    input  wire clk_level,
    input  wire en,
    input  wire test_en,
    input  wire en_latched_prev,
    output wire en_latched_next,
    output wire gclk
);
    wire eff_en = en | test_en;
    // Negative-phase-transparent capture: holds en_latched_prev while clk_level == 1
    assign en_latched_next = (~clk_level) ? eff_en : en_latched_prev;
    assign gclk = clk_level & en_latched_next;
endmodule

module clock_gate_icg (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       clk_phase_high,
    input  wire       en,
    input  wire       test_en,
    output reg        en_latched_q,
    output reg        gclk_out_q,
    output reg  [7:0] gated_cycles_q
);
    wire en_latched_w;
    wire gclk_w;

    clock_gate_icg_comb u_icg (
        .clk_level(clk_phase_high),
        .en(en),
        .test_en(test_en),
        .en_latched_prev(en_latched_q),
        .en_latched_next(en_latched_w),
        .gclk(gclk_w)
    );

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            en_latched_q   <= 1'b0;
            gclk_out_q     <= 1'b0;
            gated_cycles_q <= 8'h00;
        end else begin
            en_latched_q   <= en_latched_w;
            gclk_out_q     <= gclk_w;
            if (clk_phase_high && !gclk_w) begin
                gated_cycles_q <= gated_cycles_q + 8'h01;
            end
        end
    end
endmodule
