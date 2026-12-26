//! 移植自 NeteaseCloudMusicApi 的 `module/top_mv.js`。
//! MV 排行榜。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "area": query.or("area", json!("")),
        "limit": query.or("limit", json!(30)),
        "offset": query.or("offset", json!(0)),
        "total": true,
    }));
    request.request("/api/mv/toplist", data, create_option(&query, "weapi")).await
}
