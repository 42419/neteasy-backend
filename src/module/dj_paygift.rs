//! 移植自 NeteaseCloudMusicApi 的 `module/dj_paygift.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(30)),
        "offset": query.or("offset", json!(0)),
        "_nmclfl": 1,
    }));
    request
        .request("/api/djradio/home/paygift/list", data, create_option(&query, "weapi"))
        .await
}
