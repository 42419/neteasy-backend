//! 移植自 NeteaseCloudMusicApi 的 `module/personalized_mv.js`。
//! 推荐 MV。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/personalized/mv", obj(json!({})), create_option(&query, "weapi"))
        .await
}
