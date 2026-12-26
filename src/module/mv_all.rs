//! 移植自 NeteaseCloudMusicApi 的 `module/mv_all.js`。
//! 全部 MV。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let tags = json!({
        "地区": query.or("area", json!("全部")),
        "类型": query.or("type", json!("全部")),
        "排序": query.or("order", json!("上升最快")),
    });
    let data = obj(json!({
        "tags": tags.to_string(),
        "offset": query.or("offset", json!(0)),
        "total": "true",
        "limit": query.or("limit", json!(30)),
    }));
    request.request("/api/mv/all", data, create_option(&query, "")).await
}
