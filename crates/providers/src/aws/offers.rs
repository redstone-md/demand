//! Machine types Demand offers on EC2: burstable and flex types that suit game servers and are cheap
//! when stopped between sessions. Accounts on the AWS free plan may launch only some of them.

use crate::{Arch, Offer};

pub const OFFERS: &[Offer] = &[
    Offer { name: "t3.micro", cpus: 2, memory_mb: 1024, arch: Arch::Amd64 },
    Offer { name: "t3.small", cpus: 2, memory_mb: 2048, arch: Arch::Amd64 },
    Offer { name: "t3.medium", cpus: 2, memory_mb: 4096, arch: Arch::Amd64 },
    Offer { name: "t3.large", cpus: 2, memory_mb: 8192, arch: Arch::Amd64 },
    Offer { name: "c7i-flex.large", cpus: 2, memory_mb: 4096, arch: Arch::Amd64 },
    Offer { name: "m7i-flex.large", cpus: 2, memory_mb: 8192, arch: Arch::Amd64 },
    Offer { name: "r7i.large", cpus: 2, memory_mb: 16_384, arch: Arch::Amd64 },
    Offer { name: "m7i-flex.xlarge", cpus: 4, memory_mb: 16_384, arch: Arch::Amd64 },
    Offer { name: "r7i.xlarge", cpus: 4, memory_mb: 32_768, arch: Arch::Amd64 },
    Offer { name: "t4g.small", cpus: 2, memory_mb: 2048, arch: Arch::Arm64 },
    Offer { name: "t4g.medium", cpus: 2, memory_mb: 4096, arch: Arch::Arm64 },
    Offer { name: "t4g.large", cpus: 2, memory_mb: 8192, arch: Arch::Arm64 },
];

/// Regions offered when an account is connected; an organisation's policy may allow only some of them.
pub const REGIONS: &[&str] = &[
    "eu-central-1",
    "eu-north-1",
    "eu-west-1",
    "eu-west-2",
    "eu-west-3",
    "eu-south-1",
    "us-east-1",
    "us-east-2",
    "us-west-2",
    "ca-central-1",
    "sa-east-1",
    "ap-south-1",
    "ap-northeast-1",
    "ap-southeast-1",
];
