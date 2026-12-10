//! Exhaustive Yosys SAT Formal Equivalence Proofs & ABC Standard-Cell Timing/Area (`yosys_sat`)
//!
//! Bridges the semantic gap between Rust/Lean specifications and synthesized gate-level Verilog:
//! 1. Generates golden behavioral Verilog specification modules for every `RtlDatapathSpec`
//!    so Yosys `equiv_make` + `equiv_simple` / `equiv_induct` + `equiv_status -assert` proves
//!    bit-exact equivalence across ALL 2^512 / 2^1024 / 2^1536 possible input states.
//! 2. Generates an exhaustive 2^1536 SAT involution miter proving on the actual Verilog netlist
//!    that two cascaded `sub_landauer_reversible_alu_512_proven` stages are strictly the identity.
//! 3. Parses real `yosys` + `abc -liberty artifacts/pdk/thermo_cmos5.lib` post-mapping cell area
//!    (um^2), cell count, and critical-path arrival delay (ps) for comparison against
//!    `TacticMorphogenesisEngine` timing budgets.

use crate::formal::tactic_morphogenesis::RtlDatapathSpec;

/// Parsed standard-cell mapping report from `yosys` + `abc -liberty thermo_cmos5.lib`
#[derive(Debug, Clone)]
pub struct StdCellMappingReport {
    pub module_name: String,
    pub total_cells: usize,
    pub dff_cells: usize,
    pub chip_area_um2: f64,
    pub abc_delay_ps: Option<f64>,
    pub abc_levels: Option<usize>,
}

