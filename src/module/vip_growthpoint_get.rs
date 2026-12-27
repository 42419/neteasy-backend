//! 移植自 NeteaseCloudMusicApi 的 `module/vip_growthpoint_get.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "taskIds": query.val("ids") }));
    request
        .request("/api/vipnewcenter/app/level/task/reward/get", data, create_option(&query, "weapi"))
        .await
}
