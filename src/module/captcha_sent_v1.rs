//! 移植自 NeteaseCloudMusicApi 的 `module/captcha_sent_v1.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "ctcode": query.or("ctcode", json!("86")),
        "secrete": "music_middleuser_pclogin",
        "cellphone": query.val("phone"),
        "scene": "0",
    }));
    request
        .request("/api/middle/captcha/sent/v1", data, create_option(&query, "eapi"))
        .await
}
