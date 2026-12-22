//! Tables of the moves module. Times are Unix milliseconds.

/// `server_homes`: one row for each server that moved, was changed or has settings of its own here.
pub mod home {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "server_homes")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        pub epoch: i64,
        #[sea_orm(indexed)]
        pub origin_machine_id: Option<String>,
        pub changed_at: i64,
        pub resumed_at: i64,
        pub resume_alone: bool,
        pub copy_minutes: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `server_copies`: data of servers on machines they do not run on.
pub mod copy {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "server_copies")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        #[sea_orm(primary_key, auto_increment = false)]
        pub machine_id: String,
        /// `spare`, `leaving` or `aside`.
        #[sea_orm(primary_key, auto_increment = false)]
        pub kind: String,
        pub taken_at: i64,
        pub bytes: i64,
        pub at_rest: bool,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
