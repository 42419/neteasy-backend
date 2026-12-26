//! 移植自 NeteaseCloudMusicApi 的 `module/chart_song_detail.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "chartCode": query.val("chartCode"),
        "targetId": query.val("targetId"),
        "targetType": query.val("targetType"),
    }));
    request.request("/api/chart/song/detail", data, create_option(&query, "")).await
}
