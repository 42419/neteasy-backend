//! 移植自 NeteaseCloudMusicApi 的 `module/playmode_intelligence_list.js`。
//! 心动模式：根据当前歌曲和歌单推荐接下来播放的歌曲。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "songId": query.val("id"),
        "type": "fromPlayOne",
        "playlistId": query.val("pid"),
        // 上游：query.sid || query.id
        "startMusicId": query
            .truthy_value("sid")
            .or_else(|| query.val("id")),
        "count": query.or("count", json!(1)),
    }));
    request.request("/api/playmode/intelligence/list", data, create_option(&query, "")).await
}
