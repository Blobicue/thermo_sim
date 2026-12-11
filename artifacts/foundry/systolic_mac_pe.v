// ============================================================================
// 5nm Weight-Stationary Systolic AI Tensor Core — Saturating MAC PE (v1.6.0)
// 2-Stage Balanced Pipeline (INT8 x INT8 -> Saturating INT32)
// Target: 4.20 GHz (<= 238.1 ps) in 5nm FinFET Liberty (thermo_cmos5.lib)
// Features:
//   - Stationary INT8 weight latch (loaded via `load_w`)
//   - Zero-weight / zero-activation operand gating
//   - Stage 1: Signed 8x8 -> 16 multiplier + wavefront activation alignment
//   - Stage 2: Exact 33-bit signed addition + 2-bit INT32 saturation clamp
//     (zero silent wraparound overflow; matches Lean 4 Section 17 `satInt32`)
// ============================================================================
`timescale 1ns/1ps

module systolic_mac_pe (
    input  wire               clk,
    input  wire               rst_n,
    input  wire               load_w,
    input  wire               valid_in,
    input  wire signed [7:0]  weight_in,
    input  wire signed [7:0]  act_in,
    input  wire signed [31:0] psum_in,
    output reg                valid_out,
    output reg  signed [7:0]  act_out,
    output reg  signed [31:0] psum_out
);
    // Stationary weight register
    reg signed [7:0]  w_reg;

    // Stage 1 pipeline registers
    reg               valid_s1;
    reg signed [7:0]  act_s1;
    reg signed [15:0] prod_s1;
    reg signed [31:0] psum_s1;

    // Stage 1 combinational: zero-gated signed 8x8 -> 16 multiply
    wire               is_zero_op = (act_in == 8'sd0) || (w_reg == 8'sd0);
    wire signed [15:0] act_ext    = $signed({{8{act_in[7]}}, act_in});
    wire signed [15:0] w_ext      = $signed({{8{w_reg[7]}}, w_reg});
    wire signed [15:0] prod_raw   = act_ext * w_ext;
    wire signed [15:0] prod_comb  = is_zero_op ? 16'sd0 : prod_raw;

    // Stage 2 combinational: 33-bit signed sum + exact INT32 saturation
    wire signed [32:0] psum_ext   = $signed({psum_s1[31], psum_s1});
    wire signed [32:0] prod_ext   = $signed({{17{prod_s1[15]}}, prod_s1});
    wire signed [32:0] sum33      = psum_ext + prod_ext;

    wire               pos_ovf   = (~sum33[32]) & sum33[31];
    wire               neg_ovf   = sum33[32] & (~sum33[31]);

    wire signed [31:0] sat_sum   = pos_ovf ? 32'sh7FFF_FFFF :
                                   neg_ovf ? 32'sh8000_0000 :
                                             sum33[31:0];

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            w_reg     <= 8'sd0;
            valid_s1  <= 1'b0;
            act_s1    <= 8'sd0;
            prod_s1   <= 16'sd0;
            psum_s1   <= 32'sd0;
            valid_out <= 1'b0;
            act_out   <= 8'sd0;
            psum_out  <= 32'sd0;
        end else begin
            if (load_w) begin
                w_reg <= weight_in;
            end

            // Stage 1 capture
            valid_s1 <= valid_in;
            act_s1   <= act_in;
            prod_s1  <= prod_comb;
            psum_s1  <= psum_in;

            // Stage 2 saturating output capture
            valid_out <= valid_s1;
            act_out   <= act_s1;
            psum_out  <= sat_sum;
        end
    end
endmodule
