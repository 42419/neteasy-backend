//! 移植自 NeteaseCloudMusicApi 的 `module/captcha_verify.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "ctcode": query.or("ctcode", json!("86")),
        "cellphone": query.val("phone"),
        "captcha": query.val("captcha"),
    }));
    request.request("/api/sms/captcha/verify", data, create_option(&query, "weapi")).await
}
