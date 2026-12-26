//! 移植自 NeteaseCloudMusicApi 的 `module/song_copyright_rcmd.js`。
//! 灰色歌曲的其他版本推荐。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "songid": query.or("songid", query.val("id").unwrap_or(serde_json::Value::Null)) }));
    request.request("/api/song/copyright/rcmd", data, create_option(&query, "eapi")).await
}
