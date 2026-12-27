//! 移植自 NeteaseCloudMusicApi 的 `module/event_privacy.js`。
use crate::util::index::{js_number_from_str, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let event_id = query.get("evId").unwrap_or("").trim().to_string();
    let raw_privacy = query.get("privacy").unwrap_or("").trim().to_string();
    let privacy_num = js_number_from_str(&raw_privacy);
    let privacy_ok = !raw_privacy.is_empty()
        && privacy_num.is_finite()
        && privacy_num.fract() == 0.0
        && matches!(privacy_num, x if x == 0.0 || x == 1.0 || x == 2.0 || x == 6.0);
    let valid = !event_id.is_empty() && privacy_ok;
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
    let privacy_i = privacy_num as i64;
    let data = obj(json!({ "eventId": event_id, "privacy": privacy_i }));
    request.request("/api/event/privacy/op", data, create_option(&query, "")).await
}
