// Auto-generated Self-Checking IEEE 1364-2001 Co-Simulation Testbench
// Target DUT: nic_100gbe_packet_classifier_proven (Lanes=8, Width=512 bits)
// Golden Reference: Rust thermo-formal::formal::rtl_cosim (seed=0x6a5f8479e47fcdfa)
`timescale 1ns/1ps

module tb_nic_100gbe_packet_classifier;
localparam integer NUM_VECTOR_LANES = 8;
localparam integer VECTOR_WIDTH = 512;

reg clk;
reg rst_n;
integer errors;
integer checks;

    reg [VECTOR_WIDTH-1:0] header_bits;
    reg [VECTOR_WIDTH-1:0] rule_mask;
    wire match_hit;
    wire [VECTOR_WIDTH-1:0] out_vector;

    nic_100gbe_packet_classifier_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (
        .clk(clk),
        .rst_n(rst_n),
        .header_bits(header_bits),
        .rule_mask(rule_mask),
        .match_hit(match_hit),
        .out_vector(out_vector)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    initial begin
        errors = 0;
        checks = 0;
        rst_n = 1'b0;
        header_bits = {VECTOR_WIDTH{1'b0}};
        rule_mask = {VECTOR_WIDTH{1'b0}};
        #3;
        checks = checks + 1;
        if (match_hit !== 1'b0 || out_vector !== {VECTOR_WIDTH{1'b0}}) begin
            $display("COSIM_FAIL: reset mismatch");
            errors = errors + 1;
        end
        @(negedge clk);
        rst_n = 1'b1;

        // Vector: all_zeros
        header_bits = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        rule_mask = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b0 || out_vector !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [all_zeros]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: all_ones
        header_bits = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        rule_mask = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff) begin
            $display("COSIM_FAIL [all_ones]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: checkerboard
        header_bits = 512'h55555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555;
        rule_mask = 512'haaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b0 || out_vector !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [checkerboard]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: msb_lsb_boundary
        header_bits = 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        rule_mask = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b0 || out_vector !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [msb_lsb_boundary]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_0
        header_bits = 512'h9c8731f7d31e8f74d6668d1a84026c394e55a3e3dfce94e8f0a57da4ce139351b77d278afeddf2d1d890914712617ba7d54c58e2d99dcc967e52e2569120f2be;
        rule_mask = 512'h20e7c9f23cf41a12ab10b370f7af1091e6d66da08b72ff22a6f85ef0cbb05ad12da589c53c0a2964da77bbcba7d346e85595660e4c5ebf80f3d3b6e1e5194bbb;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h008701f210140a108200811084020011465421a08b429420a0a05ca0ca101251252501803c082040d8109143024142a055044002481c8c807252a240810042ba) begin
            $display("COSIM_FAIL [rand_0]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_1
        header_bits = 512'h03cdeeb40fdc879b55773e10fc904f9cfdadc7b2153b1fcb9a176ef822108b96720aa1561a16b47e529d6ee7e7b73ac2e9190c82b3a86b199cd46e5e7b0be96d;
        rule_mask = 512'heda62ab0c1c375521561da9771c990cd15cf3eacfa86b3b99e51aaa7e8807732d3b55a8a937c051797b7dfbe4b376e7d795cfbd4692d30fcd3baec2188b02f3c;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h01842ab001c0051215611a107080008c158d06a0100213899a112aa020000312520000021214041612954ea643372a40691808802128201890906c000800292c) begin
            $display("COSIM_FAIL [rand_1]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_2
        header_bits = 512'h3cab451b036f18c2c1fe09a40ada1ccb68c6c1e25fa80a866fe418b96a0cf00fc6cf1c9405e23c8d52e26b04c0dc2f3e2b4a617d52c0c1fc4387bd606b524a3b;
        rule_mask = 512'h90e7bc641e071efda251d0ae4c9d0a62d0906f9dc7182832da53e89a61ccf6e9cc1f71ee6f57529c59ecb3f8e1f5ac6089104b9bebb379d95290d906a3a1583e;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h10a30400020718c0805000a40898084240804180470808024a400898600cf009c40f10840542108c50e02300c0d42c2009004119428041d8428099002300483a) begin
            $display("COSIM_FAIL [rand_2]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_3
        header_bits = 512'hb639e37d4f7a36a97784c46d45dee22c7e96e16f6b691d25f2997a506548abba02b5a4cce03db1c566e85332adbd071416892f1bc16e8fdc41655ca78aca7c36;
        rule_mask = 512'hfa7c3cf32fa6be1666f5475c29905eb7ef93a86c2b42a93dd0d6d742163a940e0e585cf9dc053cffaaf3d75b356feaf85e182fdf168c75c63aa2d9d999c24499;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'hb23820710f2236006684444c019042246e92a06c2b400925d09052400408800a021004c8c00530c522e05312252d021016082f1b000c05c40020588188c24410) begin
            $display("COSIM_FAIL [rand_3]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_4
        header_bits = 512'hf6c82aff278be9501d1ad72e5fab9dd048b9c7a1785dab818b2b0da4c77c6c81c78398709abdd8b4ee7810220d09236f3ac2d1703ce72eeeec9d59e8cd4366d5;
        rule_mask = 512'h5a20f289e40ebb3d36857dba327fa2193c4c9630cec4b0f96e5d3e979ca0fd460e5282e73b7fb3d9cd4e96099f1272c70d00e765e3a66ef5860360b48b1c5f1a;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h52002289240aa9101400552a122b8010080886204844a0810a090c8484206c00060280601a3d9090cc4810000d0022470800c16020a62ee4840140a089004610) begin
            $display("COSIM_FAIL [rand_4]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_5
        header_bits = 512'hcc1510f2e638f408a35f379aead9a6d38f2bfcc82a2b4fbb5baa6a0b7668bfc13223f44738d01a3b7c18f1da69f147e8943a648a5dba89634bbe22ec33956975;
        rule_mask = 512'h259e18eb198530fafbaf702744838bf174ca83066085e1c16c9211478650522fcf4f8235c32d121a4f51c318463679409f1a52dcc11d5f7dc0dde08c6bafc40c;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h041410e200003008a30f3002408182d1040a8000200141814882000306401201020380050000121a4c10c11840304140941a408841180961409c208c23854004) begin
            $display("COSIM_FAIL [rand_5]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_6
        header_bits = 512'hdbe2836519fa7161b7f14dbd26fb62290237d23e82f65f8f8cfa64e4479d86fbd4b9f92ab20ceef566701f58f7f9f0b995811381ba83aadac1daea8bfca4590e;
        rule_mask = 512'h7cf384b8223343701c278097df2eb9472d5d521c9b10956f909e9fcadc0360945467753a6b931ea2ccfcad08a979fe704a17e28fbfe4450081366039201efbd1;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h58e280200032416014210095062a20010015521c8210150f809a04c0440100905421712a22000ea044700d08a179f03000010281ba8000008112600920045900) begin
            $display("COSIM_FAIL [rand_6]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_7
        header_bits = 512'h9bcca62f8e79f8db9c313dd7aef8465ac16c0aa55e25998b7c4b8e970f4df54eb05bed86bb99e06cea9c09a76c1d665ad20581b13904e339a5496cebf44d4d6b;
        rule_mask = 512'hb3f10ad1520cb8104a69456a81cf2f6f2b17832459b9daa119bfed3f2694471130d14f24d637b913fd1ba723147ba35366a5898bd15bd774453fa9f97f609178;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h93c002010208b8100821054280c8064a0104022458219881180b8c170604450030514d049211a000e818012304192252420581811100c330050928e974400168) begin
            $display("COSIM_FAIL [rand_7]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_8
        header_bits = 512'hde81f4e0dde81f0f0eb895292bf2f7f28006c71c33fb28e171e413da53f59dd5bbe8048d3346a227827ab91ffdcdd6d509b0623b9ee51fb0d1e1348012b2f795;
        rule_mask = 512'h19ce6534a39b498e330a78b61fe204da1d263af86a4c8dee6ab0cb379ea4852ba6360cfcee21b354f867179527c8d901a0d09ff7d9bc3f172b0529b69d5089f3;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h188064208188090e020810200be204d200060218224808e060a0031212a48501a220048c2200a2048062111525c8d0010090023398a41f100101208010108191) begin
            $display("COSIM_FAIL [rand_8]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_9
        header_bits = 512'h508ef8866ef40d0ca0eb87814e7da2c6872310d0f574cb69559e7b487604301a4fe875526ce4812ed64d40c9e1ff99079b241478f7ae9cbc9a19f2c2e6932093;
        rule_mask = 512'hdf2e2ee0311b246076c70e275747243c04a7eb156c480f6f97b354d8530998f003f51e26b09106a3f915af9133cc884728151c3821d396d37c7b5227a24851cd;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h500e28802010040020c30601464520040423001064400b69159250485200101003e0140220800022d005008121cc8807080414382182949018195202a2000081) begin
            $display("COSIM_FAIL [rand_9]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_10
        header_bits = 512'h19eae7145de387340e8c93a15bf1725b17548398eed892262ceead7e08cbd2b38574ed3624787a826af7c0836214280bf07f5f4ec1541d4c2d279c0d697f155c;
        rule_mask = 512'hdb46335f0c4e5846a68b10823209915e38e87d82a12486e0cd0e22a7b6e4da4b30b95db921f80442caf2fa9a2ba4f9895f5e0eeac3bae6ab7040b7814d2fcbc7;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h194223140c420004068810801201105a10400180a00082200c0e202600c0d20300304d30207800024af2c08222042809505e0e4ac110040820009401492f0144) begin
            $display("COSIM_FAIL [rand_10]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_11
        header_bits = 512'h880d6e3090ca319743baf637a1a5427c03a577d4bbb055f3759c6d4fa4d14a8d998c354e7c5152ea53cd3413e45705ed25fa42729d8fb1d94e9342b63f1f80ec;
        rule_mask = 512'hf2f441180e5abd18ccd347ea7aa4d70e675643cb6207d5aa655ae816fe51d95bdcfe958fb3b614fee146115615fefcc687ec474f0d9e853e8b7c48797f9659c9;
        @(posedge clk); #1;
        checks = checks + 1;
        if (match_hit !== 1'b1 || out_vector !== 512'h80044010004a31104092462220a4420c030443c0220055a265186806a4514809988c150e301010ea41441012045604c405e842420d8e81180a1040303f1600c8) begin
            $display("COSIM_FAIL [rand_11]: hit=%b out=%h", match_hit, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        if (errors != 0) begin
            $display("COSIM_FAIL: %0d/%0d checks failed for nic_100gbe_packet_classifier_proven", errors, checks);
        end else begin
            $display("COSIM_PASS: %0d/%0d cycles matched bit-exact for nic_100gbe_packet_classifier_proven", checks, checks);
        end
        $finish;
    end
endmodule
