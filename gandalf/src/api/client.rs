use std::time::Duration;

use actix_cloud::{
    actix_web::web::{Data, Path},
    response::{JsonResponse, RspResult},
    tracing::info,
};
use actix_web_validator::{Json, QsQuery};
use anyhow::{Result, bail};
use reqwest::{Client, Proxy};
use sea_orm::TransactionTrait as _;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    GandalfResponse,
    api::{
        Condition, Gandalf, IDsReq, IntoExpr as _, OptionIDsReq, PageData, PaginationParam,
        TimeParam, unique_validator,
    },
    entity::{clients, groups, users},
    finish, finish_data, finish_err, finish_ok,
    hyuuid::HyUuid,
    viewer::{
        clients::{ClientInit, ClientUpdate, ClientViewer},
        groups::GroupViewer,
    },
};

pub fn create_client(gandalf: Data<Gandalf>) -> Result<Client> {
    let mut builder = Client::builder();
    if let Some(x) = &gandalf.config.client.proxy {
        let mut proxy = Proxy::all(x)?;
        if let Some(user) = &gandalf.config.client.username {
            let pass = gandalf.config.client.password.as_ref().map_or("", |v| v);
            proxy = proxy.basic_auth(user, pass);
        }
        builder = builder.proxy(proxy);
    }
    let timeout = gandalf.config.client.timeout.into();
    if timeout != 0 {
        builder = builder.timeout(Duration::from_secs(timeout));
    }
    if gandalf.config.client.ignore_cert {
        builder = builder.tls_danger_accept_invalid_certs(true);
    }
    builder.build().map_err(Into::into)
}

#[derive(Debug)]
pub(crate) struct RecaptchaOption {
    pub(crate) url: String,
    pub(crate) secret: String,
}

pub(crate) async fn verify_recaptcha(
    gandalf: Data<Gandalf>,
    response: String,
    ip: String,
    option: RecaptchaOption,
) -> Result<()> {
    #[derive(Deserialize, Serialize)]
    struct Response {
        success: bool,
        #[serde(default)]
        challenge_ts: String,
        #[serde(default)]
        hostname: String,
        #[serde(default, rename = "error-codes")]
        error_codes: Vec<String>,
    }
    let client = create_client(gandalf)?;
    let req = client
        .post(option.url + "/recaptcha/api/siteverify")
        .form(&[
            ("secret", option.secret),
            ("remoteip", ip),
            ("response", response),
        ]);
    let rsp = req.send().await?.json::<Response>().await?;
    if !rsp.error_codes.is_empty() {
        bail!("Remote error codes: {:?}", rsp.error_codes)
    }
    if !rsp.success {
        bail!("Invalid challenge solution or remote IP")
    }
    Ok(())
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
        .add_time::<clients::Column>(&param.time);
    if let Some(text) = &param.text {
        cond = cond.add(
            Condition::any()
                .add(text.like_expr(clients::Column::Id))
                .add(text.like_expr(clients::Column::Name))
                .add(text.like_expr(clients::Column::Note)),
        );
    }

    let data = ClientViewer::find(&gandalf.db.conn, cond).await?;
    finish_data!(PageData::new(data));
}

pub async fn get(cid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    match ClientViewer::find_by_id(&gandalf.db.conn, &cid).await? {
        Some(data) => finish_data!(data),
        None => finish!(JsonResponse::not_found()),
    }
}

#[derive(Debug, Validate, Deserialize)]
pub struct PutReq {
    #[validate(length(min = 1, max = 32))]
    pub name: Option<String>,
    #[validate(length(max = 256))]
    pub note: Option<String>,
    #[validate(custom(function = "unique_validator"))]
    pub redirect_uri: Option<Vec<String>>,
    #[validate(range(min = 0))]
    pub response_type: Option<i32>,
    #[validate(range(min = 0))]
    pub client_authorization: Option<i32>,
    #[validate(range(min = 1))]
    pub id_token_ttl: Option<i32>,
    #[validate(range(min = 1))]
    pub access_token_ttl: Option<i32>,
    #[validate(range(min = 1))]
    pub refresh_token_ttl: Option<i32>,
    #[validate(range(min = 1))]
    pub code_ttl: Option<i32>,
    pub secret: Option<bool>,
}

