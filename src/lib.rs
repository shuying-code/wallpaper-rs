//! wallpaper-rs library root.
//!
//! Shared by the desktop binary (`src/main.rs`) and the Android `cdylib`
//! (`src/android.rs`). Keeping the UI/logic in a library crate is what lets the
//! same code be packaged as a desktop app and as an Android APK via `cargo-apk`.

pub mod albums; // 模块 albums
pub mod app; // 模块 app
pub mod armoury; // 华硕硬件域：Aura 灯效 / Fan Xpert / 设备
pub mod autostart; // 模块 autostart
pub mod bing; // 模块 bing
pub mod config; // 模块 config
pub mod diskscan; // 模块 diskscan
pub mod elevate; // 模块 elevate
pub mod hotkey; // 模块 hotkey
pub mod instances; // 模块 instances
pub mod live; // 视频分区：央视 / 卫视直播（隐藏 WebView2 + mpv）
pub mod livewall; // 模块 livewall
pub mod media; // 音乐 / 视频媒体库与 mpv 播放控制
pub mod mirrors; // 运行时依赖的公共 GitHub 加速渠道
pub mod moewalls; // 模块 moewalls
pub mod motionbgs; // 模块 motionbgs
pub mod musiclib; // 音乐分区：咪咕音乐分类歌曲（仅免费曲目，mpv 播放）
pub mod netbian; // 模块 netbian
pub mod online; // 模块 online
pub mod pages; // v2 页面层：感知 / 硬件
pub mod permissions; // 模块 permissions
pub mod platform; // 模块 platform
pub mod power; // 模块 power：系统休眠 / 唤醒 / 合盖 / 显示变化监听
pub mod report; // 模块 report
pub mod sense; // 人脸感知状态机
pub mod shot; // 模块 shot
pub mod theme; // 模块 theme
pub mod thumbs; // 模块 thumbs
pub mod tray; // 模块 tray
pub mod ui_kit; // v2 共享控件库
pub mod url_open; // 安全打开外部链接：不经过 cmd / shell
pub mod wallpaper; // 模块 wallpaper
pub mod websrc; // 模块 websrc
pub mod window_material; // Windows DWM Mica / Acrylic 可选增强

#[cfg(windows)] // 语句
pub mod winhide; // 模块 winhide

#[cfg(target_os = "android")] // 语句
mod android; // 模块 android

#[cfg(target_os = "android")] // 语句
pub mod android_jni; // Android JNI 桥接：系统栏安全区 + WallpaperManager

pub use eframe::egui; // 语句

/// Platform-aware native window options (desktop window vs. full-screen mobile).
pub fn native_options() -> eframe::NativeOptions {
    // 函数 native_options
    #[cfg(any(target_os = "android", target_os = "ios"))] // 语句
    {
        // 语句
        eframe::NativeOptions {
            // 语句
            viewport: egui::ViewportBuilder::default().with_title("Wallpaper Studio"), // 字段 viewport
            ..Default::default()                                                       // 语句
        } // 块结束
    } // 块结束
    #[cfg(not(any(target_os = "android", target_os = "ios")))] // 语句
    {
        // 语句
        // 仅当用户启用「Windows 系统材质」时请求透明视口；默认仍为不透明窗口，
        // 避免无 Mica 的机器出现桌面透底或合成开销。
        let want_material = cfg!(windows) && crate::config::Config::load().window_material;
        eframe::NativeOptions {
            // 语句
            viewport: egui::ViewportBuilder::default() // 语句
                .with_inner_size([1080.0, 720.0]) // 语句
                .with_min_inner_size([360.0, 560.0]) // 语句
                .with_title("Wallpaper Studio · 桌面壁纸") // 语句
                .with_transparent(want_material), // 语句
            ..Default::default() // 语句
        } // 块结束
    } // 块结束
} // 块结束

/// Run the desktop app (used by the `wallpaper-rs` binary).
pub fn run_desktop() -> eframe::Result<()> {
    // 函数 run_desktop
    let native = native_options(); // 变量 native
    eframe::run_native(
        // 调用 run_native
        "wallpaper-rs",                                 // 语句
        native,                                         // 语句
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))), // 字段 Box
    ) // 块结束
} // 块结束
