use actix_cloud_codegen::{entity_behavior, entity_id, entity_timestamp};
use anyhow::Result;
use gandalf_macro::default_column;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{HyUuid, entity::DefaultColumnTrait};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Default, Serialize, Deserialize)]
#[sea_orm(table_name = "groups")]
#[default_column]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: HyUuid,
    pub name: String,
    pub note: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        super::user_group_links::Relation::User.def()
    }

    fn via() -> Option<RelationDef> {
        Some(super::user_group_links::Relation::Group.def().rev())
    }
}

impl Related<super::clients::Entity> for Entity {
    fn to() -> RelationDef {
        super::user_client_links::Relation::Client.def()
    }

    fn via() -> Option<RelationDef> {
        Some(super::user_client_links::Relation::Group.def().rev())
    }
}

#[entity_id(HyUuid::new())]
#[entity_timestamp]
impl ActiveModel {}

#[entity_behavior]
impl ActiveModelBehavior for ActiveModel {}
