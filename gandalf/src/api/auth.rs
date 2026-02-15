use actix_cloud::{
    actix_web::{
        HttpRequest,
        cookie::{Cookie, SameSite, time::Duration},
        http::header::USER_AGENT,
        web::Data,
    },
    response::{JsonResponse, RspResult},
    tracing::{debug, info, warn},
};
use actix_web_validator::Json;
use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use sea_orm::TransactionTrait as _;
use serde::Deserialize;
use validator::Validate;

use crate::{
    GandalfResponse,
    api::{
        Claims, Gandalf, Request, TOKEN_COOKIE, UserLevel,
        client::{RecaptchaOption, verify_recaptcha},
    },
    finish, finish_err,
    viewer::{self, users::UserViewer},
};

#[derive(Debug, Validate, Deserialize)]
pub struct AuthReqData {
    #[validate(length(min = 1, max = 32))]
    pub username: String,
    #[validate(length(min = 1))]
    pub password: String,
    pub remember: Option<bool>,
    #[serde(rename = "g-recaptcha-response")]
    pub recaptcha: Option<String>,
}

pub async fn signin(
    data: Json<AuthReqData>,
    gandalf: Data<Gandalf>,
    req: Request,
    r: HttpRequest,
) -> RspResult<JsonResponse> {
    if gandalf.config.recaptcha.enable {
        if let Some(x) = &data.recaptcha {
            let err = verify_recaptcha(
                gandalf.clone(),
                x.to_owned(),
                req.extension.real_ip.to_string(),
                RecaptchaOption {
                    url: gandalf.config.recaptcha.url.to_owned(),
                    secret: gandalf.config.recaptcha.secret.clone().unwrap_or_default(),
                },
            )
            .await;
            if let Err(e) = err {
                debug!("{e}");
                finish_err!(GandalfResponse::RecaptchaInvalid);
            }
        } else {
            finish!(JsonResponse::bad_request("Missing recaptcha"));
        }
    }

    let tx = gandalf.db.conn.begin().await?;
    let (ok, user) = UserViewer::check_pass(&tx, &data.username, &data.password).await?;
    if !ok {
        warn!(username = data.username, "Invalid username or password");
        finish_err!(GandalfResponse::UserInvalid);
    }
    let user = user.unwrap();
    let user_client: Vec<_> = viewer::find_merged_client(&tx, &user.id)
        .await?
        .into_iter()
        .map(|x| x.id)
        .collect();
    let user_agent: Option<String> = r
        .headers()
        .get(USER_AGENT)
        .and_then(|x| x.to_str().ok())
        .map(|x| x.chars().take(512).collect());
    UserViewer::update_history(
        &tx,
        &user.id,
        None,
        &req.extension.real_ip.ip().to_string(),
        user_agent.as_deref(),
    )
    .await?;
    tx.commit().await?;

    let iat = Utc::now().timestamp();
    let timeout = if data.remember.is_some_and(|x| x) {
        gandalf.config.token.remember.into()
    } else {
        gandalf.config.token.expire.into()
    };
    let exp = iat.saturating_add(timeout);
    let claims = Claims {
        id: user.id,
        level: if user_client.contains(&gandalf.db.client_id) {
            UserLevel::Admin
        } else {
            UserLevel::User
        },
        name: user.username,
        iss: gandalf.config.base_url.clone(),
        iat,
        exp,
    };
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(gandalf.db.login_token.kid.to_string());
    let token = encode(
        &header,
        &claims,
        &EncodingKey::from_rsa_der(&gandalf.db.login_token.key),
    )?;
    let token_clone = token.clone();
    info!(
        user = data.username,
        remember = data.remember,
        "User signin"
    );
    finish!(
        JsonResponse::new(GandalfResponse::Success)
            .builder(move |r| {
                r.cookie(
                    Cookie::build(TOKEN_COOKIE, &token)
                        .max_age(Duration::seconds(timeout))
                        .http_only(true)
                        .path("/")
                        .same_site(SameSite::Lax)
                        .secure(gandalf.config.listen.ssl)
                        .finish(),
                );
            })
            .json(token_clone)
    );
}

pub async fn signout(req: Request, gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    info!(uid = %req.claims.unwrap().id, "User signout");
    finish!(
        JsonResponse::new(GandalfResponse::Success).builder(move |r| {
            let mut c = Cookie::build(TOKEN_COOKIE, "")
                .http_only(true)
                .path("/")
                .same_site(SameSite::Strict)
                .secure(gandalf.config.listen.ssl)
                .finish();
            c.make_removal();
            r.cookie(c);
        })
    )
}
