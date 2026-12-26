//! 移植自 NeteaseCloudMusicApi 的 `module/event_privacy.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let event_id = query.get("evId").unwrap_or("").trim().to_string();
    let raw_privacy = query.get("privacy").unwrap_or("").trim().to_string();
    let privacy = raw_privacy.parse::<f64>().ok().filter(|n| n.fract() == 0.0 && n.is_finite());
    let valid = !event_id.is_empty()
        && !raw_privacy.is_empty()
        && matches!(privacy, Some(n) if matches!(n as i64, 0 | 1 | 2 | 6));
    if !valid {
        return Ok(Answer::new(
            400,
            json!({
                "code": 400,
                "message": "evId is required and privacy must be one of 0, 1, 2, 6",
            }),
            vec![],
        ));
    }
    let data = obj(json!({ "eventId": event_id, "privacy": privacy.unwrap() as i64 }));
    request.request("/api/event/privacy/op", data, create_option(&query, "")).await
}
