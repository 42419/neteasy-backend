//! 移植自 NeteaseCloudMusicApi 的 `module/search_suggest_pc.js`。
//! 搜索建议（PC 端）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "keyword": query.or("keyword", json!("")) }));
    request
        .request("/api/search/pc/suggest/keyword/get", data, create_option(&query, ""))
        .await
}
