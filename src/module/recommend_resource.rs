//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_resource.js`。
//! 每日推荐歌单。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/v1/discovery/recommend/resource",
            obj(json!({})),
            create_option(&query, "weapi"),
        )
        .await
}
