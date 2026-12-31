//! The launcher's tables.

/// `launcher_players`: accounts of players, apart from the panel's.
pub mod player {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_players")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        pub name: String,
        /// `<owner>:<name in lower case>`: names that differ only in capitals are one.
        #[sea_orm(unique)]
        pub name_key: String,
        #[sea_orm(indexed)]
        pub profile_id: String,
        pub password_hash: String,
        pub blocked: bool,
        pub reset_hash: Option<String>,
        pub reset_until: Option<i64>,
        pub created_at: i64,
        pub seen_at: Option<i64>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `launcher_invites`: codes that make accounts.
pub mod invite {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_invites")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        #[sea_orm(indexed)]
        pub owner_id: String,
        #[sea_orm(unique)]
        pub code: String,
        pub name: Option<String>,
        pub uses_left: i32,
        pub created_at: i64,
        pub expires_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `launcher_tokens`: signed-in launchers and running games, by the digest of their token.
pub mod token {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_tokens")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub digest: String,
        #[sea_orm(indexed)]
        pub player_id: String,
        /// `launcher` or `game`.
        pub kind: String,
        pub client_token: String,
        pub expires_at: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `launcher_servers`: what owners chose for their servers.
pub mod server {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_servers")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        pub owner_id: String,
        pub enabled: bool,
        pub description: String,
        pub own_mods: bool,
        pub starts: bool,
        pub online_before: Option<bool>,
        pub restore: bool,
        pub address: Option<String>,
        pub own_resource_packs: bool,
        pub own_shaders: bool,
        /// A landscape of the launcher; `NULL` for the server's banner.
        pub scene: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `launcher_mods`: the mods owners decided about.
pub mod choice {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_mods")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub server_id: String,
        /// The mod's key, the same in all its versions.
        #[sea_orm(primary_key, auto_increment = false)]
        pub mod_key: String,
        pub optional: bool,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `launcher_digests`: the SHA-256 of files on the web, so none is downloaded twice only to learn it.
pub mod digest {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_digests")]
    pub struct Model {
        /// The digest the file's publisher gives: SHA-512, else SHA-1.
        #[sea_orm(primary_key, auto_increment = false)]
        pub published: String,
        pub sha256: String,
        pub size: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// `launcher_textures`: what players wear.
pub mod texture {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "launcher_textures")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub player_id: String,
        /// `skin` or `cape`.
        #[sea_orm(primary_key, auto_increment = false)]
        pub part: String,
        #[sea_orm(indexed)]
        pub sha256: String,
        /// A skin with thin arms.
        pub slim: bool,
        /// 64 by 64 pixels at most, so it fits the smallest type of every database.
        #[sea_orm(column_type = "Blob")]
        pub png: Vec<u8>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
