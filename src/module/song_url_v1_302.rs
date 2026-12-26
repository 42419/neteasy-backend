//! 移植自 NeteaseCloudMusicApi 的 `module/song_url_v1_302.js`。
//! 获取歌曲下载链接，302 跳转到真实地址（v1）。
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
    if query.get("level") == Some("vivid") {
        options.cookie.insert("os".into(), "android".into());
        options.cookie.insert("appver".into(), "9.5.61".into());
    }
    let response = request
        .request("/api/song/enhance/download/url/v1", data, options.clone())
        .await?;
    let url_of = |body: &serde_json::Value| -> Option<String> {
        body.get("data")
            .and_then(|d| {
                d.get("url")
                    .and_then(serde_json::Value::as_str)
                    .map(|s| s.to_string())
                    .or_else(|| {
                        d.as_array()
                            .and_then(|a| a.first())
                            .and_then(|x| x.get("url"))
                            .and_then(serde_json::Value::as_str)
                            .map(|s| s.to_string())
                    })
            })
            .filter(|s| !s.is_empty())
    };
    if let Some(url) = url_of(&response.body) {
        let mut answer = crate::util::request::Answer::new(302, serde_json::Value::Null, response.cookie);
        answer.redirect_url = Some(url);
        return Ok(answer);
    }
    let level = query.val("level");
    let mut fallback_data = obj(json!({
        "ids": format!("[{}]", query.js("id")),
        "level": level,
        "encodeType": "flac",
    }));
    if query.get("level") == Some("sky") {
        fallback_data.insert("immerseType".into(), json!("c51"));
    }
    if query.get("level") == Some("vivid") {
        fallback_data.insert("encodeType".into(), json!("mp3"));
    }
    let fallback = request
        .request("/api/song/enhance/player/url/v1", fallback_data, options)
        .await?;
    if let Some(url) = url_of(&fallback.body) {
        let mut answer = crate::util::request::Answer::new(302, serde_json::Value::Null, fallback.cookie);
        answer.redirect_url = Some(url);
        return Ok(answer);
    }
    Ok(fallback)
}
