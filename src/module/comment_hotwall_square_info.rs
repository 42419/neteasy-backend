//! 移植自 NeteaseCloudMusicApi 的 `module/comment_hotwall_square_info.js`。
//! 热评墙广场信息。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/comment/hotwall/today/squareinfo/get",
            obj(json!({})),
            create_option(&query, "weapi"),
        )
        .await
}
