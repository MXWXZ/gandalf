use std::collections::HashMap;

use crate::{HyUuid, api::Condition, entity::settings};
use anyhow::Result;
use base64::{Engine, prelude::BASE64_STANDARD};
use gandalf_macro::default_viewer;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, IntoActiveModel as _, prelude::*};

/// Login JWT key.
pub const LOGIN_TOKEN_KEY: &str = "login.token.key";
pub const ACCESS_TOKEN_KEY: &str = "access.token.key";
pub const ID_TOKEN_KEY: &str = "id.token.key";

pub struct SettingViewer;

#[default_viewer(settings)]
impl SettingViewer {
    /// Get all settings.
    pub async fn get_all<C>(db: &C) -> Result<HashMap<String, String>>
    where
        C: ConnectionTrait,
    {
        Ok(settings::Entity::find()
            .all(db)
            .await?
            .into_iter()
            .map(|x| (x.name, x.value))
            .collect())
    }

    /// Get setting `name`, return the value.
    pub async fn get<C>(db: &C, name: &str) -> Result<Option<String>>
    where
        C: ConnectionTrait,
    {
        Self::find_by_name(db, name)
            .await
            .map(|x| x.map(|x| x.value))
    }

    /// Get setting `name`, or init it with `value`.
    pub async fn get_or_init(db: &DatabaseTransaction, name: &str, value: &str) -> Result<String> {
        Self::find_or_init(db, name, value).await.map(|x| x.value)
    }

    /// Find setting `name`, or init it with `value`.
    pub async fn find_or_init(
        db: &DatabaseTransaction,
        name: &str,
        value: &str,
    ) -> Result<settings::Model> {
        match Self::find_by_name(db, name).await? {
            Some(x) => Ok(x),
            None => Ok(settings::ActiveModel {
                name: Set(name.to_owned()),
                value: Set(value.to_owned()),
                ..Default::default()
            }
            .insert(db)
            .await?),
        }
    }

    /// Find setting `name`, return the model.
    pub async fn find_by_name<C>(db: &C, name: &str) -> Result<Option<settings::Model>>
    where
        C: ConnectionTrait,
    {
        settings::Entity::find()
            .filter(settings::Column::Name.eq(name))
            .one(db)
            .await
            .map_err(Into::into)
    }

    /// Create a new setting.
    /// If exists, throw error.
    pub async fn create<C>(db: &C, name: &str, value: &str) -> Result<settings::Model>
    where
        C: ConnectionTrait,
    {
        settings::ActiveModel {
            name: Set(name.to_owned()),
            value: Set(value.to_owned()),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }

    /// Set setting `name` to `value`.
    /// If exists, update it.
    /// If not exists, create it.
    pub async fn set(db: &DatabaseTransaction, name: &str, value: &str) -> Result<()> {
        if let Some(x) = Self::find_by_name(db, name).await? {
            if x.value != value {
                let mut x = x.into_active_model();
                x.value = Set(value.to_owned());
                x.save(db).await?;
            }
        } else {
            Self::create(db, name, value).await?;
        }
        Ok(())
    }

    /// Get setting `name`, return the base64 decoded value.
    pub async fn get_base64<C>(db: &C, name: &str) -> Result<Option<Vec<u8>>>
    where
        C: ConnectionTrait,
    {
        let v = Self::get(db, name).await?;
        if let Some(x) = v {
            Ok(Some(BASE64_STANDARD.decode(x)?))
        } else {
            Ok(None)
        }
    }

    /// Set setting `name` to base64 encoded `value`.
    pub async fn set_base64(db: &DatabaseTransaction, name: &str, value: &[u8]) -> Result<()> {
        Self::set(db, name, &BASE64_STANDARD.encode(value)).await
    }

    /// Get setting `name`, or init it with base64 encoded `value`.
    pub async fn get_or_init_base64(
        db: &DatabaseTransaction,
        name: &str,
        value: &[u8],
    ) -> Result<Vec<u8>> {
        match Self::get_base64(db, name).await? {
            Some(x) => Ok(x),
            None => {
                Self::set_base64(db, name, value).await?;
                Ok(value.to_vec())
            }
        }
    }

    /// Delete setting `name`.
    pub async fn delete<C>(db: &C, name: &str) -> Result<bool>
    where
        C: ConnectionTrait,
    {
        let rows = settings::Entity::delete_many()
            .filter(settings::Column::Name.eq(name))
            .exec(db)
            .await
            .map(|x| x.rows_affected)?;
        Ok(rows == 1)
    }
}
