//! 跨平台数据目录注入钩子。
//!
//! `wp-domain` 不依赖 Android JNI；由 `wallpaper-android` 在 `android_main` 启动时
//! 调用 [`set_custom_data_dir`] 注入 `AndroidApp::internal_data_path()`。

use std::path::PathBuf;
use std::sync::OnceLock;

static CUSTOM_DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// 注入自定义数据目录（通常仅在移动端启动阶段调用一次）。
pub fn set_custom_data_dir(dir: PathBuf) {
    let _ = CUSTOM_DATA_DIR.set(dir);
}

/// 读取已注入的自定义数据目录。
pub fn custom_data_dir() -> Option<PathBuf> {
    CUSTOM_DATA_DIR.get().cloned()
}
