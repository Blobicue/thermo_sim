`timescale 1ns/1ps
module bitnet_ternary_zvs_tvla_tb;
    reg         clk, rst_n, valid_in;
    reg         w_pos, w_neg;
    reg  [7:0]  a8_in;
    reg  [31:0] acc_in;
    wire        v_sp, sat_sp, zs_sp;
    wire [31:0] acc_sp;
    wire [3:0]  wq_sp;
    wire [7:0]  ap_sp, an_sp;
    wire [4:0]  rw_sp;

    wire        v_ab, sat_ab, zs_ab;
    wire [31:0] acc_ab;
    wire [3:0]  wq_ab;
    wire [7:0]  ap_ab, an_ab;
    wire [4:0]  rw_ab;

    // Precharge-return-to-zero rail wires (models ZVS 4-phase return-to-mid-rail every cycle!)
    reg  [3:0]  zvs_wq_sp, zvs_wq_ab;
    reg  [7:0]  zvs_ap_sp, zvs_an_sp, zvs_ap_ab, zvs_an_ab;

    bitnet_ternary_zvs_mac u_sparse (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in), .ad_bal_mode(1'b0),
        .w_pos(w_pos), .w_neg(w_neg), .a8_in(a8_in), .acc_in(acc_in),
        .valid_out(v_sp), .acc_out(acc_sp), .sat_flag(sat_sp), .zero_skipped(zs_sp),
        .w_rail_quad(wq_sp), .a_rail_pos(ap_sp), .a_rail_neg(an_sp), .rail_weight(rw_sp)
    );

    bitnet_ternary_zvs_mac u_adbal (
        .clk(clk), .rst_n(rst_n), .valid_in(valid_in), .ad_bal_mode(1'b1),
        .w_pos(w_pos), .w_neg(w_neg), .a8_in(a8_in), .acc_in(acc_in),
        .valid_out(v_ab), .acc_out(acc_ab), .sat_flag(sat_ab), .zero_skipped(zs_ab),
        .w_rail_quad(wq_ab), .a_rail_pos(ap_ab), .a_rail_neg(an_ab), .rail_weight(rw_ab)
    );

    // Scoped wrappers so `thermo tvla-vcd --scope u_sparse_rails` vs `--scope u_adbal_rails`
    // cleanly isolates each tier's exact rail toggles in one VCD!
    wire [19:0] sparse_bus = {zvs_wq_sp, zvs_ap_sp, zvs_an_sp};
    wire [19:0] adbal_bus  = {zvs_wq_ab, zvs_ap_ab, zvs_an_ab};
    ternary_rail_probe u_sparse_rails (.rail_bus(sparse_bus));
    ternary_rail_probe u_adbal_rails  (.rail_bus(adbal_bus));

    integer cyc, fd;
    reg [31:0] prng;
    reg is_rand;

    initial begin
        $dumpfile("ternary_zvs_tvla.vcd");
        $dumpvars(1, u_sparse_rails);
        $dumpvars(1, u_adbal_rails);
        fd = $fopen("ternary_zvs_labels.txt", "w");

        clk = 1'b0;
        rst_n = 1'b0;
        valid_in = 1'b0;
        w_pos = 1'b0;
        w_neg = 1'b0;
        a8_in = 8'd0;
        acc_in = 32'd0;
        zvs_wq_sp = 4'd0; zvs_ap_sp = 8'd0; zvs_an_sp = 8'd0;
        zvs_wq_ab = 4'd0; zvs_ap_ab = 8'd0; zvs_an_ab = 8'd0;
        prng = 32'hD00D_CAFE;

        #5 clk = 1'b1; #5 clk = 1'b0;
        rst_n = 1'b1;

        for (cyc = 0; cyc < 1000; cyc = cyc + 1) begin
            is_rand = cyc[0];
            $fwrite(fd, "%0d\n", is_rand);
            prng = {prng[30:0], prng[31] ^ prng[21] ^ prng[1] ^ prng[0]};
            if (!is_rand) begin
                // Fixed secret class: w = +1, x = 0x7E
                w_pos = 1'b1;
                w_neg = 1'b0;
                a8_in = 8'h7E;
            end else begin
                // Random BitNet distribution (~38% w=0)
                if (prng[7:0] < 8'd98) begin
                    w_pos = 1'b0; w_neg = 1'b0;
                end else if (prng[8]) begin
                    w_pos = 1'b1; w_neg = 1'b0;
                end else begin
                    w_pos = 1'b0; w_neg = 1'b1;
                end
                a8_in = prng[16:9];
            end
            acc_in = 32'd0;
            valid_in = 1'b1;

            // ZVS evaluation phase (rise) -> hold -> return-to-mid-rail (precharge to 0)
            #2 clk = 1'b1;
            #1;
            zvs_wq_sp = wq_sp; zvs_ap_sp = ap_sp; zvs_an_sp = an_sp;
            zvs_wq_ab = wq_ab; zvs_ap_ab = ap_ab; zvs_an_ab = an_ab;
            #2 clk = 1'b0;
            #2;
            zvs_wq_sp = 4'd0; zvs_ap_sp = 8'd0; zvs_an_sp = 8'd0;
            zvs_wq_ab = 4'd0; zvs_ap_ab = 8'd0; zvs_an_ab = 8'd0;
            #3;
        end
        $fclose(fd);
        $display("PASS: bitnet_ternary_zvs_tvla_tb dumped 1000 Fixed/Random ZVS cycles");
        $finish;
    end
endmodule

module ternary_rail_probe (
    input wire [19:0] rail_bus
);
    wire [19:0] obs = rail_bus;
endmodule
