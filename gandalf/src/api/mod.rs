use std::{
    cmp,
    future::{Ready, ready},
    hash::Hash,
    net::SocketAddr,
    rc::Rc,
    sync::Arc,
};

use actix_cloud::{
    actix_web::{
        self, FromRequest, HttpMessage as _, HttpRequest,
        body::MessageBody,
        dev::{Payload, ServiceRequest, ServiceResponse},
        http::{StatusCode, header::CONTENT_TYPE},
        middleware::Next,
        mime::APPLICATION_JSON,
        web::{Data, delete, get, post, put},
    },
    async_trait,
    request::Extension,
    router::{Checker, Router},
    tracing::{Span, error, field, info, info_span},
    tracing_actix_web::{DefaultRootSpanBuilder, RequestId, RootSpanBuilder},
    utils,
};
use anyhow::{Result, anyhow};
use chrono::Utc;
use derivative::Derivative;
use enum_as_inner::EnumAsInner;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use rsa::{
    RsaPrivateKey,
    pkcs1::{DecodeRsaPrivateKey, EncodeRsaPublicKey},
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, FromQueryResult, IntoSimpleExpr, Order,
    PaginatorTrait as _, QueryFilter as _, QueryOrder as _, Select,
    sea_query::{ConditionExpression, LikeExpr, SimpleExpr},
};
use serde::{Deserialize, Serialize};
use serde_inline_default::serde_inline_default;
use serde_repr::{Deserialize_repr, Serialize_repr};
use serde_with::{DisplayFromStr, serde_as};
use validator::{Validate, ValidationError};

use crate::{
    Cli, config::Config, db::DBInfo, entity::DefaultColumnTrait, hyuuid::HyUuid,
    utils::StringUtil as _,
};

mod auth;
mod client;
mod group;
mod oidc;
mod setting;
mod user;

pub const TRACE_HEADER: &str = "x-trace-id";
const AUTH_HEADER: &str = "Authorization";
const TOKEN_COOKIE: &str = "TOKEN";

#[macro_export]
macro_rules! finish {
    ($rsp:expr) => {
        return Ok($rsp)
    };
}

#[macro_export]
macro_rules! finish_ok {
    () => {
        $crate::finish!(actix_cloud::response::JsonResponse::new(
            $crate::GandalfResponse::Success
        ))
    };
}

#[macro_export]
macro_rules! finish_data {
    ($rsp:expr) => {
        $crate::finish!(
            actix_cloud::response::JsonResponse::new($crate::GandalfResponse::Success).json($rsp)
        )
    };
}

#[macro_export]
macro_rules! finish_err {
    ($rsp:path) => {
        $crate::finish!(actix_cloud::response::JsonResponse::new($rsp))
    };
}

pub struct Gandalf {
    pub config: Config,
    pub cli: Cli,
    pub db: DBInfo,
}

pub struct RealIP(pub SocketAddr);

fn get_real_ip(req: &ServiceRequest) -> SocketAddr {
    let gandalf = req.app_data::<Data<Gandalf>>().unwrap();
    let mut ip = req.peer_addr().unwrap();
    if gandalf.config.proxy.enable {
        let port = if let Some(port_header) = &gandalf.config.proxy.port_header {
            req.headers()
                .get(port_header)
                .map(|x| x.to_str().unwrap().parse::<u16>().unwrap())
                .unwrap()
        } else {
            0
        };

        ip = req
            .headers()
            .get(&gandalf.config.proxy.ip_header)
            .map(|x| format!("{}:{}", x.to_str().unwrap(), port))
            .unwrap()
            .parse()
            .unwrap();
    }
    req.extensions_mut().insert(RealIP(ip));
    ip
}