pub async fn put(
    cid: Path<HyUuid>,
    param: Json<PutReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if let Some(client) = ClientViewer::find_by_id(&tx, &cid).await? {
        if let Some(name) = &param.name
            && let Some(x) = ClientViewer::find_by_name(&tx, name).await?
            && x.id != client.id
        {
            finish_err!(GandalfResponse::ClientNameExists);
        }
        ClientViewer::update(
            &tx,
            &client.id,
            ClientUpdate {
                name: param.name.as_deref(),
                note: param.note.as_deref(),
                response_type: param.response_type,
                redirect_uri: param.redirect_uri.as_deref(),
                secret: param.secret,
                client_authorization: param.client_authorization,
                id_token_ttl: param.id_token_ttl,
                access_token_ttl: param.access_token_ttl,
                refresh_token_ttl: param.refresh_token_ttl,
                code_ttl: param.code_ttl,
            },
        )
        .await?;
    } else {
        finish!(JsonResponse::not_found());
    }
    tx.commit().await?;

    info!(
        success = true,
        cid = %cid,
        "Put client",
    );
    finish_ok!()
}

pub async fn delete_batch(param: Json<IDsReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let rows = ClientViewer::delete(&gandalf.db.conn, &param.id).await?;
    if rows != 0 {
        info!(
            success = true,
            cid = ?param.id,
            "Delete clients",
        );
    }
    finish_data!(rows);
}

pub async fn delete(cid: Path<HyUuid>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let rows = ClientViewer::delete(&tx, &[*cid]).await?;
    tx.commit().await?;
    info!(
        success = true,
        cid = %cid,
        "Delete client",
    );
    finish_data!(rows);
}

#[derive(Debug, Validate, Deserialize)]
pub struct AddReq {
    #[validate(length(min = 1, max = 32))]
    pub name: String,
    #[validate(length(max = 256))]
    pub note: Option<String>,
    #[validate(custom(function = "unique_validator"))]
    pub redirect_uri: Option<Vec<String>>,
    #[validate(range(min = 0))]
    pub response_type: Option<i32>,
    #[validate(range(min = 0))]
    pub client_authorization: Option<i32>,
    #[validate(range(min = 1))]
    pub id_token_ttl: i32,
    #[validate(range(min = 1))]
    pub access_token_ttl: i32,
    #[validate(range(min = 1))]
    pub refresh_token_ttl: i32,
    #[validate(range(min = 1))]
    pub code_ttl: i32,
}

pub async fn add(param: Json<AddReq>, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_name(&tx, &param.name)
        .await?
        .is_some()
    {
        finish_err!(GandalfResponse::ClientNameExists);
    }
    let client = ClientViewer::create(
        &tx,
        ClientInit {
            name: &param.name,
            note: param.note.as_deref(),
            response_type: param.response_type.unwrap_or(0),
            redirect_uri: param.redirect_uri.as_ref().unwrap_or(&Vec::new()),
            client_authorization: param.client_authorization.unwrap_or(0),
            id_token_ttl: param.id_token_ttl,
            access_token_ttl: param.access_token_ttl,
            refresh_token_ttl: param.refresh_token_ttl,
            code_ttl: param.code_ttl,
        },
    )
    .await?;
    tx.commit().await?;
    info!(
        success = true,
        cid = %client.id,
        "Add client"
    );
    finish_data!(client.id);
}

#[derive(Debug, Validate, Deserialize)]
pub struct GetMergedUsersReq {
    pub text: Option<String>,

    #[serde(flatten)]
    #[validate(nested)]
    pub page: PaginationParam,
}

