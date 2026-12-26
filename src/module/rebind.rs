//! 移植自 NeteaseCloudMusicApi 的 `module/rebind.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "captcha": query.val("captcha"),
        "phone": query.val("phone"),
        "oldcaptcha": query.val("oldcaptcha"),
        "ctcode": query.or("ctcode", json!("86")),
    }));
    request
        .request("/api/user/replaceCellphone", data, create_option(&query, "weapi"))
        .await
}
