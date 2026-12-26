//! 移植自 NeteaseCloudMusicApi 的 `module/yunbei_task_finish_v1.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "yunbeiAmount": query.or("yunbeiAmount", json!(150)) }));
    request
        .request("/api/ad/power/yunbei/distribution/create", data, create_option(&query, "weapi"))
        .await
}
