//! Self-Checking IEEE 1364-2001 RTL Co-Simulation & Yosys Synthesis Cross-Check (`rtl_cosim`)
//!
//! Generates cycle-accurate self-checking Verilog-2001 testbenches (`*_tb.v`) directly from
//! deterministic Rust golden reference models, runs `iverilog` + `vvp` co-simulation when
//! available, and parses real `yosys` synthesis `stat` output to cross-check synthesized
//! flip-flop and combinational cell counts against `thermo-physics` CMOS energy budgets.

use crate::formal::tactic_morphogenesis::RtlDatapathSpec;
use crate::physics::constants::{ROOM_TEMP_KELVIN, landauer_min_energy_freq};
use crate::types::units::Kelvin;
use std::path::Path;
use std::process::Command;

/// Deterministic zero-dependency SplitMix64 PRNG for reproducible test vectors
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn next_vec(&mut self, lanes: usize) -> Vec<u64> {
        (0..lanes).map(|_| self.next_u64()).collect()
    }
}

/// One stimulus + golden expected output cycle for a synthesized RTL module
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenRtlVector {
    pub label: String,
    pub valid_in: bool,
    pub in_a: Vec<u64>,
    pub in_b: Vec<u64>,
    pub in_c: Vec<u64>,
    pub exp_out: Vec<u64>,
    pub exp_out_a: Vec<u64>,
    pub exp_out_b: Vec<u64>,
    pub exp_out_c: Vec<u64>,
    pub exp_flag: bool,
}

/// Analytical RTL gate/register budget derived from `thermo-physics` CMOS parameters
#[derive(Debug, Clone)]
pub struct RtlCellBudget {
    pub module_name: String,
    pub spec: RtlDatapathSpec,
    pub vector_width_bits: usize,
    pub expected_dff_bits: usize,
    pub expected_comb_gates_min: usize,
    pub expected_comb_gates_max: usize,
    pub analytical_energy_per_cycle_joules: f64,
    pub landauer_floor_joules: f64,
}

/// Parsed real `yosys` synthesis statistics and cross-check verdict
#[derive(Debug, Clone)]
pub struct YosysSynthReport {
    pub total_cells: usize,
    pub dff_cells: usize,
    pub comb_cells: usize,
    pub dff_matches_architecture: bool,
    pub yosys_derived_energy_per_cycle_joules: f64,
    pub analytical_energy_per_cycle_joules: f64,
    pub energy_ratio_yosys_to_model: f64,
    pub raw_stat_summary: String,
}

/// Result of executing `iverilog` + `vvp` co-simulation
#[derive(Debug, Clone)]
pub struct CoSimResult {
    pub passed: bool,
    pub vectors_checked: usize,
    pub stdout: String,
    pub stderr: String,
}

/// Format a lane slice (index 0 = LSW [63:0], index N-1 = MSW) as a Verilog-2001 hex literal
pub fn format_verilog_hex(lanes: &[u64]) -> String {
    let width = lanes.len() * 64;
    let mut hex = String::with_capacity(lanes.len() * 16 + 16);
    hex.push_str(&format!("{}'h", width));
    for word in lanes.iter().rev() {
        hex.push_str(&format!("{:016x}", word));
    }
    hex
}

