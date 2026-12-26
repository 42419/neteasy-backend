//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_import_task_status.js`。
//! 歌单导入任务状态。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "taskIds": json!([query.val("id")]).to_string() }));
    request
        .request("/api/playlist/import/task/status/v2", data, create_option(&query, ""))
        .await
}
