//! 移植自 NeteaseCloudMusicApi 的 `module/song_url.js`。
//! 歌曲链接（按请求的 id 顺序返回）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let id_str = query.get("id").unwrap_or("undefined");
    let ids: Vec<String> = id_str.split(',').map(|s| s.to_string()).collect();
    let br = query
        .truthy("br")
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(999000);
    let data = obj(json!({
        "ids": serde_json::to_string(&ids).unwrap_or_else(|_| "[]".into()),
        "br": br,
    }));
    let res = request
        .request("/api/song/enhance/player/url", data, create_option(&query, ""))
        .await?;
    let mut result = res
        .body
        .get("data")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    result.sort_by_key(|item| {
        let id = item.get("id").map(crate::util::index::js_string).unwrap_or_default();
        ids.iter().position(|x| *x == id).unwrap_or(usize::MAX)
    });
    Ok(crate::util::request::Answer::new(
        200,
        json!({ "code": 200, "data": result }),
        vec![],
    ))
}
