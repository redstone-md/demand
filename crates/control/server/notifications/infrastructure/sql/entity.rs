//! Tables of the notifications module. Times are Unix seconds.

/// `notification_channels`: where an account is told; `sealed_secret` holds the bot token or the webhook,
/// `choices` is a JSON object from an event's code to whether it is wanted.
pub mod channel {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "notification_channels")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        /// `telegram` or `discord`.
        pub kind: String,
        pub name: String,
        pub enabled: bool,
        pub language: String,
        #[sea_orm(column_type = "Text")]
        pub choices: String,
        #[sea_orm(column_type = "Text")]
        pub sealed_secret: String,
        pub bot: String,
        pub chat: String,
        pub place: String,
        /// Why the service takes nothing more for it.
        pub refused: Option<String>,
        pub created_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `notification_marks`: when each event was last sent.
pub mod mark {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "notification_marks")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub key: String,
        pub sent_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
