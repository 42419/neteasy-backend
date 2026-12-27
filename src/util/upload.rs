//! 对应 NeteaseCloudMusicApi 的 `plugins/upload.js`、`plugins/songUpload.js`
//! 与 `util/fileHelper.js`。
use crate::util::crypto;
use crate::util::index::{obj, Query, UploadFile};
use crate::util::option::create_option;
use crate::util::request::{Answer, Request};
use serde_json::{json, Value};
use std::time::Duration;

pub fn file_extension(filename: &str) -> String {
    if filename.contains('.') {
        filename.rsplit('.').next().unwrap_or("mp3").to_lowercase()
    } else {
        "mp3".into()
    }
}

pub fn sanitize_filename(filename: &str) -> String {
    if filename.is_empty() {
        return "unknown".into();
    }
    // 对应 filename.replace(/\.[^.]+$/, '').replace(/\s/g, '').replace(/\./g, '_')：
    // 只有最后一段点号后至少有一个非点字符时才剥掉；单独的 "." / "foo." 不剥。
    let no_ext = match filename.rfind('.') {
        Some(i) if i + 1 < filename.len() => &filename[..i],
        _ => filename,
    };
    no_ext
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '.' { '_' } else { c })
        .collect()
}

pub fn file_md5(file: &UploadFile) -> String {
    if !file.md5.is_empty() {
        file.md5.clone()
    } else {
        // Node Buffer.alloc(0) 也是 truthy，会直接 md5 空字节串
        crypto::md5_hex(&file.data)
    }
}