/// Evaluate the Rust golden reference model for a single registered cycle
pub fn eval_rtl_golden_cycle(
    spec: RtlDatapathSpec,
    label: impl Into<String>,
    valid_in: bool,
    in_a: Vec<u64>,
    in_b: Vec<u64>,
    in_c: Vec<u64>,
) -> GoldenRtlVector {
    let lanes = in_a.len();
    let label = label.into();
    match spec {
        RtlDatapathSpec::StreamPredictor => {
            let exp_out: Vec<u64> = (0..lanes)
                .map(|i| (in_a[i] ^ in_b[i]) | (in_a[i] & in_b[i]))
                .collect();
            GoldenRtlVector {
                label,
                valid_in,
                in_a,
                in_b,
                in_c,
                exp_out,
                exp_out_a: Vec::new(),
                exp_out_b: Vec::new(),
                exp_out_c: Vec::new(),
                exp_flag: valid_in,
            }
        }
        RtlDatapathSpec::ReversibleAlu => {
            let exp_out_a = in_a.clone();
            let exp_out_b = in_b.clone();
            let exp_out_c: Vec<u64> = (0..lanes).map(|i| in_c[i] ^ (in_a[i] & in_b[i])).collect();
            GoldenRtlVector {
                label,
                valid_in,
                in_a,
                in_b,
                in_c,
                exp_out: exp_out_c.clone(),
                exp_out_a,
                exp_out_b,
                exp_out_c,
                exp_flag: false,
            }
        }
        RtlDatapathSpec::CxlReduction => {
            let exp_out: Vec<u64> = (0..lanes).map(|i| in_a[i] ^ in_b[i]).collect();
            let parity_ones: u32 = exp_out.iter().map(|w| w.count_ones()).sum();
            GoldenRtlVector {
                label,
                valid_in,
                in_a,
                in_b,
                in_c,
                exp_out,
                exp_out_a: Vec::new(),
                exp_out_b: Vec::new(),
                exp_out_c: Vec::new(),
                exp_flag: (parity_ones & 1) == 1,
            }
        }
        RtlDatapathSpec::PacketClassifier => {
            let exp_out: Vec<u64> = (0..lanes).map(|i| in_a[i] & in_b[i]).collect();
            let hit = exp_out.iter().any(|&w| w != 0);
            GoldenRtlVector {
                label,
                valid_in,
                in_a,
                in_b,
                in_c,
                exp_out,
                exp_out_a: Vec::new(),
                exp_out_b: Vec::new(),
                exp_out_c: Vec::new(),
                exp_flag: hit,
            }
        }
        RtlDatapathSpec::VectorXorMask => {
            let exp_out: Vec<u64> = in_a.iter().map(|&w| w ^ 0x5555_5555_5555_5555).collect();
            GoldenRtlVector {
                label,
                valid_in,
                in_a,
                in_b,
                in_c,
                exp_out,
                exp_out_a: Vec::new(),
                exp_out_b: Vec::new(),
                exp_out_c: Vec::new(),
                exp_flag: false,
            }
        }
    }
}

/// Build deterministic corner-case + pseudo-random golden test vectors (including involution round-trip for ReversibleAlu)
pub fn build_golden_vectors(
    spec: RtlDatapathSpec,
    num_vector_lanes: usize,
    num_random_vectors: usize,
    seed: u64,
) -> Vec<GoldenRtlVector> {
    let lanes = num_vector_lanes.max(1);
    let mut prng = SplitMix64::new(seed);
    let mut vectors = Vec::new();

    // Corner case 1: all zeros
    vectors.push(eval_rtl_golden_cycle(
        spec,
        "all_zeros",
        false,
        vec![0u64; lanes],
        vec![0u64; lanes],
        vec![0u64; lanes],
    ));

    // Corner case 2: all ones
    vectors.push(eval_rtl_golden_cycle(
        spec,
        "all_ones",
        true,
        vec![u64::MAX; lanes],
        vec![u64::MAX; lanes],
        vec![u64::MAX; lanes],
    ));

    // Corner case 3: alternating checkerboard
    vectors.push(eval_rtl_golden_cycle(
        spec,
        "checkerboard",
        true,
        vec![0x5555_5555_5555_5555; lanes],
        vec![0xAAAA_AAAA_AAAA_AAAA; lanes],
        vec![0xF0F0_F0F0_0F0F_0F0F; lanes],
    ));

    // Corner case 4: single MSB / LSB boundary
    let mut msb_vec = vec![0u64; lanes];
    msb_vec[lanes - 1] = 1u64 << 63;
    let mut lsb_vec = vec![0u64; lanes];
    lsb_vec[0] = 1u64;
    vectors.push(eval_rtl_golden_cycle(
        spec,
        "msb_lsb_boundary",
        true,
        msb_vec,
        lsb_vec,
        vec![0x0123_4567_89AB_CDEF; lanes],
    ));

    // Deterministic random vectors
    for idx in 0..num_random_vectors {
        let a = prng.next_vec(lanes);
        let b = prng.next_vec(lanes);
        let c = prng.next_vec(lanes);
        let valid = (idx & 1) == 0;
        let v = eval_rtl_golden_cycle(spec, format!("rand_{}", idx), valid, a, b, c);
        if spec == RtlDatapathSpec::ReversibleAlu {
            // Also verify bijective self-inverse property: Toffoli(Toffoli(a, b, c)) == (a, b, c)
            let inv = eval_rtl_golden_cycle(
                spec,
                format!("rand_{}_involution", idx),
                valid,
                v.exp_out_a.clone(),
                v.exp_out_b.clone(),
                v.exp_out_c.clone(),
            );
            debug_assert_eq!(inv.exp_out_c, v.in_c);
            vectors.push(v);
            vectors.push(inv);
        } else {
            vectors.push(v);
        }
    }

    vectors
}

