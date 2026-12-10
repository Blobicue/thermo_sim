// Auto-generated Self-Checking IEEE 1364-2001 Co-Simulation Testbench
// Target DUT: aether_stream_predictor_512_proven (Lanes=8, Width=512 bits)
// Golden Reference: Rust thermo-formal::formal::rtl_cosim (seed=0xee4fdd2a2fde5ccd)
`timescale 1ns/1ps

module tb_aether_stream_predictor_512;
localparam integer NUM_VECTOR_LANES = 8;
localparam integer VECTOR_WIDTH = 512;

reg clk;
reg rst_n;
integer errors;
integer checks;

    reg valid_in;
    reg [VECTOR_WIDTH-1:0] in_a;
    reg [VECTOR_WIDTH-1:0] in_b;
    wire valid_out;
    wire [VECTOR_WIDTH-1:0] out_vector;

    aether_stream_predictor_512_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (
        .clk(clk),
        .rst_n(rst_n),
        .valid_in(valid_in),
        .in_a(in_a),
        .in_b(in_b),
        .valid_out(valid_out),
        .out_vector(out_vector)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    initial begin
        errors = 0;
        checks = 0;
        rst_n = 1'b0;
        valid_in = 1'b0;
        in_a = {VECTOR_WIDTH{1'b0}};
        in_b = {VECTOR_WIDTH{1'b0}};
        #3;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== {VECTOR_WIDTH{1'b0}}) begin
            $display("COSIM_FAIL: reset mismatch");
            errors = errors + 1;
        end
        @(negedge clk);
        rst_n = 1'b1;

        // Vector: all_zeros
        valid_in = 1'b0;
        in_a = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        in_b = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [all_zeros]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: all_ones
        valid_in = 1'b1;
        in_a = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        in_b = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff) begin
            $display("COSIM_FAIL [all_ones]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: checkerboard
        valid_in = 1'b1;
        in_a = 512'h55555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555;
        in_b = 512'haaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff) begin
            $display("COSIM_FAIL [checkerboard]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: msb_lsb_boundary
        valid_in = 1'b1;
        in_a = 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        in_b = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001) begin
            $display("COSIM_FAIL [msb_lsb_boundary]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_0
        valid_in = 1'b1;
        in_a = 512'ha136bddc0d6357a8ccd6c9c1989926ad26ded589250838305d138f6ef169e05d9f18a95cb6d22a67b6fcd3cde250fc4c1e68301f6594af63fdd04d3dfb5c96fa;
        in_b = 512'hb60e82f732490795e786b038dcddcd76285465e5cea2f4da906c2b6e396aebabcf06e4428f4f7a0103f5619e37de26111d8873f4a7664e670fc1f6f5b53f4e6b;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hb73ebfff3f6b57bdefd6f9f9dcddefff2edef5edefaafcfadd7faf6ef96bebffdf1eed5ebfdf7a67b7fdf3dff7defe5d1fe873ffe7f6ef67ffd1fffdff7fdefb) begin
            $display("COSIM_FAIL [rand_0]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_1
        valid_in = 1'b0;
        in_a = 512'hdc7f3dfd8f33bcc6d504a6782a76d18a522b140865504db5350dce98aa11f5b57c0eea600a0d9b507f9b9c8d7d2e27caa2e200d67cc3510350d991a4df490a1e;
        in_b = 512'h359219030e09e4d7714b3901941840a0c3470c6ce70b90f169ff82a2f649a080449dc0734025e62d7cac2700b4b2058d8c94b3302bef41f6d08fc5598d0c27c2;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'hfdff3dff8f3bfcd7f54fbf79be7ed1aad36f1c6ce75bddf57dffcebafe59f5b57c9fea734a2dff7d7fbfbf8dfdbe27cfaef6b3f67fef51f7d0dfd5fddf4d2fde) begin
            $display("COSIM_FAIL [rand_1]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_2
        valid_in = 1'b1;
        in_a = 512'haf76a0bbb39a47fbfd417c7732b9bcd918b630bf2af82e83bbb2d9e36dc208697327432c691a8cb181576e482f25fb5910965d76b15a28f19a6d3294a4bc70a6;
        in_b = 512'he95e2aee3927d794e4e13cdd19dfb8cf66b2cbddba3bc320c6db6ea64166e865a574d0e6053680f54750903396a943e8aca822691af2cb581a969598b7f3385c;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hef7eaaffbbbfd7fffde17cff3bffbcdf7eb6fbffbafbefa3fffbffe76de6e86df777d3ee6d3e8cf5c757fe7bbfadfbf9bcbe7f7fbbfaebf99affb79cb7ff78fe) begin
            $display("COSIM_FAIL [rand_2]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_3
        valid_in = 1'b0;
        in_a = 512'h30be7df777cebfcdd977effa2d0cd57187005c64e81c2daea1aee5683cf7eb239fbe36587a078cfcd79cf2b2e69f437409f431791488a63d037674dc9206f846;
        in_b = 512'h1d5af95a9cdcdc2268108f12005d1528f1dc7855e901fb620dcd0055cba7aad78d7e4816e306e12e41a487e5cdf6492b5d666b776bb68674cf3edb0d77a01c4e;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'h3dfefdffffdeffeff977effa2d5dd579f7dc7c75e91dffeeadefe57dfff7ebf79ffe7e5efb07edfed7bcf7f7efff4b7f5df67b7f7fbea67dcf7effddf7a6fc4e) begin
            $display("COSIM_FAIL [rand_3]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_4
        valid_in = 1'b1;
        in_a = 512'hb2f8f9532163b94e202bcfd794cb012820a1a340f5e051209a1b67cf934cb9048d1d453660fcdbc24df62a1d0a029f722c035034e139130401e5b4bcebd25e2d;
        in_b = 512'h573c3d4f74602597bd8208b22bf778fc82769d4475101f716630ecce993ac3109ca314bce7fba95b3c11fbd8c3165834bd2ea758713155e96424a2abec72a2cd;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hf7fcfd5f7563bddfbdabcff7bfff79fca2f7bf44f5f05f71fe3befcf9b7efb149dbf55bee7fffbdb7df7fbddcb16df76bd2ff77cf13957ed65e5b6bfeff2feed) begin
            $display("COSIM_FAIL [rand_4]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_5
        valid_in = 1'b0;
        in_a = 512'hce8c2f5fe4e3632b21cc2a9e8db70db4d1cba380897764873dd8794bde37d9e13eb43ac2c236548adb5fab2387b9adf365cdba96efd13e59cbbdf0cd3c5a6267;
        in_b = 512'he8f68953a97244bf73aa7adb9d81361cf6f4ae4a9ef79b4710a7234bf7ec7cf0edd8942acac2608d6655b62b570c0964cc011bd5930d19a060beec156fd9df1a;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'heefeaf5fedf367bf73ee7adf9db73fbcf7ffafca9ff7ffc73dff7b4bfffffdf1fffcbeeacaf6748fff5fbf2bd7bdadf7edcdbbd7ffdd3ff9ebbffcdd7fdbff7f) begin
            $display("COSIM_FAIL [rand_5]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_6
        valid_in = 1'b1;
        in_a = 512'h9412a86fc727df361e5a4fe5072ba4140437ea6d38070dddf9c44c0ce85025e539c3f08623e73e4dc611dda74e9c845e3568a1fb77a19db870831ccdc960b1e9;
        in_b = 512'h5c071b0c75e2195e327d9115583ab3b01131dfd74ec77b7f3c9ae1b9bfe83930b03371520f494e0a7ebbce3ff2cb5ef85e8f3a9d45a1e495b22e15fee2d43d77;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hdc17bb6ff7e7df7e3e7fdff55f3bb7b41537ffff7ec77ffffddeedbdfff83df5b9f3f1d62fef7e4ffebbdfbffedfdefe7fefbbff77a1fdbdf2af1dffebf4bdff) begin
            $display("COSIM_FAIL [rand_6]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_7
        valid_in = 1'b0;
        in_a = 512'h514756a6720257b41168af3bb99fcc559f82f2b0a2d2ab5419301931b7b543aa653011fef2378b6046747528838b7a4c3adb08300715f6c50a78793da1c9a8b0;
        in_b = 512'hb2acf9862d53517b66c5e99e5638ce04f315236b8ffcca0af371c8114cff99d75555d057554ff419467d72f03368c77ad250bcfa17aaf7db35b410fb936e81cc;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'hf3efffa67f5357ff77edefbfffbfce55ff97f3fbaffeeb5efb71d931ffffdbff7575d1fff77fff79467d77f8b3ebff7efadbbcfa17bff7df3ffc79ffb3efa9fc) begin
            $display("COSIM_FAIL [rand_7]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_8
        valid_in = 1'b1;
        in_a = 512'hce9b13c6e4407fc6910cb0db399ef4ffa2e242015c21aec100cc06b51299addf8e18eabec2e5def931b45c529cf62d34154cc293a30d64e1e56cfa5a92669fe2;
        in_b = 512'h7ac81e61389b78b28cf8ad97f5b2108b108c04ab6609a7cf8fe5bd70e35f0278cd2a6f70c7acd62aac931176757867a413c62bef563872accc9272bbdb533f0b;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hfedb1fe7fcdb7ff69dfcbddffdbef4ffb2ee46ab7e29afcf8fedbff5f3dfafffcf3aeffec7eddefbbdb75d76fdfe6fb417ceebfff73d76ededfefafbdb77bfeb) begin
            $display("COSIM_FAIL [rand_8]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_9
        valid_in = 1'b0;
        in_a = 512'hf343b50be8456841191d6bcd851cef22aef7eb7f564a658b3746a80ca1c73114f4dc33c478395f23ff6230015972f1f19dff7453a54d00822d6a915e0db08c8f;
        in_b = 512'hc881044a1e4c4c63ac1866da084c525d7b2cdd4cc19ffd41b23a029d01d8a8dead9a20fc81e021bef0b306445b641fdded6845e24cb00aa55faf527b4de3d930;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'hfbc3b54bfe4d6c63bd1d6fdf8d5cff7fffffff7fd7dffdcbb77eaa9da1dfb9defdde33fcf9f97fbffff336455b76fffdfdff75f3edfd0aa77fefd37f4df3ddbf) begin
            $display("COSIM_FAIL [rand_9]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_10
        valid_in = 1'b1;
        in_a = 512'h652f60f33de4aa01fbdbc3caa23e0fd355652d9056c7889846b8429ffb29b025bd2f4edfe28d21244e9f69666973658787d9fefdca809c94a1935b61fdafbcee;
        in_b = 512'hd9a51f8fb1451d8985145e7dbd99370b32f7e4f7e2e2686e1ce7af0e31276b66bd3425def70539a43a2a4dff2dcb25dc4741b15163943d5dcc328cadfe6d6893;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b1 || out_vector !== 512'hfdaf7fffbde5bf89ffdfdfffbfbf3fdb77f7edf7f6e7e8fe5effef9ffb2ffb67bd3f6fdff78d39a47ebf6dff6dfb65dfc7d9fffdeb94bdddedb3dfedffeffcff) begin
            $display("COSIM_FAIL [rand_10]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_11
        valid_in = 1'b0;
        in_a = 512'hf1c426e8f700085bf95839216e2df4e8d49be6a9fafcd827aaf5d78e9b54422d56a8a76d7144be8a8715a920ebf7b4e65936b7f51ccf55657561c2d311ab3441;
        in_b = 512'h1b46d4c5417217be4ace9b58c3f9535f539bb420942bf36f5c4bf4bdf877fc53073a7a2694b6c4ae0199dea66c4e6fa3aaf4292702feb57224165312a2221647;
        @(posedge clk); #1;
        checks = checks + 1;
        if (valid_out !== 1'b0 || out_vector !== 512'hfbc6f6edf7721ffffbdebb79effdf7ffd79bf6a9fefffb6ffefff7bffb77fe7f57baff6ff5f6feae879dffa6efffffe7fbf6bff71efff5777577d3d3b3ab3647) begin
            $display("COSIM_FAIL [rand_11]: valid_out=%b out=%h", valid_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        if (errors != 0) begin
            $display("COSIM_FAIL: %0d/%0d checks failed for aether_stream_predictor_512_proven", errors, checks);
        end else begin
            $display("COSIM_PASS: %0d/%0d cycles matched bit-exact for aether_stream_predictor_512_proven", checks, checks);
        end
        $finish;
    end
endmodule
