//! Space of each target for the Storage page, usage of Demand's repositories, and the room check before a
//! backup. Drives are asked through their API, local folders report their disk per machine after each job,
//! S3 has no quota, and Demand storage counts against the account's quota.

use std::time::{Duration, Instant};

use demand_protocol::v1::{Feature, SnapshotList};
use moka::sync::Cache;
use voltrs::log;
use voltrs::prelude::*;

use super::reserve::Reservation;
use super::{BackupServer, StorageService};
use crate::storage::domain::{Space, StorageKind, StorageTarget};
use crate::storage::oauth::quota;

/// How long a drive's answer is reused; jobs clear it.
const DRIVE_TTL: Duration = Duration::from_secs(5 * 60);
/// How long a disk reading may refuse a backup. Space freed since then is only seen at the next list, which
/// a refused backup never reaches, so an older reading only informs the page.
const DISK_TRUST: Duration = Duration::from_secs(10 * 60);

/// A target's space as the Storage page shows it; every part is optional.
#[model]
#[derive(Clone, Debug, Default)]
pub struct TargetSpace {
    pub total_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub free_bytes: Option<u64>,
    /// What Demand's repositories take in the target.
    pub repository_bytes: u64,
    /// Over nine tenths are in use, so the next backups may not fit.
    pub nearly_full: bool,
    /// Demand storage: the account's quota, which `total_bytes` then equals.
    pub quota_bytes: Option<u64>,
}

/// What a snapshot may take of its storage.
#[derive(Debug, Default)]
pub struct Room {
    /// Kept until the job ends, so concurrent backups to one Demand storage count each other.
    _reservation: Option<Reservation>,
    /// Free space the agent checks the snapshot against; `None` when unknown, or a disk it reads itself.
    pub free_bytes: Option<u64>,
}

/// A local folder's disk as one machine reported it, and when.
#[derive(Clone, Copy)]
struct DiskReading {
    space: Space,
    at: Instant,
}

pub struct Known {
    /// Drives, read from their API.
    drives: Cache<String, Space>,
    /// Local folders by target and machine: one path can be a different disk on each machine.
    disks: Cache<(String, String), DiskReading>,
}

impl Default for Known {
    fn default() -> Self {
        Self {
            drives: Cache::builder().max_capacity(10_000).time_to_live(DRIVE_TTL).build(),
            disks: Cache::builder().max_capacity(10_000).build(),
        }
    }
}

impl Known {
    /// Asks the drive again at the next look.
    pub fn forget_drive(&self, target_id: &str) {
        self.drives.invalidate(target_id);
    }

    /// The tightest disk among the machines that reported the target, for the page.
    fn tightest_disk(&self, target_id: &str) -> Space {
        let readings = self.disks.iter().filter(|(key, _)| key.0 == target_id).map(|(_, reading)| reading.space);
        readings.min_by_key(|space| space.free.unwrap_or(u64::MAX)).unwrap_or_default()
    }

    /// The machine's latest reading of the target's disk, however old, for the page.
    fn disk(&self, target_id: &str, machine_id: &str) -> Space {
        let reading = self.disks.get(&(target_id.to_owned(), machine_id.to_owned()));
        reading.map(|reading| reading.space).unwrap_or_default()
    }

    /// The machine's reading of the target's disk if it is recent enough to refuse a backup on.
    fn recent_disk(&self, target_id: &str, machine_id: &str) -> Space {
        let reading = self.disks.get(&(target_id.to_owned(), machine_id.to_owned()));
        reading.filter(|reading| reading.at.elapsed() < DISK_TRUST).map(|reading| reading.space).unwrap_or_default()
    }
}

impl StorageService {
    /// The target's space; a local folder is read on `machine_id`, or on the machine with the least room.
    pub async fn space(&self, target: &StorageTarget, machine_id: Option<&str>) -> Result<TargetSpace> {
        let repository_bytes = self.usage.total(&target.id).await?;
        let space = match target.kind {
            StorageKind::S3 => Space::default(),
            StorageKind::Local => match machine_id {
                Some(machine_id) => self.spaces.disk(&target.id, machine_id),
                None => self.spaces.tightest_disk(&target.id),
            },
            StorageKind::Managed => Space::of(self.managed_quota(), Some(repository_bytes)),
            _ => self.drive_space(target).await,
        };
        Ok(TargetSpace {
            total_bytes: space.total,
            used_bytes: space.used,
            free_bytes: space.free,
            repository_bytes,
            nearly_full: space.nearly_full(),
            quota_bytes: (target.kind == StorageKind::Managed).then(|| self.managed_quota()).flatten(),
        })
    }

