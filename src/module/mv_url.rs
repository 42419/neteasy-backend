//! 移植自 NeteaseCloudMusicApi 的 `module/mv_url.js`。
//! MV 播放地址。`id` 是 MV id，`r` 是清晰度（默认 1080）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "r": query.or("r", json!(1080)),
    }));
    request.request("/api/song/enhance/play/mv/url", data, create_option(&query, "weapi")).await
}
