//! 移植自 NeteaseCloudMusicApi 的 `module/user_bindingcellphone.js`。
use crate::util::crypto::md5_hex;
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let password = query
        .truthy("password")
        .map(md5_hex)
        .unwrap_or_default();
    let data = obj(json!({
        "phone": query.val("phone"),
        "countrycode": query.or("countrycode", json!("86")),
        "captcha": query.val("captcha"),
        "password": password,
    }));
    request
        .request("/api/user/bindingCellphone", data, create_option(&query, "weapi"))
        .await
}
