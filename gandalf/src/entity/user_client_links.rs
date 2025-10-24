use actix_cloud_codegen::{entity_id, entity_timestamp};
use gandalf_macro::default_column;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{HyUuid, entity::DefaultColumnTrait};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Default, Serialize, Deserialize)]
#[sea_orm(table_name = "user_client_links")]
#[default_column]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: HyUuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<HyUuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<HyUuid>,
    pub cid: HyUuid,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::Uid",
        to = "super::users::Column::Id"
    )]
    User,
    #[sea_orm(
        belongs_to = "super::groups::Entity",
        from = "Column::Gid",
        to = "super::groups::Column::Id"
    )]
    Group,
    #[sea_orm(
        belongs_to = "super::clients::Entity",
        from = "Column::Cid",
        to = "super::clients::Column::Id"
    )]
    Client,
}

#[entity_id(HyUuid::new())]
#[entity_timestamp]
impl ActiveModel {}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if self.uid.is_not_set() && self.gid.is_not_set() {
            return Err(DbErr::Custom(
                "uid and gid should not be both NULL".to_owned(),
            ));
        }
        let mut new = self.clone();
        self.entity_id(&mut new, insert);
        self.entity_timestamp(&mut new, insert);
        Ok(new)
    }
}

#[derive(Debug)]
pub struct UserToClient;

impl Linked for UserToClient {
    type FromEntity = super::users::Entity;

    type ToEntity = super::clients::Entity;

    fn link(&self) -> Vec<RelationDef> {
        vec![Relation::User.def().rev(), Relation::Client.def()]
    }
}

#[derive(Debug)]
pub struct GroupToClient;

impl Linked for GroupToClient {
    type FromEntity = super::groups::Entity;

    type ToEntity = super::clients::Entity;

    fn link(&self) -> Vec<RelationDef> {
        vec![Relation::Group.def().rev(), Relation::Client.def()]
    }
}

#[derive(Debug)]
pub struct ClientToUser;

impl Linked for ClientToUser {
    type FromEntity = super::clients::Entity;

    type ToEntity = super::users::Entity;

    fn link(&self) -> Vec<RelationDef> {
        vec![Relation::Client.def().rev(), Relation::User.def()]
    }
}

#[derive(Debug)]
pub struct ClientToGroup;

impl Linked for ClientToGroup {
    type FromEntity = super::clients::Entity;

    type ToEntity = super::groups::Entity;

    fn link(&self) -> Vec<RelationDef> {
        vec![Relation::Client.def().rev(), Relation::Group.def()]
    }
}
