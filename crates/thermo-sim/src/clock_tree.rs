//! Zero-Dependency Balanced DME / H-Tree Clock-Tree Synthesis (M5/M6 + `CLKBUF_X4`)
//! & Skew-Aware Setup + Hold Sign-Off STA (`clock_tree`)
//!
//! Completes the 5nm physical back-end timing sign-off pipeline:
//! 1. Extracts all sequential flip-flop / SRAM clock sinks (`is_sequential == true`).
//! 2. Synthesizes a balanced binary **Deferred-Merge Embedding (DME) / H-Tree** on dedicated
//!    upper metal clock layers (`M5` horizontal, `M6` vertical, `Via56`) with `CLKBUF_X4`
//!    buffers and a root Glitch-Free Integrated Clock Gate (`CLK_ROOT_ICG`).
//! 3. Computes temperature-coupled Elmore clock arrival times (coupling the 16x16 2D silicon
//!    thermal gradient into M5/M6 copper/ruthenium resistivity), true clock skew, and clock
//!    tree dynamic switching power (`C_clk * Vdd^2 * f_clk`).
//! 4. Performs **Skew-Aware Setup & Hold STA** with automatic hold-buffer insertion matching
//!    `FormalLean.htree_equal_branch_zero_skew`, `dme_merge_balances_skew`, and
//!    `hold_buffer_repairs_without_breaking_setup`.

use crate::manhattan_router::RoutingReport;
use crate::physical_layout::{LayoutNetlist, LayoutReport, NOMINAL_VDD_V, THERMAL_GRID_DIM};

/// Dedicated 5nm upper-metal M5/M6 clock layer resistance (kOhm / um).
pub const CLK_WIRE_RES_KOHM_PER_UM: f64 = 0.045;
/// Dedicated 5nm upper-metal M5/M6 clock layer capacitance (fF / um).
pub const CLK_WIRE_CAP_FF_PER_UM: f64 = 0.22;
/// 5nm M5-to-M6 clock via resistance (kOhm).
pub const CLK_VIA_RES_KOHM: f64 = 0.025;
/// `CLKBUF_X4` intrinsic stage delay (ps).
pub const CLKBUF_X4_DELAY_PS: f64 = 11.5;
/// `CLKBUF_X4` input pin capacitance (fF).
pub const CLKBUF_X4_CAP_FF: f64 = 1.8;
/// `CLKBUF_X4` physical dimensions (um).
pub const CLKBUF_WIDTH_UM: f64 = 0.32;
pub const CLKBUF_HEIGHT_UM: f64 = 0.24;

/// 5nm `DFFR_X1` timing parameters for Setup & Hold STA (ps).
pub const DFF_TCQ_PS: f64 = 18.0;
pub const DFF_TSETUP_PS: f64 = 12.0;
pub const DFF_THOLD_PS: f64 = 8.0;
/// `BUF_X1` hold-repair buffer delay (ps).
pub const HOLD_BUF_DELAY_PS: f64 = 14.0;
/// Copper/Ruthenium temperature coefficient of resistance (1/K).
const TEMP_COEFF_RES_PER_K: f64 = 0.0039;

/// Single sequential clock sink with exact Elmore arrival time.
#[derive(Debug, Clone)]
pub struct ClockSinkArrival {
    pub cell_id: usize,
    pub cell_name: String,
    pub x_um: f64,
    pub y_um: f64,
    pub local_temp_k: f64,
    pub arrival_ps: f64,
    pub tree_depth: usize,
}

/// Inserted `CLKBUF_X4` (or root `CLK_ROOT_ICG`) buffer node inside the H-Tree.
#[derive(Debug, Clone)]
pub struct ClockBufferNode {
    pub id: usize,
    pub name: String,
    pub is_root_icg: bool,
    pub level: usize,
    pub x_um: f64,
    pub y_um: f64,
    pub width_um: f64,
    pub height_um: f64,
    pub arrival_ps: f64,
}

/// Orthogonal clock metal segment on dedicated upper layer `5 = M5 (H)` or `6 = M6 (V)`.
#[derive(Debug, Clone)]
pub struct ClockWireSegment {
    /// `5` = M5 Horizontal, `6` = M6 Vertical.
    pub layer: u8,
    pub x1_um: f64,
    pub y1_um: f64,
    pub x2_um: f64,
    pub y2_um: f64,
}