/// 对应 `plugins/upload.js`：上传图片并返回 `{url_pre, imgId}`。
pub async fn upload_image(query: &Query, request: &Request) -> Result<Value, Answer> {
    let Some(file) = query.file("imgFile") else {
        // 上游在读取 query.imgFile.name 时抛 TypeError，对外表现为 404 Not Found。
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let data = obj(json!({
        "bucket": "yyimgs",
        "ext": "jpg",
        "filename": &file.name,
        "local": false,
        "nos_product": 0,
        "return_body": "{\"code\":200,\"size\":\"$(ObjectSize)\"}",
        "type": "other",
    }));
    let res = request
        .request("/api/nos/token/alloc", data, create_option(query, "weapi"))
        .await?;
    let result = &res.body["result"];
    if !result.is_object() {
        return Err(Answer::new(500, Value::Null, vec![]));
    }
    let js_template_string = |v: &Value| -> String {
        match v {
            Value::String(s) => s.clone(),
            Value::Null => "null".into(),
            other => other.to_string(),
        }
    };
    let object_key = match result.get("objectKey") {
        Some(v) => js_template_string(v),
        None => "undefined".into(),
    };
    let token = result.get("token").map(js_template_string);
    let doc_id = result.get("docId").cloned();
    let url =
        format!("https://nosup-hz1.127.net/yyimgs/{object_key}?offset=0&complete=true&version=1.0");
    let mimetype = if file.mimetype.is_empty() {
        "image/jpeg"
    } else {
        &file.mimetype
    };
    let mut rb = request
        .http()
        .post(&url)
        .header("Content-Type", mimetype)
        .body(file.data.clone());
    if let Some(token) = token {
        rb = rb.header("x-nos-token", token);
    }
    let resp = rb
        .send()
        .await
        .map_err(|_| Answer::new(500, Value::Null, vec![]))?;
    if !resp.status().is_success() {
        // axios 对非 2xx 直接抛错，模块没有捕获，最终为 404 Not Found。
        return Err(Answer::new(500, Value::Null, vec![]));
    }
    let mut out = serde_json::Map::new();
    out.insert(
        "url_pre".into(),
        json!(format!("https://p1.music.126.net/{object_key}")),
    );
    if let Some(doc_id) = doc_id {
        out.insert("imgId".into(), doc_id);
    }
    Ok(Value::Object(out))
}

/// 对应 `plugins/songUpload.js`，成功时返回 token 分配请求的完整 Answer。
pub async fn upload_song(query: &Query, request: &Request) -> Result<Answer, Answer> {
    let Some(file) = query.file("songFile") else {
        // 上游在读取 query.songFile.name 时抛 TypeError，对外表现为 404 Not Found。
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let ext = file_extension(&file.name);
    let filename = sanitize_filename(&file.name);
    let bucket = "jd-musicrep-privatecloud-audio-public";
    let data = obj(json!({
        "bucket": bucket,
        "ext": ext,
        "filename": filename,
        "local": false,
        "nos_product": 3,
        "type": "audio",
        "md5": file_md5(file),
    }));
    let token_res = request
        .request("/api/nos/token/alloc", data, create_option(query, "weapi"))
        .await?;
    let result = token_res.body.get("result").cloned().unwrap_or(Value::Null);
    let object_key_raw = result
        .get("objectKey")
        .and_then(Value::as_str)
        .unwrap_or("");
    if object_key_raw.is_empty() {
        log::error!("Token分配失败: {}", token_res.body);
        return Err(Answer::new(
            500,
            json!({
                "code": 500,
                "msg": "获取上传token失败",
                "detail": token_res.body,
            }),
            vec![],
        ));
    }
    let token = result.get("token").and_then(Value::as_str).unwrap_or("");
    let object_key = object_key_raw.replace('/', "%2F");
    let lbs_url = format!("https://wanproxy.127.net/lbs?version=1.0&bucketname={bucket}");
    let lbs_res = match request
        .http()
        .get(&lbs_url)
        .timeout(Duration::from_secs(10))
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            log::error!("LBS获取失败: {}", e);
            return Err(Answer::new(
                500,
                json!({ "code": 500, "msg": "获取上传服务器地址失败", "detail": e.to_string() }),
                vec![],
            ));
        }
    };
    if !lbs_res.status().is_success() {
        let status = lbs_res.status().as_u16();
        return Err(Answer::new(
            500,
            json!({
                "code": 500,
                "msg": "获取上传服务器地址失败",
                "detail": format!("Request failed with status code {status}"),
            }),
            vec![],
        ));
    }
    let lbs_text = lbs_res.text().await.unwrap_or_default();
    let lbs: Value = serde_json::from_str(&lbs_text).unwrap_or(Value::Null);
    let upload_host = lbs
        .pointer("/upload/0")
        .and_then(Value::as_str)
        .unwrap_or("");
    if upload_host.is_empty() {
        log::error!("无效的LBS响应: {}", lbs);
        return Err(Answer::new(
            500,
            json!({ "code": 500, "msg": "获取上传服务器地址无效", "detail": lbs }),
            vec![],
        ));
    }
    let upload_url =
        format!("{upload_host}/{bucket}/{object_key}?offset=0&complete=true&version=1.0");
    let mimetype = if file.mimetype.is_empty() {
        "audio/mpeg"
    } else {
        &file.mimetype
    };
    let md5 = file_md5(file);
    let upload_res = request
        .http()
        .post(&upload_url)
        .header("x-nos-token", token)
        .header("Content-MD5", md5)
        .header("Content-Type", mimetype)
        .header(
            "Content-Length",
            if file.size > 0 {
                file.size
            } else {
                file.data.len()
            }
            .to_string(),
        )
        .body(file.data.clone())
        .timeout(Duration::from_secs(300))
        .send()
        .await;
    match upload_res {
        Ok(resp) if resp.status().is_success() => {
            log::info!("上传成功: {}", filename);
        }
        Ok(resp) => {
            let status = resp.status().as_u16();
            let text = resp.text().await.unwrap_or_default();
            let detail: Value = serde_json::from_str(&text).unwrap_or(Value::String(text));
            log::error!("上传失败: status={} data={}", status, detail);
            return Err(Answer::new(
                status,
                json!({ "code": status, "msg": "文件上传失败", "detail": detail }),
                vec![],
            ));
        }
        Err(e) => {
            log::error!("上传失败: {}", e);
            return Err(Answer::new(
                500,
                json!({ "code": 500, "msg": "文件上传失败", "detail": e.to_string() }),
                vec![],
            ));
        }
    }
    Ok(token_res)
}
