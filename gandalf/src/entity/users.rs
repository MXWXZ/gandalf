use actix_cloud_codegen::{entity_behavior, entity_id, entity_timestamp};
use anyhow::{Result, anyhow};
use gandalf_macro::default_column;
use identicon_rs::Identicon;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    HyUuid,
    entity::{DefaultColumnTrait, option_vec_u8},
    utils::{self, DataUrl},
};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Default, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
#[default_column]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: HyUuid,
    pub username: String,
    #[serde(skip)]
    pub password: String,
    #[serde(serialize_with = "option_vec_u8")]
    pub avatar: Option<Vec<u8>>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub full_name: Option<String>,
    pub note: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::user_histories::Entity")]
    History,
}

impl Related<super::user_histories::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::History.def()
    }
}

impl Related<super::groups::Entity> for Entity {
    fn to() -> RelationDef {
        super::user_group_links::Relation::Group.def()
    }

    fn via() -> Option<RelationDef> {
        Some(super::user_group_links::Relation::User.def().rev())
    }
}

impl Related<super::clients::Entity> for Entity {
    fn to() -> RelationDef {
        super::user_client_links::Relation::Client.def()
    }

    fn via() -> Option<RelationDef> {
        Some(super::user_client_links::Relation::User.def().rev())
    }
}

#[entity_id(HyUuid::new())]
#[entity_timestamp]
impl ActiveModel {}

#[entity_behavior]
impl ActiveModelBehavior for ActiveModel {}

impl Model {
    pub fn parse_avatar(&self) -> Result<DataUrl> {
        let avatar: Option<DataUrl> = self.avatar.clone().and_then(utils::DataUrl::new);
        if let Some(avatar) = avatar {
            Ok(avatar)
        } else {
            let g = Identicon::new(&self.username).export_png_data()?;
            utils::DataUrl::new(g).ok_or(anyhow!("Cannot generate avatar"))
        }
    }

    pub fn avatar_url(&self) -> String {
        format!("/api/users/{}/avatar", self.id)
    }
}