/// Generate a self-checking pure IEEE 1364-2001 Verilog testbench proving bit-exact cycle parity
pub fn generate_self_checking_testbench(
    module_name: &str,
    num_vector_lanes: usize,
    spec: RtlDatapathSpec,
    num_random_vectors: usize,
    seed: u64,
) -> (String, usize) {
    let lanes = num_vector_lanes.max(1);
    let width = lanes * 64;
    let vectors = build_golden_vectors(spec, lanes, num_random_vectors, seed);
    let total_checks = vectors.len() + 1; // +1 for async reset check

    let mut tb = String::new();
    tb.push_str(&format!(
        "// Auto-generated Self-Checking IEEE 1364-2001 Co-Simulation Testbench\n\
         // Target DUT: {module}_proven (Lanes={lanes}, Width={width} bits)\n\
         // Golden Reference: Rust thermo-formal::formal::rtl_cosim (seed=0x{seed:016x})\n\
         `timescale 1ns/1ps\n\n\
         module tb_{module};\n\
             localparam integer NUM_VECTOR_LANES = {lanes};\n\
             localparam integer VECTOR_WIDTH = {width};\n\n\
             reg clk;\n\
             reg rst_n;\n\
             integer errors;\n\
             integer checks;\n\n",
        module = module_name,
        lanes = lanes,
        width = width,
        seed = seed
    ));

    match spec {
        RtlDatapathSpec::StreamPredictor => {
            tb.push_str(
                "    reg valid_in;\n\
                 \x20   reg [VECTOR_WIDTH-1:0] in_a;\n\
                 \x20   reg [VECTOR_WIDTH-1:0] in_b;\n\
                 \x20   wire valid_out;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_vector;\n\n",
            );
            tb.push_str(&format!(
                "    {module}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (\n\
                 \x20       .clk(clk),\n\
                 \x20       .rst_n(rst_n),\n\
                 \x20       .valid_in(valid_in),\n\
                 \x20       .in_a(in_a),\n\
                 \x20       .in_b(in_b),\n\
                 \x20       .valid_out(valid_out),\n\
                 \x20       .out_vector(out_vector)\n\
                 \x20   );\n\n",
                module = module_name
            ));
        }
        RtlDatapathSpec::ReversibleAlu => {
            tb.push_str(
                "    reg [VECTOR_WIDTH-1:0] in_a;\n\
                 \x20   reg [VECTOR_WIDTH-1:0] in_b;\n\
                 \x20   reg [VECTOR_WIDTH-1:0] in_c;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_a;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_b;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_c;\n\n",
            );
            tb.push_str(&format!(
                "    {module}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (\n\
                 \x20       .clk(clk),\n\
                 \x20       .rst_n(rst_n),\n\
                 \x20       .in_a(in_a),\n\
                 \x20       .in_b(in_b),\n\
                 \x20       .in_c(in_c),\n\
                 \x20       .out_a(out_a),\n\
                 \x20       .out_b(out_b),\n\
                 \x20       .out_c(out_c)\n\
                 \x20   );\n\n",
                module = module_name
            ));
        }
        RtlDatapathSpec::CxlReduction => {
            tb.push_str(
                "    reg [VECTOR_WIDTH-1:0] flit_a;\n\
                 \x20   reg [VECTOR_WIDTH-1:0] flit_b;\n\
                 \x20   wire parity_out;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_vector;\n\n",
            );
            tb.push_str(&format!(
                "    {module}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (\n\
                 \x20       .clk(clk),\n\
                 \x20       .rst_n(rst_n),\n\
                 \x20       .flit_a(flit_a),\n\
                 \x20       .flit_b(flit_b),\n\
                 \x20       .parity_out(parity_out),\n\
                 \x20       .out_vector(out_vector)\n\
                 \x20   );\n\n",
                module = module_name
            ));
        }
        RtlDatapathSpec::PacketClassifier => {
            tb.push_str(
                "    reg [VECTOR_WIDTH-1:0] header_bits;\n\
                 \x20   reg [VECTOR_WIDTH-1:0] rule_mask;\n\
                 \x20   wire match_hit;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_vector;\n\n",
            );
            tb.push_str(&format!(
                "    {module}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (\n\
                 \x20       .clk(clk),\n\
                 \x20       .rst_n(rst_n),\n\
                 \x20       .header_bits(header_bits),\n\
                 \x20       .rule_mask(rule_mask),\n\
                 \x20       .match_hit(match_hit),\n\
                 \x20       .out_vector(out_vector)\n\
                 \x20   );\n\n",
                module = module_name
            ));
        }
        RtlDatapathSpec::VectorXorMask => {
            tb.push_str(
                "    reg [VECTOR_WIDTH-1:0] in_vector;\n\
                 \x20   wire [VECTOR_WIDTH-1:0] out_vector;\n\n",
            );
            tb.push_str(&format!(
                "    {module}_proven #(.NUM_VECTOR_LANES(NUM_VECTOR_LANES)) dut (\n\
                 \x20       .clk(clk),\n\
                 \x20       .rst_n(rst_n),\n\
                 \x20       .in_vector(in_vector),\n\
                 \x20       .out_vector(out_vector)\n\
                 \x20   );\n\n",
                module = module_name
            ));
        }
    }

    tb.push_str(
        "    initial clk = 1'b0;\n\
         \x20   always #5 clk = ~clk;\n\n\
         \x20   initial begin\n\
         \x20       errors = 0;\n\
         \x20       checks = 0;\n\
         \x20       rst_n = 1'b0;\n",
    );

    // Zero all inputs during reset
    let zero_lit = "{VECTOR_WIDTH{1'b0}}";
    match spec {
        RtlDatapathSpec::StreamPredictor => {
            tb.push_str(&format!(
                "        valid_in = 1'b0;\n        in_a = {};\n        in_b = {};\n",
                zero_lit, zero_lit
            ));
            tb.push_str(
                "        #3;\n\
                 \x20       checks = checks + 1;\n\
                 \x20       if (valid_out !== 1'b0 || out_vector !== {VECTOR_WIDTH{1'b0}}) begin\n\
                 \x20           $display(\"COSIM_FAIL: reset mismatch\");\n\
                 \x20           errors = errors + 1;\n\
                 \x20       end\n",
            );
        }
        RtlDatapathSpec::ReversibleAlu => {
            tb.push_str(&format!(
                "        in_a = {};\n        in_b = {};\n        in_c = {};\n",
                zero_lit, zero_lit, zero_lit
            ));
            tb.push_str(
                "        #3;\n\
                 \x20       checks = checks + 1;\n\
                 \x20       if (out_a !== {VECTOR_WIDTH{1'b0}} || out_b !== {VECTOR_WIDTH{1'b0}} || out_c !== {VECTOR_WIDTH{1'b0}}) begin\n\
                 \x20           $display(\"COSIM_FAIL: reset mismatch\");\n\
                 \x20           errors = errors + 1;\n\
                 \x20       end\n",
            );
        }
        RtlDatapathSpec::CxlReduction => {
            tb.push_str(&format!(
                "        flit_a = {};\n        flit_b = {};\n",
                zero_lit, zero_lit
            ));
            tb.push_str(
                "        #3;\n\
                 \x20       checks = checks + 1;\n\
                 \x20       if (parity_out !== 1'b0 || out_vector !== {VECTOR_WIDTH{1'b0}}) begin\n\
                 \x20           $display(\"COSIM_FAIL: reset mismatch\");\n\
                 \x20           errors = errors + 1;\n\
                 \x20       end\n",
            );
        }
        RtlDatapathSpec::PacketClassifier => {
            tb.push_str(&format!(
                "        header_bits = {};\n        rule_mask = {};\n",
                zero_lit, zero_lit
            ));
            tb.push_str(
                "        #3;\n\
                 \x20       checks = checks + 1;\n\
                 \x20       if (match_hit !== 1'b0 || out_vector !== {VECTOR_WIDTH{1'b0}}) begin\n\
                 \x20           $display(\"COSIM_FAIL: reset mismatch\");\n\
                 \x20           errors = errors + 1;\n\
                 \x20       end\n",
            );
        }
        RtlDatapathSpec::VectorXorMask => {
            tb.push_str(&format!("        in_vector = {};\n", zero_lit));
            tb.push_str(
                "        #3;\n\
                 \x20       checks = checks + 1;\n\
                 \x20       if (out_vector !== {VECTOR_WIDTH{1'b0}}) begin\n\
                 \x20           $display(\"COSIM_FAIL: reset mismatch\");\n\
                 \x20           errors = errors + 1;\n\
                 \x20       end\n",
            );
        }
    }

    tb.push_str("        @(negedge clk);\n        rst_n = 1'b1;\n");

    for vec in &vectors {
        tb.push_str(&format!("\n        // Vector: {}\n", vec.label));
        match spec {
            RtlDatapathSpec::StreamPredictor => {
                tb.push_str(&format!(
                    "        valid_in = 1'b{};\n\
                     \x20       in_a = {};\n\
                     \x20       in_b = {};\n\
                     \x20       @(posedge clk); #1;\n\
                     \x20       checks = checks + 1;\n\
                     \x20       if (valid_out !== 1'b{} || out_vector !== {}) begin\n\
                     \x20           $display(\"COSIM_FAIL [{}]: valid_out=%b out=%h\", valid_out, out_vector);\n\
                     \x20           errors = errors + 1;\n\
                     \x20       end\n\
                     \x20       @(negedge clk);\n",
                    u8::from(vec.valid_in),
                    format_verilog_hex(&vec.in_a),
                    format_verilog_hex(&vec.in_b),
                    u8::from(vec.exp_flag),
                    format_verilog_hex(&vec.exp_out),
                    vec.label
                ));
            }
            RtlDatapathSpec::ReversibleAlu => {
                tb.push_str(&format!(
                    "        in_a = {};\n\
                     \x20       in_b = {};\n\
                     \x20       in_c = {};\n\
                     \x20       @(posedge clk); #1;\n\
                     \x20       checks = checks + 1;\n\
                     \x20       if (out_a !== {} || out_b !== {} || out_c !== {}) begin\n\
                     \x20           $display(\"COSIM_FAIL [{}]: out_c=%h\", out_c);\n\
                     \x20           errors = errors + 1;\n\
                     \x20       end\n\
                     \x20       @(negedge clk);\n",
                    format_verilog_hex(&vec.in_a),
                    format_verilog_hex(&vec.in_b),
                    format_verilog_hex(&vec.in_c),
                    format_verilog_hex(&vec.exp_out_a),
                    format_verilog_hex(&vec.exp_out_b),
                    format_verilog_hex(&vec.exp_out_c),
                    vec.label
                ));
            }
            RtlDatapathSpec::CxlReduction => {
                tb.push_str(&format!(
                    "        flit_a = {};\n\
                     \x20       flit_b = {};\n\
                     \x20       @(posedge clk); #1;\n\
                     \x20       checks = checks + 1;\n\
                     \x20       if (parity_out !== 1'b{} || out_vector !== {}) begin\n\
                     \x20           $display(\"COSIM_FAIL [{}]: parity=%b out=%h\", parity_out, out_vector);\n\
                     \x20           errors = errors + 1;\n\
                     \x20       end\n\
                     \x20       @(negedge clk);\n",
                    format_verilog_hex(&vec.in_a),
                    format_verilog_hex(&vec.in_b),
                    u8::from(vec.exp_flag),
                    format_verilog_hex(&vec.exp_out),
                    vec.label
                ));
            }
            RtlDatapathSpec::PacketClassifier => {
                tb.push_str(&format!(
                    "        header_bits = {};\n\
                     \x20       rule_mask = {};\n\
                     \x20       @(posedge clk); #1;\n\
                     \x20       checks = checks + 1;\n\
                     \x20       if (match_hit !== 1'b{} || out_vector !== {}) begin\n\
                     \x20           $display(\"COSIM_FAIL [{}]: hit=%b out=%h\", match_hit, out_vector);\n\
                     \x20           errors = errors + 1;\n\
                     \x20       end\n\
                     \x20       @(negedge clk);\n",
                    format_verilog_hex(&vec.in_a),
                    format_verilog_hex(&vec.in_b),
                    u8::from(vec.exp_flag),
                    format_verilog_hex(&vec.exp_out),
                    vec.label
                ));
            }
            RtlDatapathSpec::VectorXorMask => {
                tb.push_str(&format!(
                    "        in_vector = {};\n\
                     \x20       @(posedge clk); #1;\n\
                     \x20       checks = checks + 1;\n\
                     \x20       if (out_vector !== {}) begin\n\
                     \x20           $display(\"COSIM_FAIL [{}]: out=%h\", out_vector);\n\
                     \x20           errors = errors + 1;\n\
                     \x20       end\n\
                     \x20       @(negedge clk);\n",
                    format_verilog_hex(&vec.in_a),
                    format_verilog_hex(&vec.exp_out),
                    vec.label
                ));
            }
        }
    }

    tb.push_str(&format!(
        "\n        if (errors != 0) begin\n\
         \x20           $display(\"COSIM_FAIL: %0d/%0d checks failed for {module}_proven\", errors, checks);\n\
         \x20       end else begin\n\
         \x20           $display(\"COSIM_PASS: %0d/%0d cycles matched bit-exact for {module}_proven\", checks, checks);\n\
         \x20       end\n\
         \x20       $finish;\n\
         \x20   end\n\
         endmodule\n",
        module = module_name
    ));

    (tb, total_checks)
}