/// Eat additional logs to user.
pub async fn error_middleware(
    gandalf: Data<Gandalf>,
    req: ServiceRequest,
    next: Next<impl MessageBody + 'static>,
) -> Result<ServiceResponse<impl MessageBody>, actix_web::Error> {
    let start_time = Utc::now();
    match next.call(req).await {
        Ok(rsp) => {
            let process_time = (Utc::now() - start_time).num_milliseconds();
            if let Some(error) = rsp.response().error() {
                error!(
                    code = rsp.status().as_u16(),
                    process_time,
                    error = %error.as_response_error(),
                    _ignore = !rsp.status().is_server_error(),
                    "HTTP Request"
                );
            } else {
                info!(code = rsp.status().as_u16(), process_time, "HTTP Request");
            }

            let (req, rsp) = rsp.into_parts();
            if !gandalf.cli.verbose
                && (rsp.status().is_client_error() || rsp.status().is_server_error())
                && rsp
                    .headers()
                    .get(CONTENT_TYPE)
                    .is_none_or(|x| x.to_str().unwrap_or_default() != APPLICATION_JSON)
            {
                Ok(ServiceResponse::new(req, rsp.drop_body()).map_into_left_body())
            } else {
                Ok(ServiceResponse::new(req, rsp).map_into_right_body())
            }
        }
        Err(e) => {
            let rsp = e.error_response();
            let process_time = (Utc::now() - start_time).num_milliseconds();
            error!(
                code = rsp.status().as_u16(),
                process_time,
                error = %e,
                _ignore = !rsp.status().is_server_error(),
                "HTTP Request"
            );

            let body = if !gandalf.cli.verbose {
                String::new()
            } else {
                e.to_string()
            };
            Err(match rsp.status() {
                StatusCode::BAD_REQUEST => actix_web::error::ErrorBadRequest(body),
                StatusCode::FORBIDDEN => actix_web::error::ErrorForbidden(body),
                StatusCode::NOT_FOUND => actix_web::error::ErrorNotFound(body),
                StatusCode::INTERNAL_SERVER_ERROR => {
                    actix_web::error::ErrorInternalServerError(body)
                }
                _ => e,
            })
        }
    }
}

pub struct TracingMiddleware;

impl RootSpanBuilder for TracingMiddleware {
    fn on_request_start(request: &ServiceRequest) -> Span {
        let trace_id = request.extensions().get::<RequestId>().unwrap().to_string();
        let user_agent = request
            .headers()
            .get("User-Agent")
            .map_or("", |h| h.to_str().unwrap_or(""))
            .to_owned();
        let method = request.method().to_string();
        let path = request
            .uri()
            .path_and_query()
            .map(ToString::to_string)
            .unwrap_or_default();
        info_span!(
            "HTTP request",
            trace_id,
            ip = %get_real_ip(request),
            method,
            path,
            user_agent,
            uid = field::Empty,
        )
    }

    fn on_request_end<B: MessageBody>(
        span: Span,
        outcome: &Result<ServiceResponse<B>, actix_web::Error>,
    ) {
        DefaultRootSpanBuilder::on_request_end(span, outcome);
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, EnumAsInner, Debug)]
enum SortType {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

impl From<SortType> for Order {
    fn from(val: SortType) -> Self {
        match val {
            SortType::Asc => Self::Asc,
            SortType::Desc => Self::Desc,
        }
    }
}

#[derive(Serialize, Debug)]
struct PageData<T> {
    total: u64,
    data: Vec<T>,
}

impl<T> PageData<T> {
    fn new(data: (Vec<T>, u64)) -> Self {
        Self {
            total: data.1,
            data: data.0,
        }
    }
}

#[serde_as]
#[serde_inline_default]
#[derive(Derivative, Deserialize, Validate, Clone, Debug)]
#[derivative(Default(new = "true"))]
pub struct PaginationParam {
    #[validate(range(min = 1))]
    #[serde_inline_default(1)]
    #[derivative(Default(value = "1"))]
    #[serde_as(as = "DisplayFromStr")]
    pub page: u64,

    #[validate(range(min = 1, max = 100))]
    #[serde_inline_default(10)]
    #[derivative(Default(value = "10"))]
    #[serde_as(as = "DisplayFromStr")]
    pub size: u64,
}

impl PaginationParam {
    pub fn left(&self) -> u64 {
        self.page.saturating_sub(1).saturating_mul(self.size)
    }

    // pub fn right(&self) -> u64 {
    //     self.page.saturating_mul(self.size)
    // }

