//! Zero-Dependency 2D Physical Silicon Placement, 5nm BEOL Elmore Wire-RC Parasitics,
//! Legalized Floorplan & 16x16 2D Silicon Thermal Solver (`physical_layout`)
//!
//! Closes the full vertical stack from `.th` -> RTL -> Yosys 5nm Gate Netlist -> 2D Physical
//! Silicon Layout & Interconnect Parasitics -> Thermal/Power Physics:
//! 1. Exact `thermo_cmos5.lib` 5nm FinFET cell dimensions, pin capacitances & intrinsic delays
//! 2. Real Yosys structural Verilog gate-netlist parser (`parse_yosys_gate_netlist`)
//! 3. 3 built-in deterministic 5nm architectural designs (`ThermoCorePipeline`, `DualCoreMesiSoc`,
//!    `WddlAesSboxShield`)
//! 4. Simulated Annealing placement comparing Wirelength-Only (HPWL) vs. Thermal-Aware placement
//! 5. Deterministic Abacus-style row legalization guaranteeing zero overlaps
//!    (matching `FormalLean.legalizeRow_pairwise_non_overlapping` & `disjoint_rows_no_overlap`)
//! 6. 5nm BEOL (M1-M4) Elmore wire-RC delay, dynamic wire energy & honest post-layout STA Fmax
//! 7. 16x16 2D steady-state Gauss-Seidel finite-difference silicon thermal solver
//! 8. IEEE/OpenROAD-style DEF 5.8 (`export_layout_def`) & standalone SVG (`export_layout_svg`)

use std::collections::{BTreeMap, HashMap};

/// 5nm FinFET standard-cell row height (6-track @ 40 nm M2 pitch = 0.24 um).
pub const STD_CELL_ROW_HEIGHT_UM: f64 = 0.24;

/// Nominal supply voltage matching `artifacts/pdk/thermo_cmos5.lib`.
pub const NOMINAL_VDD_V: f64 = 0.75;

/// 2D thermal finite-difference grid dimension (16x16 silicon die tiles).
pub const THERMAL_GRID_DIM: usize = 16;

/// Built-in 5nm architectural designs available out-of-the-box in CLI and browser WASM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinLayoutDesign {
    ThermoCorePipeline,
    DualCoreMesiSoc,
    WddlAesSboxShield,
}

impl BuiltinLayoutDesign {
    pub fn parse_slug(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "thermo_core" | "thermocore" | "core" | "pipeline" => Some(Self::ThermoCorePipeline),
            "mesi_soc" | "mesi" | "soc" | "dual_core" => Some(Self::DualCoreMesiSoc),
            "wddl_aes" | "wddl" | "aes" | "shield" => Some(Self::WddlAesSboxShield),
            _ => None,
        }
    }

    pub fn slug(&self) -> &'static str {
        match self {
            Self::ThermoCorePipeline => "thermo_core",
            Self::DualCoreMesiSoc => "mesi_soc",
            Self::WddlAesSboxShield => "wddl_aes",
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::ThermoCorePipeline => "ThermoCore 5nm 4-Stage Pipeline + Kogge-Stone ALU",
            Self::DualCoreMesiSoc => "Dual-Core MESI Coherent 5nm SoC + Shared L2 SRAM",
            Self::WddlAesSboxShield => "WDDL Dual-Rail AES-128 S-Box 5nm Side-Channel Shield",
        }
    }
}

/// Functional domain category for coloring & power grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellDomain {
    AluDatapath,
    ControlForwarding,
    SequentialReg,
    SramCache,
    CoherenceBus,
    CryptoShield,
}

impl CellDomain {
    pub fn label(&self) -> &'static str {
        match self {
            Self::AluDatapath => "ALU/Datapath",
            Self::ControlForwarding => "Control/Bypass",
            Self::SequentialReg => "Sequential/DFF",
            Self::SramCache => "SRAM/Memory",
            Self::CoherenceBus => "MESI/Bus",
            Self::CryptoShield => "WDDL/Crypto",
        }
    }

    pub fn color_hex(&self) -> &'static str {
        match self {
            Self::AluDatapath => "#fb7185",
            Self::ControlForwarding => "#fbbf24",
            Self::SequentialReg => "#a78bfa",
            Self::SramCache => "#22d3ee",
            Self::CoherenceBus => "#34d399",
            Self::CryptoShield => "#38bdf8",
        }
    }
}

/// Physical standard-cell / macro descriptor inside a placement netlist.
#[derive(Debug, Clone)]
pub struct LayoutCellSpec {
    pub id: usize,
    pub name: String,
    pub cell_type: String,
    pub domain: CellDomain,
    pub width_um: f64,
    pub height_um: f64,
    /// Dynamic + leakage power dissipated by this cell/block (mW).
    pub power_mw: f64,
    /// Intrinsic cell propagation delay (ps) from `thermo_cmos5.lib`.
    pub intrinsic_delay_ps: f64,
    /// Input pin capacitance (fF) from `thermo_cmos5.lib`.
    pub pin_cap_ff: f64,
    /// Switching activity factor alpha in `[0.0, 1.0]`.
    pub toggle_alpha: f64,
    /// Whether this cell is a sequential endpoint (flip-flop / SRAM latch).
    pub is_sequential: bool,
}

/// Signal net connecting a driver cell to 1 or more sink cells.
#[derive(Debug, Clone)]
pub struct LayoutNetSpec {
    pub name: String,
    pub driver_cell: usize,
    pub sink_cells: Vec<usize>,
    /// Criticality weight (`>= 1.0`).
    pub weight: f64,
    /// Average toggling activity per cycle.
    pub toggle_alpha: f64,
}

/// Complete physical placement input netlist.
#[derive(Debug, Clone)]
pub struct LayoutNetlist {
    pub design_name: String,
    pub source_label: String,
    pub die_width_um: f64,
    pub die_height_um: f64,
    pub row_height_um: f64,
    pub target_freq_ghz: f64,
    pub ambient_temp_k: f64,
    /// Total gate count before any clustering (equals `cells.len()` for unclustered netlists).
    pub raw_gate_count: usize,
    pub cells: Vec<LayoutCellSpec>,
    pub nets: Vec<LayoutNetSpec>,
}

/// Placement optimization objective.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlacementObjective {
    WirelengthOnly,
    ThermalAware { thermal_weight: f64 },
}

impl PlacementObjective {
    pub fn label(&self) -> String {
        match self {
            Self::WirelengthOnly => "Wirelength-Only (HPWL)".to_string(),
            Self::ThermalAware { thermal_weight } => {
                format!("Thermal-Aware (w={:.2})", thermal_weight)
            }
        }
    }
}

/// Final legalized 2D placement coordinate for a single cell.
#[derive(Debug, Clone)]
pub struct PlacedCell {
    pub id: usize,
    pub name: String,
    pub cell_type: String,
    pub domain: CellDomain,
    pub x_um: f64,
    pub y_um: f64,
    pub width_um: f64,
    pub height_um: f64,
    pub row_index: usize,
    pub power_mw: f64,
    pub local_temp_k: f64,
}

impl PlacedCell {
    pub fn cx(&self) -> f64 {
        self.x_um + 0.5 * self.width_um
    }

    pub fn cy(&self) -> f64 {
        self.y_um + 0.5 * self.height_um
    }
}

/// Per-net BEOL wire-RC parasitics and Manhattan HPWL telemetry.
#[derive(Debug, Clone)]
pub struct RoutedNetMetrics {
    pub name: String,
    pub driver_cell: usize,
    pub sink_cells: Vec<usize>,
    pub hpwl_um: f64,
    pub metal_layer: &'static str,
    pub wire_res_kohm: f64,
    pub wire_cap_ff: f64,
    pub elmore_delay_ps: f64,
    pub wire_energy_fj: f64,
}

/// Complete physical layout, wire-RC, STA & 2D thermal report for one placement run.
#[derive(Debug, Clone)]
pub struct LayoutReport {
    pub design_name: String,
    pub source_label: String,
    pub objective_label: String,
    pub die_width_um: f64,
    pub die_height_um: f64,
    pub row_height_um: f64,
    pub row_count: usize,
    pub raw_gate_count: usize,
    pub placed_cell_count: usize,
    pub net_count: usize,
    pub total_cell_area_um2: f64,
    pub die_utilization_pct: f64,
    pub overlap_count: usize,
    pub out_of_bounds_count: usize,
    pub total_hpwl_um: f64,
    pub max_net_hpwl_um: f64,
    pub total_wire_cap_ff: f64,
    pub total_wire_energy_pj_per_cycle: f64,
    pub total_cell_power_mw: f64,
    pub pre_layout_gate_delay_ps: f64,
    pub critical_wire_elmore_ps: f64,
    pub post_layout_total_delay_ps: f64,
    pub pre_layout_fmax_ghz: f64,
    pub post_layout_fmax_ghz: f64,
    pub wire_delay_derating_pct: f64,
    pub target_freq_ghz: f64,
    pub timing_met: bool,
    pub ambient_temp_k: f64,
    pub peak_temp_k: f64,
    pub avg_temp_k: f64,
    pub min_temp_k: f64,
    pub thermal_gradient_k: f64,
    pub thermal_grid_k: [[f64; THERMAL_GRID_DIM]; THERMAL_GRID_DIM],
    pub cells: Vec<PlacedCell>,
    pub nets: Vec<RoutedNetMetrics>,
}

/// Honest head-to-head A/B comparison of Wirelength-Only (HPWL) vs. Thermal-Aware placement.
#[derive(Debug, Clone)]
pub struct LayoutComparisonReport {
    pub hpwl_only: LayoutReport,
    pub thermal_aware: LayoutReport,
    pub peak_temp_reduction_k: f64,
    pub thermal_gradient_reduction_k: f64,
    pub hpwl_delta_pct: f64,
    pub wire_energy_delta_pct: f64,
    pub post_layout_fmax_delta_ghz: f64,
    pub both_legal_zero_overlaps: bool,
}

// ================================================================================================
// 1. 5nm FinFET Liberty Cell Characteristics (`artifacts/pdk/thermo_cmos5.lib`)
// ================================================================================================

struct CellLibEntry {
    area_um2: f64,
    pin_cap_ff: f64,
    delay_ps: f64,
    power_mw: f64,
    is_seq: bool,
    domain: CellDomain,
}

fn lookup_cmos5_cell(cell_type: &str) -> CellLibEntry {
    let up = cell_type.trim().to_ascii_uppercase();
    match up.as_str() {
        "INV_X1" => CellLibEntry {
            area_um2: 0.030,
            pin_cap_ff: 0.60,
            delay_ps: 4.5,
            power_mw: 0.012,
            is_seq: false,
            domain: CellDomain::ControlForwarding,
        },
        "BUF_X1" => CellLibEntry {
            area_um2: 0.045,
            pin_cap_ff: 0.65,
            delay_ps: 6.2,
            power_mw: 0.016,
            is_seq: false,
            domain: CellDomain::ControlForwarding,
        },
        "NAND2_X1" => CellLibEntry {
            area_um2: 0.045,
            pin_cap_ff: 0.70,
            delay_ps: 6.0,
            power_mw: 0.018,
            is_seq: false,
            domain: CellDomain::AluDatapath,
        },
        "NOR2_X1" => CellLibEntry {
            area_um2: 0.045,
            pin_cap_ff: 0.75,
            delay_ps: 6.5,
            power_mw: 0.019,
            is_seq: false,
            domain: CellDomain::AluDatapath,
        },
        "AND2_X1" => CellLibEntry {
            area_um2: 0.060,
            pin_cap_ff: 0.72,
            delay_ps: 8.1,
            power_mw: 0.022,
            is_seq: false,
            domain: CellDomain::AluDatapath,
        },
        "OR2_X1" => CellLibEntry {
            area_um2: 0.060,
            pin_cap_ff: 0.75,
            delay_ps: 8.6,
            power_mw: 0.023,
            is_seq: false,
            domain: CellDomain::AluDatapath,
        },
        "XOR2_X1" | "XNOR2_X1" => CellLibEntry {
            area_um2: 0.090,
            pin_cap_ff: 0.85,
            delay_ps: 11.4,
            power_mw: 0.038,
            is_seq: false,
            domain: CellDomain::CryptoShield,
        },
        "MUX2_X1" => CellLibEntry {
            area_um2: 0.110,
            pin_cap_ff: 0.80,
            delay_ps: 10.2,
            power_mw: 0.034,
            is_seq: false,
            domain: CellDomain::ControlForwarding,
        },
        "DFFR_X1" | "DFF_X1" | "SDFF_X1" => CellLibEntry {
            area_um2: 0.180,
            pin_cap_ff: 0.85,
            delay_ps: 14.0,
            power_mw: 0.062,
            is_seq: true,
            domain: CellDomain::SequentialReg,
        },
        _ => CellLibEntry {
            area_um2: 0.060,
            pin_cap_ff: 0.75,
            delay_ps: 8.0,
            power_mw: 0.024,
            is_seq: up.contains("DFF"),
            domain: if up.contains("DFF") {
                CellDomain::SequentialReg
            } else {
                CellDomain::AluDatapath
            },
        },
    }
}

