//! 移植自 NeteaseCloudMusicApi 的 `module/mv_sub.js`。
//! 收藏/取消收藏 MV（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let action = if query.js_loose_eq_int("t", 1.0) { "sub" } else { "unsub" };
    let mvid = query.js("mvid");
    let data = obj(json!({
        "mvId": query.val("mvid"),
        "mvIds": format!("[\"{mvid}\"]"),
    }));
    request
        .request(&format!("/api/mv/{action}"), data, create_option(&query, "weapi"))
        .await
}
