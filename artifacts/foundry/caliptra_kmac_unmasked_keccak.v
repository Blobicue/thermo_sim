// ============================================================================
// Upstream OpenTitan KMAC / Caliptra Keccak-p Row Slice (`EnMasking = 0`)
// Provenance: lowRISC/opentitan @ a56bfa7287b75d217682f698cade1ee0003bff00 (Apache-2.0)
//             hw/ip/kmac/rtl/keccak_2share.sv (unmasked Theta + Chi + Iota baseline)
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module caliptra_kmac_unmasked_keccak (
    input  wire [7:0] s0,
    input  wire [7:0] s1,
    input  wire [7:0] s2,
    input  wire [7:0] s3,
    input  wire [7:0] s4,
    input  wire [7:0] rc,
    output wire [7:0] o0,
    output wire [7:0] o1,
    output wire [7:0] o2,
    output wire [7:0] o3,
    output wire [7:0] o4
);
    // Phase 1: Theta column-parity diffusion (1-bit left rotate of neighbor column parity)
    wire [7:0] d0 = s4 ^ {s1[6:0], s1[7]};
    wire [7:0] d1 = s0 ^ {s2[6:0], s2[7]};
    wire [7:0] d2 = s1 ^ {s3[6:0], s3[7]};
    wire [7:0] d3 = s2 ^ {s4[6:0], s4[7]};
    wire [7:0] d4 = s3 ^ {s0[6:0], s0[7]};

    wire [7:0] t0 = s0 ^ d0;
    wire [7:0] t1 = s1 ^ d1;
    wire [7:0] t2 = s2 ^ d2;
    wire [7:0] t3 = s3 ^ d3;
    wire [7:0] t4 = s4 ^ d4;

    // Phase 2: Nonlinear 5-lane Chi + Iota round constant on lane 0
    assign o0 = (t0 ^ ((~t1) & t2)) ^ rc;
    assign o1 =  t1 ^ ((~t2) & t3);
    assign o2 =  t2 ^ ((~t3) & t4);
    assign o3 =  t3 ^ ((~t4) & t0);
    assign o4 =  t4 ^ ((~t0) & t1);
endmodule
