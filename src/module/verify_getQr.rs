//! 移植自 NeteaseCloudMusicApi 的 `module/verify_getQr.js`。
use crate::util::index::{obj, strip_null, Query};
use crate::util::option::create_option;
use crate::util::request::{Answer, AnswerResult, Request};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

fn qr_data_url(text: &str) -> String {
    let Ok(code) = qrcode::QrCode::new(text.as_bytes()) else { return String::new() };
    let w = code.width();
    let colors = code.to_colors();
    let (scale, margin) = (8usize, 4usize);
    let size = (w + 2 * margin) * scale;
    let mut pix = vec![255u8; size * size];
    for y in 0..w {
        for x in 0..w {
            if colors[y * w + x] == qrcode::Color::Dark {
                for dy in 0..scale {
                    for dx in 0..scale {
                        pix[((y + margin) * scale + dy) * size + (x + margin) * scale + dx] = 0;
                    }
                }
            }
        }
    }
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, size as u32, size as u32);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        let Ok(mut writer) = enc.write_header() else { return String::new() };
        if writer.write_image_data(&pix).is_err() {
            return String::new();
        }
    }
    format!("data:image/png;base64,{}", STANDARD.encode(buf))
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let params_json = serde_json::to_string(&strip_null(json!({
        "event_id": query.val("evid"),
        "sign": query.val("sign"),
    }))).unwrap_or_default();
    let data = obj(json!({
        "verifyConfigId": query.val("vid"),
        "verifyType": query.val("type"),
        "token": query.val("token"),
        "params": params_json,
        "size": 150,
    }));
    let res = request
        .request("/api/frontrisk/verify/getqrcode", data, create_option(&query, "weapi"))
        .await?;
    let Some(data) = res.body.get("data").filter(|v| !v.is_null()) else {
        return Err(Answer::new(500, Value::Null, vec![]));
    };
    let qr_code = data.get("qrCode");
    let qr_str = qr_code
        .map(crate::util::index::js_string)
        .unwrap_or_else(|| "undefined".to_string());
    let qrurl = format!(
        "https://st.music.163.com/encrypt-pages?qrCode={qr_str}&verifyToken={}&verifyId={}&verifyType={}&params={params_json}",
        query.js("token"),
        query.js("vid"),
        query.js("type"),
    );
    let qrimg = qr_data_url(&qrurl);
    let mut out_data = serde_json::Map::new();
    if let Some(v) = qr_code {
        out_data.insert("qrCode".into(), v.clone());
    }
    out_data.insert("qrurl".into(), Value::String(qrurl));
    out_data.insert("qrimg".into(), Value::String(qrimg));
    Ok(Answer::new(
        200,
        json!({ "code": 200, "data": Value::Object(out_data) }),
        vec![],
    ))
}
