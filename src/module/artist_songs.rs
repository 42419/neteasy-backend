//! 移植自 NeteaseCloudMusicApi 的 `module/artist_songs.js`。
//! 歌手歌曲列表（order hot/time）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "private_cloud": "true",
        "work_type": 1,
        "order": query.or("order", json!("hot")),
        "offset": query.or("offset", json!(0)),
        "limit": query.or("limit", json!(100)),
    }));
    request.request("/api/v1/artist/songs", data, create_option(&query, "")).await
}
