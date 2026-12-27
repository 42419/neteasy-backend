//! 移植自 NeteaseCloudMusicApi 的 `module/top_song.js`。
//! 新歌速递（type: 0 全部/7 华语/96 欧美/8 日本/16 韩国）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "areaId": query.or("type", json!(0)),
        "total": true,
    }));
    request
        .request("/api/v1/discovery/new/songs", data, create_option(&query, "weapi"))
        .await
}
