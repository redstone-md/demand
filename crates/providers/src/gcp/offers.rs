//! Machine types for game servers. E2 is the cheapest family and exists in every region here; T2A is Arm and
//! exists in three.

use crate::{Arch, Offer};

const fn amd64(name: &'static str, cpus: u32, memory_gb: u32) -> Offer {
    Offer { name, cpus, memory_mb: memory_gb * 1024, arch: Arch::Amd64 }
}

const fn arm64(name: &'static str, cpus: u32, memory_gb: u32) -> Offer {
    Offer { name, cpus, memory_mb: memory_gb * 1024, arch: Arch::Arm64 }
}

/// The small E2 types share their two vCPUs with other machines and get a part of them for long loads.
pub const OFFERS: &[Offer] = &[
    amd64("e2-micro", 2, 1),
    amd64("e2-small", 2, 2),
    amd64("e2-medium", 2, 4),
    amd64("e2-standard-2", 2, 8),
    amd64("e2-standard-4", 4, 16),
    arm64("t2a-standard-1", 1, 4),
    arm64("t2a-standard-2", 2, 8),
];