/// Emit an independent golden behavioral specification Verilog module for Yosys formal equivalence
pub fn emit_golden_spec_verilog(module_name: &str, lanes: usize, spec: RtlDatapathSpec) -> String {
    let lanes = lanes.max(1);
    match spec {
        RtlDatapathSpec::StreamPredictor => format!(
            "`timescale 1ns/1ps\n\
             module {m}_golden #(\n\
                 parameter integer NUM_VECTOR_LANES = {l}\n\
             ) (\n\
                 input  wire                        clk,\n\
                 input  wire                        rst_n,\n\
                 input  wire                        valid_in,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] in_a,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] in_b,\n\
                 output reg                         valid_out,\n\
                 output reg  [NUM_VECTOR_LANES*64-1:0] out_vector\n\
             );\n\
                 localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;\n\
                 // Algebraic golden spec: (a ^ b) | (a & b) == (a | b) for all 2^1024 inputs\n\
                 always @(posedge clk or negedge rst_n) begin\n\
                     if (!rst_n) begin\n\
                         valid_out  <= 1'b0;\n\
                         out_vector <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                     end else begin\n\
                         valid_out  <= valid_in;\n\
                         out_vector <= in_a | in_b;\n\
                     end\n\
                 end\n\
             endmodule\n",
            m = module_name,
            l = lanes
        ),
        RtlDatapathSpec::ReversibleAlu => format!(
            "`timescale 1ns/1ps\n\
             module {m}_golden #(\n\
                 parameter integer NUM_VECTOR_LANES = {l}\n\
             ) (\n\
                 input  wire                        clk,\n\
                 input  wire                        rst_n,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] in_a,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] in_b,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] in_c,\n\
                 output reg  [NUM_VECTOR_LANES*64-1:0] out_a,\n\
                 output reg  [NUM_VECTOR_LANES*64-1:0] out_b,\n\
                 output reg  [NUM_VECTOR_LANES*64-1:0] out_c\n\
             );\n\
                 localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;\n\
                 // Golden Toffoli CCNOT spec expressed via De Morgan MUX form\n\
                 wire [VECTOR_WIDTH-1:0] ctrl = ~((~in_a) | (~in_b));\n\
                 wire [VECTOR_WIDTH-1:0] gold_c = (in_c & ~ctrl) | (~in_c & ctrl);\n\
                 always @(posedge clk or negedge rst_n) begin\n\
                     if (!rst_n) begin\n\
                         out_a <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                         out_b <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                         out_c <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                     end else begin\n\
                         out_a <= in_a;\n\
                         out_b <= in_b;\n\
                         out_c <= gold_c;\n\
                     end\n\
                 end\n\
             endmodule\n",
            m = module_name,
            l = lanes
        ),
        RtlDatapathSpec::CxlReduction => format!(
            "`timescale 1ns/1ps\n\
             module {m}_golden #(\n\
                 parameter integer NUM_VECTOR_LANES = {l}\n\
             ) (\n\
                 input  wire                        clk,\n\
                 input  wire                        rst_n,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] flit_a,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] flit_b,\n\
                 output reg                         parity_out,\n\
                 output reg  [NUM_VECTOR_LANES*64-1:0] out_vector\n\
             );\n\
                 localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;\n\
                 wire [VECTOR_WIDTH-1:0] diff = (flit_a & ~flit_b) | (~flit_a & flit_b);\n\
                 always @(posedge clk or negedge rst_n) begin\n\
                     if (!rst_n) begin\n\
                         parity_out <= 1'b0;\n\
                         out_vector <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                     end else begin\n\
                         parity_out <= (^flit_a) ^ (^flit_b);\n\
                         out_vector <= diff;\n\
                     end\n\
                 end\n\
             endmodule\n",
            m = module_name,
            l = lanes
        ),
        RtlDatapathSpec::PacketClassifier => format!(
            "`timescale 1ns/1ps\n\
             module {m}_golden #(\n\
                 parameter integer NUM_VECTOR_LANES = {l}\n\
             ) (\n\
                 input  wire                        clk,\n\
                 input  wire                        rst_n,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] header_bits,\n\
                 input  wire [NUM_VECTOR_LANES*64-1:0] rule_mask,\n\
                 output reg                         match_hit,\n\
                 output reg  [NUM_VECTOR_LANES*64-1:0] out_vector\n\
             );\n\
                 localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;\n\
                 wire [VECTOR_WIDTH-1:0] masked = ~((~header_bits) | (~rule_mask));\n\
                 always @(posedge clk or negedge rst_n) begin\n\
                     if (!rst_n) begin\n\
                         match_hit  <= 1'b0;\n\
                         out_vector <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                     end else begin\n\
                         match_hit  <= (masked != {{VECTOR_WIDTH{{1'b0}}}});\n\
                         out_vector <= masked;\n\
                     end\n\
                 end\n\
             endmodule\n",
            m = module_name,
            l = lanes
        ),
        RtlDatapathSpec::VectorXorMask => format!(
            "`timescale 1ns/1ps\n\
             module {m}_golden #(\n\
                 parameter integer NUM_VECTOR_LANES = {l}\n\
             ) (\n\
                 input  wire        clk,\n\
                 input  wire        rst_n,\n\
                 input  wire [{msb}:0] in_vector,\n\
                 output reg  [{msb}:0] out_vector\n\
             );\n\
                 localparam integer VECTOR_WIDTH = NUM_VECTOR_LANES * 64;\n\
                 wire [VECTOR_WIDTH-1:0] mask = {{NUM_VECTOR_LANES{{64'h5555555555555555}}}};\n\
                 always @(posedge clk or negedge rst_n) begin\n\
                     if (!rst_n) begin\n\
                         out_vector <= {{VECTOR_WIDTH{{1'b0}}}};\n\
                     end else begin\n\
                         out_vector <= (in_vector & ~mask) | (~in_vector & mask);\n\
                     end\n\
                 end\n\
             endmodule\n",
            m = module_name,
            l = lanes,
            msb = lanes * 64 - 1
        ),
    }
}

