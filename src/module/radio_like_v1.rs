//! 移植自 NeteaseCloudMusicApi 的 `module/radio_like_v1.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let like = !matches!(query.get("like"), Some("false" | "0"));
    let data = obj(json!({
        "alg": query.or("alg", json!("itembased")),
        "trackId": query.val("id"),
        "like": like,
        "time": query.or("time", json!("3")),
        "source": query.or("source", json!("userfm")),
    }));
    request
        .request("/api/v1/radio/like", data, create_option(&query, "xeapi"))
        .await
}
