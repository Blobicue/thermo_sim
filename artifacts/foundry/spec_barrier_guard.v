// Synthesizable Speculative Execution Barrier & InvisiSpec Shadow Guard (v1.1.0)
// Formal Proof: formal_lean/FormalLean.lean (lfence_blocks_transient_cache_fill, invisispec_rollback_noninterference)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module spec_barrier_guard_comb (
    input  wire [1:0] defense_mode,
    input  wire       load_req,
    input  wire       is_speculative,
    input  wire       rob_squash,
    input  wire       rob_commit,
    input  wire [7:0] load_line_idx,
    input  wire       shadow_valid_in,
    input  wire [7:0] shadow_line_in,
    output wire       l1_fill_we,
    output wire [7:0] l1_fill_idx,
    output wire       shadow_fill_we,
    output wire       stall_load
);
    localparam [1:0] MODE_UNPROTECTED = 2'd0;
    localparam [1:0] MODE_LFENCE      = 2'd1;
    localparam [1:0] MODE_INVISISPEC  = 2'd2;

    wire is_unp = (defense_mode == MODE_UNPROTECTED);
    wire is_lf  = (defense_mode == MODE_LFENCE);
    wire is_inv = (defense_mode == MODE_INVISISPEC);

    // LFENCE stalls younger loads while any older branch is speculative
    assign stall_load = is_lf & load_req & is_speculative;

    // InvisiSpec routes speculative fills ONLY into isolated shadow buffer
    assign shadow_fill_we = is_inv & load_req & is_speculative & (~rob_squash);

    // Attacker-observable L1 tag fill enable:
    //   - Unprotected: permits speculative loads to pollute L1 (Spectre-v1 vulnerable!)
    //   - LFENCE     : permits L1 fill ONLY when non-speculative
    //   - InvisiSpec : permits L1 fill ONLY when non-speculative OR on committed shadow entry
    wire direct_l1_we = load_req & (~rob_squash) & (is_unp | (~is_speculative));
    wire commit_sh_we = is_inv & rob_commit & (~rob_squash) & shadow_valid_in;
    assign l1_fill_we = direct_l1_we | commit_sh_we;

    // Zero-mask output line index whenever l1_fill_we = 0 to prevent side-channel addr bleed
    assign l1_fill_idx = direct_l1_we ? load_line_idx :
                         (commit_sh_we ? shadow_line_in : 8'h00);
endmodule

module spec_barrier_guard (
    input  wire       clk,
    input  wire       rst_n,
    input  wire [1:0] defense_mode,
    input  wire       load_req,
    input  wire       is_speculative,
    input  wire       rob_squash,
    input  wire       rob_commit,
    input  wire [7:0] load_line_idx,
    output reg        l1_fill_we_q,
    output reg  [7:0] l1_fill_idx_q,
    output reg        shadow_valid_q,
    output reg  [7:0] shadow_line_q,
    output reg        stall_load_q
);
    wire       l1_we_w;
    wire [7:0] l1_idx_w;
    wire       sh_we_w;
    wire       stall_w;

    spec_barrier_guard_comb u_comb (
        .defense_mode(defense_mode),
        .load_req(load_req),
        .is_speculative(is_speculative),
        .rob_squash(rob_squash),
        .rob_commit(rob_commit),
        .load_line_idx(load_line_idx),
        .shadow_valid_in(shadow_valid_q),
        .shadow_line_in(shadow_line_q),
        .l1_fill_we(l1_we_w),
        .l1_fill_idx(l1_idx_w),
        .shadow_fill_we(sh_we_w),
        .stall_load(stall_w)
    );

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            l1_fill_we_q   <= 1'b0;
            l1_fill_idx_q  <= 8'h00;
            shadow_valid_q <= 1'b0;
            shadow_line_q  <= 8'h00;
            stall_load_q   <= 1'b0;
        end else begin
            l1_fill_we_q  <= l1_we_w;
            l1_fill_idx_q <= l1_idx_w;
            stall_load_q  <= stall_w;
            if (rob_squash || rob_commit) begin
                shadow_valid_q <= 1'b0;
                shadow_line_q  <= 8'h00;
            end else if (sh_we_w) begin
                shadow_valid_q <= 1'b1;
                shadow_line_q  <= load_line_idx;
            end
        end
    end
endmodule
