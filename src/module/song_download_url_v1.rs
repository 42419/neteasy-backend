//! 移植自 NeteaseCloudMusicApi 的 `module/song_download_url_v1.js`。
//! 歌曲下载地址。`level`：standard、exhigh、lossless、hires、jyeffect、vivid、jymaster、sky（上游不校验取值）。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = obj(json!({
        "id": query.val("id"),
        "immerseType": "c51",
        "level": query.val("level"),
    }));
    let mut options = create_option(&query, "");
    // 上游：level 为 vivid 时，cookie 改成 os=android、appver=9.5.61
    if query.get("level") == Some("vivid") {
        options.cookie.insert("os".into(), "android".into());
        options.cookie.insert("appver".into(), "9.5.61".into());
    }
    request.request("/api/song/enhance/download/url/v1", data, options).await
}
