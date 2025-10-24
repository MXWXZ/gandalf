use crate::{
    HyUuid,
    api::Condition,
    entity::{VecString, clients, groups, user_client_links, users},
    hyuuid::uuids2strings,
};
use actix_cloud::utils;
use anyhow::Result;
use derivative::Derivative;
use gandalf_macro::default_viewer;
use sea_orm::{
    ActiveValue::{NotSet, Set, Unchanged},
    DatabaseTransaction, QuerySelect as _, QueryTrait as _,
    prelude::*,
};

pub const ID_TOKEN_TTL: i32 = 1209600; // 14 days
pub const ACCESS_TOKEN_TTL: i32 = 1209600; // 14 days
pub const REFRESH_TOKEN_TTL: i32 = 2592000; // 30 days
pub const CODE_TTL: i32 = 600; // 10 minutes

pub struct ClientViewer;

#[derive(Derivative)]
#[derivative(Default(new = "true"))]
pub struct ClientInit<'a> {
    pub name: &'a str,
    pub note: Option<&'a str>,
    pub response_type: i32,
    pub redirect_uri: &'a [String],
    pub client_authorization: i32,
    pub id_token_ttl: i32,
    pub access_token_ttl: i32,
    pub refresh_token_ttl: i32,
    pub code_ttl: i32,
}

#[derive(Derivative)]
#[derivative(Default(new = "true"))]
pub struct ClientUpdate<'a> {
    pub name: Option<&'a str>,
    pub note: Option<&'a str>,
    pub response_type: Option<i32>,
    pub redirect_uri: Option<&'a [String]>,
    pub secret: Option<bool>,
    pub client_authorization: Option<i32>,
    pub id_token_ttl: Option<i32>,
    pub access_token_ttl: Option<i32>,
    pub refresh_token_ttl: Option<i32>,
    pub code_ttl: Option<i32>,
}

#[default_viewer(clients)]
impl ClientViewer {
    /// Find client by `name`.
    pub async fn find_by_name<C>(db: &C, name: &str) -> Result<Option<clients::Model>>
    where
        C: ConnectionTrait,
    {
        clients::Entity::find()
            .filter(clients::Column::Name.eq(name))
            .one(db)
            .await
            .map_err(Into::into)
    }

    /// Find or init client.
    pub async fn find_or_init(
        db: &DatabaseTransaction,
        client: ClientInit<'_>,
    ) -> Result<clients::Model> {
        match Self::find_by_name(db, client.name).await? {
            Some(x) => Ok(x),
            None => Self::create(db, client).await,
        }
    }

    /// Find client `cid` users.
    ///
    /// - If `reverse` is true, find users not in `cid`.
    pub async fn find_users<C>(
        db: &C,
        cid: &HyUuid,
        cond: Condition,
        reverse: bool,
    ) -> Result<(Vec<users::Model>, u64)>
    where
        C: ConnectionTrait,
    {
        if reverse {
            let q = clients::Model {
                id: *cid,
                ..Default::default()
            }
            .find_linked(user_client_links::ClientToUser)
            .select_only()
            .column(users::Column::Id)
            .into_query();
            cond.add(users::Column::Id.not_in_subquery(q))
                .select_page(users::Entity::find(), db)
                .await
        } else {
            cond.select_page(
                clients::Model {
                    id: *cid,
                    ..Default::default()
                }
                .find_linked(user_client_links::ClientToUser),
                db,
            )
            .await
        }
    }

    /// Find client `cid` groups.
    ///
    /// - If `reverse` is true, find groups not in `cid`.
    pub async fn find_groups<C>(
        db: &C,
        cid: &HyUuid,
        cond: Condition,
        reverse: bool,
    ) -> Result<(Vec<groups::Model>, u64)>
    where
        C: ConnectionTrait,
    {
        if reverse {
            let q = clients::Model {
                id: *cid,
                ..Default::default()
            }
            .find_linked(user_client_links::ClientToGroup)
            .select_only()
            .column(groups::Column::Id)
            .into_query();
            cond.add(groups::Column::Id.not_in_subquery(q))
                .select_page(groups::Entity::find(), db)
                .await
        } else {
            cond.select_page(
                clients::Model {
                    id: *cid,
                    ..Default::default()
                }
                .find_linked(user_client_links::ClientToGroup),
                db,
            )
            .await
        }
    }

    /// Find user `uid` clients.
    /// Note that user group clients are not included.
    pub async fn find_by_user<C>(db: &C, uid: &HyUuid) -> Result<Vec<clients::Model>>
    where
        C: ConnectionTrait,
    {
        let ret = users::Entity::find_by_id(*uid)
            .find_with_linked(user_client_links::UserToClient)
            .all(db)
            .await?
            .into_iter()
            .flat_map(|x| x.1)
            .collect();
        Ok(ret)
    }

    /// Find group `gid` clients.
    pub async fn find_by_group<C>(db: &C, gid: &HyUuid) -> Result<Vec<clients::Model>>
    where
        C: ConnectionTrait,
    {
        let ret = groups::Entity::find_by_id(*gid)
            .find_with_linked(user_client_links::GroupToClient)
            .all(db)
            .await?
            .into_iter()
            .flat_map(|x| x.1)
            .collect();
        Ok(ret)
    }

    /// Delete user `uid` clients `cid`.
    ///
    /// If `cid` is `None`, all user clients will be deleted.
    pub async fn delete_by_user<C>(db: &C, uid: &HyUuid, cid: Option<&[HyUuid]>) -> Result<u64>
    where
        C: ConnectionTrait,
    {
        let mut q = user_client_links::Entity::delete_many()
            .filter(user_client_links::Column::Uid.eq(*uid));
        if let Some(cid) = cid
            && cid.is_empty()
        {
            q = q.filter(user_client_links::Column::Cid.is_in(uuids2strings(cid)));
        }
        Ok(q.exec(db).await?.rows_affected)
    }

