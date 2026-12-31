//! Platform detection and mobile capability model.（中文说明：模型）
//!
//! The desktop build (Windows / macOS / Linux) can set the system wallpaper（中文说明：构建、设置）
//! directly. On mobile the situation differs per OS:
//!
//! * Android — an app may request the `SET_WALLPAPER` permission and then hand（中文说明：请求）
//!   the bitmap to `WallpaperManager`. That needs a JNI bridge (see the mobile（中文说明：映射）
//!   build notes), so this module only reports the capability here.（中文说明：构建、端口）
//! * iOS — Apple does **not** allow third-party apps to change the wallpaper（中文说明）
//!   programmatically; the only path is the system Photos "Set as Wallpaper"（中文说明：设置、路径）
//!   flow, which the user performs manually.（中文说明）
//!
//! The UI uses this to label the platform and, when running on a phone/tablet,（中文说明：表）
//! to show an accurate note instead of pretending the wallpaper was applied.（中文说明）

#[allow(dead_code)] // 语句
#[derive(Debug, Clone, Copy, PartialEq, Eq)] // 语句
pub enum Os { // 定义枚举 Os
    // 枚举 Os
    Windows, // 语句
    MacOs,   // 语句
    Linux,   // 语句
    Android, // 语句
    Ios,     // 语句
    Other,   // 语句
} // 块结束

pub fn os() -> Os { // 定义公开函数 os
    // 函数 os
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        Os::Windows // 语句
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    { // 开始代码块
        // 语句
        Os::MacOs // 语句
    } // 块结束
    #[cfg(target_os = "android")] // 语句
    { // 开始代码块
        // 语句
        Os::Android // 语句
    } // 块结束
    #[cfg(target_os = "ios")] // 语句
    { // 开始代码块
        // 语句
        Os::Ios // 语句
    } // 块结束
    #[cfg(all( // 语句
        unix, // 语句
        not(target_os = "macos"), // 调用 not
        not(target_os = "android"), // 调用 not
        not(target_os = "ios") // 调用 not
    ))] // 语句
    { // 开始代码块
        // 语句
        Os::Linux // 语句
    } // 块结束
    #[cfg(not(any( // 语句
        windows, // 语句
        target_os = "macos", // 语句
        target_os = "android", // 语句
        target_os = "ios", // 语句
        all( // 调用 all
            unix, // 语句
            not(target_os = "macos"), // 调用 not
            not(target_os = "android"), // 调用 not
            not(target_os = "ios") // 调用 not
        ) // 块结束
    )))] // 语句
    { // 开始代码块
        // 语句
        Os::Other // 语句
    } // 块结束
} // 块结束

pub fn name() -> &'static str { // 定义公开函数 name
    // 函数 name
    match os() { // 模式匹配分支
        // 分支匹配
        Os::Windows => "Windows", // 匹配分支
        Os::MacOs => "macOS",     // 匹配分支
        Os::Linux => "Linux",     // 匹配分支
        Os::Android => "Android", // 匹配分支
        Os::Ios => "iOS",         // 匹配分支
        Os::Other => "Unknown",   // 匹配分支
    } // 块结束
} // 块结束

/// True on phone/tablet targets (Android / iOS). Used to force the compact,（中文说明：获取、用于）
/// touch-friendly layout regardless of window width.（中文说明：窗口）
pub fn is_mobile() -> bool { // 定义公开函数 is_mobile
    // 函数 is_mobile
    matches!(os(), Os::Android | Os::Ios) // 语句
} // 块结束

/// What "set wallpaper" can do on this platform, and how to explain it to users.（中文说明：设置）
#[allow(dead_code)] // 语句
#[derive(Debug, Clone, Copy)] // 语句
pub struct WallpaperSupport { // 定义结构体 WallpaperSupport
    // 结构体 WallpaperSupport
    /// Whether the app can apply the system wallpaper itself.（中文说明：应用）
    pub can_set: bool, // 字段 can_set
    /// Short label for the settings/about UI.（中文说明）
    pub label: &'static str, // 字段 label
    /// One-line explanation of the capability / limitation.（中文说明）
    pub note: &'static str, // 字段 note
} // 块结束

pub fn wallpaper_support() -> WallpaperSupport { // 定义公开函数 wallpaper_support
    // 函数 wallpaper_support
    match os() { // 分支匹配
        Os::Windows | Os::MacOs | Os::Linux => WallpaperSupport { // 匹配分支
            can_set: true, // 字段 can_set
            label: "桌面壁纸", // 字段 label
            note: "可直接把所选图片设置为系统桌面壁纸。", // 字段 note
        }, // 块结束
        // Android：已声明 SET_WALLPAPER 权限，并通过 JNI 调用 WallpaperManager
        // 设置主屏 / 锁屏壁纸（见 `android_jni`）。
        Os::Android => WallpaperSupport { // 匹配分支
            can_set: true, // 字段 can_set
            label: "Android 壁纸", // 字段 label
            note: "可直接把所选图片设为系统主屏，或设为锁屏壁纸（通过 WallpaperManager）。", // 字段 note
        }, // 块结束
        // iOS forbids programmatic wallpaper changes.（中文说明）
        Os::Ios => WallpaperSupport { // 匹配分支
            can_set: false, // 字段 can_set
            label: "iOS 壁纸", // 字段 label
            note: "iOS 不允许 App 直接更改壁纸：请用「导出到相册」保存图片，再到「照片」里手动「用作墙纸」。", // 字段 note
        }, // 块结束
        Os::Other => WallpaperSupport { // 匹配分支
            can_set: false, // 字段 can_set
            label: "壁纸", // 字段 label
            note: "当前平台暂不支持直接设置系统壁纸。", // 字段 note
        }, // 块结束
    } // 块结束
} // 块结束

/// Best-effort scheduling hint: mark the current thread as low-priority（中文说明：读取、线程）
/// background work.（中文说明）
///
/// CPU-heavy jobs (thumbnail/preview decoding, poster frame generation,（中文说明：帧）
/// wallpaper blurring, full-disk scanning, camera inference) call this as their（中文说明：摄像头）
/// first statement. On Windows this lowers the thread to（中文说明：读取、状态）
/// `THREAD_PRIORITY_BELOW_NORMAL` so the UI/event loop keeps the remaining（中文说明：保持、事件）
/// time slice on low-end machines; on non-Windows platforms it is a no-op.（中文说明：窗口）
pub fn enter_background_thread() { // 定义公开函数 enter_background_thread
    #[cfg(windows)] // 条件编译属性
    unsafe { // 不安全代码块
        use windows_sys::Win32::System::Threading::{ // 引入模块 windows_sys::Win32::System::Threading::
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL, // 构造或分支 GetCurrentThread
        }; // 结束代码块
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); // 绑定变量 _
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = (); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    #[test] // 语句
    fn desktop_os_is_not_mobile() { // 定义函数 desktop_os_is_not_mobile
        // 函数 desktop_os_is_not_mobile
        // This test only ever runs on a desktop CI target.（中文说明：运行、测试）
        assert!(!is_mobile()); // 语句
        let s = wallpaper_support(); // 变量 s
        assert!(s.can_set); // 语句
    } // 块结束

    #[test] // 语句
    fn name_is_non_empty() { // 定义函数 name_is_non_empty
        // 函数 name_is_non_empty
        assert!(!name().is_empty()); // 语句
    } // 块结束
} // 块结束
