//! 移植自 NeteaseCloudMusicApi 的 `module/broadcast_sub.js`。
use crate::util::index::{js_loose_eq_int, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let t_is_one = query
        .get("t")
        .map(|s| js_loose_eq_int(s, 1.0))
        .unwrap_or(false);
    let cancel_collect = if t_is_one { "false" } else { "true" };
    let data = obj(json!({
        "contentType": "BROADCAST",
        "contentId": query.val("id"),
        "cancelCollect": cancel_collect,
    }));
    request.request("/api/content/interact/collect", data, create_option(&query, "")).await
}
