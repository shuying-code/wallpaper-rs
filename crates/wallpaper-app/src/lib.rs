//! wallpaper-rs 桌面端应用协调核心库 (`rlib`)。

pub mod application; // 声明子模块 application
pub mod instances; // 声明子模块 instances

#[cfg(any(not(feature = "sense"), not(feature = "peripherals"), not(feature = "live"), not(feature = "remote")))] // 条件编译属性
mod stubs; // 声明子模块 stubs

#[cfg(feature = "sense")] // 条件编译属性
pub use wp_engine_sense as sense_api; // 引入模块 wp_engine_sense as sense_api
#[cfg(not(feature = "sense"))] // 条件编译属性
pub use stubs::sense_stub as sense_api; // 引入模块 stubs::sense_stub as sense_api

#[cfg(feature = "peripherals")] // 条件编译属性
pub use wp_engine_peripherals::hardware as hw_api; // 引入模块 wp_engine_peripherals::hardware as hw...
#[cfg(not(feature = "peripherals"))] // 条件编译属性
pub use stubs::hw_stub as hw_api; // 引入模块 stubs::hw_stub as hw_api

#[cfg(feature = "peripherals")] // 条件编译属性
pub use wp_engine_peripherals::media as media_api; // 引入模块 wp_engine_peripherals::media as media...
#[cfg(not(feature = "peripherals"))] // 条件编译属性
pub use stubs::media_stub as media_api; // 引入模块 stubs::media_stub as media_api

#[cfg(feature = "peripherals")] // 条件编译属性
pub use wp_engine_peripherals::report as report_api; // 引入模块 wp_engine_peripherals::report as repo...
#[cfg(not(feature = "peripherals"))] // 条件编译属性
pub use stubs::report_stub as report_api; // 引入模块 stubs::report_stub as report_api

#[cfg(feature = "live")] // 条件编译属性
pub use wp_engine_live as live_api; // 引入模块 wp_engine_live as live_api
#[cfg(not(feature = "live"))] // 条件编译属性
pub use stubs::live_stub as live_api; // 引入模块 stubs::live_stub as live_api

#[cfg(feature = "remote")] // 条件编译属性
pub use wp_engine_remote as remote_api; // 引入模块 wp_engine_remote as remote_api
#[cfg(not(feature = "remote"))] // 条件编译属性
pub use stubs::remote_stub as remote_api; // 引入模块 stubs::remote_stub as remote_api

#[cfg(all(feature = "sense", feature = "peripherals", feature = "live", feature = "remote"))] // 条件编译属性
pub use wp_ui_pages as pages_api; // 引入模块 wp_ui_pages as pages_api
#[cfg(not(all(feature = "sense", feature = "peripherals", feature = "live", feature = "remote")))] // 条件编译属性
pub use stubs::pages_stub as pages_api; // 引入模块 stubs::pages_stub as pages_api

pub use eframe::egui; // 引入模块 eframe::egui

/// 平台感知的原生窗口选项（桌面窗口 vs 移动端全屏）。
pub fn native_options() -> eframe::NativeOptions { // 定义公开函数 native_options
    #[cfg(any(target_os = "android", target_os = "ios"))] // 条件编译属性
    { // 开始代码块
        eframe::NativeOptions { // 字段/参数 eframe
            viewport: egui::ViewportBuilder::default().with_title("Wallpaper Studio"), // 字段/参数 viewport
            ..Default::default() // 链式调用
        } // 结束代码块
    } // 结束代码块
    #[cfg(not(any(target_os = "android", target_os = "ios")))] // 条件编译属性
    { // 开始代码块
        let want_material = // 绑定变量 want_material
            cfg!(windows) && wp_domain::config::Config::load().window_material; // 执行语句
        eframe::NativeOptions { // 字段/参数 eframe
            viewport: egui::ViewportBuilder::default() // 字段/参数 viewport
                .with_inner_size([1080.0, 720.0]) // 调用方法 with_inner_size
                .with_min_inner_size([360.0, 560.0]) // 调用方法 with_min_inner_size
                .with_title("Wallpaper Studio · 桌面壁纸") // 调用方法 with_title
                .with_transparent(want_material), // 调用方法 with_transparent
            ..Default::default() // 链式调用
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 启动桌面端应用（供 `wallpaper-rs` 二进制入口调用）。
pub fn run_desktop() -> eframe::Result<()> { // 定义公开函数 run_desktop
    let native = native_options(); // 绑定变量 native
    eframe::run_native( // 字段/参数 eframe
        "wallpaper-rs", // 执行语句
        native, // 传入或列举 native
        Box::new(|cc| Ok(Box::new(application::App::new(cc)))), // 执行语句
    ) // 结束代码块
} // 结束代码块
