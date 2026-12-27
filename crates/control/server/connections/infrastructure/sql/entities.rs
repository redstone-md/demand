pub mod client {
    use sea_orm::entity::prelude::*;

    /// Apps that registered themselves; `redirect_uris` is a JSON list.
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "connection_clients")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub name: String,
        #[sea_orm(column_type = "Text")]
        pub redirect_uris: String,
        #[sea_orm(indexed)]
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod grant {
    use sea_orm::entity::prelude::*;

    /// Approvals of apps; the token columns are empty until the app spends its code.
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "connection_grants")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub user_id: String,
        #[sea_orm(indexed)]
        pub client_id: String,
        pub client_name: String,
        pub scope: String,
        #[sea_orm(column_type = "Text")]
        pub redirect_uri: String,
        #[sea_orm(unique)]
        pub code_hash: String,
        pub code_challenge: String,
        pub code_expires_at: i64,
        #[sea_orm(unique, nullable)]
        pub access_hash: Option<String>,
        #[sea_orm(nullable)]
        pub access_expires_at: Option<i64>,
        #[sea_orm(unique, nullable)]
        pub refresh_hash: Option<String>,
        #[sea_orm(nullable)]
        pub refresh_expires_at: Option<i64>,
        #[sea_orm(unique, nullable)]
        pub family_hash: Option<String>,
        #[sea_orm(nullable)]
        pub replaced_hash: Option<String>,
        #[sea_orm(nullable)]
        pub issued_at: Option<i64>,
        pub created_at: i64,
        #[sea_orm(nullable)]
        pub last_used_at: Option<i64>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
