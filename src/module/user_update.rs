//! 移植自 NeteaseCloudMusicApi 的 `module/user_update.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "birthday": query.val("birthday"),
        "city": query.val("city"),
        "gender": query.val("gender"),
        "nickname": query.val("nickname"),
        "province": query.val("province"),
        "signature": query.val("signature"),
    }));
    request
        .request("/api/user/profile/update", data, create_option(&query, ""))
        .await
}
