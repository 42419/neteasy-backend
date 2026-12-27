//! 移植自 NeteaseCloudMusicApi 的 `module/song_url_ncmget.js`。占位接口：返回空数据。
use crate::util::index::Query;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(_query: Query, _request: &Request) -> AnswerResult {
    Ok(Answer::new(200, json!({ "code": 200, "data": [] }), vec![]))
}