    /// A drive that cannot be asked now shows no numbers rather than failing the page.
    async fn drive_space(&self, target: &StorageTarget) -> Space {
        if let Some(known) = self.spaces.drives.get(&target.id) {
            return known;
        }
        let answer = match self.access_token(target).await {
            Ok(token) => quota::space(&self.drives.http, target.kind, &token).await,
            Err(error) => Err(error),
        };
        match answer {
            Ok(space) => {
                self.spaces.drives.insert(target.id.clone(), space);
                space
            }
            Err(error) => {
                log::info(&format!("storage {}: no space reading: {}", target.id, error.message()));
                Space::default()
            }
        }
    }

    /// Keeps what a snapshot list from `machine_id` says about the repository and its disk. An agent too old
    /// to report the repository's size leaves the last recorded size in place.
    pub(super) async fn record(
        &self,
        target: &StorageTarget,
        server_id: &str,
        machine_id: &str,
        list: &SnapshotList,
    ) -> Result<()> {
        if let Some(bytes) = list.repository_bytes {
            self.usage.record(&target.id, server_id, bytes).await?;
        }
        if let Some(disk) = &list.space {
            let space = Space::of(Some(disk.total_bytes), Some(disk.total_bytes.saturating_sub(disk.free_bytes)));
            let key = (target.id.clone(), machine_id.to_owned());
            self.spaces.disks.insert(key, DiskReading { space, at: Instant::now() });
        }
        self.spaces.forget_drive(&target.id);
        Ok(())
    }

    /// Refuses a backup to a Demand storage whose quota is used up, and says how much room a snapshot has: the
    /// agent sees the files, so it checks the rest before it writes. For an agent too old to do so, a backup is
    /// refused here when less is free than the most any known snapshot of the server added. In Demand storage
    /// that estimate stays reserved until the returned room, kept for the job, is dropped.
    pub(super) async fn ensure_room(&self, target: &StorageTarget, server: &BackupServer) -> Result<Room> {
        let estimate = self.snapshots.largest_addition(&server.id);
        let refusing = if self.agent_checks_room(server) { None } else { estimate };
        if target.kind == StorageKind::Managed {
            let _turn = self.reservations.admit().await;
            let quota = self.managed_quota();
            let used = self.usage.total(&target.id).await?.saturating_add(self.reservations.held(&target.id));
            let space = Space::of(quota, Some(used));
            if space.free == Some(0) || space.lacks(refusing) {
                let quota = quota.unwrap_or_default() / (1024 * 1024 * 1024);
                return Err(Error::bad_request(format!(
                    "Demand storage is full ({quota} GB per account). Keep fewer snapshots, or connect your own cloud on the Storage page."
                )));
            }
            let reservation = self.reservations.reserve(&target.id, estimate.unwrap_or_default());
            return Ok(Room { _reservation: Some(reservation), free_bytes: space.free });
        }
        let space = match (target.kind, server.machine_id.as_deref()) {
            (StorageKind::Local, Some(machine_id)) => self.spaces.recent_disk(&target.id, machine_id),
            (StorageKind::Local, None) => Space::default(),
            _ => {
                // Asked again, so room made since the last look counts.
                self.spaces.forget_drive(&target.id);
                let space = self.space(target, None).await?;
                Space { total: space.total_bytes, used: space.used_bytes, free: space.free_bytes }
            }
        };
        if space.lacks(refusing) {
            return Err(Error::bad_request(format!(
                "{} has too little free space for this backup. Free some space or choose another storage.",
                target.name
            )));
        }
        // The agent reads a local disk itself, at the moment it backs up.
        let free_bytes = if target.kind == StorageKind::Local { None } else { space.free };
        Ok(Room { _reservation: None, free_bytes })
    }

    fn agent_checks_room(&self, server: &BackupServer) -> bool {
        let features = |id: &str| self.fleet().ok()?.live().features(id);
        let features = server.machine_id.as_deref().and_then(features);
        features.is_some_and(|features| features.contains(&Feature::RoomCheck.into()))
    }
}
