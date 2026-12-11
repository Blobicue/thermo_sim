// ============================================================================
// 22nd Exhaustive Yosys SAT Proof: TinyTapeout 4-Mode Shuttle Mux Non-Interference
// Proves across ALL (ena, mode_sel, o0, o1, o2, o3, alt0..alt3) input states:
//   1. Strict disable isolation: `!ena -> uo_out == 8'h00`.
//   2. Strict mode non-interference: perturbing any inactive core output cannot
//      change a single bit of `uo_out` for the active mode (0, 1, 2, or 3).
//   3. Zero carrier bus contention: `uio_oe == 8'h00` & `uio_out == 8'h00`.
// ============================================================================

module shuttle_mux_comb (
    input  wire       ena,
    input  wire [1:0] mode_sel,
    input  wire [7:0] o0,
    input  wire [7:0] o1,
    input  wire [7:0] o2,
    input  wire [7:0] o3,
    output wire [7:0] uo_out,
    output wire [7:0] uio_out,
    output wire [7:0] uio_oe
);
    assign uio_out = 8'h00;
    assign uio_oe  = 8'h00;
    assign uo_out  = !ena ? 8'h00 :
                     (mode_sel == 2'd0) ? o0 :
                     (mode_sel == 2'd1) ? o1 :
                     (mode_sel == 2'd2) ? o2 : o3;
endmodule

module miter_tt_um_mux_isolation (
    input  wire       ena,
    input  wire [1:0] mode_sel,
    input  wire [7:0] o0,
    input  wire [7:0] o1,
    input  wire [7:0] o2,
    input  wire [7:0] o3,
    input  wire [7:0] alt0,
    input  wire [7:0] alt1,
    input  wire [7:0] alt2,
    input  wire [7:0] alt3,
    output wire       miter_fail
);
    wire [7:0] out_a, uio_a, oe_a;
    wire [7:0] out_b, uio_b, oe_b;

    // Reference instance with original (o0, o1, o2, o3)
    shuttle_mux_comb u_a (
        .ena(ena), .mode_sel(mode_sel),
        .o0(o0), .o1(o1), .o2(o2), .o3(o3),
        .uo_out(out_a), .uio_out(uio_a), .uio_oe(oe_a)
    );

    // Perturbed instance: keeps active mode input identical, replaces ALL 3 inactive modes with arbitrary alt*!
    wire [7:0] b0 = (mode_sel == 2'd0) ? o0 : alt0;
    wire [7:0] b1 = (mode_sel == 2'd1) ? o1 : alt1;
    wire [7:0] b2 = (mode_sel == 2'd2) ? o2 : alt2;
    wire [7:0] b3 = (mode_sel == 2'd3) ? o3 : alt3;

    shuttle_mux_comb u_b (
        .ena(ena), .mode_sel(mode_sel),
        .o0(b0), .o1(b1), .o2(b2), .o3(b3),
        .uo_out(out_b), .uio_out(uio_b), .uio_oe(oe_b)
    );

    wire dis_ok   = ena || (out_a == 8'h00);
    wire iso_ok   = (out_a == out_b);
    wire oe_ok    = (oe_a == 8'h00) && (oe_b == 8'h00) && (uio_a == 8'h00) && (uio_b == 8'h00);

    assign miter_fail = ~(dis_ok & iso_ok & oe_ok);
endmodule
