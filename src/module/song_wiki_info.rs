//! 移植自 NeteaseCloudMusicApi 的 `module/song_wiki_info.js`。
//! 歌曲百科。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut playing = serde_json::Map::new();
    if let Some(id) = query.value("id") {
        playing.insert("current".into(), id);
    }
    playing.insert("scene".into(), json!("songWiki"));
    let ext = json!({ "states": { "playingResource": playing } });
    let data = obj(json!({
        "extJson": ext.to_string(),
        "positionCode": "songWikiMainPosition",
    }));
    request
        .request(
            "/api/link/page/parent/relation/construct/info",
            data,
            create_option(&query, "eapi"),
        )
        .await
}
