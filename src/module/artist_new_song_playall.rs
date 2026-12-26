//! 移植自 NeteaseCloudMusicApi 的 `module/artist_new_song_playall.js`。
//! 所有关注歌手最近的 50 首新歌。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/sub/artist/new/works/song/playall",
            obj(json!({})),
            create_option(&query, "eapi"),
        )
        .await
}
