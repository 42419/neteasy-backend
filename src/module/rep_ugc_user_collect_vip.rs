//! 移植自 NeteaseCloudMusicApi 的 `module/rep_ugc_user_collect_vip.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "activityId": query.or("activityId", json!("5001")) }));
    request
        .request("/api/rep/ugc/user/collect-vip", data, create_option(&query, "eapi"))
        .await
}
