//! 移植自 NeteaseCloudMusicApi 的 `module/device_list.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "excStatus": "9" }));
    request
        .request("/api/middle/user/device/list", data, create_option(&query, "eapi"))
        .await
}
