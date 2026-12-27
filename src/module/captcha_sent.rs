//! 移植自 NeteaseCloudMusicApi 的 `module/captcha_sent.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "ctcode": query.or("ctcode", json!("86")),
        "secrete": "music_middleuser_pclogin",
        "cellphone": query.val("phone"),
    }));
    request.request("/api/sms/captcha/sent", data, create_option(&query, "weapi")).await
}
