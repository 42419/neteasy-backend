//! Android 的 JNI 入口（cdylib：`libneteasy_backend.so`）。
//!
//! Kotlin 端写法：
//! ```kotlin
//! object RustBackend {
//!     init { System.loadLibrary("neteasy_backend") }
//!     @JvmStatic external fun start(dataDir: String, port: Int): Int
//!     @JvmStatic external fun port(): Int
//!     @JvmStatic external fun stop(): Boolean
//!     @JvmStatic external fun isRunning(): Boolean
//! }
//! ```
//! 类名必须是 `top.yunov.neteasy.RustBackend`（JNI 符号名里编码了类名）。

use crate::{spawn_server, ServeOptions, ServerHandle};
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::sync::Mutex;

/// 当前运行中的后端（同一时刻只会有一个）
static HANDLE: Mutex<Option<ServerHandle>> = Mutex::new(None);

/// 在后台线程启动 HTTP 后端，并等到端口绑定成功后才返回（最多等 5 秒）。
///
/// `port` 传 0 表示由系统分配空闲端口。App 侧固定这样用：固定端口一旦被任何进程占用
/// （旧版残留、并存的两个安装包、别的应用），后端就绑不上，App 整个不可用。
/// 返回实际监听端口，0 表示失败；已经在运行时直接返回当前端口。
#[no_mangle]
pub extern "system" fn Java_top_yunov_neteasy_RustBackend_start(
    mut env: JNIEnv,
    _class: JClass,
    data_dir: JString,
    port: jint,
) -> jint {
    let dir: String = match env.get_string(&data_dir) {
        Ok(s) => s.into(),
        Err(_) => return 0,
    };
    if !(0..=65535).contains(&port) {
        return 0;
    }
    let mut guard = HANDLE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(handle) = guard.as_ref() {
        return handle.local_addr().port() as jint;
    }
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("neteasy-backend"),
    );
    let opts = ServeOptions {
        port: port as u16,
        data_dir: dir.into(),
        ..Default::default()
    };
    match spawn_server(opts) {
        Ok(handle) => {
            let bound = handle.local_addr().port() as jint;
            log::info!("neteasy-backend 已监听 127.0.0.1:{bound}");
            *guard = Some(handle);
            bound
        }
        Err(e) => {
            log::error!("启动失败: {e}");
            0
        }
    }
}

/// 当前后端监听的端口；没在运行时返回 0。
#[no_mangle]
pub extern "system" fn Java_top_yunov_neteasy_RustBackend_port(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    HANDLE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map_or(0, |handle| handle.local_addr().port() as jint)
}

/// 停止后端并等待线程退出；之后可以再次调用 `start`。
/// 返回 `true` 表示确实停掉了一个正在运行的后端，没在运行时返回 `false`。
#[no_mangle]
pub extern "system" fn Java_top_yunov_neteasy_RustBackend_stop(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    // 先把句柄取出来再停止，避免停止期间一直占着锁
    let handle = HANDLE.lock().unwrap_or_else(|e| e.into_inner()).take();
    match handle {
        Some(h) => {
            h.stop();
            JNI_TRUE
        }
        None => JNI_FALSE,
    }
}

/// 后端当前是否在运行。
#[no_mangle]
pub extern "system" fn Java_top_yunov_neteasy_RustBackend_isRunning(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    if HANDLE.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}
