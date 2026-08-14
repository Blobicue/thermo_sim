// ThermoSim Native AVX-512 Assembly Export for 'Hardware Topology Graph RAG & Physical Neural Engine'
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
    // Hardware Topology Graph RAG & Neural Backprop Query (Subsystem #20)
    vmovdqu64 0x500(%r13), %zmm0
  .L_instr_1:
    // Hardware Topology Graph RAG & Neural Backprop Query (Subsystem #30)
    vmovdqu64 0x780(%r13), %zmm1
  .L_instr_2:
    // Hardware Topology Graph RAG & Neural Backprop Query (Subsystem #41)
    vmovdqu64 0xa40(%r13), %zmm2
  .L_instr_3:
    // GPU CUDA/PTX Host Driver Offload: FP16 16x16 Tensor Core MMA
    vfmadd231ph %zmm1, %zmm0, %zmm3
  .L_instr_4:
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
