// Self-Checking Testbench for Speculative Execution Barrier Guard (768 vectors)
`timescale 1ns/1ps

module spec_barrier_guard_tb;
    reg        clk;
    reg        rst_n;
    reg  [1:0] defense_mode;
    reg        load_req;
    reg        is_speculative;
    reg        rob_squash;
    reg        rob_commit;
    reg  [7:0] load_line_idx;
    wire       l1_fill_we_q;
    wire [7:0] l1_fill_idx_q;
    wire       shadow_valid_q;
    wire [7:0] shadow_line_q;
    wire       stall_load_q;

    spec_barrier_guard dut (
        .clk(clk), .rst_n(rst_n), .defense_mode(defense_mode),
        .load_req(load_req), .is_speculative(is_speculative),
        .rob_squash(rob_squash), .rob_commit(rob_commit),
        .load_line_idx(load_line_idx),
        .l1_fill_we_q(l1_fill_we_q), .l1_fill_idx_q(l1_fill_idx_q),
        .shadow_valid_q(shadow_valid_q), .shadow_line_q(shadow_line_q),
        .stall_load_q(stall_load_q)
    );

    integer i;
    integer failures;
    always #5 clk = ~clk;

    initial begin
        clk = 1'b0; rst_n = 1'b0; defense_mode = 2'd0;
        load_req = 1'b0; is_speculative = 1'b0; rob_squash = 1'b0; rob_commit = 1'b0;
        load_line_idx = 8'h00; failures = 0;
        #12; rst_n = 1'b1;

        for (i = 0; i < 256; i = i + 1) begin
            // 1. Unprotected OoO: speculative load pollutes L1
            defense_mode = 2'd0; load_req = 1'b1; is_speculative = 1'b1; rob_squash = 1'b0; rob_commit = 1'b0;
            load_line_idx = i[7:0];
            @(posedge clk); #1;
            if (l1_fill_we_q !== 1'b1 || l1_fill_idx_q !== i[7:0]) begin
                $display("SPEC_GUARD_COSIM_FAIL: unprotected i=%0d", i); failures = failures + 1;
            end

            // 2. LFENCE Barrier: speculative load stalled, L1 untouched
            defense_mode = 2'd1; load_req = 1'b1; is_speculative = 1'b1; rob_squash = 1'b0; rob_commit = 1'b0;
            load_line_idx = i[7:0];
            @(posedge clk); #1;
            if (l1_fill_we_q !== 1'b0 || stall_load_q !== 1'b1) begin
                $display("SPEC_GUARD_COSIM_FAIL: lfence i=%0d", i); failures = failures + 1;
            end

            // 3. InvisiSpec Shadow Buffer: captures into shadow, then squashes cleanly without L1 fill
            defense_mode = 2'd2; load_req = 1'b1; is_speculative = 1'b1; rob_squash = 1'b0; rob_commit = 1'b0;
            load_line_idx = i[7:0];
            @(posedge clk); #1;
            if (l1_fill_we_q !== 1'b0 || shadow_valid_q !== 1'b1 || shadow_line_q !== i[7:0]) begin
                $display("SPEC_GUARD_COSIM_FAIL: invisispec capture i=%0d", i); failures = failures + 1;
            end
            load_req = 1'b0; rob_squash = 1'b1;
            @(posedge clk); #1;
            if (l1_fill_we_q !== 1'b0 || shadow_valid_q !== 1'b0) begin
                $display("SPEC_GUARD_COSIM_FAIL: invisispec squash i=%0d", i); failures = failures + 1;
            end
        end

        if (failures == 0) begin
            $display("SPEC_GUARD_COSIM_PASS: 768 speculative barrier vectors verified");
        end else begin
            $display("SPEC_GUARD_COSIM_FAIL: %0d failures", failures);
            $finish_and_return(1);
        end
        $finish;
    end
endmodule
