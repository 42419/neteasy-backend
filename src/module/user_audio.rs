//! 移植自 NeteaseCloudMusicApi 的 `module/user_audio.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "userId": query.val("uid") }));
    request.request("/api/djradio/get/byuser", data, create_option(&query, "weapi")).await
}