impl ClockWireSegment {
    pub fn length_um(&self) -> f64 {
        (self.x2_um - self.x1_um).abs() + (self.y2_um - self.y1_um).abs()
    }
}

/// Clock inter-layer via (`Via56` connecting M5<->M6, or `Via45` dropping to sink/M4).
#[derive(Debug, Clone)]
pub struct ClockVia {
    pub lower_layer: u8,
    pub upper_layer: u8,
    pub x_um: f64,
    pub y_um: f64,
}

/// Skew-Aware Setup & Hold Sign-Off STA summary (with automatic hold-buffer repair).
#[derive(Debug, Clone)]
pub struct SignoffStaReport {
    pub target_period_ps: f64,
    pub worst_data_path_ps: f64,
    pub shortest_data_path_ps: f64,
    pub clock_skew_ps: f64,
    pub setup_arrival_ps: f64,
    pub setup_required_ps: f64,
    pub setup_slack_ps: f64,
    pub setup_pass: bool,
    pub signoff_fmax_ghz: f64,
    pub hold_required_ps: f64,
    pub pre_fix_hold_slack_ps: f64,
    pub hold_buffers_inserted: usize,
    pub post_fix_hold_slack_ps: f64,
    pub hold_pass: bool,
}

/// Complete M5/M6 DME/H-Tree Clock-Tree Synthesis & Skew-Aware Sign-Off STA report.
#[derive(Debug, Clone)]
pub struct ClockTreeReport {
    pub sink_count: usize,
    pub buffer_count: usize,
    pub tree_depth: usize,
    pub root_x_um: f64,
    pub root_y_um: f64,
    pub total_clock_wire_um: f64,
    pub via56_count: usize,
    pub via45_count: usize,
    pub min_insertion_delay_ps: f64,
    pub max_insertion_delay_ps: f64,
    pub clock_skew_ps: f64,
    pub total_clock_cap_ff: f64,
    pub clock_power_mw: f64,
    pub sinks: Vec<ClockSinkArrival>,
    pub buffers: Vec<ClockBufferNode>,
    pub segments: Vec<ClockWireSegment>,
    pub vias: Vec<ClockVia>,
    pub sta: SignoffStaReport,
}

#[derive(Debug, Clone)]
struct CtsLeaf {
    cell_id: usize,
    name: String,
    x_um: f64,
    y_um: f64,
    cap_ff: f64,
    temp_k: f64,
}

#[derive(Debug, Clone)]
struct CtsTreeNode {
    x_um: f64,
    y_um: f64,
    subtree_delay_ps: f64,
    subtree_cap_ff: f64,
    depth: usize,
    buffer_id: Option<usize>,
    leaf: Option<CtsLeaf>,
    left: Option<Box<CtsTreeNode>>,
    right: Option<Box<CtsTreeNode>>,
}

fn sample_die_temp_k(layout: &LayoutReport, x_um: f64, y_um: f64) -> f64 {
    let gx = ((x_um / layout.die_width_um.max(1e-6)) * (THERMAL_GRID_DIM as f64))
        .floor()
        .clamp(0.0, (THERMAL_GRID_DIM - 1) as f64) as usize;
    let gy = ((y_um / layout.die_height_um.max(1e-6)) * (THERMAL_GRID_DIM as f64))
        .floor()
        .clamp(0.0, (THERMAL_GRID_DIM - 1) as f64) as usize;
    layout.thermal_grid_k[gy][gx]
}

/// Temperature-adjusted M5/M6 wire Elmore delay (ps) for a segment of length `len_um`
/// driving downstream load `load_cap_ff` at local silicon temperature `temp_k`.
fn clock_wire_elmore_ps(len_um: f64, load_cap_ff: f64, temp_k: f64, has_via: bool) -> f64 {
    if len_um <= 1e-9 && !has_via {
        return 0.0;
    }
    let temp_factor = (1.0 + TEMP_COEFF_RES_PER_K * (temp_k - 300.15)).max(0.85);
    let r_w = CLK_WIRE_RES_KOHM_PER_UM * temp_factor * len_um;
    let c_w = CLK_WIRE_CAP_FF_PER_UM * len_um;
    let r_via = if has_via { CLK_VIA_RES_KOHM } else { 0.0 };
    // Elmore RC: 0.5 * r_w * c_w + (r_w + r_via) * load_cap_ff (kOhm * fF = ps)
    0.5 * r_w * c_w + (r_w + r_via) * load_cap_ff
}

