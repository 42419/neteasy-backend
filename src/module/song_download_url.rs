//! 移植自 NeteaseCloudMusicApi 的 `module/song_download_url.js`。
//! 获取客户端歌曲下载链接。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let br = query
        .truthy("br")
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(999000);
    let data = obj(json!({ "id": query.val("id"), "br": br }));
    request.request("/api/song/enhance/download/url", data, create_option(&query, "")).await
}
