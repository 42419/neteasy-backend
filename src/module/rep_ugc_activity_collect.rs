//! 移植自 NeteaseCloudMusicApi 的 `module/rep_ugc_activity_collect.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "activityId": query.or("activityId", json!("5001")) }));
    request
        .request("/api/rep/ugc/activity/collect", data, create_option(&query, "eapi"))
        .await
}
