//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_order_update.js`。
//! 编辑歌单顺序（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "ids": query.val("ids") }));
    request
        .request("/api/playlist/order/update", data, create_option(&query, "weapi"))
        .await
}
