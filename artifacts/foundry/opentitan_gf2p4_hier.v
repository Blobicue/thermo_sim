// ============================================================================
// thermo_sim v4.0.0 — Multi-Module Hierarchical OpenTitan Canright GF(2^4) DOM Multiplier
// Demonstrates 2-level hierarchical submodule flattening (`opentitan_gf2p4_hier` ->
// 4x `canright_gf2p4_mul` -> 12x `canright_gf2p2_mul`) directly inside `thermo probe-verify`
// without requiring Yosys pre-flattening!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module canright_gf2p2_mul (
    input  wire [1:0] g,
    input  wire [1:0] d,
    output wire [1:0] q
);
    wire a = g[1] & d[1];
    wire b = (g[1] ^ g[0]) & (d[1] ^ d[0]);
    wire c = g[0] & d[0];
    assign q[1] = a ^ b;
    assign q[0] = c ^ b;
endmodule

module canright_gf2p4_mul (
    input  wire [3:0] gamma,
    input  wire [3:0] delta,
    output wire [3:0] prod
);
    wire [1:0] a, b, c;
    wire [1:0] g_xor = gamma[3:2] ^ gamma[1:0];
    wire [1:0] d_xor = delta[3:2] ^ delta[1:0];

    canright_gf2p2_mul u_mul_hi (.g(gamma[3:2]), .d(delta[3:2]), .q(a));
    canright_gf2p2_mul u_mul_md (.g(g_xor),      .d(d_xor),      .q(b));
    canright_gf2p2_mul u_mul_lo (.g(gamma[1:0]), .d(delta[1:0]), .q(c));

    wire [1:0] sb = {b[0], b[1] ^ b[0]};
    assign prod[3:2] = a ^ sb;
    assign prod[1:0] = c ^ sb;
endmodule

module opentitan_gf2p4_hier (
    input  wire       clk,
    input  wire       rst_n,
    input  wire [3:0] a_x,
    input  wire [3:0] b_x,
    input  wire [3:0] a_y,
    input  wire [3:0] b_y,
    input  wire [3:0] z_0,
    output wire [3:0] a_q,
    output wire [3:0] b_q
);
    wire [3:0] m_aa, m_ab, m_ba, m_bb;
    canright_gf2p4_mul u_aa (.gamma(a_x), .delta(a_y), .prod(m_aa));
    canright_gf2p4_mul u_ab (.gamma(a_x), .delta(b_y), .prod(m_ab));
    canright_gf2p4_mul u_ba (.gamma(b_x), .delta(a_y), .prod(m_ba));
    canright_gf2p4_mul u_bb (.gamma(b_x), .delta(b_y), .prod(m_bb));

    wire [3:0] aq_z0 = m_ab ^ z_0;
    wire [3:0] bq_z0 = m_ba ^ z_0;

    reg [3:0] m_aa_q, m_bb_q, aq_z0_q, bq_z0_q;
    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            m_aa_q  <= 4'd0;
            m_bb_q  <= 4'd0;
            aq_z0_q <= 4'd0;
            bq_z0_q <= 4'd0;
        end else begin
            m_aa_q  <= m_aa;
            m_bb_q  <= m_bb;
            aq_z0_q <= aq_z0;
            bq_z0_q <= bq_z0;
        end
    end

    assign a_q = m_aa_q ^ aq_z0_q;
    assign b_q = m_bb_q ^ bq_z0_q;
endmodule
