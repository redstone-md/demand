//! Tables of the clouds module. Times are Unix seconds.

/// `cloud_accounts`: an owner's keys for one cloud and region; the secret is sealed.
pub mod account {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "cloud_accounts")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        pub provider: String,
        pub name: String,
        pub region: String,
        pub key_id: String,
        #[sea_orm(column_type = "Text")]
        pub sealed_secret: String,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `cloud_machines`: instances Demand created, by the id of the machine they enrol as.
pub mod machine {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "cloud_machines")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub machine_id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        #[sea_orm(indexed)]
        pub account_id: String,
        pub name: String,
        pub instance_id: String,
        pub machine_type: String,
        pub disk_gb: i32,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
