//! 移植自 NeteaseCloudMusicApi 的 `module/verify_qrcodestatus.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "qrCode": query.val("qr") }));
    request
        .request("/api/frontrisk/verify/qrcodestatus", data, create_option(&query, "weapi"))
        .await
}
