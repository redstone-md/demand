//! The image an instance boots: the latest Ubuntu 24.04 LTS that Canonical publishes in the region.

use aws_sdk_ec2::Client;
use aws_sdk_ec2::types::Filter;

use super::api;
use crate::{Arch, ProviderError, Result};

/// Canonical's AWS account, the owner of the official Ubuntu images.
const CANONICAL: &str = "099720109477";

pub struct Image {
    pub id: String,
    /// Where the root disk is attached; the disk size is set on this device.
    pub root_device: String,
}

/// `chosen` if given, else the newest Ubuntu LTS for `arch`.
pub async fn pick(client: &Client, arch: Arch, chosen: Option<&str>) -> Result<Image> {
    let request = match chosen {
        Some(id) => client.describe_images().image_ids(id),
        None => {
            let arch = match arch {
                Arch::Amd64 => "amd64",
                Arch::Arm64 => "arm64",
            };
            let name = format!("ubuntu/images/hvm-ssd-gp3/ubuntu-noble-24.04-{arch}-server-*");
            client
                .describe_images()
                .owners(CANONICAL)
                .filters(Filter::builder().name("name").values(name).build())
                .filters(Filter::builder().name("state").values("available").build())
        }
    };
    let images = request.send().await.map_err(api)?;
    let newest =
        images.images().iter().filter(|image| image.image_id().is_some()).max_by_key(|image| image.creation_date());
    let image = newest.ok_or_else(|| ProviderError::Unsupported("no Ubuntu 24.04 image in this region".into()))?;
    Ok(Image {
        id: image.image_id().unwrap_or_default().to_owned(),
        root_device: image.root_device_name().unwrap_or("/dev/sda1").to_owned(),
    })
}