    /// Delete group `gid` clients `cid`.
    ///
    /// If `cid` is `None`, all group clients will be deleted.
    pub async fn delete_by_group<C>(db: &C, gid: &HyUuid, cid: Option<&[HyUuid]>) -> Result<u64>
    where
        C: ConnectionTrait,
    {
        let mut q = user_client_links::Entity::delete_many()
            .filter(user_client_links::Column::Gid.eq(*gid));
        if let Some(cid) = cid
            && cid.is_empty()
        {
            q = q.filter(user_client_links::Column::Cid.is_in(uuids2strings(cid)));
        }
        Ok(q.exec(db).await?.rows_affected)
    }

    /// Delete client `cid` users `uid`.
    ///
    /// If `uid` is `None`, all client users will be deleted.
    pub async fn delete_users(
        db: &DatabaseTransaction,
        cid: &HyUuid,
        uid: Option<&[HyUuid]>,
    ) -> Result<u64> {
        if uid.is_some_and(|x| x.is_empty()) {
            return Ok(0);
        }
        let mut q = user_client_links::Entity::delete_many()
            .filter(user_client_links::Column::Cid.eq(*cid));
        if let Some(uid) = uid
            && uid.is_empty()
        {
            q = q.filter(user_client_links::Column::Uid.is_in(uuids2strings(uid)))
        }
        Ok(q.exec(db).await?.rows_affected)
    }

    /// Delete client `cid` groups `gid`.
    pub async fn delete_groups(
        db: &DatabaseTransaction,
        cid: &HyUuid,
        gid: Option<&[HyUuid]>,
    ) -> Result<u64> {
        if gid.is_some_and(|x| x.is_empty()) {
            return Ok(0);
        }
        let mut q = user_client_links::Entity::delete_many()
            .filter(user_client_links::Column::Cid.eq(*cid));
        if let Some(gid) = gid
            && gid.is_empty()
        {
            q = q.filter(user_client_links::Column::Gid.is_in(uuids2strings(gid)))
        }
        Ok(q.exec(db).await?.rows_affected)
    }

    /// Create client `cid` users `uid`.
    pub async fn create_users(
        db: &DatabaseTransaction,
        cid: &[HyUuid],
        uid: &[HyUuid],
    ) -> Result<()> {
        if uid.is_empty() || cid.is_empty() {
            return Ok(());
        }
        let mut ins = Vec::new();
        for i in uid {
            for j in cid {
                ins.push(
                    user_client_links::ActiveModel {
                        uid: Set(Some(i.to_owned())),
                        cid: Set(j.to_owned()),
                        ..Default::default()
                    }
                    .before_save(db, true) // not invoke for batch insert
                    .await?,
                );
            }
        }
        user_client_links::Entity::insert_many(ins).exec(db).await?;
        Ok(())
    }

    /// Create client `cid` groups `gid`.
    pub async fn create_groups(
        db: &DatabaseTransaction,
        cid: &[HyUuid],
        gid: &[HyUuid],
    ) -> Result<()> {
        if gid.is_empty() || cid.is_empty() {
            return Ok(());
        }
        let mut ins = Vec::new();
        for i in gid {
            for j in cid {
                ins.push(
                    user_client_links::ActiveModel {
                        gid: Set(Some(i.to_owned())),
                        cid: Set(j.to_owned()),
                        ..Default::default()
                    }
                    .before_save(db, true) // not invoke for batch insert
                    .await?,
                );
            }
        }
        user_client_links::Entity::insert_many(ins).exec(db).await?;
        Ok(())
    }

    pub async fn update<C>(db: &C, cid: &HyUuid, client: ClientUpdate<'_>) -> Result<clients::Model>
    where
        C: ConnectionTrait,
    {
        clients::ActiveModel {
            id: Unchanged(*cid),
            name: client.name.map_or(NotSet, |x| Set(x.to_owned())),
            note: client.note.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            redirect_uri: client
                .redirect_uri
                .map_or(NotSet, |x| Set(VecString(x.to_owned()))),
            response_type: client.response_type.map_or(NotSet, Set),
            client_authorization: client.client_authorization.map_or(NotSet, Set),
            id_token_ttl: client.id_token_ttl.map_or(NotSet, Set),
            access_token_ttl: client.access_token_ttl.map_or(NotSet, Set),
            refresh_token_ttl: client.refresh_token_ttl.map_or(NotSet, Set),
            code_ttl: client.code_ttl.map_or(NotSet, Set),
            secret: client.secret.map_or(NotSet, |x| {
                if x {
                    Set(utils::rand_string(32))
                } else {
                    NotSet
                }
            }),
            ..Default::default()
        }
        .update(db)
        .await
        .map_err(Into::into)
    }

    pub async fn create<C>(db: &C, client: ClientInit<'_>) -> Result<clients::Model>
    where
        C: ConnectionTrait,
    {
        clients::ActiveModel {
            name: Set(client.name.to_owned()),
            note: client.note.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            redirect_uri: Set(VecString(client.redirect_uri.to_owned())),
            response_type: Set(client.response_type),
            secret: Set(utils::rand_string(32)),
            client_authorization: Set(client.client_authorization),
            id_token_ttl: Set(client.id_token_ttl),
            access_token_ttl: Set(client.access_token_ttl),
            refresh_token_ttl: Set(client.refresh_token_ttl),
            code_ttl: Set(client.code_ttl),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }
}
