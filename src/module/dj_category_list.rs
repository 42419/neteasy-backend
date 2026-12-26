//! 移植自 NeteaseCloudMusicApi 的 `module/dj_category_list.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/dj/radio/category/list", Map::new(), create_option(&query, "xeapi"))
        .await
}