/// Compute analytical register/gate budget and CMOS switching energy from `thermo-physics` constants
pub fn estimate_rtl_cell_budget(
    module_name: &str,
    num_vector_lanes: usize,
    spec: RtlDatapathSpec,
    clock_ghz: f64,
) -> RtlCellBudget {
    let lanes = num_vector_lanes.max(1);
    let width = lanes * 64;
    // Standard 3nm/5nm FinFET CMOS cell parameters (consistent with thermo-physics cmos_gate)
    let vdd = 0.75_f64; // Volts
    let c_gate_per_cell = 0.85e-15_f64; // 0.85 fF effective switched load per standard cell
    let alpha = 0.25_f64; // average switching activity factor

    let (expected_dff_bits, comb_min, comb_max, erased_bits) = match spec {
        // (in_a ^ in_b) | (in_a & in_b) simplifies algebraically to (in_a | in_b) in Yosys synth!
        RtlDatapathSpec::StreamPredictor => (width + 1, width, width * 3, width),
        // Bijective Toffoli: out_a=in_a, out_b=in_b, out_c=in_c^(in_a&in_b); 0 logical erasures
        RtlDatapathSpec::ReversibleAlu => (width * 3, width * 2, width * 3, 0),
        // XOR reduction + parity tree: W XOR gates + (W-1) parity XOR gates
        RtlDatapathSpec::CxlReduction => (width + 1, width * 2 - 1, width * 3, width),
        // Bitwise AND + OR reduction tree: W AND gates + (W-1) OR gates
        RtlDatapathSpec::PacketClassifier => (width + 1, width, width * 3, width),
        // Constant XOR mask flips half the bits via NOT gates
        RtlDatapathSpec::VectorXorMask => (width, width / 2, width, 0),
    };

    let nominal_cells = expected_dff_bits + (comb_min + comb_max) / 2;
    let analytical_energy = 0.5 * alpha * c_gate_per_cell * vdd * vdd * (nominal_cells as f64);
    let landauer_floor =
        landauer_min_energy_freq(erased_bits, Kelvin(ROOM_TEMP_KELVIN), clock_ghz * 1.0e9).0;

    RtlCellBudget {
        module_name: module_name.to_string(),
        spec,
        vector_width_bits: width,
        expected_dff_bits,
        expected_comb_gates_min: comb_min,
        expected_comb_gates_max: comb_max,
        analytical_energy_per_cycle_joules: analytical_energy,
        landauer_floor_joules: landauer_floor,
    }
}

