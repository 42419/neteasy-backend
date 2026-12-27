//! 移植自 NeteaseCloudMusicApi 的 `module/yunbei_task_finish.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "userTaskId": query.val("userTaskId"),
        "depositCode": query.or("depositCode", json!("0")),
    }));
    request
        .request("/api/usertool/task/point/receive", data, create_option(&query, "weapi"))
        .await
}
