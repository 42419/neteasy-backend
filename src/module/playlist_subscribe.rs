//! 移植自 NeteaseCloudMusicApi 的 `module/playlist_subscribe.js`。
//! 收藏/取消收藏歌单（写操作）。
use crate::util::index::{obj, Query};
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

fn action(query: &Query) -> &'static str {
    // 上游是 `query.t == 1` 的 JS 宽松相等（"01"/"1.0"/true/[1] 都算 1）
    if query.js_loose_eq_int("t", 1.0) {
        "subscribe"
    } else {
        "unsubscribe"
    }
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let action = action(&query);
    let data = obj(json!({ "id": query.val("id") }));
    request
        .request(
            &format!("/api/playlist/{action}"),
            data,
            crate::util::option::create_option_with(&query, "eapi", "android"),
        )
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn t_uses_js_loose_equality() {
        for (raw, want) in [
            (json!(1), "subscribe"),
            (json!("01"), "subscribe"),
            (json!("1.0"), "subscribe"),
            (json!("+1"), "subscribe"),
            (json!("1e0"), "subscribe"),
            (json!(true), "subscribe"),
            (json!([1]), "subscribe"),
            (json!(["1"]), "subscribe"),
            (json!(0), "unsubscribe"),
            (json!(false), "unsubscribe"),
            (json!(null), "unsubscribe"),
            (json!("2"), "unsubscribe"),
            (json!([2]), "unsubscribe"),
        ] {
            let mut q = Query::default();
            q.raw_body.insert("t".into(), raw.clone());
            q.params.insert("t".into(), crate::util::index::js_string(&raw));
            assert_eq!(action(&q), want, "t={raw}");
        }
        let mut q = Query::default();
        q.params.insert("t".into(), "01".into());
        assert_eq!(action(&q), "subscribe");
    }
}
