//! The `server_extra_bridges` table: further ways in beside the first bridge.

use sea_orm::entity::prelude::*;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, QueryOrder};
use sea_orm_migration::prelude::{Alias, ColumnDef, DbErr, MigrationName, MigrationTrait, SchemaManager, Table};
use voltrs::Result;

use super::SqlBridges;
use crate::app::ResultExt;
use crate::bridges::domain::{DEFAULT_LINKS, ExtraBridge, codes};
use crate::db::schema::{create_table, drop_tables};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "server_extra_bridges")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(indexed)]
    pub server_id: String,
    #[sea_orm(indexed)]
    pub machine_id: String,
    pub port: i32,
    pub links: i32,
    pub public_host: Option<String>,
    /// Codes with commas between them.
    #[sea_orm(column_type = "Text", nullable)]
    pub countries: Option<String>,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

impl From<Model> for ExtraBridge {
    fn from(row: Model) -> Self {
        Self {
            id: row.id,
            server_id: row.server_id,
            machine_id: row.machine_id,
            port: u16::try_from(row.port).unwrap_or_default(),
            links: u8::try_from(row.links).unwrap_or(DEFAULT_LINKS),
            public_host: row.public_host,
            countries: codes(row.countries.as_deref().unwrap_or_default()),
            updated_at: row.updated_at,
        }
    }
}

impl SqlBridges {
    /// Extra bridges, all or those `column` has `value` for, in the order they were made.
    pub(super) async fn extras(&self, filter: Option<(Column, &str)>) -> Result<Vec<ExtraBridge>> {
        let mut query = Entity::find();
        if let Some((column, value)) = filter {
            query = query.filter(column.eq(value));
        }
        // Ids are made in order of time.
        let rows = query.order_by_asc(Column::Id).all(&self.db).await.or_internal("cannot list the extra bridges")?;
        Ok(rows.into_iter().map(ExtraBridge::from).collect())
    }

    pub(super) async fn put_extra(&self, extra: &ExtraBridge) -> Result<()> {
        let row = ActiveModel {
            id: Set(extra.id.clone()),
            server_id: Set(extra.server_id.clone()),
            machine_id: Set(extra.machine_id.clone()),
            port: Set(i32::from(extra.port)),
            links: Set(i32::from(extra.links)),
            public_host: Set(extra.public_host.clone()),
            countries: Set(Some(extra.countries.join(","))),
            updated_at: Set(extra.updated_at),
        };
        let columns =
            [Column::MachineId, Column::Port, Column::Links, Column::PublicHost, Column::Countries, Column::UpdatedAt];
        let upsert = OnConflict::column(Column::Id).update_columns(columns).to_owned();
        Entity::insert(row).on_conflict(upsert).exec(&self.db).await.or_internal("cannot save the extra bridge")?;
        Ok(())
    }

    pub(super) async fn drop_extras(&self, column: Column, value: &str) -> Result<()> {
        let dropped = Entity::delete_many().filter(column.eq(value)).exec(&self.db).await;
        dropped.or_internal("cannot delete the extra bridge")?;
        Ok(())
    }
}

/// Creates the table.
pub struct AddExtraBridges;

impl MigrationName for AddExtraBridges {
    fn name(&self) -> &str {
        "m20270120_000001_bridges_add_extra"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddExtraBridges {
    async fn up(&self, manager: &SchemaManager) -> std::result::Result<(), DbErr> {
        create_table(manager, Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> std::result::Result<(), DbErr> {
        drop_tables(manager, &["server_extra_bridges"]).await
    }
}

/// Adds the countries whose players a bridge gets.
pub struct AddCountries;

impl MigrationName for AddCountries {
    fn name(&self) -> &str {
        "m20270122_000001_bridges_add_countries"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddCountries {
    async fn up(&self, manager: &SchemaManager) -> std::result::Result<(), DbErr> {
        // A database made after the column was added has it already.
        if manager.has_column("server_extra_bridges", "countries").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("countries")).text().null().to_owned();
        let table = Alias::new("server_extra_bridges");
        manager.alter_table(Table::alter().table(table).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> std::result::Result<(), DbErr> {
        let table = Alias::new("server_extra_bridges");
        manager.alter_table(Table::alter().table(table).drop_column(Alias::new("countries")).to_owned()).await
    }
}
