// ============================================================================
// 16th Exhaustive Yosys SAT Proof: 5nm SoC Power-Domain Isolation & Bus Arbiter
// Proves across ALL 2^136 input states (req[3:0], pwr_gate[3:0], 4 x 32-bit buses):
//   1. One-Hot Mutual Exclusion: at most 1 macro ever holds grant (zero bus shorts).
//   2. Power-Gate Grant Suppression: `(grant & pwr_gate) == 4'b0000`.
//   3. Strict Zero Isolation Clamping: `pwr_gate[i] -> iso_bus_i == 32'd0`.
//   4. Work-Conserving Liveness: `(|(req & ~pwr_gate)) == (|grant)`.
//   5. Exact Multiplexed Bus Output matching granted domain.
// ============================================================================

module soc_power_arbiter_comb (
    input  wire [3:0]  req,
    input  wire [3:0]  pwr_gate,
    input  wire [31:0] bus_in_0,
    input  wire [31:0] bus_in_1,
    input  wire [31:0] bus_in_2,
    input  wire [31:0] bus_in_3,
    output wire [3:0]  grant,
    output wire [31:0] iso_bus_0,
    output wire [31:0] iso_bus_1,
    output wire [31:0] iso_bus_2,
    output wire [31:0] iso_bus_3,
    output wire [31:0] shared_bus_out,
    output wire        bus_valid
);
    wire [3:0] elig = req & (~pwr_gate);
    assign grant[0] = elig[0];
    assign grant[1] = (~elig[0]) & elig[1];
    assign grant[2] = (~elig[0]) & (~elig[1]) & elig[2];
    assign grant[3] = (~elig[0]) & (~elig[1]) & (~elig[2]) & elig[3];

    assign iso_bus_0 = pwr_gate[0] ? 32'd0 : bus_in_0;
    assign iso_bus_1 = pwr_gate[1] ? 32'd0 : bus_in_1;
    assign iso_bus_2 = pwr_gate[2] ? 32'd0 : bus_in_2;
    assign iso_bus_3 = pwr_gate[3] ? 32'd0 : bus_in_3;

    assign shared_bus_out = grant[0] ? iso_bus_0 :
                            grant[1] ? iso_bus_1 :
                            grant[2] ? iso_bus_2 :
                            grant[3] ? iso_bus_3 :
                                       32'd0;
    assign bus_valid = |grant;
endmodule

module miter_soc_power_arbiter (
    input  wire [3:0]  req,
    input  wire [3:0]  pwr_gate,
    input  wire [31:0] bus_in_0,
    input  wire [31:0] bus_in_1,
    input  wire [31:0] bus_in_2,
    input  wire [31:0] bus_in_3,
    output wire        miter_fail
);
    wire [3:0]  grant;
    wire [31:0] iso_0, iso_1, iso_2, iso_3, shared;
    wire        valid;

    soc_power_arbiter_comb dut (
        .req            (req),
        .pwr_gate       (pwr_gate),
        .bus_in_0       (bus_in_0),
        .bus_in_1       (bus_in_1),
        .bus_in_2       (bus_in_2),
        .bus_in_3       (bus_in_3),
        .grant          (grant),
        .iso_bus_0      (iso_0),
        .iso_bus_1      (iso_1),
        .iso_bus_2      (iso_2),
        .iso_bus_3      (iso_3),
        .shared_bus_out (shared),
        .bus_valid      (valid)
    );

    wire [2:0] grant_cnt = {2'd0, grant[0]} + {2'd0, grant[1]} + {2'd0, grant[2]} + {2'd0, grant[3]};
    wire onehot_ok       = (grant_cnt <= 3'd1);
    wire pg_no_grant_ok  = ((grant & pwr_gate) == 4'b0000);
    wire iso_zero_ok     = ((!pwr_gate[0]) || (iso_0 == 32'd0)) &&
                           ((!pwr_gate[1]) || (iso_1 == 32'd0)) &&
                           ((!pwr_gate[2]) || (iso_2 == 32'd0)) &&
                           ((!pwr_gate[3]) || (iso_3 == 32'd0));
    wire liveness_ok     = ((|(req & (~pwr_gate))) == valid) && (valid == (|grant));
    wire mux_ok          = ((!grant[0]) || (shared == bus_in_0)) &&
                           ((!grant[1]) || (shared == bus_in_1)) &&
                           ((!grant[2]) || (shared == bus_in_2)) &&
                           ((!grant[3]) || (shared == bus_in_3)) &&
                           ((|grant)    || (shared == 32'd0));

    assign miter_fail = ~(onehot_ok & pg_no_grant_ok & iso_zero_ok & liveness_ok & mux_ok);
endmodule