    fn round(p: u64) -> usize {
        cmp::min(p, usize::MAX as u64) as usize
    }

    fn split<T>(&self, data: Vec<T>) -> PageData<T> {
        let cnt = data.len();
        PageData::new((
            data.into_iter()
                .skip(Self::round(self.left()))
                .take(Self::round(self.size))
                .collect(),
            cnt as u64,
        ))
    }
}

#[async_trait]
pub trait SelectPage<E, C>
where
    E: EntityTrait,
    C: ConnectionTrait,
{
    async fn select_page(self, db: &C, p: Option<PaginationParam>) -> Result<(Vec<E::Model>, u64)>;
}

#[async_trait]
impl<M, E, C> SelectPage<E, C> for Select<E>
where
    E: EntityTrait<Model = M>,
    M: FromQueryResult + Sized + Send + Sync,
    C: ConnectionTrait,
{
    async fn select_page(self, db: &C, p: Option<PaginationParam>) -> Result<(Vec<E::Model>, u64)> {
        if let Some(page) = p {
            let q = self.paginate(db, page.size);
            Ok((q.fetch_page(page.page - 1).await?, q.num_items().await?))
        } else {
            let res = self.all(db).await?;
            let cnt = res.len() as u64;
            Ok((res, cnt))
        }
    }
}

pub trait IntoExpr {
    fn like_expr<T>(&self, col: T) -> SimpleExpr
    where
        T: ColumnTrait;
}

impl IntoExpr for &String {
    fn like_expr<T>(&self, col: T) -> SimpleExpr
    where
        T: ColumnTrait,
    {
        sea_orm::prelude::Expr::col((col.entity_name(), col))
            .like(LikeExpr::new(format!("%{}%", self.like_escape())).escape('\\'))
    }
}

pub struct Condition {
    pub page: Option<PaginationParam>,
    pub cond: sea_orm::Condition,
    pub order: Vec<(SimpleExpr, Order)>,
}

impl Default for Condition {
    fn default() -> Self {
        Self {
            cond: sea_orm::Condition::all(),
            page: None,
            order: Vec::new(),
        }
    }
}

impl From<sea_orm::Condition> for Condition {
    fn from(cond: sea_orm::Condition) -> Self {
        Self::new(cond)
    }
}

impl Condition {
    pub fn new(cond: sea_orm::Condition) -> Self {
        Self {
            cond,
            page: None,
            order: Vec::new(),
        }
    }

    pub fn new_all() -> Self {
        Self::new(Self::all())
    }

    // pub fn new_any() -> Self {
    //     Self::new(Self::any())
    // }

    pub fn add_sort(mut self, col: SimpleExpr, sort: Order) -> Self {
        self.order.push((col, sort));
        self
    }

    pub const fn add_page(mut self, page: PaginationParam) -> Self {
        self.page = Some(page);
        self
    }

    pub fn any() -> sea_orm::Condition {
        sea_orm::Condition::any()
    }

