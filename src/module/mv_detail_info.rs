//! 移植自 NeteaseCloudMusicApi 的 `module/mv_detail_info.js`。
//! MV 点赞转发评论数数据。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "threadid": format!("R_MV_5_{}", query.js("mvid")),
        "composeliked": true,
    }));
    request
        .request("/api/comment/commentthread/info", data, create_option(&query, "weapi"))
        .await
}
