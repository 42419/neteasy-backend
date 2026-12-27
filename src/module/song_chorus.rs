//! 移植自 NeteaseCloudMusicApi 的 `module/song_chorus.js`。
//! 歌曲的副歌 / 高潮片段位置（进度条上的标记）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：ids: JSON.stringify([query.id])；id 没传时是 "[null]"
    let ids = serde_json::to_string(&[query.value("id").unwrap_or(serde_json::Value::Null)])
        .unwrap_or_default();
    let data = obj(json!({ "ids": ids }));
    request.request("/api/song/chorus", data, create_option(&query, "")).await
}
