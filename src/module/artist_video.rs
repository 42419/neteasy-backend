//! 移植自 NeteaseCloudMusicApi 的 `module/artist_video.js`。
//! 歌手相关视频。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let page = json!({
        "size": query.or("size", json!(10)),
        "cursor": query.or("cursor", json!(0)),
    });
    let data = obj(json!({
        "artistId": query.val("id"),
        "page": page.to_string(),
        "tab": 0,
        "order": query.or("order", json!(0)),
    }));
    request.request("/api/mlog/artist/video", data, create_option(&query, "weapi")).await
}
