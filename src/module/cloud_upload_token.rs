//! 移植自 NeteaseCloudMusicApi 的 `module/cloud_upload_token.js`。
use crate::util::index::{obj, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Map, Value, json};
use std::time::Duration;

fn dot_ext(filename: &str) -> String {
    if filename.contains('.') {
        filename.rsplit('.').next().unwrap_or("mp3").to_string()
    } else {
        "mp3".to_string()
    }
}

fn sanitize(filename: &str) -> String {
    let base = match filename.rfind('.') {
        Some(pos) if pos + 1 < filename.len() => &filename[..pos],
        _ => filename,
    };
    base.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '.' { '_' } else { c })
        .collect()
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    if ["md5", "fileSize", "filename"].iter().any(|k| query.truthy(k).is_none()) {
        return Err(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少必要参数: md5, fileSize, filename" }),
            vec![],
        ));
    }
    let filename = query.get("filename").unwrap_or("").to_string();
    let md5 = query.get("md5").unwrap_or("").to_string();
    let file_size = query.get("fileSize").unwrap_or("").to_string();
    let bitrate = query.get("bitrate").unwrap_or("999000");
    let ext = dot_ext(&filename);
    let check_res = request
        .request(
            "/api/cloud/upload/check",
            obj(json!({
                "bitrate": bitrate,
                "ext": "",
                "length": file_size,
                "md5": md5,
                "songId": "0",
                "version": 1,
            })),
            create_option(&query, ""),
        )
        .await?;
    let bucket = "jd-musicrep-privatecloud-audio-public";
    let token_res = request
        .request(
            "/api/nos/token/alloc",
            obj(json!({
                "bucket": bucket,
                "ext": ext,
                "filename": sanitize(&filename),
                "local": false,
                "nos_product": 3,
                "type": "audio",
                "md5": md5,
            })),
            create_option(&query, "weapi"),
        )
        .await?;
    let result = token_res.body.get("result").cloned().filter(|v| !v.is_null());
    let object_key = result
        .as_ref()
        .and_then(|r| r.get("objectKey"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if result.is_none() || object_key.is_empty() {
        return Err(Answer::new(
            500,
            json!({ "code": 500, "msg": "获取上传token失败", "detail": token_res.body }),
            vec![],
        ));
    }
    let lbs_url = format!("https://wanproxy.127.net/lbs?version=1.0&bucketname={bucket}");
    let lbs_res = request
        .http()
        .get(&lbs_url)
        .timeout(Duration::from_secs(10))
        .send()
        .await;
    let lbs = match lbs_res {
        Ok(r) if r.status().is_success() => r.json::<Value>().await.map_err(|e| {
            Answer::new(500, json!({ "code": 500, "msg": "获取上传服务器地址失败", "detail": e.to_string() }), vec![])
        })?,
        Ok(r) => {
            return Err(Answer::new(
                500,
                json!({ "code": 500, "msg": "获取上传服务器地址失败", "detail": format!("Request failed with status code {}", r.status().as_u16()) }),
                vec![],
            ));
        }
        Err(e) => {
            return Err(Answer::new(
                500,
                json!({ "code": 500, "msg": "获取上传服务器地址失败", "detail": e.to_string() }),
                vec![],
            ));
        }
    };
    let upload_base = lbs
        .get("upload")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_str);
    let Some(upload_base) = upload_base else {
        return Err(Answer::new(
            500,
            json!({ "code": 500, "msg": "获取上传服务器地址无效", "detail": lbs }),
            vec![],
        ));
    };
    let result = result.unwrap_or(Value::Null);
    let upload_url = format!(
        "{upload_base}/{bucket}/{}?offset=0&complete=true&version=1.0",
        object_key.replace('/', "%2F")
    );
    let mut data = Map::new();
    for (key, value) in [
        ("needUpload", check_res.body.get("needUpload")),
        ("songId", check_res.body.get("songId")),
        ("uploadToken", result.get("token")),
        ("objectKey", result.get("objectKey")),
        ("resourceId", result.get("resourceId")),
    ] {
        if let Some(v) = value {
            data.insert(key.into(), v.clone());
        }
    }
    data.insert("uploadUrl".into(), json!(upload_url));
    data.insert("bucket".into(), json!(bucket));
    data.insert("md5".into(), json!(md5));
    data.insert("fileSize".into(), json!(file_size));
    data.insert("filename".into(), json!(filename));
    Ok(Answer::new(200, json!({ "code": 200, "data": data }), check_res.cookie))
}
