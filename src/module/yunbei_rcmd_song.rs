//! 移植自 NeteaseCloudMusicApi 的 `module/yunbei_rcmd_song.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "songId": query.val("id"),
        "reason": query.or("reason", json!("好歌献给你")),
        "scene": "",
        "fromUserId": -1,
        "yunbeiNum": query.or("yunbeiNum", json!(10)),
    }));
    request
        .request("/api/yunbei/rcmd/song/submit", data, create_option(&query, "weapi"))
        .await
}
