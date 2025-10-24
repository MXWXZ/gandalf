use actix_cloud::{
    actix_web::{
        HttpResponse,
        web::{Data, Path},
    },
    response::{JsonResponse, RspResult},
    tracing::info,
};
use actix_cloud_codegen::partial_entity;
use actix_web_validator::{Json, QsQuery};
use anyhow::{Result, bail};
use sea_orm::{ColumnTrait as _, IntoSimpleExpr as _, TransactionTrait as _};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    GandalfResponse,
    api::{IDsReq, SortType, unique_validator},
    entity::{groups, user_histories},
    finish_err, finish_ok, utils,
    viewer::{
        groups::GroupViewer,
        users::{UserInit, UserUpdate},
    },
};

use crate::{
    api::{Condition, Gandalf, IntoExpr as _, PageData, PaginationParam, TimeParam},
    entity::users,
    finish, finish_data,
    hyuuid::HyUuid,
    viewer::users::UserViewer,
};

pub async fn get_avatar(uid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<HttpResponse> {
    let data = UserViewer::find_by_id(&gandalf.db.conn, &uid).await?;
    if let Some(data) = data {
        let avatar = data.parse_avatar()?;
        Ok(HttpResponse::Ok()
            .content_type(avatar.mime.mime_type())
            .body(avatar.data))
    } else {
        finish!(HttpResponse::NotFound().finish())
    }
}

#[derive(Debug, Validate, Deserialize)]
pub struct GetReq {
    pub text: Option<String>,

    #[serde(flatten)]
    #[validate(nested)]
    pub page: PaginationParam,
    #[serde(flatten)]
    #[validate(nested)]
    pub time: TimeParam,
}

pub async fn get_all(param: QsQuery<GetReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let mut cond = Condition::new_all()
        .add_page(param.page.clone())
        .add_time::<users::Column>(&param.time);
    if let Some(text) = &param.text {
        cond = cond.add(
            Condition::any()
                .add(text.like_expr(users::Column::Id))
                .add(text.like_expr(users::Column::Username))
                .add(text.like_expr(users::Column::Note)),
        );
    }

    let mut data = UserViewer::find(&gandalf.db.conn, cond).await?;
    for i in &mut data.0 {
        i.avatar = Some(i.avatar_url().into());
    }
    finish_data!(PageData::new(data));
}

pub async fn get(uid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let data = UserViewer::find_by_id(&gandalf.db.conn, &uid).await?;
    if data.is_none() {
        finish!(JsonResponse::not_found());
    }
    let mut data = data.unwrap();
    data.avatar = Some(data.avatar_url().into());
    finish_data!(data);
}

pub async fn get_group(uid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    #[partial_entity(groups::Model)]
    #[derive(Serialize)]
    struct Rsp {
        pub id: HyUuid,
        pub name: String,
    }
    let tx = gandalf.db.conn.begin().await?;
    if UserViewer::find_by_id(&tx, &uid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let data: Vec<Rsp> = GroupViewer::find_user_group(&tx, &uid, Condition::default(), false)
        .await?
        .0
        .into_iter()
        .map(Into::into)
        .collect();
    tx.commit().await?;
    finish_data!(data);
}

fn decode_avatar(s: &str) -> Result<Vec<u8>> {
    let avatar = utils::DataUrl::decode(s);
    if let Some(avatar) = avatar {
        // 1MB
        if avatar.data.len() > 1024 * 1024 {
            bail!("File too large");
        }
        if !["image/png", "image/jpeg", "image/webp"].contains(&avatar.mime.mime_type()) {
            bail!("File mime is invalid");
        }
        Ok(avatar.data)
    } else {
        bail!("Invalid avatar")
    }
}

#[derive(Debug, Validate, Deserialize)]
pub struct PutReq {
    #[validate(length(min = 1, max = 32))]
    pub username: Option<String>,
    #[validate(length(min = 1))]
    pub password: Option<String>,
    pub avatar: Option<String>,
    #[validate(custom(function = "unique_validator"))]
    pub group: Option<Vec<HyUuid>>,
    #[validate(length(max = 256))]
    pub email: Option<String>,
    #[validate(length(max = 32))]
    pub phone: Option<String>,
    #[validate(length(max = 256))]
    pub address: Option<String>,
    #[validate(length(max = 64))]
    pub full_name: Option<String>,
    #[validate(length(max = 256))]
    pub note: Option<String>,
}

pub async fn put(
    uid: Path<HyUuid>,
    param: Json<PutReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if let Some(user) = UserViewer::find_by_id(&tx, &uid).await? {
        if let Some(name) = &param.username
            && let Some(x) = UserViewer::find_by_name(&tx, name).await?
            && x.id != user.id
        {
            finish_err!(GandalfResponse::UserNameExists);
        }
        if let Some(group) = &param.group {
            for i in group {
                if GroupViewer::find_by_id(&tx, i).await?.is_none() {
                    finish_err!(GandalfResponse::GroupNotExists);
                }
            }
        }
        let avatar = if let Some(x) = &param.avatar {
            if x.is_empty() {
                Some(None)
            } else {
                Some(Some(decode_avatar(x)?))
            }
        } else {
            None
        };

        UserViewer::update(
            &tx,
            &user.id,
            param.username.as_deref(),
            param.password.as_deref(),
            UserUpdate {
                avatar: avatar.as_ref().map(|x| x.as_deref()),
                email: param
                    .email
                    .as_ref()
                    .map(|x| if x.is_empty() { None } else { Some(x.as_str()) }),
                phone: param
                    .phone
                    .as_ref()
                    .map(|x| if x.is_empty() { None } else { Some(x.as_str()) }),
                address: param
                    .address
                    .as_ref()
                    .map(|x| if x.is_empty() { None } else { Some(x.as_str()) }),
                full_name: param
                    .full_name
                    .as_ref()
                    .map(|x| if x.is_empty() { None } else { Some(x.as_str()) }),
                note: param
                    .note
                    .as_ref()
                    .map(|x| if x.is_empty() { None } else { Some(x.as_str()) }),
            },
        )
        .await?;

        if let Some(gid) = &param.group {
            GroupViewer::unlink(&tx, &[*uid], &[]).await?;
            GroupViewer::link(&tx, &[*uid], gid).await?;
        }
    } else {
        finish!(JsonResponse::not_found());
    }
    tx.commit().await?;

    info!(
        success = true,
        uid = %uid,
        "Put user",
    );
    finish_ok!();
}

#[derive(Debug, Validate, Deserialize)]
pub struct AddReq {
    #[validate(length(min = 1, max = 32))]
    pub username: String,
    #[validate(length(min = 1))]
    pub password: String,
    pub avatar: Option<String>,
    #[validate(custom(function = "unique_validator"))]
    pub group: Option<Vec<HyUuid>>,
    #[validate(length(max = 256))]
    pub email: Option<String>,
    #[validate(length(max = 32))]
    pub phone: Option<String>,
    #[validate(length(max = 256))]
    pub address: Option<String>,
    #[validate(length(max = 64))]
    pub full_name: Option<String>,
    #[validate(length(max = 256))]
    pub note: Option<String>,
}

pub async fn add(param: Json<AddReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let avatar = match &param.avatar {
        Some(x) => {
            if x.is_empty() {
                None
            } else {
                Some(decode_avatar(x)?)
            }
        }
        None => None,
    };
    let tx = gandalf.db.conn.begin().await?;
    if UserViewer::find_by_name(&tx, &param.username)
        .await?
        .is_some()
    {
        finish_err!(GandalfResponse::UserNameExists);
    }
    if let Some(group) = &param.group {
        for i in group {
            if GroupViewer::find_by_id(&tx, i).await?.is_none() {
                finish_err!(GandalfResponse::GroupNotExists);
            }
        }
    }

    let user = UserViewer::create(
        &tx,
        &param.username,
        &param.password,
        UserInit {
            avatar: avatar.as_deref(),
            email: param.email.as_deref(),
            phone: param.phone.as_deref(),
            address: param.address.as_deref(),
            full_name: param.full_name.as_deref(),
            note: param.note.as_deref(),
        },
    )
    .await?;
    if let Some(group) = &param.group
        && !group.is_empty()
    {
        GroupViewer::link(&tx, &[user.id], group).await?;
    }
    tx.commit().await?;
    info!(
        success = true,
        uid = %user.id,
        "Add user",
    );
    finish_data!(user.id);
}

#[derive(Debug, Validate, Deserialize)]
pub struct GetHistoryReq {
    pub ip: Option<String>,

    pub time_sort: Option<SortType>,
    #[validate(range(min = 0))]
    pub time_start: Option<i64>,
    #[validate(range(min = 0))]
    pub time_end: Option<i64>,

    #[serde(flatten)]
    #[validate(nested)]
    pub page: PaginationParam,
}

pub async fn get_histories(
    uid: Path<HyUuid>,
    param: QsQuery<GetHistoryReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    #[derive(Serialize)]
    struct Rsp {
        id: HyUuid,
        ip: String,
        cid: Option<HyUuid>,
        #[serde(skip_serializing_if = "Option::is_none")]
        user_agent: Option<String>,
        time: i64,
    }
    let tx = gandalf.db.conn.begin().await?;
    if UserViewer::find_by_id(&tx, &uid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }

    let mut cond = Condition::new(Condition::all()).add_page(param.page.clone());
    cond = cond.add_option(
        param
            .time_start
            .map(|x| user_histories::Column::CreatedAt.gte(x)),
    );
    cond = cond.add_option(
        param
            .time_end
            .map(|x| user_histories::Column::CreatedAt.lte(x)),
    );
    if let Some(x) = param.time_sort {
        cond = cond.add_sort(
            user_histories::Column::CreatedAt.into_simple_expr(),
            x.into(),
        );
    };
    if let Some(ip) = &param.ip {
        cond = cond.add(ip.like_expr(user_histories::Column::Ip));
    }
    let (data, cnt) = UserViewer::find_history_by_id(&tx, &uid, cond).await?;
    let data: Vec<_> = data
        .into_iter()
        .map(|x| Rsp {
            id: x.id,
            ip: x.ip,
            cid: x.cid,
            user_agent: x.user_agent,
            time: x.created_at,
        })
        .collect();
    tx.commit().await?;
    finish_data!(PageData::new((data, cnt)));
}

pub async fn delete_batch(param: Json<IDsReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let rows = UserViewer::delete(&gandalf.db.conn, &param.id).await?;
    if rows != 0 {
        info!(success = true, uid = ?param.id, "Delete users");
    }
    finish_data!(rows);
}

pub async fn delete(uid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if UserViewer::find_by_id(&tx, &uid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let rows = UserViewer::delete(&tx, &[*uid]).await?;
    tx.commit().await?;
    info!(success = true, uid = %uid, "Delete user");
    finish_data!(rows);
}
