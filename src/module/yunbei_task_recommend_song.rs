//! 移植自 NeteaseCloudMusicApi 的 `module/yunbei_task_recommend_song.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "offset": query.or("offset", json!(0)),
        "limit": query.or("limit", json!(10)),
    }));
    request
        .request("/api/ad/power/yunbei/distribution/recommend/song", data, create_option(&query, "weapi"))
        .await
}
