// Synthesizable Dual-Core Coherent SoC: thermo_cluster_soc (v0.7.0)
// Architecture: 2x 4-stage pipelined thermo_core_tile + Hardware MESI Snooping Controller + Shared L2 SRAM
// Memory Map:
//   - L1[0 .. COHERENT_BASE_ADDR-1]          : Private per-core L1 SRAM (0-stall local access)
//   - L1[COHERENT_BASE_ADDR .. L1_DEPTH-1]   : Hardware MESI-coherent shared window backed by Shared L2 SRAM
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module thermo_core_tile #(
    parameter integer DATA_WIDTH         = 64,
    parameter integer ENABLE_FORWARDING  = 1,
    parameter integer IMEM_DEPTH         = 256,
    parameter integer L1_DEPTH           = 128,
    parameter [6:0]   COHERENT_BASE_ADDR = 7'd96,
    parameter integer COH_ADDR_W         = 5
) (
    input  wire                  clk,
    input  wire                  rst_n,
    input  wire                  run_en,

    // Instruction memory programming port
    input  wire                  imem_we,
    input  wire [7:0]            imem_waddr,
    input  wire [31:0]           imem_wdata,

    // Private L1 seed/programming port
    input  wire                  l1_init_we,
    input  wire [6:0]            l1_init_addr,
    input  wire [DATA_WIDTH-1:0] l1_init_wdata,

    // Register seed/programming port
    input  wire                  reg_init_we,
    input  wire [2:0]            reg_init_addr,
    input  wire [DATA_WIDTH-1:0] reg_init_wdata,

    // Hardware MESI snooping bus interface
    output wire                  coh_req,
    output wire                  coh_wr,
    output wire [COH_ADDR_W-1:0] coh_addr,
    input  wire [1:0]            coh_state_in,
    input  wire                  coh_grant,

    // Snooping read port (for peer M->S dirty writeback intervention) & L1 refill write port
    input  wire [COH_ADDR_W-1:0] snoop_raddr,
    output wire [DATA_WIDTH-1:0] snoop_rdata,
    input  wire                  refill_we,
    input  wire [COH_ADDR_W-1:0] refill_addr,
    input  wire [DATA_WIDTH-1:0] refill_wdata,

    // Debug/verification readback ports
    input  wire [2:0]            dbg_reg_addr,
    output wire [DATA_WIDTH-1:0] dbg_reg_data,
    input  wire [6:0]            dbg_l1_addr,
    output wire [DATA_WIDTH-1:0] dbg_l1_data,

    // Execution & coherence stall telemetry
    output reg                   halted,
    output reg  [31:0]           cycle_count,
    output reg  [31:0]           stall_count,
    output reg  [31:0]           mem_stall_count,
    output reg  [31:0]           retired_count
);
    localparam integer IMEM_ADDR_W = (IMEM_DEPTH <= 32) ? 5 : ((IMEM_DEPTH <= 64) ? 6 : 8);
    localparam integer L1_ADDR_W   = (L1_DEPTH <= 16) ? 4 : 7;
    localparam [1:0]   MESI_I      = 2'b00;

    localparam [3:0] OP_NOP        = 4'h0;
    localparam [3:0] OP_VEC_AND    = 4'h1;
    localparam [3:0] OP_VEC_XOR    = 4'h2;
    localparam [3:0] OP_VEC_OR     = 4'h3;
    localparam [3:0] OP_VEC_SLL    = 4'h4;
    localparam [3:0] OP_VEC_SRL    = 4'h5;
    localparam [3:0] OP_VEC_BLEND  = 4'h6;
    localparam [3:0] OP_LOAD_L1    = 4'h7;
    localparam [3:0] OP_STORE_L1   = 4'h8;
    localparam [3:0] OP_JNZ        = 4'h9;
    localparam [3:0] OP_VEC_ADD32  = 4'hA;
    localparam [3:0] OP_VEC_ROTL32 = 4'hB;
    localparam [3:0] OP_VEC_ROTR32 = 4'hC;
    localparam [3:0] OP_VEC_SUB32  = 4'hD;
    localparam [3:0] OP_MOVI       = 4'hE;
    localparam [3:0] OP_HALT       = 4'hF;

    reg [31:0]           imem   [0:IMEM_DEPTH-1];
    reg [DATA_WIDTH-1:0] l1_mem [0:L1_DEPTH-1];
    reg [DATA_WIDTH-1:0] regs   [0:7];

    assign dbg_reg_data = regs[dbg_reg_addr];
    assign dbg_l1_data  = l1_mem[dbg_l1_addr[L1_ADDR_W-1:0]];

    // Snooping L1 line index mapping: COHERENT_BASE_ADDR + snoop_raddr / refill_addr
    wire [6:0] snoop_full_idx  = COHERENT_BASE_ADDR + {{(7-COH_ADDR_W){1'b0}}, snoop_raddr};
    wire [6:0] refill_full_idx = COHERENT_BASE_ADDR + {{(7-COH_ADDR_W){1'b0}}, refill_addr};
    assign snoop_rdata = l1_mem[snoop_full_idx[L1_ADDR_W-1:0]];

    // Fetch PC
    reg [7:0] pc;

    // IF/ID pipeline registers
    reg        if_id_valid;
    reg [31:0] if_id_instr;

    // ID decode wires
    wire [3:0]  id_op     = if_id_instr[31:28];
    wire [2:0]  id_rd     = if_id_instr[27:25];
    wire [2:0]  id_rs1    = if_id_instr[24:22];
    wire [2:0]  id_rs2    = if_id_instr[21:19];
    wire [2:0]  id_rs3    = if_id_instr[18:16];
    wire [15:0] id_imm    = if_id_instr[15:0];
    wire        id_l1_ind = id_rs3[0];

    wire id_writes_reg = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                         (id_op == OP_VEC_OR)     || (id_op == OP_VEC_SLL)    ||
                         (id_op == OP_VEC_SRL)    || (id_op == OP_VEC_BLEND)  ||
                         (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_SUB32)  ||
                         (id_op == OP_VEC_ROTL32) || (id_op == OP_VEC_ROTR32) ||
                         (id_op == OP_MOVI)       || (id_op == OP_LOAD_L1);

    wire id_uses_rs1 = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                       (id_op == OP_VEC_OR)     || (id_op == OP_VEC_SLL)    ||
                       (id_op == OP_VEC_SRL)    || (id_op == OP_VEC_BLEND)  ||
                       (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_SUB32)  ||
                       (id_op == OP_VEC_ROTL32) || (id_op == OP_VEC_ROTR32) ||
                       ((id_op == OP_LOAD_L1) && id_l1_ind)                 ||
                       (id_op == OP_STORE_L1)   || (id_op == OP_JNZ);

    wire id_uses_rs2 = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                       (id_op == OP_VEC_OR)     || (id_op == OP_VEC_BLEND)  ||
                       (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_SUB32)  ||
                       ((id_op == OP_STORE_L1) && id_l1_ind);

    wire id_uses_rs3 = (id_op == OP_VEC_BLEND);

    // ID/EX pipeline registers
    reg                  id_ex_valid;
    reg [3:0]            id_ex_op;
    reg                  id_ex_we;
    reg                  id_ex_ind;
    reg [2:0]            id_ex_rd;
    reg [2:0]            id_ex_rs1;
    reg [2:0]            id_ex_rs2;
    reg [2:0]            id_ex_rs3;
    reg [15:0]           id_ex_imm;
    reg [DATA_WIDTH-1:0] id_ex_v1;
    reg [DATA_WIDTH-1:0] id_ex_v2;
    reg [DATA_WIDTH-1:0] id_ex_v3;

    // EX/WB pipeline registers
    reg                  ex_wb_valid;
    reg                  ex_wb_we;
    reg [2:0]            ex_wb_rd;
    reg [DATA_WIDTH-1:0] ex_wb_res;
    reg                  ex_wb_halt;

    // Bypass forwarding (WB->ID and WB->EX)
    wire wb_fwd_active = (ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we;
    wire [DATA_WIDTH-1:0] id_fwd_v1 = (wb_fwd_active && (ex_wb_rd == id_rs1)) ? ex_wb_res : regs[id_rs1];
    wire [DATA_WIDTH-1:0] id_fwd_v2 = (wb_fwd_active && (ex_wb_rd == id_rs2)) ? ex_wb_res : regs[id_rs2];
    wire [DATA_WIDTH-1:0] id_fwd_v3 = (wb_fwd_active && (ex_wb_rd == id_rs3)) ? ex_wb_res : regs[id_rs3];

    wire [DATA_WIDTH-1:0] ex_fwd_v1 = (wb_fwd_active && (ex_wb_rd == id_ex_rs1)) ? ex_wb_res : id_ex_v1;
    wire [DATA_WIDTH-1:0] ex_fwd_v2 = (wb_fwd_active && (ex_wb_rd == id_ex_rs2)) ? ex_wb_res : id_ex_v2;
    wire [DATA_WIDTH-1:0] ex_fwd_v3 = (wb_fwd_active && (ex_wb_rd == id_ex_rs3)) ? ex_wb_res : id_ex_v3;

    // RAW hazard stall (0 when ENABLE_FORWARDING=1)
    wire raw_ex_hit = id_ex_valid && id_ex_we && (
        (id_uses_rs1 && (id_rs1 == id_ex_rd)) ||
        (id_uses_rs2 && (id_rs2 == id_ex_rd)) ||
        (id_uses_rs3 && (id_rs3 == id_ex_rd))
    );
    wire raw_wb_hit = ex_wb_valid && ex_wb_we && (
        (id_uses_rs1 && (id_rs1 == ex_wb_rd)) ||
        (id_uses_rs2 && (id_rs2 == ex_wb_rd)) ||
        (id_uses_rs3 && (id_rs3 == ex_wb_rd))
    );
    wire stall_id = if_id_valid && (ENABLE_FORWARDING == 0) && (raw_ex_hit || raw_wb_hit);

    // Effective L1 address & hardware MESI coherence request logic
    wire [6:0] ex_mem_idx = id_ex_ind
        ? ((id_ex_op == OP_STORE_L1) ? ex_fwd_v2[6:0] : ex_fwd_v1[6:0])
        : id_ex_imm[6:0];
    wire ex_is_load     = id_ex_valid && (id_ex_op == OP_LOAD_L1);
    wire ex_is_store    = id_ex_valid && (id_ex_op == OP_STORE_L1);
    wire ex_is_coherent = (ex_mem_idx >= COHERENT_BASE_ADDR);

    // COHERENT_BASE_ADDR is aligned to (1 << COH_ADDR_W), so low COH_ADDR_W bits are exact line offset
    assign coh_addr = ex_mem_idx[COH_ADDR_W-1:0];

    // Coherent Read Miss: request BusRd when in MESI_I; stall until filled on next cycle
    // Coherent Write: always serialize via BusRdX so bus order is strictly sequentially consistent
    wire coh_read_miss = run_en && !halted && ex_is_load && ex_is_coherent && (coh_state_in == MESI_I);
    wire coh_write_req = run_en && !halted && ex_is_store && ex_is_coherent;

    assign coh_req = coh_read_miss || coh_write_req;
    assign coh_wr  = coh_write_req;

    // Stall EX pipeline when waiting on a coherent read fill OR waiting for write bus grant
    wire coh_stall = coh_read_miss || (coh_write_req && !coh_grant);

    // 32-bit Lane SIMD Kogge-Stone Parallel-Prefix Add/Sub & Barrel Rotators (matches thermo_core.v)
    wire [5:0]            ex_shift_amt = id_ex_imm[5:0];
    wire [4:0]            ex_rot_amt   = id_ex_imm[4:0];
    wire [4:0]            ex_rot_inv   = 5'd0 - ex_rot_amt;
    wire                  ex_sub_mode  = (id_ex_op == OP_VEC_SUB32);
    wire [DATA_WIDTH-1:0] ex_addsub32_res;
    wire [DATA_WIDTH-1:0] ex_rotl32_res;
    wire [DATA_WIDTH-1:0] ex_rotr32_res;

    genvar lane;
    generate
        for (lane = 0; lane < (DATA_WIDTH / 32); lane = lane + 1) begin : gen_lane32
            wire [31:0] lane_a     = ex_fwd_v1[lane*32 + 31 : lane*32];
            wire [31:0] lane_b     = ex_fwd_v2[lane*32 + 31 : lane*32];
            wire [31:0] lane_b_eff = ex_sub_mode ? ~lane_b : lane_b;

            wire [31:0] ks_p0 = lane_a ^ lane_b_eff;
            wire [30:0] ks_g0 = lane_a[30:0] & lane_b_eff[30:0];
            wire [30:0] ks_g1 = ks_g0 | (ks_p0[30:0] & {ks_g0[29:0], 1'b0});
            wire [30:0] ks_p1 = ks_p0[30:0] & {ks_p0[29:0], 1'b1};
            wire [30:0] ks_g2 = ks_g1 | (ks_p1 & {ks_g1[28:0], 2'b0});
            wire [30:0] ks_p2 = ks_p1 & {ks_p1[28:0], 2'b11};
            wire [30:0] ks_g3 = ks_g2 | (ks_p2 & {ks_g2[26:0], 4'b0});
            wire [30:0] ks_p3 = ks_p2 & {ks_p2[26:0], 4'hF};
            wire [30:0] ks_g4 = ks_g3 | (ks_p3 & {ks_g3[22:0], 8'b0});
            wire [30:0] ks_p4 = ks_p3 & {ks_p3[22:0], 8'hFF};
            wire [30:0] ks_g5 = ks_g4 | (ks_p4 & {ks_g4[14:0], 16'b0});
            wire [30:0] ks_p5 = ks_p4 & {ks_p4[14:0], 16'hFFFF};
            wire [30:0] ks_carry_hi = ks_g5 | (ks_p5 & {31{ex_sub_mode}});
            assign ex_addsub32_res[lane*32 + 31 : lane*32] = ks_p0 ^ {ks_carry_hi, ex_sub_mode};

            assign ex_rotl32_res[lane*32 + 31 : lane*32] =
                (ex_rot_amt == 5'd0) ? lane_a : ((lane_a << ex_rot_amt) | (lane_a >> ex_rot_inv));
            assign ex_rotr32_res[lane*32 + 31 : lane*32] =
                (ex_rot_amt == 5'd0) ? lane_a : ((lane_a >> ex_rot_amt) | (lane_a << ex_rot_inv));
        end
    endgenerate

    reg [DATA_WIDTH-1:0] ex_alu_res;
    always @(*) begin
        case (id_ex_op)
            OP_VEC_AND:    ex_alu_res = ex_fwd_v1 & ex_fwd_v2;
            OP_VEC_XOR:    ex_alu_res = ex_fwd_v1 ^ ex_fwd_v2;
            OP_VEC_OR:     ex_alu_res = ex_fwd_v1 | ex_fwd_v2;
            OP_VEC_SLL:    ex_alu_res = ex_fwd_v1 << ex_shift_amt;
            OP_VEC_SRL:    ex_alu_res = ex_fwd_v1 >> ex_shift_amt;
            OP_VEC_BLEND:  ex_alu_res = (ex_fwd_v1 & ex_fwd_v3) | (ex_fwd_v2 & ~ex_fwd_v3);
            OP_VEC_ADD32,
            OP_VEC_SUB32:  ex_alu_res = ex_addsub32_res;
            OP_VEC_ROTL32: ex_alu_res = ex_rotl32_res;
            OP_VEC_ROTR32: ex_alu_res = ex_rotr32_res;
            OP_MOVI:       ex_alu_res = {{(DATA_WIDTH-16){1'b0}}, id_ex_imm};
            OP_LOAD_L1:    ex_alu_res = l1_mem[ex_mem_idx[L1_ADDR_W-1:0]];
            default:       ex_alu_res = {DATA_WIDTH{1'b0}};
        endcase
    end

    wire branch_taken_ex = id_ex_valid && !coh_stall && (id_ex_op == OP_JNZ) && (|ex_fwd_v1);
    wire halt_in_ex      = id_ex_valid && !coh_stall && (id_ex_op == OP_HALT);
    wire flush_front     = branch_taken_ex || halt_in_ex || ex_wb_halt;

    integer idx;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            pc              <= 8'd0;
            if_id_valid     <= 1'b0;
            if_id_instr     <= 32'd0;
            id_ex_valid     <= 1'b0;
            id_ex_op        <= OP_NOP;
            id_ex_we        <= 1'b0;
            id_ex_ind       <= 1'b0;
            id_ex_rd        <= 3'd0;
            id_ex_rs1       <= 3'd0;
            id_ex_rs2       <= 3'd0;
            id_ex_rs3       <= 3'd0;
            id_ex_imm       <= 16'd0;
            id_ex_v1        <= {DATA_WIDTH{1'b0}};
            id_ex_v2        <= {DATA_WIDTH{1'b0}};
            id_ex_v3        <= {DATA_WIDTH{1'b0}};
            ex_wb_valid     <= 1'b0;
            ex_wb_we        <= 1'b0;
            ex_wb_rd        <= 3'd0;
            ex_wb_res       <= {DATA_WIDTH{1'b0}};
            ex_wb_halt      <= 1'b0;
            halted          <= 1'b0;
            cycle_count     <= 32'd0;
            stall_count     <= 32'd0;
            mem_stall_count <= 32'd0;
            retired_count   <= 32'd0;
            for (idx = 0; idx < IMEM_DEPTH; idx = idx + 1) begin
                imem[idx] <= 32'd0;
            end
            for (idx = 0; idx < L1_DEPTH; idx = idx + 1) begin
                l1_mem[idx] <= {DATA_WIDTH{1'b0}};
            end
            for (idx = 0; idx < 8; idx = idx + 1) begin
                regs[idx] <= {DATA_WIDTH{1'b0}};
            end
        end else begin
            // Hardware MESI snooping L1 refill write (active when coherence controller fills a miss)
            if (refill_we) begin
                l1_mem[refill_full_idx[L1_ADDR_W-1:0]] <= refill_wdata;
            end

            if (!run_en) begin
                if (imem_we) begin
                    imem[imem_waddr[IMEM_ADDR_W-1:0]] <= imem_wdata;
                end
                if (l1_init_we) begin
                    l1_mem[l1_init_addr[L1_ADDR_W-1:0]] <= l1_init_wdata;
                end
                if (reg_init_we) begin
                    regs[reg_init_addr] <= reg_init_wdata;
                end
            end else if (!halted) begin
                cycle_count <= cycle_count + 32'd1;
                if (coh_stall) begin
                    mem_stall_count <= mem_stall_count + 32'd1;
                end else if (stall_id && !flush_front) begin
                    stall_count <= stall_count + 32'd1;
                end

                // --- Stage 4: WB (Always drains cleanly even during EX coh_stall) ---
                if (ex_wb_valid) begin
                    if (ex_wb_halt) begin
                        halted <= 1'b1;
                    end else begin
                        if (ex_wb_we) begin
                            regs[ex_wb_rd] <= ex_wb_res;
                        end
                        retired_count <= retired_count + 32'd1;
                    end
                end

                // --- Stage 3: EX -> WB ---
                if (coh_stall) begin
                    // Freeze EX in place; bubble WB and capture any WB->EX forwarded operands before WB clears
                    ex_wb_valid <= 1'b0;
                    ex_wb_we    <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                    id_ex_v1    <= ex_fwd_v1;
                    id_ex_v2    <= ex_fwd_v2;
                    id_ex_v3    <= ex_fwd_v3;
                end else if (ex_wb_halt) begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end else if (id_ex_valid) begin
                    ex_wb_valid <= 1'b1;
                    ex_wb_we    <= id_ex_we;
                    ex_wb_rd    <= id_ex_rd;
                    ex_wb_res   <= ex_alu_res;
                    ex_wb_halt  <= (id_ex_op == OP_HALT);
                    if (id_ex_op == OP_STORE_L1) begin
                        l1_mem[ex_mem_idx[L1_ADDR_W-1:0]] <= ex_fwd_v1;
                    end
                end else begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_we    <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end

                // --- Stage 2: ID -> EX ---
                if (!coh_stall) begin
                    if (flush_front || stall_id) begin
                        id_ex_valid <= 1'b0;
                        id_ex_we    <= 1'b0;
                    end else if (if_id_valid) begin
                        id_ex_valid <= 1'b1;
                        id_ex_op    <= id_op;
                        id_ex_we    <= id_writes_reg;
                        id_ex_ind   <= id_l1_ind;
                        id_ex_rd    <= id_rd;
                        id_ex_rs1   <= id_rs1;
                        id_ex_rs2   <= id_rs2;
                        id_ex_rs3   <= id_rs3;
                        id_ex_imm   <= id_imm;
                        id_ex_v1    <= id_fwd_v1;
                        id_ex_v2    <= id_fwd_v2;
                        id_ex_v3    <= id_fwd_v3;
                    end else begin
                        id_ex_valid <= 1'b0;
                        id_ex_we    <= 1'b0;
                    end
                end

                // --- Stage 1: IF -> ID ---
                if (!coh_stall) begin
                    if (branch_taken_ex) begin
                        pc          <= id_ex_imm[7:0];
                        if_id_valid <= 1'b0;
                    end else if (halt_in_ex || ex_wb_halt) begin
                        if_id_valid <= 1'b0;
                    end else if (!stall_id) begin
                        if_id_valid <= 1'b1;
                        if_id_instr <= imem[pc[IMEM_ADDR_W-1:0]];
                        pc          <= pc + 8'd1;
                    end
                end
            end
        end
    end
endmodule

// Dual-Core Coherent SoC Top-Level Module
module thermo_cluster_soc #(
    parameter integer DATA_WIDTH         = 64,
    parameter integer ENABLE_FORWARDING  = 1,
    parameter integer IMEM_DEPTH         = 256,
    parameter integer L1_DEPTH           = 128,
    parameter [6:0]   COHERENT_BASE_ADDR = 7'd96,
    parameter integer COH_LINE_COUNT     = 32,
    parameter integer COH_ADDR_W         = 5
) (
    input  wire                  clk,
    input  wire                  rst_n,
    input  wire                  run_en,

    // Core 0 programming ports
    input  wire                  c0_imem_we,
    input  wire [7:0]            c0_imem_waddr,
    input  wire [31:0]           c0_imem_wdata,
    input  wire                  c0_l1_init_we,
    input  wire [6:0]            c0_l1_init_addr,
    input  wire [DATA_WIDTH-1:0] c0_l1_init_wdata,
    input  wire                  c0_reg_init_we,
    input  wire [2:0]            c0_reg_init_addr,
    input  wire [DATA_WIDTH-1:0] c0_reg_init_wdata,

    // Core 1 programming ports
    input  wire                  c1_imem_we,
    input  wire [7:0]            c1_imem_waddr,
    input  wire [31:0]           c1_imem_wdata,
    input  wire                  c1_l1_init_we,
    input  wire [6:0]            c1_l1_init_addr,
    input  wire [DATA_WIDTH-1:0] c1_l1_init_wdata,
    input  wire                  c1_reg_init_we,
    input  wire [2:0]            c1_reg_init_addr,
    input  wire [DATA_WIDTH-1:0] c1_reg_init_wdata,

    // Shared L2 coherent backing SRAM seed port
    input  wire                  l2_init_we,
    input  wire [COH_ADDR_W-1:0] l2_init_addr,
    input  wire [DATA_WIDTH-1:0] l2_init_wdata,

    // Debug readback ports
    input  wire [2:0]            dbg_reg_addr,
    output wire [DATA_WIDTH-1:0] dbg_c0_reg_data,
    output wire [DATA_WIDTH-1:0] dbg_c1_reg_data,
    input  wire [6:0]            dbg_l1_addr,
    output wire [DATA_WIDTH-1:0] dbg_c0_l1_data,
    output wire [DATA_WIDTH-1:0] dbg_c1_l1_data,
    input  wire [COH_ADDR_W-1:0] dbg_l2_addr,
    output wire [DATA_WIDTH-1:0] dbg_l2_data,
    output wire [1:0]            dbg_mesi_c0_state,
    output wire [1:0]            dbg_mesi_c1_state,

    // Cluster execution & hardware MESI telemetry
    output wire                  both_halted,
    output wire [31:0]           c0_cycle_count,
    output wire [31:0]           c1_cycle_count,
    output wire [31:0]           c0_retired_count,
    output wire [31:0]           c1_retired_count,
    output wire [31:0]           c0_stall_count,
    output wire [31:0]           c1_stall_count,
    output wire [31:0]           c0_mem_stall_count,
    output wire [31:0]           c1_mem_stall_count,
    output wire                  mesi_bus_active,
    output wire [31:0]           mesi_bus_txns,
    output wire [31:0]           mesi_invalidations,
    output wire [31:0]           mesi_interventions,
    output wire                  swmr_violation_sticky
);
    // Shared L2 backing SRAM for coherent shared addresses [COHERENT_BASE_ADDR .. L1_DEPTH-1]
    reg [DATA_WIDTH-1:0] l2_mem [0:COH_LINE_COUNT-1];
    assign dbg_l2_data = l2_mem[dbg_l2_addr];

    wire                  c0_req, c0_wr, c0_grant;
    wire                  c1_req, c1_wr, c1_grant;
    wire [COH_ADDR_W-1:0] c0_addr, c1_addr;
    wire [1:0]            c0_state_out, c1_state_out;

    wire [COH_ADDR_W-1:0] bus_addr;
    wire                  bus_wb_c0, bus_wb_c1;
    wire                  bus_fwd_c0_to_c1, bus_fwd_c1_to_c0;
    wire                  c0_refill_en, c1_refill_en;

    wire [DATA_WIDTH-1:0] c0_snoop_rdata;
    wire [DATA_WIDTH-1:0] c1_snoop_rdata;
    wire [DATA_WIDTH-1:0] l2_rdata = l2_mem[bus_addr];

    // Cross-core snooping refill data MUX (dirty peer intervention overrides Shared L2)
    wire [DATA_WIDTH-1:0] c0_refill_data = bus_fwd_c1_to_c0 ? c1_snoop_rdata : l2_rdata;
    wire [DATA_WIDTH-1:0] c1_refill_data = bus_fwd_c0_to_c1 ? c0_snoop_rdata : l2_rdata;

    wire c0_halted, c1_halted;
    assign both_halted = c0_halted && c1_halted;

    // Shared L2 writeback on hardware M->S snooping intervention + programming mode seed
    integer i;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            for (i = 0; i < COH_LINE_COUNT; i = i + 1) begin
                l2_mem[i] <= {DATA_WIDTH{1'b0}};
            end
        end else if (!run_en) begin
            if (l2_init_we) begin
                l2_mem[l2_init_addr] <= l2_init_wdata;
            end
        end else begin
            if (bus_wb_c0) begin
                l2_mem[bus_addr] <= c0_snoop_rdata;
            end else if (bus_wb_c1) begin
                l2_mem[bus_addr] <= c1_snoop_rdata;
            end
        end
    end

    mesi_coherence_ctrl #(
        .LINE_COUNT (COH_LINE_COUNT),
        .ADDR_WIDTH (COH_ADDR_W)
    ) u_mesi_ctrl (
        .clk                   (clk),
        .rst_n                 (rst_n),
        .c0_req                (c0_req),
        .c0_wr                 (c0_wr),
        .c0_addr               (c0_addr),
        .c0_state_out          (c0_state_out),
        .c0_grant              (c0_grant),
        .c1_req                (c1_req),
        .c1_wr                 (c1_wr),
        .c1_addr               (c1_addr),
        .c1_state_out          (c1_state_out),
        .c1_grant              (c1_grant),
        .bus_active            (mesi_bus_active),
        .bus_addr              (bus_addr),
        .bus_wb_c0             (bus_wb_c0),
        .bus_wb_c1             (bus_wb_c1),
        .bus_fwd_c0_to_c1      (bus_fwd_c0_to_c1),
        .bus_fwd_c1_to_c0      (bus_fwd_c1_to_c0),
        .c0_refill_en          (c0_refill_en),
        .c1_refill_en          (c1_refill_en),
        .dbg_line_addr         (dbg_l2_addr),
        .dbg_c0_state          (dbg_mesi_c0_state),
        .dbg_c1_state          (dbg_mesi_c1_state),
        .mesi_bus_txns         (mesi_bus_txns),
        .mesi_invalidations    (mesi_invalidations),
        .mesi_interventions    (mesi_interventions),
        .swmr_violation_sticky (swmr_violation_sticky)
    );

    thermo_core_tile #(
        .DATA_WIDTH         (DATA_WIDTH),
        .ENABLE_FORWARDING  (ENABLE_FORWARDING),
        .IMEM_DEPTH         (IMEM_DEPTH),
        .L1_DEPTH           (L1_DEPTH),
        .COHERENT_BASE_ADDR (COHERENT_BASE_ADDR),
        .COH_ADDR_W         (COH_ADDR_W)
    ) u_core0 (
        .clk             (clk),
        .rst_n           (rst_n),
        .run_en          (run_en),
        .imem_we         (c0_imem_we),
        .imem_waddr      (c0_imem_waddr),
        .imem_wdata      (c0_imem_wdata),
        .l1_init_we      (c0_l1_init_we),
        .l1_init_addr    (c0_l1_init_addr),
        .l1_init_wdata   (c0_l1_init_wdata),
        .reg_init_we     (c0_reg_init_we),
        .reg_init_addr   (c0_reg_init_addr),
        .reg_init_wdata  (c0_reg_init_wdata),
        .coh_req         (c0_req),
        .coh_wr          (c0_wr),
        .coh_addr        (c0_addr),
        .coh_state_in    (c0_state_out),
        .coh_grant       (c0_grant),
        .snoop_raddr     (bus_addr),
        .snoop_rdata     (c0_snoop_rdata),
        .refill_we       (c0_refill_en),
        .refill_addr     (bus_addr),
        .refill_wdata    (c0_refill_data),
        .dbg_reg_addr    (dbg_reg_addr),
        .dbg_reg_data    (dbg_c0_reg_data),
        .dbg_l1_addr     (dbg_l1_addr),
        .dbg_l1_data     (dbg_c0_l1_data),
        .halted          (c0_halted),
        .cycle_count     (c0_cycle_count),
        .stall_count     (c0_stall_count),
        .mem_stall_count (c0_mem_stall_count),
        .retired_count   (c0_retired_count)
    );

    thermo_core_tile #(
        .DATA_WIDTH         (DATA_WIDTH),
        .ENABLE_FORWARDING  (ENABLE_FORWARDING),
        .IMEM_DEPTH         (IMEM_DEPTH),
        .L1_DEPTH           (L1_DEPTH),
        .COHERENT_BASE_ADDR (COHERENT_BASE_ADDR),
        .COH_ADDR_W         (COH_ADDR_W)
    ) u_core1 (
        .clk             (clk),
        .rst_n           (rst_n),
        .run_en          (run_en),
        .imem_we         (c1_imem_we),
        .imem_waddr      (c1_imem_waddr),
        .imem_wdata      (c1_imem_wdata),
        .l1_init_we      (c1_l1_init_we),
        .l1_init_addr    (c1_l1_init_addr),
        .l1_init_wdata   (c1_l1_init_wdata),
        .reg_init_we     (c1_reg_init_we),
        .reg_init_addr   (c1_reg_init_addr),
        .reg_init_wdata  (c1_reg_init_wdata),
        .coh_req         (c1_req),
        .coh_wr          (c1_wr),
        .coh_addr        (c1_addr),
        .coh_state_in    (c1_state_out),
        .coh_grant       (c1_grant),
        .snoop_raddr     (bus_addr),
        .snoop_rdata     (c1_snoop_rdata),
        .refill_we       (c1_refill_en),
        .refill_addr     (bus_addr),
        .refill_wdata    (c1_refill_data),
        .dbg_reg_addr    (dbg_reg_addr),
        .dbg_reg_data    (dbg_c1_reg_data),
        .dbg_l1_addr     (dbg_l1_addr),
        .dbg_l1_data     (dbg_c1_l1_data),
        .halted          (c1_halted),
        .cycle_count     (c1_cycle_count),
        .stall_count     (c1_stall_count),
        .mem_stall_count (c1_mem_stall_count),
        .retired_count   (c1_retired_count)
    );
endmodule
