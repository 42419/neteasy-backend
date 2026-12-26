//! 移植自 NeteaseCloudMusicApi 的 `module/song_cloud_download.js`。
//! 从云盘获取歌曲下载链接。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songId": query.val("id") }));
    request.request("/api/cloud/dowonload", data, create_option(&query, "eapi")).await
}
