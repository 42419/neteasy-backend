//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_category_configs.js`。
//! 每日风格推荐场景配置列表。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    request
        .request(
            "/api/homepage/daily/song/config/get",
            obj(json!({})),
            create_option(&query, "xeapi"),
        )
        .await
}
