//! wallpaper-rs library root.
//!
//! Shared by the desktop binary (`src/main.rs`) and the Android `cdylib`
//! (`src/app/android.rs`). Keeping the UI/logic in a library crate is what lets the
//! same code be packaged as a desktop app and as an Android APK via `cargo-apk`.

pub mod app; // 应用层：主窗口外壳、单实例协调与移动端入口
pub mod config; // 配置层：持久化设置与公共镜像源
pub mod platform; // 平台基础设施层：OS 集成、托盘、快捷键、提权、电源与原生桥接
pub mod provider; // 外部数据源层：多站点在线壁纸客户端
pub mod service; // 业务服务层：壁纸、媒体、直播、感知、硬件与上报
pub mod ui; // 视图界面层：主题、共享控件、截图与页面
pub mod util; // 公共工具层：安全打开外链等通用工具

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
