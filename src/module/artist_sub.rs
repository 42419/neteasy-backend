//! 移植自 NeteaseCloudMusicApi 的 `module/artist_sub.js`。
//! 收藏 / 取消收藏艺人（写操作）：`t=1` 收藏，其他值取消；`id` 是艺人 id。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：query.t == 1 ? 'sub' : 'unsub'（宽松相等，"1" 也算）
    let action = if query.js_loose_eq_int("t", 1.0) { "sub" } else { "unsub" };
    let data = obj(json!({
        "artistId": query.val("id"),
        // 上游：'[' + query.id + ']'，是拼出来的字符串，不是数组；id 没传时是 "[undefined]"
        "artistIds": format!("[{}]", query.js("id")),
    }));
    request
        .request(&format!("/api/artist/{action}"), data, create_option(&query, "weapi"))
        .await
}
