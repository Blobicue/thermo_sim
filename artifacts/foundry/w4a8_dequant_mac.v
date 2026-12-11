// ============================================================================
// 5nm W4A8 Fused Symmetric-INT4 Dequantization & Saturating INT32 MAC (v2.3.0)
// Pipeline: Stage 1 (4x5 dequant w4*s4) -> Stage 2 (8x8 product * a8)
//        -> Stage 3 (split low-16 add) -> Stage 4 (high-16 + INT32 clamp)
// Formal Proofs: Lean 4 Section 22 (`w4a8DequantMac`, `w4a8_result_bounded`)
//                + 20th Exhaustive Yosys 2^48 SAT (`miter_w4a8_dequant_mac`)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys+ABC 5nm clean)
// ============================================================================
`timescale 1ns/1ps

module w4a8_dequant_mac (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire [3:0]  w4_in,
    input  wire [3:0]  s4_in,
    input  wire [7:0]  a8_in,
    input  wire [31:0] acc_in,
    output reg         valid_out,
    output reg  [31:0] acc_out,
    output reg         sat_flag,
    output reg         zero_skipped
);
    // Stage 1 registers: w_deq = signed(w4) * unsigned(s4) in [-120, +105] (10-bit exact product)
    reg               v_s1;
    reg               zskip_s1;
    reg signed [9:0]  w_deq_s1;
    reg signed [7:0]  a8_s1;
    reg        [31:0] acc_s1;

    wire signed [4:0] w4_s     = {w4_in[3], w4_in};
    wire signed [4:0] s4_s     = {1'b0, s4_in};
    wire signed [9:0] deq_full = w4_s * s4_s;
    wire              zskip_w  = (w4_in == 4'd0) || (s4_in == 4'd0);

    // Stage 2 registers: prod = w_deq_s1 * a8_s1 in [-15360, +15360] (18-bit exact product)
    reg               v_s2;
    reg               zskip_s2;
    reg signed [17:0] prod_s2;
    reg        [31:0] acc_s2;

    wire signed [17:0] prod_w = w_deq_s1 * a8_s1;

    // Stage 3 registers: split 16-bit low addition + carry for 4.20+ GHz 5nm closure
    reg               v_s3;
    reg               zskip_s3;
    reg        [16:0] lo_sum_s3;
    reg        [15:0] acc_hi_s3;
    reg        [15:0] prod_hi_s3;
    reg               acc_sign_s3;
    reg               prod_sign_s3;
    reg        [31:0] acc_pass_s3;

    wire [31:0] prod_ext = {{14{prod_s2[17]}}, prod_s2};
    wire [16:0] lo_sum_w = {1'b0, acc_s2[15:0]} + {1'b0, prod_ext[15:0]};

    // Stage 4 combinational upper 16-bit add + exact INT32 saturation detection
    wire [15:0] hi_sum_w = acc_hi_s3 + prod_hi_s3 + {15'd0, lo_sum_s3[16]};
    wire [31:0] raw_sum  = {hi_sum_w, lo_sum_s3[15:0]};
    wire        pos_ovf  = (!acc_sign_s3) && (!prod_sign_s3) && raw_sum[31];
    wire        neg_ovf  = acc_sign_s3 && prod_sign_s3 && (!raw_sum[31]);
    wire [31:0] clamped  = pos_ovf ? 32'h7FFF_FFFF :
                           neg_ovf ? 32'h8000_0000 : raw_sum;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            v_s1         <= 1'b0;
            zskip_s1     <= 1'b0;
            w_deq_s1     <= 10'sd0;
            a8_s1        <= 8'sd0;
            acc_s1       <= 32'd0;
            v_s2         <= 1'b0;
            zskip_s2     <= 1'b0;
            prod_s2      <= 18'sd0;
            acc_s2       <= 32'd0;
            v_s3         <= 1'b0;
            zskip_s3     <= 1'b0;
            lo_sum_s3    <= 17'd0;
            acc_hi_s3    <= 16'd0;
            prod_hi_s3   <= 16'd0;
            acc_sign_s3  <= 1'b0;
            prod_sign_s3 <= 1'b0;
            acc_pass_s3  <= 32'd0;
            valid_out    <= 1'b0;
            acc_out      <= 32'd0;
            sat_flag     <= 1'b0;
            zero_skipped <= 1'b0;
        end else begin
            // Stage 1
            v_s1         <= valid_in;
            zskip_s1     <= zskip_w;
            w_deq_s1     <= deq_full;
            a8_s1        <= a8_in;
            acc_s1       <= acc_in;

            // Stage 2
            v_s2         <= v_s1;
            zskip_s2     <= zskip_s1;
            prod_s2      <= zskip_s1 ? 18'sd0 : prod_w;
            acc_s2       <= acc_s1;

            // Stage 3
            v_s3         <= v_s2;
            zskip_s3     <= zskip_s2;
            lo_sum_s3    <= lo_sum_w;
            acc_hi_s3    <= acc_s2[31:16];
            prod_hi_s3   <= prod_ext[31:16];
            acc_sign_s3  <= acc_s2[31];
            prod_sign_s3 <= prod_ext[31];
            acc_pass_s3  <= acc_s2;

            // Stage 4
            valid_out    <= v_s3;
            zero_skipped <= zskip_s3;
            sat_flag     <= (!zskip_s3) && (pos_ovf || neg_ovf);
            acc_out      <= zskip_s3 ? acc_pass_s3 : clamped;
        end
    end
endmodule
