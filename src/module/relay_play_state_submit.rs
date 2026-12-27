//! 移植自 NeteaseCloudMusicApi 的 `module/relay_play_state_submit.js`。
use crate::util::index::{js_number_to_json, js_number_value, js_string, obj, Query};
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
    let Some(id_value) = query.truthy_value("id") else {
        return Err(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少必要参数：id" }),
            vec![],
        ));
    };
    let id = js_string(&id_value);
    let progress_raw = query.value("progress").unwrap_or_else(|| json!(0));
    let progress = js_number_value(&progress_raw);
    let progress_val = if progress == 0.0 || progress.is_nan() {
        json!(0)
    } else {
        js_number_to_json(progress)
    };
    let session_id = query
        .truthy_value("sessionId")
        .unwrap_or_else(|| json!(generate_session_id()));
    let resource_type = query.value("type").unwrap_or_else(|| json!("song"));
    let play_mode = query
        .value("playMode")
        .unwrap_or_else(|| json!("list_loop"));
    let req = json!({
        "resource": {
            "id": id,
            "type": resource_type,
        },
        "progress": progress_val,
        "sessionId": session_id,
        "playMode": play_mode,
    });
    let data = obj(json!({ "playStateSubmitReq": serde_json::to_string(&req).unwrap_or_default() }));
    request
        .request("/api/relay/play/state/submit", data, create_option(&query, "weapi"))
        .await
}
