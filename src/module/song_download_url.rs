//! 移植自 NeteaseCloudMusicApi 的 `module/song_download_url.js`。
//! 获取客户端歌曲下载链接。
use crate::util::index::{js_parse_int_or, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let br = js_parse_int_or(query.truthy_value("br").as_ref(), 999000.0);
    let data = obj(json!({ "id": query.val("id"), "br": br }));
    request.request("/api/song/enhance/download/url", data, create_option(&query, "")).await
}
