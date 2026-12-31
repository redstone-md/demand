//! Tables of the domains module. Times are Unix seconds.

/// `dns_zones`: a zone an owner connected; the token is sealed.
pub mod zone {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "dns_zones")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        pub provider: String,
        pub name: String,
        pub zone_id: String,
        #[sea_orm(column_type = "Text")]
        pub sealed_token: String,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `server_names`: a name of a server in a zone; `record_ids` is a JSON array of provider ids.
pub mod server_domain {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "server_names")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub server_id: String,
        /// A further bridge of the server; empty for the server's own address.
        pub leads_to: Option<String>,
        #[sea_orm(indexed)]
        pub zone_id: String,
        pub name: String,
        #[sea_orm(column_type = "Text")]
        pub record_ids: String,
        #[sea_orm(nullable)]
        pub applied_address: Option<String>,
        pub status: String,
        #[sea_orm(column_type = "Text", nullable)]
        pub message: Option<String>,
        /// JSON array of earlier names whose records are still to be deleted.
        #[sea_orm(column_type = "Text")]
        pub retired: String,
        pub updated_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
