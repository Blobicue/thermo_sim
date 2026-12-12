`timescale 1ns/1ps
// Exhaustive 256/256 NIST FIPS 197 AES S-Box Co-Simulation Testbench
// Verifies BOTH `opentitan_aes_sbox_dom_8bit` (5-stage DOM) AND
// `opentitan_aes_sbox_dom_8bit_unreg` match the official FIPS 197 S-Box on all 256 inputs
// with randomized input masks and 28-bit fresh PRNG masks.
module opentitan_aes_sbox_dom_8bit_tb;
    reg         clk = 1'b0;
    reg         rst_n = 1'b0;
    reg         valid_in = 1'b0;
    reg  [7:0]  a_data, b_data;
    reg  [27:0] z_prd;
    wire        valid_out;
    wire [7:0]  a_out, b_out;
    wire [7:0]  unreg_a, unreg_b;

    opentitan_aes_sbox_dom_8bit dut (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in),
        .a_data(a_data), .b_data(b_data), .z_prd(z_prd),
        .valid_out(valid_out), .a_out(a_out), .b_out(b_out)
    );

    opentitan_aes_sbox_dom_8bit_unreg golden_unreg (
        .a_data(a_data), .b_data(b_data), .z_prd(z_prd),
        .a_out(unreg_a), .b_out(unreg_b)
    );

    always #5 clk = ~clk;

    reg [7:0] sbox_lut [0:255];
    integer i, fails;
    reg [31:0] prng;
    reg [7:0] x_plain, mask_b, exp_y;

    function [31:0] lcg_next;
        input [31:0] s;
        begin
            lcg_next = (s * 32'd1664525) + 32'd1013904223;
        end
    endfunction

    initial begin
        sbox_lut[0] = 8'h63;
        sbox_lut[1] = 8'h7c;
        sbox_lut[2] = 8'h77;
        sbox_lut[3] = 8'h7b;
        sbox_lut[4] = 8'hf2;
        sbox_lut[5] = 8'h6b;
        sbox_lut[6] = 8'h6f;
        sbox_lut[7] = 8'hc5;
        sbox_lut[8] = 8'h30;
        sbox_lut[9] = 8'h01;
        sbox_lut[10] = 8'h67;
        sbox_lut[11] = 8'h2b;
        sbox_lut[12] = 8'hfe;
        sbox_lut[13] = 8'hd7;
        sbox_lut[14] = 8'hab;
        sbox_lut[15] = 8'h76;
        sbox_lut[16] = 8'hca;
        sbox_lut[17] = 8'h82;
        sbox_lut[18] = 8'hc9;
        sbox_lut[19] = 8'h7d;
        sbox_lut[20] = 8'hfa;
        sbox_lut[21] = 8'h59;
        sbox_lut[22] = 8'h47;
        sbox_lut[23] = 8'hf0;
        sbox_lut[24] = 8'had;
        sbox_lut[25] = 8'hd4;
        sbox_lut[26] = 8'ha2;
        sbox_lut[27] = 8'haf;
        sbox_lut[28] = 8'h9c;
        sbox_lut[29] = 8'ha4;
        sbox_lut[30] = 8'h72;
        sbox_lut[31] = 8'hc0;
        sbox_lut[32] = 8'hb7;
        sbox_lut[33] = 8'hfd;
        sbox_lut[34] = 8'h93;
        sbox_lut[35] = 8'h26;
        sbox_lut[36] = 8'h36;
        sbox_lut[37] = 8'h3f;
        sbox_lut[38] = 8'hf7;
        sbox_lut[39] = 8'hcc;
        sbox_lut[40] = 8'h34;
        sbox_lut[41] = 8'ha5;
        sbox_lut[42] = 8'he5;
        sbox_lut[43] = 8'hf1;
        sbox_lut[44] = 8'h71;
        sbox_lut[45] = 8'hd8;
        sbox_lut[46] = 8'h31;
        sbox_lut[47] = 8'h15;
        sbox_lut[48] = 8'h04;
        sbox_lut[49] = 8'hc7;
        sbox_lut[50] = 8'h23;
        sbox_lut[51] = 8'hc3;
        sbox_lut[52] = 8'h18;
        sbox_lut[53] = 8'h96;
        sbox_lut[54] = 8'h05;
        sbox_lut[55] = 8'h9a;
        sbox_lut[56] = 8'h07;
        sbox_lut[57] = 8'h12;
        sbox_lut[58] = 8'h80;
        sbox_lut[59] = 8'he2;
        sbox_lut[60] = 8'heb;
        sbox_lut[61] = 8'h27;
        sbox_lut[62] = 8'hb2;
        sbox_lut[63] = 8'h75;
        sbox_lut[64] = 8'h09;
        sbox_lut[65] = 8'h83;
        sbox_lut[66] = 8'h2c;
        sbox_lut[67] = 8'h1a;
        sbox_lut[68] = 8'h1b;
        sbox_lut[69] = 8'h6e;
        sbox_lut[70] = 8'h5a;
        sbox_lut[71] = 8'ha0;
        sbox_lut[72] = 8'h52;
        sbox_lut[73] = 8'h3b;
        sbox_lut[74] = 8'hd6;
        sbox_lut[75] = 8'hb3;
        sbox_lut[76] = 8'h29;
        sbox_lut[77] = 8'he3;
        sbox_lut[78] = 8'h2f;
        sbox_lut[79] = 8'h84;
        sbox_lut[80] = 8'h53;
        sbox_lut[81] = 8'hd1;
        sbox_lut[82] = 8'h00;
        sbox_lut[83] = 8'hed;
        sbox_lut[84] = 8'h20;
        sbox_lut[85] = 8'hfc;
        sbox_lut[86] = 8'hb1;
        sbox_lut[87] = 8'h5b;
        sbox_lut[88] = 8'h6a;
        sbox_lut[89] = 8'hcb;
        sbox_lut[90] = 8'hbe;
        sbox_lut[91] = 8'h39;
        sbox_lut[92] = 8'h4a;
        sbox_lut[93] = 8'h4c;
        sbox_lut[94] = 8'h58;
        sbox_lut[95] = 8'hcf;
        sbox_lut[96] = 8'hd0;
        sbox_lut[97] = 8'hef;
        sbox_lut[98] = 8'haa;
        sbox_lut[99] = 8'hfb;
        sbox_lut[100] = 8'h43;
        sbox_lut[101] = 8'h4d;
        sbox_lut[102] = 8'h33;
        sbox_lut[103] = 8'h85;
        sbox_lut[104] = 8'h45;
        sbox_lut[105] = 8'hf9;
        sbox_lut[106] = 8'h02;
        sbox_lut[107] = 8'h7f;
        sbox_lut[108] = 8'h50;
        sbox_lut[109] = 8'h3c;
        sbox_lut[110] = 8'h9f;
        sbox_lut[111] = 8'ha8;
        sbox_lut[112] = 8'h51;
        sbox_lut[113] = 8'ha3;
        sbox_lut[114] = 8'h40;
        sbox_lut[115] = 8'h8f;
        sbox_lut[116] = 8'h92;
        sbox_lut[117] = 8'h9d;
        sbox_lut[118] = 8'h38;
        sbox_lut[119] = 8'hf5;
        sbox_lut[120] = 8'hbc;
        sbox_lut[121] = 8'hb6;
        sbox_lut[122] = 8'hda;
        sbox_lut[123] = 8'h21;
        sbox_lut[124] = 8'h10;
        sbox_lut[125] = 8'hff;
        sbox_lut[126] = 8'hf3;
        sbox_lut[127] = 8'hd2;
        sbox_lut[128] = 8'hcd;
        sbox_lut[129] = 8'h0c;
        sbox_lut[130] = 8'h13;
        sbox_lut[131] = 8'hec;
        sbox_lut[132] = 8'h5f;
        sbox_lut[133] = 8'h97;
        sbox_lut[134] = 8'h44;
        sbox_lut[135] = 8'h17;
        sbox_lut[136] = 8'hc4;
        sbox_lut[137] = 8'ha7;
        sbox_lut[138] = 8'h7e;
        sbox_lut[139] = 8'h3d;
        sbox_lut[140] = 8'h64;
        sbox_lut[141] = 8'h5d;
        sbox_lut[142] = 8'h19;
        sbox_lut[143] = 8'h73;
        sbox_lut[144] = 8'h60;
        sbox_lut[145] = 8'h81;
        sbox_lut[146] = 8'h4f;
        sbox_lut[147] = 8'hdc;
        sbox_lut[148] = 8'h22;
        sbox_lut[149] = 8'h2a;
        sbox_lut[150] = 8'h90;
        sbox_lut[151] = 8'h88;
        sbox_lut[152] = 8'h46;
        sbox_lut[153] = 8'hee;
        sbox_lut[154] = 8'hb8;
        sbox_lut[155] = 8'h14;
        sbox_lut[156] = 8'hde;
        sbox_lut[157] = 8'h5e;
        sbox_lut[158] = 8'h0b;
        sbox_lut[159] = 8'hdb;
        sbox_lut[160] = 8'he0;
        sbox_lut[161] = 8'h32;
        sbox_lut[162] = 8'h3a;
        sbox_lut[163] = 8'h0a;
        sbox_lut[164] = 8'h49;
        sbox_lut[165] = 8'h06;
        sbox_lut[166] = 8'h24;
        sbox_lut[167] = 8'h5c;
        sbox_lut[168] = 8'hc2;
        sbox_lut[169] = 8'hd3;
        sbox_lut[170] = 8'hac;
        sbox_lut[171] = 8'h62;
        sbox_lut[172] = 8'h91;
        sbox_lut[173] = 8'h95;
        sbox_lut[174] = 8'he4;
        sbox_lut[175] = 8'h79;
        sbox_lut[176] = 8'he7;
        sbox_lut[177] = 8'hc8;
        sbox_lut[178] = 8'h37;
        sbox_lut[179] = 8'h6d;
        sbox_lut[180] = 8'h8d;
        sbox_lut[181] = 8'hd5;
        sbox_lut[182] = 8'h4e;
        sbox_lut[183] = 8'ha9;
        sbox_lut[184] = 8'h6c;
        sbox_lut[185] = 8'h56;
        sbox_lut[186] = 8'hf4;
        sbox_lut[187] = 8'hea;
        sbox_lut[188] = 8'h65;
        sbox_lut[189] = 8'h7a;
        sbox_lut[190] = 8'hae;
        sbox_lut[191] = 8'h08;
        sbox_lut[192] = 8'hba;
        sbox_lut[193] = 8'h78;
        sbox_lut[194] = 8'h25;
        sbox_lut[195] = 8'h2e;
        sbox_lut[196] = 8'h1c;
        sbox_lut[197] = 8'ha6;
        sbox_lut[198] = 8'hb4;
        sbox_lut[199] = 8'hc6;
        sbox_lut[200] = 8'he8;
        sbox_lut[201] = 8'hdd;
        sbox_lut[202] = 8'h74;
        sbox_lut[203] = 8'h1f;
        sbox_lut[204] = 8'h4b;
        sbox_lut[205] = 8'hbd;
        sbox_lut[206] = 8'h8b;
        sbox_lut[207] = 8'h8a;
        sbox_lut[208] = 8'h70;
        sbox_lut[209] = 8'h3e;
        sbox_lut[210] = 8'hb5;
        sbox_lut[211] = 8'h66;
        sbox_lut[212] = 8'h48;
        sbox_lut[213] = 8'h03;
        sbox_lut[214] = 8'hf6;
        sbox_lut[215] = 8'h0e;
        sbox_lut[216] = 8'h61;
        sbox_lut[217] = 8'h35;
        sbox_lut[218] = 8'h57;
        sbox_lut[219] = 8'hb9;
        sbox_lut[220] = 8'h86;
        sbox_lut[221] = 8'hc1;
        sbox_lut[222] = 8'h1d;
        sbox_lut[223] = 8'h9e;
        sbox_lut[224] = 8'he1;
        sbox_lut[225] = 8'hf8;
        sbox_lut[226] = 8'h98;
        sbox_lut[227] = 8'h11;
        sbox_lut[228] = 8'h69;
        sbox_lut[229] = 8'hd9;
        sbox_lut[230] = 8'h8e;
        sbox_lut[231] = 8'h94;
        sbox_lut[232] = 8'h9b;
        sbox_lut[233] = 8'h1e;
        sbox_lut[234] = 8'h87;
        sbox_lut[235] = 8'he9;
        sbox_lut[236] = 8'hce;
        sbox_lut[237] = 8'h55;
        sbox_lut[238] = 8'h28;
        sbox_lut[239] = 8'hdf;
        sbox_lut[240] = 8'h8c;
        sbox_lut[241] = 8'ha1;
        sbox_lut[242] = 8'h89;
        sbox_lut[243] = 8'h0d;
        sbox_lut[244] = 8'hbf;
        sbox_lut[245] = 8'he6;
        sbox_lut[246] = 8'h42;
        sbox_lut[247] = 8'h68;
        sbox_lut[248] = 8'h41;
        sbox_lut[249] = 8'h99;
        sbox_lut[250] = 8'h2d;
        sbox_lut[251] = 8'h0f;
        sbox_lut[252] = 8'hb0;
        sbox_lut[253] = 8'h54;
        sbox_lut[254] = 8'hbb;
        sbox_lut[255] = 8'h16;

        fails = 0;
        prng = 32'hF197_A56B;
        a_data = 8'd0; b_data = 8'd0; z_prd = 28'd0;

        @(negedge clk);
        rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            x_plain = i[7:0];
            prng = lcg_next(prng);
            mask_b = prng[7:0];
            prng = lcg_next(prng);
            z_prd = prng[27:0];
            a_data = x_plain ^ mask_b;
            b_data = mask_b;
            valid_in = 1'b1;
            exp_y = sbox_lut[i];
            #1;
            if ((unreg_a ^ unreg_b) !== exp_y) begin
                $display("FAIL unreg x=%02x got=%02x exp=%02x", x_plain, unreg_a ^ unreg_b, exp_y);
                fails = fails + 1;
            end
            // Flush 5 pipeline stages holding constant z_prd so stages use exact matched randomness
            @(posedge clk);
            @(posedge clk);
            @(posedge clk);
            @(posedge clk);
            @(posedge clk);
            #1;
            if (!valid_out || (a_out ^ b_out) !== exp_y) begin
                $display("FAIL dom x=%02x got=%02x exp=%02x", x_plain, a_out ^ b_out, exp_y);
                fails = fails + 1;
            end
        end

        if (fails == 0) begin
            $display("PASS: opentitan_aes_sbox_dom_8bit 256/256 bit-exact NIST FIPS 197 AES S-Box");
        end else begin
            $display("FAIL: %0d mismatches", fails);
            $fatal(1);
        end
        $finish;
    end
endmodule
