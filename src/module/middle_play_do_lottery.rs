//! 移植自 NeteaseCloudMusicApi 的 `module/middle_play_do_lottery.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option_with;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "activityId": query.or("activityId", json!("6501202")),
        "drawCount": query.or("drawCount", json!("1")),
    }));
    request
        .request("/api/middle/play/do/lottery", data, create_option_with(&query, "eapi", "android"))
        .await
}
