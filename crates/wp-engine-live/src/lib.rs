//! 电视直播：从 `ysp-live` 嵌入的频道目录、官方页面鉴权桥与播放会话。
//!
//! 主程序不直接创建第二个事件循环。Windows 下会以内部参数重新启动自身，
//! 在独立进程里运行 WebView2：官方页面完成鉴权后，清晰流交给 mpv；加密流
//! 或 mpv 不可用时，同一宿主窗口显示官方播放器。这样 egui 主循环不会被
//! WebView2 的消息泵阻塞，退出直播时也能可靠回收子进程。

mod bridge; // 声明子模块 bridge
mod embed; // 声明子模块 embed
mod guide; // 声明子模块 guide
mod host; // 声明子模块 host
mod overlay; // 声明子模块 overlay
mod session; // 声明子模块 session
mod transition; // 声明子模块 transition

pub use wp_domain::contracts::live::LiveEmbedViewport; // 引入内嵌视口契约

pub use wp_domain::domain::live::error::CoreError; // 引入模块 wp_domain::domain::live::error::CoreE...
pub use wp_domain::domain::live::model::{ // 引入模块 wp_domain::domain::live::model::
    is_allowed_official_host, is_yangshipin_pid, validate_pid, Channel, ChannelCatalog,
    ChannelKind, ChannelSource, OverlayState, QualityOption, // 执行语句
}; // 结束代码块
pub use bridge::{BridgeEvent, LiveInfo, PlaybackStatus, StreamFormat}; // 引入模块 bridge::
pub use session::{LiveController, LivePhase, LiveSnapshot}; // 引入模块 session::

/// 内部 WebView2 宿主参数。它不是公开 CLI，只由 `LiveController` 拉起。
pub const HOST_HELPER_ARG: &str = "--live-host-helper"; // 定义常量 HOST_HELPER_ARG

/// 在 eframe 启动前拦截内部宿主参数。返回 `Some(exit_code)` 表示当前进程
/// 应当直接退出，不能再初始化单实例锁或 GUI。
pub fn handle_internal_args(args: &[String]) -> Option<i32> { // 定义公开函数 handle_internal_args
    if !is_host_helper_invocation(args) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let pid = args.get(2).map(String::as_str).unwrap_or_default(); // 绑定变量 pid
    Some(host::run_helper_cli(pid)) // 构造有值选项
} // 结束代码块

fn is_host_helper_invocation(args: &[String]) -> bool { // 定义函数 is_host_helper_invocation
    args.get(1).map(String::as_str) == Some(HOST_HELPER_ARG) // 执行语句
} // 结束代码块

pub fn supported() -> bool { // 定义公开函数 supported
    cfg!(windows) // 执行语句
} // 结束代码块

pub fn support_note() -> &'static str { // 定义公开函数 support_note
    if supported() { // 条件判断
        "Windows：WebView2 官方鉴权 + mpv / 官方播放器" // 执行语句
    } else { // 否则分支
        "电视直播目前仅支持 Windows" // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn bundled_catalog_is_available() { // 定义函数 bundled_catalog_is_available
        let catalog = ChannelCatalog::bundled().expect("bundled channel catalog"); // 绑定变量 catalog
        assert_eq!(catalog.channels.len(), 85); // 断言校验结果
        assert_eq!(catalog.cctv().count(), 40); // 断言校验结果
        assert_eq!(catalog.satellite().count(), 24); // 断言校验结果
        assert_eq!(catalog.guangdong().count(), 18); // 断言校验结果
        assert_eq!(catalog.phoenix().count(), 3); // 断言校验结果
        assert_eq!( // 断言校验结果
            catalog // 执行语句
                .channels // 调用方法 channels
                .iter() // 调用方法 iter
                .filter(|channel| !channel.requires_membership()) // 按条件过滤
                .count(), // 调用方法 count
            72 // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn internal_args_are_not_public() { // 定义函数 internal_args_are_not_public
        let args = vec![ // 绑定变量 args
            "wallpaper-rs.exe".to_string(), // 执行语句
            HOST_HELPER_ARG.to_string(), // 执行语句
            "600001859".to_string(), // 执行语句
        ]; // 执行语句
        assert!(is_host_helper_invocation(&args)); // 断言校验结果
        assert!(!is_host_helper_invocation(&["wallpaper-rs.exe".into()])); // 断言校验结果
        assert!(!is_host_helper_invocation(&[ // 断言校验结果
            "wallpaper-rs.exe".into(), // 执行语句
            "--tab".into(), // 执行语句
            "live".into(), // 执行语句
        ])); // 执行语句
    } // 结束代码块
} // 结束代码块
