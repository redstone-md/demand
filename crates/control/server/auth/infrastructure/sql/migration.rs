use sea_orm_migration::prelude::*;

use super::entities::{account, api_token, session, setting, token, user};
use crate::db::schema::{create_table, drop_tables};

/// Creates the users, OAuth accounts, email tokens and sessions tables from their entities.
pub struct CreateAuthTables;

impl MigrationName for CreateAuthTables {
    fn name(&self) -> &str {
        "m20260101_000001_create_auth_tables"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateAuthTables {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, user::Entity).await?;
        create_table(manager, account::Entity).await?;
        create_table(manager, token::Entity).await?;
        create_table(manager, session::Entity).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["sessions", "auth_tokens", "oauth_accounts", "users"]).await
    }
}

/// Adds instance-wide settings, such as who may register.
pub struct CreateInstanceSettings;

impl MigrationName for CreateInstanceSettings {
    fn name(&self) -> &str {
        "m20261218_000002_create_instance_settings"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateInstanceSettings {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, setting::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["instance_settings"]).await
    }
}

/// Adds personal API tokens.
pub struct CreateApiTokens;

impl MigrationName for CreateApiTokens {
    fn name(&self) -> &str {
        "m20261221_000003_create_api_tokens"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateApiTokens {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, api_token::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["api_tokens"]).await
    }
}
