//! `/song/url/match`：网易云歌曲解灰（适配 SPlayer 的 UNM-Server）。
use crate::util::index::Query;
use crate::util::request::AnswerResult;
use crate::util::request::{Answer, Request};
use crate::util::unblock;
use serde_json::json;

pub async fn handle(query: Query, _request: &Request) -> AnswerResult {
    let id = query.get("id");
    let source = query.get("source");
    let found = match id {
        Some(id) => unblock::match_url(id, source).await,
        None => None,
    };
    if let Some(url) = found {
        log::info!("开始解灰 {:?} {}", id, url);
        let use_proxy = std::env::var("ENABLE_PROXY").unwrap_or_else(|_| "false".into());
        let proxy_url = if url.contains("kuwo") {
            if use_proxy == "true" {
                let proxy = std::env::var("PROXY_URL").unwrap_or_else(|_| "undefined".into());
                format!("{proxy}{url}")
            } else {
                url.clone()
            }
        } else {
            String::new()
        };
        Ok(Answer::new(
            200,
            json!({ "code": 200, "data": url, "proxyUrl": proxy_url }),
            vec![],
        ))
    } else {
        Ok(Answer::new(
            500,
            json!({
                "code": 500,
                "msg": "Cannot read properties of null (reading 'url')",
                "data": [],
            }),
            vec![],
        ))
    }
}
