//! `/voice/upload`：上传音色音频到 NOS 并创建声音作品（对应 `module/voice_upload.js`）。
use crate::util::index::{obj, Query};
use crate::util::request::{Answer, AnswerResult};
use crate::util::option::create_option;
use crate::util::request::Request;
use crate::util::upload::{file_extension, upload_image};
use rand::Rng;
use serde_json::{json, Value};

fn create_dupkey() -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut rng = rand::thread_rng();
    let mut s: Vec<u8> = (0..36).map(|_| HEX[rng.gen_range(0..16)]).collect();
    s[14] = b'4';
    let c19 = s[19] as char;
    let variant = if c19.is_ascii_digit() {
        (((c19 as u8 - b'0') & 0x3) | 0x8) as usize
    } else {
        8
    };
    s[19] = HEX[variant];
    for i in [8usize, 13, 18, 23] {
        s[i] = b'-';
    }
    String::from_utf8(s).unwrap_or_default()
}

fn js_loose_eq_one(s: &str) -> bool {
    let t = s.trim();
    !t.is_empty() && t.parse::<f64>().map(|v| v == 1.0).unwrap_or(false)
}

fn extract_upload_id(xml: &str) -> Option<String> {
    let start_tag = "<UploadId>";
    let end_tag = "</UploadId>";
    let start = xml.find(start_tag)? + start_tag.len();
    let end = xml[start..].find(end_tag)? + start;
    let raw = &xml[start..end];
    // xml2js 会解码的基本 XML 实体
    Some(
        raw.replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'"),
    )
}

fn remote_error(_e: reqwest::Error) -> Answer {
    // axios 抛出的普通 Error 没有 status/body，上游服务器按 404 Not Found 处理。
    Answer::new(500, Value::Null, vec![])
}

