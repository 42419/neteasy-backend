//! 移植自 NeteaseCloudMusicApi 的 `module/listentogether_sync_list_command.js`。
use crate::util::index::{obj, strip_null, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let (Some(random), Some(display)) = (query.get("randomList"), query.get("displayList")) else {
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let random_list: Vec<&str> = random.split(',').collect();
    let display_list: Vec<&str> = display.split(',').collect();
    let param = strip_null(json!({
        "commandType": query.val("commandType"),
        "version": [{
            "userId": query.val("userId"),
            "version": query.val("version"),
        }],
        "anchorSongId": "",
        "anchorPosition": -1,
        "randomList": random_list,
        "displayList": display_list,
    }));
    let data = obj(json!({
        "roomId": query.val("roomId"),
        "playlistParam": serde_json::to_string(&param).unwrap_or_default(),
    }));
    request
        .request("/api/listen/together/sync/list/command/report", data, create_option(&query, ""))
        .await
}
