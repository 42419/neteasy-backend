//! 对应 NeteaseCloudMusicApi 的 `module/`：一个接口一个文件。文件 `song_url_v1.rs` 对应路由 `/song/url/v1`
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
    // 上游文件名自带连字符，不能按 `_ -> /` 生成路由。
    ("rep_ugc_user_collect_vip", "/rep/ugc/user/collect-vip"),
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
    album_detail,
    album_detail_dynamic,
    album_list,
    album_list_style,
    album_new,
    album_newest,
    album_privilege,
    album_songsaleboard,
    album_sub,
    album_sublist,
    artist_album,
    artist_desc,
    artist_detail,
    artist_detail_dynamic,
    artist_fans,
    artist_follow_count,
    artist_list,
    artist_mv,
    artist_new_mv,
    artist_new_song,
    artist_new_song_mv_list_v2,
    artist_new_song_playall,
    artist_songs,
    artist_sub,
    artist_sublist,
    artist_top_song,
    artist_video,
    artists,
    banner,
    broadcast_category_region_get,
    broadcast_channel_collect_list,
    broadcast_channel_currentinfo,
    broadcast_channel_list,
    cloudsearch,
    comment,
    comment_add,
    comment_album,
    comment_default_text,
    comment_delete,
    comment_dj,
    comment_event,
    comment_floor,
    comment_hot,
    comment_hotwall_square_info,
    comment_hug_list,
    comment_info_list,
    comment_like,
    comment_music,
    comment_mv,
    comment_new,
    comment_playlist,
    comment_reply,
    comment_report,
    comment_video,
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
    mv_all,
    mv_detail,
    mv_detail_info,
    mv_exclusive_rcmd,
    mv_first,
    mv_sub,
    mv_sublist,
    mv_url,
    personalized,
    personalized_djprogram,
    personalized_mv,
    personalized_newsong,
    personalized_privatecontent,
    personalized_privatecontent_list,
    playlist_category_list,
    playlist_catlist,
    playlist_create,
    playlist_delete,
    playlist_desc_update,
    playlist_detail,
    playlist_detail_dynamic,
    playlist_detail_rcmd_get,
    playlist_highquality_tags,
    playlist_hot,
    playlist_import_name_task_create,
    playlist_import_task_status,
    playlist_mylike,
    playlist_name_update,
    playlist_order_update,
    playlist_privacy,
    playlist_subscribe,
    playlist_subscribers,
    playlist_tags_update,
    playlist_track_add,
    playlist_track_all,
    playlist_track_delete,
    playlist_tracks,
    playlist_update,
    playlist_update_playcount,
    playlist_video_recent,
    playmode_intelligence_list,
    program_recommend,
    recent_listen_list,
    recommend_category_configs,
    recommend_category_set,
    recommend_category_songs,
    recommend_resource,
    recommend_songs,
    recommend_songs_dislike,
    recommend_songs_v1,
    record_recent_album,
    record_recent_dj,
    record_recent_playlist,
    record_recent_song,
    record_recent_video,
    record_recent_voice,
    register_anonimous,
    register_xeapikey,
    related_allvideo,
    resource_like,
    scrobble,
    search,
    search_default,
    search_hot,
    search_hot_detail,
    search_hot_detail_v1,
    search_hot_ids,
    search_lyric,
    search_match,
    search_multimatch,
    search_song_list_page,
    search_suggest,
    search_suggest_mobile,
    search_suggest_pc,
    signin_progress,
    simi_artist,
    simi_playlist,
    simi_song,
    simi_user,
    song_chorus,
    song_cloud_download,
    song_copyright_rcmd,
    song_creators,
    song_detail,
    song_downlist,
    song_download_url,
    song_download_url_v1,
    song_dynamic_cover,
    song_like,
    song_like_check,
    song_lyrics_mark,
    song_lyrics_mark_add,
    song_lyrics_mark_del,
    song_lyrics_mark_user_page,
    song_monthdownlist,
    song_music_detail,
    song_order_update,
    song_purchased,
    song_red_count,
    song_simi_get,
    song_singledownlist,
    song_url,
    song_url_ncmget,
    song_url_v1,
    song_url_v1_302,
    song_wiki_info,
    song_wiki_summary,
    style_album,
    style_artist,
    style_detail,
    style_list,
    style_playlist,
    style_preference,
    style_song,
    top_album,
    top_artists,
    top_list,
    top_mv,
    top_playlist,
    top_playlist_highquality,
    top_song,
    topic_detail,
    topic_detail_event_hot,
    topic_sublist,
    toplist,
    toplist_artist,
    toplist_detail,
    toplist_detail_v2,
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
    video_category_list,
    video_detail,
    video_detail_info,
    video_group,
    video_group_list,
    video_sub,
    video_timeline_all,
    video_timeline_recommend,
    video_url,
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
    activate_init_profile,
    ad_get,
    ad_listening_rights,
    ad_listening_rights_gain,
    aidj_content_rcmd,
    api,
    audio_match,
    avatar_upload,
    banner_v3,
    batch,
    broadcast_sub,
    calendar,
    captcha_safe_sent,
    captcha_sent,
    captcha_sent_v1,
    captcha_verify,
    cellphone_existence_check,
    chart_detail,
    chart_song_detail,
    check_music,
    cloud,
    cloud_import,
    cloud_lyric_get,
    cloud_match,
    cloud_upload_complete,
    cloud_upload_token,
    countries_code_list,
    creator_authinfo_get,
    daily_signin,
    decrypt,
    device_kickoff,
    device_list,
    deviceinfo_center_upload,
    digitalAlbum_detail,
    digitalAlbum_ordering,
    digitalAlbum_sales,
    dislike_list,
    djRadio_top,
    dj_banner,
    dj_category_excludehot,
    dj_category_list,
    dj_category_recommend,
    dj_catelist,
    dj_difm_all_style_channel,
    dj_difm_channel_subscribe,
    dj_difm_channel_unsubscribe,
    dj_difm_playing_tracks_list,
    dj_difm_subscribe_channels_get,
    dj_hot,
    dj_paygift,
    dj_personalize_recommend,
    dj_program_toplist_hours,
    dj_radio_hot,
    dj_recommend_type,
    dj_sub,
    dj_subscriber,
    dj_today_perfered,
    dj_toplist,
    dj_toplist_hours,
    dj_toplist_newcomer,
    dj_toplist_pay,
    dj_toplist_popular,
    eapi_decrypt,
    event_del,
    event_forward,
    event_privacy,
    fans_group_detail,
    fans_group_feed_recommend,
    fans_group_user_group_detail,
    fans_group_user_groups,
    fanscenter_basicinfo_age_get,
    fanscenter_basicinfo_gender_get,
    fanscenter_basicinfo_province_get,
    fanscenter_overview_get,
    fanscenter_trend_list,
    get_userids,
    history_recommend_songs,
    history_recommend_songs_detail,
    hug_comment,
    inner_version,
    lbs_city_code,
    listentogether_accept,
    listentogether_end,
    listentogether_heatbeat,
    listentogether_play_command,
    listentogether_room_check,
    listentogether_room_create,
    listentogether_status,
    listentogether_sync_list_command,
    listentogether_sync_playlist_get,
    login,
    login_cellphone,
    login_refresh,
    logout,
    middle_play_do_lottery,
    middle_play_lottery_remain_chance,
    mlog_music_rcmd,
    mlog_to_video,
    mlog_url,
    msg_comments,
    msg_forwards,
    msg_notices,
    msg_private,
    msg_private_history,
    msg_recentcontact,
    musician_cloudbean,
    musician_cloudbean_obtain,
    musician_data_overview,
    musician_play_trend,
    musician_sign,
    musician_tasks,
    musician_tasks_new,
    musician_vip_tasks,
    nickname_check,
    pl_count,
    playlist_cover_update,
    playmode_song_vector,
    radio_fm_personal,
    radio_fm_personal_mode,
    radio_fm_trash,
    radio_like_v1,
    radio_sport_get,
    rebind,
    register_cellphone,
    register_checktoken_android,
    register_checktoken_web,
    register_neapikey,
    related_playlist,
    relay_play_state_submit,
    rep_ugc_activity_collect,
    rep_ugc_activity_get,
    rep_ugc_exam_info_get,
    rep_ugc_exam_question_single_get,
    rep_ugc_exam_result_get,
    rep_ugc_exam_start,
    rep_ugc_exam_submit,
    rep_ugc_user_collect_vip,
    rep_ugc_user_get,
    rep_ugc_user_sign,
    rep_ugc_user_vip,
    sati_resource_list,
    sati_resource_list_more,
    sati_resource_sub,
    sati_resource_sub_list,
    sati_tag_list,
    sati_timescene_resources_get,
    scrobble_v1,
    send_album,
    send_playlist,
    send_song,
    send_text,
    setting,
    share_resource,
    sheet_list,
    sheet_preview,
    sign_happy_info,
    simi_mv,
    song_url_match,
    starpick_comments_summary,
    summary_annual,
    thinktank_audit_resource_detail,
    thinktank_audit_resource_update,
    threshold_detail_get,
    ugc_album_get,
    ugc_artist_get,
    ugc_artist_search,
    ugc_detail,
    ugc_mv_get,
    ugc_song_get,
    ugc_user_devote,
    user_audio,
    user_bindingcellphone,
    user_cloud_del,
    user_event_all,
    user_playlist_create,
    user_replacephone,
    user_social_status_edit,
    user_social_status_support,
    user_update,
    verify_getQr,
    verify_qrcodestatus,
    vip_growthpoint_get,
    vip_growthpoint_getall,
    vip_sign,
    voice_delete,
    voice_detail,
    voice_lyric,
    voice_upload,
    voicelist_list_search,
    voicelist_search,
    voicelist_trans,
    weblog,
    yunbei_expense,
    yunbei_rcmd_song,
    yunbei_rcmd_song_history,
    yunbei_receipt,
    yunbei_sign,
    yunbei_task_finish,
    yunbei_task_finish_v1,
    yunbei_task_recommend_song,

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
        assert_eq!(
            route_of("rep_ugc_user_collect_vip"),
            "/rep/ugc/user/collect-vip"
        );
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

    #[allow(clippy::type_complexity)]
    fn port_cases() -> Vec<(
        &'static str,
        Vec<(&'static str, &'static str)>,
        &'static str,
        Value,
    )> {
        vec![
            (
                "/album/detail",
                vec![("id", "1")],
                "/weapi/vipmall/albumproduct/detail",
                json!({"id": "1"}),
            ),
            (
                "/album/detail/dynamic",
                vec![("id", "1")],
                "/weapi/album/detail/dynamic",
                json!({"id": "1"}),
            ),
            (
                "/album/list",
                vec![("area", "ZH"), ("limit", "5"), ("type", "NEW")],
                "/weapi/vipmall/albumproduct/list",
                json!({"limit": "5", "offset": 0, "total": true, "area": "ZH", "type": "NEW"}),
            ),
            (
                "/album/list/style",
                vec![],
                "/weapi/vipmall/appalbum/album/style",
                json!({"limit": 10, "offset": 0, "total": true, "area": "Z_H"}),
            ),
            (
                "/album/new",
                vec![("area", "EA")],
                "/weapi/album/new",
                json!({"limit": 30, "offset": 0, "total": true, "area": "EA"}),
            ),
            (
                "/album/newest",
                vec![],
                "/weapi/discovery/newAlbum",
                json!({}),
            ),
            (
                "/album/privilege",
                vec![("id", "1")],
                "/eapi/album/privilege",
                json!({"id": "1"}),
            ),
            (
                "/album/songsaleboard",
                vec![("type", "year"), ("year", "2024"), ("albumType", "1")],
                "/weapi/feealbum/songsaleboard/year/type",
                json!({"albumType": "1", "year": "2024"}),
            ),
            (
                "/album/songsaleboard",
                vec![],
                "/weapi/feealbum/songsaleboard/daily/type",
                json!({"albumType": 0}),
            ),
            (
                "/album/sub",
                vec![("t", "1"), ("id", "2")],
                "/weapi/album/sub",
                json!({"id": "2"}),
            ),
            (
                "/album/sub",
                vec![("id", "2")],
                "/weapi/album/unsub",
                json!({"id": "2"}),
            ),
            (
                "/artist/album",
                vec![("id", "3"), ("limit", "5"), ("offset", "2")],
                "/weapi/artist/albums/3",
                json!({"limit": "5", "offset": "2", "total": true}),
            ),
            (
                "/artist/desc",
                vec![("id", "3")],
                "/weapi/artist/introduction",
                json!({"id": "3"}),
            ),
            (
                "/artist/detail/dynamic",
                vec![("id", "3")],
                "/eapi/artist/detail/dynamic",
                json!({"id": "3"}),
            ),
            (
                "/artist/fans",
                vec![("id", "3")],
                "/weapi/artist/fans/get",
                json!({"id": "3", "limit": 20, "offset": 0}),
            ),
            (
                "/artist/follow/count",
                vec![("id", "3")],
                "/weapi/artist/follow/count/get",
                json!({"id": "3"}),
            ),
            (
                "/artist/list",
                vec![
                    ("initial", "a"),
                    ("type", "2"),
                    ("area", "7"),
                    ("limit", "5"),
                ],
                "/weapi/v1/artist/list",
                json!({"initial": 65, "offset": 0, "limit": "5", "total": true, "type": "2", "area": "7"}),
            ),
            (
                "/artist/list",
                vec![],
                "/weapi/v1/artist/list",
                json!({"offset": 0, "limit": 30, "total": true, "type": "1"}),
            ),
            (
                "/artist/mv",
                vec![("id", "3"), ("limit", "4"), ("offset", "1")],
                "/weapi/artist/mvs",
                json!({"artistId": "3", "limit": "4", "offset": "1", "total": true}),
            ),
            (
                "/artist/new/mv",
                vec![("limit", "5"), ("before", "123")],
                "/weapi/sub/artist/new/works/mv/list",
                json!({"limit": "5", "startTimestamp": "123"}),
            ),
            (
                "/artist/new/song",
                vec![("limit", "5"), ("before", "123")],
                "/weapi/sub/artist/new/works/song/list",
                json!({"limit": "5", "startTimestamp": "123"}),
            ),
            (
                "/artist/new/song/mv/list/v2",
                vec![
                    ("before", "100"),
                    ("sourceType", "2"),
                    ("limit", "3"),
                    ("firstRequest", "false"),
                ],
                "/eapi/sub/artist/new/works/song-mv/list/v2",
                json!({"startTimestamp": "100", "sourceType": "2", "limit": "3", "firstRequest": "false"}),
            ),
            (
                "/artist/new/song/playall",
                vec![],
                "/eapi/sub/artist/new/works/song/playall",
                json!({}),
            ),
            (
                "/artist/songs",
                vec![("id", "3")],
                "/eapi/v1/artist/songs",
                json!({"id": "3", "private_cloud": "true", "work_type": 1, "order": "hot", "offset": 0, "limit": 100}),
            ),
            (
                "/artist/top/song",
                vec![("id", "3")],
                "/weapi/artist/top/song",
                json!({"id": "3"}),
            ),
            (
                "/artist/video",
                vec![("id", "3"), ("size", "5"), ("cursor", "2"), ("order", "1")],
                "/weapi/mlog/artist/video",
                json!({"artistId": "3", "page": "{\"size\":\"5\",\"cursor\":\"2\"}", "tab": 0, "order": "1"}),
            ),
            (
                "/artists",
                vec![("id", "3")],
                "/weapi/v1/artist/3",
                json!({}),
            ),
            (
                "/comment/album",
                vec![("id", "9")],
                "/weapi/v1/resource/comments/R_AL_3_9",
                json!({"rid": "9", "limit": 20, "offset": 0, "beforeTime": 0}),
            ),
            (
                "/comment/dj",
                vec![("id", "9")],
                "/weapi/v1/resource/comments/A_DJ_1_9",
                json!({"rid": "9", "limit": 20, "offset": 0, "beforeTime": 0}),
            ),
            (
                "/comment/mv",
                vec![("id", "9")],
                "/weapi/v1/resource/comments/R_MV_5_9",
                json!({"rid": "9", "limit": 20, "offset": 0, "beforeTime": 0}),
            ),
            (
                "/comment/playlist",
                vec![("id", "9")],
                "/weapi/v1/resource/comments/A_PL_0_9",
                json!({"rid": "9", "limit": 20, "offset": 0, "beforeTime": 0}),
            ),
            (
                "/comment/video",
                vec![("id", "9")],
                "/weapi/v1/resource/comments/R_VI_62_9",
                json!({"rid": "9", "limit": 20, "offset": 0, "beforeTime": 0}),
            ),
            (
                "/comment/default/text",
                vec![("threadId", "abc")],
                "/weapi/comment/default/text",
                json!({"threadId": "abc"}),
            ),
            (
                "/comment/floor",
                vec![
                    ("type", "0"),
                    ("id", "9"),
                    ("parentCommentId", "5"),
                    ("time", "123"),
                ],
                "/weapi/resource/comment/floor/get",
                json!({"parentCommentId": "5", "threadId": "R_SO_4_9", "time": "123", "limit": 20}),
            ),
            (
                "/comment/hot",
                vec![("type", "1"), ("id", "9")],
                "/weapi/v1/resource/hotcomments/R_MV_5_9",
                json!({"rid": "9", "limit": 20, "offset": 0, "beforeTime": 0}),
            ),
            (
                "/comment/hotwall/square/info",
                vec![],
                "/weapi/comment/hotwall/today/squareinfo/get",
                json!({}),
            ),
            (
                "/comment/hug/list",
                vec![("type", "0"), ("sid", "9"), ("uid", "1"), ("cid", "2")],
                "/eapi/v2/resource/comments/hug/list",
                json!({"targetUserId": "1", "commentId": "2", "cursor": "-1", "threadId": "R_SO_4_9", "pageNo": 1, "idCursor": -1, "pageSize": 100}),
            ),
            (
                "/comment/report",
                vec![("id", "9"), ("cid", "2"), ("reason", "spam")],
                "/eapi/report/reportcomment",
                json!({"threadId": "R_SO_4_9", "commentId": "2", "reason": "spam"}),
            ),
            (
                "/comment/add",
                vec![("type", "0"), ("id", "9"), ("content", "hi")],
                "/xeapi/resource/comments/add",
                Value::Null,
            ),
            (
                "/comment/delete",
                vec![("type", "0"), ("id", "9"), ("cid", "2")],
                "/xeapi/resource/comments/delete",
                Value::Null,
            ),
            (
                "/comment/reply",
                vec![("type", "0"), ("id", "9"), ("cid", "2"), ("content", "hi")],
                "/xeapi/v1/resource/comments/reply",
                Value::Null,
            ),
            (
                "/comment",
                vec![("t", "1"), ("type", "0"), ("id", "9"), ("content", "hi")],
                "/eapi/resource/comments/add",
                json!({"threadId": "R_SO_4_9", "content": "hi"}),
            ),
            (
                "/comment",
                vec![("t", "0"), ("type", "0"), ("id", "9"), ("commentId", "3")],
                "/eapi/resource/comments/delete",
                json!({"threadId": "R_SO_4_9", "commentId": "3"}),
            ),
            (
                "/mv/all",
                vec![],
                "/eapi/mv/all",
                json!({"tags": "{\"地区\":\"全部\",\"类型\":\"全部\",\"排序\":\"上升最快\"}", "offset": 0, "total": "true", "limit": 30}),
            ),
            (
                "/mv/detail/info",
                vec![("mvid", "5")],
                "/weapi/comment/commentthread/info",
                json!({"threadid": "R_MV_5_5", "composeliked": true}),
            ),
            (
                "/mv/exclusive/rcmd",
                vec![],
                "/eapi/mv/exclusive/rcmd",
                json!({"offset": 0, "limit": 30}),
            ),
            (
                "/mv/first",
                vec![("area", "内地")],
                "/eapi/mv/first",
                json!({"area": "内地", "limit": 30, "total": true}),
            ),
            (
                "/mv/sub",
                vec![("t", "1"), ("mvid", "5")],
                "/weapi/mv/sub",
                json!({"mvId": "5", "mvIds": "[\"5\"]"}),
            ),
            (
                "/video/category/list",
                vec![],
                "/weapi/cloudvideo/category/list",
                json!({"offset": 0, "total": "true", "limit": 99}),
            ),
            (
                "/video/detail",
                vec![("id", "7")],
                "/weapi/cloudvideo/v1/video/detail",
                json!({"id": "7"}),
            ),
            (
                "/video/detail/info",
                vec![("vid", "7")],
                "/weapi/comment/commentthread/info",
                json!({"threadid": "R_VI_62_7", "composeliked": true}),
            ),
            (
                "/video/group",
                vec![("id", "7")],
                "/weapi/videotimeline/videogroup/otherclient/get",
                json!({"groupId": "7", "offset": 0, "need_preview_url": "true", "total": true}),
            ),
            (
                "/video/group/list",
                vec![],
                "/weapi/cloudvideo/group/list",
                json!({}),
            ),
            (
                "/video/sub",
                vec![("t", "1"), ("id", "7")],
                "/weapi/cloudvideo/video/sub",
                json!({"id": "7"}),
            ),
            (
                "/video/timeline/all",
                vec![],
                "/weapi/videotimeline/otherclient/get",
                json!({"groupId": 0, "offset": 0, "need_preview_url": "true", "total": true}),
            ),
            (
                "/video/timeline/recommend",
                vec![],
                "/weapi/videotimeline/get",
                json!({"offset": 0, "filterLives": "[]", "withProgramInfo": "true", "needUrl": "1", "resolution": "480"}),
            ),
            (
                "/video/url",
                vec![("id", "7"), ("res", "720")],
                "/weapi/cloudvideo/playurl",
                json!({"ids": "[\"7\"]", "resolution": "720"}),
            ),
            (
                "/personalized/mv",
                vec![],
                "/weapi/personalized/mv",
                json!({}),
            ),
            (
                "/personalized/privatecontent",
                vec![],
                "/weapi/personalized/privatecontent",
                json!({}),
            ),
            (
                "/personalized/privatecontent/list",
                vec![],
                "/weapi/v2/privatecontent/list",
                json!({"offset": 0, "total": "true", "limit": 60}),
            ),
            (
                "/playlist/category/list",
                vec![],
                "/eapi/playlist/category/list",
                json!({"cat": "全部", "limit": 24, "newStyle": true}),
            ),
            (
                "/playlist/create",
                vec![("name", "测试"), ("privacy", "10")],
                "/weapi/playlist/create",
                json!({"name": "测试", "privacy": "10", "type": "NORMAL"}),
            ),
            (
                "/playlist/delete",
                vec![("id", "5")],
                "/weapi/playlist/remove",
                json!({"ids": "[5]"}),
            ),
            (
                "/playlist/desc/update",
                vec![("id", "5"), ("desc", "hi")],
                "/eapi/playlist/desc/update",
                json!({"id": "5", "desc": "hi"}),
            ),
            (
                "/playlist/detail/dynamic",
                vec![("id", "5")],
                "/eapi/playlist/detail/dynamic",
                json!({"id": "5", "n": 100000, "s": 8}),
            ),
            (
                "/playlist/detail/rcmd/get",
                vec![("id", "5")],
                "/eapi/playlist/detail/rcmd/get",
                json!({"scene": "playlist_head", "playlistId": "5", "newStyle": "true"}),
            ),
            (
                "/playlist/highquality/tags",
                vec![],
                "/weapi/playlist/highquality/tags",
                json!({}),
            ),
            (
                "/playlist/import/name/task/create",
                vec![("text", "abc"), ("playlistName", "导入测试")],
                "/eapi/playlist/import/name/task/create",
                json!({"importStarPlaylist": false, "playlistName": "导入测试", "taskIdForLog": "", "songs": "[{\"name\":\"导入测试\",\"type\":\"\",\"url\":\"rpc://playlist/import?text=abc\"}]"}),
            ),
            (
                "/playlist/import/task/status",
                vec![("id", "123")],
                "/eapi/playlist/import/task/status/v2",
                json!({"taskIds": "[\"123\"]"}),
            ),
            (
                "/playlist/name/update",
                vec![("id", "5"), ("name", "n")],
                "/eapi/playlist/update/name",
                json!({"id": "5", "name": "n"}),
            ),
            (
                "/playlist/order/update",
                vec![("ids", "1,2")],
                "/weapi/playlist/order/update",
                json!({"ids": "1,2"}),
            ),
            (
                "/playlist/privacy",
                vec![("id", "5")],
                "/eapi/playlist/update/privacy",
                json!({"id": "5", "privacy": 0}),
            ),
            (
                "/playlist/subscribe",
                vec![("t", "1"), ("id", "5")],
                "/eapi/playlist/subscribe",
                json!({"id": "5"}),
            ),
            (
                "/playlist/subscribers",
                vec![("id", "5")],
                "/eapi/playlist/subscribers",
                json!({"id": "5", "limit": 20, "offset": 0}),
            ),
            (
                "/playlist/tags/update",
                vec![("id", "5"), ("tags", "a,b")],
                "/eapi/playlist/tags/update",
                json!({"id": "5", "tags": "a,b"}),
            ),
            (
                "/playlist/track/add",
                vec![("pid", "5"), ("ids", "1,2")],
                "/weapi/playlist/track/add",
                json!({"id": "5", "tracks": "[{\"type\":3,\"id\":\"1\"},{\"type\":3,\"id\":\"2\"}]"}),
            ),
            (
                "/playlist/track/delete",
                vec![("id", "5"), ("ids", "1,2")],
                "/weapi/playlist/track/delete",
                json!({"id": "5", "tracks": "[{\"type\":3,\"id\":\"1\"},{\"type\":3,\"id\":\"2\"}]"}),
            ),
            (
                "/playlist/update",
                vec![("id", "5"), ("name", "n"), ("desc", "d"), ("tags", "t")],
                "/eapi/batch",
                json!({"/api/playlist/desc/update": "{\"id\":5,\"desc\":\"d\"}", "/api/playlist/tags/update": "{\"id\":5,\"tags\":\"t\"}", "/api/playlist/update/name": "{\"id\":5,\"name\":\"n\"}"}),
            ),
            (
                "/playlist/update/playcount",
                vec![("id", "5")],
                "/eapi/playlist/update/playcount",
                json!({"id": "5"}),
            ),
            (
                "/playlist/video/recent",
                vec![],
                "/weapi/playlist/video/recent",
                json!({}),
            ),
            (
                "/recommend/category/configs",
                vec![],
                "/xeapi/homepage/daily/song/config/get",
                Value::Null,
            ),
            (
                "/recommend/category/set",
                vec![("tags", "1,2"), ("category", "3")],
                "/xeapi/homepage/daily/song/tag/save",
                Value::Null,
            ),
            (
                "/recommend/category/songs",
                vec![],
                "/xeapi/homepage/category/daily/song/list",
                Value::Null,
            ),
            (
                "/recommend/resource",
                vec![],
                "/weapi/v1/discovery/recommend/resource",
                json!({}),
            ),
            (
                "/recommend/songs/v1",
                vec![("ispush", "true")],
                "/xeapi/v3/discovery/recommend/songs",
                Value::Null,
            ),
            (
                "/recommend/songs/dislike",
                vec![("id", "9")],
                "/weapi/v2/discovery/recommend/dislike",
                json!({"resId": "9", "resType": 4, "sceneType": 1}),
            ),
            (
                "/search/hot/detail/v1",
                vec![("id", "1")],
                "/xeapi/search/pc/chart/detail",
                Value::Null,
            ),
            (
                "/search/hot/ids",
                vec![],
                "/xeapi/search/pc/chart/list",
                Value::Null,
            ),
            (
                "/search/match",
                vec![
                    ("title", "t"),
                    ("album", "a"),
                    ("artist", "ar"),
                    ("duration", "100"),
                    ("md5", "abc"),
                ],
                "/eapi/search/match/new",
                json!({"songs": "[{\"title\":\"t\",\"album\":\"a\",\"artist\":\"ar\",\"duration\":\"100\",\"persistId\":\"abc\"}]"}),
            ),
            (
                "/search/suggest/pc",
                vec![("keyword", "周杰伦")],
                "/eapi/search/pc/suggest/keyword/get",
                json!({"keyword": "周杰伦"}),
            ),
            (
                "/simi/artist",
                vec![("id", "3")],
                "/weapi/discovery/simiArtist",
                json!({"artistid": "3"}),
            ),
            (
                "/simi/user",
                vec![("id", "3")],
                "/weapi/discovery/simiUser",
                json!({"songid": "3", "limit": 50, "offset": 0}),
            ),
            (
                "/style/album",
                vec![("tagId", "1000")],
                "/weapi/style-tag/home/album",
                json!({"cursor": 0, "size": 20, "tagId": "1000", "sort": 0}),
            ),
            (
                "/related/allvideo",
                vec![("id", "123")],
                "/weapi/cloudvideo/v1/allvideo/rcmd",
                json!({"id": "123", "type": 0}),
            ),
            (
                "/related/allvideo",
                vec![("id", "abc")],
                "/weapi/cloudvideo/v1/allvideo/rcmd",
                json!({"id": "abc", "type": 1}),
            ),
            (
                "/song/cloud/download",
                vec![("id", "1")],
                "/eapi/cloud/dowonload",
                json!({"songId": "1"}),
            ),
            (
                "/song/copyright/rcmd",
                vec![("songid", "2")],
                "/eapi/song/copyright/rcmd",
                json!({"songid": "2"}),
            ),
            (
                "/song/downlist",
                vec![],
                "/eapi/member/song/downlist",
                json!({"limit": "20", "offset": "0", "total": "true"}),
            ),
            (
                "/song/download/url",
                vec![("id", "1"), ("br", "320")],
                "/eapi/song/enhance/download/url",
                json!({"id": "1", "br": 320}),
            ),
            (
                "/song/download/url",
                vec![("id", "1")],
                "/eapi/song/enhance/download/url",
                json!({"id": "1", "br": 999000}),
            ),
            (
                "/song/dynamic/cover",
                vec![("id", "1")],
                "/eapi/songplay/dynamic-cover",
                json!({"songId": "1"}),
            ),
            (
                "/song/like",
                vec![("id", "1"), ("like", "false"), ("uid", "2")],
                "/eapi/song/like",
                json!({"like": false, "trackId": "1", "userid": "2"}),
            ),
            (
                "/song/like",
                vec![("id", "1")],
                "/eapi/song/like",
                json!({"like": true, "trackId": "1"}),
            ),
            (
                "/song/like/check",
                vec![("ids", "1,2")],
                "/eapi/song/like/check",
                json!({"trackIds": "1,2"}),
            ),
            (
                "/song/lyrics/mark",
                vec![("id", "1")],
                "/eapi/song/play/lyrics/mark/song",
                json!({"songId": "1"}),
            ),
            (
                "/song/lyrics/mark/add",
                vec![("id", "1")],
                "/eapi/song/play/lyrics/mark/add",
                json!({"songId": "1", "markId": "", "data": "[]"}),
            ),
            (
                "/song/lyrics/mark/del",
                vec![("id", "1")],
                "/eapi/song/play/lyrics/mark/del",
                json!({"markIds": "1"}),
            ),
            (
                "/song/lyrics/mark/user/page",
                vec![],
                "/eapi/song/play/lyrics/mark/user/page",
                json!({"limit": 10, "offset": 0}),
            ),
            (
                "/song/monthdownlist",
                vec![],
                "/eapi/member/song/monthdownlist",
                json!({"limit": "20", "offset": "0", "total": "true"}),
            ),
            (
                "/song/music/detail",
                vec![("id", "1")],
                "/eapi/song/music/detail/get",
                json!({"songId": "1"}),
            ),
            (
                "/song/order/update",
                vec![("pid", "5"), ("ids", "1,2")],
                "/eapi/playlist/manipulate/tracks",
                json!({"pid": "5", "trackIds": "1,2", "op": "update"}),
            ),
            (
                "/song/simi/get",
                vec![("id", "1")],
                "/eapi/link/position/show/resource",
                json!({"positionCode": "toolBarRcmdSong", "resourceId": "1", "resourceType": "song"}),
            ),
            (
                "/song/singledownlist",
                vec![],
                "/eapi/member/song/singledownlist",
                json!({"limit": "20", "offset": "0", "total": "true"}),
            ),
            (
                "/song/url",
                vec![("id", "2,1")],
                "/eapi/song/enhance/player/url",
                json!({"ids": "[\"2\",\"1\"]", "br": 999000}),
            ),
            (
                "/song/url/v1/302",
                vec![("id", "1"), ("level", "standard")],
                "/eapi/song/enhance/download/url/v1",
                json!({"id": "1", "immerseType": "c51", "level": "standard"}),
            ),
            (
                "/song/wiki/info",
                vec![("id", "1")],
                "/eapi/link/page/parent/relation/construct/info",
                json!({"extJson": "{\"states\":{\"playingResource\":{\"current\":\"1\",\"scene\":\"songWiki\"}}}", "positionCode": "songWikiMainPosition"}),
            ),
            (
                "/top/album",
                vec![("year", "2024"), ("month", "5"), ("area", "ZH")],
                "/weapi/discovery/new/albums/area",
                json!({"area": "ZH", "limit": 50, "offset": 0, "type": "new", "year": "2024", "month": "5", "total": false, "rcmd": true}),
            ),
            (
                "/top/list",
                vec![("id", "19723756")],
                "/eapi/playlist/v4/detail",
                json!({"id": "19723756", "n": "500", "s": "0"}),
            ),
            (
                "/top/mv",
                vec![],
                "/weapi/mv/toplist",
                json!({"area": "", "limit": 30, "offset": 0, "total": true}),
            ),
            (
                "/top/song",
                vec![("type", "7")],
                "/weapi/v1/discovery/new/songs",
                json!({"areaId": "7", "total": true}),
            ),
            (
                "/toplist/detail",
                vec![],
                "/weapi/toplist/detail",
                json!({}),
            ),
            (
                "/toplist/detail/v2",
                vec![],
                "/weapi/toplist/detail/v2",
                json!({}),
            ),
        ]
    }

    #[tokio::test]
    async fn port_batch_modules_send_the_expected_path_crypto_and_params() {
        let anticheat_routes = ["/comment", "/playlist/subscribe", "/song/like"];
        for (route, params, want_path, want_data) in port_cases() {
            let (path, mut data) = call(route, &params).await;
            assert_eq!(path, want_path, "{route}: 请求路径/加密方式不对");
            if anticheat_routes.contains(&route) {
                let token = data
                    .as_object()
                    .and_then(|o| o.get("checkToken"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                assert!(!token.is_empty(), "{route}: 缺少 Android 反作弊 checkToken");
                if let Some(obj) = data.as_object_mut() {
                    obj.remove("checkToken");
                }
            }
            assert_eq!(data, want_data, "{route}: 请求参数不对");
        }
    }
    #[tokio::test]
    async fn song_url_ncmget_returns_empty_data_without_request() {
        let (reqs, result) =
            run_module_with("/song/url/ncmget", &[], vec![r#"{"code":200}"#]).await;
        assert!(reqs.is_empty());
        let answer = result.unwrap();
        assert_eq!(answer.status, 200);
        assert_eq!(answer.body, json!({ "code": 200, "data": [] }));
    }

    #[tokio::test]
    async fn song_url_sorts_by_requested_ids() {
        let (reqs, result) = run_module_with(
            "/song/url",
            &[("id", "2,1")],
            vec![r#"{"code":200,"data":[{"id":1,"url":"a"},{"id":2,"url":"b"}]}"#],
        )
        .await;
        assert_eq!(reqs.len(), 1);
        let answer = result.unwrap();
        assert_eq!(answer.body["data"][0]["id"], 2);
        assert_eq!(answer.body["data"][1]["id"], 1);
    }

    #[tokio::test]
    async fn song_url_v1_302_redirects_to_resolved_url() {
        let (reqs, result) = run_module_with(
            "/song/url/v1/302",
            &[("id", "5"), ("level", "standard")],
            vec![r#"{"code":200,"data":{"url":"https://example.com/a.mp3"}}"#],
        )
        .await;
        assert_eq!(reqs.len(), 1);
        let answer = result.unwrap();
        assert_eq!(answer.status, 302);
        assert_eq!(
            answer.redirect_url.as_deref(),
            Some("https://example.com/a.mp3")
        );
    }

    #[tokio::test]
    async fn song_url_v1_302_falls_back_to_player_url() {
        let (reqs, result) = run_module_with(
            "/song/url/v1/302",
            &[("id", "5"), ("level", "sky")],
            vec![
                r#"{"code":200,"data":[]}"#,
                r#"{"code":200,"data":[{"url":"https://example.com/b.mp3"}]}"#,
            ],
        )
        .await;
        assert_eq!(reqs.len(), 2);
        assert_eq!(reqs[1].path, "/eapi/song/enhance/player/url/v1");
        let answer = result.unwrap();
        assert_eq!(answer.status, 302);
        assert_eq!(
            answer.redirect_url.as_deref(),
            Some("https://example.com/b.mp3")
        );
    }

    #[tokio::test]
    async fn top_list_rejects_idx_mode() {
        let (reqs, result) =
            run_module_with("/top/list", &[("idx", "1")], vec![r#"{"code":200}"#]).await;
        assert!(reqs.is_empty());
        let answer = result.unwrap();
        assert_eq!(answer.status, 500);
        assert_eq!(answer.body["msg"], "不支持此方式调用,只支持id调用");
    }
}

#[cfg(test)]
mod new_module_cases {
    use super::registry;
    use crate::util::index::Query;
    use crate::util::request::Request;
    use serde_json::Value;

    const SECRET: [u8; 16] = *b"abcdefghijklmnop";
    const RESPONSE: &str = r#"{"code":200,"songId":456,"songid":456,"needUpload":false,"msg":"ok","message":"ok","more":false,"events":[],"size":0,"lasttime":null,"data":[{"code":200,"songId":456,"url":"https://example.com/a.mp3","id":456}],"result":{"objectKey":"dir/objkey","resourceId":"rid","token":"tok","docId":"did"},"account":{"id":456},"profile":{"userId":456}}"#;

    fn strip_request_fields(mut data: Value) -> Value {
        if let Value::Object(m) = &mut data {
            for k in ["e_r", "csrf_token", "header", "checkToken"] {
                m.remove(k);
            }
        }
        data
    }

    #[tokio::test]
    async fn explicit_json_null_is_preserved_in_sent_request_payload() {
        crate::util::crypto::TEST_SECRET.with(|c| c.set(Some(SECRET)));
        let reg = registry();
        for (ident, field, out_key) in [
            ("activate_init_profile", "nickname", "nickname"),
            ("cloudsearch", "keywords", "s"),
        ] {
            let (_, _, handler) = reg.iter().find(|(name, _, _)| *name == ident).unwrap();
            let (port, seen) = crate::test_support::fake_netease(vec![RESPONSE]);
            let dir = std::env::temp_dir().join(format!(
                "neteasy-null-{}-{}",
                rand::random::<u32>(),
                ident
            ));
            let request = Request::new(dir);
            request.mark_ready();

            let mut query = Query::default();
            query
                .params
                .insert("domain".into(), format!("http://127.0.0.1:{port}"));
            query.raw_body.insert(field.into(), Value::Null);
            let _ = handler(query, &request).await;
            let captured = seen.lock().unwrap().clone();
            assert_eq!(captured.len(), 1, "{ident}");
            let data = crate::util::crypto::test_decrypt::eapi_params(
                captured[0].field("params").unwrap(),
            )
            .1;
            assert!(
                data.as_object().unwrap().contains_key(out_key),
                "{ident} 丢了显式 null 字段"
            );
            assert_eq!(data[out_key], Value::Null, "{ident} 字段应为 null");

            // 缺失参数仍然按 undefined 省略
            let (port, seen) = crate::test_support::fake_netease(vec![RESPONSE]);
            let mut query = Query::default();
            query
                .params
                .insert("domain".into(), format!("http://127.0.0.1:{port}"));
            let _ = handler(query, &request).await;
            let captured = seen.lock().unwrap().clone();
            let data = crate::util::crypto::test_decrypt::eapi_params(
                captured[0].field("params").unwrap(),
            )
            .1;
            assert!(
                !data.as_object().unwrap().contains_key(out_key),
                "{ident} 不应出现缺失字段"
            );
        }
    }

    /// 用上游 NeteaseCloudMusicApi 录制下来的请求夹具，验证新增模块的路径、加密方式和请求参数。
    #[tokio::test]
    async fn new_modules_match_upstream_request_snapshots() {
        crate::util::crypto::TEST_SECRET.with(|c| c.set(Some(SECRET)));
        let cases: Value =
            serde_json::from_str(include_str!("../../tests/new_module_cases.json")).unwrap();
        let reg = registry();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 178);
        for case in cases {
            let ident = case["ident"].as_str().unwrap();
            let (_, route, handler) = reg
                .iter()
                .find(|(name, _, _)| *name == ident)
                .unwrap_or_else(|| panic!("没有注册模块 {ident}"));
            let expected = case["calls"].as_array().unwrap();
            let (port, seen) = crate::test_support::fake_netease(vec![RESPONSE]);
            let dir = std::env::temp_dir().join(format!(
                "neteasy-new-{}-{}",
                rand::random::<u32>(),
                ident
            ));
            let request = Request::new(dir);
            request.mark_ready();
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
            for (k, v) in case["params"].as_object().unwrap() {
                if let Some(s) = v.as_str() {
                    query.params.insert(k.clone(), s.to_string());
                }
            }
            query
                .params
                .insert("domain".into(), format!("http://127.0.0.1:{port}"));
            let _ = handler(query, &request).await;
            let captured = seen.lock().unwrap().clone();
            assert_eq!(
                captured.len(),
                expected.len(),
                "{ident} ({route}) 请求次数与上游不一致"
            );
            for (cap, want) in captured.iter().zip(expected) {
                let crypto = want["crypto"].as_str().unwrap();
                let uri = want["uri"].as_str().unwrap();
                let want_path = format!("/{crypto}{uri}");
                assert_eq!(cap.path, want_path, "{ident} 请求路径不一致");
                if crypto == "xeapi" {
                    assert!(
                        cap.field("C").is_some() && cap.field("S").is_some(),
                        "{ident} xeapi 缺少 C/S 字段"
                    );
                    continue;
                }
                let params_field = cap.field("params").expect("缺少 params 字段");
                let data = if crypto == "weapi" {
                    crate::util::crypto::test_decrypt::weapi_params(params_field, &SECRET)
                } else {
                    crate::util::crypto::test_decrypt::eapi_params(params_field).1
                };
                assert_eq!(
                    strip_request_fields(data),
                    want["data"],
                    "{ident} 请求参数不一致"
                );
            }
        }
    }

    async fn run_query(
        ident: &str,
        query: Query,
        responses: Vec<&'static str>,
    ) -> (
        Vec<crate::test_support::Captured>,
        crate::util::request::AnswerResult,
    ) {
        crate::util::crypto::TEST_SECRET.with(|c| c.set(Some(SECRET)));
        let (port, seen) = crate::test_support::fake_netease(responses);
        let dir =
            std::env::temp_dir().join(format!("neteasy-raw-{}-{}", rand::random::<u32>(), ident));
        let request = Request::new(dir);
        request.mark_ready();
        let mut query = query;
        query
            .params
            .insert("domain".into(), format!("http://127.0.0.1:{port}"));
        let reg = registry();
        let (_, _, handler) = reg.iter().find(|(name, _, _)| *name == ident).unwrap();
        let result = handler(query, &request).await;
        let captured = seen.lock().unwrap().clone();
        (captured, result)
    }

    fn decode_any(cap: &crate::test_support::Captured) -> Value {
        let field = cap.field("params").expect("缺少 params");
        let data = if cap.path.starts_with("/weapi/") {
            crate::util::crypto::test_decrypt::weapi_params(field, &SECRET)
        } else {
            crate::util::crypto::test_decrypt::eapi_params(field).1
        };
        strip_request_fields(data)
    }

    #[tokio::test]
    async fn weblog_non_object_data_is_still_sent_as_raw_value() {
        let mut query = Query::default();
        query.params.insert("data".into(), "hello".into());
        let (captured, result) = run_query("weblog", query, vec![r#"{"code":200}"#]).await;
        assert!(result.is_ok());
        assert_eq!(captured.len(), 1);
        assert_eq!(captured[0].path, "/weapi/feedback/weblog");
        assert_eq!(decode_any(&captured[0]), Value::String("hello".into()));

        let (captured, _) = run_query("weblog", Query::default(), vec![r#"{"code":200}"#]).await;
        assert_eq!(captured.len(), 1);
        assert_eq!(decode_any(&captured[0]), serde_json::json!({}));
    }

    #[tokio::test]
    async fn api_json_body_data_keeps_native_types_and_explicit_null() {
        let mut query = Query::default();
        query.params.insert("uri".into(), "/api/foo".into());
        query
            .raw_body
            .insert("data".into(), serde_json::json!({"n": 1, "z": null}));
        let (captured, result) = run_query("api", query, vec![r#"{"code":200}"#]).await;
        assert!(result.is_ok());
        assert_eq!(captured.len(), 1);
        assert_eq!(captured[0].path, "/eapi/foo");
        assert_eq!(
            decode_any(&captured[0]),
            serde_json::json!({"n": 1, "z": null})
        );
    }

    #[tokio::test]
    async fn native_json_types_are_passed_through_in_affected_modules() {
        // song_chorus：数字 id -> [2]
        let mut query = Query::default();
        query.raw_body.insert("id".into(), serde_json::json!(2));
        let (captured, _) = run_query("song_chorus", query, vec![RESPONSE]).await;
        assert_eq!(decode_any(&captured[0]), serde_json::json!({"ids": "[2]"}));

        // voicelist_list_search：truthy 保留原类型，falsy 变 null
        let mut query = Query::default();
        query.raw_body.insert("name".into(), serde_json::json!(5));
        query
            .raw_body
            .insert("type".into(), serde_json::json!(false));
        let (captured, _) = run_query("voicelist_list_search", query, vec![RESPONSE]).await;
        let data = decode_any(&captured[0]);
        assert_eq!(data["name"], serde_json::json!(5));
        assert_eq!(data["type"], Value::Null);

        // vip_timemachine：startTime/endTime/limit 原类型
        let mut query = Query::default();
        query
            .raw_body
            .insert("startTime".into(), serde_json::json!(100));
        query
            .raw_body
            .insert("endTime".into(), serde_json::json!(true));
        query.raw_body.insert("limit".into(), serde_json::json!(0));
        let (captured, _) = run_query("vip_timemachine", query, vec![RESPONSE]).await;
        let data = decode_any(&captured[0]);
        assert_eq!(data["startTime"], serde_json::json!(100));
        assert_eq!(data["endTime"], serde_json::json!(true));
        assert_eq!(data["limit"], serde_json::json!(60));
    }

    #[tokio::test]
    async fn br_parse_int_matches_js_for_invalid_and_truthy_values() {
        let mut query = Query::default();
        query.params.insert("id".into(), "1".into());
        query.params.insert("br".into(), "abc".into());
        let (captured, _) = run_query("song_url", query, vec![RESPONSE]).await;
        let data = decode_any(&captured[0]);
        assert_eq!(data["br"], Value::Null);
    }

    #[tokio::test]
    async fn json_true_follow_does_not_flip_write_direction() {
        let mut query = Query::default();
        query.params.insert("id".into(), "123".into());
        query.raw_body.insert("t".into(), serde_json::json!(true));
        let (captured, _) = run_query("follow", query, vec![RESPONSE]).await;
        assert_eq!(captured.len(), 1);
        assert_eq!(captured[0].path, "/weapi/user/follow/123");
    }

    #[tokio::test]
    async fn missing_or_non_string_ids_return_404_without_sending() {
        let (captured, result) = run_query("song_detail", Query::default(), vec![RESPONSE]).await;
        assert!(result.is_err());
        assert!(captured.is_empty());

        let mut query = Query::default();
        query.raw_body.insert("ids".into(), serde_json::json!(1));
        let (captured, result) = run_query("song_detail", query, vec![RESPONSE]).await;
        assert!(result.is_err());
        assert!(captured.is_empty());

        let (captured, result) =
            run_query("user_cloud_detail", Query::default(), vec![RESPONSE]).await;
        assert!(result.is_err());
        assert!(captured.is_empty());

        let mut query = Query::default();
        query.raw_body.insert("ids".into(), serde_json::json!(1));
        let (captured, result) = run_query("playlist_track_add", query, vec![RESPONSE]).await;
        assert!(result.is_err());
        assert!(captured.is_empty());

        let (captured, result) =
            run_query("playlist_tracks", Query::default(), vec![RESPONSE]).await;
        assert!(result.is_err());
        assert!(captured.is_empty());
    }

    #[tokio::test]
    async fn playlist_track_add_falsy_ids_fall_back_to_empty_string() {
        let mut query = Query::default();
        query.raw_body.insert("ids".into(), Value::Null);
        let (captured, result) = run_query("playlist_track_add", query, vec![RESPONSE]).await;
        assert!(result.is_ok());
        assert_eq!(captured.len(), 1);
        assert_eq!(
            decode_any(&captured[0])["tracks"],
            serde_json::json!(r#"[{"type":3,"id":""}]"#)
        );
    }

    #[tokio::test]
    async fn cloud_import_falsy_artist_and_album_become_unknown() {
        let mut query = Query::default();
        query.raw_body.insert("artist".into(), Value::Null);
        query.raw_body.insert("album".into(), serde_json::json!(0));
        query.raw_body.insert("song".into(), serde_json::json!(5));
        let (captured, result) = run_query("cloud_import", query, vec![RESPONSE, RESPONSE]).await;
        assert!(result.is_ok());
        assert_eq!(captured.len(), 2);
        let first = decode_any(&captured[0]);
        let songs: Value = serde_json::from_str(first["songs"].as_str().unwrap()).unwrap();
        assert!(songs[0].get("artist").is_none());
        assert!(songs[0].get("album").is_none());
        assert_eq!(songs[0]["songId"], serde_json::json!(-2));
        let second = decode_any(&captured[1]);
        let songs: Value = serde_json::from_str(second["songs"].as_str().unwrap()).unwrap();
        assert_eq!(songs[0]["artist"], serde_json::json!("未知"));
        assert_eq!(songs[0]["album"], serde_json::json!("未知"));
        assert_eq!(songs[0]["song"], serde_json::json!(5));
    }
}
