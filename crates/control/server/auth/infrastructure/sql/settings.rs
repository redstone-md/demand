//! Instance settings in SQL, one row per key.

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, DatabaseConnection, EntityTrait};
use voltrs::Result;

use super::entities::setting;
use crate::app::ResultExt;
use crate::auth::domain::{Registration, SettingRepository};

const REGISTRATION: &str = "registration";

pub struct SqlSettings {
    db: DatabaseConnection,
}

impl SqlSettings {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SettingRepository for SqlSettings {
    async fn registration(&self) -> Result<Registration> {
        let row = setting::Entity::find_by_id(REGISTRATION).one(&self.db).await.or_internal("cannot read settings")?;
        Ok(row.map(|row| Registration::parse(&row.value)).unwrap_or_default())
    }

    async fn set_registration(&self, registration: Registration) -> Result<()> {
        let row =
            setting::ActiveModel { key: Set(REGISTRATION.to_owned()), value: Set(registration.as_str().to_owned()) };
        setting::Entity::insert(row)
            .on_conflict(OnConflict::column(setting::Column::Key).update_column(setting::Column::Value).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save settings")?;
        Ok(())
    }
}
