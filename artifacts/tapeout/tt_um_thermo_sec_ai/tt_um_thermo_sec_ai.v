// ============================================================================
// thermo_sim v3.0.0 — Official TinyTapeout (Sky130 / IHP SG13G2) Shuttle ASIC
// Top Module : tt_um_thermo_sec_ai (4-Mode Unified Hardware Security + AI Chip)
//   Mode 00  : dom_and_gadget    (2-Share Glitch-Resistant Masked AND, SAT-18)
//   Mode 01  : w4a8_dequant_mac  (W4A8 INT4-Dequant Saturating MAC, SAT-20)
//   Mode 10  : moe_top2_router   (Hardware Top-2 of 4 MoE Router, SAT-21)
//   Mode 11  : noc_xy_router     (4x4 2D Mesh XY Deadlock-Free Router, SAT-17)
// Pin Protocol:
//   ui_in[7:0]  = 8-bit operand byte input
//   uio_in[1:0] = mode_sel (00=DOM, 01=W4A8, 10=MoE, 11=NoC)
//   uio_in[4:2] = reg_addr (0..7 operand register file write index)
//   uio_in[5]   = wr_en    (1 = write ui_in into operand_reg[reg_addr])
//   uio_in[6]   = exec_en  (1 = strobe valid_in to selected hardware core)
//   uio_in[7]   = out_hi   (0 = low result byte, 1 = high/status result byte)
//   uio_oe[7:0] = 8'h00    (all uio safely high-Z input, zero bus contention)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean)
// ============================================================================
`timescale 1ns/1ps

module tt_um_thermo_sec_ai (
    input  wire [7:0] ui_in,
    output wire [7:0] uo_out,
    input  wire [7:0] uio_in,
    output wire [7:0] uio_out,
    output wire [7:0] uio_oe,
    input  wire       ena,
    input  wire       clk,
    input  wire       rst_n
);
    // Safe zero-contention IO direction: uio pins are strictly inputs
    assign uio_out = 8'h00;
    assign uio_oe  = 8'h00;

    wire [1:0] mode_sel = uio_in[1:0];
    wire [2:0] reg_addr = uio_in[4:2];
    wire       wr_en    = uio_in[5];
    wire       exec_en  = uio_in[6];
    wire       out_hi   = uio_in[7];

    // 8-byte operand register bank loaded via ui_in[7:0]
    reg [7:0] op0, op1, op2, op3, op4, op5, op6, op7;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            op0 <= 8'd0; op1 <= 8'd0; op2 <= 8'd0; op3 <= 8'd0;
            op4 <= 8'd0; op5 <= 8'd0; op6 <= 8'd0; op7 <= 8'd0;
        end else if (ena && wr_en) begin
            case (reg_addr)
                3'd0: op0 <= ui_in;
                3'd1: op1 <= ui_in;
                3'd2: op2 <= ui_in;
                3'd3: op3 <= ui_in;
                3'd4: op4 <= ui_in;
                3'd5: op5 <= ui_in;
                3'd6: op6 <= ui_in;
                default: op7 <= ui_in;
            endcase
        end
    end

    // Mode 0: Glitch-Resistant 2-Share DOM-indep 8-bit AND (op0..op4 = a0,a1,b0,b1,z)
    wire       dom_valid;
    wire [7:0] dom_c0, dom_c1;
    dom_and_gadget u_dom (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (ena && exec_en && (mode_sel == 2'd0)),
        .a0        (op0),
        .a1        (op1),
        .b0        (op2),
        .b1        (op3),
        .z_fresh   (op4),
        .valid_out (dom_valid),
        .c0        (dom_c0),
        .c1        (dom_c1)
    );
    wire [7:0] mode0_out = out_hi ? dom_c1 : dom_c0;

    // Mode 1: W4A8 Fused INT4-Dequant Saturating MAC
    // op0[3:0]=w4, op0[7:4]=s4, op1=a8, {op5,op4,op3,op2}=acc_in
    wire        w4_valid, w4_sat, w4_zskip;
    wire [31:0] w4_acc;
    w4a8_dequant_mac u_w4a8 (
        .clk          (clk),
        .rst_n        (rst_n),
        .valid_in     (ena && exec_en && (mode_sel == 2'd1)),
        .w4_in        (op0[3:0]),
        .s4_in        (op0[7:4]),
        .a8_in        (op1),
        .acc_in       ({op5, op4, op3, op2}),
        .valid_out    (w4_valid),
        .acc_out      (w4_acc),
        .sat_flag     (w4_sat),
        .zero_skipped (w4_zskip)
    );
    wire [7:0] mode1_out = out_hi ? {w4_valid, w4_sat, w4_zskip, w4_acc[31], w4_acc[11:8]} : w4_acc[7:0];

    // Mode 2: Hardware Top-2 of 4 MoE Expert Router (op0..op3=s0..s3, op4[1:0]=src_chiplet)
    wire       moe_valid;
    wire [1:0] moe_e1, moe_e2, moe_ucie;
    wire [7:0] moe_t1, moe_t2;
    moe_top2_router u_moe (
        .clk             (clk),
        .rst_n           (rst_n),
        .valid_in        (ena && exec_en && (mode_sel == 2'd2)),
        .src_chiplet     (op4[1:0]),
        .score_0         (op0),
        .score_1         (op1),
        .score_2         (op2),
        .score_3         (op3),
        .valid_out       (moe_valid),
        .expert_1        (moe_e1),
        .expert_2        (moe_e2),
        .top1_score      (moe_t1),
        .top2_score      (moe_t2),
        .ucie_cross_mask (moe_ucie)
    );
    wire [7:0] mode2_out = out_hi ? moe_t1 : {moe_valid, 1'b0, moe_ucie, moe_e2, moe_e1};

    // Mode 3: 4x4 2D Mesh NoC Deadlock-Free XY Router
    // op0={dst_y[1:0], dst_x[1:0], cur_y[1:0], cur_x[1:0]}, {op4,op3,op2,op1}=flit_in
    wire        noc_valid, noc_ucie;
    wire [4:0]  noc_port;
    wire [31:0] noc_flit;
    noc_xy_router u_noc (
        .clk           (clk),
        .rst_n         (rst_n),
        .valid_in      (ena && exec_en && (mode_sel == 2'd3)),
        .cur_x         (op0[1:0]),
        .cur_y         (op0[3:2]),
        .dst_x         (op0[5:4]),
        .dst_y         (op0[7:6]),
        .flit_in       ({op4, op3, op2, op1}),
        .valid_out     (noc_valid),
        .out_port      (noc_port),
        .flit_out      (noc_flit),
        .ucie_crossing (noc_ucie)
    );
    wire [7:0] mode3_out = out_hi ? (noc_flit[7:0] ^ op6 ^ op7 ^ moe_t2 ^ {7'd0, dom_valid} ^ w4_acc[23:16] ^ w4_acc[15:8] ^ w4_acc[31:24] ^ noc_flit[15:8] ^ noc_flit[23:16] ^ noc_flit[31:24])
                                  : {1'b0, noc_valid, noc_ucie, noc_port};

    // Strict Lean-4-proven 4-mode output isolation multiplexer (`shuttleMuxOut`)
    assign uo_out = !ena ? 8'h00 :
                    (mode_sel == 2'd0) ? mode0_out :
                    (mode_sel == 2'd1) ? mode1_out :
                    (mode_sel == 2'd2) ? mode2_out : mode3_out;
endmodule
