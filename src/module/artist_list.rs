//! 移植自 NeteaseCloudMusicApi 的 `module/artist_list.js`。
//! 歌手分类（type 1 男/2 女/3 乐队；area；initial a-z）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let initial = match query.get("initial") {
        None => serde_json::Value::Null,
        Some(s) if !s.trim().is_empty() && s.trim().parse::<f64>().is_err() => {
            let c = s.to_uppercase().encode_utf16().next();
            c.map(|c| json!(c)).unwrap_or(serde_json::Value::Null)
        }
        Some(s) => json!(s),
    };
    let data = obj(json!({
        "initial": initial,
        "offset": query.or("offset", json!(0)),
        "limit": query.or("limit", json!(30)),
        "total": true,
        "type": query.or("type", json!("1")),
        "area": query.val("area"),
    }));
    request.request("/api/v1/artist/list", data, create_option(&query, "weapi")).await
}
