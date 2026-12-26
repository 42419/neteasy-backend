//! 移植自 NeteaseCloudMusicApi 的 `module/artist_top_song.js`。
//! 歌手热门 50 首歌曲。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request.request("/api/artist/top/song", data, create_option(&query, "weapi")).await
}
