//! 移植自 NeteaseCloudMusicApi 的 `module/yunbei_sign.js`。
use crate::util::index::Query;
use crate::util::option::create_option_with;
use crate::util::request::{AnswerResult, Request};
use serde_json::Map;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request("/api/pointmall/user/sign", Map::new(), create_option_with(&query, "xeapi", "android"))
        .await
}
