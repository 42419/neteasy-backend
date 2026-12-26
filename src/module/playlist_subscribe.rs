//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_subscribe.js`。
//! 收藏/取消收藏歌单（写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let action = if query.get("t") == Some("1") { "subscribe" } else { "unsubscribe" };
    let data = obj(json!({ "id": query.val("id") }));
    request
        .request(
            &format!("/api/playlist/{action}"),
            data,
            crate::util::option::create_option_with(&query, "eapi", "android"),
        )
        .await
}
