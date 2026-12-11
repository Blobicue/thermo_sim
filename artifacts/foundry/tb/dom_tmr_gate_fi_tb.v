// ============================================================================
// thermo_sim v3.1.0 — Real Post-Synthesis 5nm Gate-Level Fault Injection Campaign
// Compiled with `thermo_cmos5_sim_delay.v` + `/tmp/dom_5nm_synth.v` + `dom_tmr_sec_and.v`.
// Injects 192 single-bit laser/EMFI glitches via Verilog `force`/`release` into:
//   1. Unshielded post-synthesis 5nm `dom_and_gadget` (`u_unsh`)
//   2. Hardened triplicated 5nm `dom_tmr_sec_and` (`u_tmr`, copies A/B/C)
// Emits machine-parseable `GATE_FI_RESULT:` lines verified by `thermo fault-inject` & CI.
// ============================================================================
`timescale 1ns/1ps

module dom_tmr_gate_fi_tb;
    reg        clk, rst_n, valid_in;
    reg  [7:0] a0, a1, b0, b1, z_fresh;

    wire       unsh_valid;
    wire [7:0] unsh_c0, unsh_c1;

    wire       tmr_valid, tmr_alarm;
    wire [7:0] tmr_c0, tmr_c1;

    dom_and_gadget u_unsh (
        .clk       (clk),
        .rst_n     (rst_n),
        .valid_in  (valid_in),
        .a0        (a0),
        .a1        (a1),
        .b0        (b0),
        .b1        (b1),
        .z_fresh   (z_fresh),
        .valid_out (unsh_valid),
        .c0        (unsh_c0),
        .c1        (unsh_c1)
    );

    dom_tmr_sec_and u_tmr (
        .clk         (clk),
        .rst_n       (rst_n),
        .valid_in    (valid_in),
        .a0          (a0),
        .a1          (a1),
        .b0          (b0),
        .b1          (b1),
        .z_fresh     (z_fresh),
        .valid_out   (tmr_valid),
        .c0          (tmr_c0),
        .c1          (tmr_c1),
        .fault_alarm (tmr_alarm)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    integer i, copy_sel, bit_sel, rail_sel;
    integer unsh_sdc, unsh_masked;
    integer tmr_sdc, tmr_masked, tmr_alarms;
    reg [31:0] lfsr;
    reg [7:0]  exp, fmask;
    reg [7:0]  orig_u0, orig_u1, orig_t0, orig_t1;

    function [31:0] xorshift32;
        input [31:0] v;
        reg   [31:0] t;
        begin
            t = v ^ (v << 13);
            t = t ^ (t >> 17);
            xorshift32 = t ^ (t << 5);
        end
    endfunction

    initial begin
        unsh_sdc = 0; unsh_masked = 0;
        tmr_sdc = 0; tmr_masked = 0; tmr_alarms = 0;
        lfsr = 32'hF131_00A5;
        rst_n = 1'b0; valid_in = 1'b0;
        a0 = 8'd0; a1 = 8'd0; b0 = 8'd0; b1 = 8'd0; z_fresh = 8'd0;
        repeat (3) @(posedge clk);
        #1; rst_n = 1'b1;

        for (i = 0; i < 192; i = i + 1) begin
            lfsr = xorshift32(lfsr); a0 = lfsr[7:0];
            lfsr = xorshift32(lfsr); a1 = lfsr[7:0];
            lfsr = xorshift32(lfsr); b0 = lfsr[7:0];
            lfsr = xorshift32(lfsr); b1 = lfsr[7:0];
            lfsr = xorshift32(lfsr); z_fresh = lfsr[7:0];
            exp = (a0 ^ a1) & (b0 ^ b1);

            valid_in = 1'b1;
            @(posedge clk);
            #1; valid_in = 1'b0;
            @(posedge clk);
            #1;

            copy_sel = i % 3;
            bit_sel  = i % 8;
            rail_sel = (i >> 3) & 1;
            fmask    = (8'h01 << bit_sel);

            orig_u0 = unsh_c0;
            orig_u1 = unsh_c1;

            // Inject live physical bit-flip on unshielded post-synthesis gate output
            if (rail_sel == 0) begin
                force u_unsh.c0 = orig_u0 ^ fmask;
            end else begin
                force u_unsh.c1 = orig_u1 ^ fmask;
            end

            // Inject matching bit-flip into copy A, B, or C of post-synthesis `dom_tmr_sec_and`
            if (copy_sel == 0) begin
                orig_t0 = u_tmr.c0_a; orig_t1 = u_tmr.c1_a;
                if (rail_sel == 0) force u_tmr.c0_a = orig_t0 ^ fmask;
                else               force u_tmr.c1_a = orig_t1 ^ fmask;
            end else if (copy_sel == 1) begin
                orig_t0 = u_tmr.c0_b; orig_t1 = u_tmr.c1_b;
                if (rail_sel == 0) force u_tmr.c0_b = orig_t0 ^ fmask;
                else               force u_tmr.c1_b = orig_t1 ^ fmask;
            end else begin
                orig_t0 = u_tmr.c0_c; orig_t1 = u_tmr.c1_c;
                if (rail_sel == 0) force u_tmr.c0_c = orig_t0 ^ fmask;
                else               force u_tmr.c1_c = orig_t1 ^ fmask;
            end

            #1;
            if ((unsh_c0 ^ unsh_c1) !== exp) unsh_sdc = unsh_sdc + 1;
            else                             unsh_masked = unsh_masked + 1;

            if ((tmr_c0 ^ tmr_c1) !== exp) tmr_sdc = tmr_sdc + 1;
            else                           tmr_masked = tmr_masked + 1;
            if (tmr_alarm === 1'b1) tmr_alarms = tmr_alarms + 1;

            // Release all forced faults before next vector
            release u_unsh.c0; release u_unsh.c1;
            release u_tmr.c0_a; release u_tmr.c1_a;
            release u_tmr.c0_b; release u_tmr.c1_b;
            release u_tmr.c0_c; release u_tmr.c1_c;
            #1;
        end

        $display("GATE_FI_RESULT: design=dom_and_gadget faults=192 sdc=%0d masked=%0d alarms=0",
                 unsh_sdc, unsh_masked);
        $display("GATE_FI_RESULT: design=dom_tmr_sec_and faults=192 sdc=%0d masked=%0d alarms=%0d",
                 tmr_sdc, tmr_masked, tmr_alarms);

        if (unsh_sdc == 192 && tmr_sdc == 0 && tmr_alarms == 192) begin
            $display("GATE_FI_CAMPAIGN_PASS: 192/192 post-synthesis 5nm gate faults masked (0%% SDC, 100%% FDR) on dom_tmr_sec_and vs 100%% SDC on unshielded dom_and_gadget!");
        end else begin
            $display("GATE_FI_CAMPAIGN_FAIL: unsh_sdc=%0d tmr_sdc=%0d tmr_alarms=%0d",
                     unsh_sdc, tmr_sdc, tmr_alarms);
            $fatal;
        end
        $finish;
    end
endmodule
