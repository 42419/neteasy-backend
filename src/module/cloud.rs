//! `/cloud`：上传音乐到云盘（对应 `module/cloud.js`）。
use crate::util::index::{js_string, to_boolean, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use crate::util::upload::{file_md5, file_extension, sanitize_filename, upload_song};
use serde_json::Map;

fn ncbl_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}
use lofty::file::TaggedFileExt;
use lofty::probe::Probe;
use lofty::tag::Accessor;
use serde_json::{json, Value};
use std::io::Cursor;

fn read_metadata(data: &[u8]) -> (String, String, String) {
    let mut artist = String::new();
    let mut album = String::new();
    let mut song_name = String::new();
    let probe = match Probe::new(Cursor::new(data)).guess_file_type() {
        Ok(p) => p,
        Err(e) => {
            log::info!("元数据解析错误: {e}");
            return (artist, album, song_name);
        }
    };
    match probe.read() {
        Ok(tagged) => {
            if let Some(tag) = tagged.primary_tag() {
                if let Some(v) = tag.title() {
                    if !v.is_empty() {
                        song_name = v.to_string();
                    }
                }
                if let Some(v) = tag.album() {
                    if !v.is_empty() {
                        album = v.to_string();
                    }
                }
                if let Some(v) = tag.artist() {
                    if !v.is_empty() {
                        artist = v.to_string();
                    }
                }
            }
        }
        Err(e) => log::info!("元数据解析错误: {e}"),
    }
    (artist, album, song_name)
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let Some(song_file) = query.file("songFile").cloned() else {
        // 上游在读取 query.songFile.name 时抛 TypeError，对外表现为 404 Not Found。
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let ext = file_extension(&song_file.name);
    let filename = sanitize_filename(&song_file.name);
    let bitrate = 999000i64;
    let file_size = if song_file.data.is_empty() {
        song_file.size
    } else {
        song_file.data.len()
    };
    let md5 = file_md5(&song_file);

    let check_data = {
        let mut m = Map::new();
        m.insert("bitrate".to_string(), Value::String(bitrate.to_string()));
        m.insert("ext".to_string(), Value::String(String::new()));
        m.insert("length".to_string(), json!(file_size));
        m.insert("md5".to_string(), json!(md5));
        m.insert("songId".to_string(), json!("0"));
        m.insert("version".to_string(), json!(1));
        m
    };
    let res = request
        .request("/api/cloud/upload/check", check_data, create_option(&query, ""))
        .await?;

    let (artist, album, song_name) = read_metadata(&song_file.data);

    let token_data = {
        let mut m = Map::new();
        m.insert("bucket".to_string(), Value::String(String::new()));
        m.insert("ext".to_string(), json!(ext));
        m.insert("filename".to_string(), json!(filename));
        m.insert("local".to_string(), json!(false));
        m.insert("nos_product".to_string(), json!(3));
        m.insert("type".to_string(), json!("audio"));
        m.insert("md5".to_string(), json!(md5));
        m
    };
    let token_res = request
        .request("/api/nos/token/alloc", token_data, create_option(&query, ""))
        .await?;

    let result = token_res.body.get("result").cloned().unwrap_or(Value::Null);
    let resource_id = result.get("resourceId").cloned().unwrap_or(Value::Null);
    if !result.get("resourceId").is_some_and(ncbl_truthy) {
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

    if res.body.get("needUpload").map(to_boolean).unwrap_or(false) {
        log::info!("需要上传，开始上传流程...");
        let upload_info = upload_song(&query, request).await?;
        if let Some(v) = upload_info.body.pointer("/result/resourceId") {
            log::info!("上传完成: {}", js_string(v));
        }
    } else {
        log::info!("文件已存在，跳过上传");
    }

    let info_data = {
        let mut m = Map::new();
        m.insert("md5".to_string(), json!(md5));
        if let Some(v) = res.body.get("songId") {
            m.insert("songid".to_string(), v.clone());
        }
        m.insert("filename".to_string(), json!(song_file.name));
        m.insert(
            "song".to_string(),
            json!(if song_name.is_empty() { filename.clone() } else { song_name }),
        );
        m.insert(
            "album".to_string(),
            json!(if album.is_empty() { "未知专辑".to_string() } else { album }),
        );
        m.insert(
            "artist".to_string(),
            json!(if artist.is_empty() { "未知艺术家".to_string() } else { artist }),
        );
        m.insert("bitrate".to_string(), Value::String(bitrate.to_string()));
        m.insert("resourceId".to_string(), resource_id);
        m
    };
    let res2 = request
        .request("/api/upload/cloud/info/v2", info_data, create_option(&query, ""))
        .await?;
    if res2.body.get("code").and_then(Value::as_i64) != Some(200) {
        log::error!("云盘信息上传失败: {}", res2.body);
        let code = res2
            .body
            .get("code")
            .and_then(Value::as_i64)
            .filter(|c| *c != 0)
            .unwrap_or(500);
        let msg = res2
            .body
            .get("msg")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("上传云盘信息失败");
        return Err(Answer::new(
            if res2.status == 0 { 500 } else { res2.status },
            json!({ "code": code, "msg": msg, "detail": res2.body }),
            vec![],
        ));
    }

    let mut pub_data = Map::new();
    if let Some(v) = res2.body.get("songId") {
        pub_data.insert("songid".to_string(), v.clone());
    }
    let res3 = request
        .request("/api/cloud/pub/v2", pub_data, create_option(&query, ""))
        .await?;
    let mut body = res.body.as_object().cloned().unwrap_or_default();
    if let Some(extra) = res3.body.as_object() {
        for (k, v) in extra {
            body.insert(k.clone(), v.clone());
        }
    }
    Ok(Answer::new(
        200,
        Value::Object(body),
        res.cookie.clone(),
    ))
}
