//! 移植自 NeteaseCloudMusicApi 的 `module/related_playlist.js`。
use crate::util::index::Query;
use crate::util::request::{Answer, AnswerResult, Request};
use serde_json::{Value, json};

fn slice_from(s: &str, n: usize) -> String {
    s.chars().skip(n).collect()
}

fn slice_drop_end(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= n { String::new() } else { chars[..chars.len() - n].iter().collect() }
}

fn take_until(s: &str, start: usize, pat: &str) -> Option<(String, usize)> {
    let idx = s[start..].find(pat)? + start;
    Some((s[start..idx].to_string(), idx + pat.len()))
}

fn parse_playlists(html: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    'outer: while let Some(block_rel) =
        html[pos..].find("<div class=\"cver u-cover u-cover-3\">")
    {
        let block = pos + block_rel;
        let mut cur = block;
        let Some(img_rel) = html[cur..].find("<img src=\"") else { pos = block + 1; continue; };
        cur += img_rel + "<img src=\"".len();
        let Some((cover, next)) = take_until(html, cur, "\"") else { pos = block + 1; continue; };
        if cover.is_empty() || !html[next..].starts_with('>') {
            pos = block + 1;
            continue;
        }
        cur = next + 1;
        let Some(a_rel) = html[cur..].find("<a class=\"sname f-fs1 s-fc0\" href=\"") else { pos = block + 1; continue; };
        cur += a_rel + "<a class=\"sname f-fs1 s-fc0\" href=\"".len();
        let Some((link, next)) = take_until(html, cur, "\"") else { pos = block + 1; continue; };
        if link.is_empty() { pos = block + 1; continue; }
        cur = next;
        let Some(tag_end_rel) = html[cur..].find('>') else { pos = block + 1; continue; };
        cur += tag_end_rel + 1;
        let Some((name, next)) = take_until(html, cur, "<") else { pos = block + 1; continue; };
        if name.is_empty() || !html[next..].starts_with("/a>") {
            pos = block + 1;
            continue;
        }
        cur = next + "/a>".len();
        let Some(nm_rel) = html[cur..].find("<a class=\"nm nm f-thide s-fc3\" href=\"") else { pos = block + 1; continue; };
        cur += nm_rel + "<a class=\"nm nm f-thide s-fc3\" href=\"".len();
        let Some((user_link, next)) = take_until(html, cur, "\"") else { pos = block + 1; continue; };
        if user_link.is_empty() { pos = block + 1; continue; }
        cur = next;
        let Some(tag_end_rel) = html[cur..].find('>') else { pos = block + 1; continue; };
        cur += tag_end_rel + 1;
        let Some((nickname, next)) = take_until(html, cur, "<") else { pos = block + 1; continue; };
        if nickname.is_empty() || !html[next..].starts_with("/a>") {
            pos = block + 1;
            continue;
        }
        cur = next + "/a>".len();
        out.push(json!({
            "creator": {
                "userId": slice_from(&user_link, "/user/home?id=".len()),
                "nickname": nickname,
            },
            "coverImgUrl": slice_drop_end(&cover, "?param=50y50".len()),
            "name": name,
            "id": slice_from(&link, "/playlist?id=".len()),
        }));
        pos = cur;
        continue 'outer;
    }
    out
}

pub async fn handle(query: Query, request: &Request) -> AnswerResult {
    let url = format!("https://music.163.com/playlist?id={}", query.js("id"));
    let res = request
        .http()
        .get(&url)
        .header("Accept", "application/json, text/plain, */*")
        // 上游此处直接调用 Axios；Axios 在 Node 中默认带 `axios/<version>` UA，
        // music.163.com 会据此 302 到移动页（无 cver 卡片），最终 playlists 为空。
        .header("User-Agent", "axios/1.23.0")
        .send()
        .await
        .map_err(|_| Answer::new(404, Value::Null, vec![]))?;
    if !res.status().is_success() {
        return Err(Answer::new(404, Value::Null, vec![]));
    }
    let html = res.text().await.map_err(|_| Answer::new(404, Value::Null, vec![]))?;
    let playlists = parse_playlists(&html);
    Ok(Answer::new(200, json!({ "code": 200, "playlists": playlists }), vec![]))
}

#[cfg(test)]
mod tests {
    use super::parse_playlists;

    #[test]
    fn parses_playlist_cards_like_upstream_regex() {
        let html = r#"
<div class="cver u-cover u-cover-3"><img src="https://p1.music.126.net/a.jpg?param=50y50">
<a class="sname f-fs1 s-fc0" href="/playlist?id=123" title="x">歌单名称</a>
<a class="nm nm f-thide s-fc3" href="/user/home?id=456">创建者</a></div>
<div class="cver u-cover u-cover-3"><img src="https://p1.music.126.net/b.jpg?param=50y50">
<a class="sname f-fs1 s-fc0" href="/playlist?id=789">另一个</a>
<a class="nm nm f-thide s-fc3" href="/user/home?id=100">用户二</a></div>"#;
        let list = parse_playlists(html);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0]["id"], "123");
        assert_eq!(list[0]["name"], "歌单名称");
        assert_eq!(list[0]["coverImgUrl"], "https://p1.music.126.net/a.jpg");
        assert_eq!(list[0]["creator"]["userId"], "456");
        assert_eq!(list[0]["creator"]["nickname"], "创建者");
        assert_eq!(list[1]["id"], "789");
    }
}
