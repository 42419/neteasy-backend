//! 移植自 NeteaseCloudMusicApi 的 `module/musician_data_overview.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request.request("/api/creator/musician/statistic/data/overview/get", Map::new(), create_option(&query, "weapi")).await
}
