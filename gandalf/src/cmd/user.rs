use actix_cloud::{
    logger::Logger,
    tracing::{error, info},
    utils,
};
use sea_orm::TransactionTrait as _;

use crate::{
    Cli, UserCli, UserCommands,
    viewer::{
        groups::GroupViewer,
        users::{UserInit, UserUpdate, UserViewer},
    },
};

use super::init;

pub async fn command(cli: &Cli, logger: Option<Logger>, user_cli: &UserCli) {
    let init_info = init(cli, logger).await;
    let tx = init_info.db.conn.begin().await.unwrap();
    match &user_cli.command {
        UserCommands::Add { username, admin } => {
            if UserViewer::find_by_name(&tx, username)
                .await
                .unwrap()
                .is_some()
            {
                error!("User `{username}` already exists");
            } else {
                let password = utils::rand_string(32);
                let user = UserViewer::create(&tx, username, &password, UserInit::new())
                    .await
                    .unwrap();
                if *admin {
                    GroupViewer::link(&tx, &[user.id], &[init_info.db.group_id])
                        .await
                        .unwrap();
                }
                info!("New password: {}", password);
            }
        }
        UserCommands::Reset { username } => {
            let user = UserViewer::find_by_name(&tx, username).await.unwrap();
            if let Some(x) = user {
                let password = utils::rand_string(32);
                let x = UserViewer::update(&tx, &x.id, None, Some(&password), UserUpdate::new())
                    .await
                    .unwrap()
                    .unwrap();
                info!("New password: {}", x.password);
                info!("Reset user success");
            } else {
                error!("User `{username}` not found");
            };
        }
    }
    tx.commit().await.unwrap();
}
