//! 移植自 NeteaseCloudMusicApi 的 `module/top_artists.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(50)),
        "offset": query.or("offset", json!(0)),
        "total": true,
    }));
    request.request("/api/artist/top", data, create_option(&query, "weapi")).await
}
