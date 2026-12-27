//! 移植自 NeteaseCloudMusicApi 的 `module/register_cellphone.js`。
use crate::util::crypto::md5_hex;
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let password = md5_hex(query.get("password").unwrap_or(""));
    let data = obj(json!({
        "captcha": query.val("captcha"),
        "phone": query.val("phone"),
        "password": password,
        "nickname": query.val("nickname"),
        "countrycode": query.or("countrycode", json!("86")),
        "force": "false",
    }));
    request
        .request("/api/w/register/cellphone", data, create_option(&query, ""))
        .await
}
