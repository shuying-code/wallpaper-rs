//! wallpaper-rs 核心库入口，采用 DDD 四层架构：
//! `interfaces` -> `application` -> `domain` <- `infrastructure`
//!
//! 同时被桌面端二进制（`src/main.rs`）与 Android `cdylib`（`src/interfaces/android.rs`）共享。

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

pub use eframe::egui;

/// 平台感知的原生窗口选项（桌面窗口 vs 移动端全屏）。
pub fn native_options() -> eframe::NativeOptions {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_title("Wallpaper Studio"),
            ..Default::default()
        }
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        // 仅当用户启用「Windows 系统材质」时请求透明视口；默认仍为不透明窗口，
        // 避免无 Mica 的机器出现桌面透底或合成开销。
        let want_material =
            cfg!(windows) && crate::infrastructure::config::Config::load().window_material;
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1080.0, 720.0])
                .with_min_inner_size([360.0, 560.0])
                .with_title("Wallpaper Studio · 桌面壁纸")
                .with_transparent(want_material),
            ..Default::default()
        }
    }
}

/// 启动桌面端应用（供 `wallpaper-rs` 二进制入口调用）。
pub fn run_desktop() -> eframe::Result<()> {
    let native = native_options();
    eframe::run_native(
        "wallpaper-rs",
        native,
        Box::new(|cc| Ok(Box::new(application::App::new(cc)))),
    )
}
