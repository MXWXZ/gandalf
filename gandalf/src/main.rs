use std::{io, path::PathBuf};

use actix_cloud::tracing::error;
use clap::{Args, Parser, Subcommand};

use crate::{
    cmd::{check, run, user},
    logger::start_logger,
};
use hyuuid::HyUuid;

include!(concat!(env!("OUT_DIR"), "/response.rs"));

mod api;
mod cmd;
mod config;
mod db;
mod entity;
mod hyuuid;
mod logger;
mod utils;
mod viewer;

#[derive(Parser, Clone)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Config file.
    #[arg(
        short,
        long,
        global = true,
        value_name = "FILE",
        default_value = "conf.yml"
    )]
    config: PathBuf,

    /// Show verbose/debug log.
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Do not print any log.
    #[arg(short, long, global = true)]
    quiet: bool,

    /// Use JSON to format log.
    #[arg(long, global = true)]
    log_json: bool,
}

#[derive(Subcommand, Clone)]
enum Commands {
    /// Run gandalf.
    Run {
        /// Do not print the cover (ascii picture) when start.
        #[arg(long)]
        skip_cover: bool,

        /// Use daemon mode, auto restart on shutdown.
        #[arg(short, long)]
        daemon: bool,
    },
    /// User management.
    User(UserCli),
    /// Check config file.
    Check,
}

#[derive(Args, Clone)]
struct UserCli {
    #[command(subcommand)]
    command: UserCommands,
}

#[derive(Subcommand, Clone)]
enum UserCommands {
    /// Add new user.
    Add {
        /// New username.
        username: String,
        /// Add to admin group.
        #[arg(long)]
        admin: bool,
    },

    /// Reset user.
    Reset {
        /// Reset username.
        username: String,
    },
}

#[actix_cloud::main]
async fn main() -> io::Result<()> {
    let cli = Cli::parse();
    let (logger, _guard) = start_logger(!cli.quiet, cli.log_json, cli.verbose);

    let mut restart = false;
    match &cli.command {
        Commands::Run { skip_cover, daemon } => {
            restart = *daemon;
            run::command(&cli, logger, *skip_cover).await
        }
        Commands::Check => check::command(&cli),
        Commands::User(user_cli) => user::command(&cli, logger, user_cli).await,
    }
    if restart && let Err(e) = actix_cloud::utils::restart() {
        error!(error = %e, "Failed to restart program");
    }
    Ok(())
}
