//! 移植自 NeteaseCloudMusicApi 的 `module/vip_growthpoint_getall.js`。
use crate::util::index::Query;
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/vipnewcenter/app/level/task/reward/getall", Map::new(), create_option(&query, "xeapi"))
        .await
}
