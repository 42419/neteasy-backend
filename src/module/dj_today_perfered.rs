//! 移植自 NeteaseCloudMusicApi 的 `module/dj_today_perfered.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "page": query.or("page", json!(0)) }));
    request
        .request("/api/djradio/home/today/perfered", data, create_option(&query, "weapi"))
        .await
}
