//! 移植自 NeteaseCloudMusicApi 的 `module/get_userids.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "nicknames": query.val("nicknames") }));
    request
        .request("/api/user/getUserIds", data, create_option(&query, "weapi"))
        .await
}
