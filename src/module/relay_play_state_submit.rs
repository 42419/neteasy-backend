//! 移植自 NeteaseCloudMusicApi 的 `module/relay_play_state_submit.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use rand::Rng;
use serde_json::json;

fn generate_session_id() -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::thread_rng();
    (0..12)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let Some(id) = query.truthy("id") else {
        return Err(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少必要参数：id" }),
            vec![],
        ));
    };
    let progress_raw = query.get("progress").unwrap_or("0").trim();
    let progress = progress_raw
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .unwrap_or(0.0);
    let progress_val = if progress == 0.0 {
        json!(0)
    } else if progress.fract() == 0.0 {
        json!(progress as i64)
    } else {
        json!(progress)
    };
    let session_id = query
        .truthy("sessionId")
        .map(str::to_string)
        .unwrap_or_else(generate_session_id);
    let req = crate::util::index::strip_null(json!({
        "resource": {
            "id": id,
            "type": query.get("type").unwrap_or("song"),
        },
        "progress": progress_val,
        "sessionId": session_id,
        "playMode": query.get("playMode").unwrap_or("list_loop"),
    }));
    let data = obj(json!({ "playStateSubmitReq": serde_json::to_string(&req).unwrap_or_default() }));
    request
        .request("/api/relay/play/state/submit", data, create_option(&query, "weapi"))
        .await
}
