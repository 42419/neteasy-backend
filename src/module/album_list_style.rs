//! 移植自 NeteaseCloudMusicApi 的 `module/album_list_style.js`。
//! 数字专辑-语种风格馆。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "limit": query.or("limit", json!(10)),
        "offset": query.or("offset", json!(0)),
        "total": true,
        "area": query.or("area", json!("Z_H")),
    }));
    request.request("/api/vipmall/appalbum/album/style", data, create_option(&query, "weapi")).await
}