pub async fn get_merged_users(
    cid: Path<HyUuid>,
    param: QsQuery<GetMergedUsersReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    #[derive(Serialize)]
    struct Rsp {
        #[serde(flatten)]
        pub user: users::Model,
        pub origin: Option<HyUuid>,
    }
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let mut data: Vec<Rsp> = ClientViewer::find_users(&tx, &cid, Condition::default(), false)
        .await?
        .0
        .into_iter()
        .map(|x| Rsp {
            user: x,
            origin: None,
        })
        .collect();
    let g = ClientViewer::find_groups(&tx, &cid, Condition::default(), false)
        .await?
        .0;
    for i in g {
        let u = GroupViewer::find_group_user(&tx, &i.id, Condition::new_all(), false).await?;
        data.extend(u.0.into_iter().map(|x| Rsp {
            user: x,
            origin: Some(i.id),
        }));
    }
    data.dedup_by_key(|x| x.user.id);
    if let Some(text) = &param.text {
        data.retain(|x| {
            x.user.id.to_string().contains(text)
                || x.user.username.contains(text)
                || x.user.note.as_ref().is_some_and(|x| x.contains(text))
        });
    }
    for i in &mut data {
        i.user.avatar = Some(i.user.avatar_url().into());
    }
    tx.commit().await?;
    finish_data!(param.page.split(data));
}

#[derive(Debug, Validate, Deserialize)]
pub struct GetUserGroupsReq {
    pub text: Option<String>,
    pub reverse: Option<bool>,

    #[serde(flatten)]
    #[validate(nested)]
    pub page: PaginationParam,
    #[serde(flatten)]
    #[validate(nested)]
    pub time: TimeParam,
}

pub async fn get_users(
    cid: Path<HyUuid>,
    param: QsQuery<GetUserGroupsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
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
    let mut data =
        ClientViewer::find_users(&tx, &cid, cond, param.reverse.unwrap_or_default()).await?;
    tx.commit().await?;
    for i in &mut data.0 {
        i.avatar = Some(i.avatar_url().into());
    }
    finish_data!(PageData::new(data));
}

pub async fn get_groups(
    cid: Path<HyUuid>,
    param: QsQuery<GetUserGroupsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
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
    let data =
        ClientViewer::find_groups(&tx, &cid, cond, param.reverse.unwrap_or_default()).await?;
    tx.commit().await?;
    finish_data!(PageData::new(data));
}

pub async fn add_users(
    cid: Path<HyUuid>,
    param: Json<IDsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    ClientViewer::create_users(&tx, &[*cid], &param.id).await?;
    tx.commit().await?;
    info!(
        success = true,
        cid = %cid,
        uid = ?param.id,
        "Add client users",
    );
    finish_ok!()
}

pub async fn add_groups(
    cid: Path<HyUuid>,
    param: Json<IDsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    ClientViewer::create_groups(&tx, &[*cid], &param.id).await?;
    tx.commit().await?;
    info!(
        success = true,
        cid = %cid,
        gid = ?param.id,
        "Add client groups",
    );
    finish_ok!()
}

pub async fn delete_users(
    cid: Path<HyUuid>,
    param: Json<OptionIDsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let rows = ClientViewer::delete_users(&tx, &cid, param.id.as_deref()).await?;
    tx.commit().await?;
    if rows != 0 {
        info!(
            success = true,
            cid = %cid,
            gid = ?param.id,
            "Delete client users",
        );
    }
    finish_data!(rows);
}

pub async fn delete_groups(
    cid: Path<HyUuid>,
    param: Json<OptionIDsReq>,
    gandalf: Data<Gandalf>,
) -> RspResult<JsonResponse> {
    let tx = gandalf.db.conn.begin().await?;
    if ClientViewer::find_by_id(&tx, &cid).await?.is_none() {
        finish!(JsonResponse::not_found());
    }
    let rows = ClientViewer::delete_groups(&tx, &cid, param.id.as_deref()).await?;
    tx.commit().await?;
    if rows != 0 {
        info!(
            success = true,
            cid = %cid,
            gid = ?param.id,
            "Delete client groups",
        );
    }
    finish_data!(rows);
}
