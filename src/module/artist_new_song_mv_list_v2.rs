//! 移植自 NeteaseCloudMusicApi 的 `module/artist_new_song_mv_list_v2.js`。
//! 关注歌手的新歌曲和 MV。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let first_request = query
        .get("firstRequest")
        .map(|s| serde_json::Value::String(s.to_string()))
        .unwrap_or(json!(true));
    let data = obj(json!({
        "startTimestamp": query.or("startTimestamp", query.or("before", json!(crate::util::index::now_ms() as i64))),
        "sourceType": query.or("sourceType", json!(1)),
        "limit": query.or("limit", json!(10)),
        "firstRequest": first_request,
    }));
    request
        .request(
            "/api/sub/artist/new/works/song-mv/list/v2",
            data,
            create_option(&query, "eapi"),
        )
        .await
}
