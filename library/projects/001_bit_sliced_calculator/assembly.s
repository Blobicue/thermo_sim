// ThermoSim Native AVX-512 Assembly Export for 'Bit-Sliced 512-Channel Primitive Gate Calculator'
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
    vmovdqu64 0(%rdi), %zmm0
  .L_instr_1:
    vmovdqu64 64(%rsi), %zmm1
  .L_instr_2:
    vpxord %zmm1, %zmm0, %zmm2
  .L_instr_3:
    vpandd %zmm1, %zmm0, %zmm3
  .L_instr_4:
    vpord %zmm3, %zmm2, %zmm4
  .L_instr_5:
    vmovdqu64 %zmm4, 128(%rdi)
  .L_instr_6:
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
