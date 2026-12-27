//! 移植自 NeteaseCloudMusicApi 的 `module/deviceinfo_center_upload.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let device_name = query
        .truthy("deviceName")
        .or_else(|| query.truthy("name"))
        .unwrap_or("")
        .trim()
        .to_string();
    if device_name.is_empty() {
        return Err(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少必要参数: deviceName" }),
            vec![],
        ));
    }
    let data = obj(json!({ "deviceName": device_name }));
    request
        .request("/api/deviceinfo/center/upload", data, create_option(&query, "eapi"))
        .await
}
