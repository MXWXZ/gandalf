use std::{
    fmt::{self, Display},
    time,
};

use actix_cloud::{
    actix_web::{
        self, FromRequest, HttpRequest, HttpResponse,
        http::{
            StatusCode,
            header::{
                AUTHORIZATION, CONTENT_TYPE, CacheControl, CacheDirective, LOCATION, USER_AGENT,
            },
        },
        mime::APPLICATION_JSON,
        web::{Data, Payload},
    },
    response::{JsonResponse, RspResult},
    state::GlobalState,
    tracing::{debug, info},
    utils,
};
use actix_web_validator::{Form, QsQuery};
use anyhow::Result;
use base64::{Engine as _, prelude::*};
use chrono::Utc;
use derivative::Derivative;
use gandalf_macro::EnumName;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rsa::{
    RsaPrivateKey,
    pkcs1::{DecodeRsaPrivateKey, EncodeRsaPublicKey},
    traits::PublicKeyParts,
};
use sea_orm::TransactionTrait as _;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    api::{Gandalf, Request, TOKEN_COOKIE, parse_claims},
    db::TokenKeyPair,
    entity::clients::{ClientAuthorizationType, ResponseType},
    finish,
    hyuuid::HyUuid,
    viewer::{self, clients::ClientViewer, users::UserViewer},
};

#[derive(Default, Serialize, Deserialize, Clone)]
struct Scope(Vec<String>);

impl Scope {
    fn new(s: &str) -> Self {
        Self(s.split(' ').map(ToOwned::to_owned).collect())
    }

    fn valid(&self) -> bool {
        self.0.iter().any(|x| x == "openid")
    }

    fn contains(&self, s: &str) -> bool {
        self.0.iter().any(|x| x == s)
    }

    fn is_subset(&self, other: &Self) -> bool {
        self.0.iter().all(|x| other.contains(x))
    }
}

impl Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(" "))
    }
}

#[derive(Serialize, Deserialize, Derivative)]
#[derivative(Default)]
struct Address {
    formatted: Option<String>,
    street_address: Option<String>,
    locality: Option<String>,
    region: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
}

#[derive(Serialize, Deserialize, Derivative)]
#[derivative(Default)]
struct ScopeInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    preferred_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    picture: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    email_verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone_number_verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<Address>,
}

impl ScopeInfo {
    fn filter(mut self, scope: &Scope) -> Self {
        if !scope.contains("email") {
            self.email = None;
            self.email_verified = None;
        } else {
            self.email_verified = self.email.as_ref().map(|_| true);
        }
        if !scope.contains("phone") {
            self.phone_number = None;
            self.phone_number_verified = None;
        } else {
            self.phone_number_verified = self.phone_number.as_ref().map(|_| true);
        }
        if !scope.contains("profile") {
            self.preferred_username = None;
            self.picture = None;
            self.name = None;
        }
        if !scope.contains("address") {
            self.address = None;
        }
        self
    }
}

#[derive(Serialize, Deserialize)]
struct UserInfo {
    /// Subject identifier, uid.
    sub: HyUuid,
    #[serde(flatten)]
    scope_info: ScopeInfo,
}

#[derive(Serialize, Deserialize, Derivative)]
#[derivative(Default(new = "true"))]
struct IDToken {
    /// Issuer identifier, url.
    iss: String,
    /// Subject identifier, uid.
    sub: HyUuid,
    /// Audience, client_id.
    aud: HyUuid,
    /// Expiration time.
    exp: i64,
    /// Issued time.
    iat: i64,
    /// End-User authentication time.
    auth_time: i64,
    /// Nonce.
    #[serde(skip_serializing_if = "Option::is_none")]
    nonce: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct AccessToken {
    /// Issuer identifier, url.
    iss: String,
    /// Subject identifier, uid.
    sub: HyUuid,
    /// Audience, client_id.
    aud: HyUuid,
    /// Expiration time.
    exp: i64,
    /// Issued time.
    iat: i64,
    /// Scope.
    scope: String,
}

#[derive(Debug, Clone, Derivative, Serialize, Deserialize)]
#[serde(transparent)]
#[derivative(Default(new = "true"))]
pub struct CallbackUrl(String);

impl From<&str> for CallbackUrl {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

impl From<CallbackUrl> for String {
    fn from(url: CallbackUrl) -> Self {
        url.0
    }
}

impl CallbackUrl {
    fn append_query(&self, key: &str, value: &str) -> Self {
        Self(format!(
            "{}{}{}={}",
            &self.0,
            if self.0.contains("?") { "&" } else { "?" },
            key,
            value
        ))
    }

