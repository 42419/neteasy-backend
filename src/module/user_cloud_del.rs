//! 移植自 NeteaseCloudMusicApi 的 `module/user_cloud_del.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::{Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let id = query.val("id").unwrap_or(Value::Null);
    let data = obj(json!({ "songIds": [id] }));
    request.request("/api/cloud/del", data, create_option(&query, "weapi")).await
}
