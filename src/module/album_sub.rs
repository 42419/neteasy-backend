//! 移植自 NeteaseCloudMusicApi 的 `module/album_sub.js`。
//! 收藏/取消收藏专辑。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let action = if query.js_loose_eq_int("t", 1.0) { "sub" } else { "unsub" };
    let data = obj(json!({ "id": query.val("id") }));
    request.request(&format!("/api/album/{action}"), data, create_option(&query, "weapi")).await
}
