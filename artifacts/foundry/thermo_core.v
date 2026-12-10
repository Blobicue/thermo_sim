// Synthesizable Multi-Cycle 4-Stage Pipelined Processor: thermo_core (v0.4.0)
// Architecture: IF -> ID -> EX -> WB | 8 Vector Regs | 64-Entry IMEM | 16-Line L1 SRAM
// Hardware Features: Parameterized WB->ID & WB->EX Bypass Forwarding (0 RAW Stalls),
//                    32-bit Lane Kogge-Stone Parallel-Prefix Adder & Barrel Rotators,
//                    Taken-Branch Pipeline Flush, Retirement Trace Ports
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus Verilog -g2001 -Wall, Yosys+ABC clean)
`timescale 1ns/1ps

module thermo_core #(
    parameter integer DATA_WIDTH = 64,
    parameter integer ENABLE_FORWARDING = 1
) (
    input  wire                  clk,
    input  wire                  rst_n,
    input  wire                  run_en,

    // Instruction memory programming port (64 x 32-bit)
    input  wire                  imem_we,
    input  wire [5:0]            imem_waddr,
    input  wire [31:0]           imem_wdata,

    // L1 SRAM seed/programming port (16 x DATA_WIDTH)
    input  wire                  l1_init_we,
    input  wire [3:0]            l1_init_addr,
    input  wire [DATA_WIDTH-1:0] l1_init_wdata,

    // Register file seed/programming port (8 x DATA_WIDTH)
    input  wire                  reg_init_we,
    input  wire [2:0]            reg_init_addr,
    input  wire [DATA_WIDTH-1:0] reg_init_wdata,

    // Debug/verification readback ports
    input  wire [2:0]            dbg_reg_addr,
    output wire [DATA_WIDTH-1:0] dbg_reg_data,
    input  wire [3:0]            dbg_l1_addr,
    output wire [DATA_WIDTH-1:0] dbg_l1_data,

    // Per-retirement verification trace outputs
    output reg                   retire_valid,
    output reg  [5:0]            retire_pc,
    output reg  [3:0]            retire_op,
    output reg                   retire_we,
    output reg  [2:0]            retire_rd,
    output reg  [DATA_WIDTH-1:0] retire_val,
    output reg                   retire_store,
    output reg  [3:0]            retire_l1_addr,
    output reg  [DATA_WIDTH-1:0] retire_l1_val,

    // Execution counters & halt flag
    output reg                   halted,
    output reg  [31:0]           cycle_count,
    output reg  [31:0]           stall_count,
    output reg  [31:0]           retired_count
);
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
    localparam [3:0] OP_HALT       = 4'hF;

    // Architectural memories & register file
    reg [31:0]           imem   [0:63];
    reg [DATA_WIDTH-1:0] l1_mem [0:15];
    reg [DATA_WIDTH-1:0] regs   [0:7];

    assign dbg_reg_data = regs[dbg_reg_addr];
    assign dbg_l1_data  = l1_mem[dbg_l1_addr];

    // Fetch PC (6-bit for 64-entry IMEM)
    reg [5:0] pc;

    // IF/ID pipeline registers
    reg        if_id_valid;
    reg [5:0]  if_id_pc;
    reg [31:0] if_id_instr;

    // ID stage decode wires
    wire [3:0]  id_op  = if_id_instr[31:28];
    wire [2:0]  id_rd  = if_id_instr[27:25];
    wire [2:0]  id_rs1 = if_id_instr[24:22];
    wire [2:0]  id_rs2 = if_id_instr[21:19];
    wire [2:0]  id_rs3 = if_id_instr[18:16];
    wire [5:0]  id_imm = if_id_instr[5:0];
    /* verilator lint_off UNUSEDSIGNAL */
    wire [9:0]  id_imm_reserved = if_id_instr[15:6];
    /* verilator lint_on UNUSEDSIGNAL */

    wire id_writes_reg = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                         (id_op == OP_VEC_OR)     || (id_op == OP_VEC_SLL)    ||
                         (id_op == OP_VEC_SRL)    || (id_op == OP_VEC_BLEND)  ||
                         (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_ROTL32) ||
                         (id_op == OP_VEC_ROTR32) || (id_op == OP_LOAD_L1);

    wire id_uses_rs1 = (id_op == OP_VEC_AND)    || (id_op == OP_VEC_XOR)    ||
                       (id_op == OP_VEC_OR)     || (id_op == OP_VEC_SLL)    ||
                       (id_op == OP_VEC_SRL)    || (id_op == OP_VEC_BLEND)  ||
                       (id_op == OP_VEC_ADD32)  || (id_op == OP_VEC_ROTL32) ||
                       (id_op == OP_VEC_ROTR32) || (id_op == OP_STORE_L1)   ||
                       (id_op == OP_JNZ);

    wire id_uses_rs2 = (id_op == OP_VEC_AND)   || (id_op == OP_VEC_XOR) ||
                       (id_op == OP_VEC_OR)    || (id_op == OP_VEC_BLEND) ||
                       (id_op == OP_VEC_ADD32);

    wire id_uses_rs3 = (id_op == OP_VEC_BLEND);

    // ID/EX pipeline registers
    reg                  id_ex_valid;
    reg [5:0]            id_ex_pc;
    reg [3:0]            id_ex_op;
    reg                  id_ex_we;
    reg [2:0]            id_ex_rd;
    reg [2:0]            id_ex_rs1;
    reg [2:0]            id_ex_rs2;
    reg [2:0]            id_ex_rs3;
    reg [5:0]            id_ex_imm;
    reg [DATA_WIDTH-1:0] id_ex_v1;
    reg [DATA_WIDTH-1:0] id_ex_v2;
    reg [DATA_WIDTH-1:0] id_ex_v3;

    // EX/WB pipeline registers
    reg                  ex_wb_valid;
    reg [5:0]            ex_wb_pc;
    reg [3:0]            ex_wb_op;
    reg                  ex_wb_we;
    reg [2:0]            ex_wb_rd;
    reg [DATA_WIDTH-1:0] ex_wb_res;
    reg                  ex_wb_store;
    reg [3:0]            ex_wb_l1_addr;
    reg [DATA_WIDTH-1:0] ex_wb_l1_val;
    reg                  ex_wb_halt;

    // RAW hazard detection across EX and WB stages (active only when ENABLE_FORWARDING == 0)
    wire hazard_ex = id_ex_valid && id_ex_we && (
        (id_uses_rs1 && (id_rs1 == id_ex_rd)) ||
        (id_uses_rs2 && (id_rs2 == id_ex_rd)) ||
        (id_uses_rs3 && (id_rs3 == id_ex_rd))
    );
    wire hazard_wb = ex_wb_valid && ex_wb_we && (
        (id_uses_rs1 && (id_rs1 == ex_wb_rd)) ||
        (id_uses_rs2 && (id_rs2 == ex_wb_rd)) ||
        (id_uses_rs3 && (id_rs3 == ex_wb_rd))
    );
    wire stall_id = (ENABLE_FORWARDING == 0) && if_id_valid && (hazard_ex || hazard_wb);

    // WB -> ID bypass forwarding (handles distance-2 RAW hazards cleanly on simultaneous WB commit)
    wire [DATA_WIDTH-1:0] id_fwd_v1 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_rs1))
            ? ex_wb_res : regs[id_rs1];
    wire [DATA_WIDTH-1:0] id_fwd_v2 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_rs2))
            ? ex_wb_res : regs[id_rs2];
    wire [DATA_WIDTH-1:0] id_fwd_v3 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_rs3))
            ? ex_wb_res : regs[id_rs3];

    // WB -> EX bypass forwarding (handles distance-1 back-to-back ALU/LOAD/STORE/JNZ hazards with 0 stalls)
    wire [DATA_WIDTH-1:0] ex_fwd_v1 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_ex_rs1))
            ? ex_wb_res : id_ex_v1;
    wire [DATA_WIDTH-1:0] ex_fwd_v2 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_ex_rs2))
            ? ex_wb_res : id_ex_v2;
    wire [DATA_WIDTH-1:0] ex_fwd_v3 =
        ((ENABLE_FORWARDING != 0) && ex_wb_valid && ex_wb_we && (ex_wb_rd == id_ex_rs3))
            ? ex_wb_res : id_ex_v3;

    // EX stage combinational execution
    wire [5:0]            ex_shift_amt    = id_ex_imm[5:0];
    wire [4:0]            ex_rot_amt      = id_ex_imm[4:0];
    wire [4:0]            ex_rot_inv      = 5'd0 - ex_rot_amt;
    wire [3:0]            ex_mem_idx      = id_ex_imm[3:0];
    wire [DATA_WIDTH-1:0] ex_l1_rdata     = l1_mem[ex_mem_idx];
    wire                  branch_taken_ex = id_ex_valid && (id_ex_op == OP_JNZ) && (|ex_fwd_v1);
    wire                  halt_in_ex      = id_ex_valid && (id_ex_op == OP_HALT);
    wire                  flush_front     = branch_taken_ex || halt_in_ex || ex_wb_halt;

    // 32-bit lane SIMD Kogge-Stone parallel-prefix adders + barrel rotators (O(log 32) = 5 logic levels)
    wire [DATA_WIDTH-1:0] ex_add32_res;
    wire [DATA_WIDTH-1:0] ex_rotl32_res;
    wire [DATA_WIDTH-1:0] ex_rotr32_res;

    genvar lane;
    generate
        for (lane = 0; lane < (DATA_WIDTH / 32); lane = lane + 1) begin : gen_lane32
            wire [31:0] lane_a = ex_fwd_v1[lane*32 + 31 : lane*32];
            wire [31:0] lane_b = ex_fwd_v2[lane*32 + 31 : lane*32];

            // 5-stage Kogge-Stone parallel-prefix adder (mod 2^32) for high-frequency 5nm timing closure
            wire [31:0] ks_p0 = lane_a ^ lane_b;
            wire [30:0] ks_g0 = lane_a[30:0] & lane_b[30:0];
            wire [30:0] ks_g1 = ks_g0 | (ks_p0[30:0] & {ks_g0[29:0], 1'b0});
            wire [30:0] ks_p1 = ks_p0[30:0] & {ks_p0[29:0], 1'b0};
            wire [30:0] ks_g2 = ks_g1 | (ks_p1 & {ks_g1[28:0], 2'b0});
            wire [30:0] ks_p2 = ks_p1 & {ks_p1[28:0], 2'b0};
            wire [30:0] ks_g3 = ks_g2 | (ks_p2 & {ks_g2[26:0], 4'b0});
            wire [30:0] ks_p3 = ks_p2 & {ks_p2[26:0], 4'b0};
            wire [30:0] ks_g4 = ks_g3 | (ks_p3 & {ks_g3[22:0], 8'b0});
            wire [30:0] ks_p4 = ks_p3 & {ks_p3[22:0], 8'b0};
            wire [30:0] ks_g5 = ks_g4 | (ks_p4 & {ks_g4[14:0], 16'b0});
            assign ex_add32_res[lane*32 + 31 : lane*32] = ks_p0 ^ {ks_g5, 1'b0};

            // 32-bit lane left & right barrel rotators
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
            OP_VEC_ADD32:  ex_alu_res = ex_add32_res;
            OP_VEC_ROTL32: ex_alu_res = ex_rotl32_res;
            OP_VEC_ROTR32: ex_alu_res = ex_rotr32_res;
            OP_LOAD_L1:    ex_alu_res = ex_l1_rdata;
            default:       ex_alu_res = {DATA_WIDTH{1'b0}};
        endcase
    end

    integer idx;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            pc             <= 6'd0;
            if_id_valid    <= 1'b0;
            if_id_pc       <= 6'd0;
            if_id_instr    <= 32'd0;
            id_ex_valid    <= 1'b0;
            id_ex_pc       <= 6'd0;
            id_ex_op       <= OP_NOP;
            id_ex_we       <= 1'b0;
            id_ex_rd       <= 3'd0;
            id_ex_rs1      <= 3'd0;
            id_ex_rs2      <= 3'd0;
            id_ex_rs3      <= 3'd0;
            id_ex_imm      <= 6'd0;
            id_ex_v1       <= {DATA_WIDTH{1'b0}};
            id_ex_v2       <= {DATA_WIDTH{1'b0}};
            id_ex_v3       <= {DATA_WIDTH{1'b0}};
            ex_wb_valid    <= 1'b0;
            ex_wb_pc       <= 6'd0;
            ex_wb_op       <= OP_NOP;
            ex_wb_we       <= 1'b0;
            ex_wb_rd       <= 3'd0;
            ex_wb_res      <= {DATA_WIDTH{1'b0}};
            ex_wb_store    <= 1'b0;
            ex_wb_l1_addr  <= 4'd0;
            ex_wb_l1_val   <= {DATA_WIDTH{1'b0}};
            ex_wb_halt     <= 1'b0;
            retire_valid   <= 1'b0;
            retire_pc      <= 6'd0;
            retire_op      <= OP_NOP;
            retire_we      <= 1'b0;
            retire_rd      <= 3'd0;
            retire_val     <= {DATA_WIDTH{1'b0}};
            retire_store   <= 1'b0;
            retire_l1_addr <= 4'd0;
            retire_l1_val  <= {DATA_WIDTH{1'b0}};
            halted         <= 1'b0;
            cycle_count    <= 32'd0;
            stall_count    <= 32'd0;
            retired_count  <= 32'd0;
            for (idx = 0; idx < 64; idx = idx + 1) begin
                imem[idx] <= 32'd0;
            end
            for (idx = 0; idx < 16; idx = idx + 1) begin
                l1_mem[idx] <= {DATA_WIDTH{1'b0}};
            end
            for (idx = 0; idx < 8; idx = idx + 1) begin
                regs[idx] <= {DATA_WIDTH{1'b0}};
            end
        end else begin
            // Default: retire pulse is 1 cycle wide
            retire_valid <= 1'b0;
            retire_we    <= 1'b0;
            retire_store <= 1'b0;

            if (!run_en) begin
                // Programming/seeding mode prior to execution
                if (imem_we) begin
                    imem[imem_waddr] <= imem_wdata;
                end
                if (l1_init_we) begin
                    l1_mem[l1_init_addr] <= l1_init_wdata;
                end
                if (reg_init_we) begin
                    regs[reg_init_addr] <= reg_init_wdata;
                end
            end else if (!halted) begin
                cycle_count <= cycle_count + 32'd1;
                if (stall_id && !flush_front) begin
                    stall_count <= stall_count + 32'd1;
                end

                // --- Stage 4: WB (Commit & Retirement Trace) ---
                if (ex_wb_valid) begin
                    if (ex_wb_halt) begin
                        halted <= 1'b1;
                    end else begin
                        if (ex_wb_we) begin
                            regs[ex_wb_rd] <= ex_wb_res;
                        end
                        retire_valid   <= 1'b1;
                        retire_pc      <= ex_wb_pc;
                        retire_op      <= ex_wb_op;
                        retire_we      <= ex_wb_we;
                        retire_rd      <= ex_wb_rd;
                        retire_val     <= ex_wb_res;
                        retire_store   <= ex_wb_store;
                        retire_l1_addr <= ex_wb_l1_addr;
                        retire_l1_val  <= ex_wb_l1_val;
                        retired_count  <= retired_count + 32'd1;
                    end
                end

                // --- Stage 3: EX -> WB ---
                if (ex_wb_halt) begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end else if (id_ex_valid) begin
                    ex_wb_valid   <= 1'b1;
                    ex_wb_pc      <= id_ex_pc;
                    ex_wb_op      <= id_ex_op;
                    ex_wb_we      <= id_ex_we;
                    ex_wb_rd      <= id_ex_rd;
                    ex_wb_res     <= ex_alu_res;
                    ex_wb_store   <= (id_ex_op == OP_STORE_L1);
                    ex_wb_l1_addr <= ex_mem_idx;
                    ex_wb_l1_val  <= ex_fwd_v1;
                    ex_wb_halt    <= (id_ex_op == OP_HALT);
                    if (id_ex_op == OP_STORE_L1) begin
                        l1_mem[ex_mem_idx] <= ex_fwd_v1;
                    end
                end else begin
                    ex_wb_valid <= 1'b0;
                    ex_wb_we    <= 1'b0;
                    ex_wb_store <= 1'b0;
                    ex_wb_halt  <= 1'b0;
                end

                // --- Stage 2: ID -> EX ---
                if (flush_front || stall_id) begin
                    id_ex_valid <= 1'b0;
                    id_ex_we    <= 1'b0;
                end else if (if_id_valid) begin
                    id_ex_valid <= 1'b1;
                    id_ex_pc    <= if_id_pc;
                    id_ex_op    <= id_op;
                    id_ex_we    <= id_writes_reg;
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

                // --- Stage 1: IF -> ID ---
                if (branch_taken_ex) begin
                    pc          <= id_ex_imm[5:0];
                    if_id_valid <= 1'b0;
                end else if (halt_in_ex || ex_wb_halt) begin
                    if_id_valid <= 1'b0;
                end else if (!stall_id) begin
                    if_id_valid <= 1'b1;
                    if_id_pc    <= pc;
                    if_id_instr <= imem[pc];
                    pc          <= pc + 6'd1;
                end
            end
        end
    end
endmodule