    fn append_string(&self, s: &str) -> Self {
        let ss = s.split_once("=");
        let s = if let Some(ss) = ss {
            format!("{}={}", ss.0, ss.1)
        } else {
            s.to_owned()
        };
        Self(format!(
            "{}{}{}",
            &self.0,
            if self.0.contains("?") { "&" } else { "?" },
            s
        ))
    }
}

#[derive(thiserror::Error, Debug, EnumName)]
enum OIDCErrorBuilder {
    #[error("Invalid request")]
    InvalidRequest,
    #[error("Access denied")]
    AccessDenied,
    #[error("Unsupported response type")]
    UnsupportedResponseType,
    #[error("Invalid scope")]
    InvalidScope,
    #[error("Invalid param `redirect_uri`")]
    InvalidRedirectUri,
    #[error("Invalid grant")]
    InvalidGrant,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl OIDCErrorBuilder {
    fn build(self, cb: CallbackUrl, state: &str) -> OIDCError {
        OIDCError {
            cb,
            builder: self,
            state: state.to_owned(),
        }
    }

    fn into_response(self) -> OIDCErrorResponse {
        self.into()
    }

    fn into_http_response(self) -> Result<HttpResponse> {
        let data = serde_json::to_string(&self.into_response())?;
        Ok(HttpResponse::BadRequest()
            .insert_header((CONTENT_TYPE, APPLICATION_JSON))
            .message_body(data)
            .unwrap()
            .map_into_boxed_body())
    }
}

#[derive(Serialize, Debug, Validate, Deserialize)]
struct OIDCErrorResponse {
    error: String,
    error_description: String,
}

impl From<OIDCErrorBuilder> for OIDCErrorResponse {
    fn from(value: OIDCErrorBuilder) -> Self {
        Self {
            error: value.snake_name().to_owned(),
            error_description: value.to_string(),
        }
    }
}

#[derive(Serialize, Debug, Validate, Deserialize)]
struct OIDCErrorQuery {
    error: String,
    error_description: String,
    state: String,
}

#[derive(Debug)]
pub struct OIDCError {
    cb: CallbackUrl,
    builder: OIDCErrorBuilder,
    state: String,
}

impl OIDCError {
    fn prebuild(cb: CallbackUrl, state: &str) -> Self {
        Self {
            cb,
            builder: OIDCErrorBuilder::Other(anyhow::anyhow!("")),
            state: state.to_owned(),
        }
    }

    fn build(mut self, builder: OIDCErrorBuilder) -> Self {
        self.builder = builder;
        self
    }
}

impl<T> From<T> for OIDCError
where
    T: Into<anyhow::Error>,
{
    fn from(t: T) -> Self {
        Self {
            cb: CallbackUrl::new(),
            builder: OIDCErrorBuilder::Other(t.into()),
            state: String::new(),
        }
    }
}

impl fmt::Display for OIDCError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.builder)
    }
}

impl actix_web::ResponseError for OIDCError {
    fn status_code(&self) -> StatusCode {
        if let OIDCErrorBuilder::Other(_) = &self.builder {
            StatusCode::INTERNAL_SERVER_ERROR
        } else {
            StatusCode::FOUND
        }
    }

