//! 移植自 NeteaseCloudMusicApi 的 `module/history_recommend_songs.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/discovery/recommend/songs/history/recent", Map::new(), create_option(&query, "weapi"))
        .await
}
