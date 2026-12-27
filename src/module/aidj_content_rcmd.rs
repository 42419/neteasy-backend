//! 移植自 NeteaseCloudMusicApi 的 `module/aidj_content_rcmd.js`。
use crate::util::index::{now_ms, obj, Query};
use crate::util::option::create_option;
use crate::util::request::{AnswerResult, Request};
use serde_json::json;

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let mut ext = serde_json::Map::new();
    if let Some(lat) = query.get("latitude") {
        let time = (now_ms() / 1000) as u64;
        // JSON.stringify 会省略 undefined 的 lon；只有显式传了 longitude 才写入
        let mut lbs = serde_json::Map::new();
        lbs.insert("lat".into(), json!(lat));
        if let Some(lon) = query.get("longitude") {
            lbs.insert("lon".into(), json!(lon));
        }
        lbs.insert("time".into(), json!(time));
        ext.insert(
            "lbsInfoList".into(),
            json!([serde_json::Value::Object(lbs)]),
        );
    }
    ext.insert("noAidjToAidj".into(), json!(false));
    ext.insert("lastRequestTimestamp".into(), json!(now_ms() as u64));
    ext.insert("listenedTs".into(), json!(false));
    let data = obj(json!({ "extInfo": serde_json::to_string(&ext).unwrap_or_default() }));
    request
        .request("/api/aidj/content/rcmd/info", data, create_option(&query, ""))
        .await
}
