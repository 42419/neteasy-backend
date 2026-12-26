//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_songs_v1.js`。
//! 每日推荐歌曲 v1。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "ispush": query.or("ispush", json!(false)) }));
    request
        .request(
            "/api/v3/discovery/recommend/songs",
            data,
            create_option(&query, "xeapi"),
        )
        .await
}
