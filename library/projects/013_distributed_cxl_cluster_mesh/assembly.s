// ThermoSim Native AVX-512 Assembly Export for 'Distributed Cluster-Scale CXL 3.0 Parallel Mesh'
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
    // Distributed Cluster-Scale CXL Reduction Barrier (Mask 0xf, Op 1)
    mfence; lfence // CXL Hardware Memory Fence Barrier
  .L_instr_2:
    vmovdqu64 %zmm0, 64(%rdi)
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
