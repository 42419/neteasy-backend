//! 移植自 NeteaseCloudMusicApi 的 `module/user_social_status_support.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/social/user/status/support", Map::new(), create_option(&query, ""))
        .await
}
