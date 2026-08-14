// ThermoSim Native AVX-512 Assembly Export for 'Autonomous Silicon Morphogenesis (Auto-ASIC) Synthesizer'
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
    // High-Level Semantic Optimization Intent Query (Intent #8)
    vmovdqu64 0x200(%r14), %zmm0
  .L_instr_1:
    // Autonomous Silicon Morphogenesis ASIC Synthesis (Workload #42)
    vmovdqu64 0xa80(%r8), %zmm1
  .L_instr_2:
    vpandd %zmm1, %zmm0, %zmm2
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