/// Emit an exhaustive 2^1536 SAT miter proving that cascading two
/// `sub_landauer_reversible_alu_512_proven` stages is strictly the identity map on all
/// 512-bit triplets `(in_a, in_b, in_c)` (zero bit erasure across all 2^1536 input states).
pub fn emit_reversible_alu_involution_miter(module_name: &str, lanes: usize) -> String {
    let lanes = lanes.max(1);
    format!(
        "`timescale 1ns/1ps\n\
         // Exhaustive 2^(3*64*NUM_VECTOR_LANES) SAT Involution Proof Miter\n\
         // Proves Toffoli(Toffoli(in_a, in_b, in_c)) === (in_a, in_b, in_c) for ALL bit vectors.\n\
         module miter_{m}_involution #(\n\
             parameter integer NUM_VECTOR_LANES = {l}\n\
         ) (\n\
             input  wire                        clk,\n\
             input  wire                        rst_n,\n\
             input  wire [NUM_VECTOR_LANES*64-1:0] in_a,\n\
             input  wire [NUM_VECTOR_LANES*64-1:0] in_b,\n\
             input  wire [NUM_VECTOR_LANES*64-1:0] in_c,\n\
             output wire                        involution_holds\n\
         );\n\
             localparam integer W = NUM_VECTOR_LANES * 64;\n\
             wire [W-1:0] mid_a, mid_b, mid_c;\n\
             wire [W-1:0] fin_a, fin_b, fin_c;\n\
             reg  [W-1:0] ref_a_d1, ref_b_d1, ref_c_d1;\n\
             reg  [W-1:0] ref_a_d2, ref_b_d2, ref_c_d2;\n\n\
             {m}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) stage1 (\n\
                 .clk(clk), .rst_n(rst_n),\n\
                 .in_a(in_a), .in_b(in_b), .in_c(in_c),\n\
                 .out_a(mid_a), .out_b(mid_b), .out_c(mid_c)\n\
             );\n\n\
             {m}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) stage2 (\n\
                 .clk(clk), .rst_n(rst_n),\n\
                 .in_a(mid_a), .in_b(mid_b), .in_c(mid_c),\n\
                 .out_a(fin_a), .out_b(fin_b), .out_c(fin_c)\n\
             );\n\n\
             // 2-cycle reference delay line matching stage1 + stage2 latency\n\
             always @(posedge clk or negedge rst_n) begin\n\
                 if (!rst_n) begin\n\
                     ref_a_d1 <= {{W{{1'b0}}}}; ref_b_d1 <= {{W{{1'b0}}}}; ref_c_d1 <= {{W{{1'b0}}}};\n\
                     ref_a_d2 <= {{W{{1'b0}}}}; ref_b_d2 <= {{W{{1'b0}}}}; ref_c_d2 <= {{W{{1'b0}}}};\n\
                 end else begin\n\
                     ref_a_d1 <= in_a;     ref_b_d1 <= in_b;     ref_c_d1 <= in_c;\n\
                     ref_a_d2 <= ref_a_d1; ref_b_d2 <= ref_b_d1; ref_c_d2 <= ref_c_d1;\n\
                 end\n\
             end\n\n\
             assign involution_holds = (fin_a == ref_a_d2) && (fin_b == ref_b_d2) && (fin_c == ref_c_d2);\n\
         endmodule\n",
        m = module_name,
        l = lanes
    )
}

/// Emit standalone IEEE 1364-2001 proven + golden Verilog modules for Yosys SAT exhaustive
/// equivalence proof of `ThermoCore`'s 5-stage Kogge-Stone 32-bit add/sub unit across all 2^65 inputs.
pub fn emit_thermo_core_kogge_stone_sat_verilog() -> String {
    r#"`timescale 1ns/1ps
// Exhaustive 2^65 Yosys SAT Proof: ThermoCore 5-Stage Kogge-Stone 32-bit Add/Sub Unit
// Proves kogge_stone_addsub32_proven === (sub_mode ? (a - b) : (a + b)) for ALL (a, b, sub_mode).
module kogge_stone_addsub32_proven (
    input  wire [31:0] a,
    input  wire [31:0] b,
    input  wire        sub_mode,
    output wire [31:0] result
);
    wire [31:0] b_eff = sub_mode ? ~b : b;
    wire [31:0] ks_p0 = a ^ b_eff;
    wire [30:0] ks_g0 = a[30:0] & b_eff[30:0];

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

    wire [30:0] ks_carry_hi = ks_g5 | (ks_p5 & {31{sub_mode}});
    assign result = ks_p0 ^ {ks_carry_hi, sub_mode};
endmodule

module kogge_stone_addsub32_golden (
    input  wire [31:0] a,
    input  wire [31:0] b,
    input  wire        sub_mode,
    output wire [31:0] result
);
    assign result = sub_mode ? (a - b) : (a + b);
endmodule
"#
    .to_string()
}

