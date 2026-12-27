//! `/scrobble/v1`：听歌打卡 - NCBL 加密版（仿桌面客户端 PLV/PLD 上报）。
use crate::util::index::{js_string, now_ms, Cookie, Query};
use crate::util::request::AnswerResult;
use crate::util::ncbl;
use crate::util::request::{Answer, Request};
use serde_json::{json, Value};

fn query_number(query: &Query, key: &str) -> f64 {
    query
        .value(key)
        .map(|v| crate::util::index::js_number_value(&v))
        .unwrap_or(f64::NAN)
}

fn parse_cookie_str(raw: &str) -> Cookie {
    let mut cookie = Cookie::new();
    for part in raw.split(';') {
        if let Some(idx) = part.find('=') {
            if idx > 0 {
                let key = part[..idx].trim();
                let val = part[idx + 1..].trim();
                if !key.is_empty() {
                    cookie.insert(key.to_string(), val.to_string());
                }
            }
        }
    }
    cookie
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let song_id = query_number(&query, "id");
    if song_id == 0.0 || song_id.is_nan() {
        return Ok(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少有效的 id (歌曲ID)" }),
            vec![],
        ));
    }
    let play_time = query_number(&query, "time");
    if play_time.is_nan() || play_time <= 0.0 {
        return Ok(Answer::new(
            400,
            json!({ "code": 400, "msg": "缺少有效的 time (播放时长)" }),
            vec![],
        ));
    }
    let total_raw = query_number(&query, "total");
    let total_time = if total_raw == 0.0 || total_raw.is_nan() {
        play_time
    } else {
        total_raw
    };
    let source_id_raw = query
        .truthy_value("sourceid")
        .or_else(|| query.truthy_value("sourceId"))
        .map(|v| js_string(&v))
        .unwrap_or_default();
    let source_id = if source_id_raw.is_empty() {
        ncbl::format_js_number(song_id)
    } else {
        source_id_raw
    };
    let source_name: Value = query.truthy_value("source").unwrap_or_else(|| json!("list"));

    let header_cookie = query.header_cookie();
    let mut cookie_obj = if !query.cookie.is_empty() {
        query.cookie.clone()
    } else if !header_cookie.is_empty() {
        parse_cookie_str(&header_cookie)
    } else {
        let raw = std::env::var("NETEASE_COOKIE").unwrap_or_default();
        parse_cookie_str(&raw)
    };
    cookie_obj.insert("os".into(), "pc".into());
    let ctx = ncbl::extract_context(&cookie_obj);
    if ctx.auth_token.is_empty() {
        return Ok(Answer::new(
            401,
            json!({ "code": 401, "msg": "缺少 MUSIC_U 鉴权令牌" }),
            vec![],
        ));
    }

    let bitrate_raw = query_number(&query, "bitrate");
    let bitrate = if bitrate_raw == 0.0 || bitrate_raw.is_nan() {
        320.0
    } else {
        bitrate_raw
    };
    let vip = matches!(query.value("vip"), Some(Value::Bool(true)))
        || matches!(query.value("vip"), Some(Value::String(ref s)) if s == "true");
    let song = ncbl::SongInfo {
        id: song_id,
        name: query.truthy_value("name").unwrap_or_else(|| json!("")),
        artist: query.truthy_value("artist").unwrap_or_else(|| json!("")),
        bitrate,
        level: query.truthy_value("level").unwrap_or_else(|| json!("exhigh")),
        vip,
        time: total_time,
    };
    let source = ncbl::SourceInfo {
        id: source_id,
        name: source_name,
    };

    let meta_json = ncbl::build_meta_json(&ctx);
    let cookie_str = ncbl::build_cookie_str(&ctx);
    let ts = (now_ms() / 1000) as i64;
    let played = play_time.min(total_time);

    let plv_data = ncbl::build_plv(&ctx, &song, &source);
    let pld_data = ncbl::build_pld(&ctx, &song, &source, played);
    let plv_body = ncbl::build_record(ts, "_plv", &plv_data);
    let pld_body = ncbl::build_record(ts, "_pld", &pld_data);

    let upload = async |body: &str| -> Result<ncbl::UploadResult, String> {
        ncbl::do_upload(request.http(), &ctx, &meta_json, body, &cookie_str).await
    };

    let plv = match upload(&plv_body).await {
        Ok(v) => v,
        Err(e) => {
            return Ok(Answer::new(
                502,
                json!({ "code": 502, "msg": format!("请求异常: {e}") }),
                vec![],
            ));
        }
    };
    if !plv.success {
        let rate_msg = match plv.resp_body.pointer("/data/rate") {
            Some(v) if !v.is_null() => format!(" (rate={})", js_string(v)),
            _ => String::new(),
        };
        let code = plv
            .resp_body
            .get("code")
            .filter(|v| ncbl::js_truthy(v))
            .cloned()
            .unwrap_or(json!(-1));
        return Ok(Answer::new(
            200,
            json!({
                "code": code,
                "msg": format!("PLV 上报失败{rate_msg}"),
                "details": plv.resp_body,
            }),
            vec![],
        ));
    }
    let pld = match upload(&pld_body).await {
        Ok(v) => v,
        Err(e) => {
            return Ok(Answer::new(
                502,
                json!({ "code": 502, "msg": format!("请求异常: {e}") }),
                vec![],
            ));
        }
    };
    if !pld.success {
        let code = pld
            .resp_body
            .get("code")
            .filter(|v| ncbl::js_truthy(v))
            .cloned()
            .unwrap_or(json!(-1));
        return Ok(Answer::new(
            200,
            json!({
                "code": code,
                "msg": "PLV 成功但 PLD 失败",
                "details": { "plv": plv.resp_body, "pld": pld.resp_body },
            }),
            vec![],
        ));
    }
    Ok(Answer::new(
        200,
        json!({
            "code": 200,
            "data": "scrobble_v1 上报成功",
            "details": {
                "plv": { "fileName": plv.file_name, "payloadSize": plv.payload_len },
                "pld": { "fileName": pld.file_name, "payloadSize": pld.payload_len },
            },
        }),
        vec![],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_number_uses_native_json_values() {
        let mut q = Query::default();
        q.raw_body.insert("id".into(), json!(true));
        q.raw_body.insert("time".into(), json!(100));
        q.raw_body.insert("total".into(), json!([200]));
        q.raw_body.insert("vip".into(), json!(null));
        assert_eq!(query_number(&q, "id"), 1.0);
        assert_eq!(query_number(&q, "time"), 100.0);
        assert_eq!(query_number(&q, "total"), 200.0);
        assert_eq!(query_number(&q, "vip"), 0.0);
        assert!(query_number(&q, "missing").is_nan());
    }
}
