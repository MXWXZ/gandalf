use actix_cloud::{
    actix_web::web::{Data, Path},
    response::{JsonResponse, RspResult},
    tracing::info,
};
use actix_web_validator::{Json, QsQuery};
use sea_orm::{ColumnTrait as _, TransactionTrait as _};
use serde::Deserialize;
use validator::Validate;

use crate::{
    GandalfResponse,
    api::{
        Condition, Gandalf, IDsReq, IntoExpr as _, OptionIDsReq, PageData, PaginationParam,
        TimeParam,
    },
    entity::{groups, users},
    finish, finish_data, finish_err, finish_ok,
    hyuuid::{HyUuid, uuids2strings},
    viewer::{groups::GroupViewer, users::UserViewer},
};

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
        .add_time::<groups::Column>(&param.time);
    if let Some(text) = &param.text {
        cond = cond.add(
            Condition::any()
                .add(text.like_expr(groups::Column::Id))
                .add(text.like_expr(groups::Column::Name))
                .add(text.like_expr(groups::Column::Note)),
        );
    }

    let data = GroupViewer::find(&gandalf.db.conn, cond).await?;
    finish_data!(PageData::new(data));
}

#[derive(Debug, Validate, Deserialize)]
pub struct GetUserReq {
    pub text: Option<String>,
    pub reverse: Option<bool>,

    #[serde(flatten)]
    #[validate(nested)]
    pub page: PaginationParam,
    #[serde(flatten)]
    #[validate(nested)]
    pub time: TimeParam,
}

pub async fn get_user(
    gid: Path<HyUuid>,
    param: QsQuery<GetUserReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if GroupViewer::find_by_id(&tx, &gid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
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
    let data =
        GroupViewer::find_group_user(&tx, &gid, cond, param.reverse.unwrap_or_default()).await?;
    tx.commit().await?;
    finish_data!(PageData::new(data));
}

#[derive(Debug, Validate, Deserialize)]
pub struct AddReq {
    #[validate(length(min = 1, max = 32))]
    pub name: String,
    #[validate(length(max = 256))]
    pub note: Option<String>,
}

pub async fn add(param: Json<AddReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if GroupViewer::find_by_name(&tx, &param.name).await?.is_some() {
        finish_err!(GandalfResponse::GroupNameExists);
    }
    let group = GroupViewer::create(&tx, &param.name, param.note.as_deref()).await?;
    tx.commit().await?;
    info!(
        success = true,
        gid = %group.id,
        "Add group"
    );
    finish_data!(group.id);
}

#[derive(Debug, Validate, Deserialize)]
pub struct PutReq {
    #[validate(length(min = 1, max = 32))]
    pub name: Option<String>,
    #[validate(length(max = 256))]
    pub note: Option<String>,
}

pub async fn put(
    gid: Path<HyUuid>,
    param: Json<PutReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if let Some(group) = GroupViewer::find_by_id(&tx, &gid).await? {
        if let Some(name) = &param.name
            && let Some(x) = GroupViewer::find_by_name(&tx, name).await?
            && x.id != group.id
        {
            finish_err!(GandalfResponse::GroupNameExists);
        }
        let note = match param.note.as_deref() {
            Some(n) => {
                if n.is_empty() {
                    Some(None)
                } else {
                    Some(Some(n))
                }
            }
            None => None,
        };
        GroupViewer::update(&tx, &group.id, param.name.as_deref(), note).await?;
    } else {
        finish!(JsonResponse::not_found());
    }
    tx.commit().await?;
    info!(
        success = true,
        gid = %gid,
        "Put group",
    );
    finish_ok!();
}

pub async fn delete_batch(param: Json<IDsReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let rows = GroupViewer::delete(&gandalf.db.conn, &param.id).await?;
    if rows != 0 {
        info!(
            success = true,
            gid = ?param.id,
            "Delete groups",
        );
    }
    finish_data!(rows);
}

pub async fn delete(gid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if GroupViewer::find_by_id(&tx, &gid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let rows = GroupViewer::delete(&tx, &[*gid]).await?;
    tx.commit().await?;
    info!(
        success = true,
        gid = %gid,
        "Delete group",
    );
    finish_data!(rows);
}

pub async fn add_user(
    gid: Path<HyUuid>,
    param: Json<IDsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if GroupViewer::find_by_id(&tx, &gid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let cnt = UserViewer::count(
        &tx,
        Condition::new(Condition::all().add(users::Column::Id.is_in(uuids2strings(&param.id)))),
    )
    .await?;
    if cnt != param.id.len() as u64 {
        finish_err!(GandalfResponse::UserNotExists);
    }

    let uid: Vec<HyUuid> = GroupViewer::find_group_user(&tx, &gid, Condition::default(), false)
        .await?
        .0
        .into_iter()
        .map(|x| x.id)
        .collect();
    let uid: Vec<HyUuid> = param
        .id
        .iter()
        .filter(|x| !uid.contains(x))
        .map(ToOwned::to_owned)
        .collect();
    if !uid.is_empty() {
        GroupViewer::link(&tx, &uid, &[*gid]).await?;
    }
    tx.commit().await?;
    if !uid.is_empty() {
        info!(
            success = true,
            gid = %gid,
            uid = ?uid,
            "Add group users",
        );
    }
    finish_ok!();
}

pub async fn delete_user(
    gid: Path<HyUuid>,
    param: Json<OptionIDsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if GroupViewer::find_by_id(&tx, &gid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let rows = GroupViewer::unlink(&tx, param.id.as_deref().unwrap_or_default(), &[*gid]).await?;
    tx.commit().await?;
    if rows != 0 {
        info!(
            success = true,
            gid = %gid,
            uid = ?param.id,
            "Delete group users",
        );
    }
    finish_data!(rows);
}
