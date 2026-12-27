# Android integration (replacing nodejs-mobile)

[中文在下方 / Chinese below](#中文)

The backend ships as `libneteasy_backend.so` (one per ABI). It exposes four JNI functions (`start`, `port`,
`stop`, `isRunning`) and serves the same HTTP API on a locally bound port. `start` takes the port as a
parameter: pass `0` and the OS assigns a free one, which `start` returns. That is what the app does — with a
fixed port, any process already holding it (a leftover instance, another installed build, an unrelated app)
makes the bind fail and the whole app unusable.

## 1. Get the libraries

- CI: open the latest run of **CI** → artifact `jniLibs` (contains `arm64-v8a/`, `armeabi-v7a/`, `x86_64/`), or
- Release: each tagged release attaches the Android libraries directly (no zip): `libneteasy_backend-arm64-v8a.so`,
  `libneteasy_backend-armeabi-v7a.so`, `libneteasy_backend-x86_64.so`, plus `SHA256SUMS`. The same release also ships
  desktop packages for Windows (x64 / ARM64) and Linux (x86_64 / ARM64). Download the Android libraries and save each as
  `app/src/main/jniLibs/<abi>/libneteasy_backend.so` (drop the `-<abi>` suffix from the file name), or
- Local: `cargo install cargo-ndk && cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o jniLibs build --release --lib`

Copy the ABI folders into `app/src/main/jniLibs/`.

## 2. Kotlin bridge

The class name is fixed by the JNI symbol (`Java_top_yunov_neteasy_RustBackend_start`):

```kotlin
package top.yunov.neteasy

object RustBackend {
    init { System.loadLibrary("neteasy_backend") }

    /**
     * Returns the actual listening port, or 0 on failure. Pass 0 as `port` to let the OS
     * assign a free one; returns the current port when the server is already running.
     */
    @JvmStatic external fun start(dataDir: String, port: Int): Int

    /** Current listening port, 0 when not running. */
    @JvmStatic external fun port(): Int

    /** Stops the backend and waits for its thread; start() can be called again afterwards. */
    @JvmStatic external fun stop(): Boolean

    @JvmStatic external fun isRunning(): Boolean
}
```

## 3. Start it

Replace the asset-copy + `NodeJS.start(...)` part of `NodeService`:

```kotlin
override fun onCreate() {
    super.onCreate()
    startAsForeground()
    // device id / xeapi key / guest token are cached here, so warm starts are instant
    // 0 = let the OS pick a free port; the returned value is the one to talk to
    val port = RustBackend.start(File(filesDir, "neteasy-backend").absolutePath, 0)
}
```

No more `assets/nodejs-project`, no APK-update copy, no `libnode`, no `native-lib.cpp` / `CMakeLists.txt`,
no pnpm/patch Gradle tasks. `start` only returns after the listening socket is bound (at most a few ms), so the
connection-refused retry loop in `ApiClient` is no longer needed on cold start (it is harmless if kept).
The caller has to hand the returned port to the client code — it is no longer a constant.

## 4. Notes

- Logs go to logcat with tag `neteasy-backend`.
- Posting comments (`/comment/add`) is out of scope and will not be implemented; fetching comments works. Everything else the app calls is ported.
- Native method names are kept by the default R8 rules (`-keepclasseswithmembernames` for natives).
- No foreground service is needed: the server runs on a plain thread inside the app process. The reference app
  starts it from Dart through a `MethodChannel` and shows no persistent notification — a notification would not
  keep the server alive anyway, since both end with the process.

---

## 中文

后端以 `libneteasy_backend.so`（每个 ABI 一份）交付，导出四个 JNI 函数（`start` / `port` / `stop` /
`isRunning`），对外是同一套 HTTP 接口。端口由 `start` 的参数决定：传 `0` 交给系统分配，函数返回实际
监听端口。App 就是这么用的——固定端口只要被别的进程占住（旧版残留、并存的另一个安装包、别的应用），
后端就绑不上，整个 App 不可用。

### 1. 拿到动态库

- CI：打开最近一次 **CI** 运行，下载 artifact `jniLibs`（含 `arm64-v8a/`、`armeabi-v7a/`、`x86_64/`）；或
- Release：每个 tag 的 Release 里直接附带 Android 的三个文件（不是 zip）：`libneteasy_backend-arm64-v8a.so`、
  `libneteasy_backend-armeabi-v7a.so`、`libneteasy_backend-x86_64.so`，外加 `SHA256SUMS`；同一个 Release 也会附带
  Windows（x64 / ARM64）和 Linux（x64 / ARM64）的桌面端可执行文件。下载对应 ABI 后分别保存为
  `app/src/main/jniLibs/<abi>/libneteasy_backend.so`（文件名去掉 `-<abi>` 后缀）；或
- 本地：`cargo install cargo-ndk && cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o jniLibs build --release --lib`

把各 ABI 目录拷到 `app/src/main/jniLibs/`。

### 2. Kotlin 桥接

类名由 JNI 符号决定（`Java_top_yunov_neteasy_RustBackend_start`），必须是 `top.yunov.neteasy.RustBackend`，
代码见上方英文部分。

### 3. 启动

把 `NodeService` 里“复制 assets + `NodeJS.start(...)`”换成：

```kotlin
// 0 = 由系统分配空闲端口，返回值就是该连的端口
val port = RustBackend.start(File(filesDir, "neteasy-backend").absolutePath, 0)
```

可以删掉：`assets/nodejs-project`、APK 更新时的复制逻辑、`libnode`、`native-lib.cpp` / `CMakeLists.txt`、
pnpm 安装和补丁相关的 Gradle 任务。端口在第一次网络请求之前就已绑定，冷启动时 `ApiClient` 里“连接被拒绝就重试”的
逻辑不再是必需的（保留也无害）。**端口不再是常量**：要把 `start` 的返回值交给请求层拼 baseUrl。

### 4. 说明

- 日志在 logcat，tag 为 `neteasy-backend`。
- 发评论（`/comment/add`）不在范围内，不会实现；获取评论可用。App 用到的其余接口都已移植。
- 默认的 R8 规则会保留 native 方法名，无需额外 keep。
- **不需要前台服务**：后端跑在 App 进程的普通线程里。参考实现由 Dart 经 `MethodChannel` 启动它，
  通知栏不挂常驻通知——那条通知也保不了活，进程一被回收后端照样结束。
