//! 移植自 NeteaseCloudMusicApi 的 `module/simi_artist.js`。
//! 相似歌手。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "artistid": query.val("id") }));
    request
        .request("/api/discovery/simiArtist", data, create_option(&query, "weapi"))
        .await
}
