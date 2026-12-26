//! 移植自 NeteaseCloudMusicApi 的 `module/captcha_safe_sent.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "ctcode": query.or("ctcode", json!("86")) }));
    request.request("/api/sms/captcha/safe/sent", data, create_option(&query, "eapi")).await
}
