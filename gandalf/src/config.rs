use serde::Deserialize;
use serde_inline_default::serde_inline_default;
use validator::Validate;

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct ConfigListen {
    #[serde_inline_default("127.0.0.1:8080".into())]
    #[validate(length(min = 1))]
    pub address: String,
    #[serde(default)]
    pub worker: usize,
    #[serde(default)]
    pub ssl: bool,
    #[validate(length(min = 1))]
    pub ssl_cert: Option<String>,
    #[validate(length(min = 1))]
    pub ssl_key: Option<String>,
}

#[derive(Deserialize, Debug, Validate)]
pub struct ConfigDatabase {
    #[validate(length(min = 1))]
    pub dsn: String,
}

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct ConfigToken {
    #[serde_inline_default(3600)]
    #[validate(range(min = 1))]
    pub expire: u32,
    #[serde_inline_default(604800)]
    #[validate(range(min = 1))]
    pub remember: u32,
}

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct ConfigHeader {
    #[serde_inline_default("default-src 'none'; script-src https://www.recaptcha.net https://www.gstatic.cn https://www.gstatic.com 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; base-uri 'self'; frame-src 'self' https://www.recaptcha.net; manifest-src 'self'".into())]
    #[validate(length(min = 1))]
    pub csp: String,
}

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct ConfigProxy {
    #[serde(default)]
    pub enable: bool,
    #[serde_inline_default("X-Real-IP".into())]
    #[validate(length(min = 1))]
    pub ip_header: String,
    #[validate(length(min = 1))]
    pub port_header: Option<String>,
}

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct ConfigRecaptcha {
    #[serde(default)]
    pub enable: bool,
    #[serde_inline_default("https://www.recaptcha.net".into())]
    #[validate(length(min = 1))]
    pub url: String,
    #[validate(length(min = 1))]
    pub sitekey: Option<String>,
    #[validate(length(min = 1))]
    pub secret: Option<String>,
}

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct ConfigClient {
    #[validate(length(min = 1))]
    pub proxy: Option<String>,
    #[validate(length(min = 1))]
    pub username: Option<String>,
    #[validate(length(min = 1))]
    pub password: Option<String>,
    #[serde_inline_default(10)]
    pub timeout: u32,
    #[serde(default)]
    pub ignore_cert: bool,
}

#[serde_inline_default]
#[derive(Deserialize, Debug, Validate)]
pub struct Config {
    #[validate(nested)]
    pub database: ConfigDatabase,
    #[validate(nested)]
    pub token: ConfigToken,
    #[validate(nested)]
    pub listen: ConfigListen,
    #[validate(nested)]
    pub header: ConfigHeader,
    #[validate(nested)]
    pub proxy: ConfigProxy,
    #[validate(nested)]
    pub recaptcha: ConfigRecaptcha,
    #[validate(nested)]
    pub client: ConfigClient,
    #[serde_inline_default("en-US".into())]
    #[validate(length(min = 1))]
    pub lang: String,
    #[validate(length(min = 1))]
    pub base_url: String,
    #[serde_inline_default(100000)]
    #[validate(range(min = 100))]
    pub cache_max: u32,
}

pub fn load_file<S: AsRef<str>>(path: S) -> (Config, actix_cloud::config::Config) {
    let cfg = actix_cloud::config::Config::builder()
        .add_source(actix_cloud::config::File::with_name(path.as_ref()))
        .build()
        .expect("Config load failed");
    let ret: Config = cfg.clone().try_deserialize().expect("Config file invalid");
    let _ = ret.validate().map_err(|e| panic!("{}", e.to_string()));
    // additional checker
    if ret.listen.ssl {
        assert!(
            ret.listen.ssl_key.is_some(),
            "`listen.ssl_key` is not provided"
        );
        assert!(
            ret.listen.ssl_cert.is_some(),
            "`listen.ssl_cert` is not provided"
        );
    }
    if ret.recaptcha.enable {
        assert!(
            ret.recaptcha.sitekey.is_some(),
            "`recaptcha.sitekey` is not provided"
        );
        assert!(
            ret.recaptcha.secret.is_some(),
            "`recaptcha.secret` is not provided"
        );
    }
    assert!(
        !ret.base_url.ends_with("/"),
        "`base_url` should not end with /"
    );

    (ret, cfg)
}
