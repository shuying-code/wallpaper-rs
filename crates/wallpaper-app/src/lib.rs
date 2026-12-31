//! wallpaper-rs 桌面端应用协调核心库 (`rlib`)。

pub mod application;
pub mod instances;

#[cfg(any(not(feature = "sense"), not(feature = "peripherals"), not(feature = "live")))]
mod stubs;

#[cfg(feature = "sense")]
pub use wp_engine_sense as sense_api;
#[cfg(not(feature = "sense"))]
pub use stubs::sense_stub as sense_api;

#[cfg(feature = "peripherals")]
pub use wp_engine_peripherals::hardware as hw_api;
#[cfg(not(feature = "peripherals"))]
pub use stubs::hw_stub as hw_api;

#[cfg(feature = "peripherals")]
pub use wp_engine_peripherals::media as media_api;
#[cfg(not(feature = "peripherals"))]
pub use stubs::media_stub as media_api;

#[cfg(feature = "peripherals")]
pub use wp_engine_peripherals::report as report_api;
#[cfg(not(feature = "peripherals"))]
pub use stubs::report_stub as report_api;

#[cfg(feature = "live")]
pub use wp_engine_live as live_api;
#[cfg(not(feature = "live"))]
pub use stubs::live_stub as live_api;

#[cfg(all(feature = "sense", feature = "peripherals", feature = "live"))]
pub use wp_ui_pages as pages_api;
#[cfg(not(all(feature = "sense", feature = "peripherals", feature = "live")))]
pub use stubs::pages_stub as pages_api;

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
        let want_material =
            cfg!(windows) && wp_domain::config::Config::load().window_material;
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