    fn error_response(&self) -> HttpResponse {
        if let OIDCErrorBuilder::Other(err) = &self.builder {
            HttpResponse::build(self.status_code())
                .message_body(err.to_string())
                .unwrap()
                .map_into_boxed_body()
        } else {
            let query = match serde_qs::to_string(&OIDCErrorQuery {
                error: self.builder.snake_name().to_owned(),
                error_description: self.builder.to_string(),
                state: self.state.clone(),
            }) {
                Ok(query) => query,
                Err(e) => {
                    return HttpResponse::build(StatusCode::BAD_REQUEST)
                        .message_body(e.to_string())
                        .unwrap()
                        .map_into_boxed_body();
                }
            };
            HttpResponse::build(self.status_code())
                .insert_header((LOCATION, self.cb.append_string(&query).0))
                .finish()
        }
    }
}

type OIDCResult<T> = Result<T, OIDCError>;

#[derive(Serialize, Deserialize)]
struct CodeToken {
    cid: HyUuid,
    response_type: ResponseType,
    redirect_uri: String,
    scope: Scope,
    uid: HyUuid,
    auth_time: i64,
    nonce: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct RefreshToken {
    cid: HyUuid,
    uid: HyUuid,
    scope: Scope,
    auth_time: i64,
}

#[derive(Debug, Validate, Serialize, Deserialize)]
pub struct AuthReqParam {
    pub scope: String,
    pub response_type: Option<String>,
    pub client_id: HyUuid,
    pub redirect_uri: CallbackUrl,
    pub state: String,
    pub nonce: Option<String>,
    #[validate(range(min = 0))]
    pub max_age: Option<i64>,
    // TODO: following not supported yet.
    // pub response_mode: Option<String>,
    // pub display: Option<String>,
    // pub prompt: Option<String>,
    // pub ui_locales: Option<String>,
    // pub id_token_hint: Option<String>,
    // pub login_hint: Option<String>,
    // pub acr_values: Option<String>,
}

pub async fn authorize_get(
    param: QsQuery<AuthReqParam>,
    gandalf: Data<Gandalf>,
    state: Data<GlobalState>,
    req: Request,
    r: HttpRequest,
) -> OIDCResult<JsonResponse> {
    authorize(param.0, gandalf, state, req, r).await
}

pub async fn authorize_post(
    param: Form<AuthReqParam>,
    gandalf: Data<Gandalf>,
    state: Data<GlobalState>,
    req: Request,
    r: HttpRequest,
) -> OIDCResult<JsonResponse> {
    authorize(param.0, gandalf, state, req, r).await
}

pub async fn authorize(
    param: AuthReqParam,
    gandalf: Data<Gandalf>,
    state: Data<GlobalState>,
    req: Request,
    r: HttpRequest,
) -> OIDCResult<JsonResponse> {
    let err = OIDCError::prebuild(param.redirect_uri.clone(), &param.state);
    let response_type = if let Some(x) = &param.response_type {
        x
    } else {
        debug!("Missing parameter `response_type`");
        return Err(err.build(OIDCErrorBuilder::UnsupportedResponseType));
    };
    let client = match ClientViewer::find_by_id(&gandalf.db.conn, &param.client_id)
        .await
        .map_err(|x| OIDCErrorBuilder::Other(x).build(CallbackUrl::new(), ""))?
    {
        Some(r) => r,
        None => {
            debug!(cid = %param.client_id, "Cannot find client");
            return Err(OIDCError::prebuild("/error".into(), &param.state)
                .build(OIDCErrorBuilder::AccessDenied));
        }
    };
    if !client.redirect_uri.0.contains(&param.redirect_uri.0) {
        debug!(
            redirect_uri = param.redirect_uri.0,
            client_redirect_uri = ?client.redirect_uri.0,
            "Cannot verify `redirect_uri` in the client"
        );
        return Err(OIDCError::prebuild("/error".into(), &param.state)
            .build(OIDCErrorBuilder::InvalidRedirectUri));
    }
    let response_type: ResponseType =
        AsRef::<str>::as_ref(response_type)
            .try_into()
            .map_err(|_| {
                debug!(
                    response_type = response_type,
                    "Cannot recongnize `response_type`"
                );
                OIDCErrorBuilder::UnsupportedResponseType
                    .build(param.redirect_uri.clone(), &param.state)
            })?;
    if !response_type.check(client.response_type) {
        debug!(
            response_type = response_type as i32,
            client_response_type = client.response_type,
            "Cannot verify `response_type` in the client"
        );
        return Err(err.build(OIDCErrorBuilder::UnsupportedResponseType));
    }
    let scope = Scope::new(&param.scope);
    if !scope.valid() {
        debug!(scope = %param.scope, "Cannot find `openid` in the `scope`");
        return Err(err.build(OIDCErrorBuilder::InvalidScope));
    }

    if let Some(token) = r.cookie(TOKEN_COOKIE)
        && let Ok(token) = parse_claims(
            &gandalf.config.base_url,
            token.value(),
            &gandalf.db.login_token.key,
        )
    {
        if let Some(max_age) = param.max_age
            && token.iat.saturating_add(max_age) < Utc::now().timestamp()
        {
            debug!(
                max_age = max_age,
                iat = token.iat,
                "`max_age` expired, reauthenticate the user"
            );
            finish!(JsonResponse::redirect(
                StatusCode::FOUND.into(),
                format!("/?{}", serde_qs::to_string(&param)?)
            ))
        }
        let tx = gandalf.db.conn.begin().await?;
        let user_client: Vec<_> = viewer::find_merged_client(&tx, &token.id)
            .await?
            .into_iter()
            .map(|x| x.id)
            .collect();
        if !user_client.contains(&param.client_id) {
            debug!(
                uid = %token.id,
                cid = %param.client_id, "Cannot verify user in the client"
            );
            return Err(err.build(OIDCErrorBuilder::AccessDenied));
        }
        let user_agent: Option<String> = r
            .headers()
            .get(USER_AGENT)
            .and_then(|x| x.to_str().ok())
            .map(|x| x.chars().take(512).collect());
        UserViewer::update_history(
            &tx,
            &token.id,
            Some(&param.client_id),
            &req.extension.real_ip.ip().to_string(),
            user_agent.as_deref(),
        )
        .await?;
        tx.commit().await?;
        match response_type {
            ResponseType::Code => {
                let code = utils::rand_string(32);
                state
                    .memorydb
                    .set_ex(
                        &format!("code_{code}"),
                        &serde_json::to_string(&CodeToken {
                            uid: token.id,
                            cid: param.client_id,
                            response_type,
                            scope,
                            redirect_uri: param.redirect_uri.0.clone(),
                            auth_time: token.iat,
                            nonce: param.nonce.clone(),
                        })?,
                        &time::Duration::from_secs(client.code_ttl as u64),
                    )
                    .await?;
                info!(response_type = "code",cid = %client.id, "Client authorized");
                finish!(JsonResponse::redirect(
                    StatusCode::FOUND.into(),
                    param
                        .redirect_uri
                        .append_query("state", &param.state)
                        .append_query("code", &code)
                ));
            }
            ResponseType::SelfToken => {
                info!(
                    response_type = "self_token",
                    cid = %client.id,
                    "Client authorized"
                );
                finish!(JsonResponse::redirect(
                    StatusCode::FOUND.into(),
                    param.redirect_uri.append_query("state", &param.state)
                ));
            }
        }
    } else {
        debug!("User does not signin");
        finish!(JsonResponse::redirect(
            StatusCode::FOUND.into(),
            format!("/?{}", serde_qs::to_string(&param)?)
        ))
    }
}

#[derive(Debug, Validate, Serialize, Deserialize)]
pub struct TokenReqParam {
    pub grant_type: String,
    pub code: Option<String>,
    pub redirect_uri: Option<String>,
    pub refresh_token: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub scope: Option<String>,
}

pub async fn token(
    data: Form<TokenReqParam>,
    gandalf: Data<Gandalf>,
    state: Data<GlobalState>,
    r: HttpRequest,
) -> RspResult<HttpResponse> {
    #[derive(Serialize)]
    struct Rsp {
        access_token: String,
        token_type: String,
        refresh_token: String,
        expires_in: i32,
        id_token: String,
    }
    let cid: HyUuid;
    let uid: HyUuid;
    let scope: Scope;
    let new_scope: Scope;
    let auth_time: i64;
    let nonce: Option<String>;
    if data.grant_type == "authorization_code" {
        let code = if let Some(code) = &data.code {
            code
        } else {
            debug!("Missing parameter `code`");
            finish!(OIDCErrorBuilder::InvalidRequest.into_http_response()?);
        };
        let redirect_uri = if let Some(redirect_uri) = &data.redirect_uri {
            redirect_uri
        } else {
            debug!("Missing parameter `redirect_uri`");
            finish!(OIDCErrorBuilder::InvalidRequest.into_http_response()?);
        };
        let c: CodeToken = if let Some(x) = state.memorydb.get_del(&format!("code_{code}")).await? {
            serde_json::from_str(&x)?
        } else {
            debug!("Cannot find authorization code");
            finish!(OIDCErrorBuilder::InvalidGrant.into_http_response()?);
        };
        if c.redirect_uri != *redirect_uri {
            debug!(
                redirect_uri = redirect_uri,
                client_redirect_uri = c.redirect_uri,
                "Cannot verify `redirect_uri` in the token"
            );
            finish!(OIDCErrorBuilder::InvalidRedirectUri.into_http_response()?);
        }
        if c.response_type != ResponseType::Code {
            debug!(
                response_type = c.response_type as i32,
                "Cannot verify `response_type` in the token"
            );
            finish!(OIDCErrorBuilder::UnsupportedResponseType.into_http_response()?);
        }
        cid = c.cid;
        uid = c.uid;
        scope = c.scope.clone();
        new_scope = c.scope;
        auth_time = c.auth_time;
        nonce = c.nonce;
    } else if data.grant_type == "refresh_token" {
        let refresh_token = if let Some(refresh_token) = &data.refresh_token {
            refresh_token
        } else {
            debug!("Missing parameter `refresh_token`");
            finish!(OIDCErrorBuilder::InvalidRequest.into_http_response()?);
        };
        let r: RefreshToken = if let Some(x) = state
            .memorydb
            .get_del(&format!("refresh_{refresh_token}"))
            .await?
        {
            serde_json::from_str(&x)?
        } else {
            debug!("Cannot find refresh token");
            finish!(OIDCErrorBuilder::InvalidGrant.into_http_response()?);
        };
        cid = r.cid;
        uid = r.uid;
        scope = r.scope.clone();
        new_scope = data
            .scope
            .as_ref()
            .map_or(r.scope.clone(), |x| Scope::new(x));
        auth_time = r.auth_time;
        nonce = None;
        if !new_scope.valid() || !new_scope.is_subset(&r.scope) {
            debug!(
                scope = %new_scope,
                auth_scope = %r.scope,
                "Cannot verify `scope` in the token"
            );
            finish!(OIDCErrorBuilder::InvalidScope.into_http_response()?);
        }
    } else {
        debug!("Cannot recongnize `grant_type`");
        finish!(OIDCErrorBuilder::InvalidRequest.into_http_response()?);
    }

    let client = match ClientViewer::find_by_id(&gandalf.db.conn, &cid).await? {
        Some(r) => r,
        None => {
            debug!(cid = %cid, "Cannot find client");
            finish!(OIDCErrorBuilder::AccessDenied.into_http_response()?);
        }
    };
    let user = match UserViewer::find_by_id(&gandalf.db.conn, &uid).await? {
        Some(r) => r,
        None => {
            debug!(uid = %uid, "Cannot find user");
            finish!(OIDCErrorBuilder::AccessDenied.into_http_response()?);
        }
    };
    let mut client_id = String::new();
    let mut client_secret = String::new();
    if ClientAuthorizationType::ClientSecretPost.check(client.client_authorization)
        && let Some(id) = &data.client_id
        && let Some(secret) = &data.client_secret
    {
        client_id = id.to_owned();
        client_secret = secret.to_owned();
    }
    if ClientAuthorizationType::None.check(client.client_authorization)
        && let Some(id) = &data.client_id
    {
        client_id = id.to_owned();
        client_secret = client.secret.clone();
    }
    if ClientAuthorizationType::ClientSecretBasic.check(client.client_authorization)
        && let Some(h) = r.headers().get(AUTHORIZATION)
        && let Ok(h) = h.to_str()
        && let Some(h) = h.strip_prefix("Basic ")
        && let Ok(h) = BASE64_STANDARD.decode(h)
        && let Ok(h) = String::from_utf8(h)
        && let Some(h) = h.split_once(":")
    {
        client_id = h.0.to_owned();
        client_secret = h.1.to_owned();
    }
    if client_id != client.id.to_string() || client_secret != client.secret {
        debug!("Cannot validate client");
        finish!(OIDCErrorBuilder::AccessDenied.into_http_response()?);
    }
    let client_id = client.id;
    let iat = Utc::now().timestamp();
    let exp = iat.saturating_add(client.access_token_ttl.into());
    let access_token = AccessToken {
        iss: gandalf.config.base_url.clone(),
        sub: uid,
        aud: client_id,
        exp,
        iat,
        scope: new_scope.to_string(),
    };
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(gandalf.db.access_token.kid.to_string());
    let access_token = encode(
        &header,
        &access_token,
        &EncodingKey::from_rsa_der(&gandalf.db.access_token.key),
    )?;
    let exp = iat.saturating_add(client.id_token_ttl.into());
    let id_token = IDToken {
        iss: gandalf.config.base_url.clone(),
        sub: uid,
        aud: client_id,
        exp,
        iat,
        auth_time,
        nonce,
    };
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(gandalf.db.id_token.kid.to_string());
    let id_token = encode(
        &header,
        &id_token,
        &EncodingKey::from_rsa_der(&gandalf.db.id_token.key),
    )?;
    let refresh_token = utils::rand_string(32);
    state
        .memorydb
        .set_ex(
            &format!("refresh_{refresh_token}"),
            &serde_json::to_string(&RefreshToken {
                cid: client.id,
                uid: user.id,
                auth_time,
                scope,
            })?,
            &time::Duration::from_secs(client.refresh_token_ttl as u64),
        )
        .await?;
    let rsp = Rsp {
        access_token,
        token_type: String::from("Bearer"),
        refresh_token,
        expires_in: client.access_token_ttl,
        id_token,
    };
    info!(grant_type = data.grant_type, client = %client.id, "Client get token");
    finish!(
        HttpResponse::Ok()
            .insert_header(CacheControl(vec![CacheDirective::NoStore]))
            .json(rsp)
    )
}

#[derive(Debug, Validate, Serialize, Deserialize)]
pub struct UserInfoReqParam {
    pub access_token: String,
}

pub async fn user_info(
    gandalf: Data<Gandalf>,
    r: HttpRequest,
    payload: Payload,
) -> RspResult<HttpResponse> {
    let token = if let Some(token) = r.headers().get(AUTHORIZATION)
        && let Ok(token) = token.to_str()
        && let Some(token) = token.strip_prefix("Bearer ")
    {
        token.to_owned()
    } else if let Ok(token) =
        Form::<UserInfoReqParam>::from_request(&r, &mut payload.into_inner()).await
    {
        token.access_token.to_owned()
    } else {
        debug!("Missing `access_token`");
        finish!(HttpResponse::Unauthorized().finish());
    };

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_required_spec_claims(&["exp", "iss"]);
    validation.set_issuer(&[&gandalf.config.base_url]);
    validation.validate_aud = false;
    match decode::<AccessToken>(
        token,
        &DecodingKey::from_rsa_der(
            RsaPrivateKey::from_pkcs1_der(&gandalf.db.access_token.key)?
                .to_public_key()
                .to_pkcs1_der()?
                .as_bytes(),
        ),
        &validation,
    )
    .map(|x| x.claims)
    {
        Ok(token) => {
            let user = match UserViewer::find_by_id(&gandalf.db.conn, &token.sub).await? {
                Some(r) => r,
                None => {
                    debug!(uid = %token.sub, "Cannot find user");
                    finish!(HttpResponse::Forbidden().finish())
                }
            };
            let rsp = UserInfo {
                sub: token.sub,
                scope_info: ScopeInfo {
                    preferred_username: Some(user.username.clone()),
                    picture: Some(user.avatar_url()),
                    email: user.email,
                    phone_number: user.phone,
                    name: user.full_name,
                    address: user.address.map(|addr| Address {
                        formatted: Some(addr),
                        ..Default::default()
                    }),
                    ..Default::default()
                }
                .filter(&Scope::new(&token.scope)),
            };
            finish!(HttpResponse::Ok().json(rsp))
        }
        Err(e) => {
            debug!(error = %e, "Invalid `access_token`");
            finish!(HttpResponse::Forbidden().finish());
        }
    }
}

pub async fn jwks(gandalf: Data<Gandalf>) -> RspResult<HttpResponse> {
    #[derive(Serialize)]
    struct Key {
        kty: String,
        e: String,
        n: String,
        alg: String,
        r#use: String,
        kid: HyUuid,
    }
    #[derive(Serialize)]
    struct Rsp {
        keys: Vec<Key>,
    }
    let build_key = |k: &TokenKeyPair| -> Result<Key> {
        let key = RsaPrivateKey::from_pkcs1_der(&k.key)?;
        Ok(Key {
            kty: String::from("RSA"),
            e: BASE64_URL_SAFE_NO_PAD.encode(key.e().to_bytes_be()),
            n: BASE64_URL_SAFE_NO_PAD.encode(key.n().to_bytes_be()),
            alg: String::from("RS256"),
            r#use: String::from("sig"),
            kid: k.kid,
        })
    };
    let rsp = Rsp {
        keys: vec![
            build_key(&gandalf.db.login_token)?,
            build_key(&gandalf.db.access_token)?,
            build_key(&gandalf.db.id_token)?,
        ],
    };
    finish!(HttpResponse::Ok().json(rsp))
}

#[derive(Serialize)]
struct OpenIDConfiguration {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    userinfo_endpoint: String,
    jwks_uri: String,
    scopes_supported: Vec<&'static str>,
    response_types_supported: Vec<&'static str>,
    grant_types_supported: Vec<&'static str>,
    subject_types_supported: Vec<&'static str>,
    id_token_signing_alg_values_supported: Vec<&'static str>,
    token_endpoint_auth_methods_supported: Vec<&'static str>,
    claims_supported: Vec<&'static str>,
}

pub async fn openid_configuration(gandalf: Data<Gandalf>) -> RspResult<HttpResponse> {
    let base = gandalf.config.base_url.clone();
    let config = OpenIDConfiguration {
        issuer: base.clone(),
        authorization_endpoint: format!("{base}/api/authorize"),
        token_endpoint: format!("{base}/api/token"),
        userinfo_endpoint: format!("{base}/api/user_info"),
        jwks_uri: format!("{base}/.well-known/jwks.json"),
        scopes_supported: vec!["openid", "profile", "email", "phone", "address"],
        response_types_supported: vec!["code"],
        grant_types_supported: vec!["authorization_code", "refresh_token"],
        subject_types_supported: vec!["public"],
        id_token_signing_alg_values_supported: vec!["RS256"],
        token_endpoint_auth_methods_supported: vec![
            "client_secret_post",
            "client_secret_basic",
            "none",
        ],
        claims_supported: vec![
            "sub",
            "iss",
            "aud",
            "exp",
            "iat",
            "auth_time",
            "preferred_username",
            "picture",
            "email",
            "email_verified",
            "phone_number",
            "phone_number_verified",
            "name",
            "address",
        ],
    };
    finish!(HttpResponse::Ok().json(config))
}
