//! 移植自 NeteaseCloudMusicApi 的 `module/album_detail_dynamic.js`。
//! 专辑动态信息。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request.request("/api/album/detail/dynamic", data, create_option(&query, "weapi")).await
}
