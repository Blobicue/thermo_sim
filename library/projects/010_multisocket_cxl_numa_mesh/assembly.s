// ThermoSim Native AVX-512 Assembly Export for 'Multi-Socket NUMA & CXL 3.0 Coherent Memory Mesh'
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
    // CXL 3.0 Type-3 Pooled Memory Device Transfer (Addr 0x90000000)
    vmovdqu64 0x90000000(%r15), %zmm0
  .L_instr_1:
    // Multi-Socket NUMA Remote Node Access across Infinity Fabric (Addr 0x50000000)
    vmovdqu64 0x50000000(%r11), %zmm1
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
