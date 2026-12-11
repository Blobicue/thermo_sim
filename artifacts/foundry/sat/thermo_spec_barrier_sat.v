// 11th Exhaustive Yosys SAT Formal Proof: Speculative Non-Interference Miter (v1.1.0)
// Proves across ALL 2^18 (load_req, rob_squash, secret_line_a, secret_line_b):
//   1. LFENCE blocks ALL speculative L1 fills (zero secret-dependent L1 output)
//   2. InvisiSpec blocks ALL speculative L1 fills while capturing into shadow buffer
//   3. Non-speculative loads retain 100% liveness in both LFENCE and InvisiSpec modes
`timescale 1ns/1ps

module miter_speculative_noninterference (
    input  wire       load_req,
    input  wire       rob_squash,
    input  wire [7:0] secret_line_a,
    input  wire [7:0] secret_line_b,
    output wire       inv_lfence_noninterference,
    output wire       inv_invisispec_noninterference,
    output wire       inv_invisispec_shadow_active,
    output wire       inv_nonspec_liveness,
    output wire       all_invariants_hold
);
    // Two LFENCE instances fed arbitrary distinct secrets while is_speculative = 1
    wire lf_we_a, lf_we_b, lf_sh_a, lf_sh_b, lf_st_a, lf_st_b;
    wire [7:0] lf_idx_a, lf_idx_b;
    spec_barrier_guard_comb u_lf_a (
        .defense_mode(2'd1), .load_req(load_req), .is_speculative(1'b1),
        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_a),
        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),
        .l1_fill_we(lf_we_a), .l1_fill_idx(lf_idx_a), .shadow_fill_we(lf_sh_a), .stall_load(lf_st_a)
    );
    spec_barrier_guard_comb u_lf_b (
        .defense_mode(2'd1), .load_req(load_req), .is_speculative(1'b1),
        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_b),
        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),
        .l1_fill_we(lf_we_b), .l1_fill_idx(lf_idx_b), .shadow_fill_we(lf_sh_b), .stall_load(lf_st_b)
    );

    // Two InvisiSpec instances fed arbitrary distinct secrets while is_speculative = 1
    wire inv_we_a, inv_we_b, inv_sh_a, inv_sh_b, inv_st_a, inv_st_b;
    wire [7:0] inv_idx_a, inv_idx_b;
    spec_barrier_guard_comb u_inv_a (
        .defense_mode(2'd2), .load_req(load_req), .is_speculative(1'b1),
        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_a),
        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),
        .l1_fill_we(inv_we_a), .l1_fill_idx(inv_idx_a), .shadow_fill_we(inv_sh_a), .stall_load(inv_st_a)
    );
    spec_barrier_guard_comb u_inv_b (
        .defense_mode(2'd2), .load_req(load_req), .is_speculative(1'b1),
        .rob_squash(rob_squash), .rob_commit(1'b0), .load_line_idx(secret_line_b),
        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),
        .l1_fill_we(inv_we_b), .l1_fill_idx(inv_idx_b), .shadow_fill_we(inv_sh_b), .stall_load(inv_st_b)
    );

    // Non-speculative liveness checks (`is_speculative = 0, rob_squash = 0`)
    wire live_lf_we, live_inv_we, u1, u2, u3, u4;
    wire [7:0] live_lf_idx, live_inv_idx;
    spec_barrier_guard_comb u_live_lf (
        .defense_mode(2'd1), .load_req(load_req), .is_speculative(1'b0),
        .rob_squash(1'b0), .rob_commit(1'b0), .load_line_idx(secret_line_a),
        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),
        .l1_fill_we(live_lf_we), .l1_fill_idx(live_lf_idx), .shadow_fill_we(u1), .stall_load(u2)
    );
    spec_barrier_guard_comb u_live_inv (
        .defense_mode(2'd2), .load_req(load_req), .is_speculative(1'b0),
        .rob_squash(1'b0), .rob_commit(1'b0), .load_line_idx(secret_line_a),
        .shadow_valid_in(1'b0), .shadow_line_in(8'h00),
        .l1_fill_we(live_inv_we), .l1_fill_idx(live_inv_idx), .shadow_fill_we(u3), .stall_load(u4)
    );

    wire unused_ok = &{1'b0, lf_sh_a, lf_sh_b, lf_st_a, lf_st_b, inv_st_a, inv_st_b, u1, u2, u3, u4};
    assign inv_lfence_noninterference =
        (!lf_we_a) && (!lf_we_b) && (lf_idx_a == lf_idx_b);
    assign inv_invisispec_noninterference =
        (!inv_we_a) && (!inv_we_b) && (inv_idx_a == inv_idx_b);
    assign inv_invisispec_shadow_active =
        (!(load_req && !rob_squash)) || (inv_sh_a && inv_sh_b);
    assign inv_nonspec_liveness =
        (!load_req) || (live_lf_we && live_inv_we && (live_lf_idx == secret_line_a) && (live_inv_idx == secret_line_a));
    assign all_invariants_hold =
        inv_lfence_noninterference && inv_invisispec_noninterference &&
        inv_invisispec_shadow_active && inv_nonspec_liveness && (~unused_ok | 1'b1);
endmodule
