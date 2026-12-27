//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_import_task_status.js`。
//! 歌单导入任务状态。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游 JSON.stringify([query.id])：undefined 在数组里变成 null，显式 null 同样是 null。
    let id = query.value("id").unwrap_or(serde_json::Value::Null);
    let data = obj(json!({ "taskIds": json!([id]).to_string() }));
    request
        .request("/api/playlist/import/task/status/v2", data, create_option(&query, ""))
        .await
}
