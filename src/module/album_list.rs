//! 移植自 NeteaseCloudMusicApi 的 `module/album_list.js`。
//! 数字专辑-新碟上架。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(30)),
        "offset": query.or("offset", json!(0)),
        "total": true,
        "area": query.or("area", json!("ALL")),
        "type": query.val("type"),
    }));
    request.request("/api/vipmall/albumproduct/list", data, create_option(&query, "weapi")).await
}
