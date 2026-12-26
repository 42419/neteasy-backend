//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_track_add.js`。
//! 收藏歌曲到歌单（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let ids = query.get("ids").unwrap_or("");
    let tracks: Vec<serde_json::Value> = ids
        .split(',')
        .map(|item| json!({ "type": 3, "id": item }))
        .collect();
    let data = obj(json!({
        "id": query.val("pid"),
        "tracks": serde_json::Value::Array(tracks).to_string(),
    }));
    request
        .request("/api/playlist/track/add", data, create_option(&query, "weapi"))
        .await
}
