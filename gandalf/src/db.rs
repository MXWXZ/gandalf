use actix_cloud::tracing::info;
use anyhow::Result;
use base64::{Engine, prelude::BASE64_STANDARD};
use migration::Migrator;
use sea_orm::{ConnectOptions, Database, DatabaseConnection, TransactionTrait as _};
use sea_orm_migration::MigratorTrait as _;

use crate::{
    entity::clients::ResponseType,
    hyuuid::HyUuid,
    utils,
    viewer::{
        clients::{self, ClientInit, ClientViewer},
        groups::GroupViewer,
        settings::{self, SettingViewer},
    },
};

pub struct TokenKeyPair {
    pub kid: HyUuid,
    pub key: Vec<u8>,
}

pub struct DBInfo {
    pub conn: DatabaseConnection,
    pub client_id: HyUuid,
    pub group_id: HyUuid,

    pub login_token: TokenKeyPair,
    pub access_token: TokenKeyPair,
    pub id_token: TokenKeyPair,
}

pub async fn init(dsn: &str) -> Result<DBInfo> {
    let mut opt = ConnectOptions::new(dsn);
    opt.sqlx_logging(false);
    let db = Database::connect(opt).await?;
    Migrator::up(&db, None).await?;

    info!("Initializing database (this may take a while)");
    let tx = db.begin().await?;

    let init_key = async |name: &str| -> Result<TokenKeyPair> {
        if let Some(x) = SettingViewer::find_by_name(&tx, name).await? {
            Ok(TokenKeyPair {
                kid: x.id,
                key: BASE64_STANDARD.decode(x.value)?,
            })
        } else {
            let key = utils::get_rs256_key()?;
            let m = SettingViewer::create(&tx, name, &BASE64_STANDARD.encode(&key)).await?;
            Ok(TokenKeyPair { kid: m.id, key })
        }
    };

    let login_token = init_key(settings::LOGIN_TOKEN_KEY).await?;
    let access_token = init_key(settings::ACCESS_TOKEN_KEY).await?;
    let id_token = init_key(settings::ID_TOKEN_KEY).await?;

    let client = ClientViewer::find_or_init(
        &tx,
        ClientInit {
            name: "gandalf",
            note: Some("Gandalf admin panel, do not modify"),
            response_type: ResponseType::SelfToken as i32,
            redirect_uri: &[String::from("/callback")],
            client_authorization: 0,
            id_token_ttl: clients::ID_TOKEN_TTL,
            access_token_ttl: clients::ACCESS_TOKEN_TTL,
            refresh_token_ttl: clients::REFRESH_TOKEN_TTL,
            code_ttl: clients::CODE_TTL,
        },
    )
    .await?;
    let group =
        GroupViewer::find_or_init(&tx, "gandalf", Some("Gandalf admin group, do not modify"))
            .await?;
    if !ClientViewer::find_by_group(&tx, &group.id)
        .await?
        .into_iter()
        .map(|x| x.id)
        .collect::<Vec<_>>()
        .contains(&client.id)
    {
        ClientViewer::create_groups(&tx, &[client.id], &[group.id]).await?;
    }
    tx.commit().await?;
    info!("Database initialized");

    Ok(DBInfo {
        conn: db,
        login_token,
        id_token,
        access_token,
        client_id: client.id,
        group_id: group.id,
    })
}