/// Parse real `yosys` `stat` text output and cross-check synthesized cell/DFF counts against `budget`
pub fn parse_yosys_stat_and_cross_check(
    yosys_stdout: &str,
    budget: &RtlCellBudget,
) -> Option<YosysSynthReport> {
    let mut total_cells: Option<usize> = None;
    let mut dff_cells: usize = 0;
    let mut comb_cells: usize = 0;
    let mut summary_lines = Vec::new();

    for line in yosys_stdout.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Number of cells:") {
            if let Ok(n) = rest.trim().parse::<usize>() {
                total_cells = Some(n);
                summary_lines.push(trimmed.to_string());
            }
            continue;
        }
        // Yosys stat lists cell types like `$_DFF_PN0_     513` or `$adff     2`
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() == 2
            && parts[0].starts_with('$')
            && let Ok(count) = parts[1].parse::<usize>()
        {
            summary_lines.push(trimmed.to_string());
            let name = parts[0];
            if name.contains("DFF")
                || name.contains("dff")
                || name.contains("SDFF")
                || name.contains("ADFF")
            {
                dff_cells += count;
            } else {
                comb_cells += count;
            }
        }
    }

    let total = total_cells?;
    let vdd = 0.75_f64;
    let c_gate_per_cell = 0.85e-15_f64;
    let alpha = 0.25_f64;
    let yosys_energy = 0.5 * alpha * c_gate_per_cell * vdd * vdd * (total as f64);
    let ratio = if budget.analytical_energy_per_cycle_joules > 0.0 {
        yosys_energy / budget.analytical_energy_per_cycle_joules
    } else {
        1.0
    };

    Some(YosysSynthReport {
        total_cells: total,
        dff_cells,
        comb_cells,
        dff_matches_architecture: dff_cells == budget.expected_dff_bits,
        yosys_derived_energy_per_cycle_joules: yosys_energy,
        analytical_energy_per_cycle_joules: budget.analytical_energy_per_cycle_joules,
        energy_ratio_yosys_to_model: ratio,
        raw_stat_summary: summary_lines.join(" | "),
    })
}

