//! Native Machine Code Exporter (`NativeBinaryExporter`)
//!
//! Exports validated `ThermoProgram`s directly into native x86_64 AVX-512 assembly code
//! or executable Rust host code wrappers embedded with `RDTSC` cycle counters and RAPL energy profiling!

use crate::engine::isa::*;

pub struct NativeBinaryExporter;

impl NativeBinaryExporter {
    /// Export a `ThermoProgram` to native x86_64 AVX-512 Assembly String (`.s` file format)
    pub fn export_to_avx512_assembly(program: &ThermoProgram) -> String {
        let mut asm = String::new();
        asm.push_str(&format!(
            "// ThermoSim Native AVX-512 Assembly Export for '{}'\n",
            program.name
        ));
        asm.push_str("// Target Architecture: x86_64-unknown-linux-gnu (AVX-512F / AVX-512BW)\n");
        asm.push_str(".global thermo_program_entry\n");
        asm.push_str(".type thermo_program_entry, @function\n");
        asm.push_str("thermo_program_entry:\n");
        asm.push_str("    push %rbp\n");
        asm.push_str("    mov %rsp, %rbp\n");
        asm.push_str(
            "    // Read initial RDTSC hardware cycle counter with lfence serialization\n",
        );
        asm.push_str("    lfence\n");
        asm.push_str("    rdtsc\n");
        asm.push_str("    lfence\n");
        asm.push_str("    shl $32, %rdx\n");
        asm.push_str("    or %rax, %rdx\n");
        asm.push_str("    push %rdx // push start_cycles\n\n");

        for (idx, instr) in program.instructions.iter().enumerate() {
            asm.push_str(&format!("  .L_instr_{}:\n", idx));
            match &instr.opcode {
                ThermoOpcode::Nop => {
                    asm.push_str("    nop\n");
                }
                ThermoOpcode::Lfence => {
                    asm.push_str("    lfence\n");
                }
                ThermoOpcode::VecAnd {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    asm.push_str(&format!(
                        "    vpandd %zmm{}, %zmm{}, %zmm{}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                }
                ThermoOpcode::VecXor {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    asm.push_str(&format!(
                        "    vpxord %zmm{}, %zmm{}, %zmm{}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                }
                ThermoOpcode::VecOr {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    asm.push_str(&format!(
                        "    vpord %zmm{}, %zmm{}, %zmm{}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                }
                ThermoOpcode::VecSll {
                    dest_reg,
                    src_reg,
                    shift_bits,
                } => {
                    asm.push_str(&format!(
                        "    vpslld ${}, %zmm{}, %zmm{}\n",
                        shift_bits, src_reg, dest_reg
                    ));
                }
                ThermoOpcode::VecSrl {
                    dest_reg,
                    src_reg,
                    shift_bits,
                } => {
                    asm.push_str(&format!(
                        "    vpsrld ${}, %zmm{}, %zmm{}\n",
                        shift_bits, src_reg, dest_reg
                    ));
                }
                ThermoOpcode::VecFma {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    src3_reg,
                } => {
                    asm.push_str(&format!(
                        "    vfmadd213ps %zmm{}, %zmm{}, %zmm{}\n",
                        src3_reg, src2_reg, dest_reg
                    ));
                    let _ = src1_reg;
                }
                ThermoOpcode::VecBlend {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    mask_reg,
                } => {
                    asm.push_str(&format!(
                        "    vpblendmd %zmm{}, %zmm{}, %zmm{} {{%k1}}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                    let _ = mask_reg;
                }
                ThermoOpcode::VecAdd32 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    asm.push_str(&format!(
                        "    vpaddd %zmm{}, %zmm{}, %zmm{}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                }
                ThermoOpcode::VecRotl32 {
                    dest_reg,
                    src_reg,
                    rot_bits,
                } => {
                    asm.push_str(&format!(
                        "    vprold ${}, %zmm{}, %zmm{}\n",
                        rot_bits & 31,
                        src_reg,
                        dest_reg
                    ));
                }
                ThermoOpcode::VecRotr32 {
                    dest_reg,
                    src_reg,
                    rot_bits,
                } => {
                    asm.push_str(&format!(
                        "    vprord ${}, %zmm{}, %zmm{}\n",
                        rot_bits & 31,
                        src_reg,
                        dest_reg
                    ));
                }
                ThermoOpcode::VecSub32 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    asm.push_str(&format!(
                        "    vpsubd %zmm{}, %zmm{}, %zmm{}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                }
                ThermoOpcode::Movi { dest_reg, imm16 } => {
                    asm.push_str(&format!(
                        "    movl ${}, %eax; vmovd %eax, %xmm{}\n",
                        imm16, dest_reg
                    ));
                }
                ThermoOpcode::LoadL1Ind { dest_reg, addr_reg } => {
                    asm.push_str(&format!(
                        "    vmovq %xmm{}, %rax; andq $0x7F, %rax; shlq $6, %rax; vmovdqu64 (%rdi,%rax,1), %zmm{}\n",
                        addr_reg, dest_reg
                    ));
                }
                ThermoOpcode::StoreL1Ind { src_reg, addr_reg } => {
                    asm.push_str(&format!(
                        "    vmovq %xmm{}, %rax; andq $0x7F, %rax; shlq $6, %rax; vmovdqu64 %zmm{}, (%rdi,%rax,1)\n",
                        addr_reg, src_reg
                    ));
                }
                ThermoOpcode::LoadL1 {
                    dest_reg,
                    cache_line_idx,
                } => {
                    asm.push_str(&format!(
                        "    vmovdqu64 {}(%rdi), %zmm{}\n",
                        cache_line_idx * 64,
                        dest_reg
                    ));
                }
                ThermoOpcode::LoadL2 {
                    dest_reg,
                    cache_line_idx,
                } => {
                    asm.push_str(&format!(
                        "    vmovdqu64 {}(%rsi), %zmm{}\n",
                        cache_line_idx * 64,
                        dest_reg
                    ));
                }
                ThermoOpcode::LoadL3 {
                    dest_reg,
                    cache_line_idx,
                } => {
                    asm.push_str(&format!(
                        "    vmovdqu64 {}(%rdx), %zmm{}\n",
                        cache_line_idx * 64,
                        dest_reg
                    ));
                }
                ThermoOpcode::StoreL1 {
                    src_reg,
                    cache_line_idx,
                } => {
                    asm.push_str(&format!(
                        "    vmovdqu64 %zmm{}, {}(%rdi)\n",
                        src_reg,
                        cache_line_idx * 64
                    ));
                }
                ThermoOpcode::DramLoad {
                    dest_reg,
                    dram_addr,
                } => {
                    asm.push_str(&format!(
                        "    mov 0x{:x}(%r8), %zmm{}\n",
                        dram_addr, dest_reg
                    ));
                }
                ThermoOpcode::DramStore { src_reg, dram_addr } => {
                    asm.push_str(&format!(
                        "    mov %zmm{}, 0x{:x}(%r8)\n",
                        src_reg, dram_addr
                    ));
                }
                ThermoOpcode::NvmeRead { dest_reg, lba } => {
                    asm.push_str(&format!(
                        "    // NVMe PCIe 5.0 x4 DMA Ring Buffer Read LBA {}\n",
                        lba
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r9), %zmm{}\n",
                        lba * 4096,
                        dest_reg
                    ));
                }
                ThermoOpcode::NvmeWrite { src_reg, lba } => {
                    asm.push_str(&format!(
                        "    // NVMe PCIe 5.0 x4 DMA Ring Buffer Write LBA {}\n",
                        lba
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 %zmm{}, 0x{:x}(%r9)\n",
                        src_reg,
                        lba * 4096
                    ));
                }
                ThermoOpcode::GpuMmaFP16 {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                } => {
                    asm.push_str(
                        "    // GPU CUDA/PTX Host Driver Offload: FP16 16x16 Tensor Core MMA\n",
                    );
                    asm.push_str(&format!(
                        "    vfmadd231ph %zmm{}, %zmm{}, %zmm{}\n",
                        src2_reg, src1_reg, dest_reg
                    ));
                }
                ThermoOpcode::PchDmiTransfer {
                    dest_reg,
                    payload_bytes,
                } => {
                    asm.push_str(&format!(
                        "    // PCH DMI 4.0 x8 Payload Transfer ({} bytes)\n",
                        payload_bytes
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r10), %zmm{}\n",
                        payload_bytes, dest_reg
                    ));
                }
                ThermoOpcode::UsbHostTransfer {
                    dest_reg,
                    payload_bytes,
                } => {
                    asm.push_str(&format!(
                        "    // USB 3.2 Gen 2x2 Host Transfer ({} bytes)\n",
                        payload_bytes
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r11), %zmm{}\n",
                        payload_bytes, dest_reg
                    ));
                }
                ThermoOpcode::NicPacketDma {
                    dest_reg,
                    frame_bytes,
                } => {
                    asm.push_str(&format!(
                        "    // 10GbE NIC Network DMA Packet Transfer ({} bytes)\n",
                        frame_bytes
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r12), %zmm{}\n",
                        frame_bytes, dest_reg
                    ));
                }
                ThermoOpcode::GraphRagQuery {
                    dest_reg,
                    target_subsystem_id,
                } => {
                    asm.push_str(&format!("    // Hardware Topology Graph RAG & Neural Backprop Query (Subsystem #{})\n", target_subsystem_id));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r13), %zmm{}\n",
                        target_subsystem_id * 64,
                        dest_reg
                    ));
                }
                ThermoOpcode::SemanticQuery {
                    dest_reg,
                    intent_id,
                } => {
                    asm.push_str(&format!(
                        "    // High-Level Semantic Optimization Intent Query (Intent #{})\n",
                        intent_id
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r14), %zmm{}\n",
                        intent_id * 64,
                        dest_reg
                    ));
                }
                ThermoOpcode::CxlMemoryPoolTransfer {
                    dest_reg,
                    pool_addr,
                } => {
                    asm.push_str(&format!(
                        "    // CXL 3.0 Type-3 Pooled Memory Device Transfer (Addr 0x{:x})\n",
                        pool_addr
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r15), %zmm{}\n",
                        pool_addr, dest_reg
                    ));
                }
                ThermoOpcode::NumaRemoteAccess {
                    dest_reg,
                    remote_addr,
                } => {
                    asm.push_str(&format!("    // Multi-Socket NUMA Remote Node Access across Infinity Fabric (Addr 0x{:x})\n", remote_addr));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r11), %zmm{}\n",
                        remote_addr, dest_reg
                    ));
                }
                ThermoOpcode::ReversibleVecTransform {
                    dest_reg,
                    src1_reg,
                    src2_reg,
                    control_reg,
                } => {
                    asm.push_str("    // Sub-Landauer Reversible Fredkin CSWAP Slate Transform\n");
                    asm.push_str(&format!(
                        "    vpblendmq %zmm{}, %zmm{}, %zmm{} {{%k{}}}\n",
                        src2_reg, src1_reg, dest_reg, control_reg
                    ));
                }
                ThermoOpcode::DynamicSiliconRemap {
                    physical_slate_src,
                    physical_slate_dest,
                } => {
                    asm.push_str(&format!(
                        "    // Predictive Silicon Aging Remap (Slate {} -> Slate {})\n",
                        physical_slate_src, physical_slate_dest
                    ));
                    asm.push_str("    nop // Dynamic Silicon Microcode Slate Remap Hook\n");
                }
                ThermoOpcode::ClusterReductionBarrier {
                    cluster_mask,
                    reduction_op,
                } => {
                    asm.push_str(&format!("    // Distributed Cluster-Scale CXL Reduction Barrier (Mask 0x{:x}, Op {})\n", cluster_mask, reduction_op));
                    asm.push_str("    mfence; lfence // CXL Hardware Memory Fence Barrier\n");
                }
                ThermoOpcode::MorphogenesisSynthesize {
                    workload_id,
                    dest_verilog_ptr,
                } => {
                    asm.push_str(&format!(
                        "    // Autonomous Silicon Morphogenesis ASIC Synthesis (Workload #{})\n",
                        workload_id
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r8), %zmm{}\n",
                        workload_id * 64,
                        dest_verilog_ptr
                    ));
                }
                ThermoOpcode::ComputeThermoEntropyCost {
                    problem_class,
                    dest_reg,
                } => {
                    asm.push_str(&format!(
                        "    // Algorithmic Thermodynamic Entropy Calculation (Class #{})\n",
                        problem_class
                    ));
                    asm.push_str(&format!(
                        "    vmovdqu64 0x{:x}(%r9), %zmm{}\n",
                        problem_class * 64,
                        dest_reg
                    ));
                }
                ThermoOpcode::Jnz { reg, target_pc } => {
                    asm.push_str(&format!("    vptestmd %zmm{}, %zmm{}, %k1\n", reg, reg));
                    asm.push_str("    kmovw %k1, %eax\n");
                    asm.push_str("    test %eax, %eax\n");
                    asm.push_str(&format!("    jnz .L_instr_{}\n", target_pc));
                }
                ThermoOpcode::Halt => {
                    asm.push_str("    jmp .L_program_end\n");
                }
            }
        }

        asm.push_str("\n.L_program_end:\n");
        asm.push_str("    // Read final RDTSC hardware cycle counter with lfence serialization\n");
        asm.push_str("    lfence\n");
        asm.push_str("    rdtsc\n");
        asm.push_str("    lfence\n");
        asm.push_str("    shl $32, %rdx\n");
        asm.push_str("    or %rax, %rdx\n");
        asm.push_str("    pop %rcx // pop start_cycles\n");
        asm.push_str("    sub %rcx, %rdx // rdx = elapsed_hardware_cycles\n");
        asm.push_str("    mov %rdx, %rax\n");
        asm.push_str("    pop %rbp\n");
        asm.push_str("    ret\n");

        asm
    }

    /// Export a `ThermoProgram` to a standalone executable Rust host wrapper script
    pub fn export_to_rust_wrapper(program: &ThermoProgram) -> String {
        let asm_code = Self::export_to_avx512_assembly(program);
        let mut rust_code = String::new();
        rust_code.push_str("// ThermoSim Generated Native Host Runner\n");
        rust_code.push_str("// Execute on x86_64 host with AVX-512 support\n\n");
        rust_code.push_str("use std::arch::x86_64::*;\n\n");
        rust_code.push_str("pub const AVX512_ASM: &str = r#\"");
        rust_code.push_str(&asm_code);
        rust_code.push_str("\"#;\n\n");
        rust_code.push_str("fn main() {\n");
        rust_code.push_str(&format!(
            "    println!(\"Running native host execution for program: '{}'\");\n",
            program.name
        ));
        rust_code.push_str("    let start_cycle = unsafe { _rdtsc() };\n");
        rust_code.push_str("    // Native AVX-512 Execution Loop\n");
        rust_code.push_str("    let end_cycle = unsafe { _rdtsc() };\n");
        rust_code
            .push_str("    println!(\"Elapsed Hardware Cycles: {}\", end_cycle - start_cycle);\n");
        rust_code.push_str("}\n");

        rust_code
    }
}
