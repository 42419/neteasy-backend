//! 对应 api-enhanced 的 `module/`：一个接口一个文件。文件 `song_url_v1.rs` 对应路由 `/song/url/v1`
//!（路由 = 文件名里的 `_` 换成 `/`，和上游的 `getModulesDefinitions` 一致）。
//!
//! 只移植了 neteasy 应用用到的接口，进度见 README 里的状态表。

use crate::util::index::Query;
use crate::util::request::{AnswerResult, Request};
use std::future::Future;
use std::pin::Pin;

pub type ModuleFuture<'a> = Pin<Box<dyn Future<Output = AnswerResult> + Send + 'a>>;
/// 上游的模块约定：`(query, request) => Promise<{ status, body, cookie }>`。
pub type ModuleFn = for<'a> fn(Query, &'a Request) -> ModuleFuture<'a>;

/// 上游 `server.js` 里传给 `getModulesDefinitions` 的 `special` 表：这几个模块的路由保留下划线，
/// 不按「文件名里的 `_` 换成 `/`」的通用规则生成。
const SPECIAL_ROUTES: &[(&str, &str)] = &[
    ("daily_signin", "/daily_signin"),
    ("fm_trash", "/fm_trash"),
    ("personal_fm", "/personal_fm"),
];

/// 模块标识符 → 路由，规则与上游 `getModulesDefinitions` 完全一致。
fn route_of(name: &str) -> String {
    match SPECIAL_ROUTES.iter().find(|(n, _)| *n == name) {
        Some((_, route)) => route.to_string(),
        None => format!("/{}", name.replace('_', "/")),
    }
}

macro_rules! modules {
    ($($name:ident),* $(,)?) => {
        $(
            #[allow(non_snake_case)]
            pub mod $name;
        )*

        /// 每个已移植模块的 `(标识符, 路由, 处理函数)`。
        pub fn registry() -> Vec<(&'static str, String, ModuleFn)> {
            vec![
                $((
                    stringify!($name),
                    route_of(stringify!($name)),
                    {
                        fn call<'a>(q: Query, r: &'a Request) -> ModuleFuture<'a> {
                            Box::pin($name::handle(q, r))
                        }
                        call as ModuleFn
                    },
                )),*
            ]
        }
    };
}

