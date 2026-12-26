//! 移植自 NeteaseCloudMusicApi 的 `module/cellphone_existence_check.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "cellphone": query.val("phone"),
        "countrycode": query.val("countrycode"),
    }));
    request
        .request("/api/cellphone/existence/check", data, create_option(&query, "eapi"))
        .await
}
