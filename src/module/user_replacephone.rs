//! 移植自 NeteaseCloudMusicApi 的 `module/user_replacephone.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "phone": query.val("phone"),
        "captcha": query.val("captcha"),
        "oldcaptcha": query.val("oldcaptcha"),
        "countrycode": query.or("countrycode", json!("86")),
    }));
    request
        .request("/api/user/replaceCellphone", data, create_option(&query, "weapi"))
        .await
}
