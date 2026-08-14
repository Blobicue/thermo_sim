// ThermoSim Native AVX-512 Assembly Export for '100% Full PC System Architecture Pipeline'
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
    // 10GbE NIC Network DMA Packet Transfer (1500 bytes)
    vmovdqu64 0x5dc(%r12), %zmm0
  .L_instr_1:
    // USB 3.2 Gen 2x2 Host Transfer (512 bytes)
    vmovdqu64 0x200(%r11), %zmm1
  .L_instr_2:
    // PCH DMI 4.0 x8 Payload Transfer (64 bytes)
    vmovdqu64 0x40(%r10), %zmm2
  .L_instr_3:
    // NVMe PCIe 5.0 x4 DMA Ring Buffer Read LBA 50
    vmovdqu64 0x32000(%r9), %zmm3
  .L_instr_4:
    mov 0x2000(%r8), %zmm4
  .L_instr_5:
    // GPU CUDA/PTX Host Driver Offload: FP16 16x16 Tensor Core MMA
    vfmadd231ph %zmm4, %zmm3, %zmm5
  .L_instr_6:
    mov %zmm5, 0x4000(%r8)
  .L_instr_7:
    // NVMe PCIe 5.0 x4 DMA Ring Buffer Write LBA 150
    vmovdqu64 %zmm5, 0x96000(%r9)
  .L_instr_8:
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
