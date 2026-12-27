//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_tracks.js`。
//! 往歌单里添加 / 删除歌曲（写操作）：`op` 是 `add` 或 `del`，`pid` 是歌单 id，`tracks` 是逗号分隔的歌曲 id。
//!
//! 与上游一致的两个特点：
//! 1. 成功时返回的 `body` 是个嵌套结构 `{ status, body: <网易云的返回>, cookie }`（上游写的是 `body: { ...res }`），
//!    取网易云的返回要用 `body.body`；
//! 2. 歌曲已经在歌单里（网易云返回 512）时，把每个 id 重复一遍再请求一次。
use crate::util::index::{obj, Data, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{json, Value};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    // 上游：query.tracks.split(',')；没传 tracks 会抛 TypeError（对外表现为 404）
    let Some(Value::String(tracks_param)) = query.value("tracks") else {
        // 缺失或非字符串时 .split 抛 TypeError（对外表现为 404）
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let tracks: Vec<&str> = tracks_param.split(',').collect();
    let build = |ids: &[&str]| -> Data {
        obj(json!({
            "op": query.val("op"),
            "pid": query.val("pid"),
            "trackIds": serde_json::to_string(ids).unwrap_or_default(),
            "imme": "true",
        }))
    };
    match request
        .request("/api/playlist/manipulate/tracks", build(&tracks), create_option(&query, ""))
        .await
    {
        Ok(res) => Ok(Answer::new(
            200,
            json!({ "status": res.status, "body": res.body, "cookie": res.cookie }),
            vec![],
        )),
        Err(err) => {
            if err.body.get("code").and_then(Value::as_i64) == Some(512) {
                // 歌曲已在歌单里：每个 id 重复一遍再请求一次
                let doubled: Vec<&str> = tracks.iter().chain(tracks.iter()).copied().collect();
                request
                    .request("/api/playlist/manipulate/tracks", build(&doubled), create_option(&query, ""))
                    .await
            } else {
                // 其他错误：HTTP 200，body 放错误内容
                Ok(Answer::new(200, err.body, vec![]))
            }
        }
    }
}
