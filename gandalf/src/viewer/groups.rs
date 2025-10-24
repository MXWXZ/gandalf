use crate::{
    HyUuid,
    api::{Condition, SelectPage as _},
    entity::{groups, user_client_links, user_group_links, users},
    hyuuid::uuids2strings,
};
use anyhow::Result;
use gandalf_macro::default_viewer;
use sea_orm::{
    ActiveValue::{NotSet, Set, Unchanged},
    DatabaseTransaction,
    JoinType::{InnerJoin, LeftJoin},
    QuerySelect as _, QueryTrait,
    prelude::*,
    sea_query::IntoCondition as _,
};

pub struct GroupViewer;

#[default_viewer(groups)]
impl GroupViewer {
    /// Find groups exclude `exclude_cid` client.
    pub async fn find_exclude_client<C>(
        db: &C,
        cond: Condition,
        exclude_cid: &HyUuid,
    ) -> Result<(Vec<groups::Model>, u64)>
    where
        C: ConnectionTrait,
    {
        let exclude_cid = exclude_cid.to_owned();
        let (q, page) = cond
            .add(user_client_links::Column::Cid.is_null())
            .build(groups::Entity::find());
        q.join(
            LeftJoin,
            user_client_links::Relation::Group
                .def()
                .rev()
                .on_condition(move |_left, right| {
                    Expr::col((right, user_client_links::Column::Cid))
                        .eq(exclude_cid)
                        .into_condition()
                }),
        )
        .select_page(db, page)
        .await
    }

    /// Find group by `name`.
    pub async fn find_by_name<C>(db: &C, name: &str) -> Result<Option<groups::Model>>
    where
        C: ConnectionTrait,
    {
        groups::Entity::find()
            .filter(groups::Column::Name.eq(name))
            .one(db)
            .await
            .map_err(Into::into)
    }

    /// Find group `gid` user by `uid`.
    pub async fn find_group_user_by_id<C>(
        db: &C,
        gid: &HyUuid,
        uid: &HyUuid,
    ) -> Result<Option<users::Model>>
    where
        C: ConnectionTrait,
    {
        users::Entity::find()
            .filter(user_group_links::Column::Uid.eq(*uid))
            .filter(user_group_links::Column::Gid.eq(*gid))
            .join(InnerJoin, user_group_links::Relation::User.def().rev())
            .one(db)
            .await
            .map_err(Into::into)
    }

    /// Find group `gid` user.
    ///
    /// - If `reverse` is true, find users not in `gid`.
    pub async fn find_group_user<C>(
        db: &C,
        gid: &HyUuid,
        cond: Condition,
        reverse: bool,
    ) -> Result<(Vec<users::Model>, u64)>
    where
        C: ConnectionTrait,
    {
        if reverse {
            let q = groups::Model {
                id: *gid,
                ..Default::default()
            }
            .find_linked(user_group_links::GroupToUser)
            .select_only()
            .column(users::Column::Id)
            .into_query();
            cond.add(users::Column::Id.not_in_subquery(q))
                .select_page(users::Entity::find(), db)
                .await
        } else {
            cond.select_page(
                groups::Model {
                    id: *gid,
                    ..Default::default()
                }
                .find_linked(user_group_links::GroupToUser),
                db,
            )
            .await
        }
    }

    /// Find user `uid` group.
    ///
    /// - If `reverse` is true, find groups not in `uid`.
    pub async fn find_user_group<C>(
        db: &C,
        uid: &HyUuid,
        cond: Condition,
        reverse: bool,
    ) -> Result<(Vec<groups::Model>, u64)>
    where
        C: ConnectionTrait,
    {
        if reverse {
            let q = users::Model {
                id: *uid,
                ..Default::default()
            }
            .find_linked(user_group_links::UserToGroup)
            .select_only()
            .column(groups::Column::Id)
            .into_query();
            cond.add(groups::Column::Id.not_in_subquery(q))
                .select_page(groups::Entity::find(), db)
                .await
        } else {
            cond.select_page(
                users::Model {
                    id: *uid,
                    ..Default::default()
                }
                .find_linked(user_group_links::UserToGroup),
                db,
            )
            .await
        }
    }

    /// Link all `uid` user to all `gid` group.
    pub async fn link<C>(db: &C, uid: &[HyUuid], gid: &[HyUuid]) -> Result<()>
    where
        C: ConnectionTrait,
    {
        if uid.is_empty() || gid.is_empty() {
            return Ok(());
        }
        let mut ins = Vec::new();
        for i in uid {
            for j in gid {
                ins.push(
                    user_group_links::ActiveModel {
                        uid: Set(i.to_owned()),
                        gid: Set(j.to_owned()),
                        ..Default::default()
                    }
                    .before_save(db, true) // not invoke for batch insert
                    .await?,
                );
            }
        }
        user_group_links::Entity::insert_many(ins).exec(db).await?;
        Ok(())
    }

    /// Unlinks user and group.
    ///
    /// - If `uid.is_empty()`, remove all users in each `gid`.
    /// - If `gid.is_empty()`, remove all groups in each `uid`.
    /// - Otherwise remove each `uid` with each `gid`.
    pub async fn unlink<C>(db: &C, uid: &[HyUuid], gid: &[HyUuid]) -> Result<u64>
    where
        C: ConnectionTrait,
    {
        if uid.is_empty() && gid.is_empty() {
            Ok(0)
        } else {
            let res = if uid.is_empty() {
                user_group_links::Entity::delete_many()
                    .filter(user_group_links::Column::Gid.is_in(uuids2strings(gid)))
                    .exec(db)
                    .await?
            } else if gid.is_empty() {
                user_group_links::Entity::delete_many()
                    .filter(user_group_links::Column::Uid.is_in(uuids2strings(uid)))
                    .exec(db)
                    .await?
            } else {
                user_group_links::Entity::delete_many()
                    .filter(user_group_links::Column::Uid.is_in(uuids2strings(uid)))
                    .filter(user_group_links::Column::Gid.is_in(uuids2strings(gid)))
                    .exec(db)
                    .await?
            };
            Ok(res.rows_affected)
        }
    }

    /// Update group infos by `gid`.
    pub async fn update<C>(
        db: &C,
        gid: &HyUuid,
        name: Option<&str>,
        note: Option<Option<&str>>,
    ) -> Result<groups::Model>
    where
        C: ConnectionTrait,
    {
        groups::ActiveModel {
            id: Unchanged(*gid),
            name: name.map_or(NotSet, |x| Set(x.to_owned())),
            note: note.map_or(NotSet, |x| Set(x.map(ToOwned::to_owned))),
            ..Default::default()
        }
        .update(db)
        .await
        .map_err(Into::into)
    }

    /// Create new user group.
    pub async fn create<C>(db: &C, name: &str, note: Option<&str>) -> Result<groups::Model>
    where
        C: ConnectionTrait,
    {
        groups::ActiveModel {
            name: Set(name.to_owned()),
            note: Set(note.map(ToOwned::to_owned)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }

    /// Find or init group.
    pub async fn find_or_init(
        db: &DatabaseTransaction,
        name: &str,
        note: Option<&str>,
    ) -> Result<groups::Model> {
        match Self::find_by_name(db, name).await? {
            Some(x) => Ok(x),
            None => Ok(groups::ActiveModel {
                name: Set(name.to_owned()),
                note: Set(note.map(ToOwned::to_owned)),
                ..Default::default()
            }
            .insert(db)
            .await?),
        }
    }
}
