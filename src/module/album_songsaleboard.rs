//! 移植自 NeteaseCloudMusicApi 的 `module/album_songsaleboard.js`。
//! 数字专辑&数字单曲-榜单。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let sale_type = query.truthy("type").unwrap_or("daily");
    let mut data = obj(json!({ "albumType": query.or("albumType", json!(0)) }));
    if sale_type == "year" {
        data.insert("year".into(), query.val("year").unwrap_or(serde_json::Value::Null));
    }
    request
        .request(
            &format!("/api/feealbum/songsaleboard/{sale_type}/type"),
            data,
            create_option(&query, "weapi"),
        )
        .await
}