// ================================================================================================
// 2. Real Yosys-Mapped Structural Verilog Gate Netlist Parser (`write_verilog -noattr`)
// ================================================================================================

/// Parse a Yosys-synthesized 5nm structural Verilog gate-level netlist (`thermo_cmos5.lib` cells)
/// into a `LayoutNetlist` ready for 2D placement, legalization, Elmore wire-RC & 2D thermal solving.
///
/// For large netlists (> 240 mapped cells), deterministically clusters adjacent instances into
/// balanced physical super-cells preserving total area, power, and inter-cluster net connectivity
/// so placement & thermal solving stay fast (< 150 ms) in CI and WASM.
pub fn parse_yosys_gate_netlist(
    verilog_src: &str,
    ambient_temp_k: f64,
) -> Result<LayoutNetlist, String> {
    let mut module_name = "yosys_design".to_string();
    for line in verilog_src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("module ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
                .collect();
            if !name.is_empty() {
                module_name = name;
                break;
            }
        }
    }

    // Collect statements separated by ';' (skipping comments)
    let mut cleaned = String::with_capacity(verilog_src.len());
    for line in verilog_src.lines() {
        let code = match line.find("//") {
            Some(pos) => &line[..pos],
            None => line,
        };
        cleaned.push_str(code);
        cleaned.push('\n');
    }

    struct RawGate {
        inst_name: String,
        cell_type: String,
        out_nets: Vec<String>,
        in_nets: Vec<String>,
    }

    let mut raw_gates: Vec<RawGate> = Vec::new();
    for stmt in cleaned.split(';') {
        let s = stmt.trim();
        if s.is_empty() {
            continue;
        }
        let first_tok = s.split_whitespace().next().unwrap_or("");
        if matches!(
            first_tok,
            "module"
                | "endmodule"
                | "input"
                | "output"
                | "inout"
                | "wire"
                | "reg"
                | "assign"
                | "localparam"
                | "parameter"
                | "integer"
        ) {
            continue;
        }
        let Some(open_paren) = s.find('(') else {
            continue;
        };
        let Some(close_paren) = s.rfind(')') else {
            continue;
        };
        if close_paren <= open_paren {
            continue;
        }
        let header: Vec<&str> = s[..open_paren].split_whitespace().collect();
        if header.len() < 2 {
            continue;
        }
        let cell_type = header[0].trim().to_string();
        let inst_name = header[1].trim().trim_start_matches('\\').to_string();
        let body = &s[open_paren + 1..close_paren];
        if !body.contains('.') {
            continue;
        }

        let mut out_nets = Vec::new();
        let mut in_nets = Vec::new();
        let mut rest = body;
        while let Some(dot_idx) = rest.find('.') {
            let after_dot = &rest[dot_idx + 1..];
            let Some(p_open) = after_dot.find('(') else {
                break;
            };
            let pin_name = after_dot[..p_open].trim();
            let after_open = &after_dot[p_open + 1..];
            let Some(p_close) = after_open.find(')') else {
                break;
            };
            let sig = after_open[..p_close].trim();
            rest = &after_open[p_close + 1..];

            if sig.is_empty() || sig.contains('\'') {
                continue;
            }
            let sig_low = sig.to_ascii_lowercase();
            if sig_low == "clk"
                || sig_low == "clock"
                || sig_low == "rst"
                || sig_low == "rst_n"
                || sig_low == "reset"
            {
                continue;
            }
            let norm_sig = sig.replace([' ', '\t', '\n'], "");
            if matches!(pin_name, "Y" | "Q" | "QN" | "Z" | "ZN" | "OUT") {
                out_nets.push(norm_sig);
            } else {
                in_nets.push(norm_sig);
            }
        }

        if !out_nets.is_empty() || !in_nets.is_empty() {
            raw_gates.push(RawGate {
                inst_name,
                cell_type,
                out_nets,
                in_nets,
            });
        }
    }

    if raw_gates.is_empty() {
        return Err(
            "No structural gate instances (e.g. `NAND2_X1 _001_ (.A(...), .Y(...));`) found in Verilog netlist."
                .to_string(),
        );
    }

    let raw_gate_count = raw_gates.len();
    const MAX_PLACED_CELLS: usize = 160;
    let cluster_size = raw_gate_count.div_ceil(MAX_PLACED_CELLS);

    let mut cells: Vec<LayoutCellSpec> = Vec::new();
    let mut net_driver: HashMap<String, usize> = HashMap::new();
    let mut net_sinks: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    if cluster_size == 1 {
        for (idx, g) in raw_gates.iter().enumerate() {
            let lib = lookup_cmos5_cell(&g.cell_type);
            let width_um = (lib.area_um2 / STD_CELL_ROW_HEIGHT_UM).max(0.12);
            cells.push(LayoutCellSpec {
                id: idx,
                name: g.inst_name.clone(),
                cell_type: g.cell_type.clone(),
                domain: lib.domain,
                width_um,
                height_um: STD_CELL_ROW_HEIGHT_UM,
                power_mw: lib.power_mw,
                intrinsic_delay_ps: lib.delay_ps,
                pin_cap_ff: lib.pin_cap_ff,
                toggle_alpha: if lib.is_seq { 0.35 } else { 0.28 },
                is_sequential: lib.is_seq,
            });
            for net in &g.out_nets {
                net_driver.entry(net.clone()).or_insert(idx);
            }
            for net in &g.in_nets {
                net_sinks.entry(net.clone()).or_default().push(idx);
            }
        }
    } else {
        // Deterministic spatial/structural clustering for multi-thousand-gate Yosys netlists
        for (c_idx, chunk) in raw_gates.chunks(cluster_size).enumerate() {
            let mut total_area = 0.0;
            let mut total_power = 0.0;
            let mut max_delay = 0.0f64;
            let mut avg_cap = 0.0;
            let mut seq_count = 0usize;
            let mut xor_count = 0usize;
            for g in chunk {
                let lib = lookup_cmos5_cell(&g.cell_type);
                total_area += lib.area_um2;
                total_power += lib.power_mw;
                max_delay = max_delay.max(lib.delay_ps);
                avg_cap += lib.pin_cap_ff;
                if lib.is_seq {
                    seq_count += 1;
                }
                if lib.domain == CellDomain::CryptoShield {
                    xor_count += 1;
                }
            }
            let row_h = (STD_CELL_ROW_HEIGHT_UM * (cluster_size as f64).sqrt()).max(0.48);
            let width_um = (total_area / row_h).max(0.24);
            let domain = if seq_count * 2 >= chunk.len() {
                CellDomain::SequentialReg
            } else if xor_count * 3 >= chunk.len() {
                CellDomain::CryptoShield
            } else if c_idx % 3 == 0 {
                CellDomain::AluDatapath
            } else {
                CellDomain::ControlForwarding
            };
            cells.push(LayoutCellSpec {
                id: c_idx,
                name: format!("cl_{:03}_{}g", c_idx, chunk.len()),
                cell_type: format!("CLUSTER_{}X", chunk.len()),
                domain,
                width_um,
                height_um: row_h,
                power_mw: total_power,
                intrinsic_delay_ps: max_delay * (1.0 + 0.15 * (chunk.len() as f64).ln().max(0.0)),
                pin_cap_ff: avg_cap / (chunk.len() as f64),
                toggle_alpha: 0.30,
                is_sequential: seq_count * 2 >= chunk.len(),
            });
            for g in chunk {
                for net in &g.out_nets {
                    net_driver.entry(net.clone()).or_insert(c_idx);
                }
                for net in &g.in_nets {
                    net_sinks.entry(net.clone()).or_default().push(c_idx);
                }
            }
        }
    }

    let mut nets: Vec<LayoutNetSpec> = Vec::new();
    for (net_name, mut sinks) in net_sinks {
        let Some(&drv) = net_driver.get(&net_name) else {
            continue;
        };
        sinks.retain(|&s| s != drv);
        sinks.sort_unstable();
        sinks.dedup();
        if sinks.is_empty() || sinks.len() > 32 {
            continue;
        }
        nets.push(LayoutNetSpec {
            name: net_name,
            driver_cell: drv,
            sink_cells: sinks,
            weight: 1.0,
            toggle_alpha: 0.25,
        });
    }

    let row_height_um = cells
        .iter()
        .map(|c| c.height_um)
        .fold(STD_CELL_ROW_HEIGHT_UM, f64::max);
    let total_area: f64 = cells.iter().map(|c| c.width_um * c.height_um).sum();
    // Target ~62% initial core area utilization so cells have room to spread thermally
    // Minimum 2.70 um x 2.70 um die ensures 48-track M1-M4 grid satisfies 5nm MET.S pitch (>= 44 nm)
    let target_die_area = (total_area / 0.62)
        .max(row_height_um * row_height_um * 36.0)
        .max(7.29);
    let side = target_die_area.sqrt();
    let num_rows = (side / row_height_um).ceil().max(6.0) as usize;
    let die_height_um = (num_rows as f64) * row_height_um;
    let max_cell_w = cells.iter().map(|c| c.width_um).fold(0.5, f64::max);
    let die_width_um = side.max(max_cell_w * 3.0);

    Ok(LayoutNetlist {
        design_name: module_name.clone(),
        source_label: format!(
            "Yosys 5nm Gate Netlist ({} raw cells -> {} placed {})",
            raw_gate_count,
            cells.len(),
            if cluster_size > 1 {
                "clusters"
            } else {
                "std cells"
            }
        ),
        die_width_um,
        die_height_um,
        row_height_um,
        target_freq_ghz: 4.20,
        ambient_temp_k,
        raw_gate_count,
        cells,
        nets,
    })
}

// ================================================================================================
// 3. Built-In 5nm Architectural Designs (`ThermoCore`, `Dual-Core MESI SoC`, `WDDL AES-128`)
// ================================================================================================

/// Build one of the 3 deterministic 5nm architectural floorplans calibrated to `thermo_cmos5.lib`.
pub fn build_builtin_layout_netlist(
    design: BuiltinLayoutDesign,
    ambient_temp_k: f64,
) -> LayoutNetlist {
    match design {
        BuiltinLayoutDesign::ThermoCorePipeline => build_thermo_core_netlist(ambient_temp_k),
        BuiltinLayoutDesign::DualCoreMesiSoc => build_dual_core_mesi_netlist(ambient_temp_k),
        BuiltinLayoutDesign::WddlAesSboxShield => build_wddl_aes_shield_netlist(ambient_temp_k),
    }
}

#[allow(clippy::too_many_arguments)]
fn push_cell(
    cells: &mut Vec<LayoutCellSpec>,
    name: impl Into<String>,
    cell_type: impl Into<String>,
    domain: CellDomain,
    width_um: f64,
    height_um: f64,
    power_mw: f64,
    delay_ps: f64,
    cap_ff: f64,
    alpha: f64,
    is_seq: bool,
) -> usize {
    let id = cells.len();
    cells.push(LayoutCellSpec {
        id,
        name: name.into(),
        cell_type: cell_type.into(),
        domain,
        width_um,
        height_um,
        power_mw,
        intrinsic_delay_ps: delay_ps,
        pin_cap_ff: cap_ff,
        toggle_alpha: alpha,
        is_sequential: is_seq,
    });
    id
}

