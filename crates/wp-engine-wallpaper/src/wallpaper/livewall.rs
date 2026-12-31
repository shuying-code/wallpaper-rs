//! 动态壁纸宿主（跨平台）。
//!
//! 各平台都没有「把视频设为桌面壁纸」的原生 API，因此这里统一自建一个「桌面层宿主
//! 窗口」，再用 **mpv**（`--wid=<window>`）把 MP4 循环渲染进去：
//!
//! - **Windows**：在桌面图标层 `SHELLDLL_DefView` 之下 `CreateWindowExW` 一个无边框
//!   子窗口；mpv 缺失时按需联网下载（见 `ensure_mpv`）。
//! - **macOS**：用 Cocoa 建一个位于桌面层（`kCGDesktopWindowLevel`）的无边框
//!   `NSWindow`，把 mpv 渲染进其 `contentView`。
//! - **Linux (X11)**：建一个 `_NET_WM_WINDOW_TYPE_DESKTOP` 类型的 X11 窗口，并压到
//!   最底层；mpv 渲染进该窗口。（Wayland 会话暂不支持，可用 `mpvpaper` 等外部工具。）
//! - 其他平台：不支持。
//!
//! 宿主窗口属于本进程，动态壁纸在 App 运行期间常驻（App 支持托盘常驻后台）。
//! mpv 通过 `WALLPAPER_MPV` / PATH / 常见安装目录自动查找；仅 Windows 支持缺省时联网下载。

#[cfg(windows)] // 条件编译属性
pub use imp::{ // 引入模块 imp::
    active_video, create_host_window_ex, destroy_host_window, ensure_mpv, mpv_available, // 执行语句
    poster_frame, set_live_wallpaper, set_windows_options, stop, supported, // 执行语句
}; // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn set_windows_options( // 定义公开函数 set_windows_options
    _backend: wp_domain::config::LiveBackend, // 字段/参数 _backend
    _gpu: wp_domain::config::LiveGpuMode, // 字段/参数 _gpu
    _pause_on_occluded: bool, // 字段/参数 _pause_on_occluded
) { // 执行语句
} // 结束代码块

#[cfg(target_os = "macos")] // 条件编译属性
pub use macos::{ // 引入模块 macos::
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported, // 执行语句
}; // 结束代码块

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
pub use linux::{ // 引入模块 linux::
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported, // 执行语句
}; // 结束代码块

#[cfg(not(any( // 条件编译属性
    windows, // 传入或列举 windows
    target_os = "macos", // 赋值 target_os
    all(unix, not(target_os = "macos"), not(target_os = "android")), // 赋值 all(unix, not(target_os
    target_os = "android" // 赋值 target_os
)))] // 执行语句
pub use unsupported::{ // 引入模块 unsupported::
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported, // 执行语句
}; // 结束代码块

