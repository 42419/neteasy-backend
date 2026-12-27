//! 移植自 NeteaseCloudMusicApi 的 `module/song_monthdownlist.js`。
//! 会员本月下载歌曲记录。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!("20")),
        "offset": query.or("offset", json!("0")),
        "total": "true",
    }));
    request.request("/api/member/song/monthdownlist", data, create_option(&query, "")).await
}
