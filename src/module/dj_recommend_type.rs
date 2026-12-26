//! 移植自 NeteaseCloudMusicApi 的 `module/dj_recommend_type.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "cateId": query.val("type") }));
    request
        .request("/api/djradio/recommend", data, create_option(&query, "weapi"))
        .await
}
