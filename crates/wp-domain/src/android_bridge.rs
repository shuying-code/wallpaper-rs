//! Android JNI 桥接钩子表。
//!
//! 由 `wallpaper-android` 在 `android_main` 启动时一次性注入实现，避免
//! `wp-domain` / `wp-infra-platform` / `wp-engine-wallpaper` / `wallpaper-app`（中文说明）
//! 反向依赖 Android `cdylib` crate。

#[cfg(target_os = "android")] // 条件编译属性
use std::path::Path; // 引入模块 std::path::Path
#[cfg(target_os = "android")] // 条件编译属性
use std::sync::OnceLock; // 引入模块 std::sync::OnceLock

#[cfg(target_os = "android")] // 条件编译属性
pub struct AndroidBridge { // 定义结构体 AndroidBridge
    pub request_media_permissions: fn() -> Result<(), String>, // 字段/参数 request_media_permissions
    pub clear_boot_notification: fn() -> Result<(), String>, // 字段/参数 clear_boot_notification
    pub set_autostart: fn(bool) -> Result<(), String>, // 字段/参数 set_autostart
    pub is_autostart_enabled: fn() -> Result<bool, String>, // 字段/参数 is_autostart_enabled
    pub system_insets: fn() -> Option<(f32, f32)>, // 字段/参数 system_insets
    pub set_wallpaper: fn(&Path, bool) -> Result<(), String>, // 字段/参数 set_wallpaper
    pub set_dynamic_wallpaper: fn(&Path) -> Result<(), String>, // 字段/参数 set_dynamic_wallpaper
    pub extract_video_poster: fn(&Path, &Path) -> Result<(), String>, // 字段/参数 extract_video_poster
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
static BRIDGE: OnceLock<AndroidBridge> = OnceLock::new(); // 定义静态变量 BRIDGE

#[cfg(target_os = "android")] // 条件编译属性
pub fn install(bridge: AndroidBridge) { // 定义公开函数 install
    let _ = BRIDGE.set(bridge); // 绑定变量 _
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
fn get() -> Result<&'static AndroidBridge, String> { // 定义函数 get
    BRIDGE // 执行语句
        .get() // 调用方法 get
        .ok_or_else(|| "Android JNI 桥接尚未初始化".to_string()) // 错误处理与转换
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn request_media_permissions() -> Result<(), String> { // 定义公开函数 request_media_permissions
    (get()?.request_media_permissions)() // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn clear_boot_notification() -> Result<(), String> { // 定义公开函数 clear_boot_notification
    (get()?.clear_boot_notification)() // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn set_autostart(enable: bool) -> Result<(), String> { // 定义公开函数 set_autostart
    (get()?.set_autostart)(enable) // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn is_autostart_enabled() -> Result<bool, String> { // 定义公开函数 is_autostart_enabled
    (get()?.is_autostart_enabled)() // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn system_insets() -> Option<(f32, f32)> { // 定义公开函数 system_insets
    BRIDGE.get().and_then(|b| (b.system_insets)()) // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn set_wallpaper(path: &Path, lock: bool) -> Result<(), String> { // 定义公开函数 set_wallpaper
    (get()?.set_wallpaper)(path, lock) // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn set_dynamic_wallpaper(path: &Path) -> Result<(), String> { // 定义公开函数 set_dynamic_wallpaper
    (get()?.set_dynamic_wallpaper)(path) // 执行语句
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub fn extract_video_poster(video: &Path, out: &Path) -> Result<(), String> { // 定义公开函数 extract_video_poster
    (get()?.extract_video_poster)(video, out) // 执行语句
} // 结束代码块
