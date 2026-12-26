//! 移植自 NeteaseCloudMusicApi 的 `module/artist_mv.js`。
//! 歌手相关 MV。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "artistId": query.val("id"),
        "limit": query.val("limit"),
        "offset": query.val("offset"),
        "total": true,
    }));
    request.request("/api/artist/mvs", data, create_option(&query, "weapi")).await
}
