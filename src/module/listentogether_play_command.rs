//! 移植自 NeteaseCloudMusicApi 的 `module/listentogether_play_command.js`。
use crate::util::index::{obj, strip_null, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let info = strip_null(json!({
        "commandType": query.val("commandType"),
        "progress": query.or("progress", json!(0)),
        "playStatus": query.val("playStatus"),
        "formerSongId": query.val("formerSongId"),
        "targetSongId": query.val("targetSongId"),
        "clientSeq": query.val("clientSeq"),
    }));
    let data = obj(json!({
        "roomId": query.val("roomId"),
        "commandInfo": serde_json::to_string(&info).unwrap_or_default(),
    }));
    request
        .request("/api/listen/together/play/command/report", data, create_option(&query, ""))
        .await
}
