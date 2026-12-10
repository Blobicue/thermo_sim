// Auto-generated Self-Checking IEEE 1364-2001 Co-Simulation Testbench
// Target DUT: sub_landauer_reversible_alu_512_proven (Lanes=8, Width=512 bits)
// Golden Reference: Rust thermo-formal::formal::rtl_cosim (seed=0xcfa3697b5c2c7d8a)
`timescale 1ns/1ps

module tb_sub_landauer_reversible_alu_512;
localparam integer NUM_VECTOR_LANES = 8;
localparam integer VECTOR_WIDTH = 512;

reg clk;
reg rst_n;
integer errors;
integer checks;

    reg [VECTOR_WIDTH-1:0] in_a;
    reg [VECTOR_WIDTH-1:0] in_b;
    reg [VECTOR_WIDTH-1:0] in_c;
    wire [VECTOR_WIDTH-1:0] out_a;
    wire [VECTOR_WIDTH-1:0] out_b;
    wire [VECTOR_WIDTH-1:0] out_c;

    sub_landauer_reversible_alu_512_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (
        .clk(clk),
        .rst_n(rst_n),
        .in_a(in_a),
        .in_b(in_b),
        .in_c(in_c),
        .out_a(out_a),
        .out_b(out_b),
        .out_c(out_c)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    initial begin
        errors = 0;
        checks = 0;
        rst_n = 1'b0;
        in_a = {VECTOR_WIDTH{1'b0}};
        in_b = {VECTOR_WIDTH{1'b0}};
        in_c = {VECTOR_WIDTH{1'b0}};
        #3;
        checks = checks + 1;
        if (out_a !== {VECTOR_WIDTH{1'b0}} || out_b !== {VECTOR_WIDTH{1'b0}} || out_c !== {VECTOR_WIDTH{1'b0}}) begin
            $display("COSIM_FAIL: reset mismatch");
            errors = errors + 1;
        end
        @(negedge clk);
        rst_n = 1'b1;

        // Vector: all_zeros
        in_a = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        in_b = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        in_c = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000 || out_b !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000 || out_c !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [all_zeros]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: all_ones
        in_a = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        in_b = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        in_c = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff || out_b !== 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff || out_c !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [all_ones]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: checkerboard
        in_a = 512'h55555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555;
        in_b = 512'haaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
        in_c = 512'hf0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0f;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h55555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555 || out_b !== 512'haaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa || out_c !== 512'hf0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0ff0f0f0f00f0f0f0f) begin
            $display("COSIM_FAIL [checkerboard]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: msb_lsb_boundary
        in_a = 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        in_b = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001;
        in_c = 512'h0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000 || out_b !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001 || out_c !== 512'h0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef) begin
            $display("COSIM_FAIL [msb_lsb_boundary]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_0
        in_a = 512'h186e66c82696aef2bf858e21fc892621ac412798a4910c508e7a0a22da97ea449e341f40041515368e58e1e785ff910d567778e73b1594c19878736dd9e8fbd5;
        in_b = 512'h251ec24cc6c62c82f8e26ada3c24f80b291391da5ac9d9fbb32fbb33f82e5e2268f15b589560b26939f034e4b0d71a1e412d0086defe01f549f16064c17bc167;
        in_c = 512'h083ffd82ed7e48b36d695492acbc70c2b8d02f0752fb9904e88e7c449195d31ca4da88a8789044a514690d79a60cf583d5e0ed65666d75aac99cb88014dd9d8d;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h186e66c82696aef2bf858e21fc892621ac412798a4910c508e7a0a22da97ea449e341f40041515368e58e1e785ff910d567778e73b1594c19878736dd9e8fbd5 || out_b !== 512'h251ec24cc6c62c82f8e26ada3c24f80b291391da5ac9d9fbb32fbb33f82e5e2268f15b589560b26939f034e4b0d71a1e412d0086defe01f549f16064c17bc167 || out_c !== 512'h0831bfcaebf86431d5e95e9290bc50c390d12e9f527a91546aa476664993991cacea93e87c9054851c392d9d26dbe58f95c5ede37c79756bc1ecd8e4d5b55cc8) begin
            $display("COSIM_FAIL [rand_0]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_0_involution
        in_a = 512'h186e66c82696aef2bf858e21fc892621ac412798a4910c508e7a0a22da97ea449e341f40041515368e58e1e785ff910d567778e73b1594c19878736dd9e8fbd5;
        in_b = 512'h251ec24cc6c62c82f8e26ada3c24f80b291391da5ac9d9fbb32fbb33f82e5e2268f15b589560b26939f034e4b0d71a1e412d0086defe01f549f16064c17bc167;
        in_c = 512'h0831bfcaebf86431d5e95e9290bc50c390d12e9f527a91546aa476664993991cacea93e87c9054851c392d9d26dbe58f95c5ede37c79756bc1ecd8e4d5b55cc8;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h186e66c82696aef2bf858e21fc892621ac412798a4910c508e7a0a22da97ea449e341f40041515368e58e1e785ff910d567778e73b1594c19878736dd9e8fbd5 || out_b !== 512'h251ec24cc6c62c82f8e26ada3c24f80b291391da5ac9d9fbb32fbb33f82e5e2268f15b589560b26939f034e4b0d71a1e412d0086defe01f549f16064c17bc167 || out_c !== 512'h083ffd82ed7e48b36d695492acbc70c2b8d02f0752fb9904e88e7c449195d31ca4da88a8789044a514690d79a60cf583d5e0ed65666d75aac99cb88014dd9d8d) begin
            $display("COSIM_FAIL [rand_0_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_1
        in_a = 512'hc59c2f5267530ad0f32affddc5ea01f9aefe5d549f64cc46609f720e4bb413de87b8e4a59307821113d6f9c614c76eb95441dfbd65c1d4460c20f96f3d9494d9;
        in_b = 512'h7142570705a3720b908bdaaf94575ac175410f5f9485f05261383a78b01646b7a5312743ad929d57b538e9a536c1bcf0eb51152b01b9f2e068617585f9b56b6a;
        in_c = 512'h52163ec9e86ce1eddc49559caf297ebf870508dc1099e99ed470340b92b799da131acdfe65fc43df5423e634ee5dfde0069ececd2fa66c90aabecdd01a8194c9;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'hc59c2f5267530ad0f32affddc5ea01f9aefe5d549f64cc46609f720e4bb413de87b8e4a59307821113d6f9c614c76eb95441dfbd65c1d4460c20f96f3d9494d9 || out_b !== 512'h7142570705a3720b908bdaaf94575ac175410f5f9485f05261383a78b01646b7a5312743ad929d57b538e9a536c1bcf0eb51152b01b9f2e068617585f9b56b6a || out_c !== 512'h131639cbed6fe3ed4c438f112b6b7e7ea3450588849d29dcb468060392a39b4c962ae9ffe4fec3ce45330fb0fa9cd15046dfdbe42e27bcd0a29ebcd523159481) begin
            $display("COSIM_FAIL [rand_1]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_1_involution
        in_a = 512'hc59c2f5267530ad0f32affddc5ea01f9aefe5d549f64cc46609f720e4bb413de87b8e4a59307821113d6f9c614c76eb95441dfbd65c1d4460c20f96f3d9494d9;
        in_b = 512'h7142570705a3720b908bdaaf94575ac175410f5f9485f05261383a78b01646b7a5312743ad929d57b538e9a536c1bcf0eb51152b01b9f2e068617585f9b56b6a;
        in_c = 512'h131639cbed6fe3ed4c438f112b6b7e7ea3450588849d29dcb468060392a39b4c962ae9ffe4fec3ce45330fb0fa9cd15046dfdbe42e27bcd0a29ebcd523159481;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'hc59c2f5267530ad0f32affddc5ea01f9aefe5d549f64cc46609f720e4bb413de87b8e4a59307821113d6f9c614c76eb95441dfbd65c1d4460c20f96f3d9494d9 || out_b !== 512'h7142570705a3720b908bdaaf94575ac175410f5f9485f05261383a78b01646b7a5312743ad929d57b538e9a536c1bcf0eb51152b01b9f2e068617585f9b56b6a || out_c !== 512'h52163ec9e86ce1eddc49559caf297ebf870508dc1099e99ed470340b92b799da131acdfe65fc43df5423e634ee5dfde0069ececd2fa66c90aabecdd01a8194c9) begin
            $display("COSIM_FAIL [rand_1_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_2
        in_a = 512'h8867a20d14122a4e205045402c1892d2ee230f4bc755ffd8356b8e8aa52b71d93af7f42d1725788bcc28ef41dec3e60779c8e3697465de0898320232aaa1cce8;
        in_b = 512'h29fdcddc807a7c9a3ffd2322cf8992b7cf0b18574fa33be94641b576c96dd675b9c13855773479065cc74ca291aa0544f91b2e427fd418b524a481c5ae9cdcb3;
        in_c = 512'h00980083eb0f0d4e2d36cb07a0fe690399ae0c2b6d016b23e17fd27317d984ed98a6ee79c442935bed10e04c12bf50c7ca80b9fbf8cb258b12e97bace3bfb3d5;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h8867a20d14122a4e205045402c1892d2ee230f4bc755ffd8356b8e8aa52b71d93af7f42d1725788bcc28ef41dec3e60779c8e3697465de0898320232aaa1cce8 || out_b !== 512'h29fdcddc807a7c9a3ffd2322cf8992b7cf0b18574fa33be94641b576c96dd675b9c13855773479065cc74ca291aa0544f91b2e427fd418b524a481c5ae9cdcb3 || out_c !== 512'h08fd808feb1d25440d66ca07acf6fb9157ad04682a0050ebe53e567196f0d4bca067de7cd366eb59a110ac4c823d54c3b3889bbb8c8f3d8b12c97bac493f7f75) begin
            $display("COSIM_FAIL [rand_2]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_2_involution
        in_a = 512'h8867a20d14122a4e205045402c1892d2ee230f4bc755ffd8356b8e8aa52b71d93af7f42d1725788bcc28ef41dec3e60779c8e3697465de0898320232aaa1cce8;
        in_b = 512'h29fdcddc807a7c9a3ffd2322cf8992b7cf0b18574fa33be94641b576c96dd675b9c13855773479065cc74ca291aa0544f91b2e427fd418b524a481c5ae9cdcb3;
        in_c = 512'h08fd808feb1d25440d66ca07acf6fb9157ad04682a0050ebe53e567196f0d4bca067de7cd366eb59a110ac4c823d54c3b3889bbb8c8f3d8b12c97bac493f7f75;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h8867a20d14122a4e205045402c1892d2ee230f4bc755ffd8356b8e8aa52b71d93af7f42d1725788bcc28ef41dec3e60779c8e3697465de0898320232aaa1cce8 || out_b !== 512'h29fdcddc807a7c9a3ffd2322cf8992b7cf0b18574fa33be94641b576c96dd675b9c13855773479065cc74ca291aa0544f91b2e427fd418b524a481c5ae9cdcb3 || out_c !== 512'h00980083eb0f0d4e2d36cb07a0fe690399ae0c2b6d016b23e17fd27317d984ed98a6ee79c442935bed10e04c12bf50c7ca80b9fbf8cb258b12e97bace3bfb3d5) begin
            $display("COSIM_FAIL [rand_2_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_3
        in_a = 512'h1f62cf495767c91c544fe5a5688897f6cd0f7951082c251d0fa5137a91e95e3b9f2b7fc4c710705101ac89a7ee44f854b3d65eaefae1c91b209a7d9dd3e06f6d;
        in_b = 512'hae1fce2583aa3cc7102a53fb2cf2d23413b1db170e2005de5f36297226fbd3d9f7123093e12f6e36b96567970605f8b482ac3f41dfb806721e72b757a10178d7;
        in_c = 512'h29f2d32247d3b8a7716eebda27f591635c3cf6218939d7af0c9ab88d31540ce5ac061f51dda2b33db81db939a03cd9a6a1c3e82af0a76fe9d685c0e8932c98ac;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h1f62cf495767c91c544fe5a5688897f6cd0f7951082c251d0fa5137a91e95e3b9f2b7fc4c710705101ac89a7ee44f854b3d65eaefae1c91b209a7d9dd3e06f6d || out_b !== 512'hae1fce2583aa3cc7102a53fb2cf2d23413b1db170e2005de5f36297226fbd3d9f7123093e12f6e36b96567970605f8b482ac3f41dfb806721e72b757a10178d7 || out_c !== 512'h27f01d2344f1b0a36164aa7b0f7503575d3daf308119d2b303beb9ff31bd5efc3b042fd11ca2d32db939b8bea63821b22347f62a2a076ffbd697f5fd122cf0e9) begin
            $display("COSIM_FAIL [rand_3]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_3_involution
        in_a = 512'h1f62cf495767c91c544fe5a5688897f6cd0f7951082c251d0fa5137a91e95e3b9f2b7fc4c710705101ac89a7ee44f854b3d65eaefae1c91b209a7d9dd3e06f6d;
        in_b = 512'hae1fce2583aa3cc7102a53fb2cf2d23413b1db170e2005de5f36297226fbd3d9f7123093e12f6e36b96567970605f8b482ac3f41dfb806721e72b757a10178d7;
        in_c = 512'h27f01d2344f1b0a36164aa7b0f7503575d3daf308119d2b303beb9ff31bd5efc3b042fd11ca2d32db939b8bea63821b22347f62a2a076ffbd697f5fd122cf0e9;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h1f62cf495767c91c544fe5a5688897f6cd0f7951082c251d0fa5137a91e95e3b9f2b7fc4c710705101ac89a7ee44f854b3d65eaefae1c91b209a7d9dd3e06f6d || out_b !== 512'hae1fce2583aa3cc7102a53fb2cf2d23413b1db170e2005de5f36297226fbd3d9f7123093e12f6e36b96567970605f8b482ac3f41dfb806721e72b757a10178d7 || out_c !== 512'h29f2d32247d3b8a7716eebda27f591635c3cf6218939d7af0c9ab88d31540ce5ac061f51dda2b33db81db939a03cd9a6a1c3e82af0a76fe9d685c0e8932c98ac) begin
            $display("COSIM_FAIL [rand_3_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_4
        in_a = 512'h19442143e184dbeb2ad69c55968a5a668e3a72f75caad1aca8477c4cc50664d075d4bcf2036c855bea88d2baf8ff689871c69f80fa6643aed0c09a150c011a29;
        in_b = 512'h5f4c2f4e0f0dab40295cbd22ef40eaadd91957ddc091cf6ebf16d3219a364b92d48f31db2571d715c87bbdbee0f5389165c20d0d692779464fabf180f98ef5ba;
        in_c = 512'hff5ab862947809709ddc8efd898a95a334026eae702f0aad6684aed4829e9d69646a2b80d02d5214e6242f4dc8ebf3b29a6dd92e2d9d70ab7217f4a7782b1941;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h19442143e184dbeb2ad69c55968a5a668e3a72f75caad1aca8477c4cc50664d075d4bcf2036c855bea88d2baf8ff689871c69f80fa6643aed0c09a150c011a29 || out_b !== 512'h5f4c2f4e0f0dab40295cbd22ef40eaadd91957ddc091cf6ebf16d3219a364b92d48f31db2571d715c87bbdbee0f5389165c20d0d692779464fabf180f98ef5ba || out_c !== 512'he61e9920957c8230b58812fd0f8adf87bc1a3c7b30afcb81ce82fed40298ddf930ee1b52d14dd7052e2cbff7281edb22fbafd42e45bb31ad329764a7702b0969) begin
            $display("COSIM_FAIL [rand_4]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_4_involution
        in_a = 512'h19442143e184dbeb2ad69c55968a5a668e3a72f75caad1aca8477c4cc50664d075d4bcf2036c855bea88d2baf8ff689871c69f80fa6643aed0c09a150c011a29;
        in_b = 512'h5f4c2f4e0f0dab40295cbd22ef40eaadd91957ddc091cf6ebf16d3219a364b92d48f31db2571d715c87bbdbee0f5389165c20d0d692779464fabf180f98ef5ba;
        in_c = 512'he61e9920957c8230b58812fd0f8adf87bc1a3c7b30afcb81ce82fed40298ddf930ee1b52d14dd7052e2cbff7281edb22fbafd42e45bb31ad329764a7702b0969;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h19442143e184dbeb2ad69c55968a5a668e3a72f75caad1aca8477c4cc50664d075d4bcf2036c855bea88d2baf8ff689871c69f80fa6643aed0c09a150c011a29 || out_b !== 512'h5f4c2f4e0f0dab40295cbd22ef40eaadd91957ddc091cf6ebf16d3219a364b92d48f31db2571d715c87bbdbee0f5389165c20d0d692779464fabf180f98ef5ba || out_c !== 512'hff5ab862947809709ddc8efd898a95a334026eae702f0aad6684aed4829e9d69646a2b80d02d5214e6242f4dc8ebf3b29a6dd92e2d9d70ab7217f4a7782b1941) begin
            $display("COSIM_FAIL [rand_4_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_5
        in_a = 512'h61a418b18bef980c3e7586a10df83c1ea9dab694303ce6ffa5cfdeccda9dc82992566b639e9c197eef26f0c61241bd3981f077e03038360cdc06df8bfef7e7a0;
        in_b = 512'h7dd85ec3dad350bfba3c5df9e4add1f03c367405cba4bcfea1cf84ab76f3557081df11dfb2e83612f34f1400372727c35d51b7c564e20fab358b50b5f6be95e8;
        in_c = 512'h62b1ea4b8bfb94c09244f2e751e979e606d734ba9528df3190dd0b9a360b2ff9836c5c9618118a713ed8dedeacec95203ab50a528ab2ffa56d7a00b92cdf8e48;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h61a418b18bef980c3e7586a10df83c1ea9dab694303ce6ffa5cfdeccda9dc82992566b639e9c197eef26f0c61241bd3981f077e03038360cdc06df8bfef7e7a0 || out_b !== 512'h7dd85ec3dad350bfba3c5df9e4add1f03c367405cba4bcfea1cf84ab76f3557081df11dfb2e83612f34f1400372727c35d51b7c564e20fab358b50b5f6be95e8 || out_c !== 512'h0331f2ca013884cca870f646554169f62ec500be950c7bcf31128f12649a6fd9033a5dd58a999a63dddecedebeedb0213be53d92aa92f9ad79785038da690be8) begin
            $display("COSIM_FAIL [rand_5]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_5_involution
        in_a = 512'h61a418b18bef980c3e7586a10df83c1ea9dab694303ce6ffa5cfdeccda9dc82992566b639e9c197eef26f0c61241bd3981f077e03038360cdc06df8bfef7e7a0;
        in_b = 512'h7dd85ec3dad350bfba3c5df9e4add1f03c367405cba4bcfea1cf84ab76f3557081df11dfb2e83612f34f1400372727c35d51b7c564e20fab358b50b5f6be95e8;
        in_c = 512'h0331f2ca013884cca870f646554169f62ec500be950c7bcf31128f12649a6fd9033a5dd58a999a63dddecedebeedb0213be53d92aa92f9ad79785038da690be8;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h61a418b18bef980c3e7586a10df83c1ea9dab694303ce6ffa5cfdeccda9dc82992566b639e9c197eef26f0c61241bd3981f077e03038360cdc06df8bfef7e7a0 || out_b !== 512'h7dd85ec3dad350bfba3c5df9e4add1f03c367405cba4bcfea1cf84ab76f3557081df11dfb2e83612f34f1400372727c35d51b7c564e20fab358b50b5f6be95e8 || out_c !== 512'h62b1ea4b8bfb94c09244f2e751e979e606d734ba9528df3190dd0b9a360b2ff9836c5c9618118a713ed8dedeacec95203ab50a528ab2ffa56d7a00b92cdf8e48) begin
            $display("COSIM_FAIL [rand_5_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_6
        in_a = 512'h75cddf3f6167e61c32d561f586f2850ae5d3f127221396d5e9121a0badb2a533483ca47e63badfa318ae92a5a8d18e183507bbd58cc568a79bfddcfe27e8e2c4;
        in_b = 512'habf9a4ce51cc74667fadaaf1d78544d42c3ca5c557ea2c76fc35bf0a9c514e8031b3c9ebaea5fad66afb947671412d8a9d748d0f1019abab1991d53dd4ad1703;
        in_c = 512'h9dfb0b970a1d6770f1dd9e5b79e6411181e5eb43b63a2db57b8e626e10105c6bf6bb880e314b77ec448975b56b30a70b6fb0b7f35443ef26392a21e15f873dc4;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h75cddf3f6167e61c32d561f586f2850ae5d3f127221396d5e9121a0badb2a533483ca47e63badfa318ae92a5a8d18e183507bbd58cc568a79bfddcfe27e8e2c4 || out_b !== 512'habf9a4ce51cc74667fadaaf1d78544d42c3ca5c557ea2c76fc35bf0a9c514e8031b3c9ebaea5fad66afb947671412d8a9d748d0f1019abab1991d53dd4ad1703 || out_c !== 512'hbc328f994b590374c358beaaff664511a5f54a46b43829e1939e78649c00586bf68b086413ebad6e4c23e5914b71ab037ab43ef65442c78520bbf5dd5b2f3fc4) begin
            $display("COSIM_FAIL [rand_6]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_6_involution
        in_a = 512'h75cddf3f6167e61c32d561f586f2850ae5d3f127221396d5e9121a0badb2a533483ca47e63badfa318ae92a5a8d18e183507bbd58cc568a79bfddcfe27e8e2c4;
        in_b = 512'habf9a4ce51cc74667fadaaf1d78544d42c3ca5c557ea2c76fc35bf0a9c514e8031b3c9ebaea5fad66afb947671412d8a9d748d0f1019abab1991d53dd4ad1703;
        in_c = 512'hbc328f994b590374c358beaaff664511a5f54a46b43829e1939e78649c00586bf68b086413ebad6e4c23e5914b71ab037ab43ef65442c78520bbf5dd5b2f3fc4;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h75cddf3f6167e61c32d561f586f2850ae5d3f127221396d5e9121a0badb2a533483ca47e63badfa318ae92a5a8d18e183507bbd58cc568a79bfddcfe27e8e2c4 || out_b !== 512'habf9a4ce51cc74667fadaaf1d78544d42c3ca5c557ea2c76fc35bf0a9c514e8031b3c9ebaea5fad66afb947671412d8a9d748d0f1019abab1991d53dd4ad1703 || out_c !== 512'h9dfb0b970a1d6770f1dd9e5b79e6411181e5eb43b63a2db57b8e626e10105c6bf6bb880e314b77ec448975b56b30a70b6fb0b7f35443ef26392a21e15f873dc4) begin
            $display("COSIM_FAIL [rand_6_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_7
        in_a = 512'he4e4c77b0904679bf4903c21a0b034c5e93adbfe803e0b0f68adfd26ca167c3ec3e1f737c77d04b2b09d61431b08d6b5217cf7b00656a26e4c6d6f2a9613bd54;
        in_b = 512'h0311c80ece14925e27fb0840f18dacdce496e895a2826ce9971dce7ddb265164ecd6961be1a3d9d7631047516c0c8dbd9894f87008f08045cc30c1cbb34cdcf5;
        in_c = 512'h2214a17ef5c44981874e8c64b48c69f7bff8293899059d9bf055b4f9cfd24c4e8cfae7e3f8a47aefe9cb6e57e01ab99e77b70dccd9a3688852e4b336d617888b;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'he4e4c77b0904679bf4903c21a0b034c5e93adbfe803e0b0f68adfd26ca167c3ec3e1f737c77d04b2b09d61431b08d6b5217cf7b00656a26e4c6d6f2a9613bd54 || out_b !== 512'h0311c80ece14925e27fb0840f18dacdce496e895a2826ce9971dce7ddb265164ecd6961be1a3d9d7631047516c0c8dbd9894f87008f08045cc30c1cbb34cdcf5 || out_c !== 512'h22146174fdc04b9ba3de8464140c4d335feae1ac19079592f05878dd05d41c6a4c3a71f039857a7dc9db2f16e8123d2b77a3fdfcd9f3e8cc1ec4f23c441714df) begin
            $display("COSIM_FAIL [rand_7]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_7_involution
        in_a = 512'he4e4c77b0904679bf4903c21a0b034c5e93adbfe803e0b0f68adfd26ca167c3ec3e1f737c77d04b2b09d61431b08d6b5217cf7b00656a26e4c6d6f2a9613bd54;
        in_b = 512'h0311c80ece14925e27fb0840f18dacdce496e895a2826ce9971dce7ddb265164ecd6961be1a3d9d7631047516c0c8dbd9894f87008f08045cc30c1cbb34cdcf5;
        in_c = 512'h22146174fdc04b9ba3de8464140c4d335feae1ac19079592f05878dd05d41c6a4c3a71f039857a7dc9db2f16e8123d2b77a3fdfcd9f3e8cc1ec4f23c441714df;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'he4e4c77b0904679bf4903c21a0b034c5e93adbfe803e0b0f68adfd26ca167c3ec3e1f737c77d04b2b09d61431b08d6b5217cf7b00656a26e4c6d6f2a9613bd54 || out_b !== 512'h0311c80ece14925e27fb0840f18dacdce496e895a2826ce9971dce7ddb265164ecd6961be1a3d9d7631047516c0c8dbd9894f87008f08045cc30c1cbb34cdcf5 || out_c !== 512'h2214a17ef5c44981874e8c64b48c69f7bff8293899059d9bf055b4f9cfd24c4e8cfae7e3f8a47aefe9cb6e57e01ab99e77b70dccd9a3688852e4b336d617888b) begin
            $display("COSIM_FAIL [rand_7_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_8
        in_a = 512'hff6a2659253977f4754005425f7001e2d60b6670aea5c1e247993f26f3841c92908fdd197644a46287318ee24d0d9a93c007668fd0fc6bde81444e00e6a48b9b;
        in_b = 512'h65ed6defbc0fa2e9a4d5016b044d2bb6c734a5e7b9ec76d26ffc8e34eaf0c80350b26070455616595fb80b8b7d82b7b94151d478a3d5172c1e2296927ee7c49a;
        in_c = 512'h674df813e21e47da5f9e3ad98ed1c8ed6aaffbb49176b81dd33a274ac7dc73a94ab6f4ddb1ebd773df545d58a74ad8eea3f185f0d513a8ce504fd80b1877746a;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'hff6a2659253977f4754005425f7001e2d60b6670aea5c1e247993f26f3841c92908fdd197644a46287318ee24d0d9a93c007668fd0fc6bde81444e00e6a48b9b || out_b !== 512'h65ed6defbc0fa2e9a4d5016b044d2bb6c734a5e7b9ec76d26ffc8e34eaf0c80350b26070455616595fb80b8b7d82b7b94151d478a3d5172c1e2296927ee7c49a || out_c !== 512'h0225dc5ac617653a7bde3b9b8a91c94facafdfd439d2f8df94a2296e255c7bab5a34b4cdf5afd333d86457daea4a4a7fe3f0c1f855c7abc2504fde0b7ed3f4f0) begin
            $display("COSIM_FAIL [rand_8]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_8_involution
        in_a = 512'hff6a2659253977f4754005425f7001e2d60b6670aea5c1e247993f26f3841c92908fdd197644a46287318ee24d0d9a93c007668fd0fc6bde81444e00e6a48b9b;
        in_b = 512'h65ed6defbc0fa2e9a4d5016b044d2bb6c734a5e7b9ec76d26ffc8e34eaf0c80350b26070455616595fb80b8b7d82b7b94151d478a3d5172c1e2296927ee7c49a;
        in_c = 512'h0225dc5ac617653a7bde3b9b8a91c94facafdfd439d2f8df94a2296e255c7bab5a34b4cdf5afd333d86457daea4a4a7fe3f0c1f855c7abc2504fde0b7ed3f4f0;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'hff6a2659253977f4754005425f7001e2d60b6670aea5c1e247993f26f3841c92908fdd197644a46287318ee24d0d9a93c007668fd0fc6bde81444e00e6a48b9b || out_b !== 512'h65ed6defbc0fa2e9a4d5016b044d2bb6c734a5e7b9ec76d26ffc8e34eaf0c80350b26070455616595fb80b8b7d82b7b94151d478a3d5172c1e2296927ee7c49a || out_c !== 512'h674df813e21e47da5f9e3ad98ed1c8ed6aaffbb49176b81dd33a274ac7dc73a94ab6f4ddb1ebd773df545d58a74ad8eea3f185f0d513a8ce504fd80b1877746a) begin
            $display("COSIM_FAIL [rand_8_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_9
        in_a = 512'h7f3f03c1e25d1b36fe03b42a74352ea1a25271fe831849d570b251799c383f003e93e6ce817308e75acbc4370bb46c1dfe283f06f298b0210841346659254e7b;
        in_b = 512'h5906d542bc5761c0c34fb74929101c27f477e99c178922923231b08f71b22bc2e40b6a9289aa3a26b6ea663d0c2b8d9638ea321f0032915d05899438ea1a4ea1;
        in_c = 512'ha340a2f6a3b71ad2abc2b2410c9115e1039d3680bc0d9b041407bc03376646ebb1ae9f900fefd9e7df539c31ffdc281db38fccbe8595aacd9c0defa4326055aa;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h7f3f03c1e25d1b36fe03b42a74352ea1a25271fe831849d570b251799c383f003e93e6ce817308e75acbc4370bb46c1dfe283f06f298b0210841346659254e7b || out_b !== 512'h5906d542bc5761c0c34fb74929101c27f477e99c178922923231b08f71b22bc2e40b6a9289aa3a26b6ea663d0c2b8d9638ea321f0032915d05899438ea1a4ea1 || out_c !== 512'hfa46a3b603e21bd269c106492c8119c0a3cf571cbf059b942437ac0a27566deb95adfd128ecdd1c1cd99d804f7fc24098ba7feb885853acc9c0cfb847a601b8b) begin
            $display("COSIM_FAIL [rand_9]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_9_involution
        in_a = 512'h7f3f03c1e25d1b36fe03b42a74352ea1a25271fe831849d570b251799c383f003e93e6ce817308e75acbc4370bb46c1dfe283f06f298b0210841346659254e7b;
        in_b = 512'h5906d542bc5761c0c34fb74929101c27f477e99c178922923231b08f71b22bc2e40b6a9289aa3a26b6ea663d0c2b8d9638ea321f0032915d05899438ea1a4ea1;
        in_c = 512'hfa46a3b603e21bd269c106492c8119c0a3cf571cbf059b942437ac0a27566deb95adfd128ecdd1c1cd99d804f7fc24098ba7feb885853acc9c0cfb847a601b8b;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h7f3f03c1e25d1b36fe03b42a74352ea1a25271fe831849d570b251799c383f003e93e6ce817308e75acbc4370bb46c1dfe283f06f298b0210841346659254e7b || out_b !== 512'h5906d542bc5761c0c34fb74929101c27f477e99c178922923231b08f71b22bc2e40b6a9289aa3a26b6ea663d0c2b8d9638ea321f0032915d05899438ea1a4ea1 || out_c !== 512'ha340a2f6a3b71ad2abc2b2410c9115e1039d3680bc0d9b041407bc03376646ebb1ae9f900fefd9e7df539c31ffdc281db38fccbe8595aacd9c0defa4326055aa) begin
            $display("COSIM_FAIL [rand_9_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_10
        in_a = 512'h2637ec00b785857e8a564bae5542a7dac6d9ebc9a4214f4571a869676fb39b7f9b8c1a4e6a26d6b54051017a0523af3c911505f9bdfb518ac48a2b692b5575c2;
        in_b = 512'h97a74e51c749bee13ca6c8018e3ac217591ca365e854e9377f890d79075119a88b12294ea5171d28d6e5895d7acf68fa070183658e25c31fb8d7de4fcd1eac09;
        in_c = 512'h15bb09acd64518e4d2f2db807dfa86f75d646c3e70f54c9bdf75d631a364e7b58c34b511ea35f3feca3c82d7696a5c23de695496c22ad0dce285faddd13a7ecb;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h2637ec00b785857e8a564bae5542a7dac6d9ebc9a4214f4571a869676fb39b7f9b8c1a4e6a26d6b54051017a0523af3c911505f9bdfb518ac48a2b692b5575c2 || out_b !== 512'h97a74e51c749bee13ca6c8018e3ac217591ca365e854e9377f890d79075119a88b12294ea5171d28d6e5895d7acf68fa070183658e25c31fb8d7de4fcd1eac09 || out_c !== 512'h139c45ac51449c84daf4938079f804e51d7ccf7fd0f5059eaefddf50a475fe9d0734bd5fca33e7de8a7d838f6969741bdf6855f74e0b91d66207f094d82e5acb) begin
            $display("COSIM_FAIL [rand_10]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_10_involution
        in_a = 512'h2637ec00b785857e8a564bae5542a7dac6d9ebc9a4214f4571a869676fb39b7f9b8c1a4e6a26d6b54051017a0523af3c911505f9bdfb518ac48a2b692b5575c2;
        in_b = 512'h97a74e51c749bee13ca6c8018e3ac217591ca365e854e9377f890d79075119a88b12294ea5171d28d6e5895d7acf68fa070183658e25c31fb8d7de4fcd1eac09;
        in_c = 512'h139c45ac51449c84daf4938079f804e51d7ccf7fd0f5059eaefddf50a475fe9d0734bd5fca33e7de8a7d838f6969741bdf6855f74e0b91d66207f094d82e5acb;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'h2637ec00b785857e8a564bae5542a7dac6d9ebc9a4214f4571a869676fb39b7f9b8c1a4e6a26d6b54051017a0523af3c911505f9bdfb518ac48a2b692b5575c2 || out_b !== 512'h97a74e51c749bee13ca6c8018e3ac217591ca365e854e9377f890d79075119a88b12294ea5171d28d6e5895d7acf68fa070183658e25c31fb8d7de4fcd1eac09 || out_c !== 512'h15bb09acd64518e4d2f2db807dfa86f75d646c3e70f54c9bdf75d631a364e7b58c34b511ea35f3feca3c82d7696a5c23de695496c22ad0dce285faddd13a7ecb) begin
            $display("COSIM_FAIL [rand_10_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_11
        in_a = 512'ha92f6b8914bec10664263325f4d9181779111d3d4f5628a5f81e0b66b0124892082941d4976d7c6ebb53cdfdb2692849dd93a8e6589a4bcf4667120e9d0b6828;
        in_b = 512'h2333b7801fe69879e8445c6b2ea8d2485de5a33478396e2cde16697319e3e081b1472b42f3e2ed4329b36be1a6b61af33e62d0e65dcb14fd6613a14fd6a3fb3c;
        in_c = 512'hee0f5584dd2a3f140aebe2f165f19f8fa8dfed8c50c855fcd6b89398ee1626aa2debf1721fe9717e89461f31ff210e9f4108af7ff8b919316b45284fc064aafb;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'ha92f6b8914bec10664263325f4d9181779111d3d4f5628a5f81e0b66b0124892082941d4976d7c6ebb53cdfdb2692849dd93a8e6589a4bcf4667120e9d0b6828 || out_b !== 512'h2333b7801fe69879e8445c6b2ea8d2485de5a33478396e2cde16697319e3e081b1472b42f3e2ed4329b36be1a6b61af33e62d0e65dcb14fd6613a14fd6a3fb3c || out_c !== 512'hcf2c7604c98cbf146aeff2d041798f8ff1deecb818d87dd80eae9afafe14662a2deaf0328c891d3ca05556d05d0106de5d0a2f99a03319fc2d4628415467c2d3) begin
            $display("COSIM_FAIL [rand_11]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_11_involution
        in_a = 512'ha92f6b8914bec10664263325f4d9181779111d3d4f5628a5f81e0b66b0124892082941d4976d7c6ebb53cdfdb2692849dd93a8e6589a4bcf4667120e9d0b6828;
        in_b = 512'h2333b7801fe69879e8445c6b2ea8d2485de5a33478396e2cde16697319e3e081b1472b42f3e2ed4329b36be1a6b61af33e62d0e65dcb14fd6613a14fd6a3fb3c;
        in_c = 512'hcf2c7604c98cbf146aeff2d041798f8ff1deecb818d87dd80eae9afafe14662a2deaf0328c891d3ca05556d05d0106de5d0a2f99a03319fc2d4628415467c2d3;
        @(posedge clk); #1;
        checks = checks + 1;
        if (out_a !== 512'ha92f6b8914bec10664263325f4d9181779111d3d4f5628a5f81e0b66b0124892082941d4976d7c6ebb53cdfdb2692849dd93a8e6589a4bcf4667120e9d0b6828 || out_b !== 512'h2333b7801fe69879e8445c6b2ea8d2485de5a33478396e2cde16697319e3e081b1472b42f3e2ed4329b36be1a6b61af33e62d0e65dcb14fd6613a14fd6a3fb3c || out_c !== 512'hee0f5584dd2a3f140aebe2f165f19f8fa8dfed8c50c855fcd6b89398ee1626aa2debf1721fe9717e89461f31ff210e9f4108af7ff8b919316b45284fc064aafb) begin
            $display("COSIM_FAIL [rand_11_involution]: out_c=%h", out_c);
            errors = errors + 1;
        end
        @(negedge clk);

        if (errors != 0) begin
            $display("COSIM_FAIL: %0d/%0d checks failed for sub_landauer_reversible_alu_512_proven", errors, checks);
        end else begin
            $display("COSIM_PASS: %0d/%0d cycles matched bit-exact for sub_landauer_reversible_alu_512_proven", checks, checks);
        end
        $finish;
    end
endmodule
