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
        Ok(self.value(REGISTRATION).await?.map(|value| Registration::parse(&value)).unwrap_or_default())
    }

    async fn set_registration(&self, registration: Registration) -> Result<()> {
        self.set_value(REGISTRATION, Some(registration.as_str())).await
    }

    async fn value(&self, key: &str) -> Result<Option<String>> {
        let row = setting::Entity::find_by_id(key).one(&self.db).await.or_internal("cannot read settings")?;
        Ok(row.map(|row| row.value))
    }

    async fn set_value(&self, key: &str, value: Option<&str>) -> Result<()> {
        let Some(value) = value else {
            setting::Entity::delete_by_id(key).exec(&self.db).await.or_internal("cannot save settings")?;
            return Ok(());
        };
        let row = setting::ActiveModel { key: Set(key.to_owned()), value: Set(value.to_owned()) };
        setting::Entity::insert(row)
            .on_conflict(OnConflict::column(setting::Column::Key).update_column(setting::Column::Value).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save settings")?;
        Ok(())
    }
}