/// 非 Windows 平台共用的 mpv 候选路径（按优先级）。
///
/// 顺序：`WALLPAPER_MPV` → exe 同目录 `mpv` → `PATH` 各目录 → 常见安装目录
/// （含 Linux 各发行版、Snap / Flatpak(用户级)、`~/.local/bin`、macOS Homebrew/MacPorts）。
/// Android 不需要 mpv（动态壁纸由系统壁纸服务提供），故排除。
#[cfg(all(not(windows), not(target_os = "android")))] // 条件编译属性
fn mpv_candidates() -> Vec<std::path::PathBuf> { // 定义函数 mpv_candidates
    use std::path::{Path, PathBuf}; // 引入模块 std::path::
    let mut c: Vec<PathBuf> = Vec::new(); // 声明可变变量 c
    if let Ok(p) = std::env::var("WALLPAPER_MPV") { // 模式匹配条件分支
        c.push(PathBuf::from(p)); // 执行语句
    } // 结束代码块
    if let Ok(exe) = std::env::current_exe() { // 模式匹配条件分支
        if let Some(dir) = exe.parent() { // 模式匹配条件分支
            c.push(dir.join("mpv")); // 执行语句
            c.push(dir.join("mpv").join("mpv")); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if let Some(path) = std::env::var_os("PATH") { // 模式匹配条件分支
        for d in std::env::split_paths(&path) { // 遍历循环
            c.push(d.join("mpv")); // 执行语句
        } // 结束代码块
    } // 结束代码块
    for p in [ // 遍历循环
        "/usr/bin/mpv", // 执行语句
        "/usr/local/bin/mpv", // 执行语句
        "/snap/bin/mpv", // 执行语句
        "/opt/homebrew/bin/mpv", // 执行语句
        "/opt/local/bin/mpv", // 执行语句
        "/var/lib/flatpak/exports/bin/mpv", // 执行语句
    ] { // 执行语句
        c.push(PathBuf::from(p)); // 执行语句
    } // 结束代码块
    if let Some(home) = std::env::var_os("HOME") { // 模式匹配条件分支
        let h = Path::new(&home); // 绑定变量 h
        c.push(h.join(".local/bin/mpv")); // 执行语句
        c.push(h.join(".local/share/flatpak/exports/bin/mpv")); // 执行语句
    } // 结束代码块
    c // 执行语句
} // 结束代码块

/// 非 Windows 平台共用的 mpv 查找：返回第一个真实存在的候选。
#[cfg(all(not(windows), not(target_os = "android")))] // 条件编译属性
fn find_mpv_local() -> Option<std::path::PathBuf> { // 定义函数 find_mpv_local
    mpv_candidates().into_iter().find(|p| p.is_file()) // 调用 mpv_candidates
} // 结束代码块

/// 跨平台的「找不到 mpv」安装提示（供各平台复用，覆盖常见发行版）。
pub fn mpv_install_hint() -> &'static str { // 定义公开函数 mpv_install_hint
    "未找到 mpv 播放器。请先安装：Ubuntu/Debian `sudo apt install mpv`；Fedora `sudo dnf install mpv`；\
     Arch `sudo pacman -S mpv`；openSUSE `sudo zypper install mpv`；Flatpak `flatpak install flathub io.mpv.Mpv`；\
     Snap `sudo snap install mpv`；macOS `brew install mpv`；Windows 可在设置里让其按需下载。\
     也可用环境变量 WALLPAPER_MPV 指定 mpv 可执行文件的完整路径。" // 执行语句
} // 结束代码块

/// 供「问题上报」使用：列出 mpv 探测详情（已解析路径 + 各候选是否存在）。
pub fn mpv_probe_report() -> String { // 定义公开函数 mpv_probe_report
    let mut s = String::new(); // 声明可变变量 s
    #[cfg(target_os = "android")] // 条件编译属性
    { // 开始代码块
        s.push_str("mpv 路径  : 不适用（Android 动态壁纸由系统壁纸服务提供，无需 mpv）\n"); // 执行语句
    } // 结束代码块
    #[cfg(all(not(windows), not(target_os = "android")))] // 条件编译属性
    { // 开始代码块
        match find_mpv_local() { // 模式匹配分支
            Some(p) => s.push_str(&format!("mpv 路径  : {}\n", p.display())), // 构造有值选项
            None => s.push_str("mpv 路径  : 未找到\n"), // 匹配分支处理
        } // 结束代码块
        let shown = mpv_candidates(); // 绑定变量 shown
        let total = shown.len(); // 绑定变量 total
        for c in shown.into_iter().take(24) { // 遍历循环
            s.push_str(&format!( // 执行语句
                "mpv 候选  : [{}] {}\n", // 执行语句
                if c.is_file() { "有" } else { "无" }, // 条件判断
                c.display() // 执行语句
            )); // 执行语句
        } // 结束代码块
        if total > 24 { // 条件判断
            s.push_str(&format!("mpv 候选  : …（共 {total} 条，仅列前 24）\n")); // 执行语句
        } // 结束代码块
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        s.push_str(&imp::backend_probe_report()); // 执行语句
        s.push_str(&format!( // 执行语句
            "mpv 路径  : {}\n", // 执行语句
            if imp::mpv_available() { // 条件判断
                "已就绪" // 执行语句
            } else { // 否则分支
                "未找到（Windows 会在用到时按需下载）" // 执行语句
            } // 结束代码块
        )); // 执行语句
    } // 结束代码块
    s // 执行语句
} // 结束代码块

/// 非 Windows：有 mpv 即可用；缺失时提示安装（不自动下载）。
#[cfg(all(not(windows), not(target_os = "android")))] // 条件编译属性
fn ensure_mpv_shared() -> Result<std::path::PathBuf, String> { // 定义函数 ensure_mpv_shared
    find_mpv_local().ok_or_else(|| mpv_install_hint().to_string()) // 调用 find_mpv_local
} // 结束代码块

/// 非 Windows 共用的「从视频截取一帧作为海报图」（锁屏用）。
#[cfg(all(not(windows), not(target_os = "android")))] // 条件编译属性
fn poster_frame_shared(video: &Path, out: &Path) -> Result<(), String> { // 定义函数 poster_frame_shared
    if !video.is_file() { // 条件判断
        return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
    } // 结束代码块
    let mpv = find_mpv_local().ok_or_else(|| mpv_install_hint().to_string())?; // 绑定变量 mpv
    if let Some(dir) = out.parent() { // 模式匹配条件分支
        std::fs::create_dir_all(dir).map_err(|e| format!("创建海报目录失败：{e}"))?; // 字段/参数 std
    } // 结束代码块
    let _ = std::fs::remove_file(out); // 绑定变量 _
    let mut child = std::process::Command::new(mpv) // 声明可变变量 child
        .arg("--no-config") // 调用方法 arg
        .arg("--no-audio") // 调用方法 arg
        .arg("--no-osc") // 调用方法 arg
        .arg("--no-input-default-bindings") // 调用方法 arg
        .arg("--keep-open=no") // 调用方法 arg
        .arg("--idle=no") // 调用方法 arg
        .arg("--hwdec=no") // 调用方法 arg
        .arg(format!("--o={}", out.display())) // 调用方法 arg
        .arg("--frames=1") // 调用方法 arg
        .arg("--start=1.0") // 调用方法 arg
        .arg(video) // 调用方法 arg
        .spawn() // 调用方法 spawn
        .map_err(|e| format!("启动 mpv 失败：{e}"))?; // 错误处理与转换
    // mpv 可能写完首帧后不退出：轮询输出文件确认成功，再结束 mpv；带总超时兜底。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20); // 绑定变量 deadline
    let mut last_len = 0u64; // 声明可变变量 last_len
    let mut stable = 0u32; // 声明可变变量 stable
    loop { // 持续循环
        if let Ok(meta) = std::fs::metadata(out) { // 模式匹配条件分支
            let len = meta.len(); // 绑定变量 len
            stable = if len > 0 && len == last_len { // 赋值 stable
                stable + 1 // 执行语句
            } else { // 否则分支
                0 // 执行语句
            }; // 结束代码块
            last_len = len; // 赋值 last_len
            if stable >= 3 { // 条件判断
                break; // 跳出循环
            } // 结束代码块
        } // 结束代码块
        if let Ok(Some(_)) = child.try_wait() { // 模式匹配条件分支
            break; // 跳出循环
        } // 结束代码块
        if std::time::Instant::now() >= deadline { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        std::thread::sleep(std::time::Duration::from_millis(200)); // 字段/参数 std
    } // 结束代码块
    let _ = child.kill(); // 绑定变量 _
    let wait_deadline = std::time::Instant::now() + std::time::Duration::from_secs(3); // 绑定变量 wait_deadline
    while std::time::Instant::now() < wait_deadline { // 条件循环
        match child.try_wait() { // 模式匹配分支
            Ok(Some(_)) | Err(_) => break, // 返回成功结果
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)), // 返回成功结果
        } // 结束代码块
    } // 结束代码块
    if out.is_file() { // 条件判断
        Ok(()) // 返回成功结果
    } else { // 否则分支
        Err("截取视频帧失败（mpv 未在限时内输出图片）".to_string()) // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[cfg(all(not(windows), not(target_os = "android")))] // 条件编译属性
use std::path::{Path, PathBuf}; // 引入模块 std::path::

/// 构造一行以 `\n` 结尾的 mpv JSON IPC 命令，正确转义 Windows 路径反斜杠、引号与 Unicode。
#[cfg(any(windows, test))] // 条件编译属性
fn build_ipc_command(args: &[&str], request_id: u64) -> String { // 定义函数 build_ipc_command
    let mut line = serde_json::json!({ // 声明可变变量 line
        "command": args, // 执行语句
        "request_id": request_id, // 执行语句
    }) // 结束代码块
    .to_string(); // 类型/字符串转换
    line.push('\n'); // 执行语句
    line // 执行语句
} // 结束代码块

/// 解析一行 mpv JSON IPC 返回：忽略异步 `event` 或不匹配的 `request_id`。
#[cfg(any(windows, test))] // 条件编译属性
fn parse_ipc_reply(line: &str, expected_id: u64) -> Option<Result<(), String>> { // 定义函数 parse_ipc_reply
    let value: serde_json::Value = serde_json::from_str(line).ok()?; // 绑定变量 value
    let id = value.get("request_id")?.as_u64()?; // 绑定变量 id
    if id != expected_id { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    match value.get("error").and_then(|v| v.as_str()) { // 模式匹配分支
        Some("success") => Some(Ok(())), // 构造有值选项
        Some(err) => Some(Err(format!("mpv IPC 返回错误：{err}"))), // 构造有值选项
        None => Some(Err("mpv IPC 返回缺少 error 字段".to_string())), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

#[cfg(any(windows, test))] // 条件编译属性
const MAX_STUCK_MPV_TRACKED: usize = 8; // 定义常量 MAX_STUCK_MPV_TRACKED

#[cfg(any(windows, test))] // 条件编译属性
trait Reapable { // 定义特征 Reapable
    fn pid(&self) -> u32; // 定义函数 pid
    fn is_exited(&mut self) -> bool; // 定义函数 is_exited
} // 结束代码块

#[cfg(any(windows, test))] // 条件编译属性
impl Reapable for std::process::Child { // 实现方法或特征
    fn pid(&self) -> u32 { // 定义函数 pid
        self.id() // 调用 id
    } // 结束代码块

    fn is_exited(&mut self) -> bool { // 定义函数 is_exited
        !matches!(self.try_wait(), Ok(None)) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 跟踪退出卡死（例如卡在显卡驱动/内核态）的 `mpv` 子进程，防止轮播不断派生僵尸进程。
#[cfg(any(windows, test))] // 条件编译属性
struct StuckProcessTracker<T> { // 定义结构体 StuckProcessTracker
    entries: Vec<T>, // 字段/参数 entries
} // 结束代码块

#[cfg(any(windows, test))] // 条件编译属性
impl<T: Reapable> StuckProcessTracker<T> { // 实现方法或特征
    const fn new() -> Self { // 定义常量 fn
        Self { // 构造或分支 Self
            entries: Vec::new(), // 字段/参数 entries
        } // 结束代码块
    } // 结束代码块

    fn reap(&mut self) { // 定义函数 reap
        self.entries.retain_mut(|item| !item.is_exited()); // 执行语句
    } // 结束代码块

    fn record(&mut self, child: T) { // 定义函数 record
        self.reap(); // 调用 reap
        if self.entries.len() >= MAX_STUCK_MPV_TRACKED { // 条件判断
            self.entries.remove(0); // 执行语句
        } // 结束代码块
        self.entries.push(child); // 执行语句
    } // 结束代码块

    fn active_pids(&mut self) -> Vec<u32> { // 定义函数 active_pids
        self.reap(); // 调用 reap
        self.entries.iter().map(Reapable::pid).collect() // 执行语句
    } // 结束代码块

    fn check_can_spawn(&mut self) -> Result<(), String> { // 定义函数 check_can_spawn
        let pids = self.active_pids(); // 绑定变量 pids
        if pids.is_empty() { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        let pid_list = pids // 绑定变量 pid_list
            .iter() // 调用方法 iter
            .map(u32::to_string) // 映射转换值
            .collect::<Vec<_>>() // 收集为集合
            .join(", "); // 调用方法 join
        Err(format!( // 返回错误结果
            "检测到上一任 mpv.exe（PID: {pid_list}）未能正常退出（可能卡在显卡驱动或内核态）；\
             已暂停新建 mpv 进程以防僵尸进程堆积，建议重启系统或切换为 Media Foundation 后端" // 执行语句
        )) // 执行语句
    } // 结束代码块
} // 结束代码块

/// Linux（X11）动态壁纸宿主：创建 `_NET_WM_WINDOW_TYPE_DESKTOP` 类型的全屏窗口并
/// 压到最底层，再用 mpv 渲染进去。Wayland 会话（没有 `DISPLAY`）不支持。
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
mod linux { // 声明子模块 linux
    use std::ffi::c_void; // 引入模块 std::ffi::c_void
    use std::path::{Path, PathBuf}; // 引入模块 std::path::
    use std::process::{Child, Command}; // 引入模块 std::process::
    use std::sync::Mutex; // 引入模块 std::sync::Mutex

    type XDisplay = *mut c_void; // 定义类型别名 XDisplay
    type XWindow = u64; // 定义类型别名 XWindow

    /// 当前宿主：X11 窗口 + 播放它的 mpv 子进程。指针以整数保存，避免 Send 约束。
    struct Host { // 定义结构体 Host
        display: usize, // 字段/参数 display
        window: XWindow, // 字段/参数 window
        child: Child, // 字段/参数 child
        video: PathBuf, // 字段/参数 video
    } // 结束代码块

    static HOST: Mutex<Option<Host>> = Mutex::new(None); // 定义静态变量 HOST

    const PROP_MODE_REPLACE: i32 = 0; // 定义常量 PROP_MODE_REPLACE
    const XA_ATOM: u64 = 4; // 定义常量 XA_ATOM

    #[link(name = "X11")] // 编译属性配置
    extern "C" { // 执行语句
        fn XOpenDisplay(name: *const c_void) -> XDisplay; // 定义函数 XOpenDisplay
        fn XCloseDisplay(d: XDisplay) -> i32; // 定义函数 XCloseDisplay
        fn XDefaultScreen(d: XDisplay) -> i32; // 定义函数 XDefaultScreen
        fn XRootWindow(d: XDisplay, screen: i32) -> XWindow; // 定义函数 XRootWindow
        fn XDisplayWidth(d: XDisplay, screen: i32) -> i32; // 定义函数 XDisplayWidth
        fn XDisplayHeight(d: XDisplay, screen: i32) -> i32; // 定义函数 XDisplayHeight
        fn XCreateSimpleWindow( // 定义函数 XCreateSimpleWindow
            d: XDisplay, // 字段/参数 d
            parent: XWindow, // 字段/参数 parent
            x: i32, // 字段/参数 x
            y: i32, // 字段/参数 y
            w: u32, // 字段/参数 w
            h: u32, // 字段/参数 h
            border_width: u32, // 字段/参数 border_width
            border: u64, // 字段/参数 border
            background: u64, // 字段/参数 background
        ) -> XWindow; // 执行语句
        fn XInternAtom(d: XDisplay, name: *const c_void, only_if_exists: i32) -> u64; // 定义函数 XInternAtom
        fn XChangeProperty( // 定义函数 XChangeProperty
            d: XDisplay, // 字段/参数 d
            w: XWindow, // 字段/参数 w
            property: u64, // 字段/参数 property
            type_: u64, // 字段/参数 type_
            format: i32, // 字段/参数 format
            mode: i32, // 字段/参数 mode
            data: *const u8, // 字段/参数 data
            nelements: i32, // 字段/参数 nelements
        ) -> i32; // 执行语句
        fn XMapWindow(d: XDisplay, w: XWindow) -> i32; // 定义函数 XMapWindow
        fn XLowerWindow(d: XDisplay, w: XWindow) -> i32; // 定义函数 XLowerWindow
        fn XFlush(d: XDisplay) -> i32; // 定义函数 XFlush
        fn XDestroyWindow(d: XDisplay, w: XWindow) -> i32; // 定义函数 XDestroyWindow
    } // 结束代码块

    pub fn supported() -> bool { // 定义公开函数 supported
        std::env::var_os("DISPLAY").is_some() // 字段/参数 std
    } // 结束代码块

    pub fn active_video() -> Option<PathBuf> { // 定义公开函数 active_video
        let mut guard = HOST.lock().ok()?; // 声明可变变量 guard
        if let Some(h) = guard.as_mut() { // 模式匹配条件分支
            match h.child.try_wait() { // 模式匹配分支
                Ok(Some(_)) => { // 返回成功结果
                    unsafe { // 不安全代码块
                        XDestroyWindow(h.display as XDisplay, h.window); // 调用 XDestroyWindow
                        XCloseDisplay(h.display as XDisplay); // 调用 XCloseDisplay
                    } // 结束代码块
                    *guard = None; // 赋值 *guard
                } // 结束代码块
                _ => return Some(h.video.clone()), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        None // 空选项值
    } // 结束代码块

    pub fn stop() -> Result<(), String> { // 定义公开函数 stop
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
        if let Some(mut h) = guard.take() { // 模式匹配条件分支
            let _ = h.child.kill(); // 绑定变量 _
            let _ = h.child.wait(); // 绑定变量 _
            unsafe { // 不安全代码块
                XDestroyWindow(h.display as XDisplay, h.window); // 调用 XDestroyWindow
                XCloseDisplay(h.display as XDisplay); // 调用 XCloseDisplay
            } // 结束代码块
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    unsafe fn create_host_window() -> Result<(XDisplay, XWindow), String> { // 定义函数 create_host_window
        let display = XOpenDisplay(std::ptr::null()); // 绑定变量 display
        if display.is_null() { // 条件判断
            return Err( // 返回结果
                "无法连接 X11 显示（Wayland 会话暂不支持动态壁纸，可改用 X11 会话或 mpvpaper）" // 执行语句
                    .to_string(), // 类型/字符串转换
            ); // 执行语句
        } // 结束代码块
        let screen = XDefaultScreen(display); // 绑定变量 screen
        let root = XRootWindow(display, screen); // 绑定变量 root
        let w = XDisplayWidth(display, screen).max(1) as u32; // 绑定变量 w
        let h = XDisplayHeight(display, screen).max(1) as u32; // 绑定变量 h
        let win = XCreateSimpleWindow(display, root, 0, 0, w, h, 0, 0, 0); // 绑定变量 win
        if win == 0 { // 条件判断
            XCloseDisplay(display); // 调用 XCloseDisplay
            return Err("创建 X11 窗口失败".to_string()); // 返回结果
        } // 结束代码块
        // 标记为「桌面」类型窗口：位于壁纸层、桌面图标之下。
        let prop = XInternAtom( // 绑定变量 prop
            display, // 传入或列举 display
            b"_NET_WM_WINDOW_TYPE\0".as_ptr() as *const c_void, // 执行语句
            0, // 执行语句
        ); // 执行语句
        let desktop = XInternAtom( // 绑定变量 desktop
            display, // 传入或列举 display
            b"_NET_WM_WINDOW_TYPE_DESKTOP\0".as_ptr() as *const c_void, // 执行语句
            0, // 执行语句
        ); // 执行语句
        XChangeProperty( // 调用 XChangeProperty
            display, // 传入或列举 display
            win, // 传入或列举 win
            prop, // 传入或列举 prop
            XA_ATOM, // 构造或分支 XA_ATOM
            32, // 执行语句
            PROP_MODE_REPLACE, // 构造或分支 PROP_MODE_REPLACE
            &desktop as *const u64 as *const u8, // 执行语句
            1, // 执行语句
        ); // 执行语句
        XMapWindow(display, win); // 调用 XMapWindow
        XLowerWindow(display, win); // 调用 XLowerWindow
        XFlush(display); // 调用 XFlush
        Ok((display, win)) // 返回成功结果
    } // 结束代码块

    fn spawn_mpv(mpv: &Path, win: XWindow, video: &Path) -> Result<Child, String> { // 定义函数 spawn_mpv
        Command::new(mpv) // 执行语句
            .arg(format!("--wid={win}")) // 调用方法 arg
            .arg("--loop-file=inf") // 调用方法 arg
            .arg("--no-audio") // 调用方法 arg
            .arg("--no-osc") // 调用方法 arg
            .arg("--no-input-default-bindings") // 调用方法 arg
            .arg("--keep-open=yes") // 调用方法 arg
            // 动态壁纸不是「正在观看的视频」：不要阻止系统息屏 / 休眠。
            .arg("--stop-screensaver=no") // 调用方法 arg
            .arg("--really-quiet") // 调用方法 arg
            .arg("--vo=gpu") // 调用方法 arg
            .arg("--hwdec=auto-safe") // 调用方法 arg
            .arg(video) // 调用方法 arg
            .spawn() // 调用方法 spawn
            .map_err(|e| format!("启动 mpv 失败：{e}")) // 错误处理与转换
    } // 结束代码块

    pub fn set_live_wallpaper(video: &Path) -> Result<(), String> { // 定义公开函数 set_live_wallpaper
        if !video.is_file() { // 条件判断
            return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
        } // 结束代码块
        let mpv = super::find_mpv_local().ok_or_else(|| super::mpv_install_hint().to_string())?; // 绑定变量 mpv
        stop()?; // 调用 stop
        let (display, window) = unsafe { create_host_window() }?; // 解构绑定变量
        let child = match spawn_mpv(&mpv, window, video) { // 绑定变量 child
            Ok(c) => c, // 返回成功结果
            Err(e) => { // 返回错误结果
                unsafe { // 不安全代码块
                    XDestroyWindow(display, window); // 调用 XDestroyWindow
                    XCloseDisplay(display); // 调用 XCloseDisplay
                } // 结束代码块
                return Err(e); // 返回结果
            } // 结束代码块
        }; // 结束代码块
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
        *guard = Some(Host { // 赋值 *guard
            display: display as usize, // 字段/参数 display
            window, // 传入或列举 window
            child, // 传入或列举 child
            video: video.to_path_buf(), // 字段/参数 video
        }); // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn mpv_available() -> bool { // 定义公开函数 mpv_available
        super::find_mpv_local().is_some() // 字段/参数 super
    } // 结束代码块

    pub fn ensure_mpv() -> Result<PathBuf, String> { // 定义公开函数 ensure_mpv
        super::ensure_mpv_shared() // 字段/参数 super
    } // 结束代码块

    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> { // 定义公开函数 poster_frame
        super::poster_frame_shared(video, out) // 字段/参数 super
    } // 结束代码块
} // 结束代码块

/// macOS 动态壁纸宿主：用 Cocoa 建一个位于桌面层（`kCGDesktopWindowLevel`）的无边框
/// `NSWindow`，把 mpv 渲染进其 `contentView`。
#[cfg(target_os = "macos")] // 条件编译属性
mod macos { // 声明子模块 macos
    use objc::runtime::Object; // 引入模块 objc::runtime::Object
    use objc::{class, msg_send, sel, sel_impl}; // 引入模块 objc::
    use std::path::{Path, PathBuf}; // 引入模块 std::path::
    use std::process::{Child, Command}; // 引入模块 std::process::
    use std::sync::Mutex; // 引入模块 std::sync::Mutex

    /// 当前宿主：NSWindow + 其 contentView（NSView）+ mpv 子进程。指针存整数以规避 Send。
    struct Host { // 定义结构体 Host
        window: usize, // 字段/参数 window
        view: usize, // 字段/参数 view
        child: Child, // 字段/参数 child
        video: PathBuf, // 字段/参数 video
    } // 结束代码块

    static HOST: Mutex<Option<Host>> = Mutex::new(None); // 定义静态变量 HOST

    #[repr(C)] // 指定内存布局方式
    #[derive(Clone, Copy)] // 派生常用特征实现
    struct NSPoint { // 定义结构体 NSPoint
        x: f64, // 字段/参数 x
        y: f64, // 字段/参数 y
    } // 结束代码块
    #[repr(C)] // 指定内存布局方式
    #[derive(Clone, Copy)] // 派生常用特征实现
    struct NSSize { // 定义结构体 NSSize
        width: f64, // 字段/参数 width
        height: f64, // 字段/参数 height
    } // 结束代码块
    #[repr(C)] // 指定内存布局方式
    #[derive(Clone, Copy)] // 派生常用特征实现
    struct NSRect { // 定义结构体 NSRect
        origin: NSPoint, // 字段/参数 origin
        size: NSSize, // 字段/参数 size
    } // 结束代码块

    #[link(name = "CoreGraphics", kind = "framework")] // 编译属性配置
    extern "C" { // 执行语句
        /// `kCGDesktopWindowLevelKey` = 2。（中文说明：窗口）
        fn CGWindowLevelForKey(key: i32) -> i32; // 定义函数 CGWindowLevelForKey
    } // 结束代码块

    pub fn supported() -> bool { // 定义公开函数 supported
        true // 布尔常量值
    } // 结束代码块

    pub fn active_video() -> Option<PathBuf> { // 定义公开函数 active_video
        let mut guard = HOST.lock().ok()?; // 声明可变变量 guard
        if let Some(h) = guard.as_mut() { // 模式匹配条件分支
            match h.child.try_wait() { // 模式匹配分支
                Ok(Some(_)) => { // 返回成功结果
                    unsafe { destroy_window(h.window as *mut Object) }; // 不安全代码块
                    *guard = None; // 赋值 *guard
                } // 结束代码块
                _ => return Some(h.video.clone()), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        None // 空选项值
    } // 结束代码块

    pub fn stop() -> Result<(), String> { // 定义公开函数 stop
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
        if let Some(mut h) = guard.take() { // 模式匹配条件分支
            let _ = h.child.kill(); // 绑定变量 _
            let _ = h.child.wait(); // 绑定变量 _
            unsafe { destroy_window(h.window as *mut Object) }; // 不安全代码块
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    unsafe fn destroy_window(window: *mut Object) { // 定义函数 destroy_window
        if !window.is_null() { // 条件判断
            let _: () = msg_send![window, orderOut: std::ptr::null::<Object>()]; // 绑定变量 _
            let _: () = msg_send![window, close]; // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    unsafe fn create_host_window() -> Result<(*mut Object, *mut Object), String> { // 定义函数 create_host_window
        // 确保 AppKit 已初始化（eframe 运行时已创建 NSApplication）。
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication]; // 绑定变量 app
        if app.is_null() { // 条件判断
            return Err("无法获取 NSApplication".to_string()); // 返回结果
        } // 结束代码块
        let screen: *mut Object = msg_send![class!(NSScreen), mainScreen]; // 绑定变量 screen
        if screen.is_null() { // 条件判断
            return Err("无法获取 NSScreen".to_string()); // 返回结果
        } // 结束代码块
        let frame: NSRect = msg_send![screen, frame]; // 绑定变量 frame
        let allocated: *mut Object = msg_send![class!(NSWindow), alloc]; // 绑定变量 allocated
        let window: *mut Object = msg_send![ // 绑定变量 window
            allocated, // 传入或列举 allocated
            initWithContentRect: frame // 执行语句
            styleMask: 0usize // 执行语句
            backing: 2usize // 字段/参数 backing
            defer: false // 字段/参数 defer
        ]; // 执行语句
        if window.is_null() { // 条件判断
            return Err("创建 NSWindow 失败".to_string()); // 返回结果
        } // 结束代码块
        // 放到桌面层、固定不随空间切换、忽略鼠标事件。
        let level = CGWindowLevelForKey(2) as isize; // 绑定变量 level
        let _: () = msg_send![window, setLevel: level]; // 绑定变量 _
        let behavior: usize = 1 | 16; // CanJoinAllSpaces | Stationary（绑定变量 behavior）
        let _: () = msg_send![window, setCollectionBehavior: behavior]; // 绑定变量 _
        let _: () = msg_send![window, setIgnoresMouseEvents: true]; // 绑定变量 _
        let _: () = msg_send![window, setReleasedWhenClosed: false]; // 绑定变量 _
        let _: () = msg_send![window, setHasShadow: false]; // 绑定变量 _
        let _: () = msg_send![window, orderFrontRegardless]; // 绑定变量 _
        let view: *mut Object = msg_send![window, contentView]; // 绑定变量 view
        Ok((window, view)) // 返回成功结果
    } // 结束代码块

    fn spawn_mpv(mpv: &Path, view: *mut Object, video: &Path) -> Result<Child, String> { // 定义函数 spawn_mpv
        Command::new(mpv) // 执行语句
            .arg(format!("--wid={}", view as usize)) // 调用方法 arg
            .arg("--loop-file=inf") // 调用方法 arg
            .arg("--no-audio") // 调用方法 arg
            .arg("--no-osc") // 调用方法 arg
            .arg("--no-input-default-bindings") // 调用方法 arg
            .arg("--keep-open=yes") // 调用方法 arg
            // 动态壁纸不是「正在观看的视频」：不要阻止系统息屏 / 休眠。
            .arg("--stop-screensaver=no") // 调用方法 arg
            .arg("--really-quiet") // 调用方法 arg
            .arg("--vo=gpu") // 调用方法 arg
            .arg("--hwdec=auto-safe") // 调用方法 arg
            .arg(video) // 调用方法 arg
            .spawn() // 调用方法 spawn
            .map_err(|e| format!("启动 mpv 失败：{e}")) // 错误处理与转换
    } // 结束代码块

    pub fn set_live_wallpaper(video: &Path) -> Result<(), String> { // 定义公开函数 set_live_wallpaper
        if !video.is_file() { // 条件判断
            return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
        } // 结束代码块
        let mpv = super::find_mpv_local().ok_or_else(|| super::mpv_install_hint().to_string())?; // 绑定变量 mpv
        stop()?; // 调用 stop
        let (window, view) = unsafe { create_host_window() }?; // 解构绑定变量
        let child = match spawn_mpv(&mpv, view, video) { // 绑定变量 child
            Ok(c) => c, // 返回成功结果
            Err(e) => { // 返回错误结果
                unsafe { destroy_window(window) }; // 不安全代码块
                return Err(e); // 返回结果
            } // 结束代码块
        }; // 结束代码块
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
        *guard = Some(Host { // 赋值 *guard
            window: window as usize, // 字段/参数 window
            view: view as usize, // 字段/参数 view
            child, // 传入或列举 child
            video: video.to_path_buf(), // 字段/参数 video
        }); // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn mpv_available() -> bool { // 定义公开函数 mpv_available
        super::find_mpv_local().is_some() // 字段/参数 super
    } // 结束代码块

    pub fn ensure_mpv() -> Result<PathBuf, String> { // 定义公开函数 ensure_mpv
        super::ensure_mpv_shared() // 字段/参数 super
    } // 结束代码块

    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> { // 定义公开函数 poster_frame
        super::poster_frame_shared(video, out) // 字段/参数 super
    } // 结束代码块
} // 结束代码块

/// Android 走系统动态壁纸通道；这里的宿主 API 仅用于让上层逻辑不依赖 mpv。
#[cfg(target_os = "android")] // 条件编译属性
mod android_imp { // 声明子模块 android_imp
    use std::path::{Path, PathBuf}; // 引入模块 std::path::

    pub fn supported() -> bool { // 定义公开函数 supported
        true // 布尔常量值
    } // 结束代码块
    pub fn set_live_wallpaper(_video: &Path) -> Result<(), String> { // 定义公开函数 set_live_wallpaper
        // Android 的动态壁纸经系统壁纸服务（`VideoWallpaperService`）设置，
        // 由 `android_jni::set_dynamic_wallpaper` 发起，不会走到这里。
        Err("Android 动态壁纸由系统壁纸服务处理".to_string()) // 返回错误结果
    } // 结束代码块
    pub fn stop() -> Result<(), String> { // 定义公开函数 stop
        Ok(()) // 返回成功结果
    } // 结束代码块
    pub fn active_video() -> Option<PathBuf> { // 定义公开函数 active_video
        None // 空选项值
    } // 结束代码块
    pub fn mpv_available() -> bool { // 定义公开函数 mpv_available
        true // 布尔常量值
    } // 结束代码块
    pub fn ensure_mpv() -> Result<PathBuf, String> { // 定义公开函数 ensure_mpv
        Ok(PathBuf::new()) // 返回成功结果
    } // 结束代码块
    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> { // 定义公开函数 poster_frame
        // 系统 `MediaMetadataRetriever` 截帧（无需 mpv），用于锁屏海报 / 缩略图。
        wp_domain::android_bridge::extract_video_poster(video, out) // 字段/参数 wp_domain
    } // 结束代码块
} // 结束代码块

#[cfg(target_os = "android")] // 条件编译属性
pub use android_imp::{ // 引入模块 android_imp::
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported, // 执行语句
}; // 结束代码块

/// 其他平台：不支持桌面动态壁纸宿主。
#[cfg(not(any( // 条件编译属性
    windows, // 传入或列举 windows
    target_os = "macos", // 赋值 target_os
    all(unix, not(target_os = "macos")), // 赋值 all(unix, not(target_os
    target_os = "android" // 赋值 target_os
)))] // 执行语句
mod unsupported { // 声明子模块 unsupported
    use std::path::{Path, PathBuf}; // 引入模块 std::path::

    pub fn supported() -> bool { // 定义公开函数 supported
        false // 布尔常量值
    } // 结束代码块
    pub fn set_live_wallpaper(_video: &Path) -> Result<(), String> { // 定义公开函数 set_live_wallpaper
        Err("当前平台暂不支持动态壁纸".to_string()) // 返回错误结果
    } // 结束代码块
    pub fn stop() -> Result<(), String> { // 定义公开函数 stop
        Ok(()) // 返回成功结果
    } // 结束代码块
    pub fn active_video() -> Option<PathBuf> { // 定义公开函数 active_video
        None // 空选项值
    } // 结束代码块
    pub fn mpv_available() -> bool { // 定义公开函数 mpv_available
        false // 布尔常量值
    } // 结束代码块
    pub fn ensure_mpv() -> Result<PathBuf, String> { // 定义公开函数 ensure_mpv
        Err("当前平台暂不支持桌面动态壁纸".to_string()) // 返回错误结果
    } // 结束代码块
    pub fn poster_frame(_video: &Path, _out: &Path) -> Result<(), String> { // 定义公开函数 poster_frame
        Err("当前平台暂不支持视频截帧".to_string()) // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
mod imp { // 声明子模块 imp
    use std::ffi::c_void; // 引入模块 std::ffi::c_void
    use std::path::{Path, PathBuf}; // 引入模块 std::path::
    use std::process::{Child, Command}; // 引入模块 std::process::
    use std::sync::{Mutex, OnceLock}; // 引入模块 std::sync::

    type Hwnd = isize; // 定义类型别名 Hwnd

    /// 当前宿主：桌面层窗口 + 播放它的 mpv 子进程 + IPC 管道名。
    struct Host { // 定义结构体 Host
        window: Hwnd, // 字段/参数 window
        child: Child, // 字段/参数 child
        video: PathBuf, // 字段/参数 video
        ipc_pipe: String, // 字段/参数 ipc_pipe
    } // 结束代码块

    #[derive(Clone, Copy)] // 派生常用特征实现
    struct WindowsLiveOpts { // 定义结构体 WindowsLiveOpts
        backend: wp_domain::config::LiveBackend, // 字段/参数 backend
        gpu: wp_domain::config::LiveGpuMode, // 字段/参数 gpu
        pause_on_occluded: bool, // 字段/参数 pause_on_occluded
    } // 结束代码块

    impl Default for WindowsLiveOpts { // 实现方法或特征
        fn default() -> Self { // 定义函数 default
            Self { // 构造或分支 Self
                backend: wp_domain::config::LiveBackend::default(), // 字段/参数 backend
                gpu: wp_domain::config::LiveGpuMode::default(), // 字段/参数 gpu
                pause_on_occluded: true, // 字段/参数 pause_on_occluded
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    static HOST: Mutex<Option<Host>> = Mutex::new(None); // 定义静态变量 HOST
    static STUCK_MPV: Mutex<super::StuckProcessTracker<Child>> = // 定义静态变量 STUCK_MPV
        Mutex::new(super::StuckProcessTracker::new()); // 执行语句
    static LIVE_OPTS: Mutex<WindowsLiveOpts> = Mutex::new(WindowsLiveOpts { // 定义静态变量 LIVE_OPTS
        backend: wp_domain::config::LiveBackend::MediaFoundation, // 字段/参数 backend
        gpu: wp_domain::config::LiveGpuMode::HighPerformance, // 字段/参数 gpu
        pause_on_occluded: true, // 字段/参数 pause_on_occluded
    }); // 结束代码块

    pub fn set_windows_options( // 定义公开函数 set_windows_options
        backend: wp_domain::config::LiveBackend, // 字段/参数 backend
        gpu: wp_domain::config::LiveGpuMode, // 字段/参数 gpu
        pause_on_occluded: bool, // 字段/参数 pause_on_occluded
    ) { // 执行语句
        if let Ok(mut opts) = LIVE_OPTS.lock() { // 模式匹配条件分支
            opts.backend = backend; // 赋值 opts.backend
            opts.gpu = gpu; // 赋值 opts.gpu
            opts.pause_on_occluded = pause_on_occluded; // 赋值 opts.pause_on_occluded
        } // 结束代码块
        crate::wallpaper::mf_live::update_runtime_options(pause_on_occluded); // 字段/参数 crate
    } // 结束代码块

    fn windows_options() -> WindowsLiveOpts { // 定义函数 windows_options
        LIVE_OPTS.lock().map(|g| *g).unwrap_or_default() // 执行语句
    } // 结束代码块

    pub(super) fn backend_probe_report() -> String { // 定义公开函数 backend_probe_report
        let opts = windows_options(); // 绑定变量 opts
        let mut s = format!( // 声明可变变量 s
            "动态壁纸后端: {:?}（显卡偏好={:?}，遮挡暂停={}）\n", // 执行语句
            opts.backend, opts.gpu, opts.pause_on_occluded // 执行语句
        ); // 执行语句
        if let Some(info) = crate::wallpaper::mf_live::runtime_info() { // 模式匹配条件分支
            s.push_str(&format!( // 执行语句
                "MF 运行状态 : gpu={:?}, adapter={}, format={}, paused={}\n", // 执行语句
                info.gpu_mode, info.adapter_name, info.pixel_format, info.paused_by_occlusion // 执行语句
            )); // 执行语句
        } // 结束代码块
        if let Ok(mut stuck) = STUCK_MPV.lock() { // 模式匹配条件分支
            let pids = stuck.active_pids(); // 绑定变量 pids
            if !pids.is_empty() { // 条件判断
                let list = pids // 绑定变量 list
                    .iter() // 调用方法 iter
                    .map(u32::to_string) // 映射转换值
                    .collect::<Vec<_>>() // 收集为集合
                    .join(", "); // 调用方法 join
                s.push_str(&format!("卡死 mpv    : PID {list}\n")); // 执行语句
            } // 结束代码块
        } // 结束代码块
        s // 执行语句
    } // 结束代码块

    const SM_CXVIRTUALSCREEN: i32 = 78; // 定义常量 SM_CXVIRTUALSCREEN
    const SM_CYVIRTUALSCREEN: i32 = 79; // 定义常量 SM_CYVIRTUALSCREEN

    const WS_CHILD: u32 = 0x4000_0000; // 定义常量 WS_CHILD
    const WS_VISIBLE: u32 = 0x1000_0000; // 定义常量 WS_VISIBLE
    const WS_EX_NOACTIVATE: u32 = 0x0800_0000; // 定义常量 WS_EX_NOACTIVATE
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080; // 定义常量 WS_EX_TOOLWINDOW
    const SWP_NOZORDER: u32 = 0x0004; // 定义常量 SWP_NOZORDER
    const SWP_NOACTIVATE: u32 = 0x0010; // 定义常量 SWP_NOACTIVATE
    const WM_CLOSE: u32 = 0x0010; // 定义常量 WM_CLOSE
    const HWND_BOTTOM: isize = 1; // 定义常量 HWND_BOTTOM
    /// 目标线程若「未响应」立即返回，别把调用线程（动态壁纸宿主线程）拖住。
    const SMTO_ABORTIFHUNG: u32 = 0x0002; // 定义常量 SMTO_ABORTIFHUNG
    const WM_SPAWN_WORKER: u32 = 0x052C; // 定义常量 WM_SPAWN_WORKER
    const CREATE_NO_WINDOW: u32 = 0x0800_0000; // 定义常量 CREATE_NO_WINDOW

    const CLASS_NAME: &str = "WallpaperRsLiveHost"; // 定义常量 CLASS_NAME

    pub fn supported() -> bool { // 定义公开函数 supported
        true // 布尔常量值
    } // 结束代码块

    /// 当前正在播放的动态壁纸（优先检查 Media Foundation 后端，再检查 mpv）。
    pub fn active_video() -> Option<PathBuf> { // 定义公开函数 active_video
        if let Some(v) = crate::wallpaper::mf_live::active_video() { // 模式匹配条件分支
            return Some(v); // 返回结果
        } // 结束代码块
        mpv_active_video() // 调用 mpv_active_video
    } // 结束代码块

    fn mpv_active_video() -> Option<PathBuf> { // 定义函数 mpv_active_video
        let mut guard = HOST.lock().ok()?; // 声明可变变量 guard
        if let Some(h) = guard.as_mut() { // 模式匹配条件分支
            match h.child.try_wait() { // 模式匹配分支
                Ok(Some(_)) => { // 返回成功结果
                    unsafe { destroy_window(h.window) }; // 不安全代码块
                    *guard = None; // 赋值 *guard
                } // 结束代码块
                _ => return Some(h.video.clone()), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        None // 空选项值
    } // 结束代码块

    fn mpv_ipc_pipe_name() -> String { // 定义函数 mpv_ipc_pipe_name
        use std::sync::atomic::{AtomicU64, Ordering}; // 引入模块 std::sync::atomic::
        static SEQ: AtomicU64 = AtomicU64::new(1); // 定义静态变量 SEQ
        let seq = SEQ.fetch_add(1, Ordering::Relaxed); // 绑定变量 seq
        format!(r"\\.\pipe\wallpaper-rs-live-{}-{seq}", std::process::id()) // 格式化字符串
    } // 结束代码块

    fn assign_to_kill_on_close_job(child: &Child) { // 定义函数 assign_to_kill_on_close_job
        use std::os::windows::io::AsRawHandle; // 引入模块 std::os::windows::io::AsRawHandle
        use windows_sys::Win32::System::JobObjects::{ // 引入模块 windows_sys::Win32::System::JobObjects::
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, // 构造或分支 AssignProcessToJobObject
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, // 构造或分支 SetInformationJobObject
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, // 构造或分支 JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        }; // 结束代码块
        static JOB: OnceLock<Option<isize>> = OnceLock::new(); // 定义静态变量 JOB
        let job_handle = JOB.get_or_init(|| unsafe { // 绑定变量 job_handle
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null()); // 绑定变量 job
            if job.is_null() { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed(); // 声明可变变量 info
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; // 赋值 info.BasicLimitInform...
            let ok = SetInformationJobObject( // 绑定变量 ok
                job, // 传入或列举 job
                JobObjectExtendedLimitInformation, // 构造或分支 JobObjectExtendedLimitInformation
                &info as *const _ as *const c_void, // 执行语句
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32, // 字段/参数 std
            ); // 执行语句
            if ok == 0 { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            Some(job as isize) // 构造有值选项
        }); // 结束代码块
        if let Some(job) = *job_handle { // 模式匹配条件分支
            unsafe { // 不安全代码块
                let _ = AssignProcessToJobObject(job as _, child.as_raw_handle() as _); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn send_ipc_command( // 定义函数 send_ipc_command
        pipe: &str, // 字段/参数 pipe
        args: &[&str], // 字段/参数 args
        wait_reply: bool, // 字段/参数 wait_reply
        timeout: std::time::Duration, // 字段/参数 timeout
    ) -> Result<(), String> { // 执行语句
        use std::io::{ErrorKind, Read, Write}; // 引入模块 std::io::
        use std::os::windows::io::AsRawHandle; // 引入模块 std::os::windows::io::AsRawHandle
        use std::time::{Duration, Instant}; // 引入模块 std::time::
        use windows_sys::Win32::System::Pipes::PeekNamedPipe; // 引入模块 windows_sys::Win32::System::Pipes::Pe...

        const ERROR_PIPE_BUSY: i32 = 231; // 定义常量 ERROR_PIPE_BUSY

        let pipe = pipe.to_string(); // 绑定变量 pipe
        let payload = super::build_ipc_command(args, 1); // 绑定变量 payload
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        let deadline = Instant::now() + timeout; // 绑定变量 deadline

        std::thread::spawn(move || { // 字段/参数 std
            let result = (|| -> Result<(), String> { // 绑定变量 result
                let mut file = loop { // 声明可变变量 file
                    match std::fs::OpenOptions::new() // 模式匹配分支
                        .read(true) // 调用方法 read
                        .write(true) // 调用方法 write
                        .open(&pipe) // 调用方法 open
                    { // 开始代码块
                        Ok(f) => break f, // 返回成功结果
                        Err(e) // 返回错误结果
                            if Instant::now() < deadline // 条件判断
                                && (e.kind() == ErrorKind::NotFound // 执行语句
                                    || e.raw_os_error() == Some(ERROR_PIPE_BUSY)) => // 匹配分支处理
                        { // 开始代码块
                            std::thread::sleep(Duration::from_millis(25)); // 字段/参数 std
                        } // 结束代码块
                        Err(e) => return Err(format!("连接 mpv IPC 管道失败：{e}")), // 返回错误结果
                    } // 结束代码块
                }; // 结束代码块
                file.write_all(payload.as_bytes()) // 执行语句
                    .and_then(|()| file.flush()) // 映射转换值
                    .map_err(|e| format!("写入 mpv IPC 命令失败：{e}"))?; // 错误处理与转换
                if !wait_reply { // 条件判断
                    return Ok(()); // 返回结果
                } // 结束代码块
                let mut pending = Vec::new(); // 声明可变变量 pending
                let mut buf = [0u8; 4096]; // 声明可变变量 buf
                while Instant::now() < deadline { // 条件循环
                    let mut available = 0u32; // 声明可变变量 available
                    let ok = unsafe { // 绑定变量 ok
                        PeekNamedPipe( // 调用 PeekNamedPipe
                            file.as_raw_handle() as _, // 执行语句
                            std::ptr::null_mut(), // 字段/参数 std
                            0, // 执行语句
                            std::ptr::null_mut(), // 字段/参数 std
                            &mut available, // 执行语句
                            std::ptr::null_mut(), // 字段/参数 std
                        ) // 结束代码块
                    }; // 结束代码块
                    if ok == 0 { // 条件判断
                        return Err("mpv IPC 管道已断开".to_string()); // 返回结果
                    } // 结束代码块
                    if available == 0 { // 条件判断
                        std::thread::sleep(Duration::from_millis(15)); // 字段/参数 std
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    let want = (available as usize).min(buf.len()); // 绑定变量 want
                    let n = file // 绑定变量 n
                        .read(&mut buf[..want]) // 调用方法 read
                        .map_err(|e| format!("读取 mpv IPC 回复失败：{e}"))?; // 错误处理与转换
                    if n == 0 { // 条件判断
                        return Err("mpv IPC 管道提前结束".to_string()); // 返回结果
                    } // 结束代码块
                    pending.extend_from_slice(&buf[..n]); // 执行语句
                    while let Some(pos) = pending.iter().position(|&b| b == b'\n') { // 模式匹配循环
                        let line_bytes: Vec<u8> = pending.drain(..=pos).collect(); // 绑定变量 line_bytes
                        if let Ok(line) = std::str::from_utf8(&line_bytes) { // 模式匹配条件分支
                            if let Some(reply) = super::parse_ipc_reply(line.trim_end(), 1) { // 模式匹配条件分支
                                return reply; // 返回结果
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                Err("等待 mpv IPC 回复超时".to_string()) // 返回错误结果
            })(); // 执行语句
            let _ = tx.send(result); // 绑定变量 _
        }); // 结束代码块

        while Instant::now() < deadline { // 条件循环
            wp_infra_platform::platform::power::pump_thread_messages(); // 字段/参数 wp_infra_platform
            match rx.try_recv() { // 模式匹配分支
                Ok(res) => return res, // 返回成功结果
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    return Err("mpv IPC 通信线程意外退出".to_string()); // 返回结果
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Empty) => { // 返回错误结果
                    std::thread::sleep(Duration::from_millis(20)); // 字段/参数 std
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        Err("mpv IPC 操作超时".to_string()) // 返回错误结果
    } // 结束代码块

    fn wait_child_pumping(child: &mut Child, timeout: std::time::Duration) -> bool { // 定义函数 wait_child_pumping
        let deadline = std::time::Instant::now() + timeout; // 绑定变量 deadline
        while std::time::Instant::now() < deadline { // 条件循环
            wp_infra_platform::platform::power::pump_thread_messages(); // 字段/参数 wp_infra_platform
            match child.try_wait() { // 模式匹配分支
                Ok(Some(_)) | Err(_) => return true, // 返回成功结果
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(25)), // 返回成功结果
            } // 结束代码块
        } // 结束代码块
        !matches!(child.try_wait(), Ok(None)) // 执行语句
    } // 结束代码块

    fn shutdown_host(mut h: Host) { // 定义函数 shutdown_host
        use std::time::Duration; // 引入模块 std::time::Duration
        let pid = h.child.id(); // 绑定变量 pid
        // 先在宿主窗口仍存活时通过 IPC 发送 `quit`，让 mpv 正常释放 DXGI / GPU 资源；
        // 直接强杀或提前销毁父窗口容易触发显卡驱动退出锁死。
        if matches!(h.child.try_wait(), Ok(None)) { // 条件判断
            let _ = send_ipc_command(&h.ipc_pipe, &["quit"], false, Duration::from_millis(400)); // 绑定变量 _
            let _ = wait_child_pumping(&mut h.child, Duration::from_millis(1800)); // 绑定变量 _
        } // 结束代码块
        if matches!(h.child.try_wait(), Ok(None)) { // 条件判断
            wp_domain::diag::note(&format!( // 字段/参数 wp_domain
                "mpv.exe（PID {pid}）未在限时内响应 IPC quit，尝试强制结束" // 执行语句
            )); // 执行语句
            let _ = h.child.kill(); // 绑定变量 _
            let _ = wait_child_pumping(&mut h.child, Duration::from_secs(2)); // 绑定变量 _
        } // 结束代码块
        unsafe { destroy_window(h.window) }; // 不安全代码块
        if matches!(h.child.try_wait(), Ok(None)) { // 条件判断
            wp_domain::diag::note(&format!( // 字段/参数 wp_domain
                "警告：mpv.exe（PID {pid}）强制结束后仍未退出（疑似卡在显卡驱动/内核态）" // 执行语句
            )); // 执行语句
            if let Ok(mut stuck) = STUCK_MPV.lock() { // 模式匹配条件分支
                stuck.record(h.child); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn stop_mpv() -> Result<(), String> { // 定义函数 stop_mpv
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
        let host = guard.take(); // 绑定变量 host
        drop(guard); // 调用 drop
        if let Some(h) = host { // 模式匹配条件分支
            shutdown_host(h); // 调用 shutdown_host
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 停止动态壁纸：同时停掉 Media Foundation 后端与 mpv 宿主。
    pub fn stop() -> Result<(), String> { // 定义公开函数 stop
        let r1 = crate::wallpaper::mf_live::stop(); // 绑定变量 r1
        let r2 = stop_mpv(); // 绑定变量 r2
        r1.and(r2) // 执行语句
    } // 结束代码块

    /// 设为动态壁纸：默认先尝试 Windows 原生 Media Foundation + DirectComposition，
    /// 失败且本机有 mpv 时自动回退 mpv。回退期间保留存活的 mpv 宿主以便通过 IPC 复用。
    pub fn set_live_wallpaper(video: &Path) -> Result<(), String> { // 定义公开函数 set_live_wallpaper
        if !video.is_file() { // 条件判断
            return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
        } // 结束代码块
        let opts = windows_options(); // 绑定变量 opts
        if opts.backend == wp_domain::config::LiveBackend::MediaFoundation { // 条件判断
            match crate::wallpaper::mf_live::set_live_wallpaper( // 模式匹配分支
                video, // 传入或列举 video
                opts.gpu, // 执行语句
                opts.pause_on_occluded, // 执行语句
            ) { // 执行语句
                Ok(()) => { // 返回成功结果
                    let _ = stop_mpv(); // 绑定变量 _
                    return Ok(()); // 返回结果
                } // 结束代码块
                Err(e) => { // 返回错误结果
                    wp_domain::diag::note(&format!( // 字段/参数 wp_domain
                        "Media Foundation 动态壁纸失败，准备尝试 mpv 回退：{e}" // 执行语句
                    )); // 执行语句
                    if find_mpv().is_none() { // 条件判断
                        return Err(format!("Media Foundation 动态壁纸失败：{e}")); // 返回结果
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } else { // 否则分支
            let _ = crate::wallpaper::mf_live::stop(); // 绑定变量 _
        } // 结束代码块
        set_live_wallpaper_mpv(video) // 调用 set_live_wallpaper_mpv
    } // 结束代码块

    fn set_live_wallpaper_mpv(video: &Path) -> Result<(), String> { // 定义函数 set_live_wallpaper_mpv
        let existing = { // 绑定变量 existing
            let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
            guard.take() // 执行语句
        }; // 结束代码块
        if let Some(mut h) = existing { // 模式匹配条件分支
            let alive = matches!(h.child.try_wait(), Ok(None)); // 绑定变量 alive
            let win_ok = unsafe { IsWindow(h.window) != 0 }; // 绑定变量 win_ok
            if alive && win_ok { // 条件判断
                unsafe { sync_mpv_host_size(h.window) }; // 不安全代码块
                let video_str = video.to_string_lossy(); // 绑定变量 video_str
                match send_ipc_command( // 模式匹配分支
                    &h.ipc_pipe, // 执行语句
                    &["loadfile", &video_str, "replace"], // 执行语句
                    true, // 布尔常量值
                    std::time::Duration::from_secs(2), // 字段/参数 std
                ) { // 执行语句
                    Ok(()) => { // 返回成功结果
                        h.video = video.to_path_buf(); // 赋值 h.video
                        let mut guard = // 声明可变变量 guard
                            HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 错误向上传播
                        *guard = Some(h); // 赋值 *guard
                        return Ok(()); // 返回结果
                    } // 结束代码块
                    Err(e) => { // 返回错误结果
                        wp_domain::diag::note(&format!( // 字段/参数 wp_domain
                            "复用 mpv（PID {}）切换视频失败，将重建宿主：{e}", // 执行语句
                            h.child.id() // 执行语句
                        )); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            shutdown_host(h); // 调用 shutdown_host
        } // 结束代码块

        if let Ok(mut stuck) = STUCK_MPV.lock() { // 模式匹配条件分支
            if let Err(msg) = stuck.check_can_spawn() { // 模式匹配条件分支
                wp_domain::diag::note(&msg); // 字段/参数 wp_domain
                return Err(msg); // 返回结果
            } // 结束代码块
        } // 结束代码块

        let mpv = find_mpv().ok_or_else(|| { // 绑定变量 mpv
            "未找到 mpv 播放器：请安装 mpv，或用环境变量 WALLPAPER_MPV 指定 mpv.exe 路径" // 执行语句
                .to_string() // 类型/字符串转换
        })?; // 错误向上传播
        let window = unsafe { create_host_window() }?; // 绑定变量 window
        let ipc_pipe = mpv_ipc_pipe_name(); // 绑定变量 ipc_pipe
        let child = match spawn_mpv(&mpv, window, video, &ipc_pipe) { // 绑定变量 child
            Ok(c) => c, // 返回成功结果
            Err(e) => { // 返回错误结果
                unsafe { destroy_window(window) }; // 不安全代码块
                return Err(e); // 返回结果
            } // 结束代码块
        }; // 结束代码块
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?; // 声明可变变量 guard
        *guard = Some(Host { // 赋值 *guard
            window, // 传入或列举 window
            child, // 传入或列举 child
            video: video.to_path_buf(), // 字段/参数 video
            ipc_pipe, // 传入或列举 ipc_pipe
        }); // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 从视频中截取一帧作为静态海报图（PNG），用于「动态壁纸锁屏」。
    ///
    /// 用 mpv 抽取：`mpv --no-config --no-audio --o=<out> --frames=1 --start=<secs> <video>`。
    /// `--start` 跳过开头可能存在的黑帧；输出格式由 `--o` 的扩展名推断（`.png` → PNG）。
    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> { // 定义公开函数 poster_frame
        if !video.is_file() { // 条件判断
            return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
        } // 结束代码块
        let mpv = find_mpv().ok_or_else(|| { // 绑定变量 mpv
            "未找到 mpv 播放器：请安装 mpv，或用环境变量 WALLPAPER_MPV 指定 mpv.exe 路径" // 执行语句
                .to_string() // 类型/字符串转换
        })?; // 错误向上传播
        if let Some(dir) = out.parent() { // 模式匹配条件分支
            std::fs::create_dir_all(dir).map_err(|e| format!("创建海报目录失败：{e}"))?; // 字段/参数 std
        } // 结束代码块
        let _ = std::fs::remove_file(out); // 绑定变量 _
        use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
        let mut cmd = Command::new(mpv); // 声明可变变量 cmd
        cmd.arg("--no-config") // 执行语句
            .arg("--no-audio") // 调用方法 arg
            .arg("--no-osc") // 调用方法 arg
            .arg("--no-input-default-bindings") // 调用方法 arg
            .arg("--keep-open=no") // 调用方法 arg
            .arg("--idle=no") // 调用方法 arg
            .arg("--hwdec=no") // 调用方法 arg
            .arg(format!("--o={}", out.display())) // 调用方法 arg
            .arg("--frames=1") // 调用方法 arg
            .arg("--start=1.0") // 调用方法 arg
            .arg(video); // 调用方法 arg
        cmd.creation_flags(CREATE_NO_WINDOW); // 执行语句
        let mut child = cmd.spawn().map_err(|e| format!("启动 mpv 失败：{e}"))?; // 声明可变变量 child
        // 部分 mpv 版本/文件在写完首帧后不会自行退出（会一直挂着），因此不能无限
        // `wait()`：改为轮询输出文件，出现且大小稳定即视为成功，随后结束 mpv；另有
        // 总超时兜底，保证永不卡死。
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20); // 绑定变量 deadline
        let mut last_len = 0u64; // 声明可变变量 last_len
        let mut stable = 0u32; // 声明可变变量 stable
        loop { // 持续循环
            if let Ok(meta) = std::fs::metadata(out) { // 模式匹配条件分支
                let len = meta.len(); // 绑定变量 len
                stable = if len > 0 && len == last_len { // 赋值 stable
                    stable + 1 // 执行语句
                } else { // 否则分支
                    0 // 执行语句
                }; // 结束代码块
                last_len = len; // 赋值 last_len
                if stable >= 3 { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
            if let Ok(Some(_)) = child.try_wait() { // 模式匹配条件分支
                break; // 跳出循环
            } // 结束代码块
            if std::time::Instant::now() >= deadline { // 条件判断
                break; // 跳出循环
            } // 结束代码块
            std::thread::sleep(std::time::Duration::from_millis(200)); // 字段/参数 std
        } // 结束代码块
        let _ = child.kill(); // 绑定变量 _
        let wait_deadline = std::time::Instant::now() + std::time::Duration::from_secs(3); // 绑定变量 wait_deadline
        while std::time::Instant::now() < wait_deadline { // 条件循环
            match child.try_wait() { // 模式匹配分支
                Ok(Some(_)) | Err(_) => break, // 返回成功结果
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)), // 返回成功结果
            } // 结束代码块
        } // 结束代码块
        if out.is_file() { // 条件判断
            Ok(()) // 返回成功结果
        } else { // 否则分支
            Err("截取视频帧失败（mpv 未在限时内输出图片）".to_string()) // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    /// 在桌面层创建铺满虚拟桌面的无边框子窗口。
    ///
    /// 依次尝试候选父窗口：经典 `WorkerW` 图标层 → `Progman` 桌面窗口，用第一个
    /// 创建成功的。部分系统（如 Win11 24H2，桌面图标直接由 `Progman` 承载）不允许
    /// 跨进程把子窗口挂到 `WorkerW`（返回「拒绝访问」），但 `Progman` 可以，因此
    /// 不能写死为 `WorkerW`。创建成功后把窗口压到同级最底部——位于桌面图标之下，
    /// 只在壁纸上显示，不遮挡图标。
    unsafe fn create_host_window() -> Result<Hwnd, String> { // 定义函数 create_host_window
        create_host_window_ex(0) // 调用 create_host_window_ex
    } // 结束代码块

    pub unsafe fn create_host_window_ex(extra_ex_style: u32) -> Result<Hwnd, String> { // 定义公开函数 create_host_window_ex
        spawn_worker(); // 调用 spawn_worker
        let inst = GetModuleHandleW(std::ptr::null()); // 绑定变量 inst
        ensure_class(inst); // 调用 ensure_class
        let class = to_wide(CLASS_NAME); // 绑定变量 class
        let mut parents: Vec<Hwnd> = Vec::new(); // 声明可变变量 parents
        if let Some(wk) = classic_workerw() { // 模式匹配条件分支
            parents.push(wk); // 执行语句
        } // 结束代码块
        let progman = progman_window(); // 绑定变量 progman
        if progman != 0 { // 条件判断
            parents.push(progman); // 执行语句
        } // 结束代码块
        let mut last = std::io::Error::from_raw_os_error(0); // 声明可变变量 last
        for parent in parents { // 遍历循环
            // A child window is clipped to its parent's client area. Using the（中文说明：客户端、窗口）
            // virtual-screen metrics here left the right/bottom cut off when the（中文说明：屏幕）
            // desktop parent did not start at (0, 0) or had a different client（中文说明：启动、客户端）
            // size (mixed-DPI / multi-monitor layouts).（中文说明）
            let (w, h) = parent_client_size(parent); // 解构绑定变量
            let hwnd = CreateWindowExW( // 绑定变量 hwnd
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | extra_ex_style, // 执行语句
                class.as_ptr(), // 执行语句
                class.as_ptr(), // 执行语句
                WS_CHILD | WS_VISIBLE, // 执行语句
                0, // 执行语句
                0, // 执行语句
                w, // 传入或列举 w
                h, // 传入或列举 h
                parent, // 传入或列举 parent
                0, // 执行语句
                inst, // 传入或列举 inst
                std::ptr::null_mut(), // 字段/参数 std
            ); // 执行语句
            if hwnd != 0 { // 条件判断
                // 关键：把宿主窗口插到「桌面图标层」的正下方——位于壁纸之上、图标之下。
                // 不能直接压到同级最底部（HWND_BOTTOM）：Win11 上桌面壁纸由 Progman
                // 的同级 WorkerW 绘制，压到底部会被壁纸盖住——mpv 明明在跑、桌面却看不到
                // 动态壁纸（即「轮播动态壁纸不生效 / 原视频不可用」）。经典方案里父窗口
                // 本身就是图标后的 WorkerW，找不到 SHELLDLL_DefView，退回底部即可。
                let icons = FindWindowExW( // 绑定变量 icons
                    parent, // 传入或列举 parent
                    0, // 执行语句
                    to_wide("SHELLDLL_DefView").as_ptr(), // 调用 to_wide
                    std::ptr::null(), // 字段/参数 std
                ); // 执行语句
                let insert_after = if icons != 0 { // 绑定变量 insert_after
                    icons as *mut c_void // 执行语句
                } else { // 否则分支
                    HWND_BOTTOM as *mut c_void // 执行语句
                }; // 结束代码块
                SetWindowPos( // 调用 SetWindowPos
                    hwnd as *mut c_void, // 执行语句
                    insert_after, // 传入或列举 insert_after
                    0, // 执行语句
                    0, // 执行语句
                    w, // 传入或列举 w
                    h, // 传入或列举 h
                    SWP_NOACTIVATE, // 构造或分支 SWP_NOACTIVATE
                ); // 执行语句
                return Ok(hwnd); // 返回结果
            } // 结束代码块
            last = std::io::Error::last_os_error(); // 赋值 last
        } // 结束代码块
        Err(format!("创建动态壁纸窗口失败：{last}")) // 返回错误结果
    } // 结束代码块

    /// Client size of the desktop parent window, in the parent's coordinate（中文说明：客户端、窗口）
    /// space. Falls back to the virtual-screen bounds if the OS returns an empty（中文说明：返回、屏幕）
    /// rectangle (for example while Explorer is restarting).（中文说明）
    unsafe fn parent_client_size(parent: Hwnd) -> (i32, i32) { // 定义函数 parent_client_size
        let mut rect = Rect::default(); // 声明可变变量 rect
        if GetClientRect(parent, &mut rect) != 0 { // 条件判断
            let width = (rect.right - rect.left).max(1); // 绑定变量 width
            let height = (rect.bottom - rect.top).max(1); // 绑定变量 height
            if width > 1 && height > 1 { // 条件判断
                return (width, height); // 返回结果
            } // 结束代码块
        } // 结束代码块
        ( // 开始代码块
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1), // 调用 GetSystemMetrics
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1), // 调用 GetSystemMetrics
        ) // 结束代码块
    } // 结束代码块

    unsafe fn sync_mpv_host_size(hwnd: Hwnd) { // 定义函数 sync_mpv_host_size
        let parent = GetParent(hwnd); // 绑定变量 parent
        if parent == 0 { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let (w, h) = parent_client_size(parent); // 解构绑定变量
        let mut cur = Rect::default(); // 声明可变变量 cur
        if GetClientRect(hwnd, &mut cur) != 0 // 条件判断
            && (cur.right - cur.left) == w // 执行语句
            && (cur.bottom - cur.top) == h // 执行语句
        { // 开始代码块
            return; // 返回结果
        } // 结束代码块
        SetWindowPos( // 调用 SetWindowPos
            hwnd as *mut c_void, // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            0, // 执行语句
            0, // 执行语句
            w, // 传入或列举 w
            h, // 传入或列举 h
            SWP_NOACTIVATE | SWP_NOZORDER, // 执行语句
        ); // 执行语句
    } // 结束代码块

    pub unsafe fn destroy_host_window(hwnd: Hwnd) { // 定义公开函数 destroy_host_window
        destroy_window(hwnd); // 调用 destroy_window
    } // 结束代码块

    unsafe fn destroy_window(hwnd: Hwnd) { // 定义函数 destroy_window
        if hwnd != 0 && IsWindow(hwnd) != 0 && DestroyWindow(hwnd) == 0 { // 条件判断
            // 跨线程销毁（如 `hard_exit`）会失败，改发 WM_CLOSE 给所属线程处理。
            PostMessageW(hwnd, WM_CLOSE, 0, 0); // 调用 PostMessageW
        } // 结束代码块
    } // 结束代码块

    /// 注册窗口类（进程内只注册一次）。
    fn ensure_class(inst: Hwnd) { // 定义函数 ensure_class
        static READY: OnceLock<()> = OnceLock::new(); // 定义静态变量 READY
        READY.get_or_init(|| unsafe { // 执行语句
            let class = to_wide(CLASS_NAME); // 绑定变量 class
            let mut wc: WndClassExW = std::mem::zeroed(); // 声明可变变量 wc
            wc.cb_size = std::mem::size_of::<WndClassExW>() as u32; // 赋值 wc.cb_size
            wc.lpfn_wndproc = Some(wnd_proc); // 赋值 wc.lpfn_wndproc
            wc.h_instance = inst; // 赋值 wc.h_instance
            wc.lpsz_class_name = class.as_ptr(); // 赋值 wc.lpsz_class_name
            RegisterClassExW(&wc); // 调用 RegisterClassExW
        }); // 结束代码块
    } // 结束代码块

    unsafe extern "system" fn wnd_proc( // 定义函数 wnd_proc
        hwnd: Hwnd, // 字段/参数 hwnd
        msg: u32, // 字段/参数 msg
        wparam: usize, // 字段/参数 wparam
        lparam: isize, // 字段/参数 lparam
    ) -> isize { // 执行语句
        DefWindowProcW(hwnd, msg, wparam, lparam) // 调用 DefWindowProcW
    } // 结束代码块

    /// 让 `Progman` 生成/刷新 `WorkerW`（经典桌面图标层的宿主）。
    unsafe fn spawn_worker() { // 定义函数 spawn_worker
        let progman = progman_window(); // 绑定变量 progman
        if progman != 0 { // 条件判断
            let mut res: usize = 0; // 声明可变变量 res
            // 用 SMTO_ABORTIFHUNG + 短超时：Explorer 卡住时立刻返回，不再等满 1 秒
            // （这是「切到动态壁纸瞬间未响应」的旧来源之一）。
            SendMessageTimeoutW( // 调用 SendMessageTimeoutW
                progman, // 传入或列举 progman
                WM_SPAWN_WORKER, // 构造或分支 WM_SPAWN_WORKER
                0, // 执行语句
                0, // 执行语句
                SMTO_ABORTIFHUNG, // 构造或分支 SMTO_ABORTIFHUNG
                300, // 执行语句
                &mut res, // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 经典方案：`SHELLDLL_DefView` 所在窗口「之后」的同级 `WorkerW`（图标层宿主）。
    unsafe fn classic_workerw() -> Option<Hwnd> { // 定义函数 classic_workerw
        let mut found: Hwnd = 0; // 声明可变变量 found
        EnumWindows(Some(enum_proc), &mut found as *mut Hwnd as isize); // 调用 EnumWindows
        (found != 0).then_some(found) // 执行语句
    } // 结束代码块

    /// 桌面窗口 `Progman`：跨进程挂子窗口最兼容的宿主。
    unsafe fn progman_window() -> Hwnd { // 定义函数 progman_window
        FindWindowW(to_wide("Progman").as_ptr(), std::ptr::null()) // 调用 FindWindowW
    } // 结束代码块

    unsafe extern "system" fn enum_proc(top: Hwnd, lparam: isize) -> i32 { // 定义函数 enum_proc
        let out = lparam as *mut Hwnd; // 绑定变量 out
        let defview = FindWindowExW( // 绑定变量 defview
            top, // 传入或列举 top
            0, // 执行语句
            to_wide("SHELLDLL_DefView").as_ptr(), // 调用 to_wide
            std::ptr::null(), // 字段/参数 std
        ); // 执行语句
        if defview != 0 { // 条件判断
            let worker = FindWindowExW(0, top, to_wide("WorkerW").as_ptr(), std::ptr::null()); // 绑定变量 worker
            if worker != 0 { // 条件判断
                *out = worker; // 赋值 *out
                return 0; // 找到即停止枚举
            } // 结束代码块
        } // 结束代码块
        1 // 执行语句
    } // 结束代码块

    /// 查找 mpv：环境变量 → PATH → 常见安装目录。
    fn find_mpv() -> Option<PathBuf> { // 定义函数 find_mpv
        if let Ok(p) = std::env::var("WALLPAPER_MPV") { // 模式匹配条件分支
            let pb = PathBuf::from(p); // 绑定变量 pb
            if pb.is_file() { // 条件判断
                return Some(pb); // 返回结果
            } // 结束代码块
        } // 结束代码块
        // 随程序捆绑的 mpv：`<exe 所在目录>/mpv/mpv.exe` 或同目录的 `mpv.exe`。
        // 便携包把 mpv 放在 exe 旁边的 `mpv/` 子目录，优先于系统 PATH 使用。
        if let Ok(exe) = std::env::current_exe() { // 模式匹配条件分支
            if let Some(dir) = exe.parent() { // 模式匹配条件分支
                let bundled = dir.join("mpv").join("mpv.exe"); // 绑定变量 bundled
                if bundled.is_file() { // 条件判断
                    return Some(bundled); // 返回结果
                } // 结束代码块
                let sibling = dir.join("mpv.exe"); // 绑定变量 sibling
                if sibling.is_file() { // 条件判断
                    return Some(sibling); // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if let Some(p) = which_in_path("mpv.exe") { // 模式匹配条件分支
            return Some(p); // 返回结果
        } // 结束代码块
        let mut cands: Vec<PathBuf> = Vec::new(); // 声明可变变量 cands
        if let Ok(local) = std::env::var("LOCALAPPDATA") { // 模式匹配条件分支
            let local = PathBuf::from(local); // 绑定变量 local
            cands.push(local.join("Programs").join("mpv").join("mpv.exe")); // 执行语句
            cands.push( // 执行语句
                local // 执行语句
                    .join("Microsoft") // 调用方法 join
                    .join("WinGet") // 调用方法 join
                    .join("Links") // 调用方法 join
                    .join("mpv.exe"), // 调用方法 join
            ); // 执行语句
        } // 结束代码块
        if let Ok(profile) = std::env::var("USERPROFILE") { // 模式匹配条件分支
            cands.push( // 执行语句
                PathBuf::from(profile) // 执行语句
                    .join("scoop") // 调用方法 join
                    .join("shims") // 调用方法 join
                    .join("mpv.exe"), // 调用方法 join
            ); // 执行语句
        } // 结束代码块
        cands.push(PathBuf::from(r"C:\Program Files\mpv\mpv.exe")); // 执行语句
        cands.push(PathBuf::from(r"C:\Program Files (x86)\mpv\mpv.exe")); // 执行语句
        cands.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin\mpv.exe")); // 执行语句
        if let Some(p) = cands.into_iter().find(|p| p.is_file()) { // 模式匹配条件分支
            return Some(p); // 返回结果
        } // 结束代码块
        // 按需下载的 mpv 缓存（见 ensure_mpv）：已解压到用户缓存目录时直接使用。
        if let Some(p) = cached_mpv() { // 模式匹配条件分支
            return Some(p); // 返回结果
        } // 结束代码块
        None // 空选项值
    } // 结束代码块

    /// 缓存的 mpv 目录：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime`。
    fn mpv_cache_dir() -> Option<PathBuf> { // 定义函数 mpv_cache_dir
        let base = std::env::var_os("LOCALAPPDATA") // 绑定变量 base
            .map(PathBuf::from) // 映射转换值
            .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))?; // 调用方法 or_else
        Some(base.join("wallpaper-rs").join("mpv-runtime")) // 构造有值选项
    } // 结束代码块

    fn mpv_in(dir: &Path) -> Option<PathBuf> { // 定义函数 mpv_in
        [dir.join("mpv.exe"), dir.join("mpv").join("mpv.exe")] // 执行语句
            .into_iter() // 调用方法 into_iter
            .find(|p| p.is_file()) // 调用方法 find
    } // 结束代码块

    fn current_tag(dir: &Path) -> Option<String> { // 定义函数 current_tag
        let tag = std::fs::read_to_string(dir.join("current.txt")).ok()?; // 绑定变量 tag
        let tag = tag.trim(); // 绑定变量 tag
        (!tag.is_empty() // 执行语句
            && tag.len() <= 32 // 执行语句
            && tag // 执行语句
                .chars() // 调用方法 chars
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))) // 调用方法 all
        .then(|| tag.to_string()) // 调用方法 then
    } // 结束代码块

    fn set_current_tag(dir: &Path, tag: &str) -> Result<(), String> { // 定义函数 set_current_tag
        let part = dir.join("current.txt.part"); // 绑定变量 part
        std::fs::write(&part, tag).map_err(|e| format!("写入 mpv 版本标记失败：{e}"))?; // 字段/参数 std
        if dir.join("current.txt").exists() { // 条件判断
            let _ = std::fs::remove_file(dir.join("current.txt")); // 绑定变量 _
        } // 结束代码块
        std::fs::rename(&part, dir.join("current.txt")) // 字段/参数 std
            .map_err(|e| format!("更新 mpv 版本标记失败：{e}")) // 错误处理与转换
    } // 结束代码块

    /// 之前由 [`ensure_mpv`] 下载并解压好的 mpv（若存在）。
    fn cached_mpv() -> Option<PathBuf> { // 定义函数 cached_mpv
        let dir = mpv_cache_dir()?; // 绑定变量 dir
        if let Some(tag) = current_tag(&dir) { // 模式匹配条件分支
            if let Some(p) = mpv_in(&dir.join(tag)) { // 模式匹配条件分支
                return Some(p); // 返回结果
            } // 结束代码块
        } // 结束代码块
        // 兼容旧版直接解压到缓存根目录的布局。
        mpv_in(&dir) // 调用 mpv_in
    } // 结束代码块

    /// mpv 是否已就绪（本机已安装、PATH 中可用，或已下载到缓存）。
    pub fn mpv_available() -> bool { // 定义公开函数 mpv_available
        find_mpv().is_some() // 调用 find_mpv
    } // 结束代码块

    /// 确保有可用的 mpv：本机已安装则直接返回；否则从多个候选地址（官方直连 + 多个
    /// GitHub 加速镜像，见 [`mpv_download_urls`]）下载便携版并解压到版本化缓存目录
    /// （`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`），不随安装包分发。
    /// 已有缓存时立即返回，并在后台检查最新发行版；新版本下载、校验、解压成功后才
    /// 原子切换 `current.txt`，下次启动使用新版本并清理旧目录。
    ///
    /// **阻塞调用**（含网络下载与解压），应在后台线程中执行。
    pub fn ensure_mpv() -> Result<PathBuf, String> { // 定义公开函数 ensure_mpv
        if let Some(p) = find_mpv() { // 模式匹配条件分支
            // 仅更新「由本应用下载并管理」的缓存。用户已有系统 mpv 时直接复用，
            // 不再为了“检查更新”额外下载一份 30 MB 的副本。
            if cached_mpv().is_some() { // 条件判断
                if let Some(root) = mpv_cache_dir() { // 模式匹配条件分支
                    spawn_cached_update(root); // 调用 spawn_cached_update
                } // 结束代码块
            } // 结束代码块
            return Ok(p); // 返回结果
        } // 结束代码块
        let root = mpv_cache_dir().ok_or_else(|| "无法确定 mpv 缓存目录".to_string())?; // 绑定变量 root
        std::fs::create_dir_all(&root).map_err(|e| format!("创建 mpv 缓存目录失败：{e}"))?; // 字段/参数 std
        let release = resolve_mpv_release(); // 绑定变量 release
        let archive = root.join(format!("mpv-download-{}.7z", std::process::id())); // 绑定变量 archive
        // 先并发探测各地址的响应速度，挑最快的那个下载；其余作为兜底。
        let urls = order_by_speed(mpv_download_urls(&release.url)); // 绑定变量 urls
        download_from_any(&urls, &archive, &release.sha256)?; // 调用 download_from_any
        install_mpv_release(&root, &release.tag, &archive)?; // 调用 install_mpv_release
        let _ = std::fs::remove_file(&archive); // 绑定变量 _
        cached_mpv().ok_or_else(|| "下载完成但未找到 mpv.exe".to_string()) // 调用 cached_mpv
    } // 结束代码块

    struct MpvRelease { // 定义结构体 MpvRelease
        tag: String, // 字段/参数 tag
        url: String, // 字段/参数 url
        /// GitHub Release API 提供的 SHA-256；代理镜像无法篡改这个值。
        sha256: String, // 字段/参数 sha256
    } // 结束代码块

    /// 解析便携 mpv 的最新发行版：优先使用 GitHub API 直连，失败后才并发尝试
    /// 加速代理，全部失败时回退到内置的固定版本和哈希。只接受 x86_64 普通版
    /// `.7z`，排除 `-v3-` 变体以保证老 CPU 兼容。
    fn resolve_mpv_release() -> MpvRelease { // 定义函数 resolve_mpv_release
        const FALLBACK_TAG: &str = "20261111"; // 定义常量 FALLBACK_TAG
        const FALLBACK_SHA256: &str = // 定义常量 FALLBACK_SHA256
            "f259b5fd4b5c395617c948a4fadcdf55bba1c5282fb7c13e88626b3f71072baf"; // 执行语句
        const FALLBACK_URL: &str = "https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261111/mpv-x86_64-20261111-git-bcde6b93cc.7z"; // 定义常量 FALLBACK_URL
        const API: &str = // 定义常量 API
            "https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest"; // 执行语句

        if let Some(release) = query_mpv_release(API) { // 模式匹配条件分支
            return release; // 返回结果
        } // 结束代码块

        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        for prefix in wp_domain::config::mirrors::GITHUB_PROXIES { // 遍历循环
            let url = format!("{prefix}{API}"); // 绑定变量 url
            let tx = tx.clone(); // 绑定变量 tx
            std::thread::spawn(move || { // 字段/参数 std
                let _ = tx.send(query_mpv_release(&url)); // 绑定变量 _
            }); // 结束代码块
        } // 结束代码块
        drop(tx); // 调用 drop
        rx.into_iter() // 执行语句
            .flatten() // 调用方法 flatten
            .next() // 调用方法 next
            .unwrap_or_else(|| MpvRelease { // 调用方法 unwrap_or_else
                tag: FALLBACK_TAG.to_string(), // 字段/参数 tag
                url: FALLBACK_URL.to_string(), // 字段/参数 url
                sha256: FALLBACK_SHA256.to_string(), // 字段/参数 sha256
            }) // 结束代码块
    } // 结束代码块

    fn query_mpv_release(api: &str) -> Option<MpvRelease> { // 定义函数 query_mpv_release
        let value = wp_domain::config::mirrors::fetch_github_json( // 绑定变量 value
            api, // 传入或列举 api
            concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")), // 执行语句
            std::time::Duration::from_secs(8), // 字段/参数 std
            2 * 1024 * 1024, // 执行语句
        )?; // 错误向上传播
        let tag = value.get("tag_name")?.as_str()?.to_string(); // 绑定变量 tag
        let asset = value.get("assets")?.as_array()?.iter().find(|asset| { // 绑定变量 asset
            asset // 执行语句
                .get("name") // 调用方法 get
                .and_then(|value| value.as_str()) // 映射转换值
                .is_some_and(|name| { // 调用方法 is_some_and
                    name.starts_with("mpv-x86_64-") // 执行语句
                        && name.ends_with(".7z") // 执行语句
                        && !name.contains("-v3-") // 执行语句
                }) // 结束代码块
        })?; // 错误向上传播
        let url = asset.get("browser_download_url")?.as_str()?; // 绑定变量 url
        if !url.starts_with("https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/") { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let sha256 = asset // 绑定变量 sha256
            .get("digest")? // 调用方法 get
            .as_str()? // 调用方法 as_str
            .strip_prefix("sha256:")? // 调用方法 strip_prefix
            .to_ascii_lowercase(); // 调用方法 to_ascii_lowercase
        if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        Some(MpvRelease { // 构造有值选项
            tag, // 传入或列举 tag
            url: url.to_string(), // 字段/参数 url
            sha256, // 传入或列举 sha256
        }) // 结束代码块
    } // 结束代码块

    /// mpv 的候选下载地址列表：
    /// 1. 环境变量 `WALLPAPER_MPV_URL` 指定的自定义地址（若设置）；
    /// 2. 多个 GitHub 加速镜像（同一个文件的代理地址）；
    /// 3. 官方直连地址。
    ///
    /// 这里只给出候选集合；实际下载前会由 [`order_by_speed`] **并发测速**，
    /// 按「最快 → 最慢」排序，优先用最快的地址下载，失败再顺次回退。
    fn mpv_download_urls(direct: &str) -> Vec<String> { // 定义函数 mpv_download_urls
        let mut urls: Vec<String> = Vec::new(); // 声明可变变量 urls
        for name in ["WALLPAPER_MPV_URLS", "WALLPAPER_MPV_URL"] { // 遍历循环
            if let Ok(list) = std::env::var(name) { // 模式匹配条件分支
                for url in list.split([',', ';', '\n', '\r', ' ', '\t']) { // 遍历循环
                    let url = url.trim(); // 绑定变量 url
                    if !url.is_empty() && !urls.iter().any(|existing| existing == url) { // 条件判断
                        urls.push(url.to_string()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        // 镜像前缀 + 原始地址（这些代理站点会把请求转发到 GitHub）。
        for p in wp_domain::config::mirrors::GITHUB_PROXIES { // 遍历循环
            urls.push(format!("{p}{direct}")); // 执行语句
        } // 结束代码块
        // 官方直连兜底。
        urls.push(direct.to_string()); // 执行语句
        urls // 执行语句
    } // 结束代码块

    /// 探测单个地址的速度：发一个只取前 4 KB 的 Range 请求，返回「从发起请求到
    /// 收完这一小段」的耗时。只有当返回内容确实是 mpv 的 7z 开头（魔数校验通过）
    /// 才视为可用；超时 / 出错 / 返回错误页都返回 `None`。
    fn probe_speed(url: &str) -> Option<std::time::Duration> { // 定义函数 probe_speed
        use std::io::Read; // 引入模块 std::io::Read
        let agent = ureq::AgentBuilder::new() // 绑定变量 agent
            .user_agent("wallpaper-rs") // 调用方法 user_agent
            .timeout_connect(std::time::Duration::from_secs(6)) // 调用方法 timeout_connect
            .timeout_read(std::time::Duration::from_secs(8)) // 调用方法 timeout_read
            .build(); // 调用方法 build
        let t0 = std::time::Instant::now(); // 绑定变量 t0
        let resp = agent.get(url).set("Range", "bytes=0-4095").call().ok()?; // 绑定变量 resp
        let mut buf = Vec::new(); // 声明可变变量 buf
        resp.into_reader().take(4096).read_to_end(&mut buf).ok()?; // 错误向上传播
        (buf.len() >= 6 && buf[..6] == [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]).then(|| t0.elapsed()) // 执行语句
    } // 结束代码块

    /// 并发探测所有候选地址，按速度从快到慢排序返回。探测失败的地址（可能只是
    /// 瞬时抖动或不允许 Range）排在最后，仍作为下载兜底。
    fn order_by_speed(urls: Vec<String>) -> Vec<String> { // 定义函数 order_by_speed
        if urls.len() <= 1 { // 条件判断
            return urls; // 返回结果
        } // 结束代码块
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        for (i, u) in urls.iter().enumerate() { // 遍历循环
            let u = u.clone(); // 绑定变量 u
            let tx = tx.clone(); // 绑定变量 tx
            std::thread::spawn(move || { // 字段/参数 std
                let _ = tx.send((i, probe_speed(&u))); // 绑定变量 _
            }); // 结束代码块
        } // 结束代码块
        drop(tx); // 调用 drop
        let mut ok: Vec<(usize, std::time::Duration)> = Vec::new(); // 声明可变变量 ok
        let mut bad: Vec<usize> = Vec::new(); // 声明可变变量 bad
        for (i, d) in rx { // 遍历循环
            match d { // 模式匹配分支
                Some(dt) => ok.push((i, dt)), // 构造有值选项
                None => bad.push(i), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        ok.sort_by_key(|(_, dt)| *dt); // 执行语句
        let mut out: Vec<String> = ok.into_iter().map(|(i, _)| urls[i].clone()).collect(); // 声明可变变量 out
        for i in bad { // 遍历循环
            out.push(urls[i].clone()); // 执行语句
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    /// 依次尝试 `urls` 中的地址下载到 `dest`，任意一个成功即返回。
    fn download_from_any(urls: &[String], dest: &Path, sha256: &str) -> Result<(), String> { // 定义函数 download_from_any
        if urls.is_empty() { // 条件判断
            return Err("没有可用的 mpv 下载地址".to_string()); // 返回结果
        } // 结束代码块
        let mut last = String::new(); // 声明可变变量 last
        for url in urls { // 遍历循环
            match download_file(url, dest, sha256) { // 模式匹配分支
                Ok(()) => { // 返回成功结果
                    // 某些镜像在出错时会返回 HTTP 200 的错误页；只认真正是 7z 的内容。
                    if is_7z(dest) { // 条件判断
                        return Ok(()); // 返回结果
                    } // 结束代码块
                    last = format!("下载内容不是有效的 7z 压缩包（{url}）"); // 赋值 last
                    let _ = std::fs::remove_file(dest); // 绑定变量 _
                } // 结束代码块
                Err(e) => { // 返回错误结果
                    // 清掉半截文件，避免影响下一次尝试。
                    let _ = std::fs::remove_file(dest.with_extension("part")); // 绑定变量 _
                    last = e; // 赋值 last
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        Err(format!("所有 mpv 下载地址均失败（最后错误：{last}）")) // 返回错误结果
    } // 结束代码块

    /// 解压到独立暂存目录，确认 `mpv.exe` 存在后再整体改名到版本目录，最后原子
    /// 更新 `current.txt`。任何一步失败都不会破坏当前正在使用的旧版本。
    fn install_mpv_release(root: &Path, tag: &str, archive: &Path) -> Result<(), String> { // 定义函数 install_mpv_release
        if tag.is_empty() // 条件判断
            || tag.len() > 32 // 执行语句
            || !tag // 执行语句
                .chars() // 调用方法 chars
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) // 调用方法 all
        { // 开始代码块
            return Err("mpv 版本号异常，拒绝解压".to_string()); // 返回结果
        } // 结束代码块
        let stage = root.join(format!(".stage-{}-{tag}", std::process::id())); // 绑定变量 stage
        if stage.exists() { // 条件判断
            std::fs::remove_dir_all(&stage).map_err(|e| format!("清理暂存目录失败：{e}"))?; // 字段/参数 std
        } // 结束代码块
        std::fs::create_dir_all(&stage).map_err(|e| format!("创建暂存目录失败：{e}"))?; // 字段/参数 std
        extract_7z(archive, &stage)?; // 调用 extract_7z
        trim_mpv_dir(&stage); // 调用 trim_mpv_dir
        if mpv_in(&stage).is_none() { // 条件判断
            let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
            return Err("下载的 mpv 包中未找到 mpv.exe".to_string()); // 返回结果
        } // 结束代码块

        let final_dir = root.join(tag); // 绑定变量 final_dir
        if final_dir.exists() && mpv_in(&final_dir).is_some() { // 条件判断
            let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
        } else { // 否则分支
            if final_dir.exists() { // 条件判断
                std::fs::remove_dir_all(&final_dir) // 字段/参数 std
                    .map_err(|e| format!("清理损坏的 mpv 版本目录失败：{e}"))?; // 错误处理与转换
            } // 结束代码块
            std::fs::rename(&stage, &final_dir).map_err(|e| format!("启用新 mpv 版本失败：{e}"))?; // 字段/参数 std
        } // 结束代码块
        set_current_tag(root, tag)?; // 调用 set_current_tag
        cleanup_old_mpv(root, tag); // 调用 cleanup_old_mpv
        Ok(()) // 返回成功结果
    } // 结束代码块

    fn trim_mpv_dir(dir: &Path) { // 定义函数 trim_mpv_dir
        // 只保留运行所需文件，删掉文档 / 安装脚本 / 更新器，省空间。
        for junk in [ // 遍历循环
            "doc", // 执行语句
            "installer", // 执行语句
            "mpv-register.bat", // 执行语句
            "mpv-unregister.bat", // 执行语句
            "updater.bat", // 执行语句
        ] { // 执行语句
            let p = dir.join(junk); // 绑定变量 p
            if p.is_dir() { // 条件判断
                let _ = std::fs::remove_dir_all(&p); // 绑定变量 _
            } else { // 否则分支
                let _ = std::fs::remove_file(&p); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn cleanup_old_mpv(root: &Path, current: &str) { // 定义函数 cleanup_old_mpv
        let Ok(entries) = std::fs::read_dir(root) else { // 绑定变量 Ok
            return; // 返回结果
        }; // 结束代码块
        for entry in entries.flatten() { // 遍历循环
            let name = entry.file_name(); // 绑定变量 name
            let name = name.to_string_lossy(); // 绑定变量 name
            if name == current || name.starts_with(".stage-") || !entry.path().is_dir() { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            let _ = std::fs::remove_dir_all(entry.path()); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    /// 后台检查并更新已下载的 mpv。每个进程最多触发一次；不阻塞播放，下载失败时
    /// 继续使用旧版本。
    fn spawn_cached_update(root: PathBuf) { // 定义函数 spawn_cached_update
        use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::
        static STARTED: AtomicBool = AtomicBool::new(false); // 定义静态变量 STARTED
        if STARTED.swap(true, Ordering::AcqRel) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        std::thread::spawn(move || { // 字段/参数 std
            let release = resolve_mpv_release(); // 绑定变量 release
            if current_tag(&root) // 条件判断
                .as_deref() // 调用方法 as_deref
                .is_some_and(|installed| installed >= release.tag.as_str()) // 调用方法 is_some_and
            { // 开始代码块
                return; // 返回结果
            } // 结束代码块
            let archive = root.join(format!("mpv-update-{}.7z", std::process::id())); // 绑定变量 archive
            let urls = order_by_speed(mpv_download_urls(&release.url)); // 绑定变量 urls
            if download_from_any(&urls, &archive, &release.sha256).is_ok() // 条件判断
                && install_mpv_release(&root, &release.tag, &archive).is_ok() // 执行语句
            { // 开始代码块
                wp_domain::diag::note(&format!("mpv 已更新到 {}", release.tag)); // 字段/参数 wp_domain
            } // 结束代码块
            let _ = std::fs::remove_file(&archive); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块

    /// 判断文件是否为 7z 压缩包（魔数 `37 7A BC AF 27 1C`）。
    fn is_7z(path: &Path) -> bool { // 定义函数 is_7z
        use std::io::Read; // 引入模块 std::io::Read
        let mut buf = [0u8; 6]; // 声明可变变量 buf
        match std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut buf)) { // 模式匹配分支
            Ok(()) => buf == [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C], // 返回成功结果
            Err(_) => false, // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    /// 下载 `url` 到 `dest`（先写 `.part` 再改名，避免半截文件被误用）。
    fn download_file(url: &str, dest: &Path, expected_sha256: &str) -> Result<(), String> { // 定义函数 download_file
        use sha2::{Digest, Sha256}; // 引入模块 sha2::

        const MAX_MPV_BYTES: u64 = 128 * 1024 * 1024; // 定义常量 MAX_MPV_BYTES
        // 用「单次读取超时」而非「整体超时」：慢速网络下 30 MB 可能要十几分钟，
        // 整体超时会把正常下载也掐断；只在数据停滞（单次读取超时）时才算失败。
        let agent = ureq::AgentBuilder::new() // 绑定变量 agent
            .user_agent("wallpaper-rs") // 调用方法 user_agent
            .timeout_connect(std::time::Duration::from_secs(30)) // 调用方法 timeout_connect
            .timeout_read(std::time::Duration::from_secs(120)) // 调用方法 timeout_read
            .timeout(std::time::Duration::from_secs(3600)) // 调用方法 timeout
            .build(); // 调用方法 build
        let resp = agent // 绑定变量 resp
            .get(url) // 调用方法 get
            .call() // 调用方法 call
            .map_err(|e| format!("下载 mpv 失败：{e}"))?; // 错误处理与转换
        let tmp = dest.with_extension("part"); // 绑定变量 tmp
        let result = (|| -> Result<(), String> { // 绑定变量 result
            use std::io::Write; // 引入模块 std::io::Write

            let mut reader = resp.into_reader(); // 声明可变变量 reader
            let mut file = // 声明可变变量 file
                std::fs::File::create(&tmp).map_err(|e| format!("创建下载文件失败：{e}"))?; // 字段/参数 std
            let mut hasher = Sha256::new(); // 声明可变变量 hasher
            let mut total = 0u64; // 声明可变变量 total
            let mut buf = [0u8; 64 * 1024]; // 声明可变变量 buf
            loop { // 持续循环
                let n = std::io::Read::read(&mut reader, &mut buf) // 绑定变量 n
                    .map_err(|e| format!("读取下载文件失败：{e}"))?; // 错误处理与转换
                if n == 0 { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
                total = total.saturating_add(n as u64); // 赋值 total
                if total > MAX_MPV_BYTES { // 条件判断
                    return Err("mpv 安装包超过 128 MiB 上限，已拒绝".to_string()); // 返回结果
                } // 结束代码块
                file.write_all(&buf[..n]) // 执行语句
                    .map_err(|e| format!("写入下载文件失败：{e}"))?; // 错误处理与转换
                hasher.update(&buf[..n]); // 执行语句
            } // 结束代码块
            file.flush().map_err(|e| format!("写入下载文件失败：{e}"))?; // 错误向上传播
            drop(file); // 调用 drop
            let got = format!("{:x}", hasher.finalize()); // 绑定变量 got
            if !got.eq_ignore_ascii_case(expected_sha256) { // 条件判断
                return Err(format!( // 返回结果
                    "mpv 安装包 SHA-256 校验失败（得到 {got}），可能是镜像被篡改或内容已更新" // 执行语句
                )); // 执行语句
            } // 结束代码块
            std::fs::rename(&tmp, dest).map_err(|e| format!("保存下载文件失败：{e}"))?; // 字段/参数 std
            Ok(()) // 返回成功结果
        })(); // 执行语句
        if result.is_err() { // 条件判断
            let _ = std::fs::remove_file(&tmp); // 绑定变量 _
        } // 结束代码块
        result // 执行语句
    } // 结束代码块

    /// 用系统自带的 `tar.exe`（bsdtar / libarchive，Windows 10 1803+ 内置，支持 7z）
    /// 解压 `.7z` 到 `dir`。
    fn extract_7z(archive: &Path, dir: &Path) -> Result<(), String> { // 定义函数 extract_7z
        use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
        let mut cmd = Command::new("tar"); // 声明可变变量 cmd
        cmd.arg("-xf").arg(archive).arg("-C").arg(dir); // 执行语句
        cmd.creation_flags(CREATE_NO_WINDOW); // 执行语句
        let status = cmd // 绑定变量 status
            .status() // 调用方法 status
            .map_err(|e| format!("调用系统 tar 解压失败：{e}"))?; // 错误处理与转换
        if status.success() { // 条件判断
            Ok(()) // 返回成功结果
        } else { // 否则分支
            Err("解压 mpv 失败（系统 tar 无法处理该压缩包）".to_string()) // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn which_in_path(exe: &str) -> Option<PathBuf> { // 定义函数 which_in_path
        let path = std::env::var_os("PATH")?; // 绑定变量 path
        std::env::split_paths(&path) // 字段/参数 std
            .map(|d| d.join(exe)) // 映射转换值
            .find(|p| p.is_file()) // 调用方法 find
    } // 结束代码块

    /// 用 mpv 把 `video` 循环渲染进 `window`，并启用命名管道 IPC 以便切换视频时复用进程。
    fn spawn_mpv(mpv: &Path, window: Hwnd, video: &Path, ipc_pipe: &str) -> Result<Child, String> { // 定义函数 spawn_mpv
        use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
        let mut cmd = Command::new(mpv); // 声明可变变量 cmd
        cmd.arg("--no-config") // 执行语句
            .arg(format!("--wid={window}")) // 调用方法 arg
            .arg(format!("--input-ipc-server={ipc_pipe}")) // 调用方法 arg
            .arg("--loop-file=inf") // 调用方法 arg
            .arg("--no-audio") // 调用方法 arg
            .arg("--no-osc") // 调用方法 arg
            .arg("--no-input-default-bindings") // 调用方法 arg
            .arg("--no-border") // 调用方法 arg
            .arg("--keep-open=yes") // 调用方法 arg
            // 动态壁纸不是「正在观看的视频」：不要阻止系统息屏 / 休眠。
            .arg("--stop-screensaver=no") // 调用方法 arg
            .arg("--really-quiet") // 调用方法 arg
            .arg("--vo=gpu") // 调用方法 arg
            .arg("--hwdec=auto-safe") // 调用方法 arg
            .arg("--force-window=yes") // 调用方法 arg
            // Fit the complete frame into the host. User/global mpv profiles（中文说明：帧、文件）
            // could otherwise enable panscan/zoom and crop the wallpaper.（中文说明）
            .arg("--keepaspect=yes") // 调用方法 arg
            .arg("--panscan=0") // 调用方法 arg
            .arg("--video-zoom=0") // 调用方法 arg
            .arg("--video-aspect-override=no") // 调用方法 arg
            .arg("--background-color=#000000") // 调用方法 arg
            .arg(video); // 调用方法 arg
        cmd.creation_flags(CREATE_NO_WINDOW); // 执行语句
        // 诊断用：设置 `WALLPAPER_MPV_LOG` 可让 mpv 把日志写入该文件。
        // （mpv.exe 是 GUI 子系统程序，默认无 stdout/stderr，必须用 --log-file。）
        if let Ok(log) = std::env::var("WALLPAPER_MPV_LOG") { // 模式匹配条件分支
            cmd.arg(format!("--log-file={log}")); // 执行语句
        } // 结束代码块
        let child = cmd.spawn().map_err(|e| format!("启动 mpv 失败：{e}"))?; // 绑定变量 child
        assign_to_kill_on_close_job(&child); // 调用 assign_to_kill_on_close_job
        Ok(child) // 返回成功结果
    } // 结束代码块

    /// 生成以 NUL 结尾的 UTF-16 字符串。
    fn to_wide(s: &str) -> Vec<u16> { // 定义函数 to_wide
        s.encode_utf16().chain(std::iter::once(0)).collect() // 执行语句
    } // 结束代码块

    #[repr(C)] // 指定内存布局方式
    struct WndClassExW { // 定义结构体 WndClassExW
        cb_size: u32, // 字段/参数 cb_size
        style: u32, // 字段/参数 style
        lpfn_wndproc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>, // 字段/参数 lpfn_wndproc
        cb_cls_extra: i32, // 字段/参数 cb_cls_extra
        cb_wnd_extra: i32, // 字段/参数 cb_wnd_extra
        h_instance: isize, // 字段/参数 h_instance
        h_icon: isize, // 字段/参数 h_icon
        h_cursor: isize, // 字段/参数 h_cursor
        hbr_background: isize, // 字段/参数 hbr_background
        lpsz_menu_name: *const u16, // 字段/参数 lpsz_menu_name
        lpsz_class_name: *const u16, // 字段/参数 lpsz_class_name
        h_icon_sm: isize, // 字段/参数 h_icon_sm
    } // 结束代码块

    #[repr(C)] // 指定内存布局方式
    #[derive(Default)] // 派生常用特征实现
    struct Rect { // 定义结构体 Rect
        left: i32, // 字段/参数 left
        top: i32, // 字段/参数 top
        right: i32, // 字段/参数 right
        bottom: i32, // 字段/参数 bottom
    } // 结束代码块

    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn FindWindowW(class: *const u16, window: *const u16) -> Hwnd; // 定义函数 FindWindowW
        fn FindWindowExW( // 定义函数 FindWindowExW
            parent: Hwnd, // 字段/参数 parent
            child_after: Hwnd, // 字段/参数 child_after
            class: *const u16, // 字段/参数 class
            window: *const u16, // 字段/参数 window
        ) -> Hwnd; // 执行语句
        fn EnumWindows( // 定义函数 EnumWindows
            cb: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>, // 字段/参数 cb
            lparam: isize, // 字段/参数 lparam
        ) -> i32; // 执行语句
        fn SendMessageTimeoutW( // 定义函数 SendMessageTimeoutW
            hwnd: Hwnd, // 字段/参数 hwnd
            msg: u32, // 字段/参数 msg
            wparam: usize, // 字段/参数 wparam
            lparam: isize, // 字段/参数 lparam
            flags: u32, // 字段/参数 flags
            timeout: u32, // 字段/参数 timeout
            out: *mut usize, // 字段/参数 out
        ) -> isize; // 执行语句
        fn CreateWindowExW( // 定义函数 CreateWindowExW
            ex_style: u32, // 字段/参数 ex_style
            class: *const u16, // 字段/参数 class
            name: *const u16, // 字段/参数 name
            style: u32, // 字段/参数 style
            x: i32, // 字段/参数 x
            y: i32, // 字段/参数 y
            w: i32, // 字段/参数 w
            h: i32, // 字段/参数 h
            parent: Hwnd, // 字段/参数 parent
            menu: isize, // 字段/参数 menu
            inst: isize, // 字段/参数 inst
            param: *mut c_void, // 字段/参数 param
        ) -> Hwnd; // 执行语句
        fn DestroyWindow(hwnd: Hwnd) -> i32; // 定义函数 DestroyWindow
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32; // 定义函数 PostMessageW
        fn GetParent(hwnd: Hwnd) -> Hwnd; // 定义函数 GetParent
        fn SetWindowPos( // 定义函数 SetWindowPos
            hwnd: *mut c_void, // 字段/参数 hwnd
            insert_after: *mut c_void, // 字段/参数 insert_after
            x: i32, // 字段/参数 x
            y: i32, // 字段/参数 y
            w: i32, // 字段/参数 w
            h: i32, // 字段/参数 h
            flags: u32, // 字段/参数 flags
        ) -> i32; // 执行语句
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize; // 定义函数 DefWindowProcW
        fn RegisterClassExW(wc: *const WndClassExW) -> u16; // 定义函数 RegisterClassExW
        fn GetSystemMetrics(index: i32) -> i32; // 定义函数 GetSystemMetrics
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32; // 定义函数 GetClientRect
        fn IsWindow(hwnd: Hwnd) -> i32; // 定义函数 IsWindow
    } // 结束代码块

    #[link(name = "kernel32")] // 编译属性配置
    extern "system" { // 执行语句
        fn GetModuleHandleW(name: *const u16) -> isize; // 定义函数 GetModuleHandleW
    } // 结束代码块

    #[cfg(test)] // 仅测试环境编译
    mod tests { // 声明子模块 tests
        use super::*; // 引入模块 super::*
        use std::time::Duration; // 引入模块 std::time::Duration

        /// 端到端冒烟：把 `WALLPAPER_TEST_MP4` 指向的视频设为动态壁纸，确认「宿主窗口 +
        /// mpv 子进程」能正常起停。需要本机已安装 mpv 且处于交互式桌面会话，故默认
        /// `#[ignore]`，手动运行：
        ///   $env:WALLPAPER_TEST_MP4="D:\..\sample.mp4"; cargo test --lib livewall_roundtrip -- --ignored --nocapture（中文说明：测试）
        #[test] // 单元测试用例标记
        #[ignore] // 默认忽略此测试
        fn livewall_roundtrip() { // 定义函数 livewall_roundtrip
            let video = std::env::var("WALLPAPER_TEST_MP4") // 绑定变量 video
                .expect("先设置 WALLPAPER_TEST_MP4 指向一个 .mp4 文件"); // 提取结果值
            let video = PathBuf::from(video); // 绑定变量 video
            assert!(video.is_file(), "视频不存在：{}", video.display()); // 断言校验结果
            assert!(supported(), "当前平台不支持动态壁纸"); // 断言校验结果

            set_live_wallpaper(&video).expect("set_live_wallpaper 失败"); // 调用 set_live_wallpaper
            std::thread::sleep(Duration::from_secs(3)); // 字段/参数 std
            let active = active_video(); // 绑定变量 active
            eprintln!("active_video（设置后）= {active:?}"); // 输出控制台信息
            assert_eq!(active.as_deref(), Some(video.as_path())); // 断言校验结果

            // 让 mpv 播放几秒，便于肉眼确认桌面图标层之下确有画面。
            std::thread::sleep(Duration::from_secs(6)); // 字段/参数 std
            stop().expect("stop 失败"); // 调用 stop
            assert!(active_video().is_none(), "停止后应无活动动态壁纸"); // 断言校验结果
            eprintln!("live wallpaper roundtrip OK"); // 输出控制台信息
        } // 结束代码块

        /// 解压 `.7z` 的离线冒烟：先把 `WALLPAPER_TEST_7Z` 指向便携 mpv 压缩包，再
        ///   cargo test --lib extract_7z_smoke -- --ignored --nocapture（中文说明：测试）
        #[test] // 单元测试用例标记
        #[ignore] // 默认忽略此测试
        fn extract_7z_smoke() { // 定义函数 extract_7z_smoke
            let z = std::env::var("WALLPAPER_TEST_7Z").expect("先设置 WALLPAPER_TEST_7Z"); // 绑定变量 z
            let dir = std::env::temp_dir().join("wprs_extract_smoke"); // 绑定变量 dir
            let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
            std::fs::create_dir_all(&dir).unwrap(); // 字段/参数 std
            extract_7z(Path::new(&z), &dir).expect("解压失败"); // 调用 extract_7z
            assert!(dir.join("mpv.exe").is_file(), "解压后应存在 mpv.exe"); // 断言校验结果
            eprintln!("extract 7z OK -> {}", dir.display()); // 输出控制台信息
        } // 结束代码块

        /// 下载 + 解压 mpv 的端到端冒烟（走网络，默认 `#[ignore]`）：可先用
        /// `WALLPAPER_TEST_CACHE` 指定一个干净的缓存目录，再
        ///   cargo test --lib ensure_mpv_smoke -- --ignored --nocapture（中文说明：测试）
        #[test] // 单元测试用例标记
        #[ignore] // 默认忽略此测试
        fn ensure_mpv_smoke() { // 定义函数 ensure_mpv_smoke
            if let Ok(dir) = std::env::var("WALLPAPER_TEST_CACHE") { // 模式匹配条件分支
                std::env::set_var("LOCALAPPDATA", &dir); // 字段/参数 std
            } // 结束代码块
            std::env::remove_var("WALLPAPER_MPV"); // 字段/参数 std
            let p = ensure_mpv().expect("ensure_mpv 失败"); // 绑定变量 p
            let len = p.metadata().map(|m| m.len()).unwrap_or(0); // 绑定变量 len
            eprintln!("mpv = {}（{} 字节）", p.display(), len); // 输出控制台信息
            assert!(p.is_file(), "应得到可用的 mpv.exe"); // 断言校验结果
        } // 结束代码块

        /// 测速排序冒烟（只发小 Range 请求，不解压）：打印各候选地址的探测结果与排序。
        ///   cargo test --lib order_by_speed_smoke -- --ignored --nocapture（中文说明：测试）
        #[test] // 单元测试用例标记
        #[ignore] // 默认忽略此测试
        fn order_by_speed_smoke() { // 定义函数 order_by_speed_smoke
            let release = resolve_mpv_release(); // 绑定变量 release
            let urls = mpv_download_urls(&release.url); // 绑定变量 urls
            for u in &urls { // 遍历循环
                eprintln!("probe {:>8?}  {}", probe_speed(u), u); // 输出控制台信息
            } // 结束代码块
            let ordered = order_by_speed(urls); // 绑定变量 ordered
            eprintln!("--- 排序后（最快在前）---"); // 输出控制台信息
            for (i, u) in ordered.iter().enumerate() { // 遍历循环
                eprintln!("{}: {}", i + 1, u); // 输出控制台信息
            } // 结束代码块
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn mpv_ipc_pipe_name_is_unique_and_well_formed() { // 定义函数 mpv_ipc_pipe_name_is_unique_and_well_formed
            let a = mpv_ipc_pipe_name(); // 绑定变量 a
            let b = mpv_ipc_pipe_name(); // 绑定变量 b
            assert_ne!(a, b); // 断言校验结果
            assert!(a.starts_with(r"\\.\pipe\wallpaper-rs-live-")); // 断言校验结果
            assert!(b.starts_with(r"\\.\pipe\wallpaper-rs-live-")); // 断言校验结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod livewall_tests { // 声明子模块 livewall_tests
    use super::*; // 引入模块 super::*
    use std::sync::{Arc, Mutex}; // 引入模块 std::sync::

    struct FakeProc { // 定义结构体 FakeProc
        pid: u32, // 字段/参数 pid
        exited: Arc<Mutex<bool>>, // 字段/参数 exited
    } // 结束代码块

    impl Reapable for FakeProc { // 实现方法或特征
        fn pid(&self) -> u32 { // 定义函数 pid
            self.pid // 执行语句
        } // 结束代码块

        fn is_exited(&mut self) -> bool { // 定义函数 is_exited
            *self.exited.lock().unwrap() // 执行语句
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn ipc_command_escapes_windows_path_and_unicode() { // 定义函数 ipc_command_escapes_windows_path_and_unicode
        let cmd = build_ipc_command( // 绑定变量 cmd
            &[ // 执行语句
                "loadfile", // 执行语句
                r#"C:\Users\z\Pictures\网上壁纸库\a "b".mp4"#, // 执行语句
                "replace", // 执行语句
            ], // 结束代码块
            7, // 执行语句
        ); // 执行语句
        assert!(cmd.ends_with('\n')); // 断言校验结果
        let parsed: serde_json::Value = serde_json::from_str(cmd.trim_end()).unwrap(); // 绑定变量 parsed
        assert_eq!(parsed["request_id"], 7); // 断言校验结果
        assert_eq!( // 断言校验结果
            parsed["command"], // 执行语句
            serde_json::json!([ // 字段/参数 serde_json
                "loadfile", // 执行语句
                r#"C:\Users\z\Pictures\网上壁纸库\a "b".mp4"#, // 执行语句
                "replace" // 执行语句
            ]) // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parse_ipc_reply_handles_events_success_and_error() { // 定义函数 parse_ipc_reply_handles_events_success_and_error
        assert_eq!(parse_ipc_reply(r#"{"event":"file-loaded"}"#, 1), None); // 断言校验结果
        assert_eq!( // 断言校验结果
            parse_ipc_reply(r#"{"error":"success","request_id":2}"#, 1), // 调用 parse_ipc_reply
            None // 空选项值
        ); // 执行语句
        assert_eq!( // 断言校验结果
            parse_ipc_reply(r#"{"error":"success","request_id":1}"#, 1), // 调用 parse_ipc_reply
            Some(Ok(())) // 构造有值选项
        ); // 执行语句
        let err = parse_ipc_reply(r#"{"error":"invalid parameter","request_id":1}"#, 1) // 绑定变量 err
            .unwrap() // 提取结果值
            .unwrap_err(); // 调用方法 unwrap_err
        assert!(err.contains("invalid parameter"), "got: {err}"); // 断言校验结果
        assert!(parse_ipc_reply("not json", 1).is_none()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn stuck_tracker_blocks_spawn_until_reaped_and_caps_entries() { // 定义函数 stuck_tracker_blocks_spawn_until_reaped_and_caps_entries
        let mut tracker = StuckProcessTracker::new(); // 声明可变变量 tracker
        assert!(tracker.check_can_spawn().is_ok()); // 断言校验结果

        let exited_flag = Arc::new(Mutex::new(false)); // 绑定变量 exited_flag
        tracker.record(FakeProc { // 执行语句
            pid: 1001, // 字段/参数 pid
            exited: Arc::clone(&exited_flag), // 字段/参数 exited
        }); // 结束代码块
        let err = tracker.check_can_spawn().unwrap_err(); // 绑定变量 err
        assert!(err.contains("1001"), "got: {err}"); // 断言校验结果

        *exited_flag.lock().unwrap() = true; // 赋值 *exited_flag.lock().u...
        assert!(tracker.check_can_spawn().is_ok()); // 断言校验结果
        assert!(tracker.active_pids().is_empty()); // 断言校验结果

        let live = Arc::new(Mutex::new(false)); // 绑定变量 live
        for pid in 1..=(MAX_STUCK_MPV_TRACKED as u32 + 3) { // 遍历循环
            tracker.record(FakeProc { // 执行语句
                pid, // 传入或列举 pid
                exited: Arc::clone(&live), // 字段/参数 exited
            }); // 结束代码块
        } // 结束代码块
        let pids = tracker.active_pids(); // 绑定变量 pids
        assert_eq!(pids.len(), MAX_STUCK_MPV_TRACKED); // 断言校验结果
        assert_eq!(pids[0], 4); // 断言校验结果
        assert_eq!(*pids.last().unwrap(), MAX_STUCK_MPV_TRACKED as u32 + 3); // 断言校验结果
    } // 结束代码块
} // 结束代码块
