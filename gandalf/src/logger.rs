use std::path::PathBuf;

use actix_cloud::{
    logger::{LogItem, Logger, LoggerBuilder, LoggerGuard},
    tracing::Level,
};

fn filter(item: &LogItem) -> bool {
    // ignore lots of https log
    if item.target.starts_with("h2::") && item.level > Level::INFO {
        return false;
    }
    // ignore https suite log
    if item.target.starts_with("rustls::") && item.level > Level::INFO {
        return false;
    }
    // ignore middleware log, use our own
    if item.target.starts_with("tracing_actix_web::middleware")
        || item.target.starts_with("actix_files::service")
        || item.target.starts_with("actix_http::h1")
        || item.target.starts_with("actix_web_validator::")
    {
        return false;
    }
    true
}

fn transformer(mut item: LogItem) -> LogItem {
    // Trim target path.
    // Only keep the first path before `::`. Change several library targets to our own.
    item.target = item
        .target
        .split("::")
        .next()
        .unwrap_or("unknown")
        .to_owned();

    // Remove useless file path.
    // Only keep path starting from the last `src`.
    if let Some(filename) = &item.filename {
        let mut buf = Vec::new();
        let s = PathBuf::from(filename);
        for i in s.iter().rev() {
            buf.push(i);
            if i.eq_ignore_ascii_case("src") {
                break;
            }
        }
        let mut s = PathBuf::new();
        for i in buf.into_iter().rev() {
            s.push(i);
        }
        item.filename = Some(s.to_string_lossy().into());
    }
    item
}

pub fn start_logger(
    enable: bool,
    json: bool,
    verbose: bool,
) -> (Option<Logger>, Option<LoggerGuard>) {
    if enable {
        let mut builder = LoggerBuilder::new();
        if json {
            builder = builder.json();
        }
        if verbose {
            builder = builder.filename().line_number().level(Level::DEBUG);
        }
        builder = builder.transformer(transformer).filter(filter);
        let (logger, guard) = builder.start();
        (Some(logger), Some(guard))
    } else {
        (None, None)
    }
}
