//! 移植自 NeteaseCloudMusicApi 的 `module/cloud_match.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "userId": query.val("uid"),
        "songId": query.val("sid"),
        "adjustSongId": query.val("asid"),
    }));
    request
        .request("/api/cloud/user/song/match", data, create_option(&query, "weapi"))
        .await
}