/// Check whether both `iverilog` and `vvp` are available on PATH
pub fn check_iverilog_installed() -> bool {
    let has_iv = Command::new("iverilog")
        .arg("-V")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let has_vvp = Command::new("vvp")
        .arg("-V")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    has_iv && has_vvp
}

/// Run real `iverilog -g2001` compilation + `vvp` simulation on an RTL file and its testbench
pub fn run_iverilog_cosim(
    rtl_path: &Path,
    tb_path: &Path,
    sim_out_path: &Path,
) -> Result<CoSimResult, String> {
    let compile = Command::new("iverilog")
        .args(["-g2001", "-Wall", "-o"])
        .arg(sim_out_path)
        .arg(rtl_path)
        .arg(tb_path)
        .output()
        .map_err(|e| format!("Failed to launch iverilog: {}", e))?;

    if !compile.status.success() {
        return Ok(CoSimResult {
            passed: false,
            vectors_checked: 0,
            stdout: String::from_utf8_lossy(&compile.stdout).to_string(),
            stderr: String::from_utf8_lossy(&compile.stderr).to_string(),
        });
    }

    let sim = Command::new("vvp")
        .arg(sim_out_path)
        .output()
        .map_err(|e| format!("Failed to launch vvp: {}", e))?;

    let stdout = String::from_utf8_lossy(&sim.stdout).to_string();
    let stderr = String::from_utf8_lossy(&sim.stderr).to_string();
    let passed =
        sim.status.success() && stdout.contains("COSIM_PASS:") && !stdout.contains("COSIM_FAIL");

    // Extract checked vector count from `COSIM_PASS: N/N ...`
    let vectors_checked = stdout
        .lines()
        .find_map(|l| l.trim().strip_prefix("COSIM_PASS:"))
        .and_then(|rest| rest.trim().split('/').next())
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);

    Ok(CoSimResult {
        passed,
        vectors_checked,
        stdout,
        stderr,
    })
}
