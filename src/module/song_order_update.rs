//! 移植自 NeteaseCloudMusicApi 的 `module/song_order_update.js`。
//! 更新歌曲顺序。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "pid": query.val("pid"),
        "trackIds": query.val("ids"),
        "op": "update",
    }));
    request.request("/api/playlist/manipulate/tracks", data, create_option(&query, "")).await
}
