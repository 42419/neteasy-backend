//! 移植自 NeteaseCloudMusicApi 的 `module/artist_album.js`。
//! 歌手专辑列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(30)),
        "offset": query.or("offset", json!(0)),
        "total": true,
    }));
    request
        .request(&format!("/api/artist/albums/{}", query.js("id")), data, create_option(&query, "weapi"))
        .await
}
