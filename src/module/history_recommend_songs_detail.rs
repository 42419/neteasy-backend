//! 移植自 NeteaseCloudMusicApi 的 `module/history_recommend_songs_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "date": query.or("date", json!("")) }));
    request
        .request("/api/discovery/recommend/songs/history/detail", data, create_option(&query, "weapi"))
        .await
}
