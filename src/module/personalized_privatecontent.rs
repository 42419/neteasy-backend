//! 移植自 NeteaseCloudMusicApi 的 `module/personalized_privatecontent.js`。
//! 独家放送。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/personalized/privatecontent",
            obj(json!({})),
            create_option(&query, "weapi"),
        )
        .await
}
