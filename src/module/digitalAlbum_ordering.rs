//! 移植自 NeteaseCloudMusicApi 的 `module/digitalAlbum_ordering.js`。
use crate::util::index::{obj, strip_null, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let resource = strip_null(json!({
        "business": "Album",
        "resourceID": query.val("id"),
        "quantity": query.val("quantity"),
    }));
    let data = obj(json!({
        "business": "Album",
        "paymentMethod": query.val("payment"),
        "digitalResources": serde_json::to_string(&json!([resource])).unwrap_or_default(),
        "from": "web",
    }));
    request
        .request("/api/ordering/web/digital", data, create_option(&query, "weapi"))
        .await
}
