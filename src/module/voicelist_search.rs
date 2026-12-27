//! 移植自 NeteaseCloudMusicApi 的 `module/voicelist_search.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "keyword": query.or("keyword", json!("")),
        "scene": "normal",
        "limit": query.or("limit", json!("10")),
        "offset": query.or("offset", json!("30")),
        "e_r": true,
    }));
    request
        .request("/api/search/voicelist/get", data, create_option(&query, ""))
        .await
}
