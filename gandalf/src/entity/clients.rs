use actix_cloud_codegen::{entity_behavior, entity_id, entity_timestamp};
use anyhow::bail;
use gandalf_macro::default_column;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::{HyUuid, entity::DefaultColumnTrait, entity::VecString};

#[derive(Clone, Copy, Serialize_repr, Deserialize_repr, Eq, PartialEq)]
#[repr(i32)]
pub enum ResponseType {
    Code = 1,
    SelfToken = 1 << 4,
}

impl ResponseType {
    pub fn check(&self, other: i32) -> bool {
        (other & *self as i32) != 0
    }
}

impl TryFrom<String> for ResponseType {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_ref())
    }
}

impl TryFrom<&str> for ResponseType {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "code" => Ok(Self::Code),
            "self" => Ok(Self::SelfToken),
            _ => bail!("Unknown ResponseType"),
        }
    }
}

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum ClientAuthorizationType {
    ClientSecretPost = 1,
    ClientSecretBasic = 1 << 2,
    None = 1 << 8,
}

impl ClientAuthorizationType {
    pub fn check(&self, other: i32) -> bool {
        (other & *self as i32) != 0
    }
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Default, Serialize, Deserialize)]
#[sea_orm(table_name = "clients")]
#[default_column]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: HyUuid,
    pub name: String,
    pub note: Option<String>,
    pub response_type: i32,
    pub redirect_uri: VecString,
    pub client_authorization: i32,
    pub secret: String,
    pub id_token_ttl: i32,
    pub access_token_ttl: i32,
    pub refresh_token_ttl: i32,
    pub code_ttl: i32,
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

#[entity_id(HyUuid::new())]
#[entity_timestamp]
impl ActiveModel {}

#[entity_behavior]
impl ActiveModelBehavior for ActiveModel {}
