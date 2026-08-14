// ThermoSim Native AVX-512 Assembly Export for 'Thermodynamic JIT Compiler (Loss-Gradient Optimal Synthesis)'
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
    vmovdqu64 0(%rdi), %zmm1
  .L_instr_2:
    vmovdqu64 64(%rsi), %zmm2
  .L_instr_3:
    vfmadd213ps %zmm0, %zmm2, %zmm3
  .L_instr_4:
    vmovdqu64 %zmm3, 128(%rdi)
  .L_instr_5:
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
