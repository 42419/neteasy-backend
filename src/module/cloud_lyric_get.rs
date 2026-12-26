//! 移植自 NeteaseCloudMusicApi 的 `module/cloud_lyric_get.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "userId": query.val("uid"),
        "songId": query.val("sid"),
        "lv": -1,
        "kv": -1,
    }));
    request.request("/api/cloud/lyric/get", data, create_option(&query, "eapi")).await
}