fn push_net(
    nets: &mut Vec<LayoutNetSpec>,
    name: impl Into<String>,
    drv: usize,
    sinks: Vec<usize>,
    weight: f64,
    alpha: f64,
) {
    nets.push(LayoutNetSpec {
        name: name.into(),
        driver_cell: drv,
        sink_cells: sinks,
        weight,
        toggle_alpha: alpha,
    });
}

fn build_thermo_core_netlist(ambient_temp_k: f64) -> LayoutNetlist {
    let row_h = 4.0; // 4.0 um macro-row pitch for 5nm sub-block floorplan
    let mut cells = Vec::new();
    let mut nets = Vec::new();

    // IF Stage (IMEM banks + PC/BTB)
    let pc = push_cell(
        &mut cells,
        "if_pc_reg",
        "DFFR_32B",
        CellDomain::SequentialReg,
        4.2,
        row_h,
        32.0,
        14.0,
        3.2,
        0.55,
        true,
    );
    let btb = push_cell(
        &mut cells,
        "if_btb_2bit",
        "SRAM_BTB",
        CellDomain::ControlForwarding,
        5.5,
        row_h,
        45.0,
        22.0,
        4.0,
        0.40,
        false,
    );
    let mut imem = Vec::new();
    for i in 0..4 {
        imem.push(push_cell(
            &mut cells,
            format!("if_imem_bank{}", i),
            "SRAM_64X64",
            CellDomain::SramCache,
            6.5,
            row_h,
            26.0,
            28.0,
            5.2,
            0.25,
            true,
        ));
    }
    push_net(&mut nets, "pc_to_imem", pc, imem.clone(), 2.0, 0.50);
    push_net(&mut nets, "pc_to_btb", pc, vec![btb], 1.5, 0.45);

    // ID Stage (Decode + 8x ZMM Register File slices)
    let dec = push_cell(
        &mut cells,
        "id_isa_decode",
        "COMB_DEC",
        CellDomain::ControlForwarding,
        5.8,
        row_h,
        58.0,
        24.0,
        4.5,
        0.50,
        false,
    );
    for (i, &m) in imem.iter().enumerate() {
        push_net(
            &mut nets,
            format!("imem_bus_{}", i),
            m,
            vec![dec],
            1.6,
            0.35,
        );
    }

    let mut rf_slices = Vec::new();
    for r in 0..8 {
        rf_slices.push(push_cell(
            &mut cells,
            format!("id_zmm_rf_r{}", r),
            "RF_512B_SLICE",
            CellDomain::SequentialReg,
            4.8,
            row_h,
            92.0,
            18.0,
            4.8,
            0.62,
            true,
        ));
    }
    push_net(&mut nets, "dec_to_rf", dec, rf_slices.clone(), 1.8, 0.48);

    // Forwarding Bypass Muxes (WB->ID & WB->EX)
    let fwd_ctrl = push_cell(
        &mut cells,
        "fwd_hazard_unit",
        "COMB_FWD",
        CellDomain::ControlForwarding,
        4.6,
        row_h,
        118.0,
        16.0,
        3.8,
        0.72,
        false,
    );
    let fwd_mux_a = push_cell(
        &mut cells,
        "fwd_bypass_muxA",
        "MUX2_512B",
        CellDomain::ControlForwarding,
        5.2,
        row_h,
        142.0,
        19.0,
        5.5,
        0.76,
        false,
    );
    let fwd_mux_b = push_cell(
        &mut cells,
        "fwd_bypass_muxB",
        "MUX2_512B",
        CellDomain::ControlForwarding,
        5.2,
        row_h,
        142.0,
        19.0,
        5.5,
        0.76,
        false,
    );
    push_net(&mut nets, "dec_to_fwd", dec, vec![fwd_ctrl], 2.2, 0.60);
    push_net(
        &mut nets,
        "fwd_sel",
        fwd_ctrl,
        vec![fwd_mux_a, fwd_mux_b],
        2.5,
        0.65,
    );
    for (i, &rf) in rf_slices.iter().enumerate() {
        push_net(
            &mut nets,
            format!("rf_rd_{}", i),
            rf,
            vec![if i % 2 == 0 { fwd_mux_a } else { fwd_mux_b }],
            1.7,
            0.55,
        );
    }

    // EX Stage: 8x Kogge-Stone 32-bit Lane Add/Sub Slices (Primary Thermal Hotspots!)
    let mut ks_slices = Vec::new();
    for lane in 0..8 {
        ks_slices.push(push_cell(
            &mut cells,
            format!("ex_kogge_stone_l{}", lane),
            "KS_ADDSUB32",
            CellDomain::AluDatapath,
            5.0,
            row_h,
            235.0,
            46.0,
            6.0,
            0.85,
            false,
        ));
    }
    push_net(
        &mut nets,
        "opA_to_ks",
        fwd_mux_a,
        ks_slices.clone(),
        2.4,
        0.70,
    );
    push_net(
        &mut nets,
        "opB_to_ks",
        fwd_mux_b,
        ks_slices.clone(),
        2.4,
        0.70,
    );

    // Barrel Rotators + Bitwise Blend/XOR Units
    let mut rot_units = Vec::new();
    for k in 0..4 {
        rot_units.push(push_cell(
            &mut cells,
            format!("ex_rot32_lane{}", k),
            "BARREL_ROT32",
            CellDomain::AluDatapath,
            4.5,
            row_h,
            188.0,
            34.0,
            4.6,
            0.78,
            false,
        ));
    }
    let blend_u = push_cell(
        &mut cells,
        "ex_vec_blend_xor",
        "ALU_BITWISE",
        CellDomain::AluDatapath,
        5.6,
        row_h,
        196.0,
        28.0,
        5.0,
        0.80,
        false,
    );
    push_net(
        &mut nets,
        "opA_to_rot",
        fwd_mux_a,
        rot_units.clone(),
        1.8,
        0.65,
    );
    push_net(
        &mut nets,
        "opB_to_blend",
        fwd_mux_b,
        vec![blend_u],
        1.8,
        0.65,
    );

    // EX/WB Pipeline Register & L1 SRAM Banks
    let ex_wb = push_cell(
        &mut cells,
        "wb_result_reg",
        "DFFR_512B",
        CellDomain::SequentialReg,
        6.0,
        row_h,
        130.0,
        15.0,
        5.4,
        0.70,
        true,
    );
    for (i, &ks) in ks_slices.iter().enumerate() {
        push_net(
            &mut nets,
            format!("ks_out_{}", i),
            ks,
            vec![ex_wb],
            2.2,
            0.72,
        );
    }
    for (i, &rt) in rot_units.iter().enumerate() {
        push_net(
            &mut nets,
            format!("rot_out_{}", i),
            rt,
            vec![ex_wb],
            1.6,
            0.62,
        );
    }
    push_net(&mut nets, "blend_out", blend_u, vec![ex_wb], 1.7, 0.66);
    push_net(
        &mut nets,
        "wb_bypass_loop",
        ex_wb,
        vec![fwd_mux_a, fwd_mux_b, rf_slices[0], rf_slices[1]],
        2.6,
        0.75,
    );

    let mut l1_banks = Vec::new();
    for b in 0..8 {
        l1_banks.push(push_cell(
            &mut cells,
            format!("mem_l1_sram_b{}", b),
            "SRAM_16X512",
            CellDomain::SramCache,
            6.2,
            row_h,
            42.0,
            26.0,
            5.8,
            0.35,
            true,
        ));
    }
    push_net(&mut nets, "ex_to_l1", ex_wb, l1_banks.clone(), 1.9, 0.45);
    push_net(
        &mut nets,
        "l1_to_wb",
        l1_banks[0],
        vec![ex_wb, rf_slices[2], rf_slices[3]],
        1.6,
        0.42,
    );

    // 4-cell PDN/Clock/Thermal telemetry control strip
    let clk_gen = push_cell(
        &mut cells,
        "sys_dvfs_pll",
        "PLL_DVFS",
        CellDomain::CoherenceBus,
        4.8,
        row_h,
        54.0,
        12.0,
        3.0,
        0.50,
        true,
    );
    push_net(
        &mut nets,
        "dvfs_ctrl",
        clk_gen,
        vec![pc, fwd_ctrl],
        1.2,
        0.30,
    );

    let raw_gates = cells.len();
    LayoutNetlist {
        design_name: "thermo_core_5nm".to_string(),
        source_label: "Built-in 5nm ThermoCore 4-Stage Pipeline + Kogge-Stone ALU (41 blocks)"
            .to_string(),
        die_width_um: 56.0,
        die_height_um: 52.0, // 13 rows x 4.0 um
        row_height_um: row_h,
        target_freq_ghz: 4.20,
        ambient_temp_k,
        raw_gate_count: raw_gates,
        cells,
        nets,
    }
}

