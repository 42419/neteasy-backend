//! 移植自 NeteaseCloudMusicApi 的 `module/user_event.js`。
//! 某个用户发布的动态（`uid`）。翻页用 `lasttime`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

fn build_data(query: &Query) -> crate::util::index::Data {
    // 上游用的是 `??`：只有 undefined/null 才回退默认值，空字符串/0/false 都保留。
    obj(json!({
        "getcounts": true,
        "time": query
            .value("lasttime")
            .filter(|v| !v.is_null())
            .unwrap_or_else(|| json!(-1)),
        "limit": query
            .value("limit")
            .filter(|v| !v.is_null())
            .unwrap_or(json!(30)),
        "total": false,
        "fromRN": "true",
    }))
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let data = build_data(&query);
    request
        .request(&format!("/api/event/get/{}", query.js("uid")), data, create_option(&query, ""))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn nullish_coalescing_only_falls_back_for_null_and_missing() {
        let mut q = Query::default();
        q.raw_body.insert("lasttime".into(), Value::Null);
        q.raw_body.insert("limit".into(), Value::Null);
        let data = build_data(&q);
        assert_eq!(data["time"], json!(-1));
        assert_eq!(data["limit"], json!(30));

        let mut q = Query::default();
        q.raw_body.insert("lasttime".into(), json!(""));
        q.raw_body.insert("limit".into(), json!(false));
        let data = build_data(&q);
        assert_eq!(data["time"], json!(""));
        assert_eq!(data["limit"], json!(false));
    }
}
