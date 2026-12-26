//! 移植自 NeteaseCloudMusicApi 的 `module/recommend_category_set.js`。
//! 每日风格推荐场景配置设置（写操作）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

fn js_number(s: &str) -> serde_json::Value {
    let t = s.trim();
    if t.is_empty() {
        return json!(0);
    }
    match t.parse::<f64>() {
        Ok(n) if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 => json!(n as i64),
        Ok(n) => json!(n),
        Err(_) => serde_json::Value::Null,
    }
}
pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let tag_ids: Vec<serde_json::Value> = query
        .get("tags")
        .unwrap_or("undefined")
        .split(',')
        .map(js_number)
        .collect();
    let category = js_number(query.get("category").unwrap_or("undefined"));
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
