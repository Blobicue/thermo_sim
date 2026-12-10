// Auto-generated Self-Checking IEEE 1364-2001 Co-Simulation Testbench
// Target DUT: cluster_cxl_mesh_crossbar_16s_proven (Lanes=8, Width=512 bits)
// Golden Reference: Rust thermo-formal::formal::rtl_cosim (seed=0x75dfc22beb5d376e)
`timescale 1ns/1ps

module tb_cluster_cxl_mesh_crossbar_16s;
localparam integer NUM_VECTOR_LANES = 8;
localparam integer VECTOR_WIDTH = 512;

reg clk;
reg rst_n;
integer errors;
integer checks;

    reg [VECTOR_WIDTH-1:0] flit_a;
    reg [VECTOR_WIDTH-1:0] flit_b;
    wire parity_out;
    wire [VECTOR_WIDTH-1:0] out_vector;

    cluster_cxl_mesh_crossbar_16s_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (
        .clk(clk),
        .rst_n(rst_n),
        .flit_a(flit_a),
        .flit_b(flit_b),
        .parity_out(parity_out),
        .out_vector(out_vector)
    );

    initial clk = 1'b0;
    always #5 clk = ~clk;

    initial begin
        errors = 0;
        checks = 0;
        rst_n = 1'b0;
        flit_a = {VECTOR_WIDTH{1'b0}};
        flit_b = {VECTOR_WIDTH{1'b0}};
        #3;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== {VECTOR_WIDTH{1'b0}}) begin
            $display("COSIM_FAIL: reset mismatch");
            errors = errors + 1;
        end
        @(negedge clk);
        rst_n = 1'b1;

        // Vector: all_zeros
        flit_a = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        flit_b = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [all_zeros]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: all_ones
        flit_a = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        flit_b = 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000) begin
            $display("COSIM_FAIL [all_ones]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: checkerboard
        flit_a = 512'h55555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555555;
        flit_b = 512'haaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'hffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff) begin
            $display("COSIM_FAIL [checkerboard]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: msb_lsb_boundary
        flit_a = 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000;
        flit_b = 512'h00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h80000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001) begin
            $display("COSIM_FAIL [msb_lsb_boundary]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_0
        flit_a = 512'ha62f902982d2b8a1936fd132132ad941a3c5fd351b46722ff3d093f9d3d234d57cc2d04b69f7d29b3829a12c1049e6e20a53429e2496b92ccff58bd142120edf;
        flit_b = 512'h2a0af91285f4dad4e34eb9bd1e344576f5a385bc468b9bdd3cd6f5b23305654902cb79a876f09d22c1f15fc6b9178f32d505fc90d00fbea5e3f798790c29f42d;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b1 || out_vector !== 512'h8c25693b072662757021688f0d1e9c37566678895dcde9f2cf06664be0d7519c7e09a9e31f074fb9f9d8feeaa95e69d0df56be0ef49907892c0213a84e3bfaf2) begin
            $display("COSIM_FAIL [rand_0]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_1
        flit_a = 512'hc5f5a6debc5c40e7d9140ddb4823ada0eb4b5a1b91fd07aca15f6e83d136b703c3871dc87b93d963549131d2489c03a7d21c31eff386c9753763166c884aa475;
        flit_b = 512'he0e15d103edf8e7272e0b05cac19d96042c48109799609f5e1c7b934cb1d5989846dad2618c41dea0fd8f41d1912f5c82cb456c54f12365cea471229a978a5d8;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h2514fbce8283ce95abf4bd87e43a74c0a98fdb12e86b0e594098d7b71a2bee8a47eab0ee6357c4895b49c5cf518ef66ffea8672abc94ff29dd240445213201ad) begin
            $display("COSIM_FAIL [rand_1]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_2
        flit_a = 512'h27314b2705134290d2fda06f407ff03596e4c9e4eddbee79ba01c015f709484107d6f3afa75976556a502bc7201a05a7a7c94c34d88fd63daf05c77ffe72d701;
        flit_b = 512'h53dda207e382a23eff042590ac17a0ab31b16e7df926dd66a86eb8a5f4aef349afae4e531f1cc1f2899c1706a37a8d9f38b7731563b5229e992c856cf53b610f;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h74ece920e691e0ae2df985ffec68509ea755a79914fd331f126f78b003a7bb08a878bdfcb845b7a7e3cc3cc1836088389f7e3f21bb3af4a3362942130b49b60e) begin
            $display("COSIM_FAIL [rand_2]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_3
        flit_a = 512'h267098aba460fd5f09ed906befb8a2a74a4c7abba07f75ffe070c49021e53b28c85208f7943bb4b34fd7daec0ed0278ee750d16dc860788513ba69847e9500ce;
        flit_b = 512'hc52486c956cc0f3e0a708df598f2d46b852e6ff66a349658599d02cdbc11a2d0fcf074af854a9500c1c53bf442132e1317e901abae62567c6b9150992d29f5ce;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'he3541e62f2acf261039d1d9e774a76cccf62154dca4be3a7b9edc65d9df499f834a27c58117121b38e12e1184cc3099df0b9d0c666022ef9782b391d53bcf500) begin
            $display("COSIM_FAIL [rand_3]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_4
        flit_a = 512'h464662949747e8b208fd54390524829c6a9563562dd3880642c7c85c3106b65add69b8483eeda9de720898a3d4f2fa7304d9936560cca7bc045756dc38834cb1;
        flit_b = 512'ha9cfcc49cb798bf909f0c5897ca34a7e8fc03a8659a83f00ab8f291a1324f09c42a403f18d1e7e74c4011029f3c699d2bea3e412b6fbfc7c25b3da970c81053d;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'hef89aedd5c3e634b010d91b07987c8e2e55559d0747bb706e948e146222246c69fcdbbb9b3f3d7aab609888a273463a1ba7a7777d6375bc021e48c4b3402498c) begin
            $display("COSIM_FAIL [rand_4]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_5
        flit_a = 512'h48e5c7f44dbd981795c55fb33b2d54c1752e6237daf185bfdddfa26cf93d203c71eacb3570d0d74dcb6a383ef550101c799fa2f28848273511fa5ecb34bcd54d;
        flit_b = 512'h1ea7822ec0fe4a8ce1d9c81bfa16f8cf70beebee6d0de7ff1d81aee6e3f684f5c8f3801979e47b70183dc46e30719d04d6905162d7f0cf174478ae7b22c2008b;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b1 || out_vector !== 512'h564245da8d43d29b741c97a8c13bac0e059089d9b7fc6240c05e0c8a1acba4c9b9194b2c0934ac3dd357fc50c5218d18af0ff3905fb8e8225582f0b0167ed5c6) begin
            $display("COSIM_FAIL [rand_5]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_6
        flit_a = 512'h6267d69aab9cb820477fba97464d766a961259a2c8477fcd7776c97d9e9fb31d588a7d233f0c65bdd9ae6212d99ce057d5fa8cd6529cadeaf29353ed77d75235;
        flit_b = 512'hedcf1e7c686339b60093cbf2aa4e86db0776602a1d306b56c88b0bf632fd21b8521b1d60124dcd1a917c9c1afc561bfddf8e70947828426e4a78e5b4deddaa61;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h8fa8c8e6c3ff819647ec7165ec03f0b191643988d577149bbffdc28bac6292a50a9160432d41a8a748d2fe0825cafbaa0a74fc422ab4ef84b8ebb659a90af854) begin
            $display("COSIM_FAIL [rand_6]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_7
        flit_a = 512'h5582f28613d1e3afe92d062c0cece77698a7d649bfa1f446e43459cf393877bbe33a3ccff3691ba7d0bfec6ea2fe9cb855b322e6f5999af825f2ee09999e8f3a;
        flit_b = 512'h0f62d61d6aafee76c34d177aeb320a5b9d2eed2fcc032d1d76910f1b35eb9e2aa71c5e5f7ffb350b5bbdf3d5193c476f2c0f03f4feddd86839fc6b2231f0a5e2;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h5ae0249b797e0dd92a601156e7deed2d05893b6673a2d95b92a556d40cd3e991442662908c922eac8b021fbbbbc2dbd779bc21120b4442901c0e852ba86e2ad8) begin
            $display("COSIM_FAIL [rand_7]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_8
        flit_a = 512'hb139562519f61c7338c75644844ce5a61695733d6da559c255d51cdd299070c065c0382a8536de1ea01e805a13a12b9cb1714ec4770d3d31d9168c822883b49e;
        flit_b = 512'hf50f7685d9fca7e7a6109c80fdc63409d354698e984ffa615e9ee476d8b13bbef8121f6ad0f591b71a4da2fbd9e2fdd6b7cf67d42c929de1315d24b77ed82f24;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'h443620a0c00abb949ed7cac4798ad1afc5c11ab3f5eaa3a30b4bf8abf1214b7e9dd2274055c34fa9ba5322a1ca43d64a06be29105b9fa0d0e84ba835565b9bba) begin
            $display("COSIM_FAIL [rand_8]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_9
        flit_a = 512'hdc2023aa80cbbc42259274c38109cb609e76e9cf4b03560b608f18915e8763b3f097ed023e9adf794e9c59db4cd8272098168e75d12d0b8fa619bfaeb420f67a;
        flit_b = 512'h2f1dcf3a0d61a1de6d194bf69ca40c50639896f7cb0566d141e29ea260376037d7f408364a081e5ed2684ad3db2d7959cbfdbd1079c98224083f87ab5b90cad5;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b1 || out_vector !== 512'hf33dec908daa1d9c488b3f351dadc730fdee7f38800630da216d86333eb003842763e5347492c1279cf4130897f55e7953eb3365a8e489abae263805efb03caf) begin
            $display("COSIM_FAIL [rand_9]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_10
        flit_a = 512'h0b142c80ec795e349ce0c4e3e009bcc9b809b6ab4d0a33a63097a22efadc3feb5b66007deea575086f179d21614b5b4eeaa3b1ca089d842b454991f7576345f3;
        flit_b = 512'h68b8537edcc44158fd65e8360b4b85f5c19e6c61affb0a20981b0e5bd144845f0e166800530d1cb8158f1d26cfa56869ad37a848fa88ecb244c95a851b96d1c5;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b1 || out_vector !== 512'h63ac7ffe30bd1f6c61852cd5eb42393c7997dacae2f13986a88cac752b98bbb45570687dbda869b07a988007aeee332747941982f21568990180cb724cf59436) begin
            $display("COSIM_FAIL [rand_10]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        // Vector: rand_11
        flit_a = 512'h69baea6384440b48707c8632d8a73ef3b848ecc97a487c5cbcb5d7332dce4e5de1ba6f9f150bb7e98bf57c3980e6a9005d9ac05cd4cc6e7dab0c9f76c6e94990;
        flit_b = 512'haff1999dc6c0f7bfada0aaba833d186b6ee153217f70b8d8580961f0103bacc155c9f9ced843df22e26a9e2a83744b7420dbfef0a6b1471e0e2d8e2b64edc578;
        @(posedge clk); #1;
        checks = checks + 1;
        if (parity_out !== 1'b0 || out_vector !== 512'hc64b73fe4284fcf7dddc2c885b9a2698d6a9bfe80538c484e4bcb6c33df5e29cb4739651cd4868cb699fe2130392e2747d413eac727d2963a521115da2048ce8) begin
            $display("COSIM_FAIL [rand_11]: parity=%b out=%h", parity_out, out_vector);
            errors = errors + 1;
        end
        @(negedge clk);

        if (errors != 0) begin
            $display("COSIM_FAIL: %0d/%0d checks failed for cluster_cxl_mesh_crossbar_16s_proven", errors, checks);
        end else begin
            $display("COSIM_PASS: %0d/%0d cycles matched bit-exact for cluster_cxl_mesh_crossbar_16s_proven", checks, checks);
        end
        $finish;
    end
endmodule
