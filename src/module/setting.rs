//! 移植自 NeteaseCloudMusicApi 的 `module/setting.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request.request("/api/user/setting", Map::new(), create_option(&query, "weapi")).await
}
