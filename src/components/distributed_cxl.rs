//! Distributed Cluster-Scale CXL 3.0 Coherence Fabric (`distributed_cxl`)
//!
//! Models 4-socket to 16-socket high-performance compute clusters, hierarchical directory-based
//! snoop filters, and deadlock-free zero-copy parallel vector reduction barriers over CXL 3.0 Type-3 memory.

#[derive(Debug, Clone)]
pub struct ClusterNodeState {
    pub socket_id: usize,
    pub active_threads_count: usize,
    pub local_l3_occupancy_bytes: u64,
    pub snoop_filter_hits: u64,
    pub snoop_filter_suppressed_broadcasts: u64, // Suppressed snoops to non-participating nodes
}

#[derive(Debug, Clone)]
pub struct DistributedCxlFabric {
    pub total_sockets_count: usize, // e.g. 4 sockets
    pub cxl_pool_total_bandwidth_bytes_per_sec: f64, // 256.0 GB/s PCIe 6.0 x32 CXL Fabric
    pub cluster_nodes: Vec<ClusterNodeState>,
    pub total_cluster_reduction_barriers_count: usize,
}

impl Default for DistributedCxlFabric {
    fn default() -> Self {
        let mut nodes = Vec::new();
        for i in 0..4 {
            nodes.push(ClusterNodeState {
                socket_id: i,
                active_threads_count: 16,
                local_l3_occupancy_bytes: 96 * 1024 * 1024,
                snoop_filter_hits: 0,
                snoop_filter_suppressed_broadcasts: 0,
            });
        }

        Self {
            total_sockets_count: 4,
            cxl_pool_total_bandwidth_bytes_per_sec: 256.0e9,
            cluster_nodes: nodes,
            total_cluster_reduction_barriers_count: 0,
        }
    }
}

impl DistributedCxlFabric {
    pub fn new() -> Self {
        Self::default()
    }

    /// Execute a zero-copy cluster-wide parallel vector reduction barrier
    /// Returns (total_latency_cycles, total_energy_joules)
    pub fn execute_cluster_vector_reduction(
        &mut self,
        cluster_mask: u64,
    ) -> (u64, f64) {
        let active_sockets = cluster_mask.count_ones() as usize;
        let active_count = active_sockets.max(1);

        // Hierarchical snoop filter eliminates all-to-all broadcast:
        // Latency = CXL Pool Base (273 cyc) + log2(active_sockets) * 35 cyc
        // For 4 sockets: 273 + (2 * 35) = 343 cycles
        let log_sockets = (active_count as f64).log2().ceil() as u64;
        let latency_cycles = 273 + (log_sockets * 35);
        let energy_joules = 3.2e-8 * (active_count as f64);

        for node in &mut self.cluster_nodes {
            if (cluster_mask & (1 << node.socket_id)) != 0 {
                node.snoop_filter_hits += 1;
            } else {
                node.snoop_filter_suppressed_broadcasts += 1;
            }
        }

        self.total_cluster_reduction_barriers_count += 1;
        (latency_cycles, energy_joules)
    }
}
