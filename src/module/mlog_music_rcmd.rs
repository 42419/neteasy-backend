//! 移植自 NeteaseCloudMusicApi 的 `module/mlog_music_rcmd.js`。
use crate::util::index::{obj, strip_null, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let ext = strip_null(json!({ "songId": query.val("songid") }));
    let data = obj(json!({
        "id": query.or("mvid", json!(0)),
        "type": 2,
        "rcmdType": 20,
        "limit": query.or("limit", json!(10)),
        "extInfo": serde_json::to_string(&ext).unwrap_or_default(),
    }));
    request
        .request("/api/mlog/rcmd/feed/list", data, create_option(&query, ""))
        .await
}
