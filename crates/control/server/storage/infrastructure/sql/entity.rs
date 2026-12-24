//! Tables of the storage module. Times are Unix seconds.

/// `storage_targets`: an owner's storage; `settings` is JSON, the secret is sealed.
pub mod target {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "storage_targets")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        pub name: String,
        pub kind: String,
        #[sea_orm(column_type = "Text")]
        pub settings: String,
        #[sea_orm(column_type = "Text", nullable)]
        pub sealed_secret: Option<String>,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `server_backups`: one row per server with backup settings.
pub mod policy {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "server_backups")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        #[sea_orm(indexed, nullable)]
        pub target_id: Option<String>,
        pub keep_snapshots: i32,
        pub after_stop: bool,
        #[sea_orm(column_type = "Text")]
        pub sealed_password: String,
        pub updated_at: i64,
        /// The latest snapshot holds everything on the server's machine.
        #[sea_orm(default_value = false)]
        pub saved: bool,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `storage_usage`: the size of each server's repository in each target, as its agent last reported it.
pub mod usage {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "storage_usage")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub target_id: String,
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        pub bytes: i64,
        pub updated_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `backup_checks`: how the last check of each snapshot ended.
pub mod check {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "backup_checks")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        /// Empty when the backups broke before a snapshot could be found.
        #[sea_orm(primary_key, auto_increment = false)]
        pub snapshot_id: String,
        pub checked_at: i64,
        /// Empty when the snapshot restores.
        #[sea_orm(nullable)]
        pub problem: Option<String>,
        #[sea_orm(column_type = "Text")]
        pub detail: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
