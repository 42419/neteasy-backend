//! 移植自 NeteaseCloudMusicApi 的 `module/dj_personalize_recommend.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "limit": query.or("limit", json!(6)) }));
    request
        .request("/api/djradio/personalize/rcmd", data, create_option(&query, "weapi"))
        .await
}
