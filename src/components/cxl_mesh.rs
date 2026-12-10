//! Multi-Socket NUMA & CXL 3.0 Coherent Memory Mesh (`cxl_mesh`)
//!
//! Models multi-CPU socket interconnect topologies, CXL 3.0 Type-3 memory device pooling,
//! remote NUMA node access latency penalties (+75 ns), and cross-socket MESI invalidation broadcast snooping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CxlNodeType {
    LocalSocket0,
    RemoteSocket1,
    CxlType3MemoryPool,
}

#[derive(Debug, Clone)]
pub struct CxlMeshTopology {
    pub sockets_count: usize,
    pub inter_socket_bandwidth_bytes_per_sec: f64, // 64.0 GB/s Infinity Fabric / UPI
    pub cxl_pool_bandwidth_bytes_per_sec: f64,     // 128.0 GB/s PCIe 6.0 x16 CXL 3.0
    pub local_numa_latency_cycles: u64,            // 106 cycles (~25 ns)
    pub remote_numa_latency_cycles: u64,           // 421 cycles (~100 ns, +75 ns penalty)
    pub cxl_memory_pool_latency_cycles: u64,       // 273 cycles (~65 ns)
    pub cross_socket_invalidation_traffic_bytes: u64,
}

impl Default for CxlMeshTopology {
    fn default() -> Self {
        Self {
            sockets_count: 2,
            inter_socket_bandwidth_bytes_per_sec: 64.0e9,
            cxl_pool_bandwidth_bytes_per_sec: 128.0e9,
            local_numa_latency_cycles: 106,
            remote_numa_latency_cycles: 421,
            cxl_memory_pool_latency_cycles: 273,
            cross_socket_invalidation_traffic_bytes: 0,
        }
    }
}

impl CxlMeshTopology {
    pub fn new() -> Self {
        Self::default()
    }

    /// Perform a multi-socket / CXL memory access returning (latency_cycles, energy_joules, is_remote)
    pub fn perform_memory_access(
        &mut self,
        source_socket: usize,
        address: u64,
        is_write: bool,
    ) -> (u64, f64, bool) {
        // Address partition:
        // 0x0000_0000 - 0x3FFF_FFFF : Local Socket 0 NUMA Node
        // 0x4000_0000 - 0x7FFF_FFFF : Remote Socket 1 NUMA Node
        // >= 0x8000_0000            : CXL 3.0 Type-3 Memory Pool

        if address < 0x4000_0000 {
            if source_socket == 0 {
                // Local NUMA Hit
                (self.local_numa_latency_cycles, 1.2e-8, false)
            } else {
                // Remote NUMA Access across Infinity Fabric
                if is_write {
                    self.cross_socket_invalidation_traffic_bytes += 64;
                }
                (self.remote_numa_latency_cycles, 3.8e-8, true)
            }
        } else if address < 0x8000_0000 {
            if source_socket == 1 {
                // Local NUMA Hit on Socket 1
                (self.local_numa_latency_cycles, 1.2e-8, false)
            } else {
                // Remote NUMA Access across Infinity Fabric
                if is_write {
                    self.cross_socket_invalidation_traffic_bytes += 64;
                }
                (self.remote_numa_latency_cycles, 3.8e-8, true)
            }
        } else {
            // CXL 3.0 Type-3 Memory Pool Access
            let energy = 2.4e-8;
            (self.cxl_memory_pool_latency_cycles, energy, true)
        }
    }
}
