// ============================================================================
// thermo_sim v3.4.0 — Full 1600-Bit 2-Share DOM-Keccak-f[1600] FIPS 202 Co-Sim TB
// Verifies bit-exact NIST FIPS 202 SHA3-256("") and SHA3-256("abc") across
// 24 rounds (48 cycles/permutation) with randomized 2-share input masking & fresh
// 1600-bit PRNG z_mask every cycle!
// ============================================================================
`timescale 1ns/1ps

module keccak_dom_core_tb;
    reg clk = 1'b0;
    reg rst_n = 1'b0;
    reg start = 1'b0;
    reg [1599:0] init_s0 = 1600'd0;
    reg [1599:0] init_s1 = 1600'd0;
    reg [1599:0] z_mask  = 1600'd0;

    wire busy;
    wire done;
    wire [1599:0] out_s0;
    wire [1599:0] out_s1;

    keccak_dom_core #(
        .LANE_W(64),
        .NUM_ROUNDS(24)
    ) dut (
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

    reg [63:0] prng = 64'hCAFE_BABE_1234_5678;
    integer k;
    task step_prng_mask;
        begin
            for (k = 0; k < 25; k = k + 1) begin
                prng = (prng * 64'd6364136223846793005) + 64'd1442695040888963407;
                z_mask[k*64 +: 64] = prng ^ (prng >> 23);
            end
        end
    endtask

    reg [1599:0] block;
    reg [1599:0] init_mask;
    reg [1599:0] recomb;
    reg [255:0]  exp_empty;
    reg [255:0]  exp_abc;
    integer cyc;
    integer fails = 0;

    task run_vector;
        input [1599:0] plain_block;
        input [255:0]  expected_digest;
        input [63:0]   label_tag;
        begin
            for (k = 0; k < 25; k = k + 1) begin
                prng = (prng * 64'd6364136223846793005) + 64'd1442695040888963407;
                init_mask[k*64 +: 64] = prng;
            end
            @(negedge clk);
            init_s0 = plain_block ^ init_mask;
            init_s1 = init_mask;
            step_prng_mask();
            start = 1'b1;
            @(posedge clk);
            @(negedge clk);
            start = 1'b0;

            cyc = 0;
            while (!done && cyc < 100) begin
                @(posedge clk);
                #1;
                cyc = cyc + 1;
                if (!done) begin
                    @(negedge clk);
                    step_prng_mask();
                end
            end
            recomb = out_s0 ^ out_s1;
            if (!done || cyc !== 48) begin
                $display("KECCAK_DOM_CORE_COSIM_FAIL: tag=%h expected done in 48 cyc, got done=%b cyc=%0d", label_tag, done, cyc);
                fails = fails + 1;
            end
            if (recomb[255:0] !== expected_digest) begin
                $display("KECCAK_DOM_CORE_COSIM_FAIL: tag=%h got=%064h exp=%064h", label_tag, recomb[255:0], expected_digest);
                fails = fails + 1;
            end
        end
    endtask

    initial begin
        // Little-endian lane words matching NIST FIPS 202 SHA3-256("", "abc")
        exp_empty = {
            64'h4a43_f880_4b0a_d882,
            64'hfa49_3be4_4dff_80f5,
            64'h62d6_61a0_5647_c151,
            64'h66d7_1ebf_f8c6_ffa7
        };
        exp_abc = {
            64'h3215_4311_45e2_bf46,
            64'h5b52_9d3e_6e08_5f85,
            64'hbd90_d36b_2d17_5c04,
            64'hb225_e24f_a75d_983a
        };

        rst_n = 1'b0;
        repeat (3) @(posedge clk);
        rst_n = 1'b1;
        @(posedge clk);

        // Vector 1: SHA3-256("") -> byte[0] = 0x06, byte[135] = 0x80
        block = 1600'd0;
        block[63:0]       = 64'h0000_0000_0000_0006;
        block[16*64 +: 64] = 64'h8000_0000_0000_0000;
        run_vector(block, exp_empty, 64'h0000_0000_0000_0001);

        // Vector 2: SHA3-256("abc") -> byte[0..3] = 61 62 63 06, byte[135] = 0x80
        block = 1600'd0;
        block[63:0]       = 64'h0000_0000_0663_6261;
        block[16*64 +: 64] = 64'h8000_0000_0000_0000;
        run_vector(block, exp_abc, 64'h0000_0000_0000_0002);

        if (fails == 0) begin
            $display("KECCAK_DOM_CORE_COSIM_PASS: 2/2 full 24-round FIPS 202 SHA3-256 vectors bit-exact (48 cycles/perm, 1600-bit 2-share DOM)!");
        end else begin
            $display("KECCAK_DOM_CORE_COSIM_FAIL: %0d failures", fails);
            $finish_and_return(1);
        end
        $finish;
    end
endmodule
