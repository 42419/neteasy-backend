//! 移植自 NeteaseCloudMusicApi 的 `module/cloud_upload_complete.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let missing = ["songId", "resourceId", "md5", "filename"]
        .iter()
        .any(|k| query.truthy(k).is_none());
    if missing {
        return Err(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少必要参数: songId, resourceId, md5, filename" }),
            vec![],
        ));
    }
    let filename = query.get("filename").unwrap_or("").to_string();
    let song_name = query.truthy("song").map(str::to_string).unwrap_or_else(|| {
        match filename.rfind('.') {
            Some(pos) if pos + 1 < filename.len() => filename[..pos].to_string(),
            _ => filename.clone(),
        }
    });
    let bitrate = query.get("bitrate").unwrap_or("999000");
    let info_data = obj(json!({
        "md5": query.get("md5"),
        "songid": query.get("songId"),
        "filename": filename,
        "song": song_name,
        "album": query.truthy("album").unwrap_or("未知专辑"),
        "artist": query.truthy("artist").unwrap_or("未知艺术家"),
        "bitrate": bitrate,
        "resourceId": query.get("resourceId"),
    }));
    let res2 = request
        .request("/api/upload/cloud/info/v2", info_data, create_option(&query, ""))
        .await?;
    if res2.body.get("code").and_then(Value::as_i64) != Some(200) {
        let detail = res2.body.clone();
        let truthy = |v: &Value| match v {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
            Value::String(s) => !s.is_empty(),
            _ => true,
        };
        let code = detail
            .get("code")
            .filter(|v| truthy(v))
            .cloned()
            .unwrap_or(json!(500));
        let msg = detail
            .get("msg")
            .filter(|v| truthy(v))
            .cloned()
            .unwrap_or(json!("上传云盘信息失败"));
        let status = if res2.status == 0 { 500 } else { res2.status };
        return Err(Answer::new(status, json!({ "code": code, "msg": msg, "detail": detail }), vec![]));
    }
    let song_id = res2.body.get("songId").cloned().unwrap_or(Value::Null);
    let res3 = request
        .request(
            "/api/cloud/pub/v2",
            obj(json!({ "songid": song_id })),
            create_option(&query, ""),
        )
        .await?;
    let mut data = Map::new();
    data.insert("songId".into(), song_id);
    if let Value::Object(m) = res3.body {
        for (k, v) in m { data.insert(k, v); }
    }
    Ok(Answer::new(
        200,
        json!({ "code": 200, "data": Value::Object(data) }),
        res2.cookie,
    ))
}
