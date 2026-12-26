//! 移植自 NeteaseCloudMusicApi 的 `module/musician_vip_tasks.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request.request("/api/nmusician/workbench/special/right/vip/info", Map::new(), create_option(&query, "eapi")).await
}
