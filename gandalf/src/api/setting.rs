use actix_cloud::{
    actix_web::web::Data,
    response::{JsonResponse, RspResult},
};
use serde::Serialize;

use crate::{api::Gandalf, finish_data, hyuuid::HyUuid};

pub async fn get_public_setting(gandalf: Data<Gandalf>) -> RspResult<JsonResponse> {
    #[derive(Serialize)]
    struct Rsp {
        recaptcha_enable: bool,
        recaptcha_url: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        recaptcha_sitekey: Option<String>,
        client_id: HyUuid,
        base_url: String,
    }
    let ret = Rsp {
        recaptcha_enable: gandalf.config.recaptcha.enable,
        recaptcha_url: gandalf.config.recaptcha.url.clone(),
        recaptcha_sitekey: gandalf.config.recaptcha.sitekey.clone(),
        client_id: gandalf.db.client_id,
        base_url: gandalf.config.base_url.clone(),
    };
    finish_data!(ret);
}
