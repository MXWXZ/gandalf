use std::sync::Arc;

use actix_cloud::{
    i18n::Locale,
    memorydb::default::DefaultBackend,
    state::{GlobalState, ServerHandle},
    tracing::debug,
};
use actix_cloud_codegen::i18n;

use crate::{
    Cli,
    config::{self, Config},
    db::{self, DBInfo},
};

pub mod check;
pub mod run;
pub mod user;

struct InitInfo {
    db: DBInfo,
    config: Config,
    state: GlobalState,
}

async fn init(cli: &Cli, logger: Option<actix_cloud::logger::Logger>) -> InitInfo {
    // init config
    let (config, state_config) = config::load_file(cli.config.to_str().unwrap());
    debug!("Config file {:?} loaded", cli.config);

    // init locale
    let locale = Locale::new(&config.lang).add_locale(i18n!("locales"));
    debug!("Locale loaded: {}", locale.locale.len());

    // init db
    let db = db::init(&config.database.dsn)
        .await
        .expect("DB connect failed");

    let state = GlobalState {
        config: state_config,
        locale,
        logger,
        server: ServerHandle::default(),
        memorydb: Arc::new(DefaultBackend::new(Some(
            config.cache_max.try_into().unwrap(),
        ))),
    };

    InitInfo { db, config, state }
}
