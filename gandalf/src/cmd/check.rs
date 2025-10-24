use actix_cloud::tracing::info;

use crate::{Cli, config};

pub fn command(cli: &Cli) {
    let _ = config::load_file(cli.config.to_str().unwrap());
    info!("Config file {:?} valid", cli.config);
}
