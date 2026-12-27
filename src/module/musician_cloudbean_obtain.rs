//! 移植自 NeteaseCloudMusicApi 的 `module/musician_cloudbean_obtain.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "userMissionId": query.val("id"),
        "period": query.val("period"),
    }));
    request
        .request("/api/nmusician/workbench/mission/reward/obtain/new", data, create_option(&query, "weapi"))
        .await
}
