//! 移植自 NeteaseCloudMusicApi 的 `module/album_privilege.js`。
//! 获取专辑歌曲的音质。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({ "id": query.val("id") }));
    request.request("/api/album/privilege", data, create_option(&query, "")).await
}
