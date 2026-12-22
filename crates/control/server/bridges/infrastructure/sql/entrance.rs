//! The `entrances` table: machines whose public address servers keep.

use async_trait::async_trait;
use sea_orm::entity::prelude::*;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, TransactionTrait};
use voltrs::Result;

use super::SqlBridges;
use crate::app::ResultExt;
use crate::bridges::domain::{Entrance, EntranceRepository};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "entrances")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub machine_id: String,
    #[sea_orm(indexed)]
    pub owner_id: String,
    pub open: bool,
    pub public_host: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

impl From<Model> for Entrance {
    fn from(row: Model) -> Self {
        Self { machine_id: row.machine_id, owner_id: row.owner_id, open: row.open, public_host: row.public_host }
    }
}

#[async_trait]
impl EntranceRepository for SqlBridges {
    async fn entrance(&self, machine_id: &str) -> Result<Option<Entrance>> {
        let row = Entity::find_by_id(machine_id).one(&self.db).await.or_internal("cannot load the entrance")?;
        Ok(row.map(Entrance::from))
    }

    async fn entrances_of(&self, owner_id: &str) -> Result<Vec<Entrance>> {
        let found = Entity::find().filter(Column::OwnerId.eq(owner_id)).all(&self.db).await;
        Ok(found.or_internal("cannot list entrances")?.into_iter().map(Entrance::from).collect())
    }

    async fn save_entrance(&self, entrance: &Entrance) -> Result<()> {
        let row = ActiveModel {
            machine_id: Set(entrance.machine_id.clone()),
            owner_id: Set(entrance.owner_id.clone()),
            open: Set(entrance.open),
            public_host: Set(entrance.public_host.clone()),
        };
        let saved = async {
            let change = self.db.begin().await?;
            if entrance.open {
                Entity::update_many()
                    .col_expr(Column::Open, Expr::value(false))
                    .filter(Column::OwnerId.eq(&entrance.owner_id))
                    .exec(&change)
                    .await?;
            }
            let columns = [Column::OwnerId, Column::Open, Column::PublicHost];
            let upsert = OnConflict::column(Column::MachineId).update_columns(columns).to_owned();
            Entity::insert(row).on_conflict(upsert).exec(&change).await?;
            change.commit().await
        };
        saved.await.or_internal("cannot save the entrance")
    }
}
