// ThermoSim Native AVX-512 Assembly Export for 'Live Hardware Telemetry Closed-Loop Autotuner'
// Target Architecture: x86_64-unknown-linux-gnu (AVX-512F / AVX-512BW)
.global thermo_program_entry
.type thermo_program_entry, @function
thermo_program_entry:
    push %rbp
    mov %rsp, %rbp
    // Read initial RDTSC hardware cycle counter with lfence serialization
    lfence
    rdtsc
    lfence
    shl $32, %rdx
    or %rax, %rdx
    push %rdx // push start_cycles

  .L_instr_0:
    // High-Level Semantic Optimization Intent Query (Intent #11)
    vmovdqu64 0x2c0(%r14), %zmm0
  .L_instr_1:
    vmovdqu64 0(%rdi), %zmm1
  .L_instr_2:
    vpord %zmm1, %zmm0, %zmm2
  .L_instr_3:
    jmp .L_program_end

.L_program_end:
    // Read final RDTSC hardware cycle counter with lfence serialization
    lfence
    rdtsc
    lfence
    shl $32, %rdx
    or %rax, %rdx
    pop %rcx // pop start_cycles
    sub %rcx, %rdx // rdx = elapsed_hardware_cycles
    mov %rdx, %rax
    pop %rbp
    ret
