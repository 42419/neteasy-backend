//! 移植自 NeteaseCloudMusicApi 的 `module/musician_play_trend.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "startTime": query.val("startTime"),
        "endTime": query.val("endTime"),
    }));
    request
        .request("/api/creator/musician/play/count/statistic/data/trend/get", data, create_option(&query, "weapi"))
        .await
}
