// Synthesizable WDDL Dual-Rail Precharge AES-128 S-Box Side-Channel Shield (v0.8.0)
// Formal Proof: formal_lean/FormalLean.lean (wddl_vec_constant_hamming_weight, wddl_key_independence)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module wddl_aes_sbox_comb (
    input  wire       precharge,
    input  wire [7:0] pt_byte,
    input  wire [7:0] key_byte,
    output wire [7:0] q_true,
    output wire [7:0] q_false,
    output wire [3:0] hw_total,
    output wire       dual_rail_valid
);
    wire [7:0] state_in = pt_byte ^ key_byte;
    reg  [7:0] sbox_val;

    always @(*) begin
        sbox_val = 8'h00;
        case (state_in)
            8'h00: sbox_val = 8'h63;
            8'h01: sbox_val = 8'h7C;
            8'h02: sbox_val = 8'h77;
            8'h03: sbox_val = 8'h7B;
            8'h04: sbox_val = 8'hF2;
            8'h05: sbox_val = 8'h6B;
            8'h06: sbox_val = 8'h6F;
            8'h07: sbox_val = 8'hC5;
            8'h08: sbox_val = 8'h30;
            8'h09: sbox_val = 8'h01;
            8'h0A: sbox_val = 8'h67;
            8'h0B: sbox_val = 8'h2B;
            8'h0C: sbox_val = 8'hFE;
            8'h0D: sbox_val = 8'hD7;
            8'h0E: sbox_val = 8'hAB;
            8'h0F: sbox_val = 8'h76;
            8'h10: sbox_val = 8'hCA;
            8'h11: sbox_val = 8'h82;
            8'h12: sbox_val = 8'hC9;
            8'h13: sbox_val = 8'h7D;
            8'h14: sbox_val = 8'hFA;
            8'h15: sbox_val = 8'h59;
            8'h16: sbox_val = 8'h47;
            8'h17: sbox_val = 8'hF0;
            8'h18: sbox_val = 8'hAD;
            8'h19: sbox_val = 8'hD4;
            8'h1A: sbox_val = 8'hA2;
            8'h1B: sbox_val = 8'hAF;
            8'h1C: sbox_val = 8'h9C;
            8'h1D: sbox_val = 8'hA4;
            8'h1E: sbox_val = 8'h72;
            8'h1F: sbox_val = 8'hC0;
            8'h20: sbox_val = 8'hB7;
            8'h21: sbox_val = 8'hFD;
            8'h22: sbox_val = 8'h93;
            8'h23: sbox_val = 8'h26;
            8'h24: sbox_val = 8'h36;
            8'h25: sbox_val = 8'h3F;
            8'h26: sbox_val = 8'hF7;
            8'h27: sbox_val = 8'hCC;
            8'h28: sbox_val = 8'h34;
            8'h29: sbox_val = 8'hA5;
            8'h2A: sbox_val = 8'hE5;
            8'h2B: sbox_val = 8'hF1;
            8'h2C: sbox_val = 8'h71;
            8'h2D: sbox_val = 8'hD8;
            8'h2E: sbox_val = 8'h31;
            8'h2F: sbox_val = 8'h15;
            8'h30: sbox_val = 8'h04;
            8'h31: sbox_val = 8'hC7;
            8'h32: sbox_val = 8'h23;
            8'h33: sbox_val = 8'hC3;
            8'h34: sbox_val = 8'h18;
            8'h35: sbox_val = 8'h96;
            8'h36: sbox_val = 8'h05;
            8'h37: sbox_val = 8'h9A;
            8'h38: sbox_val = 8'h07;
            8'h39: sbox_val = 8'h12;
            8'h3A: sbox_val = 8'h80;
            8'h3B: sbox_val = 8'hE2;
            8'h3C: sbox_val = 8'hEB;
            8'h3D: sbox_val = 8'h27;
            8'h3E: sbox_val = 8'hB2;
            8'h3F: sbox_val = 8'h75;
            8'h40: sbox_val = 8'h09;
            8'h41: sbox_val = 8'h83;
            8'h42: sbox_val = 8'h2C;
            8'h43: sbox_val = 8'h1A;
            8'h44: sbox_val = 8'h1B;
            8'h45: sbox_val = 8'h6E;
            8'h46: sbox_val = 8'h5A;
            8'h47: sbox_val = 8'hA0;
            8'h48: sbox_val = 8'h52;
            8'h49: sbox_val = 8'h3B;
            8'h4A: sbox_val = 8'hD6;
            8'h4B: sbox_val = 8'hB3;
            8'h4C: sbox_val = 8'h29;
            8'h4D: sbox_val = 8'hE3;
            8'h4E: sbox_val = 8'h2F;
            8'h4F: sbox_val = 8'h84;
            8'h50: sbox_val = 8'h53;
            8'h51: sbox_val = 8'hD1;
            8'h52: sbox_val = 8'h00;
            8'h53: sbox_val = 8'hED;
            8'h54: sbox_val = 8'h20;
            8'h55: sbox_val = 8'hFC;
            8'h56: sbox_val = 8'hB1;
            8'h57: sbox_val = 8'h5B;
            8'h58: sbox_val = 8'h6A;
            8'h59: sbox_val = 8'hCB;
            8'h5A: sbox_val = 8'hBE;
            8'h5B: sbox_val = 8'h39;
            8'h5C: sbox_val = 8'h4A;
            8'h5D: sbox_val = 8'h4C;
            8'h5E: sbox_val = 8'h58;
            8'h5F: sbox_val = 8'hCF;
            8'h60: sbox_val = 8'hD0;
            8'h61: sbox_val = 8'hEF;
            8'h62: sbox_val = 8'hAA;
            8'h63: sbox_val = 8'hFB;
            8'h64: sbox_val = 8'h43;
            8'h65: sbox_val = 8'h4D;
            8'h66: sbox_val = 8'h33;
            8'h67: sbox_val = 8'h85;
            8'h68: sbox_val = 8'h45;
            8'h69: sbox_val = 8'hF9;
            8'h6A: sbox_val = 8'h02;
            8'h6B: sbox_val = 8'h7F;
            8'h6C: sbox_val = 8'h50;
            8'h6D: sbox_val = 8'h3C;
            8'h6E: sbox_val = 8'h9F;
            8'h6F: sbox_val = 8'hA8;
            8'h70: sbox_val = 8'h51;
            8'h71: sbox_val = 8'hA3;
            8'h72: sbox_val = 8'h40;
            8'h73: sbox_val = 8'h8F;
            8'h74: sbox_val = 8'h92;
            8'h75: sbox_val = 8'h9D;
            8'h76: sbox_val = 8'h38;
            8'h77: sbox_val = 8'hF5;
            8'h78: sbox_val = 8'hBC;
            8'h79: sbox_val = 8'hB6;
            8'h7A: sbox_val = 8'hDA;
            8'h7B: sbox_val = 8'h21;
            8'h7C: sbox_val = 8'h10;
            8'h7D: sbox_val = 8'hFF;
            8'h7E: sbox_val = 8'hF3;
            8'h7F: sbox_val = 8'hD2;
            8'h80: sbox_val = 8'hCD;
            8'h81: sbox_val = 8'h0C;
            8'h82: sbox_val = 8'h13;
            8'h83: sbox_val = 8'hEC;
            8'h84: sbox_val = 8'h5F;
            8'h85: sbox_val = 8'h97;
            8'h86: sbox_val = 8'h44;
            8'h87: sbox_val = 8'h17;
            8'h88: sbox_val = 8'hC4;
            8'h89: sbox_val = 8'hA7;
            8'h8A: sbox_val = 8'h7E;
            8'h8B: sbox_val = 8'h3D;
            8'h8C: sbox_val = 8'h64;
            8'h8D: sbox_val = 8'h5D;
            8'h8E: sbox_val = 8'h19;
            8'h8F: sbox_val = 8'h73;
            8'h90: sbox_val = 8'h60;
            8'h91: sbox_val = 8'h81;
            8'h92: sbox_val = 8'h4F;
            8'h93: sbox_val = 8'hDC;
            8'h94: sbox_val = 8'h22;
            8'h95: sbox_val = 8'h2A;
            8'h96: sbox_val = 8'h90;
            8'h97: sbox_val = 8'h88;
            8'h98: sbox_val = 8'h46;
            8'h99: sbox_val = 8'hEE;
            8'h9A: sbox_val = 8'hB8;
            8'h9B: sbox_val = 8'h14;
            8'h9C: sbox_val = 8'hDE;
            8'h9D: sbox_val = 8'h5E;
            8'h9E: sbox_val = 8'h0B;
            8'h9F: sbox_val = 8'hDB;
            8'hA0: sbox_val = 8'hE0;
            8'hA1: sbox_val = 8'h32;
            8'hA2: sbox_val = 8'h3A;
            8'hA3: sbox_val = 8'h0A;
            8'hA4: sbox_val = 8'h49;
            8'hA5: sbox_val = 8'h06;
            8'hA6: sbox_val = 8'h24;
            8'hA7: sbox_val = 8'h5C;
            8'hA8: sbox_val = 8'hC2;
            8'hA9: sbox_val = 8'hD3;
            8'hAA: sbox_val = 8'hAC;
            8'hAB: sbox_val = 8'h62;
            8'hAC: sbox_val = 8'h91;
            8'hAD: sbox_val = 8'h95;
            8'hAE: sbox_val = 8'hE4;
            8'hAF: sbox_val = 8'h79;
            8'hB0: sbox_val = 8'hE7;
            8'hB1: sbox_val = 8'hC8;
            8'hB2: sbox_val = 8'h37;
            8'hB3: sbox_val = 8'h6D;
            8'hB4: sbox_val = 8'h8D;
            8'hB5: sbox_val = 8'hD5;
            8'hB6: sbox_val = 8'h4E;
            8'hB7: sbox_val = 8'hA9;
            8'hB8: sbox_val = 8'h6C;
            8'hB9: sbox_val = 8'h56;
            8'hBA: sbox_val = 8'hF4;
            8'hBB: sbox_val = 8'hEA;
            8'hBC: sbox_val = 8'h65;
            8'hBD: sbox_val = 8'h7A;
            8'hBE: sbox_val = 8'hAE;
            8'hBF: sbox_val = 8'h08;
            8'hC0: sbox_val = 8'hBA;
            8'hC1: sbox_val = 8'h78;
            8'hC2: sbox_val = 8'h25;
            8'hC3: sbox_val = 8'h2E;
            8'hC4: sbox_val = 8'h1C;
            8'hC5: sbox_val = 8'hA6;
            8'hC6: sbox_val = 8'hB4;
            8'hC7: sbox_val = 8'hC6;
            8'hC8: sbox_val = 8'hE8;
            8'hC9: sbox_val = 8'hDD;
            8'hCA: sbox_val = 8'h74;
            8'hCB: sbox_val = 8'h1F;
            8'hCC: sbox_val = 8'h4B;
            8'hCD: sbox_val = 8'hBD;
            8'hCE: sbox_val = 8'h8B;
            8'hCF: sbox_val = 8'h8A;
            8'hD0: sbox_val = 8'h70;
            8'hD1: sbox_val = 8'h3E;
            8'hD2: sbox_val = 8'hB5;
            8'hD3: sbox_val = 8'h66;
            8'hD4: sbox_val = 8'h48;
            8'hD5: sbox_val = 8'h03;
            8'hD6: sbox_val = 8'hF6;
            8'hD7: sbox_val = 8'h0E;
            8'hD8: sbox_val = 8'h61;
            8'hD9: sbox_val = 8'h35;
            8'hDA: sbox_val = 8'h57;
            8'hDB: sbox_val = 8'hB9;
            8'hDC: sbox_val = 8'h86;
            8'hDD: sbox_val = 8'hC1;
            8'hDE: sbox_val = 8'h1D;
            8'hDF: sbox_val = 8'h9E;
            8'hE0: sbox_val = 8'hE1;
            8'hE1: sbox_val = 8'hF8;
            8'hE2: sbox_val = 8'h98;
            8'hE3: sbox_val = 8'h11;
            8'hE4: sbox_val = 8'h69;
            8'hE5: sbox_val = 8'hD9;
            8'hE6: sbox_val = 8'h8E;
            8'hE7: sbox_val = 8'h94;
            8'hE8: sbox_val = 8'h9B;
            8'hE9: sbox_val = 8'h1E;
            8'hEA: sbox_val = 8'h87;
            8'hEB: sbox_val = 8'hE9;
            8'hEC: sbox_val = 8'hCE;
            8'hED: sbox_val = 8'h55;
            8'hEE: sbox_val = 8'h28;
            8'hEF: sbox_val = 8'hDF;
            8'hF0: sbox_val = 8'h8C;
            8'hF1: sbox_val = 8'hA1;
            8'hF2: sbox_val = 8'h89;
            8'hF3: sbox_val = 8'h0D;
            8'hF4: sbox_val = 8'hBF;
            8'hF5: sbox_val = 8'hE6;
            8'hF6: sbox_val = 8'h42;
            8'hF7: sbox_val = 8'h68;
            8'hF8: sbox_val = 8'h41;
            8'hF9: sbox_val = 8'h99;
            8'hFA: sbox_val = 8'h2D;
            8'hFB: sbox_val = 8'h0F;
            8'hFC: sbox_val = 8'hB0;
            8'hFD: sbox_val = 8'h54;
            8'hFE: sbox_val = 8'hBB;
            8'hFF: sbox_val = 8'h16;
        endcase
    end

    // WDDL Dual-Rail Precharge Discipline:
    // - Precharge phase: both rails forced to 0 (0 rising transitions)
    // - Evaluate phase : complementary pair (sbox_val, ~sbox_val) -> EXACTLY 8 rising transitions
    assign q_true  = precharge ? 8'h00 : sbox_val;
    assign q_false = precharge ? 8'h00 : ~sbox_val;

    // Hardware popcount over both rails: always 0 (precharge) or 8 (evaluate)
    assign hw_total =
        {3'd0, q_true[0]}  + {3'd0, q_true[1]}  + {3'd0, q_true[2]}  + {3'd0, q_true[3]} +
        {3'd0, q_true[4]}  + {3'd0, q_true[5]}  + {3'd0, q_true[6]}  + {3'd0, q_true[7]} +
        {3'd0, q_false[0]} + {3'd0, q_false[1]} + {3'd0, q_false[2]} + {3'd0, q_false[3]} +
        {3'd0, q_false[4]} + {3'd0, q_false[5]} + {3'd0, q_false[6]} + {3'd0, q_false[7]};

    assign dual_rail_valid = precharge
        ? ((q_true == 8'h00) && (q_false == 8'h00))
        : ((q_true ^ q_false) == 8'hFF);
endmodule

module wddl_aes_sbox_shield (
    input  wire       clk,
    input  wire       rst_n,
    input  wire       precharge,
    input  wire [7:0] pt_byte,
    input  wire [7:0] key_byte,
    output reg  [7:0] q_true,
    output reg  [7:0] q_false,
    output reg  [3:0] hw_total,
    output reg        dual_rail_valid
);
    wire [7:0] comb_true;
    wire [7:0] comb_false;
    wire [3:0] comb_hw;
    wire       comb_valid;

    wddl_aes_sbox_comb u_comb (
        .precharge       (precharge),
        .pt_byte         (pt_byte),
        .key_byte        (key_byte),
        .q_true          (comb_true),
        .q_false         (comb_false),
        .hw_total        (comb_hw),
        .dual_rail_valid (comb_valid)
    );

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            q_true          <= 8'h00;
            q_false         <= 8'h00;
            hw_total        <= 4'd0;
            dual_rail_valid <= 1'b1;
        end else begin
            q_true          <= comb_true;
            q_false         <= comb_false;
            hw_total        <= comb_hw;
            dual_rail_valid <= comb_valid;
        end
    end
endmodule
