# neteasy-backend

English | [简体中文](README.zh-CN.md)

Rust port of the [NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi)
endpoints used by the [neteasy_flutter](https://github.com/42419/neteasy_flutter) app.
Exposes the same HTTP interface so the app's `ApiClient` keeps working; the JNI entry point binds
an OS-assigned free port (`port = 0`) and returns it — with a fixed port, anything already holding it
(a leftover instance, another installed build, an unrelated app) makes the bind fail and the app
unusable. Replaces the embedded `nodejs-mobile` backend (no JS runtime, no module-loading startup cost).

## Layout (mirrors NeteaseCloudMusicApi)

| upstream               | here                      | responsibility                                        |
|------------------------|---------------------------|-------------------------------------------------------|
| `util/crypto.js`       | `src/util/crypto.rs`      | weapi / eapi / xeapi request + response crypto        |
| `util/request.js`      | `src/util/request.rs`     | request pipeline: cookies, headers, crypto dispatch   |
| `util/option.js`       | `src/util/option.rs`      | per-request options                                   |
| `util/config.json`     | `src/util/config.rs`      | domains / app constants                               |
| `util/xeapiKey.js`     | `src/util/xeapi_key.rs`   | xeapi public key + session state                      |
| `module/*.js`          | `src/module/*.rs`         | one file per endpoint; `song_url_v1` -> `/song/url/v1`|
| `server.js`            | `src/server.rs`           | HTTP routing, query/cookie handling, Set-Cookie       |
| `generateConfig.js`    | `src/generate_config.rs`  | device id / xeapi key / neapi config bootstrap        |

Tracked upstream version: NeteaseCloudMusicApi 4.42.1 (`9140952`).

## Convention: upstream is the source of truth

> The reference source is [MFC-Creations/NeteaseCloudMusicApi](https://github.com/MFC-Creations/NeteaseCloudMusicApi) 4.42.1;
> CI reads it through `UPSTREAM_REPO`. Credit and the MIT notice for the original authors stay in `LICENSE` and `NOTICE`.

Routes, request paths, crypto modes and parameters follow the NeteaseCloudMusicApi source, never a screenshot or another document
(those only decide *which* endpoints to add). `scripts/check_upstream_parity.py` enforces it: every ported module must exist
upstream, its route must follow upstream's `getModulesDefinitions` rule (including the `special` table), and every request path
and crypto mode it uses must appear in the upstream module. CI runs it on every push (job `parity`) and weekly against the latest
upstream. Intentional differences go in `KNOWN_DIFFERENCES` in that script, with a reason.

## Verification

`scripts/gen_vectors.js` runs upstream `util/crypto.js` with injected randomness and writes
`tests/vectors.json`; `tests/crypto_vectors.rs` asserts the Rust output is byte-identical
(weapi, eapi, xeapi incl. session-key path, response decrypt, sign, public-key blob).

```bash
cargo test
```

## Porting status

Endpoints the app calls (from `ApiClient` usage), with upstream crypto mode:

| route | crypto | status |
|-------|--------|--------|
| `/login/qr/key`, `/login/qr/create`, `/login/qr/check`, `/login/status` | eapi / local / eapi / weapi | ported, verified live on a China network |
| `/song/url/v1` | xeapi | ported, verified live on a China network |
| `/song/detail`, `/lyric`, `/lyric/new` | weapi / eapi | ported, verified live on a China network |
| `/search`, `/search/suggest`, `/search/hot` | eapi / weapi / eapi | ported, verified live on a China network |
| `/playlist/detail`, `/playlist/track/all`, `/user/playlist`, `/user/detail` | eapi / weapi | ported, verified live on a China network |
| `/recommend/songs`, `/personalized`, `/toplist`, `/banner`, `/album` | weapi / eapi | ported, verified live on a China network |
| `/likelist`, `/like` | eapi / weapi | ported, verified live on a China network |
| `/comment/new`, `/comment/like` | eapi / weapi | ported, verified live on a China network |
| `/comment/add` | xeapi + checkToken v3 | ported (anti-cheat token implemented, not verified live) |

Home page endpoints for the Flutter app (`homepage/block/page`, `homepage/dragon/ball`, `program/recommend`,
`personalized/newsong`, `personalized/djprogram`, tag playlists, `style/*`, `dj/*`, `top/artists`, `toplist/artist`,
`voicelist/*`): ported; request path, crypto and params are verified by decrypting the outgoing requests in tests, and the
response shapes were checked live as a guest. See [docs/home-api.md](docs/home-api.md).

Profile page endpoints (user info, VIP, recent play, cloud, yunbei, listen data, collections; 62 read-only routes):
ported, request verified in tests, checked live as a guest and compared with upstream on the same runner. State-changing
routes (sign-in, claiming, follow, edit profile, playlist create/import, etc.) were also ported from upstream
source in the subsequent 200-route batch. See [docs/profile-api.md](docs/profile-api.md).

Playback and search endpoints: `scrobble` (listening report, sent as startplay + play like upstream) and the search set
(`cloudsearch`, `search/default`, `search/hot/detail`, `search/multimatch`, `search/suggest/mobile`, `search/song/list/page`, `search/lyric`): ported; request verified in tests, response
structure and parity with upstream checked live as a guest. See [docs/search-scrobble-api.md](docs/search-scrobble-api.md).

Follow page endpoints (`event` feed, `user/event`, `user/follow/mixed`, `comment/event`, `event/search`, hot topics) plus the page's
own actions `follow` and `resource/like`: ported; request verified in tests, feed item structure checked live with a public user.
Forwarding, deleting, privacy and sharing of events (`event_forward`, `event_del`, `event_privacy`, `share_resource`)
were also ported in the subsequent 200-route batch. See [docs/follow-api.md](docs/follow-api.md).

Playback page endpoints (`song/red/count`, `song/chorus`, `song/creators`, `playlist/tracks`, `song/wiki/summary`, `music/first/listen/info`,
`simi/song`, `simi/playlist`, `comment/music`, `artist/detail`, `artist/sub`, `mv/detail`, `mv/url`, `song/download/url/v1`, `comment/info/list`):
ported from the reference source module by module; request verified in tests, read routes checked live as a guest and against the
Node version. `playlist/tracks` and `artist/sub` are writes. See [docs/playback-api.md](docs/playback-api.md).

Core content endpoints (common-first batch, 116 routes): songs, albums, artists, playlists, comments, MVs, videos, search,
charts, recommendations / similar artists / styles / related content. Ported from the continuation repository
MFC-Creations/NeteaseCloudMusicApi 4.42.1; requests verified in tests, read routes spot-checked live as a guest (routes that
require login return 301). See [docs/content-api.md](docs/content-api.md).

The remaining 200 routes (login, cloud, messages, musician, DJ, listen-together, uploads, NCBL `scrobble/v1`, checkToken anti-cheat, neapi, unblock, etc.) are also ported from MFC-Creations/NeteaseCloudMusicApi 4.42.1; see the list in [docs/content-api.md](docs/content-api.md). `/register/anonimous` and `/register/xeapikey` remain available for bootstrap.

## Deviations from upstream

- **Startup**: the server binds the port first; device id, xeapi public key and neapi config are bootstrapped in
  the background (like upstream `generateConfig.js`, without registering an anonymous token). Device id and xeapi
  key are cached in `--data-dir` and reused on the next start, so a warm start is ready immediately (requests during
  a cold first-run bootstrap wait, bounded to 20 s).
- GET response cache (2 minutes, like upstream's apicache) is more conservative: only an allowlist of read-mostly routes
  is cached, the key includes all params and the login identity (`MUSIC_U`), and responses with `Set-Cookie` or a non-200
  business code are never cached. `--cache-ttl <secs>` / `--no-cache` to change or disable. No CORS middleware, no static
  pages (loopback-only server for the app).
- Still not ported: PAC proxies (`query.proxy` values containing `pac`). Standard HTTP(S) proxies via `query.proxy`, `linuxapi` crypto, `neapi`, `checkToken` (web/android anti-cheat), `unblock` and random Chinese IPs are implemented following upstream.
- `/login/qr/check` on upstream failure surfaces as 404 (upstream's catch block throws a ReferenceError).

## Risk control and random Chinese IP

- `randomCNIP=true` (query) or `--random-cn-ip` (server default, like upstream's `ENABLE_RANDOM_CN_IP`) fills
  `X-Real-IP` / `X-Forwarded-For` with a random IP from `data/china_ip_ranges.txt` (taken from NeteaseCloudMusicApi). One IP is
  generated per run and reused, like upstream's `global.cnIp`. `randomCNIP=false` turns it off for one request.
  A client address of `::1` also uses it. Not needed on a China network.
- Like upstream, responses (including `-460`) are passed through as-is: there is no automatic retry and no extra
  `neteasyHint` field. `randomCNIP` only has the header-filling effect described above.

## Lifecycle (Android / embedding)

`spawn_server(opts)` runs the server on its own thread and returns after the port is bound; `ServerHandle::stop()` stops it
and waits for the thread. JNI: `RustBackend.start(dataDir, port)`, `RustBackend.stop()`, `RustBackend.isRunning()`.

## CI

- `ci.yml`: fmt, clippy (`-D warnings`), tests; plus an `android` job that cross-compiles the `cdylib` for `arm64-v8a` and reports its size.
- `upstream-check.yml` (weekly): regenerates vectors from the latest upstream `crypto.js` and re-runs the crypto tests.
- `smoke.yml` (manual): runs the server against the real NetEase servers and reports each endpoint's result as annotations.

Live A/B check (`compare.yml`) against upstream NeteaseCloudMusicApi on the same runner: guest registration, `/song/url/v1`,
`/playlist/track/all`, `/login/status`, `/song/detail` all agree; latency 0-2 s per call.

Run locally: `cargo run -- --port 19800 --data-dir ./data` (pass `--port 0` to let the OS pick a free
port; the actual one is printed on startup).

## License

MIT. Crypto constants and request logic are derived from NeteaseCloudMusicApi (MIT).
