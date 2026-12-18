//! The `access_grants` and `access_invites` tables. Times are Unix seconds; capabilities and server ids are
//! comma-separated, since neither contains a comma.

pub mod grant {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "access_grants")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub grantor_id: String,
        #[sea_orm(indexed)]
        pub grantee_id: String,
        pub invited_by: String,
        pub preset: String,
        #[sea_orm(column_type = "Text")]
        pub capabilities: String,
        pub scope_all: bool,
        #[sea_orm(column_type = "Text")]
        pub server_ids: String,
        pub created_at: i64,
        pub updated_at: i64,
        pub last_seen_at: Option<i64>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod invite {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "access_invites")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub grantor_id: String,
        pub invited_by: String,
        pub email: String,
        #[sea_orm(unique)]
        pub token_hash: String,
        pub preset: String,
        #[sea_orm(column_type = "Text")]
        pub capabilities: String,
        pub scope_all: bool,
        #[sea_orm(column_type = "Text")]
        pub server_ids: String,
        pub created_at: i64,
        pub expires_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
