//! What Demand asks Compute Engine for when it creates a machine, and how it reads the machine's state.

use serde::Deserialize;
use serde_json::{Value, json};

use super::network::RULE;
use super::{MACHINE_LABEL, MANAGED};
use crate::{Arch, Market, VmSpec, VmState, VmStatus};

const IMAGES: &str = "projects/ubuntu-os-cloud/global/images/family";
/// The longest notice Google gives before it stops a spot machine.
const NOTICE_SECONDS: &str = "120";

pub fn name(machine_id: &str) -> String {
    format!("demand-{machine_id}")
}

pub fn request(spec: &VmSpec, arch: Arch, zone: &str) -> Value {
    let family = match arch {
        Arch::Amd64 => "ubuntu-2404-lts-amd64",
        Arch::Arm64 => "ubuntu-2404-lts-arm64",
    };
    let image = spec.image.clone().unwrap_or_else(|| format!("{IMAGES}/{family}"));
    let (label, value) = MANAGED;
    let labels = json!({ (label): value, (MACHINE_LABEL): spec.machine_id });
    let scheduling = match (spec.market, arch) {
        // Stopped, not deleted, so the machine keeps its disk and can be started again.
        (Market::Spot, _) => json!({
            "provisioningModel": "SPOT",
            "instanceTerminationAction": "STOP",
            "preemptionNoticeDuration": { "seconds": NOTICE_SECONDS },
            "automaticRestart": false,
            "onHostMaintenance": "TERMINATE",
        }),
        // Not every Arm type can move to another host while it runs; a restart works for all of them.
        (Market::OnDemand, Arch::Arm64) => json!({ "automaticRestart": true, "onHostMaintenance": "TERMINATE" }),
        (Market::OnDemand, Arch::Amd64) => json!({ "automaticRestart": true, "onHostMaintenance": "MIGRATE" }),
    };
    json!({
        "name": name(&spec.machine_id),
        "description": spec.name,
        "machineType": format!("zones/{zone}/machineTypes/{}", spec.machine_type),
        "labels": labels,
        "tags": { "items": [RULE] },
        "scheduling": scheduling,
        "disks": [{
            "boot": true,
            "autoDelete": true,
            "initializeParams": {
                "sourceImage": image,
                "diskSizeGb": spec.disk_gb.to_string(),
                "diskType": format!("zones/{zone}/diskTypes/pd-balanced"),
                "labels": labels,
            },
        }],
        "networkInterfaces": [{
            "network": "global/networks/default",
            "accessConfigs": [{ "type": "ONE_TO_ONE_NAT", "name": "External NAT" }],
        }],
        "metadata": { "items": [{ "key": "startup-script", "value": once(&spec.user_data) }] },
    })
}

/// Compute Engine runs a startup script at every boot, but the setup is for the first one: later it would
/// spend an enrolment token that is already spent. A setup that failed is tried again at the next boot.
fn once(script: &str) -> String {
    format!(
        "#!/bin/sh\ndone=/var/lib/demand-first-boot\n[ -e \"$done\" ] && exit 0\n\
         cat > /run/demand-first-boot.sh <<'DEMAND_FIRST_BOOT'\n{}\nDEMAND_FIRST_BOOT\n\
         sh /run/demand-first-boot.sh && touch \"$done\"\n",
        script.trim_end()
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    status: String,
    #[serde(default)]
    network_interfaces: Vec<Interface>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Interface {
    #[serde(default)]
    access_configs: Vec<AccessConfig>,
}

#[derive(Deserialize)]
struct AccessConfig {
    #[serde(rename = "natIP")]
    nat_ip: Option<String>,
}

impl Instance {
    pub fn into_status(self) -> VmStatus {
        let state = match self.status.as_str() {
            "RUNNING" => VmState::Running,
            "PENDING" | "PROVISIONING" | "STAGING" | "REPAIRING" => VmState::Pending,
            "TERMINATED" | "STOPPED" | "SUSPENDED" => VmState::Stopped,
            // STOPPING, PENDING_STOP, SUSPENDING and DEPROVISIONING.
            _ => VmState::Stopping,
        };
        let configs = self.network_interfaces.into_iter().flat_map(|interface| interface.access_configs);
        VmStatus { state, public_ip: configs.filter_map(|config| config.nat_ip).next() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_runs_until_it_succeeds_once() {
        let dir = std::env::temp_dir().join(format!("demand-once-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let count = dir.join("count");
        let setup = format!("#!/bin/sh\necho run >> {}\n[ -e {}/ok ]\n", count.display(), dir.display());
        let script = once(&setup).replace("/var/lib", dir.to_str().unwrap()).replace("/run", dir.to_str().unwrap());
        let boot = || std::process::Command::new("sh").arg("-c").arg(&script).status().unwrap();
        boot();
        std::fs::write(dir.join("ok"), "").unwrap();
        boot();
        boot();
        let runs = std::fs::read_to_string(&count).unwrap().lines().count();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(runs, 2);
    }
}