modules! {
    album,
    album_sublist,
    artist_detail,
    artist_sub,
    artist_sublist,
    banner,
    broadcast_category_region_get,
    broadcast_channel_collect_list,
    broadcast_channel_currentinfo,
    broadcast_channel_list,
    cloudsearch,
    comment_event,
    comment_info_list,
    comment_like,
    comment_music,
    comment_new,
    digitalAlbum_purchased,
    dj_detail,
    dj_program,
    dj_program_detail,
    dj_program_toplist,
    dj_recommend,
    dj_sublist,
    event,
    event_search,
    follow,
    homepage_block_page,
    homepage_dragon_ball,
    hot_topic,
    like,
    likelist,
    listen_data_realtime_report,
    listen_data_report,
    listen_data_song_play_rank,
    listen_data_today_song,
    listen_data_total,
    listen_data_year_report,
    login_qr_check,
    login_qr_create,
    login_qr_key,
    login_status,
    lyric,
    lyric_new,
    mlog_mycollect,
    music_first_listen_info,
    mv_detail,
    mv_sublist,
    mv_url,
    personalized,
    personalized_djprogram,
    personalized_newsong,
    playlist_catlist,
    playlist_detail,
    playlist_hot,
    playlist_mylike,
    playlist_track_all,
    playlist_tracks,
    playmode_intelligence_list,
    program_recommend,
    recent_listen_list,
    recommend_songs,
    record_recent_album,
    record_recent_dj,
    record_recent_playlist,
    record_recent_song,
    record_recent_video,
    record_recent_voice,
    register_anonimous,
    register_xeapikey,
    resource_like,
    scrobble,
    search,
    search_default,
    search_hot,
    search_hot_detail,
    search_lyric,
    search_multimatch,
    search_song_list_page,
    search_suggest,
    search_suggest_mobile,
    signin_progress,
    simi_playlist,
    simi_song,
    song_chorus,
    song_creators,
    song_detail,
    song_download_url_v1,
    song_purchased,
    song_red_count,
    song_url_v1,
    song_wiki_summary,
    style_artist,
    style_detail,
    style_list,
    style_playlist,
    style_preference,
    style_song,
    top_artists,
    top_playlist,
    top_playlist_highquality,
    topic_detail,
    topic_detail_event_hot,
    topic_sublist,
    toplist,
    toplist_artist,
    user_account,
    user_binding,
    user_cloud,
    user_cloud_detail,
    user_comment_history,
    user_detail,
    user_detail_new,
    user_dj,
    user_event,
    user_follow_mixed,
    user_followeds,
    user_follows,
    user_level,
    user_medal,
    user_mutualfollow_get,
    user_playlist,
    user_playlist_collect,
    user_record,
    user_social_status,
    user_social_status_rcmd,
    user_subcount,
    vip_growthpoint,
    vip_growthpoint_details,
    vip_info,
    vip_info_v2,
    vip_sign_detail,
    vip_sign_history,
    vip_sign_info,
    vip_tasks,
    vip_tasks_v1,
    vip_timemachine,
    voicelist_detail,
    voicelist_list,
    voicelist_my_created,
    yunbei,
    yunbei_info,
    yunbei_task_list_v1,
    yunbei_tasks,
    yunbei_tasks_todo,
    yunbei_today,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::fake_netease;
    use crate::util::crypto::{test_decrypt, TEST_SECRET};
    use serde_json::{json, Value};

    const SECRET: [u8; 16] = *b"abcdefghijklmnop";

    /// 对 `route` 调用模块，请求发到本地假服务；返回假服务收到的全部请求（有的模块会连发多次请求）。
    async fn run_module(
        route: &str,
        params: &[(&str, &str)],
    ) -> Vec<crate::test_support::Captured> {
        let (captured, result) = run_module_with(route, params, vec![r#"{"code":200}"#]).await;
        if let Err(e) = result {
            panic!("{route} 返回错误: {}", e.body);
        }
        captured
    }

    /// 同 [`run_module`]，但可以指定假服务依次返回的内容，并返回模块自己的结果（不会因为出错而 panic）。
    async fn run_module_with(
        route: &str,
        params: &[(&str, &str)],
        responses: Vec<&'static str>,
    ) -> (
        Vec<crate::test_support::Captured>,
        crate::util::request::AnswerResult,
    ) {
        // 固定 weapi 的随机密钥，才能解密 params
        TEST_SECRET.with(|c| c.set(Some(SECRET)));
        let (port, seen) = fake_netease(responses);
        let dir = std::env::temp_dir().join(format!("neteasy-mod-{}", rand::random::<u32>()));
        let request = Request::new(dir);
        request.mark_ready();
        // xeapi 请求需要公钥；这里用一把随便生成的，只为让请求能发出去
        let secret = x25519_dalek::StaticSecret::from([7u8; 32]);
        request.set_xeapi_public_key(
            &crate::util::crypto::XeapiPublicKey {
                public_key_b64: base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    x25519_dalek::PublicKey::from(&secret).as_bytes(),
                ),
                version: "v1".into(),
                sk: "sk".into(),
            },
            "DEV",
        );
        let mut query = Query::default();
        for (k, v) in params {
            query.params.insert(k.to_string(), v.to_string());
        }
        query
            .params
            .insert("domain".into(), format!("http://127.0.0.1:{port}"));
        let (_, _, handler) = registry()
            .into_iter()
            .find(|(_, r, _)| r == route)
            .expect("路由没有注册");
        let result = handler(query, &request).await;
        let captured = seen.lock().unwrap().clone();
        (captured, result)
    }

    /// 还原一个请求：返回 (请求路径, 解密后的请求数据)。
    /// 请求里每次都会自动附带的 `e_r` / `csrf_token` / `header` 会被去掉，只留模块自己写的参数。
    fn decode(captured: &crate::test_support::Captured) -> (String, Value) {
        // xeapi 的请求体（C / S / R）无法在测试里解密，只能核对路径
        if captured.path.starts_with("/xeapi/") {
            assert!(
                captured.field("C").is_some() && captured.field("S").is_some(),
                "xeapi 缺少 C/S 字段"
            );
            return (captured.path.clone(), Value::Null);
        }
        let params_field = captured.field("params").expect("缺少 params 字段");
        let mut data = if captured.path.starts_with("/weapi/") {
            test_decrypt::weapi_params(params_field, &SECRET)
        } else if captured.path.starts_with("/eapi/") {
            test_decrypt::eapi_params(params_field).1
        } else {
            panic!("意外的路径: {}", captured.path)
        };
        if let Value::Object(m) = &mut data {
            for k in ["e_r", "csrf_token", "header"] {
                m.remove(k);
            }
        }
        (captured.path.clone(), data)
    }

    /// 对 `route` 发一次请求，返回第一个请求的 (路径, 解密后的数据)
    async fn call(route: &str, params: &[(&str, &str)]) -> (String, Value) {
        decode(&run_module(route, params).await[0])
    }

    /// 首页相关的新接口：(路由, 请求参数, 期望的上游路径, 期望的请求数据)
    #[allow(clippy::type_complexity)]
    fn home_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            // 官方首页区块：没传 cursor 时请求里不能有这个字段（对应 JS 的 undefined）
            (
                "/homepage/block/page",
                vec![],
                "/weapi/homepage/block/page",
                json!({ "refresh": false }),
            ),
            (
                "/homepage/block/page",
                vec![("refresh", "true"), ("cursor", "abc")],
                "/weapi/homepage/block/page",
                json!({ "refresh": "true", "cursor": "abc" }),
            ),
            (
                "/homepage/dragon/ball",
                vec![],
                "/eapi/homepage/dragon/ball/static",
                json!({}),
            ),
            (
                "/program/recommend",
                vec![("type", "3")],
                "/weapi/program/recommend/v1",
                json!({ "cateId": "3", "limit": 10, "offset": 0 }),
            ),
            (
                "/personalized/newsong",
                vec![],
                "/weapi/personalized/newsong",
                json!({ "type": "recommend", "limit": 10, "areaId": 0 }),
            ),
            (
                "/personalized/djprogram",
                vec![],
                "/weapi/personalized/djprogram",
                json!({}),
            ),
            // 标签歌单
            (
                "/top/playlist",
                vec![("cat", "说唱"), ("order", "new"), ("limit", "20")],
                "/weapi/playlist/list",
                json!({ "cat": "说唱", "order": "new", "limit": "20", "offset": 0, "total": true }),
            ),
            (
                "/playlist/catlist",
                vec![],
                "/eapi/playlist/catalogue",
                json!({}),
            ),
            (
                "/playlist/hot",
                vec![],
                "/weapi/playlist/hottags",
                json!({}),
            ),
            (
                "/top/playlist/highquality",
                vec![("before", "123")],
                "/weapi/playlist/highquality/list",
                json!({ "cat": "全部", "limit": 50, "lasttime": "123", "total": true }),
            ),
            // 曲风
            ("/style/list", vec![], "/weapi/tag/list/get", json!({})),
            (
                "/style/detail",
                vec![("tagId", "1000")],
                "/weapi/style-tag/home/head",
                json!({ "tagId": "1000" }),
            ),
            (
                "/style/playlist",
                vec![("tagId", "1000")],
                "/weapi/style-tag/home/playlist",
                json!({ "cursor": 0, "size": 20, "tagId": "1000", "sort": 0 }),
            ),
            (
                "/style/artist",
                vec![("tagId", "1000")],
                "/weapi/style-tag/home/artist",
                json!({ "cursor": 0, "size": 20, "tagId": "1000", "sort": 0 }),
            ),
            (
                "/style/song",
                vec![("tagId", "1000"), ("sort", "1")],
                "/weapi/style-tag/home/song",
                json!({ "cursor": 0, "size": 20, "tagId": "1000", "sort": "1" }),
            ),
            (
                "/style/preference",
                vec![],
                "/weapi/tag/my/preference/get",
                json!({}),
            ),
            // 电台 / 节目
            (
                "/dj/program/detail",
                vec![("id", "9")],
                "/weapi/dj/program/detail",
                json!({ "id": "9" }),
            ),
            (
                "/dj/detail",
                vec![("rid", "7")],
                "/weapi/djradio/v2/get",
                json!({ "id": "7" }),
            ),
            (
                "/dj/program",
                vec![("rid", "7"), ("asc", "true")],
                "/weapi/dj/program/byradio",
                json!({ "radioId": "7", "limit": 30, "offset": 0, "asc": true }),
            ),
            (
                "/dj/program/toplist",
                vec![],
                "/weapi/program/toplist/v1",
                json!({ "limit": 100, "offset": 0 }),
            ),
            (
                "/dj/recommend",
                vec![],
                "/weapi/djradio/recommend/v1",
                json!({}),
            ),
            // 艺人
            (
                "/top/artists",
                vec![],
                "/weapi/artist/top",
                json!({ "limit": 50, "offset": 0, "total": true }),
            ),
            (
                "/toplist/artist",
                vec![("type", "2")],
                "/weapi/toplist/artist",
                json!({ "type": "2", "limit": 100, "offset": 0, "total": true }),
            ),
            // 有声书
            (
                "/voicelist/detail",
                vec![("id", "5")],
                "/eapi/voice/workbench/voicelist/detail",
                json!({ "id": "5" }),
            ),
            (
                "/voicelist/list",
                vec![("voiceListId", "5")],
                "/eapi/voice/workbench/voices/by/voicelist",
                json!({ "limit": "200", "offset": "0", "voiceListId": "5" }),
            ),
        ]
    }

    /// 「我的」页相关的新接口：(路由, 请求参数, 期望的上游路径, 期望的请求数据；xeapi 无法解密，期望值写 null)
    #[allow(clippy::type_complexity)]
    fn profile_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            (
                "/user/account",
                vec![],
                "/weapi/nuser/account/get",
                json!({}),
            ),
            (
                "/user/detail/new",
                vec![("uid", "123")],
                "/eapi/w/v1/user/detail/123",
                json!({"all":"true","userId":"123"}),
            ),
            ("/user/level", vec![], "/weapi/user/level", json!({})),
            ("/user/subcount", vec![], "/weapi/subcount", json!({})),
            (
                "/user/follows",
                vec![("uid", "123")],
                "/weapi/user/getfollows/123",
                json!({"offset":0,"limit":30,"order":true}),
            ),
            (
                "/user/followeds",
                vec![("uid", "123")],
                "/eapi/user/getfolloweds/123",
                json!({"userId":"123","time":"0","limit":20,"offset":0,"getcounts":"true"}),
            ),
            (
                "/user/medal",
                vec![("uid", "123")],
                "/eapi/medal/user/page",
                json!({"uid":"123"}),
            ),
            (
                "/user/record",
                vec![("uid", "123")],
                "/weapi/v1/play/record",
                json!({"uid":"123","type":0}),
            ),
            (
                "/user/social/status",
                vec![("uid", "123")],
                "/eapi/social/user/status",
                json!({"visitorId":"123"}),
            ),
            (
                "/user/social/status/rcmd",
                vec![],
                "/eapi/social/user/status/rcmd",
                json!({}),
            ),
            (
                "/user/binding",
                vec![("uid", "123")],
                "/weapi/v1/user/bindings/123",
                json!({}),
            ),
            (
                "/user/playlist/collect",
                vec![("uid", "123")],
                "/eapi/user/playlist/collect",
                json!({"limit":"100","offset":"0","userId":"123","isWebview":"true","includeRedHeart":"true","includeTop":"true"}),
            ),
            (
                "/playmode/intelligence/list",
                vec![("id", "5"), ("pid", "6")],
                "/eapi/playmode/intelligence/list",
                json!({"songId":"5","type":"fromPlayOne","playlistId":"6","startMusicId":"5","count":1}),
            ),
            (
                "/playmode/intelligence/list",
                vec![("id", "5"), ("pid", "6"), ("sid", "9"), ("count", "3")],
                "/eapi/playmode/intelligence/list",
                json!({"songId":"5","type":"fromPlayOne","playlistId":"6","startMusicId":"9","count":"3"}),
            ),
            (
                "/record/recent/song",
                vec![],
                "/weapi/play-record/song/list",
                json!({"limit":100}),
            ),
            (
                "/record/recent/playlist",
                vec![],
                "/weapi/play-record/playlist/list",
                json!({"limit":100}),
            ),
            (
                "/record/recent/album",
                vec![],
                "/weapi/play-record/album/list",
                json!({"limit":100}),
            ),
            (
                "/record/recent/video",
                vec![],
                "/weapi/play-record/newvideo/list",
                json!({"limit":100}),
            ),
            (
                "/record/recent/voice",
                vec![],
                "/weapi/play-record/voice/list",
                json!({"limit":100}),
            ),
            (
                "/record/recent/dj",
                vec![],
                "/weapi/play-record/djradio/list",
                json!({"limit":100}),
            ),
            (
                "/recent/listen/list",
                vec![],
                "/eapi/pc/recent/listen/list",
                json!({}),
            ),
            (
                "/user/cloud",
                vec![],
                "/weapi/v1/cloud/get",
                json!({"limit":30,"offset":0}),
            ),
            (
                "/user/cloud/detail",
                vec![("id", "1, 2 ,3")],
                "/weapi/v1/cloud/get/byids",
                json!({"songIds":["1","2","3"]}),
            ),
            ("/yunbei", vec![], "/weapi/point/signed/get", json!({})),
            ("/yunbei/info", vec![], "/weapi/v1/user/info", json!({})),
            ("/yunbei/today", vec![], "/weapi/point/today/get", json!({})),
            (
                "/yunbei/tasks",
                vec![],
                "/weapi/usertool/task/list/all",
                json!({}),
            ),
            (
                "/yunbei/tasks/todo",
                vec![],
                "/weapi/usertool/task/todo/query",
                json!({}),
            ),
            (
                "/yunbei/task/list/v1",
                vec![],
                "/weapi/ad/power/yunbei/distribution/list",
                json!({}),
            ),
            (
                "/user/dj",
                vec![("uid", "123")],
                "/weapi/dj/program/123",
                json!({"limit":30,"offset":0}),
            ),
            (
                "/dj/sublist",
                vec![],
                "/weapi/djradio/get/subed",
                json!({"limit":30,"offset":0,"total":true}),
            ),
            (
                "/album/sublist",
                vec![],
                "/weapi/album/sublist",
                json!({"limit":25,"offset":0,"total":true}),
            ),
            (
                "/artist/sublist",
                vec![],
                "/weapi/artist/sublist",
                json!({"limit":25,"offset":0,"total":true}),
            ),
            (
                "/mv/sublist",
                vec![],
                "/weapi/cloudvideo/allvideo/sublist",
                json!({"limit":25,"offset":0,"total":true}),
            ),
            (
                "/digitalAlbum/purchased",
                vec![],
                "/weapi/digitalAlbum/purchased",
                json!({"limit":30,"offset":0,"total":true}),
            ),
            (
                "/mlog/mycollect",
                vec![],
                "/xeapi/mlog/mycollect/bytime/get",
                json!(null),
            ),
            (
                "/vip/info",
                vec![("uid", "123")],
                "/weapi/music-vip-membership/front/vip/info",
                json!({"userId":"123"}),
            ),
            (
                "/vip/info",
                vec![],
                "/weapi/music-vip-membership/front/vip/info",
                json!({"userId":""}),
            ),
            (
                "/vip/info/v2",
                vec![("uid", "123")],
                "/weapi/music-vip-membership/client/vip/info",
                json!({"userId":"123"}),
            ),
            (
                "/vip/growthpoint",
                vec![],
                "/weapi/vipnewcenter/app/level/growhpoint/basic",
                json!({}),
            ),
            (
                "/vip/growthpoint/details",
                vec![],
                "/weapi/vipnewcenter/app/level/growth/details",
                json!({"limit":20,"offset":0}),
            ),
            (
                "/vip/tasks",
                vec![],
                "/weapi/vipnewcenter/app/level/task/list",
                json!({}),
            ),
            (
                "/vip/tasks/v1",
                vec![("id", "123")],
                "/xeapi/middle/vip/mission/user/progress/list",
                json!(null),
            ),
            (
                "/vip/timemachine",
                vec![],
                "/weapi/vipmusic/newrecord/weekflow",
                json!({}),
            ),
            (
                "/vip/timemachine",
                vec![("startTime", "1"), ("endTime", "2")],
                "/weapi/vipmusic/newrecord/weekflow",
                json!({"startTime":"1","endTime":"2","type":1,"limit":60}),
            ),
            (
                "/vip/sign/info",
                vec![],
                "/weapi/vipnewcenter/app/user/sign/info",
                json!({}),
            ),
            (
                "/vip/sign/detail",
                vec![("timestamp", "111")],
                "/eapi/vipnewcenter/app/level/user/checkin/history/detail",
                json!({"signDayTime":"111","type":"1"}),
            ),
            (
                "/vip/sign/history",
                vec![],
                "/eapi/vipnewcenter/app/minidesk/music/sign/pc",
                json!({"type":"0"}),
            ),
            (
                "/signin/progress",
                vec![],
                "/weapi/act/modules/signin/v2/progress",
                json!({"moduleId":"1207signin-1207signin"}),
            ),
            (
                "/listen/data/total",
                vec![],
                "/eapi/content/activity/listen/data/total",
                json!({}),
            ),
            (
                "/listen/data/today/song",
                vec![],
                "/eapi/content/activity/listen/data/today/song/play/rank",
                json!({}),
            ),
            (
                "/listen/data/year/report",
                vec![],
                "/eapi/content/activity/listen/data/year/report",
                json!({}),
            ),
            (
                "/listen/data/report",
                vec![],
                "/eapi/content/activity/listen/data/report",
                json!({"type":"week"}),
            ),
            (
                "/listen/data/realtime/report",
                vec![],
                "/eapi/content/activity/listen/data/realtime/report",
                json!({"type":"week"}),
            ),
            (
                "/listen/data/song/play/rank",
                vec![],
                "/eapi/content/activity/listen/data/song/play/rank",
                json!({"type":"month"}),
            ),
        ]
    }

    /// 「音乐应用」页入口相关的接口：好友、评论、收藏和赞、已购、广播电台等
    #[allow(clippy::type_complexity)]
    fn apps_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            (
                "/user/mutualfollow/get",
                vec![("uid", "123")],
                "/eapi/user/mutualfollow/get",
                json!({"friendid":"123"}),
            ),
            (
                "/user/comment/history",
                vec![("uid", "123")],
                "/weapi/comment/user/comment/history",
                json!({"compose_reminder":"true","compose_hot_comment":"true","limit":10,"user_id":"123","time":0}),
            ),
            (
                "/topic/sublist",
                vec![],
                "/weapi/topic/sublist",
                json!({"limit":50,"offset":0,"total":true}),
            ),
            (
                "/playlist/mylike",
                vec![],
                "/weapi/mlog/playlist/mylike/bytime/get",
                json!({"time":"-1","limit":"12"}),
            ),
            (
                "/song/purchased",
                vec![],
                "/weapi/single/mybought/song/list",
                json!({"limit":20,"offset":0}),
            ),
            (
                "/broadcast/category/region/get",
                vec![],
                "/eapi/voice/broadcast/category/region/get",
                json!({}),
            ),
            (
                "/broadcast/channel/collect/list",
                vec![],
                "/eapi/content/channel/collect/list",
                json!({"contentType":"BROADCAST","limit":"99999","timeReverseOrder":"true","startDate":"4762584922000"}),
            ),
            (
                "/broadcast/channel/currentinfo",
                vec![("id", "5")],
                "/eapi/voice/broadcast/channel/currentinfo",
                json!({"channelId":"5"}),
            ),
            (
                "/broadcast/channel/list",
                vec![],
                "/eapi/voice/broadcast/channel/list",
                json!({"categoryId":"0","regionId":"0","limit":"20","lastId":"0","score":"-1"}),
            ),
            (
                "/voicelist/my/created",
                vec![],
                "/weapi/social/my/created/voicelist/v1",
                json!({"limit":20}),
            ),
        ]
    }

    #[tokio::test]
    async fn apps_modules_send_the_expected_path_crypto_and_params() {
        for (route, params, want_path, want_data) in apps_cases() {
            let (path, data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }

    /// 搜索相关接口
    #[allow(clippy::type_complexity)]
    fn search_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            (
                "/cloudsearch",
                vec![("keywords", "海阔天空"), ("type", "1000"), ("limit", "10")],
                "/eapi/cloudsearch/pc",
                json!({ "s": "海阔天空", "type": "1000", "limit": "10", "offset": 0, "total": true }),
            ),
            // 没传 keywords 时请求里不应该有 s 字段（对应 JS 的 undefined）
            (
                "/cloudsearch",
                vec![],
                "/eapi/cloudsearch/pc",
                json!({ "type": 1, "limit": 30, "offset": 0, "total": true }),
            ),
            (
                "/search/default",
                vec![],
                "/eapi/search/defaultkeyword/get",
                json!({}),
            ),
            // 搜索页的三个新接口：关键词用 keyword，也认 keywords；没传时是空字符串而不是省略
            (
                "/search/suggest/mobile",
                vec![("keyword", "海阔")],
                "/weapi/search/suggest/keyword/get",
                json!({ "keyword": "海阔" }),
            ),
            (
                "/search/suggest/mobile",
                vec![("keywords", "海阔")],
                "/weapi/search/suggest/keyword/get",
                json!({ "keyword": "海阔" }),
            ),
            (
                "/search/suggest/mobile",
                vec![],
                "/weapi/search/suggest/keyword/get",
                json!({ "keyword": "" }),
            ),
            (
                "/search/song/list/page",
                vec![("keywords", "如果呢")],
                "/weapi/search/song/list/page",
                json!({ "keyword": "如果呢", "limit": 30, "offset": 0, "scene": "normal" }),
            ),
            (
                "/search/song/list/page",
                vec![
                    ("keyword", "a"),
                    ("keywords", "b"),
                    ("limit", "10"),
                    ("offset", "20"),
                    ("scene", "x"),
                ],
                "/weapi/search/song/list/page",
                json!({ "keyword": "a", "limit": "10", "offset": "20", "scene": "x" }),
            ),
            (
                "/search/lyric",
                vec![("keywords", "晴天")],
                "/weapi/search/resource/lyric",
                json!({ "keyword": "晴天", "limit": 30, "offset": 0 }),
            ),
            (
                "/search/hot/detail",
                vec![],
                "/weapi/hotsearchlist/get",
                json!({}),
            ),
            (
                "/search/multimatch",
                vec![("keywords", "周杰伦")],
                "/weapi/search/suggest/multimatch",
                json!({ "type": 1, "s": "周杰伦" }),
            ),
            (
                "/search/multimatch",
                vec![],
                "/weapi/search/suggest/multimatch",
                json!({ "type": 1, "s": "" }),
            ),
        ]
    }

    #[tokio::test]
    async fn search_modules_send_the_expected_path_crypto_and_params() {
        for (route, params, want_path, want_data) in search_cases() {
            let (path, data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }

    #[tokio::test]
    async fn scrobble_sends_startplay_then_play_with_the_osx_identity() {
        let reqs = run_module(
            "/scrobble",
            &[("id", "347230"), ("sourceid", "3778678"), ("time", "187")],
        )
        .await;
        assert_eq!(reqs.len(), 2, "应当连发 startplay 和 play 两次请求");
        let logs = |i: usize| -> Value {
            let (path, data) = decode(&reqs[i]);
            assert_eq!(path, "/eapi/feedback/weblog");
            serde_json::from_str(data["logs"].as_str().expect("logs 是 JSON 字符串")).unwrap()
        };
        assert_eq!(
            logs(0),
            json!([{ "action": "startplay", "json": {
                "id": "347230", "type": "song", "mainsite": "1", "mainsiteWeb": "1",
                "content": "id=3778678" } }])
        );
        assert_eq!(
            logs(1),
            json!([{ "action": "play", "json": {
                "download": 0, "end": "playend", "id": "347230", "sourceId": "3778678",
                "time": "187", "type": "song", "wifi": 0, "source": "list",
                "mainsite": "1", "mainsiteWeb": "1", "content": "id=3778678" } }])
        );
        // 上游用的是 os=osx 的身份：cookie 里是 os=osx，UA 是桌面版的
        for r in &reqs {
            assert!(
                r.cookie.contains("os=osx"),
                "cookie 里应有 os=osx: {}",
                r.cookie
            );
            assert!(r.user_agent.contains("Macintosh"), "UA: {}", r.user_agent);
        }
    }

    #[tokio::test]
    async fn scrobble_omits_missing_fields_like_js_undefined() {
        let reqs = run_module("/scrobble", &[("id", "1")]).await;
        let (_, data) = decode(&reqs[1]);
        let logs: Value = serde_json::from_str(data["logs"].as_str().unwrap()).unwrap();
        let play = &logs[0]["json"];
        assert!(play.get("time").is_none() && play.get("sourceId").is_none());
        assert_eq!(play["content"], "id=undefined");
    }

    /// 「关注」页相关的接口：动态流、关注关系、话题，以及关注 / 点赞两个操作
    #[allow(clippy::type_complexity)]
    fn follow_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            (
                "/event",
                vec![],
                "/weapi/v1/event/get",
                json!({"pagesize":20,"lasttime":-1}),
            ),
            (
                "/user/event",
                vec![("uid", "123")],
                "/eapi/event/get/123",
                json!({"getcounts":true,"time":-1,"limit":30,"total":false,"fromRN":"true"}),
            ),
            (
                "/user/event",
                vec![("uid", "123"), ("lasttime", "5"), ("limit", "10")],
                "/eapi/event/get/123",
                json!({"getcounts":true,"time":"5","limit":"10","total":false,"fromRN":"true"}),
            ),
            (
                "/user/follow/mixed",
                vec![],
                "/eapi/user/follow/users/mixed/get/v2",
                json!({"authority":"false","page":"{\"size\":30,\"cursor\":0}","scene":0,"size":30,"sortType":"0"}),
            ),
            (
                "/user/follow/mixed",
                vec![("size", "10"), ("cursor", "5"), ("scene", "2")],
                "/eapi/user/follow/users/mixed/get/v2",
                json!({"authority":"false","page":"{\"size\":\"10\",\"cursor\":\"5\"}","scene":"2","size":"10","sortType":"0"}),
            ),
            (
                "/comment/event",
                vec![("threadId", "A_EV_2_1")],
                "/weapi/v1/resource/comments/A_EV_2_1",
                json!({"limit":20,"offset":0,"beforeTime":0}),
            ),
            (
                "/event/search",
                vec![("keywords", "周杰伦")],
                "/weapi/event/search/list/get/v1",
                json!({"keyword":"周杰伦","limit":30,"offset":0}),
            ),
            (
                "/event/search",
                vec![("keyword", "a"), ("keywords", "b")],
                "/weapi/event/search/list/get/v1",
                json!({"keyword":"a","limit":30,"offset":0}),
            ),
            (
                "/hot/topic",
                vec![],
                "/weapi/act/hot",
                json!({"limit":20,"offset":0}),
            ),
            (
                "/topic/detail",
                vec![("actid", "9")],
                "/weapi/act/detail",
                json!({"actid":"9"}),
            ),
            (
                "/topic/detail/event/hot",
                vec![("actid", "9")],
                "/weapi/act/event/hot",
                json!({"actid":"9"}),
            ),
            (
                "/follow",
                vec![("id", "123"), ("t", "1")],
                "/weapi/user/follow/123",
                json!({}),
            ),
            (
                "/follow",
                vec![("id", "123")],
                "/weapi/user/delfollow/123",
                json!({}),
            ),
            // 评论点赞：评论动态时没传 threadId，字段应当省略而不是 null
            (
                "/comment/like",
                vec![("t", "1"), ("type", "0"), ("id", "5"), ("cid", "9")],
                "/weapi/v1/comment/like",
                json!({ "threadId": "R_SO_4_5", "commentId": "9" }),
            ),
            (
                "/comment/like",
                vec![("t", "1"), ("type", "6"), ("id", "5"), ("cid", "9")],
                "/weapi/v1/comment/like",
                json!({ "commentId": "9" }),
            ),
            (
                "/follow",
                vec![("id", "123"), ("t", "2")],
                "/weapi/user/delfollow/123",
                json!({}),
            ),
            (
                "/resource/like",
                vec![("t", "1"), ("type", "0"), ("id", "5")],
                "/weapi/resource/like",
                json!({"threadId":"R_SO_4_5"}),
            ),
            (
                "/resource/like",
                vec![("type", "0"), ("id", "5")],
                "/weapi/resource/unlike",
                json!({"threadId":"R_SO_4_5"}),
            ),
            (
                "/resource/like",
                vec![("t", "1"), ("type", "6"), ("threadId", "A_EV_2_77")],
                "/weapi/resource/like",
                json!({"threadId":"A_EV_2_77"}),
            ),
        ]
    }

    #[tokio::test]
    async fn follow_modules_send_the_expected_path_crypto_and_params() {
        for (route, params, want_path, want_data) in follow_cases() {
            let (path, data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }

    /// 播放页相关的接口（第一批）
    #[allow(clippy::type_complexity)]
    fn playback_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            (
                "/song/red/count",
                vec![("id", "5")],
                "/eapi/song/red/count",
                json!({ "songId": "5" }),
            ),
            (
                "/song/chorus",
                vec![("id", "5")],
                "/eapi/song/chorus",
                json!({ "ids": "[\"5\"]" }),
            ),
            // id 没传时和 JS 的 JSON.stringify([undefined]) 一样是 "[null]"
            (
                "/song/chorus",
                vec![],
                "/eapi/song/chorus",
                json!({ "ids": "[null]" }),
            ),
            (
                "/song/creators",
                vec![("id", "5")],
                "/eapi/song/creators",
                json!({ "songId": "5" }),
            ),
            (
                "/playlist/tracks",
                vec![("op", "add"), ("pid", "9"), ("tracks", "1,2")],
                "/eapi/playlist/manipulate/tracks",
                json!({ "op": "add", "pid": "9", "trackIds": "[\"1\",\"2\"]", "imme": "true" }),
            ),
            // 歌曲百科、相似推荐、评论、艺人（第二批）
            (
                "/song/wiki/summary",
                vec![("id", "5")],
                "/eapi/song/play/about/block/page",
                json!({ "songId": "5" }),
            ),
            (
                "/music/first/listen/info",
                vec![("id", "5")],
                "/eapi/content/activity/music/first/listen/info",
                json!({ "songId": "5" }),
            ),
            (
                "/simi/song",
                vec![("id", "5")],
                "/weapi/v1/discovery/simiSong",
                json!({ "songid": "5", "limit": 50, "offset": 0 }),
            ),
            (
                "/simi/song",
                vec![("id", "5"), ("limit", "10"), ("offset", "20")],
                "/weapi/v1/discovery/simiSong",
                json!({ "songid": "5", "limit": "10", "offset": "20" }),
            ),
            (
                "/simi/playlist",
                vec![("id", "5")],
                "/weapi/discovery/simiPlaylist",
                json!({ "songid": "5", "limit": 50, "offset": 0 }),
            ),
            (
                "/comment/music",
                vec![("id", "5")],
                "/weapi/v1/resource/comments/R_SO_4_5",
                json!({ "rid": "5", "limit": 20, "offset": 0, "beforeTime": 0 }),
            ),
            (
                "/comment/music",
                vec![("id", "5"), ("limit", "5"), ("before", "123")],
                "/weapi/v1/resource/comments/R_SO_4_5",
                json!({ "rid": "5", "limit": "5", "offset": 0, "beforeTime": "123" }),
            ),
            (
                "/artist/detail",
                vec![("id", "7")],
                "/eapi/artist/head/info/get",
                json!({ "id": "7" }),
            ),
            // 收藏艺人：t=1 收藏，其他取消；artistIds 是拼出来的字符串
            (
                "/artist/sub",
                vec![("id", "7"), ("t", "1")],
                "/weapi/artist/sub",
                json!({ "artistId": "7", "artistIds": "[7]" }),
            ),
            (
                "/artist/sub",
                vec![("id", "7")],
                "/weapi/artist/unsub",
                json!({ "artistId": "7", "artistIds": "[7]" }),
            ),
            (
                "/artist/sub",
                vec![("id", "7"), ("t", "2")],
                "/weapi/artist/unsub",
                json!({ "artistId": "7", "artistIds": "[7]" }),
            ),
            // MV、下载、批量评论数（第三批）
            (
                "/mv/detail",
                vec![("mvid", "3")],
                "/weapi/v1/mv/detail",
                json!({ "id": "3" }),
            ),
            (
                "/mv/url",
                vec![("id", "3")],
                "/weapi/song/enhance/play/mv/url",
                json!({ "id": "3", "r": 1080 }),
            ),
            (
                "/mv/url",
                vec![("id", "3"), ("r", "720")],
                "/weapi/song/enhance/play/mv/url",
                json!({ "id": "3", "r": "720" }),
            ),
            (
                "/song/download/url/v1",
                vec![("id", "5"), ("level", "exhigh")],
                "/eapi/song/enhance/download/url/v1",
                json!({ "id": "5", "immerseType": "c51", "level": "exhigh" }),
            ),
            // level 没传时，字段不出现（JS 的 undefined）
            (
                "/song/download/url/v1",
                vec![("id", "5")],
                "/eapi/song/enhance/download/url/v1",
                json!({ "id": "5", "immerseType": "c51" }),
            ),
            (
                "/comment/info/list",
                vec![("ids", "1, 2,,3")],
                "/weapi/resource/commentInfo/list",
                json!({ "resourceType": "4", "resourceIds": "[\"1\",\"2\",\"3\"]" }),
            ),
            (
                "/comment/info/list",
                vec![("id", "9"), ("type", "2")],
                "/weapi/resource/commentInfo/list",
                json!({ "resourceType": "0", "resourceIds": "[\"9\"]" }),
            ),
            (
                "/comment/info/list",
                vec![("id", "9"), ("type", "6")],
                "/weapi/resource/commentInfo/list",
                json!({ "resourceType": "2", "resourceIds": "[\"9\"]" }),
            ),
            // 不认识的类型：resourceType 字段不出现
            (
                "/comment/info/list",
                vec![("id", "9"), ("type", "99")],
                "/weapi/resource/commentInfo/list",
                json!({ "resourceIds": "[\"9\"]" }),
            ),
        ]
    }

    #[tokio::test]
    async fn playback_modules_send_the_expected_path_crypto_and_params() {
        for (route, params, want_path, want_data) in playback_cases() {
            let (path, data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }

    #[tokio::test]
    async fn song_download_vivid_switches_the_cookie_to_android() {
        let vivid = run_module("/song/download/url/v1", &[("id", "5"), ("level", "vivid")]).await;
        assert!(
            vivid[0].cookie.contains("os=android"),
            "cookie: {}",
            vivid[0].cookie
        );
        assert!(
            vivid[0].cookie.contains("appver=9.5.61"),
            "cookie: {}",
            vivid[0].cookie
        );
        // 其他音质不改 cookie
        let normal = run_module("/song/download/url/v1", &[("id", "5"), ("level", "exhigh")]).await;
        assert!(
            !normal[0].cookie.contains("os=android"),
            "cookie: {}",
            normal[0].cookie
        );
    }

    #[tokio::test]
    async fn playlist_tracks_success_keeps_the_nested_upstream_envelope() {
        let (reqs, result) = run_module_with(
            "/playlist/tracks",
            &[("op", "add"), ("pid", "9"), ("tracks", "1")],
            vec![r#"{"code":200,"count":1}"#],
        )
        .await;
        assert_eq!(reqs.len(), 1);
        let ans = result.expect("成功");
        assert_eq!(ans.status, 200);
        // 上游：body 是 { status, body, cookie }，网易云的返回在 body.body 里
        assert_eq!(ans.body["status"], 200);
        assert_eq!(ans.body["body"], json!({ "code": 200, "count": 1 }));
        assert!(ans.body["cookie"].is_array());
    }

    #[tokio::test]
    async fn playlist_tracks_retries_with_doubled_ids_on_512() {
        let (reqs, result) = run_module_with(
            "/playlist/tracks",
            &[("op", "add"), ("pid", "9"), ("tracks", "1,2")],
            vec![r#"{"code":512,"message":"已在歌单中"}"#, r#"{"code":200}"#],
        )
        .await;
        assert_eq!(reqs.len(), 2, "512 之后应当再请求一次");
        let ids = |i: usize| decode(&reqs[i]).1["trackIds"].as_str().unwrap().to_string();
        assert_eq!(ids(0), r#"["1","2"]"#);
        assert_eq!(ids(1), r#"["1","2","1","2"]"#, "重试时每个 id 重复一遍");
        // 重试的结果原样返回（不再套那层嵌套）
        assert_eq!(result.expect("重试成功").body["code"], 200);
    }

    #[tokio::test]
    async fn playlist_tracks_other_errors_come_back_as_http_200_with_the_error_body() {
        let (reqs, result) = run_module_with(
            "/playlist/tracks",
            &[("op", "add"), ("pid", "9"), ("tracks", "1")],
            vec![r#"{"code":404,"message":"歌单不存在"}"#],
        )
        .await;
        assert_eq!(reqs.len(), 1, "非 512 的错误不重试");
        let ans = result.expect("上游把错误包成 200 返回");
        assert_eq!(ans.status, 200);
        assert_eq!(ans.body["code"], 404);
    }

    #[tokio::test]
    async fn playlist_tracks_without_tracks_fails_like_upstream() {
        let (reqs, result) = run_module_with(
            "/playlist/tracks",
            &[("op", "add"), ("pid", "9")],
            vec![r#"{"code":200}"#],
        )
        .await;
        assert!(reqs.is_empty(), "没传 tracks 不应该发请求");
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn profile_modules_send_the_expected_path_crypto_and_params() {
        for (route, params, want_path, want_data) in profile_cases() {
            let (path, data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }

    #[tokio::test]
    async fn home_modules_send_the_expected_path_crypto_and_params() {
        for (route, params, want_path, want_data) in home_cases() {
            let (path, data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }

    #[test]
    fn route_rule_matches_upstream_including_the_special_table() {
        assert_eq!(route_of("song_url_v1"), "/song/url/v1");
        assert_eq!(route_of("daily_signin"), "/daily_signin");
        assert_eq!(route_of("personal_fm"), "/personal_fm");
        assert_eq!(
            route_of("digitalAlbum_purchased"),
            "/digitalAlbum/purchased"
        );
    }

    #[test]
    fn every_home_case_is_registered_and_names_follow_the_file_convention() {
        let routes: Vec<String> = registry().into_iter().map(|(_, r, _)| r).collect();
        for (route, ..) in home_cases()
            .into_iter()
            .chain(profile_cases())
            .chain(follow_cases())
            .chain(playback_cases())
            .chain(apps_cases())
        {
            assert!(routes.contains(&route.to_string()), "{route} 没有注册");
        }
    }
}
