//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_category_set.js`。
//! 每日风格推荐场景配置设置（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

use crate::util::index::{js_number_to_json, js_number_value, js_string};
use serde_json::Value;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let tags_value = query
        .value("tags")
        .unwrap_or_else(|| json!("undefined"));
    let tag_ids: Vec<Value> = js_string(&tags_value)
        .split(',')
        .map(|part| {
            js_number_to_json(js_number_value(&Value::String(part.to_string())))
        })
        .collect();
    let category = match query.value("category") {
        Some(v) => js_number_to_json(js_number_value(&v)),
        None => Value::Null,
    };
    let tags = json!({ "tagIds": tag_ids, "categoryId": category });
    let data = obj(json!({ "tags": tags.to_string() }));
    request
        .request(
            "/api/homepage/daily/song/tag/save",
            data,
            create_option(&query, "xeapi"),
        )
        .await
}
