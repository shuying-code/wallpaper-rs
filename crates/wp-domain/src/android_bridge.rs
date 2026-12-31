//! Android JNI 桥接钩子表。
//!
//! 由 `wallpaper-android` 在 `android_main` 启动时一次性注入实现，避免
//! `wp-domain` / `wp-infra-platform` / `wp-engine-wallpaper` / `wallpaper-app`
//! 反向依赖 Android `cdylib` crate。

#[cfg(target_os = "android")]
use std::path::Path;
#[cfg(target_os = "android")]
use std::sync::OnceLock;

#[cfg(target_os = "android")]
pub struct AndroidBridge {
    pub request_media_permissions: fn() -> Result<(), String>,
    pub clear_boot_notification: fn() -> Result<(), String>,
    pub set_autostart: fn(bool) -> Result<(), String>,
    pub is_autostart_enabled: fn() -> Result<bool, String>,
    pub system_insets: fn() -> Option<(f32, f32)>,
    pub set_wallpaper: fn(&Path, bool) -> Result<(), String>,
    pub set_dynamic_wallpaper: fn(&Path) -> Result<(), String>,
    pub extract_video_poster: fn(&Path, &Path) -> Result<(), String>,
}

#[cfg(target_os = "android")]
static BRIDGE: OnceLock<AndroidBridge> = OnceLock::new();

#[cfg(target_os = "android")]
pub fn install(bridge: AndroidBridge) {
    let _ = BRIDGE.set(bridge);
}

#[cfg(target_os = "android")]
fn get() -> Result<&'static AndroidBridge, String> {
    BRIDGE
        .get()
        .ok_or_else(|| "Android JNI 桥接尚未初始化".to_string())
}

#[cfg(target_os = "android")]
pub fn request_media_permissions() -> Result<(), String> {
    (get()?.request_media_permissions)()
}

#[cfg(target_os = "android")]
pub fn clear_boot_notification() -> Result<(), String> {
    (get()?.clear_boot_notification)()
}

#[cfg(target_os = "android")]
pub fn set_autostart(enable: bool) -> Result<(), String> {
    (get()?.set_autostart)(enable)
}

#[cfg(target_os = "android")]
pub fn is_autostart_enabled() -> Result<bool, String> {
    (get()?.is_autostart_enabled)()
}

#[cfg(target_os = "android")]
pub fn system_insets() -> Option<(f32, f32)> {
    BRIDGE.get().and_then(|b| (b.system_insets)())
}

#[cfg(target_os = "android")]
pub fn set_wallpaper(path: &Path, lock: bool) -> Result<(), String> {
    (get()?.set_wallpaper)(path, lock)
}

#[cfg(target_os = "android")]
pub fn set_dynamic_wallpaper(path: &Path) -> Result<(), String> {
    (get()?.set_dynamic_wallpaper)(path)
}

#[cfg(target_os = "android")]
pub fn extract_video_poster(video: &Path, out: &Path) -> Result<(), String> {
    (get()?.extract_video_poster)(video, out)
}