fn build_dual_core_mesi_netlist(ambient_temp_k: f64) -> LayoutNetlist {
    let row_h = 4.0;
    let mut cells = Vec::new();
    let mut nets = Vec::new();

    let mut core_l1_outs = Vec::new();
    for core in 0..2 {
        let pfx = format!("c{}", core);
        let fe = push_cell(
            &mut cells,
            format!("{}_if_id_fetch", pfx),
            "CORE_FE",
            CellDomain::ControlForwarding,
            5.4,
            row_h,
            68.0,
            22.0,
            4.2,
            0.52,
            true,
        );
        let rf = push_cell(
            &mut cells,
            format!("{}_zmm_regfile", pfx),
            "RF_8X512",
            CellDomain::SequentialReg,
            5.8,
            row_h,
            135.0,
            18.0,
            5.0,
            0.66,
            true,
        );
        let fwd = push_cell(
            &mut cells,
            format!("{}_fwd_bypass", pfx),
            "MUX_FWD",
            CellDomain::ControlForwarding,
            4.8,
            row_h,
            125.0,
            18.0,
            4.5,
            0.70,
            false,
        );
        let mut alus = Vec::new();
        for a in 0..4 {
            alus.push(push_cell(
                &mut cells,
                format!("{}_ks_alu_s{}", pfx, a),
                "KS_ADDSUB32",
                CellDomain::AluDatapath,
                5.0,
                row_h,
                220.0,
                44.0,
                5.6,
                0.84,
                false,
            ));
        }
        let rot = push_cell(
            &mut cells,
            format!("{}_rot_blend", pfx),
            "ROT_BLEND",
            CellDomain::AluDatapath,
            5.2,
            row_h,
            175.0,
            30.0,
            4.8,
            0.76,
            false,
        );
        let wb = push_cell(
            &mut cells,
            format!("{}_wb_latch", pfx),
            "DFFR_512B",
            CellDomain::SequentialReg,
            5.0,
            row_h,
            98.0,
            15.0,
            4.4,
            0.65,
            true,
        );
        let l1_priv = push_cell(
            &mut cells,
            format!("{}_l1_private", pfx),
            "SRAM_L1_PRIV",
            CellDomain::SramCache,
            6.4,
            row_h,
            52.0,
            25.0,
            5.5,
            0.40,
            true,
        );
        let l1_coh = push_cell(
            &mut cells,
            format!("{}_l1_coherent", pfx),
            "SRAM_L1_COH",
            CellDomain::SramCache,
            6.4,
            row_h,
            78.0,
            27.0,
            5.8,
            0.55,
            true,
        );
        push_net(
            &mut nets,
            format!("{}_fe_rf", pfx),
            fe,
            vec![rf, fwd],
            1.8,
            0.50,
        );
        push_net(
            &mut nets,
            format!("{}_rf_fwd", pfx),
            rf,
            vec![fwd],
            2.0,
            0.60,
        );
        push_net(
            &mut nets,
            format!("{}_fwd_alu", pfx),
            fwd,
            alus.clone(),
            2.4,
            0.72,
        );
        push_net(
            &mut nets,
            format!("{}_fwd_rot", pfx),
            fwd,
            vec![rot],
            1.7,
            0.64,
        );
        for (i, &alu) in alus.iter().enumerate() {
            push_net(
                &mut nets,
                format!("{}_alu_wb_{}", pfx, i),
                alu,
                vec![wb],
                2.2,
                0.70,
            );
        }
        push_net(
            &mut nets,
            format!("{}_rot_wb", pfx),
            rot,
            vec![wb],
            1.7,
            0.62,
        );
        push_net(
            &mut nets,
            format!("{}_wb_mem", pfx),
            wb,
            vec![fwd, l1_priv, l1_coh],
            2.3,
            0.68,
        );
        core_l1_outs.push(l1_coh);
    }

    // Hardware MESI Snooping Coherence Controller & Shared L2 SRAM
    let mesi_arb = push_cell(
        &mut cells,
        "mesi_bus_arbiter",
        "MESI_ARB",
        CellDomain::CoherenceBus,
        5.5,
        row_h,
        145.0,
        24.0,
        4.8,
        0.74,
        false,
    );
    let mut mesi_dir = Vec::new();
    for bank in 0..4 {
        mesi_dir.push(push_cell(
            &mut cells,
            format!("mesi_dir_lines{}", bank),
            "MESI_FSM_8L",
            CellDomain::CoherenceBus,
            5.2,
            row_h,
            110.0,
            26.0,
            4.5,
            0.68,
            true,
        ));
    }
    let snoop_xbar = push_cell(
        &mut cells,
        "mesi_snoop_xbar",
        "XBAR_M2S",
        CellDomain::CoherenceBus,
        6.0,
        row_h,
        165.0,
        28.0,
        5.6,
        0.75,
        false,
    );
    let mut l2_banks = Vec::new();
    for b in 0..6 {
        l2_banks.push(push_cell(
            &mut cells,
            format!("shared_l2_bank{}", b),
            "SRAM_L2_COH",
            CellDomain::SramCache,
            6.8,
            row_h,
            48.0,
            30.0,
            6.2,
            0.38,
            true,
        ));
    }

    push_net(
        &mut nets,
        "c0_bus_req",
        core_l1_outs[0],
        vec![mesi_arb, snoop_xbar],
        2.5,
        0.65,
    );
    push_net(
        &mut nets,
        "c1_bus_req",
        core_l1_outs[1],
        vec![mesi_arb, snoop_xbar],
        2.5,
        0.65,
    );
    push_net(
        &mut nets,
        "arb_to_dir",
        mesi_arb,
        mesi_dir.clone(),
        2.2,
        0.68,
    );
    for (i, &d) in mesi_dir.iter().enumerate() {
        push_net(
            &mut nets,
            format!("dir_snoop_{}", i),
            d,
            vec![snoop_xbar],
            2.0,
            0.64,
        );
    }
    push_net(
        &mut nets,
        "snoop_to_l2",
        snoop_xbar,
        l2_banks.clone(),
        2.1,
        0.58,
    );
    push_net(
        &mut nets,
        "l2_to_cores",
        l2_banks[0],
        vec![core_l1_outs[0], core_l1_outs[1]],
        2.0,
        0.52,
    );

    let raw_gates = cells.len();
    LayoutNetlist {
        design_name: "thermo_cluster_soc_mesi".to_string(),
        source_label: "Built-in Dual-Core MESI Coherent 5nm SoC + Shared L2 (34 blocks)"
            .to_string(),
        die_width_um: 60.0,
        die_height_um: 52.0,
        row_height_um: row_h,
        target_freq_ghz: 4.20,
        ambient_temp_k,
        raw_gate_count: raw_gates,
        cells,
        nets,
    }
}

fn build_wddl_aes_shield_netlist(ambient_temp_k: f64) -> LayoutNetlist {
    let row_h = 3.0;
    let mut cells = Vec::new();
    let mut nets = Vec::new();

    // Precharge wave controller + 8-bit dual-rail key-mix XOR array
    let pre_ctrl = push_cell(
        &mut cells,
        "wddl_precharge_drv",
        "PRECH_WAVE",
        CellDomain::ControlForwarding,
        4.6,
        row_h,
        130.0,
        14.0,
        4.2,
        1.00,
        true,
    );

    let mut key_xors = Vec::new();
    let mut sbox_true = Vec::new();
    let mut sbox_comp = Vec::new();
    let mut out_regs = Vec::new();

    for bit in 0..8 {
        let kx = push_cell(
            &mut cells,
            format!("wddl_key_xor_b{}", bit),
            "WDDL_XOR_DR",
            CellDomain::CryptoShield,
            3.8,
            row_h,
            165.0,
            18.0,
            3.6,
            1.00,
            false,
        );
        let st = push_cell(
            &mut cells,
            format!("wddl_sbox_t_b{}", bit),
            "GF256_SBOX_T",
            CellDomain::AluDatapath,
            4.8,
            row_h,
            210.0,
            42.0,
            5.2,
            1.00,
            false,
        );
        let sc = push_cell(
            &mut cells,
            format!("wddl_sbox_f_b{}", bit),
            "GF256_SBOX_F",
            CellDomain::CryptoShield,
            4.8,
            row_h,
            210.0,
            42.0,
            5.2,
            1.00,
            false,
        );
        let reg = push_cell(
            &mut cells,
            format!("wddl_out_dff_b{}", bit),
            "DFFR_DUALRAIL",
            CellDomain::SequentialReg,
            4.2,
            row_h,
            95.0,
            14.0,
            3.8,
            1.00,
            true,
        );
        push_net(
            &mut nets,
            format!("pre_to_b{}", bit),
            pre_ctrl,
            vec![kx, st, sc],
            1.4,
            1.00,
        );
        push_net(
            &mut nets,
            format!("kx_to_sbox_b{}", bit),
            kx,
            vec![st, sc],
            2.4,
            1.00,
        );
        push_net(
            &mut nets,
            format!("sbox_t_out_b{}", bit),
            st,
            vec![reg],
            2.5,
            1.00,
        );
        push_net(
            &mut nets,
            format!("sbox_f_out_b{}", bit),
            sc,
            vec![reg],
            2.5,
            1.00,
        );
        key_xors.push(kx);
        sbox_true.push(st);
        sbox_comp.push(sc);
        out_regs.push(reg);
    }

    // Cross-bit GF(2^8) affine diffusion nets connecting neighboring S-Box slices
    for bit in 0..8 {
        let next = (bit + 1) % 8;
        let next2 = (bit + 3) % 8;
        push_net(
            &mut nets,
            format!("gf_affine_t_{}", bit),
            sbox_true[bit],
            vec![sbox_true[next], sbox_comp[next2]],
            1.6,
            1.00,
        );
    }

    // Dual-rail balance monitor + key register bank
    let key_reg = push_cell(
        &mut cells,
        "aes_key_reg_128",
        "SRAM_KEY",
        CellDomain::SramCache,
        5.5,
        row_h,
        40.0,
        16.0,
        4.0,
        0.20,
        true,
    );
    push_net(&mut nets, "key_bus", key_reg, key_xors, 1.5, 0.25);

    let hw_chk = push_cell(
        &mut cells,
        "wddl_hw8_monitor",
        "COMB_HW_CHK",
        CellDomain::CoherenceBus,
        4.6,
        row_h,
        62.0,
        20.0,
        3.5,
        0.50,
        false,
    );
    push_net(
        &mut nets,
        "out_to_hw_chk",
        out_regs[0],
        vec![hw_chk],
        1.2,
        0.50,
    );

    let raw_gates = cells.len();
    LayoutNetlist {
        design_name: "wddl_aes_sbox_shield".to_string(),
        source_label: "Built-in WDDL Dual-Rail AES-128 S-Box 5nm Shield (35 blocks)".to_string(),
        die_width_um: 46.0,
        die_height_um: 39.0, // 13 rows x 3.0 um
        row_height_um: row_h,
        target_freq_ghz: 4.20,
        ambient_temp_k,
        raw_gate_count: raw_gates,
        cells,
        nets,
    }
}

// ================================================================================================
// 4. Deterministic Placement, Abacus-Style Row Legalization, Elmore Wire-RC & 2D Thermal Solver
// ================================================================================================

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }
        (self.next_u64() as usize) % bound
    }
}

fn net_hpwl(xs: &[f64], ys: &[f64], cells: &[LayoutCellSpec], net: &LayoutNetSpec) -> f64 {
    let drv = net.driver_cell;
    let mut min_x = xs[drv] + 0.5 * cells[drv].width_um;
    let mut max_x = min_x;
    let mut min_y = ys[drv] + 0.5 * cells[drv].height_um;
    let mut max_y = min_y;
    for &s in &net.sink_cells {
        let cx = xs[s] + 0.5 * cells[s].width_um;
        let cy = ys[s] + 0.5 * cells[s].height_um;
        min_x = min_x.min(cx);
        max_x = max_x.max(cx);
        min_y = min_y.min(cy);
        max_y = max_y.max(cy);
    }
    (max_x - min_x) + (max_y - min_y)
}

fn total_weighted_hpwl(xs: &[f64], ys: &[f64], netlist: &LayoutNetlist) -> f64 {
    netlist
        .nets
        .iter()
        .map(|n| n.weight * net_hpwl(xs, ys, &netlist.cells, n))
        .sum()
}

/// Fast $O(N + 64)$ 2D spatial thermal-density cost aligned with the 16x16 Neumann finite-difference
/// silicon solver: penalizes both squared local bin power density and peak hotspot concentration,
/// accounting for reduced lateral heat-spreading conductance at die edges/corners.
fn thermal_density_cost(xs: &[f64], ys: &[f64], netlist: &LayoutNetlist) -> f64 {
    const BINS: usize = 8;
    let mut bins = [[0.0f64; BINS]; BINS];
    let bw = (netlist.die_width_um / (BINS as f64)).max(1e-3);
    let bh = (netlist.die_height_um / (BINS as f64)).max(1e-3);

    for (i, c) in netlist.cells.iter().enumerate() {
        let cx = xs[i] + 0.5 * c.width_um;
        let cy = ys[i] + 0.5 * c.height_um;
        let bx = ((cx / bw).floor() as isize).clamp(0, (BINS - 1) as isize) as usize;
        let by = ((cy / bh).floor() as isize).clamp(0, (BINS - 1) as isize) as usize;
        // Distribute cell power across centroid bin + mild lateral Gaussian bleed to neighbors
        bins[by][bx] += c.power_mw * 0.68;
        let spill = c.power_mw * 0.08;
        if bx > 0 {
            bins[by][bx - 1] += spill;
        } else {
            bins[by][bx] += spill;
        }
        if bx + 1 < BINS {
            bins[by][bx + 1] += spill;
        } else {
            bins[by][bx] += spill;
        }
        if by > 0 {
            bins[by - 1][bx] += spill;
        } else {
            bins[by][bx] += spill;
        }
        if by + 1 < BINS {
            bins[by + 1][bx] += spill;
        } else {
            bins[by][bx] += spill;
        }
    }

    let mut sum_sq = 0.0;
    let mut peak = 0.0f64;
    for (y, row) in bins.iter().enumerate() {
        for (x, &p) in row.iter().enumerate() {
            // Edge/corner tiles have fewer lateral silicon neighbors -> higher self-thermal impedance
            let mut neighbors = 4.0f64;
            if x == 0 || x + 1 == BINS {
                neighbors -= 1.0;
            }
            if y == 0 || y + 1 == BINS {
                neighbors -= 1.0;
            }
            let edge_impedance = 1.0 + 0.18 * (4.0 - neighbors);
            let eff_p = p * edge_impedance;
            sum_sq += eff_p * eff_p;
            peak = peak.max(eff_p);
        }
    }
    sum_sq + 4.0 * peak * peak
}

