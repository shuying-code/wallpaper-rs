//! 跨平台数据目录注入钩子。
//!
//! `wp-domain` 不依赖 Android JNI；由 `wallpaper-android` 在 `android_main` 启动时
//! 调用 [`set_custom_data_dir`] 注入 `AndroidApp::internal_data_path()`。

use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::sync::OnceLock; // 引入模块 std::sync::OnceLock

static CUSTOM_DATA_DIR: OnceLock<PathBuf> = OnceLock::new(); // 定义静态变量 CUSTOM_DATA_DIR

/// 注入自定义数据目录（通常仅在移动端启动阶段调用一次）。
pub fn set_custom_data_dir(dir: PathBuf) { // 定义公开函数 set_custom_data_dir
    let _ = CUSTOM_DATA_DIR.set(dir); // 绑定变量 _
} // 结束代码块

/// 读取已注入的自定义数据目录。
pub fn custom_data_dir() -> Option<PathBuf> { // 定义公开函数 custom_data_dir
    CUSTOM_DATA_DIR.get().cloned() // 执行语句
} // 结束代码块