/// Snap coordinate to 20 nm grid strictly inside the die boundary with margin.
fn clamp_to_die(val: f64, max_dim: f64, margin: f64) -> f64 {
    let lo = margin.min(max_dim * 0.25);
    let hi = (max_dim - margin).max(lo);
    let clamped = val.clamp(lo, hi);
    (clamped * 50.0).round() / 50.0
}

fn build_dme_node(
    mut leaves: Vec<CtsLeaf>,
    split_x: bool,
    layout: &LayoutReport,
    next_buf_id: &mut usize,
) -> CtsTreeNode {
    if leaves.len() == 1 {
        let leaf = leaves.remove(0);
        return CtsTreeNode {
            x_um: leaf.x_um,
            y_um: leaf.y_um,
            subtree_delay_ps: 0.0,
            subtree_cap_ff: leaf.cap_ff,
            depth: 0,
            buffer_id: None,
            leaf: Some(leaf),
            left: None,
            right: None,
        };
    }

    if split_x {
        leaves.sort_by(|a, b| {
            a.x_um
                .total_cmp(&b.x_um)
                .then_with(|| a.y_um.total_cmp(&b.y_um))
                .then_with(|| a.cell_id.cmp(&b.cell_id))
        });
    } else {
        leaves.sort_by(|a, b| {
            a.y_um
                .total_cmp(&b.y_um)
                .then_with(|| a.x_um.total_cmp(&b.x_um))
                .then_with(|| a.cell_id.cmp(&b.cell_id))
        });
    }

    let mid = leaves.len() / 2;
    let right_leaves = leaves.split_off(mid);
    let left_node = build_dme_node(leaves, !split_x, layout, next_buf_id);
    let right_node = build_dme_node(right_leaves, !split_x, layout, next_buf_id);

    // Zero-Skew DME merge point along the Manhattan bounding segment between left and right
    let dx = right_node.x_um - left_node.x_um;
    let dy = right_node.y_um - left_node.y_um;
    let manhattan = dx.abs() + dy.abs();
    let avg_load = 0.5 * (left_node.subtree_cap_ff + right_node.subtree_cap_ff);
    let slope_ps_per_um = (CLK_WIRE_RES_KOHM_PER_UM * avg_load).max(0.05);
    let alpha = if manhattan > 1e-6 {
        let delta_d = right_node.subtree_delay_ps - left_node.subtree_delay_ps;
        (0.5 + delta_d / (2.0 * slope_ps_per_um * manhattan)).clamp(0.15, 0.85)
    } else {
        0.5
    };

    let raw_mx = left_node.x_um + alpha * dx;
    let raw_my = left_node.y_um + alpha * dy;
    let mx = clamp_to_die(raw_mx, layout.die_width_um, CLKBUF_WIDTH_UM);
    let my = clamp_to_die(raw_my, layout.die_height_um, CLKBUF_HEIGHT_UM);

    let local_t = sample_die_temp_k(layout, mx, my);
    let len_l = (mx - left_node.x_um).abs() + (my - left_node.y_um).abs();
    let len_r = (mx - right_node.x_um).abs() + (my - right_node.y_um).abs();
    let d_l = left_node.subtree_delay_ps
        + clock_wire_elmore_ps(len_l, left_node.subtree_cap_ff, local_t, true);
    let d_r = right_node.subtree_delay_ps
        + clock_wire_elmore_ps(len_r, right_node.subtree_cap_ff, local_t, true);

    let buf_id = *next_buf_id;
    *next_buf_id += 1;

    CtsTreeNode {
        x_um: mx,
        y_um: my,
        subtree_delay_ps: CLKBUF_X4_DELAY_PS + d_l.max(d_r),
        // Buffer isolates downstream capacitance; upstream only sees CLKBUF_X4 input cap
        subtree_cap_ff: CLKBUF_X4_CAP_FF,
        depth: left_node.depth.max(right_node.depth) + 1,
        buffer_id: Some(buf_id),
        leaf: None,
        left: Some(Box::new(left_node)),
        right: Some(Box::new(right_node)),
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_tree_geometry(
    node: &CtsTreeNode,
    level: usize,
    arrival_at_node_ps: f64,
    layout: &LayoutReport,
    buffers: &mut Vec<ClockBufferNode>,
    sinks: &mut Vec<ClockSinkArrival>,
    segments: &mut Vec<ClockWireSegment>,
    vias: &mut Vec<ClockVia>,
    total_cap_ff: &mut f64,
) {
    if let Some(leaf) = &node.leaf {
        // Ensure M5 landing pad at sink so Via45/Via56 always has clean M5 enclosure
        let pad_lo = (leaf.x_um - 0.03).max(0.03);
        let pad_hi = (leaf.x_um + 0.03).min(layout.die_width_um - 0.03);
        segments.push(ClockWireSegment {
            layer: 5,
            x1_um: pad_lo,
            y1_um: leaf.y_um,
            x2_um: pad_hi.max(pad_lo + 0.01),
            y2_um: leaf.y_um,
        });
        // Drop vertical Via45 at sequential sink pin
        vias.push(ClockVia {
            lower_layer: 4,
            upper_layer: 5,
            x_um: leaf.x_um,
            y_um: leaf.y_um,
        });
        *total_cap_ff += leaf.cap_ff;
        sinks.push(ClockSinkArrival {
            cell_id: leaf.cell_id,
            cell_name: leaf.name.clone(),
            x_um: leaf.x_um,
            y_um: leaf.y_um,
            local_temp_k: leaf.temp_k,
            arrival_ps: arrival_at_node_ps,
            tree_depth: level,
        });
        return;
    }

    let is_root = level == 0;
    let buf_id = node.buffer_id.unwrap_or(0);
    // M5 landing pad at clock buffer so vertical-only branches always enclose Via56 on M5
    let b_lo = (node.x_um - 0.03).max(0.03);
    let b_hi = (node.x_um + 0.03).min(layout.die_width_um - 0.03);
    segments.push(ClockWireSegment {
        layer: 5,
        x1_um: b_lo,
        y1_um: node.y_um,
        x2_um: b_hi.max(b_lo + 0.01),
        y2_um: node.y_um,
    });
    buffers.push(ClockBufferNode {
        id: buf_id,
        name: if is_root {
            "U_CLK_ROOT_ICG".to_string()
        } else {
            format!("U_CLKBUF_L{}_{}", level, buf_id)
        },
        is_root_icg: is_root,
        level,
        x_um: node.x_um,
        y_um: node.y_um,
        width_um: CLKBUF_WIDTH_UM,
        height_um: CLKBUF_HEIGHT_UM,
        arrival_ps: arrival_at_node_ps,
    });
    *total_cap_ff += CLKBUF_X4_CAP_FF;

    let post_buf_arrival = arrival_at_node_ps + CLKBUF_X4_DELAY_PS;

    for child_opt in [&node.left, &node.right] {
        let Some(child) = child_opt.as_deref() else {
            continue;
        };
        let dx = (child.x_um - node.x_um).abs();
        let dy = (child.y_um - node.y_um).abs();

        // Route orthogonal H-then-V: M5 (layer 5, Horizontal) then M6 (layer 6, Vertical)
        if dx > 1e-6 {
            segments.push(ClockWireSegment {
                layer: 5,
                x1_um: node.x_um,
                y1_um: node.y_um,
                x2_um: child.x_um,
                y2_um: node.y_um,
            });
        }
        if dy > 1e-6 {
            // Explicit Via56 at the M5->M6 bend (and at child if child connects to M5)
            vias.push(ClockVia {
                lower_layer: 5,
                upper_layer: 6,
                x_um: child.x_um,
                y_um: node.y_um,
            });
            segments.push(ClockWireSegment {
                layer: 6,
                x1_um: child.x_um,
                y1_um: node.y_um,
                x2_um: child.x_um,
                y2_um: child.y_um,
            });
            if child.leaf.is_some() || child.left.is_some() {
                vias.push(ClockVia {
                    lower_layer: 5,
                    upper_layer: 6,
                    x_um: child.x_um,
                    y_um: child.y_um,
                });
            }
        }
        // Ensure a minimal M5 stub if dx == 0 && dy == 0 so Via45 is always metal-enclosed
        if dx <= 1e-6 && dy <= 1e-6 {
            let x2 = clamp_to_die(node.x_um + 0.08, layout.die_width_um, 0.04);
            segments.push(ClockWireSegment {
                layer: 5,
                x1_um: node.x_um,
                y1_um: node.y_um,
                x2_um: x2,
                y2_um: node.y_um,
            });
        }

        let mid_x = 0.5 * (node.x_um + child.x_um);
        let mid_y = 0.5 * (node.y_um + child.y_um);
        let seg_temp = sample_die_temp_k(layout, mid_x, mid_y);
        let seg_len = dx + dy;
        *total_cap_ff += CLK_WIRE_CAP_FF_PER_UM * seg_len;
        let wire_d = clock_wire_elmore_ps(seg_len, child.subtree_cap_ff, seg_temp, dy > 1e-6);
        emit_tree_geometry(
            child,
            level + 1,
            post_buf_arrival + wire_d,
            layout,
            buffers,
            sinks,
            segments,
            vias,
            total_cap_ff,
        );
    }
}

/// Evaluate Skew-Aware Setup & Hold STA, automatically inserting `BUF_X1` hold-fixing buffers
/// if `pre_fix_hold_slack_ps < 0.0` (matching `FormalLean.hold_buffer_repairs_without_breaking_setup`).
pub fn evaluate_signoff_sta(
    target_freq_ghz: f64,
    worst_data_path_ps: f64,
    shortest_data_path_ps: f64,
    clock_skew_ps: f64,
) -> SignoffStaReport {
    let target_period_ps = 1000.0 / target_freq_ghz.max(0.1);
    let setup_arrival_ps = DFF_TCQ_PS + worst_data_path_ps;
    let setup_required_ps = target_period_ps - DFF_TSETUP_PS - clock_skew_ps;
    let setup_slack_ps = setup_required_ps - setup_arrival_ps;
    let signoff_fmax_ghz = 1000.0 / (setup_arrival_ps + DFF_TSETUP_PS + clock_skew_ps).max(1.0);

    let hold_required_ps = DFF_THOLD_PS + clock_skew_ps;
    let pre_fix_hold_slack_ps = (DFF_TCQ_PS + shortest_data_path_ps) - hold_required_ps;
    let hold_buffers_inserted = if pre_fix_hold_slack_ps < 0.0 {
        ((-pre_fix_hold_slack_ps) / HOLD_BUF_DELAY_PS).ceil() as usize
    } else {
        0
    };
    let post_fix_hold_slack_ps =
        pre_fix_hold_slack_ps + (hold_buffers_inserted as f64) * HOLD_BUF_DELAY_PS;

    SignoffStaReport {
        target_period_ps,
        worst_data_path_ps,
        shortest_data_path_ps,
        clock_skew_ps,
        setup_arrival_ps,
        setup_required_ps,
        setup_slack_ps,
        setup_pass: setup_slack_ps >= 0.0,
        signoff_fmax_ghz,
        hold_required_ps,
        pre_fix_hold_slack_ps,
        hold_buffers_inserted,
        post_fix_hold_slack_ps,
        hold_pass: post_fix_hold_slack_ps >= 0.0,
    }
}

/// Synthesize a balanced M5/M6 DME/H-Tree clock network for a legalized & routed 5nm layout
/// and execute full Skew-Aware Setup & Hold STA.
pub fn synthesize_clock_tree(
    netlist: &LayoutNetlist,
    layout: &LayoutReport,
    routing: &RoutingReport,
) -> ClockTreeReport {
    let mut leaves: Vec<CtsLeaf> = Vec::new();
    for (spec, placed) in netlist.cells.iter().zip(layout.cells.iter()) {
        if spec.is_sequential {
            leaves.push(CtsLeaf {
                cell_id: placed.id,
                name: placed.name.clone(),
                x_um: clamp_to_die(
                    placed.x_um + 0.5 * placed.width_um,
                    layout.die_width_um,
                    0.06,
                ),
                y_um: clamp_to_die(
                    placed.y_um + 0.5 * placed.height_um,
                    layout.die_height_um,
                    0.06,
                ),
                cap_ff: spec.pin_cap_ff.max(0.8),
                temp_k: placed.local_temp_k,
            });
        }
    }

    // Fallback if a netlist has no sequential markers (ensure valid single-sink clock root)
    if leaves.is_empty() && !layout.cells.is_empty() {
        let c = &layout.cells[0];
        leaves.push(CtsLeaf {
            cell_id: c.id,
            name: c.name.clone(),
            x_um: clamp_to_die(c.x_um + 0.5 * c.width_um, layout.die_width_um, 0.06),
            y_um: clamp_to_die(c.y_um + 0.5 * c.height_um, layout.die_height_um, 0.06),
            cap_ff: 1.2,
            temp_k: c.local_temp_k,
        });
    }

    let mut buffers = Vec::new();
    let mut sinks = Vec::new();
    let mut segments = Vec::new();
    let mut vias = Vec::new();
    let mut total_cap_ff = 0.0;

    let (root_x, root_y, tree_depth) = if leaves.is_empty() {
        (0.5 * layout.die_width_um, 0.5 * layout.die_height_um, 0)
    } else if leaves.len() == 1 {
        let leaf = &leaves[0];
        let rx = clamp_to_die(leaf.x_um, layout.die_width_um, CLKBUF_WIDTH_UM);
        let ry = clamp_to_die(leaf.y_um, layout.die_height_um, CLKBUF_HEIGHT_UM);
        buffers.push(ClockBufferNode {
            id: 0,
            name: "U_CLK_ROOT_ICG".to_string(),
            is_root_icg: true,
            level: 0,
            x_um: rx,
            y_um: ry,
            width_um: CLKBUF_WIDTH_UM,
            height_um: CLKBUF_HEIGHT_UM,
            arrival_ps: 0.0,
        });
        // Connect root ICG at (rx, ry) to single sequential sink at (leaf.x_um, leaf.y_um)
        let pad_lo = (leaf.x_um - 0.03).max(0.03);
        let pad_hi = (leaf.x_um + 0.03).min(layout.die_width_um - 0.03);
        segments.push(ClockWireSegment {
            layer: 5,
            x1_um: pad_lo,
            y1_um: leaf.y_um,
            x2_um: pad_hi.max(pad_lo + 0.01),
            y2_um: leaf.y_um,
        });
        if (rx - leaf.x_um).abs() > 1e-6 {
            segments.push(ClockWireSegment {
                layer: 5,
                x1_um: rx,
                y1_um: ry,
                x2_um: leaf.x_um,
                y2_um: ry,
            });
        }
        if (ry - leaf.y_um).abs() > 1e-6 {
            vias.push(ClockVia {
                lower_layer: 5,
                upper_layer: 6,
                x_um: leaf.x_um,
                y_um: ry,
            });
            segments.push(ClockWireSegment {
                layer: 6,
                x1_um: leaf.x_um,
                y1_um: ry,
                x2_um: leaf.x_um,
                y2_um: leaf.y_um,
            });
            vias.push(ClockVia {
                lower_layer: 5,
                upper_layer: 6,
                x_um: leaf.x_um,
                y_um: leaf.y_um,
            });
        }
        vias.push(ClockVia {
            lower_layer: 4,
            upper_layer: 5,
            x_um: leaf.x_um,
            y_um: leaf.y_um,
        });
        total_cap_ff = CLKBUF_X4_CAP_FF + leaf.cap_ff;
        sinks.push(ClockSinkArrival {
            cell_id: leaf.cell_id,
            cell_name: leaf.name.clone(),
            x_um: leaf.x_um,
            y_um: leaf.y_um,
            local_temp_k: leaf.temp_k,
            arrival_ps: CLKBUF_X4_DELAY_PS,
            tree_depth: 1,
        });
        (rx, ry, 1)
    } else {
        let mut next_buf_id = 0usize;
        let root = build_dme_node(leaves, true, layout, &mut next_buf_id);
        let rx = root.x_um;
        let ry = root.y_um;
        let depth = root.depth;
        emit_tree_geometry(
            &root,
            0,
            0.0,
            layout,
            &mut buffers,
            &mut sinks,
            &mut segments,
            &mut vias,
            &mut total_cap_ff,
        );
        (rx, ry, depth)
    };

    let min_insertion_delay_ps = sinks
        .iter()
        .map(|s| s.arrival_ps)
        .fold(f64::INFINITY, f64::min);
    let max_insertion_delay_ps = sinks
        .iter()
        .map(|s| s.arrival_ps)
        .fold(f64::NEG_INFINITY, f64::max);
    let (min_d, max_d) = if sinks.is_empty() {
        (0.0, 0.0)
    } else {
        (min_insertion_delay_ps, max_insertion_delay_ps)
    };
    let clock_skew_ps = (max_d - min_d).max(0.0);

    let total_clock_wire_um: f64 = segments.iter().map(|s| s.length_um()).sum();
    let via56_count = vias.iter().filter(|v| v.lower_layer == 5).count();
    let via45_count = vias.iter().filter(|v| v.lower_layer == 4).count();

    // Dynamic clock power: P = C_total(fF) * 1e-15 * Vdd^2 * f(GHz) * 1e9 * 1000 mW
    // = C_total_ff * Vdd^2 * f_ghz * 1e-3 mW
    let clock_power_mw =
        total_cap_ff * NOMINAL_VDD_V * NOMINAL_VDD_V * netlist.target_freq_ghz * 1e-3;

    // Shortest combinational + wire path for Hold STA
    let min_comb_ps = netlist
        .cells
        .iter()
        .filter(|c| !c.is_sequential)
        .map(|c| c.intrinsic_delay_ps)
        .fold(f64::INFINITY, f64::min);
    let min_wire_ps = routing
        .net_summaries
        .iter()
        .map(|n| n.via_aware_elmore_ps)
        .fold(f64::INFINITY, f64::min);
    let shortest_data_path_ps = (if min_comb_ps.is_finite() {
        min_comb_ps
    } else {
        8.0
    }) + (if min_wire_ps.is_finite() {
        min_wire_ps
    } else {
        1.0
    });

    let sta = evaluate_signoff_sta(
        netlist.target_freq_ghz,
        routing.post_route_total_delay_ps,
        shortest_data_path_ps,
        clock_skew_ps,
    );

    ClockTreeReport {
        sink_count: sinks.len(),
        buffer_count: buffers.len(),
        tree_depth,
        root_x_um: root_x,
        root_y_um: root_y,
        total_clock_wire_um,
        via56_count,
        via45_count,
        min_insertion_delay_ps: min_d,
        max_insertion_delay_ps: max_d,
        clock_skew_ps,
        total_clock_cap_ff: total_cap_ff,
        clock_power_mw,
        sinks,
        buffers,
        segments,
        vias,
        sta,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manhattan_router::route_manhattan_m1_m4;
    use crate::physical_layout::{
        BuiltinLayoutDesign, build_builtin_layout_netlist, compare_hpwl_vs_thermal_aware,
    };

    #[test]
    fn test_dme_htree_cts_low_skew_and_sta_closure_all_builtin_designs() {
        for design in [
            BuiltinLayoutDesign::ThermoCorePipeline,
            BuiltinLayoutDesign::DualCoreMesiSoc,
            BuiltinLayoutDesign::WddlAesSboxShield,
        ] {
            let nl = build_builtin_layout_netlist(design, 300.15);
            let cmp = compare_hpwl_vs_thermal_aware(&nl, 0.65);
            let route = route_manhattan_m1_m4(&cmp.thermal_aware);
            let cts = synthesize_clock_tree(&nl, &cmp.thermal_aware, &route);
            assert!(
                cts.sink_count >= 1,
                "{} must have clock sinks",
                design.slug()
            );
            assert!(
                cts.buffer_count >= 1,
                "{} must insert CLKBUF/ICG",
                design.slug()
            );
            assert!(
                cts.clock_skew_ps < 30.0,
                "{} DME H-Tree skew too high: {:.2} ps",
                design.slug(),
                cts.clock_skew_ps
            );
            assert!(cts.sta.hold_pass, "{} hold STA must pass", design.slug());
            assert!(cts.clock_power_mw > 0.0);
        }
    }

    #[test]
    fn test_hold_buffer_auto_repair_fixes_high_skew_short_path() {
        // Shortest path: T_cq(18) + T_comb_min(4) = 22 ps; Hold req = 8 + 25 = 33 ps -> -11 ps violation
        let sta = evaluate_signoff_sta(2.0, 180.0, 4.0, 25.0);
        assert!(sta.pre_fix_hold_slack_ps < 0.0);
        assert_eq!(sta.hold_buffers_inserted, 1);
        assert!(sta.post_fix_hold_slack_ps >= 0.0);
        assert!(sta.hold_pass);
        assert!(sta.setup_pass);
    }
}