/// Deterministic Abacus-style row legalization guaranteeing 0 geometric overlaps and die-bounds
/// compliance (mirroring `FormalLean.legalizeRow_pairwise_non_overlapping` & `disjoint_rows_no_overlap`).
fn legalize_placement(
    xs: &mut [f64],
    ys: &mut [f64],
    netlist: &LayoutNetlist,
) -> (Vec<usize>, f64, f64, usize) {
    let row_h = netlist.row_height_um;
    let mut num_rows = (netlist.die_height_um / row_h).floor().max(1.0) as usize;
    let mut die_w = netlist.die_width_um;

    // Ensure die has sufficient total row capacity for all cells (fail-safe growth if needed)
    let total_w: f64 = netlist.cells.iter().map(|c| c.width_um).sum();
    let max_cell_w: f64 = netlist.cells.iter().map(|c| c.width_um).fold(0.1, f64::max);
    if die_w < max_cell_w * 1.1 {
        die_w = max_cell_w * 2.0;
    }
    while (num_rows as f64) * die_w < total_w * 1.15 {
        num_rows += 1;
    }
    let die_h = (num_rows as f64) * row_h;

    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); num_rows];
    let mut row_used_w: Vec<f64> = vec![0.0; num_rows];

    // Sort cells by target y, then target x, and assign to nearest row with capacity
    let mut order: Vec<usize> = (0..netlist.cells.len()).collect();
    order.sort_by(|&a, &b| {
        ys[a]
            .total_cmp(&ys[b])
            .then_with(|| xs[a].total_cmp(&xs[b]))
            .then_with(|| a.cmp(&b))
    });

    for cid in order {
        let cw = netlist.cells[cid].width_um;
        let target_row =
            ((ys[cid] / row_h).round() as isize).clamp(0, (num_rows - 1) as isize) as usize;

        // Find nearest row to `target_row` that fits `cw` without overflowing `die_w`
        let mut chosen = None;
        for delta in 0..num_rows {
            if target_row + delta < num_rows && row_used_w[target_row + delta] + cw <= die_w + 1e-9
            {
                chosen = Some(target_row + delta);
                break;
            }
            if delta > 0
                && target_row >= delta
                && row_used_w[target_row - delta] + cw <= die_w + 1e-9
            {
                chosen = Some(target_row - delta);
                break;
            }
        }
        let r = match chosen {
            Some(r) => r,
            None => {
                // Expand die width slightly if extreme fragmentation prevented fit
                let best_r = row_used_w
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1.total_cmp(b.1))
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                die_w = die_w.max(row_used_w[best_r] + cw + 0.01);
                best_r
            }
        };
        rows[r].push(cid);
        row_used_w[r] += cw;
    }

    // Pack each row left-to-right preserving target x ordering (Abacus-style)
    let mut row_of_cell = vec![0usize; netlist.cells.len()];
    for (r, row_cells) in rows.iter_mut().enumerate() {
        row_cells.sort_by(|&a, &b| xs[a].total_cmp(&xs[b]).then_with(|| a.cmp(&b)));
        let total_row_w: f64 = row_cells.iter().map(|&c| netlist.cells[c].width_um).sum();
        let mut cursor = 0.0f64;
        let mut rem_w = total_row_w;

        for &cid in row_cells.iter() {
            let cw = netlist.cells[cid].width_um;
            let max_allowed = (die_w - rem_w).max(cursor);
            let target_x = xs[cid].clamp(cursor, max_allowed);
            xs[cid] = target_x;
            ys[cid] = (r as f64) * row_h;
            row_of_cell[cid] = r;
            cursor = target_x + cw;
            rem_w -= cw;
        }
    }

    (row_of_cell, die_w, die_h, num_rows)
}

/// Independent $O(N^2)$ post-legalization DRC verification: returns `(overlap_count, out_of_bounds_count)`.
pub fn verify_legal_placement(
    cells: &[PlacedCell],
    die_width_um: f64,
    die_height_um: f64,
) -> (usize, usize) {
    let eps = 1e-6;
    let mut overlaps = 0usize;
    let mut oob = 0usize;
    for i in 0..cells.len() {
        let a = &cells[i];
        if a.x_um < -eps
            || a.y_um < -eps
            || a.x_um + a.width_um > die_width_um + eps
            || a.y_um + a.height_um > die_height_um + eps
        {
            oob += 1;
        }
        for b in cells.iter().skip(i + 1) {
            let sep_x =
                (a.x_um + a.width_um <= b.x_um + eps) || (b.x_um + b.width_um <= a.x_um + eps);
            let sep_y =
                (a.y_um + a.height_um <= b.y_um + eps) || (b.y_um + b.height_um <= a.y_um + eps);
            if !sep_x && !sep_y {
                overlaps += 1;
            }
        }
    }
    (overlaps, oob)
}

/// 5nm BEOL (M1-M4 Cu/Ru) Elmore wire-RC parasitics and switching energy for a single net.
fn compute_net_wire_rc(
    net: &LayoutNetSpec,
    placed: &[PlacedCell],
    cells_spec: &[LayoutCellSpec],
) -> RoutedNetMetrics {
    let drv = &placed[net.driver_cell];
    let mut min_x = drv.cx();
    let mut max_x = min_x;
    let mut min_y = drv.cy();
    let mut max_y = min_y;
    let mut c_load_ff = 0.0;
    for &s in &net.sink_cells {
        let sc = &placed[s];
        min_x = min_x.min(sc.cx());
        max_x = max_x.max(sc.cx());
        min_y = min_y.min(sc.cy());
        max_y = max_y.max(sc.cy());
        c_load_ff += cells_spec[s].pin_cap_ff;
    }
    // Steiner-tree scaling factor (~1.12 for multi-fanout nets >= 3 pins)
    let fanout_factor = if net.sink_cells.len() >= 3 {
        1.0 + 0.08 * ((net.sink_cells.len() as f64) - 1.0).ln().max(0.0)
    } else {
        1.0
    };
    let hpwl_um = ((max_x - min_x) + (max_y - min_y)) * fanout_factor;

    // 5nm BEOL Metal Layer Assignment:
    //   M1-M2 local routing (<= 22 um): R = 65 Ohm/um (0.065 kOhm/um), C = 0.18 fF/um
    //   M3-M4 semi-global (> 22 um):    R = 18 Ohm/um (0.018 kOhm/um), C = 0.21 fF/um
    let (metal_layer, r_kohm_per_um, c_ff_per_um) = if hpwl_um <= 22.0 {
        ("M1-M2", 0.065, 0.18)
    } else {
        ("M3-M4", 0.018, 0.21)
    };

    let wire_res_kohm = r_kohm_per_um * hpwl_um;
    let wire_cap_ff = c_ff_per_um * hpwl_um;
    // Exact SI Elmore delay: 1 kOhm * 1 fF == 1 ps
    let elmore_delay_ps = 0.69 * wire_res_kohm * (0.5 * wire_cap_ff + c_load_ff);
    // Dynamic wire switching energy per cycle: E = alpha * C_wire * Vdd^2 (fJ)
    let wire_energy_fj = net.toggle_alpha * wire_cap_ff * NOMINAL_VDD_V * NOMINAL_VDD_V;

    RoutedNetMetrics {
        name: net.name.clone(),
        driver_cell: net.driver_cell,
        sink_cells: net.sink_cells.clone(),
        hpwl_um,
        metal_layer,
        wire_res_kohm,
        wire_cap_ff,
        elmore_delay_ps,
        wire_energy_fj,
    }
}

/// 16x16 steady-state 2D finite-difference silicon thermal solver (`k_Si = 130 W/(m*K)`).
/// Solves lateral heat diffusion + vertical heat-sink dissipation via Gauss-Seidel relaxation.
fn solve_2d_thermal_grid(
    placed: &[PlacedCell],
    die_width_um: f64,
    die_height_um: f64,
    ambient_temp_k: f64,
) -> [[f64; THERMAL_GRID_DIM]; THERMAL_GRID_DIM] {
    let mut tile_power_w = [[0.0f64; THERMAL_GRID_DIM]; THERMAL_GRID_DIM];
    let tile_w = (die_width_um / (THERMAL_GRID_DIM as f64)).max(1e-3);
    let tile_h = (die_height_um / (THERMAL_GRID_DIM as f64)).max(1e-3);

    for cell in placed {
        let p_w = cell.power_mw * 1e-3;
        let ix0 = ((cell.x_um / tile_w).floor() as isize).clamp(0, (THERMAL_GRID_DIM - 1) as isize)
            as usize;
        let ix1 = (((cell.x_um + cell.width_um) / tile_w).floor() as isize)
            .clamp(0, (THERMAL_GRID_DIM - 1) as isize) as usize;
        let iy0 = ((cell.y_um / tile_h).floor() as isize).clamp(0, (THERMAL_GRID_DIM - 1) as isize)
            as usize;
        let iy1 = (((cell.y_um + cell.height_um) / tile_h).floor() as isize)
            .clamp(0, (THERMAL_GRID_DIM - 1) as isize) as usize;

        let span_count = ((ix1 - ix0 + 1) * (iy1 - iy0 + 1)) as f64;
        let per_tile = p_w / span_count;
        for row in tile_power_w.iter_mut().take(iy1 + 1).skip(iy0) {
            for slot in row.iter_mut().take(ix1 + 1).skip(ix0) {
                *slot += per_tile;
            }
        }
    }

    // Physical 2D silicon slab thermal conductances per grid tile:
    //   Lateral silicon conduction (effective 50 um thinned silicon die, k_Si = 130 W/(m*K)):
    //     G_lat = k_Si * t_si = 130 * 50e-6 = 0.0065 W/K (for square tile)
    //   Vertical TIM + copper spreader conductance to ambient heat-sink:
    //     Scale smoothly with tile area so macro-scale (~50 um) and micro-scale (~4 um) dies
    //     both produce realistic 5nm thermal rise & gradients.
    let g_lat_x = 0.0065 * (tile_h / tile_w);
    let g_lat_y = 0.0065 * (tile_w / tile_h);
    let g_vert = 0.0022;

    let mut temp = [[ambient_temp_k; THERMAL_GRID_DIM]; THERMAL_GRID_DIM];
    for _iter in 0..90 {
        for y in 0..THERMAL_GRID_DIM {
            for x in 0..THERMAL_GRID_DIM {
                let mut sum_gt = g_vert * ambient_temp_k + tile_power_w[y][x];
                let mut sum_g = g_vert;
                if x > 0 {
                    sum_gt += g_lat_x * temp[y][x - 1];
                    sum_g += g_lat_x;
                }
                if x + 1 < THERMAL_GRID_DIM {
                    sum_gt += g_lat_x * temp[y][x + 1];
                    sum_g += g_lat_x;
                }
                if y > 0 {
                    sum_gt += g_lat_y * temp[y - 1][x];
                    sum_g += g_lat_y;
                }
                if y + 1 < THERMAL_GRID_DIM {
                    sum_gt += g_lat_y * temp[y + 1][x];
                    sum_g += g_lat_y;
                }
                temp[y][x] = sum_gt / sum_g;
            }
        }
    }
    temp
}

/// Static Timing Analysis (longest combinational path between sequential/PI endpoints)
/// returning `(pre_layout_gate_delay_ps, critical_wire_elmore_ps)`.
fn compute_post_layout_sta(
    netlist: &LayoutNetlist,
    routed_nets: &[RoutedNetMetrics],
) -> (f64, f64) {
    let n = netlist.cells.len();
    // Build combinational adjacency list (breaking paths at sequential flip-flops/SRAM latches)
    let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for rn in routed_nets {
        let u = rn.driver_cell;
        for &v in &rn.sink_cells {
            if !netlist.cells[v].is_sequential && u != v {
                adj[u].push((v, rn.elmore_delay_ps));
            }
        }
    }

    // Bounded Bellman-Ford / DAG relaxation (up to 12 logic levels) for cycle-safe longest path
    let mut gate_arr: Vec<f64> = netlist.cells.iter().map(|c| c.intrinsic_delay_ps).collect();
    let mut total_arr: Vec<f64> = gate_arr.clone();

    let max_depth = n.min(12);
    for _ in 0..max_depth {
        let mut next_gate = gate_arr.clone();
        let mut next_total = total_arr.clone();
        let mut changed = false;
        for u in 0..n {
            for &(v, wire_ps) in &adj[u] {
                let cand_gate = gate_arr[u] + netlist.cells[v].intrinsic_delay_ps;
                let cand_total = total_arr[u] + wire_ps + netlist.cells[v].intrinsic_delay_ps;
                if cand_total > next_total[v] + 1e-9 {
                    next_total[v] = cand_total;
                    next_gate[v] = cand_gate;
                    changed = true;
                }
            }
        }
        gate_arr = next_gate;
        total_arr = next_total;
        if !changed {
            break;
        }
    }

    // Add final output net wire delay into sequential capture endpoints
    let mut best_gate = 0.0f64;
    let mut best_total = 0.0f64;
    for rn in routed_nets {
        let u = rn.driver_cell;
        for &v in &rn.sink_cells {
            if netlist.cells[v].is_sequential {
                let g = gate_arr[u] + 10.0; // setup + clk-to-q margin (10 ps)
                let t = total_arr[u] + rn.elmore_delay_ps + 10.0;
                if t > best_total {
                    best_total = t;
                    best_gate = g;
                }
            }
        }
    }

    // Fallback if netlist is purely combinational
    if best_total <= 0.0 {
        for i in 0..n {
            if total_arr[i] > best_total {
                best_total = total_arr[i];
                best_gate = gate_arr[i];
            }
        }
    }

    let wire_ps = (best_total - best_gate).max(0.0);
    (best_gate.max(1.0), wire_ps)
}

