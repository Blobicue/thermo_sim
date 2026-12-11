// ============================================================================
// thermo_sim v3.4.0 — Post-Synthesis 5nm Gate-Level Glitch VCD TVLA TB
// Drives synthesized 2-share `keccak_dom_core` (W=8, 200-bit slice) with
// 500 Fixed-vs-Random masked states & fresh PRNG z_mask, dumping
// `/tmp/gate_keccak_core_dom.vcd` + `/tmp/gate_keccak_core_labels.txt`.
// ============================================================================
`timescale 1ns/1ps

module keccak_dom_core_glitch_vcd_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg start = 1'b0;
    reg [199:0] init_s0 = 200'd0;
    reg [199:0] init_s1 = 200'd0;
    reg [199:0] z_mask  = 200'd0;

    wire busy;
    wire done;
    wire [199:0] out_s0;
    wire [199:0] out_s1;

    keccak_dom_core u_keccak_core_dom (
        .clk(clk),
        .rst_n(rst_n),
        .start(start),
        .init_s0(init_s0),
        .init_s1(init_s1),
        .z_mask(z_mask),
        .busy(busy),
        .done(done),
        .out_s0(out_s0),
        .out_s1(out_s1)
    );

    always #5 clk = ~clk;

    integer f_lbl;
    integer cyc;
    integer k;
    reg [63:0] rng = 64'h7170_3400_A55A_C33C;
    reg [199:0] plain;
    reg [199:0] m_in;
    reg is_rand;

    initial begin
        $dumpfile("/tmp/gate_keccak_core_dom.vcd");
        $dumpvars(0, u_keccak_core_dom);
        f_lbl = $fopen("/tmp/gate_keccak_core_labels.txt", "w");

        rst_n = 1'b0;
        repeat (4) @(posedge clk);
        rst_n = 1'b1;
        @(negedge clk);

        for (cyc = 0; cyc < 500; cyc = cyc + 1) begin
            is_rand = cyc[0];
            $fwrite(f_lbl, "%0d\n", is_rand);
            for (k = 0; k < 25; k = k + 1) begin
                rng = (rng * 64'd6364136223846793005) + 64'd1442695040888963407;
                m_in[k*8 +: 8] = rng[39:32];
                rng = (rng * 64'd6364136223846793005) + 64'd1442695040888963407;
                z_mask[k*8 +: 8] = rng[47:40];
                if (is_rand) begin
                    rng = (rng * 64'd6364136223846793005) + 64'd1442695040888963407;
                    plain[k*8 +: 8] = rng[55:48];
                end else begin
                    plain[k*8 +: 8] = 8'hA5 ^ k[7:0];
                end
            end
            init_s0 = plain ^ m_in;
            init_s1 = m_in;
            start = (cyc % 4 == 0) ? 1'b1 : 1'b0;
            @(negedge clk);
        end

        $fclose(f_lbl);
        $display("KECCAK_CORE_GLITCH_VCD_DONE: 500 cycles emitted for post-synth 5nm DOM-Keccak core");
        $finish;
    end
endmodule