    pub fn all() -> sea_orm::Condition {
        sea_orm::Condition::all()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add<C>(mut self, condition: C) -> Self
    where
        C: Into<ConditionExpression>,
    {
        self.cond = self.cond.add(condition);
        self
    }

    pub fn add_option<C>(mut self, condition: Option<C>) -> Self
    where
        C: Into<ConditionExpression>,
    {
        self.cond = self.cond.add_option(condition);
        self
    }

    pub fn build<E>(self, mut q: Select<E>) -> (Select<E>, Option<PaginationParam>)
    where
        E: EntityTrait,
    {
        for i in self.order {
            q = q.order_by(i.0, i.1);
        }
        (q.filter(self.cond), self.page)
    }

    pub async fn select_page<M, E, C>(self, q: Select<E>, db: &C) -> Result<(Vec<E::Model>, u64)>
    where
        E: EntityTrait<Model = M>,
        M: FromQueryResult + Sized + Send + Sync,
        C: ConnectionTrait,
    {
        let (q, page) = self.build(q);
        q.select_page(db, page).await
    }

    fn add_time<T>(mut self, p: &TimeParam) -> Self
    where
        T: DefaultColumnTrait,
    {
        self = self.add_option(p.created_start.map(|x| T::get_created_at().gte(x)));
        self = self.add_option(p.created_end.map(|x| T::get_created_at().lte(x)));
        self = self.add_option(p.updated_start.map(|x| T::get_updated_at().gte(x)));
        self = self.add_option(p.updated_end.map(|x| T::get_updated_at().lte(x)));
        if let Some(x) = p.created_sort {
            self = self.add_sort(T::get_created_at().into_simple_expr(), x.into());
        }
        if let Some(x) = p.updated_sort {
            self = self.add_sort(T::get_updated_at().into_simple_expr(), x.into());
        }
        self
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Request {
    claims: Option<Claims>,
    extension: Arc<Extension>,
}

// impl Request {
//     fn trace_id(&self) -> HyUuid {
//         HyUuid::parse(&self.extension.trace_id).unwrap()
//     }
// }

impl FromRequest for Request {
    type Error = actix_web::Error;
    type Future = Ready<Result<Request, actix_web::Error>>;

    #[inline]
    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        ready(
            req.extensions_mut()
                .remove::<Self>()
                .ok_or(actix_web::error::ErrorBadGateway(anyhow!(
                    "Request is not parsed"
                ))),
        )
    }
}

/// # Errors
/// Will return `Err` when `x` has duplicate items.
fn unique_validator<T: Eq + Hash>(x: &Vec<T>) -> Result<(), ValidationError> {
    if utils::is_unique(x) {
        Ok(())
    } else {
        Err(ValidationError::new("not unique"))
    }
}

#[derive(Debug, Validate, Deserialize)]
struct IDsReq {
    #[validate(custom(function = "unique_validator"))]
    id: Vec<HyUuid>,
}

#[derive(Debug, Validate, Deserialize)]
struct OptionIDsReq {
    #[validate(custom(function = "unique_validator"))]
    id: Option<Vec<HyUuid>>,
}

#[serde_as]
#[derive(Debug, Deserialize, Validate)]
struct TimeParam {
    created_sort: Option<SortType>,
    #[validate(range(min = 0))]
    #[serde_as(as = "Option<DisplayFromStr>")]
    created_start: Option<i64>,
    #[validate(range(min = 0))]
    #[serde_as(as = "Option<DisplayFromStr>")]
    created_end: Option<i64>,

    updated_sort: Option<SortType>,
    #[validate(range(min = 0))]
    #[serde_as(as = "Option<DisplayFromStr>")]
    updated_start: Option<i64>,
    #[validate(range(min = 0))]
    #[serde_as(as = "Option<DisplayFromStr>")]
    updated_end: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Claims {
    id: HyUuid,
    name: String,
    level: UserLevel,
    iss: String,
    iat: i64,
    exp: i64,
}

#[derive(Debug, Serialize_repr, Deserialize_repr, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
#[repr(i32)]
enum UserLevel {
    Guest = 0,
    User = 1 << 2,
    Admin = 1 << 4,
}

struct AuthChecker {
    level: UserLevel,
}

impl AuthChecker {
    fn new(level: UserLevel) -> Self {
        Self { level }
    }

    async fn check_token(req: &mut ServiceRequest) -> Result<UserLevel> {
        let gandalf = req.app_data::<Data<Gandalf>>().unwrap();
        let token = req.headers().get(AUTH_HEADER);
        let span = Span::current();
        let mut req_ext = Request {
            claims: None,
            extension: req.extensions().get::<Arc<Extension>>().unwrap().to_owned(),
        };
        let mut uid = None;
        if let Some(token) = token
            && let Some(token) = token.to_str()?.strip_prefix("Bearer ")
            && let Ok(claims) =
                parse_claims(&gandalf.config.base_url, token, &gandalf.db.login_token.key)
        {
            uid = Some(claims.id.to_string());
            req_ext.claims = Some(claims);
        }
        let ret = req_ext
            .claims
            .as_ref()
            .map_or(UserLevel::Guest, |x| x.level);
        req.extensions_mut().insert(req_ext);
        span.record("uid", uid);
        Ok(ret)
    }
}

#[async_trait(?Send)]
impl Checker for AuthChecker {
    async fn check(&self, req: &mut ServiceRequest) -> Result<bool> {
        let level = Self::check_token(req).await?;
        if self.level <= level {
            return Ok(true);
        }
        return Ok(false);
    }
}

fn parse_claims(iss: &str, token: &str, secret: &[u8]) -> Result<Claims> {
    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_required_spec_claims(&["exp", "iss"]);
    validation.set_issuer(&[iss]);
    decode::<Claims>(
        token,
        &DecodingKey::from_rsa_der(
            RsaPrivateKey::from_pkcs1_der(secret)?
                .to_public_key()
                .to_pkcs1_der()?
                .as_bytes(),
        ),
        &validation,
    )
    .map(|x| x.claims)
    .map_err(Into::into)
}

pub fn new_api() -> Vec<Router> {
    let guest: Option<Rc<dyn Checker>> = Some(Rc::new(AuthChecker::new(UserLevel::Guest)));
    let user: Option<Rc<dyn Checker>> = Some(Rc::new(AuthChecker::new(UserLevel::User)));
    let admin: Option<Rc<dyn Checker>> = Some(Rc::new(AuthChecker::new(UserLevel::Admin)));
    vec![
        Router {
            path: String::from("/authorize"),
            route: get().to(oidc::authorize_get),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/authorize"),
            route: post().to(oidc::authorize_post),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/token"),
            route: post().to(oidc::token),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/user_info"),
            route: get().to(oidc::user_info),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/user_info"),
            route: post().to(oidc::user_info),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/signin"),
            route: post().to(auth::signin),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/signout"),
            route: post().to(auth::signout),
            checker: user.clone(),
        },
        Router {
            path: String::from("/settings/public"),
            route: get().to(setting::get_public_setting),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/users"),
            route: get().to(user::get_all),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users"),
            route: post().to(user::add),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users"),
            route: delete().to(user::delete_batch),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users/{uid}"),
            route: delete().to(user::delete),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users/{uid}"),
            route: get().to(user::get),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users/{uid}"),
            route: put().to(user::put),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users/{uid}/groups"),
            route: get().to(user::get_group),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users/{uid}/histories"),
            route: get().to(user::get_histories),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/users/{uid}/avatar"),
            route: get().to(user::get_avatar),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/groups"),
            route: get().to(group::get_all),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups"),
            route: post().to(group::add),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups"),
            route: delete().to(group::delete_batch),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups/{gid}"),
            route: put().to(group::put),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups/{gid}"),
            route: delete().to(group::delete),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups/{gid}/users"),
            route: get().to(group::get_user),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups/{gid}/users"),
            route: post().to(group::add_user),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/groups/{gid}/users"),
            route: delete().to(group::delete_user),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients"),
            route: get().to(client::get_all),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients"),
            route: post().to(client::add),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients"),
            route: delete().to(client::delete_batch),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}"),
            route: get().to(client::get),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}"),
            route: put().to(client::put),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}"),
            route: delete().to(client::delete),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/users"),
            route: get().to(client::get_users),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/merged_users"),
            route: get().to(client::get_merged_users),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/users"),
            route: post().to(client::add_users),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/users"),
            route: delete().to(client::delete_users),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/groups"),
            route: get().to(client::get_groups),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/groups"),
            route: post().to(client::add_groups),
            checker: admin.clone(),
        },
        Router {
            path: String::from("/clients/{cid}/groups"),
            route: delete().to(client::delete_groups),
            checker: admin.clone(),
        },
    ]
}

pub fn new_wellknown() -> Vec<Router> {
    let guest: Option<Rc<dyn Checker>> = Some(Rc::new(AuthChecker::new(UserLevel::Guest)));
    vec![
        Router {
            path: String::from("/jwks.json"),
            route: get().to(oidc::jwks),
            checker: guest.clone(),
        },
        Router {
            path: String::from("/openid-configuration"),
            route: get().to(oidc::openid_configuration),
            checker: guest.clone(),
        },
    ]
}