async fn response_error(_resp: reqwest::Response, _what: &str) -> Answer {
    Answer::new(500, Value::Null, vec![])
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let Some(song_file) = query.file("songFile").cloned() else {
        return Err(Answer::new(
            500,
            json!({ "msg": "请上传音频文件", "code": 500 }),
            vec![],
        ));
    };
    let ext = file_extension(&song_file.name);
    let fallback_name = song_file
        .name
        .replacen(&format!(".{ext}"), "", 1)
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '.' { '_' } else { c })
        .collect::<String>();
    let filename = query
        .truthy("songName")
        .map(|s| s.to_string())
        .unwrap_or(fallback_name);

    let cover_img_id: Option<Value> = if query.file("imgFile").is_some() {
        Some(upload_image(&query, request).await?["imgId"].clone())
    } else {
        query.get("coverImgId").map(|s| Value::String(s.to_string()))
    };

    let token_data = obj(json!({
        "bucket": "ymusic",
        "ext": ext,
        "filename": filename,
        "local": false,
        "nos_product": 0,
        "type": "other",
    }));
    let token_res = request
        .request("/api/nos/token/alloc", token_data, create_option(&query, "weapi"))
        .await?;
    let result = token_res.body.get("result").cloned().unwrap_or(Value::Null);
    let object_key_raw = result.get("objectKey").and_then(Value::as_str).unwrap_or("");
    if object_key_raw.is_empty() {
        // tokenRes.body.result.objectKey 缺失/为空时上游访问 .replace 抛错，最终为 404 Not Found。
        return Err(Answer::new(500, Value::Null, vec![]));
    }
    let object_key = object_key_raw.replace('/', "%2F");
    let doc_id = result.get("docId").cloned().unwrap_or(Value::Null);
    let nos_token = result.get("token").and_then(Value::as_str).unwrap_or("");
    let mimetype = if song_file.mimetype.is_empty() {
        "audio/mpeg"
    } else {
        song_file.mimetype.as_str()
    };
    let base = format!("https://ymusic.nos-hz.163yun.com/{object_key}");

    let init_resp = request
        .http()
        .post(format!("{base}?uploads"))
        .header("x-nos-token", nos_token)
        .header("X-Nos-Meta-Content-Type", mimetype)
        .body(Vec::<u8>::new())
        .send()
        .await
        .map_err(remote_error)?;
    if !init_resp.status().is_success() {
        return Err(response_error(init_resp, "初始化分片上传失败").await);
    }
    let init_xml = init_resp.text().await.unwrap_or_default();
    let Some(upload_id) = extract_upload_id(&init_xml) else {
        // xml2js 解析失败会抛出 Error，上游按 404 Not Found 处理。
        return Err(Answer::new(500, Value::Null, vec![]));
    };

    let file_size = if song_file.data.is_empty() {
        song_file.size
    } else {
        song_file.data.len()
    };
    let block_size = 10 * 1024 * 1024usize;
    let mut offset = 0usize;
    let mut block_index = 1usize;
    let mut etags: Vec<String> = Vec::new();
    while offset < file_size {
        let end = (offset + block_size).min(file_size);
        let chunk = if offset < song_file.data.len() {
            &song_file.data[offset..end.min(song_file.data.len())]
        } else {
            &[][..]
        };
        let part_resp = request
            .http()
            .put(format!("{base}?partNumber={block_index}&uploadId={upload_id}"))
            .header("x-nos-token", nos_token)
            .header("Content-Type", mimetype)
            .body(chunk.to_vec())
            .send()
            .await
            .map_err(remote_error)?;
        if !part_resp.status().is_success() {
            return Err(response_error(part_resp, "分片上传失败").await);
        }
        let etag = part_resp
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("undefined")
            .to_string();
        etags.push(etag);
        offset += block_size;
        block_index += 1;
    }

    let mut complete_str = String::from("<CompleteMultipartUpload>");
    for (i, etag) in etags.iter().enumerate() {
        complete_str.push_str(&format!(
            "<Part><PartNumber>{}</PartNumber><ETag>{}</ETag></Part>",
            i + 1,
            etag
        ));
    }
    complete_str.push_str("</CompleteMultipartUpload>");
    let complete_resp = request
        .http()
        .post(format!("{base}?uploadId={upload_id}"))
        .header("Content-Type", "text/plain;charset=UTF-8")
        .header("X-Nos-Meta-Content-Type", mimetype)
        .header("x-nos-token", nos_token)
        .body(complete_str)
        .send()
        .await
        .map_err(remote_error)?;
    if !complete_resp.status().is_success() {
        return Err(response_error(complete_resp, "合并分片上传失败").await);
    }

    let mut voice_obj = serde_json::Map::new();
    voice_obj.insert("name".into(), json!(filename));
    voice_obj.insert(
        "autoPublish".into(),
        json!(query.get("autoPublish").map(js_loose_eq_one).unwrap_or(false)),
    );
    voice_obj.insert(
        "autoPublishText".into(),
        json!(query.truthy("autoPublishText").unwrap_or("")),
    );
    if let Some(v) = query.get("description") {
        voice_obj.insert("description".into(), json!(v));
    }
    if let Some(v) = query.get("voiceListId") {
        voice_obj.insert("voiceListId".into(), json!(v));
    }
    if let Some(v) = cover_img_id {
        voice_obj.insert("coverImgId".into(), v);
    }
    voice_obj.insert("dfsId".into(), doc_id);
    if let Some(v) = query.get("categoryId") {
        voice_obj.insert("categoryId".into(), json!(v));
    }
    if let Some(v) = query.get("secondCategoryId") {
        voice_obj.insert("secondCategoryId".into(), json!(v));
    }
    let composed = match query.truthy("composedSongs") {
        Some(s) => s.split(',').map(|x| json!(x)).collect::<Vec<_>>(),
        None => Vec::new(),
    };
    voice_obj.insert("composedSongs".into(), Value::Array(composed));
    voice_obj.insert(
        "privacy".into(),
        json!(query.get("privacy").map(js_loose_eq_one).unwrap_or(false)),
    );
    voice_obj.insert(
        "publishTime".into(),
        query
            .truthy("publishTime")
            .map(|s| json!(s))
            .unwrap_or(json!(0)),
    );
    voice_obj.insert(
        "orderNo".into(),
        query
            .truthy("orderNo")
            .map(|s| json!(s))
            .unwrap_or(json!(1)),
    );
    let voice_data = Value::Array(vec![Value::Object(voice_obj)]).to_string();

    let mut pre_opts = create_option(&query, "");
    pre_opts
        .headers
        .insert("x-nos-token".into(), nos_token.to_string());
    request
        .request(
            "/api/voice/workbench/voice/batch/upload/preCheck",
            obj(json!({ "dupkey": create_dupkey(), "voiceData": voice_data })),
            pre_opts,
        )
        .await?;

    let mut opts = create_option(&query, "");
    opts.headers
        .insert("x-nos-token".into(), nos_token.to_string());
    let res = request
        .request(
            "/api/voice/workbench/voice/batch/upload/v2",
            obj(json!({ "dupkey": create_dupkey(), "voiceData": voice_data })),
            opts,
        )
        .await?;
    let mut out = serde_json::Map::new();
    out.insert("code".into(), json!(200));
    if let Some(data) = res.body.get("data") {
        out.insert("data".into(), data.clone());
    }
    Ok(Answer::new(200, Value::Object(out), vec![]))
}