/// Run deterministic 2D placement, row legalization, BEOL Elmore wire-RC extraction,
/// post-layout STA, and 16x16 2D silicon thermal solving for one objective.
pub fn place_and_analyze_layout(
    netlist: &LayoutNetlist,
    objective: PlacementObjective,
) -> LayoutReport {
    let n = netlist.cells.len();
    let mut rng = XorShift64::new(0x51C0_1000_0000_0001 ^ (n as u64));

    // Initial scattered placement inside die bounds
    let mut xs = vec![0.0; n];
    let mut ys = vec![0.0; n];
    for i in 0..n {
        let max_x = (netlist.die_width_um - netlist.cells[i].width_um).max(0.0);
        let max_y = (netlist.die_height_um - netlist.cells[i].height_um).max(0.0);
        xs[i] = rng.next_f64() * max_x;
        ys[i] = rng.next_f64() * max_y;
    }

    let init_hpwl = total_weighted_hpwl(&xs, &ys, netlist).max(1.0);
    let init_therm = thermal_density_cost(&xs, &ys, netlist).max(1.0);

    let thermal_w = match objective {
        PlacementObjective::WirelengthOnly => 0.0,
        PlacementObjective::ThermalAware { thermal_weight } => thermal_weight.clamp(0.0, 0.95),
    };

    let eval_cost = |cur_x: &[f64], cur_y: &[f64]| -> f64 {
        let h_norm = total_weighted_hpwl(cur_x, cur_y, netlist) / init_hpwl;
        if thermal_w <= 0.0 {
            h_norm
        } else {
            let t_norm = thermal_density_cost(cur_x, cur_y, netlist) / init_therm;
            (1.0 - thermal_w) * h_norm + thermal_w * t_norm
        }
    };

    let mut cur_cost = eval_cost(&xs, &ys);
    let mut best_xs = xs.clone();
    let mut best_ys = ys.clone();
    let mut best_cost = cur_cost;

    // Fast deterministic Simulated Annealing (adaptive iteration budget <= 3200 steps)
    let sa_iters = (n * 55).clamp(1200, 3200);
    for step in 0..sa_iters {
        let progress = (step as f64) / (sa_iters as f64);
        let temp = 0.12 * (1.0 - progress).powi(2) + 0.0005;
        let move_span = (1.0 - 0.75 * progress).max(0.15);

        let do_swap = n >= 2 && (rng.next_u64() & 1) == 0;
        if do_swap {
            let i = rng.next_usize(n);
            let j = rng.next_usize(n);
            if i == j {
                continue;
            }
            let (old_xi, old_yi, old_xj, old_yj) = (xs[i], ys[i], xs[j], ys[j]);
            xs[i] = old_xj.clamp(
                0.0,
                (netlist.die_width_um - netlist.cells[i].width_um).max(0.0),
            );
            ys[i] = old_yj.clamp(
                0.0,
                (netlist.die_height_um - netlist.cells[i].height_um).max(0.0),
            );
            xs[j] = old_xi.clamp(
                0.0,
                (netlist.die_width_um - netlist.cells[j].width_um).max(0.0),
            );
            ys[j] = old_yi.clamp(
                0.0,
                (netlist.die_height_um - netlist.cells[j].height_um).max(0.0),
            );

            let new_cost = eval_cost(&xs, &ys);
            let delta = new_cost - cur_cost;
            if delta <= 0.0 || rng.next_f64() < (-delta / temp).exp() {
                cur_cost = new_cost;
                if new_cost < best_cost {
                    best_cost = new_cost;
                    best_xs.copy_from_slice(&xs);
                    best_ys.copy_from_slice(&ys);
                }
            } else {
                xs[i] = old_xi;
                ys[i] = old_yi;
                xs[j] = old_xj;
                ys[j] = old_yj;
            }
        } else {
            let i = rng.next_usize(n);
            let (old_x, old_y) = (xs[i], ys[i]);
            let dx = (rng.next_f64() * 2.0 - 1.0) * netlist.die_width_um * 0.45 * move_span;
            let dy = (rng.next_f64() * 2.0 - 1.0) * netlist.die_height_um * 0.45 * move_span;
            xs[i] = (old_x + dx).clamp(
                0.0,
                (netlist.die_width_um - netlist.cells[i].width_um).max(0.0),
            );
            ys[i] = (old_y + dy).clamp(
                0.0,
                (netlist.die_height_um - netlist.cells[i].height_um).max(0.0),
            );

            let new_cost = eval_cost(&xs, &ys);
            let delta = new_cost - cur_cost;
            if delta <= 0.0 || rng.next_f64() < (-delta / temp).exp() {
                cur_cost = new_cost;
                if new_cost < best_cost {
                    best_cost = new_cost;
                    best_xs.copy_from_slice(&xs);
                    best_ys.copy_from_slice(&ys);
                }
            } else {
                xs[i] = old_x;
                ys[i] = old_y;
            }
        }
    }

    xs = best_xs;
    ys = best_ys;

    // Deterministic Abacus-style row legalization (zero overlaps guaranteed)
    let (mut row_indices, mut die_w, mut die_h, mut row_count) =
        legalize_placement(&mut xs, &mut ys, netlist);

    // Post-legalization exact-grid thermal-gradient refinement for Thermal-Aware mode:
    // Directly identifies the hottest cell on the legalized 16x16 Gauss-Seidel silicon grid
    // and tests relocating it toward cooler whitespace tiles or swapping it with cooler cells,
    // accepting moves that strictly improve the joint (1 - w)*HPWL + w*PeakTemp objective.
    if thermal_w > 0.0 && n >= 4 {
        let make_placed = |cx: &[f64], cy: &[f64], rows: &[usize]| -> Vec<PlacedCell> {
            netlist
                .cells
                .iter()
                .enumerate()
                .map(|(i, c)| PlacedCell {
                    id: c.id,
                    name: c.name.clone(),
                    cell_type: c.cell_type.clone(),
                    domain: c.domain,
                    x_um: cx[i],
                    y_um: cy[i],
                    width_um: c.width_um,
                    height_um: c.height_um,
                    row_index: rows[i],
                    power_mw: c.power_mw,
                    local_temp_k: netlist.ambient_temp_k,
                })
                .collect()
        };
        let grid_stats = |g: &[[f64; THERMAL_GRID_DIM]; THERMAL_GRID_DIM]| -> (f64, usize, usize) {
            let mut peak = f64::NEG_INFINITY;
            let mut min_t = f64::INFINITY;
            let mut min_x = 0usize;
            let mut min_y = 0usize;
            for (y, row) in g.iter().enumerate() {
                for (x, &t) in row.iter().enumerate() {
                    if t > peak {
                        peak = t;
                    }
                    if t < min_t {
                        min_t = t;
                        min_x = x;
                        min_y = y;
                    }
                }
            }
            (peak, min_x, min_y)
        };

        let mut cur_grid = solve_2d_thermal_grid(
            &make_placed(&xs, &ys, &row_indices),
            die_w,
            die_h,
            netlist.ambient_temp_k,
        );
        let (base_peak, _, _) = grid_stats(&cur_grid);
        let base_hpwl = total_weighted_hpwl(&xs, &ys, netlist).max(1.0);
        let base_rise = (base_peak - netlist.ambient_temp_k).max(0.5);
        let mut best_obj = 1.0f64;

        for iter in 0..40 {
            let (_cur_peak, cool_gx, cool_gy) = grid_stats(&cur_grid);
            let tile_w = (die_w / (THERMAL_GRID_DIM as f64)).max(1e-3);
            let tile_h = (die_h / (THERMAL_GRID_DIM as f64)).max(1e-3);

            // Find the hottest cell on the current 16x16 silicon grid
            let mut hot_cell = 0usize;
            let mut hot_temp = f64::NEG_INFINITY;
            for i in 0..n {
                let gx = (((xs[i] + 0.5 * netlist.cells[i].width_um) / tile_w).floor() as isize)
                    .clamp(0, (THERMAL_GRID_DIM - 1) as isize) as usize;
                let gy = (((ys[i] + 0.5 * netlist.cells[i].height_um) / tile_h).floor() as isize)
                    .clamp(0, (THERMAL_GRID_DIM - 1) as isize) as usize;
                let t = cur_grid[gy][gx];
                if t > hot_temp {
                    hot_temp = t;
                    hot_cell = i;
                }
            }

            let mut cand_x = xs.clone();
            let mut cand_y = ys.clone();
            if iter % 2 == 0 {
                // Move hottest cell toward the coolest tile (+ deterministic jitter)
                let jitter_x = (rng.next_f64() - 0.5) * tile_w * 3.0;
                let jitter_y = (rng.next_f64() - 0.5) * tile_h * 3.0;
                let tx = ((cool_gx as f64 + 0.5) * tile_w + jitter_x)
                    .clamp(0.0, (die_w - netlist.cells[hot_cell].width_um).max(0.0));
                let ty = ((cool_gy as f64 + 0.5) * tile_h + jitter_y)
                    .clamp(0.0, (die_h - netlist.cells[hot_cell].height_um).max(0.0));
                cand_x[hot_cell] = tx;
                cand_y[hot_cell] = ty;
            } else {
                // Swap hottest cell with a randomly chosen cooler cell
                let other = rng.next_usize(n);
                if other == hot_cell {
                    continue;
                }
                cand_x.swap(hot_cell, other);
                cand_y.swap(hot_cell, other);
            }

            let (cand_rows, cand_w, cand_h, cand_rc) =
                legalize_placement(&mut cand_x, &mut cand_y, netlist);
            let cand_grid = solve_2d_thermal_grid(
                &make_placed(&cand_x, &cand_y, &cand_rows),
                cand_w,
                cand_h,
                netlist.ambient_temp_k,
            );
            let (cand_peak, _, _) = grid_stats(&cand_grid);
            let cand_hpwl = total_weighted_hpwl(&cand_x, &cand_y, netlist);
            let cand_obj = (1.0 - thermal_w) * (cand_hpwl / base_hpwl)
                + thermal_w * ((cand_peak - netlist.ambient_temp_k) / base_rise);
            if cand_obj + 1e-6 < best_obj {
                best_obj = cand_obj;
                xs = cand_x;
                ys = cand_y;
                row_indices = cand_rows;
                die_w = cand_w;
                die_h = cand_h;
                row_count = cand_rc;
                cur_grid = cand_grid;
            }
        }
    }

    let mut placed: Vec<PlacedCell> = netlist
        .cells
        .iter()
        .enumerate()
        .map(|(i, c)| PlacedCell {
            id: c.id,
            name: c.name.clone(),
            cell_type: c.cell_type.clone(),
            domain: c.domain,
            x_um: xs[i],
            y_um: ys[i],
            width_um: c.width_um,
            height_um: c.height_um,
            row_index: row_indices[i],
            power_mw: c.power_mw,
            local_temp_k: netlist.ambient_temp_k,
        })
        .collect();

    // Independent DRC overlap & boundary check
    let (overlap_count, out_of_bounds_count) = verify_legal_placement(&placed, die_w, die_h);

    // Solve 16x16 2D steady-state silicon thermal grid
    let thermal_grid_k = solve_2d_thermal_grid(&placed, die_w, die_h, netlist.ambient_temp_k);
    let mut peak_temp_k = f64::NEG_INFINITY;
    let mut min_temp_k = f64::INFINITY;
    let mut sum_temp_k = 0.0;
    for row in &thermal_grid_k {
        for &t in row {
            peak_temp_k = peak_temp_k.max(t);
            min_temp_k = min_temp_k.min(t);
            sum_temp_k += t;
        }
    }
    let avg_temp_k = sum_temp_k / ((THERMAL_GRID_DIM * THERMAL_GRID_DIM) as f64);

    // Sample local silicon temperature at each cell's centroid
    let tile_w = (die_w / (THERMAL_GRID_DIM as f64)).max(1e-3);
    let tile_h = (die_h / (THERMAL_GRID_DIM as f64)).max(1e-3);
    for cell in &mut placed {
        let gx = ((cell.cx() / tile_w).floor() as isize).clamp(0, (THERMAL_GRID_DIM - 1) as isize)
            as usize;
        let gy = ((cell.cy() / tile_h).floor() as isize).clamp(0, (THERMAL_GRID_DIM - 1) as isize)
            as usize;
        cell.local_temp_k = thermal_grid_k[gy][gx];
    }

    // Extract 5nm BEOL Elmore Wire-RC parasitics on every net
    let routed_nets: Vec<RoutedNetMetrics> = netlist
        .nets
        .iter()
        .map(|net| compute_net_wire_rc(net, &placed, &netlist.cells))
        .collect();

    let total_hpwl_um: f64 = routed_nets.iter().map(|r| r.hpwl_um).sum();
    let max_net_hpwl_um: f64 = routed_nets.iter().map(|r| r.hpwl_um).fold(0.0, f64::max);
    let total_wire_cap_ff: f64 = routed_nets.iter().map(|r| r.wire_cap_ff).sum();
    let total_wire_energy_pj_per_cycle: f64 =
        routed_nets.iter().map(|r| r.wire_energy_fj).sum::<f64>() * 1e-3;
    let total_cell_power_mw: f64 = placed.iter().map(|c| c.power_mw).sum();
    let total_cell_area_um2: f64 = placed.iter().map(|c| c.width_um * c.height_um).sum();
    let die_utilization_pct = (total_cell_area_um2 / (die_w * die_h).max(1e-9)) * 100.0;

    // Post-layout Static Timing Analysis
    let (pre_layout_gate_delay_ps, critical_wire_elmore_ps) =
        compute_post_layout_sta(netlist, &routed_nets);
    let post_layout_total_delay_ps = pre_layout_gate_delay_ps + critical_wire_elmore_ps;
    let pre_layout_fmax_ghz = 1000.0 / pre_layout_gate_delay_ps;
    let post_layout_fmax_ghz = 1000.0 / post_layout_total_delay_ps;
    let wire_delay_derating_pct = (critical_wire_elmore_ps / post_layout_total_delay_ps) * 100.0;
    let timing_met = post_layout_fmax_ghz >= netlist.target_freq_ghz;

    LayoutReport {
        design_name: netlist.design_name.clone(),
        source_label: netlist.source_label.clone(),
        objective_label: objective.label(),
        die_width_um: die_w,
        die_height_um: die_h,
        row_height_um: netlist.row_height_um,
        row_count,
        raw_gate_count: netlist.raw_gate_count,
        placed_cell_count: placed.len(),
        net_count: routed_nets.len(),
        total_cell_area_um2,
        die_utilization_pct,
        overlap_count,
        out_of_bounds_count,
        total_hpwl_um,
        max_net_hpwl_um,
        total_wire_cap_ff,
        total_wire_energy_pj_per_cycle,
        total_cell_power_mw,
        pre_layout_gate_delay_ps,
        critical_wire_elmore_ps,
        post_layout_total_delay_ps,
        pre_layout_fmax_ghz,
        post_layout_fmax_ghz,
        wire_delay_derating_pct,
        target_freq_ghz: netlist.target_freq_ghz,
        timing_met,
        ambient_temp_k: netlist.ambient_temp_k,
        peak_temp_k,
        avg_temp_k,
        min_temp_k,
        thermal_gradient_k: peak_temp_k - min_temp_k,
        thermal_grid_k,
        cells: placed,
        nets: routed_nets,
    }
}

