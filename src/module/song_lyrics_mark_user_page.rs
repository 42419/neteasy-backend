//! 移植自 NeteaseCloudMusicApi 的 `module/song_lyrics_mark_user_page.js`。
//! 我的歌词本。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(10)),
        "offset": query.or("offset", json!(0)),
    }));
    request
        .request("/api/song/play/lyrics/mark/user/page", data, create_option(&query, ""))
        .await
}
