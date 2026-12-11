// ============================================================================
// thermo_sim v3.2.0 — 1.58-Bit Balanced-Ternary CNTFET/ZVS MAC + AD_BAL-Full Shield
// Module : bitnet_ternary_zvs_mac
// Modes  : ad_bal_mode = 0 -> Sparse-Gated (MTCMOS w=0 sleep, lowest energy, TVLA FAIL)
//          ad_bal_mode = 1 -> AD_BAL-Full  (complementary dummy rails, const weight=10, TVLA PASS)
// Proofs : SAT-24 Exhaustive Yosys SAT (`miter_ternary_zvs_mac`)
//          + Lean 4 Section 25 (`ternaryMacSat_sign_symmetry`, `adBalFull_constant_rail_weight`,
//                               `sparseGated_leaks_weight_witness`)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module bitnet_ternary_zvs_mac (
    input  wire        clk,
    input  wire        rst_n,
    input  wire        valid_in,
    input  wire        ad_bal_mode,
    input  wire        w_pos,
    input  wire        w_neg,
    input  wire [7:0]  a8_in,
    input  wire [31:0] acc_in,
    output reg         valid_out,
    output reg  [31:0] acc_out,
    output reg         sat_flag,
    output reg         zero_skipped,
    output reg  [3:0]  w_rail_quad,
    output reg  [7:0]  a_rail_pos,
    output reg  [7:0]  a_rail_neg,
    output reg  [4:0]  rail_weight
);
    // Clean canonical trit decoding: (1,0)=+1, (0,1)=-1, (0,0) or (1,1)=0
    wire is_pos   = w_pos && (!w_neg);
    wire is_neg   = (!w_pos) && w_neg;
    wire is_zero  = !(is_pos || is_neg);

    // Exact signed product w * a8 in [-128, +128] (9-bit signed exact, handles -1 * -128 = +128!)
    wire signed [8:0] a9_pos  = {a8_in[7], a8_in};
    wire signed [8:0] a9_neg  = -a9_pos;
    wire signed [8:0] prod_9  = is_pos ? a9_pos : (is_neg ? a9_neg : 9'sd0);

    // 33-bit exact saturating signed INT32 accumulation
    wire signed [32:0] acc_ext  = {acc_in[31], acc_in};
    wire signed [32:0] prod_ext = {{24{prod_9[8]}}, prod_9};
    wire signed [32:0] sum_33   = acc_ext + prod_ext;

    wire pos_ovf = (!sum_33[32]) && sum_33[31];
    wire neg_ovf = sum_33[32] && (!sum_33[31]);
    wire [31:0] clamped_acc = pos_ovf ? 32'h7FFF_FFFF :
                              neg_ovf ? 32'h8000_0000 : sum_33[31:0];

    // Complementary balanced-rail driver:
    // - AD_BAL-Full (ad_bal_mode=1):
    //     w=+1 -> w_quad=4'b1001 (2 ones)
    //     w=-1 -> w_quad=4'b0110 (2 ones)
    //     w= 0 -> w_quad=4'b0011 (2 ones, two complementary dummy rails active!)
    //     a_pos=a8_in, a_neg=~a8_in (8 ones ALWAYS) -> total popcount = 10 CONSTANT!
    // - Sparse-Gated (ad_bal_mode=0):
    //     w= 0 -> MTCMOS sleep gates all rails to 0 (popcount = 0 -> leaks weight sparsity!)
    //     w!=0 -> single-rail active {is_pos, is_neg, 2'b00}, a_pos=a8_in, a_neg=8'd0
    wire w_bal_pos = is_neg || is_zero;
    wire w_bal_neg = is_pos || is_zero;

    wire [3:0] w_quad_w = ad_bal_mode
        ? {is_pos, is_neg, w_bal_pos, w_bal_neg}
        : (is_zero ? 4'b0000 : {is_pos, is_neg, 2'b00});

    wire [7:0] a_pos_w = ad_bal_mode ? a8_in : (is_zero ? 8'd0 : a8_in);
    wire [7:0] a_neg_w = ad_bal_mode ? (~a8_in) : 8'd0;

    wire [4:0] pop_w = {4'd0, w_quad_w[0]} + {4'd0, w_quad_w[1]} +
                       {4'd0, w_quad_w[2]} + {4'd0, w_quad_w[3]} +
                       {4'd0, a_pos_w[0]} + {4'd0, a_pos_w[1]} +
                       {4'd0, a_pos_w[2]} + {4'd0, a_pos_w[3]} +
                       {4'd0, a_pos_w[4]} + {4'd0, a_pos_w[5]} +
                       {4'd0, a_pos_w[6]} + {4'd0, a_pos_w[7]} +
                       {4'd0, a_neg_w[0]} + {4'd0, a_neg_w[1]} +
                       {4'd0, a_neg_w[2]} + {4'd0, a_neg_w[3]} +
                       {4'd0, a_neg_w[4]} + {4'd0, a_neg_w[5]} +
                       {4'd0, a_neg_w[6]} + {4'd0, a_neg_w[7]};

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            valid_out    <= 1'b0;
            acc_out      <= 32'd0;
            sat_flag     <= 1'b0;
            zero_skipped <= 1'b0;
            w_rail_quad  <= 4'd0;
            a_rail_pos   <= 8'd0;
            a_rail_neg   <= 8'd0;
            rail_weight  <= 5'd0;
        end else begin
            valid_out    <= valid_in;
            acc_out      <= is_zero ? acc_in : clamped_acc;
            sat_flag     <= (!is_zero) && (pos_ovf || neg_ovf);
            zero_skipped <= is_zero;
            w_rail_quad  <= w_quad_w;
            a_rail_pos   <= a_pos_w;
            a_rail_neg   <= a_neg_w;
            rail_weight  <= pop_w;
        end
    end
endmodule
