//! 移植自 NeteaseCloudMusicApi 的 `module/device_kickoff.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "key": query.val("deviceKey"),
        "captcha": query.or("captcha", json!("")),
    }));
    request
        .request("/api/middle/user/security/device/kickoff", data, create_option(&query, "eapi"))
        .await
}