/// Honest head-to-head A/B comparison of Wirelength-Only (HPWL) vs. Thermal-Aware placement.
pub fn compare_hpwl_vs_thermal_aware(
    netlist: &LayoutNetlist,
    thermal_weight: f64,
) -> LayoutComparisonReport {
    let hpwl_only = place_and_analyze_layout(netlist, PlacementObjective::WirelengthOnly);
    let thermal_aware = place_and_analyze_layout(
        netlist,
        PlacementObjective::ThermalAware {
            thermal_weight: thermal_weight.clamp(0.05, 0.95),
        },
    );

    let peak_temp_reduction_k = hpwl_only.peak_temp_k - thermal_aware.peak_temp_k;
    let thermal_gradient_reduction_k =
        hpwl_only.thermal_gradient_k - thermal_aware.thermal_gradient_k;
    let hpwl_delta_pct = if hpwl_only.total_hpwl_um > 1e-9 {
        ((thermal_aware.total_hpwl_um - hpwl_only.total_hpwl_um) / hpwl_only.total_hpwl_um) * 100.0
    } else {
        0.0
    };
    let wire_energy_delta_pct = if hpwl_only.total_wire_energy_pj_per_cycle > 1e-12 {
        ((thermal_aware.total_wire_energy_pj_per_cycle - hpwl_only.total_wire_energy_pj_per_cycle)
            / hpwl_only.total_wire_energy_pj_per_cycle)
            * 100.0
    } else {
        0.0
    };
    let post_layout_fmax_delta_ghz =
        thermal_aware.post_layout_fmax_ghz - hpwl_only.post_layout_fmax_ghz;
    let both_legal_zero_overlaps = hpwl_only.overlap_count == 0
        && hpwl_only.out_of_bounds_count == 0
        && thermal_aware.overlap_count == 0
        && thermal_aware.out_of_bounds_count == 0;

    LayoutComparisonReport {
        hpwl_only,
        thermal_aware,
        peak_temp_reduction_k,
        thermal_gradient_reduction_k,
        hpwl_delta_pct,
        wire_energy_delta_pct,
        post_layout_fmax_delta_ghz,
        both_legal_zero_overlaps,
    }
}

// ================================================================================================
// 5. IEEE / OpenROAD DEF 5.8 Exporter & Standalone Vector SVG Silicon Die Renderer
// ================================================================================================

/// Export legalized 2D physical placement in IEEE/OpenROAD-compatible DEF 5.8 format (DBU = 1000/um = 1 nm).
pub fn export_layout_def(report: &LayoutReport) -> String {
    let mut out = String::new();
    let w_nm = (report.die_width_um * 1000.0).round() as i64;
    let h_nm = (report.die_height_um * 1000.0).round() as i64;
    let row_h_nm = (report.row_height_um * 1000.0).round() as i64;

    out.push_str("# THERMO_SIM v1.0.0 5nm Physical Silicon Layout (DEF 5.8)\n");
    out.push_str(&format!(
        "# Objective: {} | HPWL: {:.2} um | Peak Temp: {:.2} K | Overlaps: {}\n",
        report.objective_label, report.total_hpwl_um, report.peak_temp_k, report.overlap_count
    ));
    out.push_str("VERSION 5.8 ;\n");
    out.push_str("DIVIDERCHAR \"/\" ;\n");
    out.push_str("BUSBITCHARS \"[]\" ;\n");
    out.push_str(&format!("DESIGN {} ;\n", report.design_name));
    out.push_str("UNITS DISTANCE MICRONS 1000 ;\n");
    out.push_str(&format!("DIEAREA ( 0 0 ) ( {} {} ) ;\n\n", w_nm, h_nm));

    for r in 0..report.row_count {
        let orient = if r % 2 == 0 { "N" } else { "FS" };
        let num_sites = (w_nm / 40).max(1);
        out.push_str(&format!(
            "ROW ROW_{} thermo_cmos5_site 0 {} {} DO {} BY 1 STEP 40 0 ;\n",
            r,
            (r as i64) * row_h_nm,
            orient,
            num_sites
        ));
    }

    out.push_str(&format!("\nCOMPONENTS {} ;\n", report.cells.len()));
    for c in &report.cells {
        let x_nm = (c.x_um * 1000.0).round() as i64;
        let y_nm = (c.y_um * 1000.0).round() as i64;
        let orient = if c.row_index % 2 == 0 { "N" } else { "FS" };
        out.push_str(&format!(
            "  - {} {} + PLACED ( {} {} ) {} ;\n",
            c.name, c.cell_type, x_nm, y_nm, orient
        ));
    }
    out.push_str("END COMPONENTS\n\n");

    out.push_str(&format!("NETS {} ;\n", report.nets.len()));
    for net in &report.nets {
        let drv_name = &report.cells[net.driver_cell].name;
        out.push_str(&format!("  - {} ( {} Y )", net.name, drv_name));
        for &s in &net.sink_cells {
            out.push_str(&format!(" ( {} A )", report.cells[s].name));
        }
        out.push_str(" ;\n");
    }
    out.push_str("END NETS\n\n");
    out.push_str("END DESIGN\n");
    out
}

fn thermal_rgb(temp_k: f64, min_k: f64, max_k: f64) -> String {
    let span = (max_k - min_k).max(0.5);
    let t = ((temp_k - min_k) / span).clamp(0.0, 1.0);
    let r = (16.0 + t * 235.0).round() as u8;
    let g = (40.0
        + if t < 0.5 {
            t * 2.0 * 140.0
        } else {
            (1.0 - t) * 2.0 * 140.0
        })
    .round() as u8;
    let b = (110.0 * (1.0 - t) + 20.0).round() as u8;
    format!("rgb({},{},{})", r, g, b)
}

