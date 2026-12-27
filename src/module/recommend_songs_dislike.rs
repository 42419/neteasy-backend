//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_songs_dislike.js`。
//! 每日推荐歌曲-不感兴趣（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "resId": query.val("id"),
        "resType": 4,
        "sceneType": 1,
    }));
    request
        .request(
            "/api/v2/discovery/recommend/dislike",
            data,
            create_option(&query, "weapi"),
        )
        .await
}
