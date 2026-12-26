//! 移植自 NeteaseCloudMusicApi 的 `module/dj_toplist.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let ty = if query.get("type") == Some("hot") { json!(1) } else { json!("0") };
    let data = obj(json!({
        "limit": query.or("limit", json!(100)),
        "offset": query.or("offset", json!(0)),
        "type": ty,
    }));
    request
        .request("/api/djradio/toplist", data, create_option(&query, "weapi"))
        .await
}
