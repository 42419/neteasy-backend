//! 移植自 NeteaseCloudMusicApi 的 `module/song_simi_get.js`。
//! 插播相似歌曲。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "positionCode": "toolBarRcmdSong",
        "resourceId": query.val("id"),
        "resourceType": "song",
    }));
    request
        .request("/api/link/position/show/resource", data, create_option(&query, "eapi"))
        .await
}
