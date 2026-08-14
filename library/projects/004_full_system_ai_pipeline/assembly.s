// ThermoSim Native AVX-512 Assembly Export for 'Full-System Heterogeneous AI Pipeline (CPU + GPU + DRAM + NVMe)'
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
    // NVMe PCIe 5.0 x4 DMA Ring Buffer Read LBA 100
    vmovdqu64 0x64000(%r9), %zmm0
  .L_instr_1:
    mov 0x1000(%r8), %zmm1
  .L_instr_2:
    // GPU CUDA/PTX Host Driver Offload: FP16 16x16 Tensor Core MMA
    vfmadd231ph %zmm1, %zmm0, %zmm2
  .L_instr_3:
    mov %zmm2, 0x2000(%r8)
  .L_instr_4:
    // NVMe PCIe 5.0 x4 DMA Ring Buffer Write LBA 200
    vmovdqu64 %zmm2, 0xc8000(%r9)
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
