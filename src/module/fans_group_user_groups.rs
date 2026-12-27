//! 移植自 NeteaseCloudMusicApi 的 `module/fans_group_user_groups.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/social/fansgroup/bff/user/groups/get", Map::new(), create_option(&query, "eapi"))
        .await
}
