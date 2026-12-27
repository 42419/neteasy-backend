//! 移植自 NeteaseCloudMusicApi 的 `module/top_list.js`。
//! 排行榜（只支持 id 调用，idx 方式返回 500）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    if query.truthy("idx").is_some() {
        return Ok(crate::util::request::Answer::new(
            500,
            json!({ "code": 500, "msg": "不支持此方式调用,只支持id调用" }),
            vec![],
        ));
    }
    let data = obj(json!({
        "id": query.val("id"),
        "n": "500",
        "s": "0",
    }));
    request
        .request("/api/playlist/v4/detail", data, create_option(&query, ""))
        .await
}
