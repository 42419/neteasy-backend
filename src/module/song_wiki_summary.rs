//! 移植自 NeteaseCloudMusicApi 的 `module/song_wiki_summary.js`。
//! 歌曲百科摘要（曲风、创作背景、推荐标签等）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/song/play/about/block/page", data, create_option(&query, "")).await
}
