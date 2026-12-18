//! Tables of the machines module. Times are Unix seconds.

/// `machines`: enrolled machines; `facts` is the JSON of `MachineFacts`.
pub mod machine {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "machines")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        pub name: String,
        #[sea_orm(unique)]
        pub certificate_sha256: String,
        #[sea_orm(column_type = "Text")]
        pub facts: String,
        pub enrolled_at: i64,
        pub last_seen_at: Option<i64>,
        pub auto_placement: bool,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `machine_tokens`: unspent enrolment tokens, by the hash of their secret.
pub mod token {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "machine_tokens")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        pub name: String,
        #[sea_orm(unique)]
        pub secret_sha256: String,
        pub created_at: i64,
        pub expires_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `gateway_authority`: the one CA of this instance, under the id `gateway`.
pub mod authority {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "gateway_authority")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(column_type = "Text")]
        pub certificate_pem: String,
        #[sea_orm(column_type = "Text")]
        pub key_pem: String,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `machine_samples`: usage history, one row per machine, tier and period.
pub mod sample {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "machine_samples")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub machine_id: String,
        #[sea_orm(primary_key, auto_increment = false)]
        pub tier: i16,
        /// When the period starts.
        #[sea_orm(primary_key, auto_increment = false)]
        pub at: i64,
        pub cpu: f32,
        pub cpu_peak: f32,
        pub memory_used: i64,
        pub memory_peak: i64,
        pub disk_used: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