/// Export standalone interactive-grade vector SVG silicon die render (16x16 thermal heatmap underlay,
/// standard-cell rows, legalized cells, and M1-M4 routing flightlines).
pub fn export_layout_svg(report: &LayoutReport) -> String {
    let svg_w = 720.0f64;
    let svg_h = 620.0f64;
    let pad_l = 42.0;
    let pad_t = 52.0;
    let pad_r = 24.0;
    let pad_b = 34.0;
    let draw_w = svg_w - pad_l - pad_r;
    let draw_h = svg_h - pad_t - pad_b;
    let scale = (draw_w / report.die_width_um).min(draw_h / report.die_height_um);
    let die_px_w = report.die_width_um * scale;
    let die_px_h = report.die_height_um * scale;
    let ox = pad_l + 0.5 * (draw_w - die_px_w);
    let oy = pad_t + 0.5 * (draw_h - die_px_h);

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" style=\"background:#050811;font-family:monospace\">\n",
        svg_w, svg_h, svg_w, svg_h
    ));
    svg.push_str(&format!(
        "  <text x=\"20\" y=\"24\" fill=\"#f8fafc\" font-size=\"13\" font-weight=\"bold\">{} — {}</text>\n",
        report.design_name, report.objective_label
    ));
    svg.push_str(&format!(
        "  <text x=\"20\" y=\"41\" fill=\"#94a3b8\" font-size=\"10.5\">HPWL={:.1} um | WireRC={:.2} ps | Fmax={:.2} GHz | Peak={:.2} K | Overlaps={}</text>\n",
        report.total_hpwl_um,
        report.critical_wire_elmore_ps,
        report.post_layout_fmax_ghz,
        report.peak_temp_k,
        report.overlap_count
    ));

    // 16x16 2D Thermal Grid Underlay
    let tile_px_w = die_px_w / (THERMAL_GRID_DIM as f64);
    let tile_px_h = die_px_h / (THERMAL_GRID_DIM as f64);
    for y in 0..THERMAL_GRID_DIM {
        for x in 0..THERMAL_GRID_DIM {
            let col = thermal_rgb(
                report.thermal_grid_k[y][x],
                report.min_temp_k,
                report.peak_temp_k,
            );
            let rx = ox + (x as f64) * tile_px_w;
            let ry = oy + die_px_h - ((y + 1) as f64) * tile_px_h;
            svg.push_str(&format!(
                "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" fill-opacity=\"0.42\"/>\n",
                rx,
                ry,
                tile_px_w + 0.4,
                tile_px_h + 0.4,
                col
            ));
        }
    }

    // Die boundary & standard-cell row guides
    svg.push_str(&format!(
        "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"none\" stroke=\"#38bdf8\" stroke-width=\"1.5\"/>\n",
        ox, oy, die_px_w, die_px_h
    ));
    for r in 1..report.row_count {
        let ry = oy + die_px_h - (r as f64) * report.row_height_um * scale;
        svg.push_str(&format!(
            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#1e293b\" stroke-width=\"0.6\" stroke-dasharray=\"3 3\"/>\n",
            ox, ry, ox + die_px_w, ry
        ));
    }

    // Metal flightlines (M1-M2 cyan, M3-M4 amber)
    for net in report.nets.iter().take(120) {
        let drv = &report.cells[net.driver_cell];
        let x1 = ox + drv.cx() * scale;
        let y1 = oy + die_px_h - drv.cy() * scale;
        let stroke = if net.metal_layer == "M1-M2" {
            "#22d3ee"
        } else {
            "#fbbf24"
        };
        for &s in &net.sink_cells {
            let sc = &report.cells[s];
            let x2 = ox + sc.cx() * scale;
            let y2 = oy + die_px_h - sc.cy() * scale;
            svg.push_str(&format!(
                "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{}\" stroke-opacity=\"0.35\" stroke-width=\"0.9\"/>\n",
                x1, y1, x2, y2, stroke
            ));
        }
    }

    // Legalized Cells
    for c in &report.cells {
        let rx = ox + c.x_um * scale;
        let ry = oy + die_px_h - (c.y_um + c.height_um) * scale;
        let rw = (c.width_um * scale).max(2.0);
        let rh = (c.height_um * scale).max(2.0);
        svg.push_str(&format!(
            "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"2\" fill=\"{}\" fill-opacity=\"0.78\" stroke=\"#0f172a\" stroke-width=\"1.0\"/>\n",
            rx,
            ry,
            rw,
            rh,
            c.domain.color_hex()
        ));
        if rw >= 34.0 && rh >= 14.0 {
            let lbl = if c.name.len() > 11 {
                &c.name[..11]
            } else {
                &c.name
            };
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" fill=\"#050811\" font-size=\"7.5\" font-weight=\"bold\" text-anchor=\"middle\">{}</text>\n",
                rx + 0.5 * rw,
                ry + 0.5 * rh + 2.5,
                lbl
            ));
        }
    }

    svg.push_str(&format!(
        "  <text x=\"{:.2}\" y=\"{:.2}\" fill=\"#64748b\" font-size=\"9.5\">Die: {:.1} um x {:.1} um ({} rows, {:.1}% util) | Ambient {:.2} K</text>\n",
        ox,
        svg_h - 10.0,
        report.die_width_um,
        report.die_height_um,
        report.row_count,
        report.die_utilization_pct,
        report.ambient_temp_k
    ));
    svg.push_str("</svg>\n");
    svg
}

/// Export standalone vector SVG die render showing 16x16 thermal underlay, legalized 5nm cells,
/// and true orthogonal M1-M4 Manhattan routed wires + inter-layer vias.
pub fn export_routed_layout_svg(
    report: &LayoutReport,
    routing: &crate::manhattan_router::RoutingReport,
) -> String {
    let svg_w = 720.0f64;
    let svg_h = 620.0f64;
    let pad_l = 42.0;
    let pad_t = 54.0;
    let pad_r = 24.0;
    let pad_b = 34.0;
    let draw_w = svg_w - pad_l - pad_r;
    let draw_h = svg_h - pad_t - pad_b;
    let scale = (draw_w / report.die_width_um).min(draw_h / report.die_height_um);
    let die_px_w = report.die_width_um * scale;
    let die_px_h = report.die_height_um * scale;
    let ox = pad_l + 0.5 * (draw_w - die_px_w);
    let oy = pad_t + 0.5 * (draw_h - die_px_h);

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" style=\"background:#050811;font-family:monospace\">\n",
        svg_w, svg_h, svg_w, svg_h
    ));
    svg.push_str(&format!(
        "  <text x=\"20\" y=\"24\" fill=\"#f8fafc\" font-size=\"13\" font-weight=\"bold\">{} — {} (M1-M4 Routed)</text>\n",
        report.design_name, report.objective_label
    ));
    svg.push_str(&format!(
        "  <text x=\"20\" y=\"42\" fill=\"#94a3b8\" font-size=\"10.5\">Routed={:.1} um ({:.2}x HPWL) | Vias={} | Shorts={} | Post-Route Fmax={:.2} GHz | Peak={:.2} K</text>\n",
        routing.total_routed_len_um,
        routing.detour_ratio,
        routing.total_vias,
        routing.drc_short_count,
        routing.post_route_fmax_ghz,
        report.peak_temp_k
    ));

    let tile_px_w = die_px_w / (THERMAL_GRID_DIM as f64);
    let tile_px_h = die_px_h / (THERMAL_GRID_DIM as f64);
    for y in 0..THERMAL_GRID_DIM {
        for x in 0..THERMAL_GRID_DIM {
            let col = thermal_rgb(
                report.thermal_grid_k[y][x],
                report.min_temp_k,
                report.peak_temp_k,
            );
            let rx = ox + (x as f64) * tile_px_w;
            let ry = oy + die_px_h - ((y + 1) as f64) * tile_px_h;
            svg.push_str(&format!(
                "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" fill-opacity=\"0.38\"/>\n",
                rx, ry, tile_px_w + 0.4, tile_px_h + 0.4, col
            ));
        }
    }

    svg.push_str(&format!(
        "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"none\" stroke=\"#38bdf8\" stroke-width=\"1.5\"/>\n",
        ox, oy, die_px_w, die_px_h
    ));

    // Legalized cells
    for c in &report.cells {
        let rx = ox + c.x_um * scale;
        let ry = oy + die_px_h - (c.y_um + c.height_um) * scale;
        let rw = (c.width_um * scale).max(2.0);
        let rh = (c.height_um * scale).max(2.0);
        svg.push_str(&format!(
            "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"2\" fill=\"{}\" fill-opacity=\"0.55\" stroke=\"#0f172a\" stroke-width=\"0.9\"/>\n",
            rx, ry, rw, rh, c.domain.color_hex()
        ));
    }

    // Orthogonal M1-M4 metal segments
    for seg in &routing.segments {
        let x1 = ox + seg.x1_um * scale;
        let y1 = oy + die_px_h - seg.y1_um * scale;
        let x2 = ox + seg.x2_um * scale;
        let y2 = oy + die_px_h - seg.y2_um * scale;
        let col = match seg.layer {
            1 => "#22d3ee", // M1 H
            2 => "#34d399", // M2 H
            3 => "#fbbf24", // M3 V
            _ => "#fb7185", // M4 V
        };
        svg.push_str(&format!(
            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{}\" stroke-opacity=\"0.82\" stroke-width=\"1.25\"/>\n",
            x1, y1, x2, y2, col
        ));
    }

    // Inter-layer vias
    for via in &routing.vias {
        let vx = ox + via.x_um * scale;
        let vy = oy + die_px_h - via.y_um * scale;
        svg.push_str(&format!(
            "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"2.6\" height=\"2.6\" fill=\"#f8fafc\" fill-opacity=\"0.92\"/>\n",
            vx - 1.3,
            vy - 1.3
        ));
    }

    svg.push_str(&format!(
        "  <text x=\"{:.2}\" y=\"{:.2}\" fill=\"#64748b\" font-size=\"9.5\">Die: {:.1}x{:.1} um | M1(cyan) M2(green) H | M3(amber) M4(rose) V | Vias(white) | Max Cong {:.1}%</text>\n",
        ox,
        svg_h - 10.0,
        report.die_width_um,
        report.die_height_um,
        routing.max_congestion_pct
    ));
    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_builtin_designs_legal_zero_overlaps_and_thermal_aware_cools_hotspot() {
        for design in [
            BuiltinLayoutDesign::ThermoCorePipeline,
            BuiltinLayoutDesign::DualCoreMesiSoc,
            BuiltinLayoutDesign::WddlAesSboxShield,
        ] {
            let netlist = build_builtin_layout_netlist(design, 300.15);
            let cmp = compare_hpwl_vs_thermal_aware(&netlist, 0.65);

            println!(
                "[{}] HPWL: {:.1}->{:.1} um ({:+.1}%) | PeakT: {:.2}->{:.2} K (saved {:+.2} K) | WireRC: {:.2}->{:.2} ps | Fmax: {:.2}->{:.2} GHz",
                design.slug(),
                cmp.hpwl_only.total_hpwl_um,
                cmp.thermal_aware.total_hpwl_um,
                cmp.hpwl_delta_pct,
                cmp.hpwl_only.peak_temp_k,
                cmp.thermal_aware.peak_temp_k,
                cmp.peak_temp_reduction_k,
                cmp.hpwl_only.critical_wire_elmore_ps,
                cmp.thermal_aware.critical_wire_elmore_ps,
                cmp.hpwl_only.post_layout_fmax_ghz,
                cmp.thermal_aware.post_layout_fmax_ghz
            );

            assert!(
                cmp.both_legal_zero_overlaps,
                "Expected 0 overlaps & in-bounds for {}",
                design.slug()
            );
            assert!(cmp.hpwl_only.total_hpwl_um > 0.0);
            assert!(cmp.thermal_aware.total_hpwl_um > 0.0);
            assert!(cmp.hpwl_only.critical_wire_elmore_ps > 0.0);
            assert!(cmp.hpwl_only.post_layout_fmax_ghz < cmp.hpwl_only.pre_layout_fmax_ghz);
            assert!(
                cmp.peak_temp_reduction_k > 0.0,
                "Expected thermal-aware placement to reduce peak hotspot on {}: delta={:.3} K",
                design.slug(),
                cmp.peak_temp_reduction_k
            );

            let def = export_layout_def(&cmp.thermal_aware);
            assert!(def.contains("VERSION 5.8 ;"));
            assert!(def.contains("COMPONENTS "));
            assert!(def.contains("END DESIGN"));

            let svg = export_layout_svg(&cmp.thermal_aware);
            assert!(svg.starts_with("<svg "));
            assert!(svg.contains("</svg>"));
        }
    }

    #[test]
    fn test_parse_yosys_structural_gate_netlist_and_legalize() {
        let sample_yosys = r#"
/* Generated by Yosys 0.40 */
module mini_alu_5nm(clk, rst_n, a, b, y);
  input clk;
  input rst_n;
  input a;
  input b;
  output y;
  wire _0_, _1_, _2_, _3_;
  NAND2_X1 _g0_ ( .A(a), .B(b), .Y(_0_) );
  XOR2_X1  _g1_ ( .A(_0_), .B(b), .Y(_1_) );
  AND2_X1  _g2_ ( .A(_0_), .B(_1_), .Y(_2_) );
  OR2_X1   _g3_ ( .A(_1_), .B(_2_), .Y(_3_) );
  DFFR_X1  _g4_ ( .CLK(clk), .RST_N(rst_n), .D(_3_), .Q(y) );
endmodule
"#;
        let netlist = parse_yosys_gate_netlist(sample_yosys, 300.15).expect("parse yosys netlist");
        assert_eq!(netlist.design_name, "mini_alu_5nm");
        assert_eq!(netlist.raw_gate_count, 5);
        assert_eq!(netlist.cells.len(), 5);
        assert!(netlist.nets.len() >= 4);

        let report = place_and_analyze_layout(&netlist, PlacementObjective::WirelengthOnly);
        assert_eq!(report.overlap_count, 0);
        assert_eq!(report.out_of_bounds_count, 0);
        assert!(report.total_hpwl_um > 0.0);
        assert!(report.post_layout_fmax_ghz > 0.0);
    }
}
