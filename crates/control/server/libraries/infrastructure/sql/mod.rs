//! Libraries on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, SqlErr,
    TransactionTrait,
};
use voltrs::{Error, Result};

use self::entity::{library, member};
use crate::app::ResultExt;
use crate::libraries::domain::{Library, LibraryRepository};

const SAVE: &str = "cannot save the library";

/// The libraries module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateLibraries)]
}

pub struct SqlLibraries {
    db: DatabaseConnection,
}

impl SqlLibraries {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<library::Model> for Library {
    fn from(row: library::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            max_running: u32::try_from(row.max_running).unwrap_or(1).max(1),
            machine_id: row.machine_id,
            open_swap: row.open_swap,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

fn taken(error: DbErr) -> Error {
    match error.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => {
            Error::conflict("One of these servers has just joined another library.")
        }
        _ => Err::<(), _>(error).or_internal(SAVE).unwrap_err(),
    }
}

#[async_trait]
impl LibraryRepository for SqlLibraries {
    async fn save(&self, stored: &Library, servers: &[String]) -> Result<()> {
        let row = library::ActiveModel {
            id: Set(stored.id.clone()),
            owner_id: Set(stored.owner_id.clone()),
            name: Set(stored.name.clone()),
            max_running: Set(i32::try_from(stored.max_running).unwrap_or(i32::MAX)),
            machine_id: Set(stored.machine_id.clone()),
            open_swap: Set(stored.open_swap),
            created_at: Set(stored.created_at),
            updated_at: Set(stored.updated_at),
        };
        let columns = [
            library::Column::Name,
            library::Column::MaxRunning,
            library::Column::MachineId,
            library::Column::OpenSwap,
            library::Column::UpdatedAt,
        ];
        let transaction = self.db.begin().await.or_internal(SAVE)?;
        library::Entity::insert(row)
            .on_conflict(OnConflict::column(library::Column::Id).update_columns(columns).to_owned())
            .exec_without_returning(&transaction)
            .await
            .or_internal(SAVE)?;
        member::Entity::delete_many()
            .filter(member::Column::LibraryId.eq(stored.id.as_str()))
            .exec(&transaction)
            .await
            .or_internal(SAVE)?;
        if !servers.is_empty() {
            let rows = servers.iter().map(|server_id| member::ActiveModel {
                server_id: Set(server_id.clone()),
                library_id: Set(stored.id.clone()),
            });
            // The key is the server: a row left after the delete belongs to another library.
            member::Entity::insert_many(rows).exec_without_returning(&transaction).await.map_err(taken)?;
        }
        transaction.commit().await.or_internal(SAVE)
    }

    async fn get(&self, id: &str) -> Result<Option<Library>> {
        let row = library::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the library")?;
        Ok(row.map(Library::from))
    }

    async fn owned_by(&self, owners: &[String]) -> Result<Vec<Library>> {
        let rows = library::Entity::find()
            .filter(library::Column::OwnerId.is_in(owners.iter().cloned()))
            .order_by_asc(library::Column::Name)
            .order_by_asc(library::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list libraries")?;
        Ok(rows.into_iter().map(Library::from).collect())
    }

    async fn of_server(&self, server_id: &str) -> Result<Option<Library>> {
        let row = member::Entity::find_by_id(server_id).one(&self.db).await.or_internal("cannot load the library")?;
        match row {
            Some(row) => self.get(&row.library_id).await,
            None => Ok(None),
        }
    }

    async fn servers(&self, id: &str) -> Result<Vec<String>> {
        let rows = member::Entity::find()
            .filter(member::Column::LibraryId.eq(id))
            .order_by_asc(member::Column::ServerId)
            .all(&self.db)
            .await
            .or_internal("cannot list the library's servers")?;
        Ok(rows.into_iter().map(|row| row.server_id).collect())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        let transaction = self.db.begin().await.or_internal("cannot delete the library")?;
        member::Entity::delete_many()
            .filter(member::Column::LibraryId.eq(id))
            .exec(&transaction)
            .await
            .or_internal("cannot delete the library")?;
        library::Entity::delete_by_id(id).exec(&transaction).await.or_internal("cannot delete the library")?;
        transaction.commit().await.or_internal("cannot delete the library")
    }

    async fn forget_server(&self, server_id: &str) -> Result<()> {
        member::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal("cannot update the library")?;
        Ok(())
    }
}
