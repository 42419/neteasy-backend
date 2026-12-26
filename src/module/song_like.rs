//! 移植自 NeteaseCloudMusicApi 的 `module/song_like.js`。
//! 喜欢/取消喜欢歌曲（写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let like = !matches!(query.get("like"), Some("false") | Some("0"));
    let mut data = obj(json!({
        "like": like,
        "trackId": query.val("id"),
    }));
    if let Some(uid) = query.val("uid") {
        data.insert("userid".into(), uid);
    }
    if let Some(v) = query.truthy("userActionMap") {
        data.insert("userActionMap".into(), json!(v));
    }
    if let Some(v) = query.truthy("sceneParams") {
        data.insert("sceneParams".into(), json!(v));
    }
    request
        .request(
            "/api/song/like",
            data,
            crate::util::option::create_option_with(&query, "eapi", "android"),
        )
        .await
}