/// Emit standalone IEEE 1364-2001 proven + golden Verilog modules for Yosys SAT exhaustive
/// equivalence proof of `ThermoCore`'s 32-bit left & right barrel rotators across all 2^38 inputs.
pub fn emit_thermo_core_rot32_sat_verilog() -> String {
    r#"`timescale 1ns/1ps
// Exhaustive 2^38 Yosys SAT Proof: ThermoCore 32-bit Left/Right Barrel Rotator
// Proves rot32_proven === bit-exact cyclic shift across ALL (val, rot_amt, is_right).
module rot32_proven (
    input  wire [31:0] val,
    input  wire [4:0]  rot_amt,
    input  wire        is_right,
    output wire [31:0] result
);
    wire [4:0] rot_inv = 5'd0 - rot_amt;
    wire [31:0] rotl = (rot_amt == 5'd0) ? val : ((val << rot_amt) | (val >> rot_inv));
    wire [31:0] rotr = (rot_amt == 5'd0) ? val : ((val >> rot_amt) | (val << rot_inv));
    assign result = is_right ? rotr : rotl;
endmodule

module rot32_golden (
    input  wire [31:0] val,
    input  wire [4:0]  rot_amt,
    input  wire        is_right,
    output wire [31:0] result
);
    // Reference 64-bit doubled-word cyclic window extraction
    wire [63:0] doubled = {val, val};
    wire [63:0] shifted_right = doubled >> rot_amt;
    wire [63:0] shifted_left  = doubled << rot_amt;
    /* verilator lint_off UNUSEDSIGNAL */
    wire [31:0] unused_hi = shifted_right[63:32];
    wire [31:0] unused_lo = shifted_left[31:0];
    /* verilator lint_on UNUSEDSIGNAL */
    assign result = is_right ? shifted_right[31:0] : shifted_left[63:32];
endmodule
"#
    .to_string()
}

/// Emit standalone IEEE 1364-2001 proven + golden Verilog modules for Yosys SAT exhaustive
/// equivalence proof of `ThermoCore`'s cascaded WB->ID & WB->EX bypass forwarding priority logic.
pub fn emit_thermo_core_forwarding_sat_verilog() -> String {
    r#"`timescale 1ns/1ps
// Exhaustive Yosys SAT Proof: ThermoCore Cascaded WB->ID & WB->EX Bypass Forwarding Priority
// Proves that for any register file value `rf_val`, older WB commit (i0), and younger WB commit (i1),
// the cascaded bypass network selects the exact sequential architectural register value.
module forwarding_unit_proven (
    input  wire [63:0] rf_val,
    input  wire        i0_valid,
    input  wire        i0_we,
    input  wire [2:0]  i0_rd,
    input  wire [63:0] i0_val,
    input  wire        i1_valid,
    input  wire        i1_we,
    input  wire [2:0]  i1_rd,
    input  wire [63:0] i1_val,
    input  wire [2:0]  rs,
    output wire [63:0] ex_operand
);
    // Stage 2 (WB -> ID): latches older instruction i0 if committing to rs
    wire [63:0] id_fwd = (i0_valid && i0_we && (i0_rd == rs)) ? i0_val : rf_val;
    // Stage 3 (WB -> EX): younger instruction i1 strictly overrides id_fwd if writing rs
    assign ex_operand  = (i1_valid && i1_we && (i1_rd == rs)) ? i1_val : id_fwd;
endmodule

module forwarding_unit_golden (
    input  wire [63:0] rf_val,
    input  wire        i0_valid,
    input  wire        i0_we,
    input  wire [2:0]  i0_rd,
    input  wire [63:0] i0_val,
    input  wire        i1_valid,
    input  wire        i1_we,
    input  wire [2:0]  i1_rd,
    input  wire [63:0] i1_val,
    input  wire [2:0]  rs,
    output reg  [63:0] ex_operand
);
    // Sequential architectural specification: execute i0, then execute i1, then read rs
    reg [63:0] arch_reg;
    always @(*) begin
        arch_reg = rf_val;
        if (i0_valid && i0_we && (i0_rd == rs)) begin
            arch_reg = i0_val;
        end
        if (i1_valid && i1_we && (i1_rd == rs)) begin
            arch_reg = i1_val;
        end
        ex_operand = arch_reg;
    end
endmodule
"#
    .to_string()
}

/// Parse real Yosys `stat -liberty` + `abc -liberty` output into structured timing & area metrics
pub fn parse_yosys_abc_report(
    module_name: &str,
    yosys_output: &str,
) -> Option<StdCellMappingReport> {
    let mut total_cells: Option<usize> = None;
    let mut dff_cells: usize = 0;
    let mut chip_area_um2: f64 = 0.0;
    let mut abc_delay_ps: Option<f64> = None;
    let mut abc_levels: Option<usize> = None;

    for line in yosys_output.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Number of cells:")
            && let Ok(n) = rest.trim().parse::<usize>()
        {
            total_cells = Some(n);
            continue;
        }
        if let Some(idx) = trimmed.find("Chip area for module")
            && let Some(colon) = trimmed[idx..].rfind(':')
            && let Ok(area) = trimmed[idx + colon + 1..].trim().parse::<f64>()
        {
            chip_area_um2 = area;
            continue;
        }
        // Parse `DFFR_X1  513` or `DFF_X1  513`
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() == 2
            && (parts[0].contains("DFF") || parts[0].contains("dff"))
            && let Ok(count) = parts[1].parse::<usize>()
        {
            dff_cells += count;
        }
        // Parse ABC timing line: e.g. `ABC: ... Delay =   14.20 ps ...` or `lev =  2`
        if trimmed.contains("Delay =")
            && let Some(pos) = trimmed.find("Delay =")
        {
            let after = trimmed[pos + "Delay =".len()..].trim();
            if let Some(tok) = after.split_whitespace().next()
                && let Ok(d) = tok.parse::<f64>()
            {
                abc_delay_ps = Some(d);
            }
        }
        if trimmed.contains("lev =")
            && let Some(pos) = trimmed.find("lev =")
        {
            let after = trimmed[pos + "lev =".len()..].trim();
            if let Some(tok) = after.split_whitespace().next()
                && let Ok(l) = tok.parse::<usize>()
            {
                abc_levels = Some(l);
            }
        }
    }

    Some(StdCellMappingReport {
        module_name: module_name.to_string(),
        total_cells: total_cells?,
        dff_cells,
        chip_area_um2,
        abc_delay_ps,
        abc_levels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_golden_specs_and_involution_miter_emit_clean_verilog() {
        for (name, spec) in [
            (
                "aether_stream_predictor_512",
                RtlDatapathSpec::StreamPredictor,
            ),
            (
                "sub_landauer_reversible_alu_512",
                RtlDatapathSpec::ReversibleAlu,
            ),
            (
                "cluster_cxl_mesh_crossbar_16s",
                RtlDatapathSpec::CxlReduction,
            ),
            (
                "nic_100gbe_packet_classifier",
                RtlDatapathSpec::PacketClassifier,
            ),
        ] {
            let v = emit_golden_spec_verilog(name, 8, spec);
            assert!(v.contains(&format!("module {}_golden", name)));
            assert!(v.contains("endmodule"));
        }

        let miter = emit_reversible_alu_involution_miter("sub_landauer_reversible_alu_512", 8);
        assert!(miter.contains("module miter_sub_landauer_reversible_alu_512_involution"));
        assert!(miter.contains("involution_holds"));

        let ks = emit_thermo_core_kogge_stone_sat_verilog();
        assert!(ks.contains("module kogge_stone_addsub32_proven"));
        assert!(ks.contains("module kogge_stone_addsub32_golden"));

        let rot = emit_thermo_core_rot32_sat_verilog();
        assert!(rot.contains("module rot32_proven"));
        assert!(rot.contains("module rot32_golden"));

        let fwd = emit_thermo_core_forwarding_sat_verilog();
        assert!(fwd.contains("module forwarding_unit_proven"));
        assert!(fwd.contains("module forwarding_unit_golden"));
    }

    #[test]
    fn test_parse_yosys_abc_report_extracts_cells_area_and_delay() {
        let sample = r#"
ABC: Mapping (K=4)  :  i/o = 1025/ 513  and = 512  Area = 30.72  Delay = 14.20 ps  lev = 2
=== aether_stream_predictor_512_proven ===
   Number of cells:                1025
     DFFR_X1                        513
     OR2_X1                         512
   Chip area for module '\aether_stream_predictor_512_proven': 138.450000
"#;
        let parsed = parse_yosys_abc_report("aether_stream_predictor_512_proven", sample).unwrap();
        assert_eq!(parsed.total_cells, 1025);
        assert_eq!(parsed.dff_cells, 513);
        assert!((parsed.chip_area_um2 - 138.45).abs() < 1e-6);
        assert_eq!(parsed.abc_delay_ps, Some(14.2));
        assert_eq!(parsed.abc_levels, Some(2));
    }
}
