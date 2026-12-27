//! 移植自 NeteaseCloudMusicApi 的 `module/inner_version.js`。
use crate::util::index::Query;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(_query: Query, _request: &Request) -> AnswerResult {
    Ok(Answer::new(
        200,
        json!({ "code": 200, "data": { "version": "4.42.1" } }),
        vec![],
    ))
}
