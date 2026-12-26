//! 移植自 NeteaseCloudMusicApi 的 `module/middle_play_lottery_remain_chance.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "activityId": query.or("activityId", json!("6501202")) }));
    request
        .request("/api/middle/play/lottery/remain/chance", data, create_option(&query, "eapi"))
        .await
}
