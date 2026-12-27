//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_category_songs.js`。
//! 每日推荐风格歌曲。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/homepage/category/daily/song/list",
            obj(json!({})),
            create_option(&query, "xeapi"),
        )
        .await
}
