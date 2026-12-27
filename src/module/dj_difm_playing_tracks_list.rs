//! 移植自 NeteaseCloudMusicApi 的 `module/dj_difm_playing_tracks_list.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(5)),
        "source": query.or("source", json!(0)),
        "channelId": query.val("channelId"),
    }));
    request
        .request("/api/dj/difm/playing/tracks/list", data, create_option(&query, ""))
        .await
}
