// ============================================================================
// thermo_sim v4.0.0 — 2-Cycle Register-Transition Leak Benchmark (PASS Glitch / FAIL Transition)
// Bug       : Area-optimized time-multiplexed register `r_shared` latches Share-0 (`a0_q`) on
//             `phase = 0` and overwrites with Share-1 (`a1_q`) on `phase = 1`.
//             Single-cycle glitch probing passes (`TVD = 0.0000`), but across consecutive clock
//             cycles `t0 -> t1` the Hamming-distance transition `Q(t0) ^ Q(t1) = a0 ^ a1 = secret`
//             leaks 100% of the secret (`TVD = 1.0000`, Faust et al. TCHES 2018)!
// Pure IEEE 1364-2001 Verilog (Verilator -Wall, Icarus -g2001 -Wall, Yosys clean).
// ============================================================================
`timescale 1ns/1ps

module dom_transition_leak_reg (
    input  wire clk,
    input  wire rst_n,
    input  wire phase,
    input  wire a0,
    input  wire a1,
    input  wire b0,
    input  wire b1,
    input  wire z0,
    output reg  q0,
    output reg  q1,
    output wire shared_bus
);
    reg d00_q, d11_q, t01_q, t10_q;
    reg a0_q, a1_q;
    reg r_shared;

    wire d00 = a0 & b0;
    wire d11 = a1 & b1;
    wire t01 = (a0 & b1) ^ z0;
    wire t10 = (a1 & b0) ^ z0;
    // VULNERABLE: time-multiplexing Share-0 and Share-1 onto the same flip-flop `r_shared`
    // creates a consecutive-cycle register-overwrite transition leak (`a0_q -> a1_q`)!
    wire shared_next = phase ? a1_q : a0_q;

    always @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            d00_q    <= 1'b0;
            d11_q    <= 1'b0;
            t01_q    <= 1'b0;
            t10_q    <= 1'b0;
            a0_q     <= 1'b0;
            a1_q     <= 1'b0;
            r_shared <= 1'b0;
            q0       <= 1'b0;
            q1       <= 1'b0;
        end else begin
            d00_q    <= d00;
            d11_q    <= d11;
            t01_q    <= t01;
            t10_q    <= t10;
            a0_q     <= a0;
            a1_q     <= a1;
            r_shared <= shared_next;
            q0       <= d00_q ^ t01_q;
            q1       <= d11_q ^ t10_q;
        end
    end

    assign shared_bus = r_shared;
endmodule
