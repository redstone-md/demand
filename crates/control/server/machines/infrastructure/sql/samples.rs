//! Usage history on SQL. Byte counts are stored as signed 64-bit integers, which every backend has.

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use super::entity::sample;
use crate::app::ResultExt;
use crate::machines::domain::{HistoryPoint, SampleRepository, Tier};

pub struct SqlSamples {
    db: DatabaseConnection,
}

impl SqlSamples {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn stored(bytes: u64) -> i64 {
    i64::try_from(bytes).unwrap_or(i64::MAX)
}

fn loaded(bytes: i64) -> u64 {
    u64::try_from(bytes).unwrap_or_default()
}

#[async_trait]
impl SampleRepository for SqlSamples {
    async fn save(&self, machine_id: &str, tier: Tier, point: &HistoryPoint) -> Result<()> {
        let row = sample::ActiveModel {
            machine_id: Set(machine_id.to_owned()),
            tier: Set(tier.code()),
            at: Set(point.at),
            cpu: Set(point.cpu),
            cpu_peak: Set(point.cpu_peak),
            memory_used: Set(stored(point.memory_used)),
            memory_peak: Set(stored(point.memory_peak)),
            disk_used: Set(stored(point.disk_used)),
        };
        let mut upsert = OnConflict::columns([sample::Column::MachineId, sample::Column::Tier, sample::Column::At]);
        upsert.update_columns([
            sample::Column::Cpu,
            sample::Column::CpuPeak,
            sample::Column::MemoryUsed,
            sample::Column::MemoryPeak,
            sample::Column::DiskUsed,
        ]);
        sample::Entity::insert(row)
            .on_conflict(upsert)
            .exec(&self.db)
            .await
            .or_internal("cannot save usage history")?;
        Ok(())
    }

    async fn range(&self, machine_id: &str, tier: Tier, since: i64) -> Result<Vec<HistoryPoint>> {
        let rows = sample::Entity::find()
            .filter(sample::Column::MachineId.eq(machine_id))
            .filter(sample::Column::Tier.eq(tier.code()))
            .filter(sample::Column::At.gte(since))
            .order_by_asc(sample::Column::At)
            .all(&self.db)
            .await
            .or_internal("cannot load usage history")?;
        Ok(rows
            .into_iter()
            .map(|row| HistoryPoint {
                at: row.at,
                cpu: row.cpu,
                cpu_peak: row.cpu_peak,
                memory_used: loaded(row.memory_used),
                memory_peak: loaded(row.memory_peak),
                disk_used: loaded(row.disk_used),
            })
            .collect())
    }

    async fn prune(&self, tier: Tier, before: i64) -> Result<()> {
        sample::Entity::delete_many()
            .filter(sample::Column::Tier.eq(tier.code()))
            .filter(sample::Column::At.lt(before))
            .exec(&self.db)
            .await
            .or_internal("cannot prune usage history")?;
        Ok(())
    }

    async fn delete_machine(&self, machine_id: &str) -> Result<()> {
        sample::Entity::delete_many()
            .filter(sample::Column::MachineId.eq(machine_id))
            .exec(&self.db)
            .await
            .or_internal("cannot delete usage history")?;
        Ok(())
    }
}
