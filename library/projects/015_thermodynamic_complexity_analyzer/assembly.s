// ThermoSim Native AVX-512 Assembly Export for 'Algorithmic Thermodynamic Complexity Engine (P_thermo vs NP_thermo)'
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
    // Algorithmic Thermodynamic Entropy Calculation (Class #1)
    vmovdqu64 0x40(%r9), %zmm0
  .L_instr_1:
    // Algorithmic Thermodynamic Entropy Calculation (Class #2)
    vmovdqu64 0x80(%r9), %zmm1
  .L_instr_2:
    vpxord %zmm1, %zmm0, %zmm2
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
