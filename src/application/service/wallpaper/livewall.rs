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

#[cfg(windows)]
pub use imp::{
    active_video, create_host_window_ex, destroy_host_window, ensure_mpv, mpv_available,
    poster_frame, set_live_wallpaper, set_windows_options, stop, supported,
};

#[cfg(not(windows))]
pub fn set_windows_options(
    _backend: crate::infrastructure::config::LiveBackend,
    _gpu: crate::infrastructure::config::LiveGpuMode,
    _pause_on_occluded: bool,
) {
}

#[cfg(target_os = "macos")]
pub use macos::{
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported,
};

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
pub use linux::{
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported,
};

#[cfg(not(any(
    windows,
    target_os = "macos",
    all(unix, not(target_os = "macos"), not(target_os = "android")),
    target_os = "android"
)))]
pub use unsupported::{
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported,
};

/// 非 Windows 平台共用的 mpv 候选路径（按优先级）。
///
/// 顺序：`WALLPAPER_MPV` → exe 同目录 `mpv` → `PATH` 各目录 → 常见安装目录
/// （含 Linux 各发行版、Snap / Flatpak(用户级)、`~/.local/bin`、macOS Homebrew/MacPorts）。
/// Android 不需要 mpv（动态壁纸由系统壁纸服务提供），故排除。
#[cfg(all(not(windows), not(target_os = "android")))]
fn mpv_candidates() -> Vec<std::path::PathBuf> {
    use std::path::{Path, PathBuf};
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("WALLPAPER_MPV") {
        c.push(PathBuf::from(p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            c.push(dir.join("mpv"));
            c.push(dir.join("mpv").join("mpv"));
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        for d in std::env::split_paths(&path) {
            c.push(d.join("mpv"));
        }
    }
    for p in [
        "/usr/bin/mpv",
        "/usr/local/bin/mpv",
        "/snap/bin/mpv",
        "/opt/homebrew/bin/mpv",
        "/opt/local/bin/mpv",
        "/var/lib/flatpak/exports/bin/mpv",
    ] {
        c.push(PathBuf::from(p));
    }
    if let Some(home) = std::env::var_os("HOME") {
        let h = Path::new(&home);
        c.push(h.join(".local/bin/mpv"));
        c.push(h.join(".local/share/flatpak/exports/bin/mpv"));
    }
    c
}

/// 非 Windows 平台共用的 mpv 查找：返回第一个真实存在的候选。
#[cfg(all(not(windows), not(target_os = "android")))]
fn find_mpv_local() -> Option<std::path::PathBuf> {
    mpv_candidates().into_iter().find(|p| p.is_file())
}

/// 跨平台的「找不到 mpv」安装提示（供各平台复用，覆盖常见发行版）。
pub fn mpv_install_hint() -> &'static str {
    "未找到 mpv 播放器。请先安装：Ubuntu/Debian `sudo apt install mpv`；Fedora `sudo dnf install mpv`；\
     Arch `sudo pacman -S mpv`；openSUSE `sudo zypper install mpv`；Flatpak `flatpak install flathub io.mpv.Mpv`；\
     Snap `sudo snap install mpv`；macOS `brew install mpv`；Windows 可在设置里让其按需下载。\
     也可用环境变量 WALLPAPER_MPV 指定 mpv 可执行文件的完整路径。"
}

/// 供「问题上报」使用：列出 mpv 探测详情（已解析路径 + 各候选是否存在）。
pub fn mpv_probe_report() -> String {
    let mut s = String::new();
    #[cfg(target_os = "android")]
    {
        s.push_str("mpv 路径  : 不适用（Android 动态壁纸由系统壁纸服务提供，无需 mpv）\n");
    }
    #[cfg(all(not(windows), not(target_os = "android")))]
    {
        match find_mpv_local() {
            Some(p) => s.push_str(&format!("mpv 路径  : {}\n", p.display())),
            None => s.push_str("mpv 路径  : 未找到\n"),
        }
        let shown = mpv_candidates();
        let total = shown.len();
        for c in shown.into_iter().take(24) {
            s.push_str(&format!(
                "mpv 候选  : [{}] {}\n",
                if c.is_file() { "有" } else { "无" },
                c.display()
            ));
        }
        if total > 24 {
            s.push_str(&format!("mpv 候选  : …（共 {total} 条，仅列前 24）\n"));
        }
    }
    #[cfg(windows)]
    {
        s.push_str(&imp::backend_probe_report());
        s.push_str(&format!(
            "mpv 路径  : {}\n",
            if imp::mpv_available() {
                "已就绪"
            } else {
                "未找到（Windows 会在用到时按需下载）"
            }
        ));
    }
    s
}

/// 非 Windows：有 mpv 即可用；缺失时提示安装（不自动下载）。
#[cfg(all(not(windows), not(target_os = "android")))]
fn ensure_mpv_shared() -> Result<std::path::PathBuf, String> {
    find_mpv_local().ok_or_else(|| mpv_install_hint().to_string())
}

/// 非 Windows 共用的「从视频截取一帧作为海报图」（锁屏用）。
#[cfg(all(not(windows), not(target_os = "android")))]
fn poster_frame_shared(video: &Path, out: &Path) -> Result<(), String> {
    if !video.is_file() {
        return Err(format!("视频文件不存在：{}", video.display()));
    }
    let mpv = find_mpv_local().ok_or_else(|| mpv_install_hint().to_string())?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("创建海报目录失败：{e}"))?;
    }
    let _ = std::fs::remove_file(out);
    let mut child = std::process::Command::new(mpv)
        .arg("--no-config")
        .arg("--no-audio")
        .arg("--no-osc")
        .arg("--no-input-default-bindings")
        .arg("--keep-open=no")
        .arg("--idle=no")
        .arg("--hwdec=no")
        .arg(format!("--o={}", out.display()))
        .arg("--frames=1")
        .arg("--start=1.0")
        .arg(video)
        .spawn()
        .map_err(|e| format!("启动 mpv 失败：{e}"))?;
    // mpv 可能写完首帧后不退出：轮询输出文件确认成功，再结束 mpv；带总超时兜底。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut last_len = 0u64;
    let mut stable = 0u32;
    loop {
        if let Ok(meta) = std::fs::metadata(out) {
            let len = meta.len();
            stable = if len > 0 && len == last_len {
                stable + 1
            } else {
                0
            };
            last_len = len;
            if stable >= 3 {
                break;
            }
        }
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let _ = child.kill();
    let wait_deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < wait_deadline {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => break,
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
    if out.is_file() {
        Ok(())
    } else {
        Err("截取视频帧失败（mpv 未在限时内输出图片）".to_string())
    }
}

#[cfg(all(not(windows), not(target_os = "android")))]
use std::path::{Path, PathBuf};

/// 构造一行以 `\n` 结尾的 mpv JSON IPC 命令，正确转义 Windows 路径反斜杠、引号与 Unicode。
#[cfg(any(windows, test))]
fn build_ipc_command(args: &[&str], request_id: u64) -> String {
    let mut line = serde_json::json!({
        "command": args,
        "request_id": request_id,
    })
    .to_string();
    line.push('\n');
    line
}

/// 解析一行 mpv JSON IPC 返回：忽略异步 `event` 或不匹配的 `request_id`。
#[cfg(any(windows, test))]
fn parse_ipc_reply(line: &str, expected_id: u64) -> Option<Result<(), String>> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let id = value.get("request_id")?.as_u64()?;
    if id != expected_id {
        return None;
    }
    match value.get("error").and_then(|v| v.as_str()) {
        Some("success") => Some(Ok(())),
        Some(err) => Some(Err(format!("mpv IPC 返回错误：{err}"))),
        None => Some(Err("mpv IPC 返回缺少 error 字段".to_string())),
    }
}

#[cfg(any(windows, test))]
const MAX_STUCK_MPV_TRACKED: usize = 8;

#[cfg(any(windows, test))]
trait Reapable {
    fn pid(&self) -> u32;
    fn is_exited(&mut self) -> bool;
}

#[cfg(any(windows, test))]
impl Reapable for std::process::Child {
    fn pid(&self) -> u32 {
        self.id()
    }

    fn is_exited(&mut self) -> bool {
        !matches!(self.try_wait(), Ok(None))
    }
}

/// 跟踪退出卡死（例如卡在显卡驱动/内核态）的 `mpv` 子进程，防止轮播不断派生僵尸进程。
#[cfg(any(windows, test))]
struct StuckProcessTracker<T> {
    entries: Vec<T>,
}

#[cfg(any(windows, test))]
impl<T: Reapable> StuckProcessTracker<T> {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn reap(&mut self) {
        self.entries.retain_mut(|item| !item.is_exited());
    }

    fn record(&mut self, child: T) {
        self.reap();
        if self.entries.len() >= MAX_STUCK_MPV_TRACKED {
            self.entries.remove(0);
        }
        self.entries.push(child);
    }

    fn active_pids(&mut self) -> Vec<u32> {
        self.reap();
        self.entries.iter().map(Reapable::pid).collect()
    }

    fn check_can_spawn(&mut self) -> Result<(), String> {
        let pids = self.active_pids();
        if pids.is_empty() {
            return Ok(());
        }
        let pid_list = pids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        Err(format!(
            "检测到上一任 mpv.exe（PID: {pid_list}）未能正常退出（可能卡在显卡驱动或内核态）；\
             已暂停新建 mpv 进程以防僵尸进程堆积，建议重启系统或切换为 Media Foundation 后端"
        ))
    }
}

/// Linux（X11）动态壁纸宿主：创建 `_NET_WM_WINDOW_TYPE_DESKTOP` 类型的全屏窗口并
/// 压到最底层，再用 mpv 渲染进去。Wayland 会话（没有 `DISPLAY`）不支持。
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
mod linux {
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::Mutex;

    type XDisplay = *mut c_void;
    type XWindow = u64;

    /// 当前宿主：X11 窗口 + 播放它的 mpv 子进程。指针以整数保存，避免 Send 约束。
    struct Host {
        display: usize,
        window: XWindow,
        child: Child,
        video: PathBuf,
    }

    static HOST: Mutex<Option<Host>> = Mutex::new(None);

    const PROP_MODE_REPLACE: i32 = 0;
    const XA_ATOM: u64 = 4;

    #[link(name = "X11")]
    extern "C" {
        fn XOpenDisplay(name: *const c_void) -> XDisplay;
        fn XCloseDisplay(d: XDisplay) -> i32;
        fn XDefaultScreen(d: XDisplay) -> i32;
        fn XRootWindow(d: XDisplay, screen: i32) -> XWindow;
        fn XDisplayWidth(d: XDisplay, screen: i32) -> i32;
        fn XDisplayHeight(d: XDisplay, screen: i32) -> i32;
        fn XCreateSimpleWindow(
            d: XDisplay,
            parent: XWindow,
            x: i32,
            y: i32,
            w: u32,
            h: u32,
            border_width: u32,
            border: u64,
            background: u64,
        ) -> XWindow;
        fn XInternAtom(d: XDisplay, name: *const c_void, only_if_exists: i32) -> u64;
        fn XChangeProperty(
            d: XDisplay,
            w: XWindow,
            property: u64,
            type_: u64,
            format: i32,
            mode: i32,
            data: *const u8,
            nelements: i32,
        ) -> i32;
        fn XMapWindow(d: XDisplay, w: XWindow) -> i32;
        fn XLowerWindow(d: XDisplay, w: XWindow) -> i32;
        fn XFlush(d: XDisplay) -> i32;
        fn XDestroyWindow(d: XDisplay, w: XWindow) -> i32;
    }

    pub fn supported() -> bool {
        std::env::var_os("DISPLAY").is_some()
    }

    pub fn active_video() -> Option<PathBuf> {
        let mut guard = HOST.lock().ok()?;
        if let Some(h) = guard.as_mut() {
            match h.child.try_wait() {
                Ok(Some(_)) => {
                    unsafe {
                        XDestroyWindow(h.display as XDisplay, h.window);
                        XCloseDisplay(h.display as XDisplay);
                    }
                    *guard = None;
                }
                _ => return Some(h.video.clone()),
            }
        }
        None
    }

    pub fn stop() -> Result<(), String> {
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
        if let Some(mut h) = guard.take() {
            let _ = h.child.kill();
            let _ = h.child.wait();
            unsafe {
                XDestroyWindow(h.display as XDisplay, h.window);
                XCloseDisplay(h.display as XDisplay);
            }
        }
        Ok(())
    }

    unsafe fn create_host_window() -> Result<(XDisplay, XWindow), String> {
        let display = XOpenDisplay(std::ptr::null());
        if display.is_null() {
            return Err(
                "无法连接 X11 显示（Wayland 会话暂不支持动态壁纸，可改用 X11 会话或 mpvpaper）"
                    .to_string(),
            );
        }
        let screen = XDefaultScreen(display);
        let root = XRootWindow(display, screen);
        let w = XDisplayWidth(display, screen).max(1) as u32;
        let h = XDisplayHeight(display, screen).max(1) as u32;
        let win = XCreateSimpleWindow(display, root, 0, 0, w, h, 0, 0, 0);
        if win == 0 {
            XCloseDisplay(display);
            return Err("创建 X11 窗口失败".to_string());
        }
        // 标记为「桌面」类型窗口：位于壁纸层、桌面图标之下。
        let prop = XInternAtom(
            display,
            b"_NET_WM_WINDOW_TYPE\0".as_ptr() as *const c_void,
            0,
        );
        let desktop = XInternAtom(
            display,
            b"_NET_WM_WINDOW_TYPE_DESKTOP\0".as_ptr() as *const c_void,
            0,
        );
        XChangeProperty(
            display,
            win,
            prop,
            XA_ATOM,
            32,
            PROP_MODE_REPLACE,
            &desktop as *const u64 as *const u8,
            1,
        );
        XMapWindow(display, win);
        XLowerWindow(display, win);
        XFlush(display);
        Ok((display, win))
    }

    fn spawn_mpv(mpv: &Path, win: XWindow, video: &Path) -> Result<Child, String> {
        Command::new(mpv)
            .arg(format!("--wid={win}"))
            .arg("--loop-file=inf")
            .arg("--no-audio")
            .arg("--no-osc")
            .arg("--no-input-default-bindings")
            .arg("--keep-open=yes")
            // 动态壁纸不是「正在观看的视频」：不要阻止系统息屏 / 休眠。
            .arg("--stop-screensaver=no")
            .arg("--really-quiet")
            .arg("--vo=gpu")
            .arg("--hwdec=auto-safe")
            .arg(video)
            .spawn()
            .map_err(|e| format!("启动 mpv 失败：{e}"))
    }

    pub fn set_live_wallpaper(video: &Path) -> Result<(), String> {
        if !video.is_file() {
            return Err(format!("视频文件不存在：{}", video.display()));
        }
        let mpv = super::find_mpv_local().ok_or_else(|| super::mpv_install_hint().to_string())?;
        stop()?;
        let (display, window) = unsafe { create_host_window() }?;
        let child = match spawn_mpv(&mpv, window, video) {
            Ok(c) => c,
            Err(e) => {
                unsafe {
                    XDestroyWindow(display, window);
                    XCloseDisplay(display);
                }
                return Err(e);
            }
        };
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
        *guard = Some(Host {
            display: display as usize,
            window,
            child,
            video: video.to_path_buf(),
        });
        Ok(())
    }

    pub fn mpv_available() -> bool {
        super::find_mpv_local().is_some()
    }

    pub fn ensure_mpv() -> Result<PathBuf, String> {
        super::ensure_mpv_shared()
    }

    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> {
        super::poster_frame_shared(video, out)
    }
}

/// macOS 动态壁纸宿主：用 Cocoa 建一个位于桌面层（`kCGDesktopWindowLevel`）的无边框
/// `NSWindow`，把 mpv 渲染进其 `contentView`。
#[cfg(target_os = "macos")]
mod macos {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::Mutex;

    /// 当前宿主：NSWindow + 其 contentView（NSView）+ mpv 子进程。指针存整数以规避 Send。
    struct Host {
        window: usize,
        view: usize,
        child: Child,
        video: PathBuf,
    }

    static HOST: Mutex<Option<Host>> = Mutex::new(None);

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSPoint {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSSize {
        width: f64,
        height: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSRect {
        origin: NSPoint,
        size: NSSize,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        /// `kCGDesktopWindowLevelKey` = 2。
        fn CGWindowLevelForKey(key: i32) -> i32;
    }

    pub fn supported() -> bool {
        true
    }

    pub fn active_video() -> Option<PathBuf> {
        let mut guard = HOST.lock().ok()?;
        if let Some(h) = guard.as_mut() {
            match h.child.try_wait() {
                Ok(Some(_)) => {
                    unsafe { destroy_window(h.window as *mut Object) };
                    *guard = None;
                }
                _ => return Some(h.video.clone()),
            }
        }
        None
    }

    pub fn stop() -> Result<(), String> {
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
        if let Some(mut h) = guard.take() {
            let _ = h.child.kill();
            let _ = h.child.wait();
            unsafe { destroy_window(h.window as *mut Object) };
        }
        Ok(())
    }

    unsafe fn destroy_window(window: *mut Object) {
        if !window.is_null() {
            let _: () = msg_send![window, orderOut: std::ptr::null::<Object>()];
            let _: () = msg_send![window, close];
        }
    }

    unsafe fn create_host_window() -> Result<(*mut Object, *mut Object), String> {
        // 确保 AppKit 已初始化（eframe 运行时已创建 NSApplication）。
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return Err("无法获取 NSApplication".to_string());
        }
        let screen: *mut Object = msg_send![class!(NSScreen), mainScreen];
        if screen.is_null() {
            return Err("无法获取 NSScreen".to_string());
        }
        let frame: NSRect = msg_send![screen, frame];
        let allocated: *mut Object = msg_send![class!(NSWindow), alloc];
        let window: *mut Object = msg_send![
            allocated,
            initWithContentRect: frame
            styleMask: 0usize
            backing: 2usize
            defer: false
        ];
        if window.is_null() {
            return Err("创建 NSWindow 失败".to_string());
        }
        // 放到桌面层、固定不随空间切换、忽略鼠标事件。
        let level = CGWindowLevelForKey(2) as isize;
        let _: () = msg_send![window, setLevel: level];
        let behavior: usize = 1 | 16; // CanJoinAllSpaces | Stationary
        let _: () = msg_send![window, setCollectionBehavior: behavior];
        let _: () = msg_send![window, setIgnoresMouseEvents: true];
        let _: () = msg_send![window, setReleasedWhenClosed: false];
        let _: () = msg_send![window, setHasShadow: false];
        let _: () = msg_send![window, orderFrontRegardless];
        let view: *mut Object = msg_send![window, contentView];
        Ok((window, view))
    }

    fn spawn_mpv(mpv: &Path, view: *mut Object, video: &Path) -> Result<Child, String> {
        Command::new(mpv)
            .arg(format!("--wid={}", view as usize))
            .arg("--loop-file=inf")
            .arg("--no-audio")
            .arg("--no-osc")
            .arg("--no-input-default-bindings")
            .arg("--keep-open=yes")
            // 动态壁纸不是「正在观看的视频」：不要阻止系统息屏 / 休眠。
            .arg("--stop-screensaver=no")
            .arg("--really-quiet")
            .arg("--vo=gpu")
            .arg("--hwdec=auto-safe")
            .arg(video)
            .spawn()
            .map_err(|e| format!("启动 mpv 失败：{e}"))
    }

    pub fn set_live_wallpaper(video: &Path) -> Result<(), String> {
        if !video.is_file() {
            return Err(format!("视频文件不存在：{}", video.display()));
        }
        let mpv = super::find_mpv_local().ok_or_else(|| super::mpv_install_hint().to_string())?;
        stop()?;
        let (window, view) = unsafe { create_host_window() }?;
        let child = match spawn_mpv(&mpv, view, video) {
            Ok(c) => c,
            Err(e) => {
                unsafe { destroy_window(window) };
                return Err(e);
            }
        };
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
        *guard = Some(Host {
            window: window as usize,
            view: view as usize,
            child,
            video: video.to_path_buf(),
        });
        Ok(())
    }

    pub fn mpv_available() -> bool {
        super::find_mpv_local().is_some()
    }

    pub fn ensure_mpv() -> Result<PathBuf, String> {
        super::ensure_mpv_shared()
    }

    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> {
        super::poster_frame_shared(video, out)
    }
}

/// Android 走系统动态壁纸通道；这里的宿主 API 仅用于让上层逻辑不依赖 mpv。
#[cfg(target_os = "android")]
mod android_imp {
    use std::path::{Path, PathBuf};

    pub fn supported() -> bool {
        true
    }
    pub fn set_live_wallpaper(_video: &Path) -> Result<(), String> {
        // Android 的动态壁纸经系统壁纸服务（`VideoWallpaperService`）设置，
        // 由 `android_jni::set_dynamic_wallpaper` 发起，不会走到这里。
        Err("Android 动态壁纸由系统壁纸服务处理".to_string())
    }
    pub fn stop() -> Result<(), String> {
        Ok(())
    }
    pub fn active_video() -> Option<PathBuf> {
        None
    }
    pub fn mpv_available() -> bool {
        true
    }
    pub fn ensure_mpv() -> Result<PathBuf, String> {
        Ok(PathBuf::new())
    }
    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> {
        // 系统 `MediaMetadataRetriever` 截帧（无需 mpv），用于锁屏海报 / 缩略图。
        crate::interfaces::android_jni::extract_video_poster(video, out)
    }
}

#[cfg(target_os = "android")]
pub use android_imp::{
    active_video, ensure_mpv, mpv_available, poster_frame, set_live_wallpaper, stop, supported,
};

/// 其他平台：不支持桌面动态壁纸宿主。
#[cfg(not(any(
    windows,
    target_os = "macos",
    all(unix, not(target_os = "macos")),
    target_os = "android"
)))]
mod unsupported {
    use std::path::{Path, PathBuf};

    pub fn supported() -> bool {
        false
    }
    pub fn set_live_wallpaper(_video: &Path) -> Result<(), String> {
        Err("当前平台暂不支持动态壁纸".to_string())
    }
    pub fn stop() -> Result<(), String> {
        Ok(())
    }
    pub fn active_video() -> Option<PathBuf> {
        None
    }
    pub fn mpv_available() -> bool {
        false
    }
    pub fn ensure_mpv() -> Result<PathBuf, String> {
        Err("当前平台暂不支持桌面动态壁纸".to_string())
    }
    pub fn poster_frame(_video: &Path, _out: &Path) -> Result<(), String> {
        Err("当前平台暂不支持视频截帧".to_string())
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::{Mutex, OnceLock};

    type Hwnd = isize;

    /// 当前宿主：桌面层窗口 + 播放它的 mpv 子进程 + IPC 管道名。
    struct Host {
        window: Hwnd,
        child: Child,
        video: PathBuf,
        ipc_pipe: String,
    }

    #[derive(Clone, Copy)]
    struct WindowsLiveOpts {
        backend: crate::infrastructure::config::LiveBackend,
        gpu: crate::infrastructure::config::LiveGpuMode,
        pause_on_occluded: bool,
    }

    impl Default for WindowsLiveOpts {
        fn default() -> Self {
            Self {
                backend: crate::infrastructure::config::LiveBackend::default(),
                gpu: crate::infrastructure::config::LiveGpuMode::default(),
                pause_on_occluded: true,
            }
        }
    }

    static HOST: Mutex<Option<Host>> = Mutex::new(None);
    static STUCK_MPV: Mutex<super::StuckProcessTracker<Child>> =
        Mutex::new(super::StuckProcessTracker::new());
    static LIVE_OPTS: Mutex<WindowsLiveOpts> = Mutex::new(WindowsLiveOpts {
        backend: crate::infrastructure::config::LiveBackend::MediaFoundation,
        gpu: crate::infrastructure::config::LiveGpuMode::HighPerformance,
        pause_on_occluded: true,
    });

    pub fn set_windows_options(
        backend: crate::infrastructure::config::LiveBackend,
        gpu: crate::infrastructure::config::LiveGpuMode,
        pause_on_occluded: bool,
    ) {
        if let Ok(mut opts) = LIVE_OPTS.lock() {
            opts.backend = backend;
            opts.gpu = gpu;
            opts.pause_on_occluded = pause_on_occluded;
        }
        crate::application::service::wallpaper::mf_live::update_runtime_options(pause_on_occluded);
    }

    fn windows_options() -> WindowsLiveOpts {
        LIVE_OPTS.lock().map(|g| *g).unwrap_or_default()
    }

    pub(super) fn backend_probe_report() -> String {
        let opts = windows_options();
        let mut s = format!(
            "动态壁纸后端: {:?}（显卡偏好={:?}，遮挡暂停={}）\n",
            opts.backend, opts.gpu, opts.pause_on_occluded
        );
        if let Some(info) = crate::application::service::wallpaper::mf_live::runtime_info() {
            s.push_str(&format!(
                "MF 运行状态 : gpu={:?}, adapter={}, format={}, paused={}\n",
                info.gpu_mode, info.adapter_name, info.pixel_format, info.paused_by_occlusion
            ));
        }
        if let Ok(mut stuck) = STUCK_MPV.lock() {
            let pids = stuck.active_pids();
            if !pids.is_empty() {
                let list = pids
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                s.push_str(&format!("卡死 mpv    : PID {list}\n"));
            }
        }
        s
    }

    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_CYVIRTUALSCREEN: i32 = 79;

    const WS_CHILD: u32 = 0x4000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const WM_CLOSE: u32 = 0x0010;
    const HWND_BOTTOM: isize = 1;
    /// 目标线程若「未响应」立即返回，别把调用线程（动态壁纸宿主线程）拖住。
    const SMTO_ABORTIFHUNG: u32 = 0x0002;
    const WM_SPAWN_WORKER: u32 = 0x052C;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    const CLASS_NAME: &str = "WallpaperRsLiveHost";

    pub fn supported() -> bool {
        true
    }

    /// 当前正在播放的动态壁纸（优先检查 Media Foundation 后端，再检查 mpv）。
    pub fn active_video() -> Option<PathBuf> {
        if let Some(v) = crate::application::service::wallpaper::mf_live::active_video() {
            return Some(v);
        }
        mpv_active_video()
    }

    fn mpv_active_video() -> Option<PathBuf> {
        let mut guard = HOST.lock().ok()?;
        if let Some(h) = guard.as_mut() {
            match h.child.try_wait() {
                Ok(Some(_)) => {
                    unsafe { destroy_window(h.window) };
                    *guard = None;
                }
                _ => return Some(h.video.clone()),
            }
        }
        None
    }

    fn mpv_ipc_pipe_name() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        format!(r"\\.\pipe\wallpaper-rs-live-{}-{seq}", std::process::id())
    }

    fn assign_to_kill_on_close_job(child: &Child) {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        static JOB: OnceLock<Option<isize>> = OnceLock::new();
        let job_handle = JOB.get_or_init(|| unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if ok == 0 {
                return None;
            }
            Some(job as isize)
        });
        if let Some(job) = *job_handle {
            unsafe {
                let _ = AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
            }
        }
    }

    fn send_ipc_command(
        pipe: &str,
        args: &[&str],
        wait_reply: bool,
        timeout: std::time::Duration,
    ) -> Result<(), String> {
        use std::io::{ErrorKind, Read, Write};
        use std::os::windows::io::AsRawHandle;
        use std::time::{Duration, Instant};
        use windows_sys::Win32::System::Pipes::PeekNamedPipe;

        const ERROR_PIPE_BUSY: i32 = 231;

        let pipe = pipe.to_string();
        let payload = super::build_ipc_command(args, 1);
        let (tx, rx) = std::sync::mpsc::channel();
        let deadline = Instant::now() + timeout;

        std::thread::spawn(move || {
            let result = (|| -> Result<(), String> {
                let mut file = loop {
                    match std::fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .open(&pipe)
                    {
                        Ok(f) => break f,
                        Err(e)
                            if Instant::now() < deadline
                                && (e.kind() == ErrorKind::NotFound
                                    || e.raw_os_error() == Some(ERROR_PIPE_BUSY)) =>
                        {
                            std::thread::sleep(Duration::from_millis(25));
                        }
                        Err(e) => return Err(format!("连接 mpv IPC 管道失败：{e}")),
                    }
                };
                file.write_all(payload.as_bytes())
                    .and_then(|()| file.flush())
                    .map_err(|e| format!("写入 mpv IPC 命令失败：{e}"))?;
                if !wait_reply {
                    return Ok(());
                }
                let mut pending = Vec::new();
                let mut buf = [0u8; 4096];
                while Instant::now() < deadline {
                    let mut available = 0u32;
                    let ok = unsafe {
                        PeekNamedPipe(
                            file.as_raw_handle() as _,
                            std::ptr::null_mut(),
                            0,
                            std::ptr::null_mut(),
                            &mut available,
                            std::ptr::null_mut(),
                        )
                    };
                    if ok == 0 {
                        return Err("mpv IPC 管道已断开".to_string());
                    }
                    if available == 0 {
                        std::thread::sleep(Duration::from_millis(15));
                        continue;
                    }
                    let want = (available as usize).min(buf.len());
                    let n = file
                        .read(&mut buf[..want])
                        .map_err(|e| format!("读取 mpv IPC 回复失败：{e}"))?;
                    if n == 0 {
                        return Err("mpv IPC 管道提前结束".to_string());
                    }
                    pending.extend_from_slice(&buf[..n]);
                    while let Some(pos) = pending.iter().position(|&b| b == b'\n') {
                        let line_bytes: Vec<u8> = pending.drain(..=pos).collect();
                        if let Ok(line) = std::str::from_utf8(&line_bytes) {
                            if let Some(reply) = super::parse_ipc_reply(line.trim_end(), 1) {
                                return reply;
                            }
                        }
                    }
                }
                Err("等待 mpv IPC 回复超时".to_string())
            })();
            let _ = tx.send(result);
        });

        while Instant::now() < deadline {
            crate::infrastructure::platform::power::pump_thread_messages();
            match rx.try_recv() {
                Ok(res) => return res,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    return Err("mpv IPC 通信线程意外退出".to_string());
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
        Err("mpv IPC 操作超时".to_string())
    }

    fn wait_child_pumping(child: &mut Child, timeout: std::time::Duration) -> bool {
        let deadline = std::time::Instant::now() + timeout;
        while std::time::Instant::now() < deadline {
            crate::infrastructure::platform::power::pump_thread_messages();
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => return true,
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(25)),
            }
        }
        !matches!(child.try_wait(), Ok(None))
    }

    fn shutdown_host(mut h: Host) {
        use std::time::Duration;
        let pid = h.child.id();
        // 先在宿主窗口仍存活时通过 IPC 发送 `quit`，让 mpv 正常释放 DXGI / GPU 资源；
        // 直接强杀或提前销毁父窗口容易触发显卡驱动退出锁死。
        if matches!(h.child.try_wait(), Ok(None)) {
            let _ = send_ipc_command(&h.ipc_pipe, &["quit"], false, Duration::from_millis(400));
            let _ = wait_child_pumping(&mut h.child, Duration::from_millis(1800));
        }
        if matches!(h.child.try_wait(), Ok(None)) {
            crate::application::service::report::note(&format!(
                "mpv.exe（PID {pid}）未在限时内响应 IPC quit，尝试强制结束"
            ));
            let _ = h.child.kill();
            let _ = wait_child_pumping(&mut h.child, Duration::from_secs(2));
        }
        unsafe { destroy_window(h.window) };
        if matches!(h.child.try_wait(), Ok(None)) {
            crate::application::service::report::note(&format!(
                "警告：mpv.exe（PID {pid}）强制结束后仍未退出（疑似卡在显卡驱动/内核态）"
            ));
            if let Ok(mut stuck) = STUCK_MPV.lock() {
                stuck.record(h.child);
            }
        }
    }

    fn stop_mpv() -> Result<(), String> {
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
        let host = guard.take();
        drop(guard);
        if let Some(h) = host {
            shutdown_host(h);
        }
        Ok(())
    }

    /// 停止动态壁纸：同时停掉 Media Foundation 后端与 mpv 宿主。
    pub fn stop() -> Result<(), String> {
        let r1 = crate::application::service::wallpaper::mf_live::stop();
        let r2 = stop_mpv();
        r1.and(r2)
    }

    /// 设为动态壁纸：默认先尝试 Windows 原生 Media Foundation + DirectComposition，
    /// 失败且本机有 mpv 时自动回退 mpv。回退期间保留存活的 mpv 宿主以便通过 IPC 复用。
    pub fn set_live_wallpaper(video: &Path) -> Result<(), String> {
        if !video.is_file() {
            return Err(format!("视频文件不存在：{}", video.display()));
        }
        let opts = windows_options();
        if opts.backend == crate::infrastructure::config::LiveBackend::MediaFoundation {
            match crate::application::service::wallpaper::mf_live::set_live_wallpaper(
                video,
                opts.gpu,
                opts.pause_on_occluded,
            ) {
                Ok(()) => {
                    let _ = stop_mpv();
                    return Ok(());
                }
                Err(e) => {
                    crate::application::service::report::note(&format!(
                        "Media Foundation 动态壁纸失败，准备尝试 mpv 回退：{e}"
                    ));
                    if find_mpv().is_none() {
                        return Err(format!("Media Foundation 动态壁纸失败：{e}"));
                    }
                }
            }
        } else {
            let _ = crate::application::service::wallpaper::mf_live::stop();
        }
        set_live_wallpaper_mpv(video)
    }

    fn set_live_wallpaper_mpv(video: &Path) -> Result<(), String> {
        let existing = {
            let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
            guard.take()
        };
        if let Some(mut h) = existing {
            let alive = matches!(h.child.try_wait(), Ok(None));
            let win_ok = unsafe { IsWindow(h.window) != 0 };
            if alive && win_ok {
                unsafe { sync_mpv_host_size(h.window) };
                let video_str = video.to_string_lossy();
                match send_ipc_command(
                    &h.ipc_pipe,
                    &["loadfile", &video_str, "replace"],
                    true,
                    std::time::Duration::from_secs(2),
                ) {
                    Ok(()) => {
                        h.video = video.to_path_buf();
                        let mut guard =
                            HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
                        *guard = Some(h);
                        return Ok(());
                    }
                    Err(e) => {
                        crate::application::service::report::note(&format!(
                            "复用 mpv（PID {}）切换视频失败，将重建宿主：{e}",
                            h.child.id()
                        ));
                    }
                }
            }
            shutdown_host(h);
        }

        if let Ok(mut stuck) = STUCK_MPV.lock() {
            if let Err(msg) = stuck.check_can_spawn() {
                crate::application::service::report::note(&msg);
                return Err(msg);
            }
        }

        let mpv = find_mpv().ok_or_else(|| {
            "未找到 mpv 播放器：请安装 mpv，或用环境变量 WALLPAPER_MPV 指定 mpv.exe 路径"
                .to_string()
        })?;
        let window = unsafe { create_host_window() }?;
        let ipc_pipe = mpv_ipc_pipe_name();
        let child = match spawn_mpv(&mpv, window, video, &ipc_pipe) {
            Ok(c) => c,
            Err(e) => {
                unsafe { destroy_window(window) };
                return Err(e);
            }
        };
        let mut guard = HOST.lock().map_err(|_| "动态壁纸状态锁失效".to_string())?;
        *guard = Some(Host {
            window,
            child,
            video: video.to_path_buf(),
            ipc_pipe,
        });
        Ok(())
    }

    /// 从视频中截取一帧作为静态海报图（PNG），用于「动态壁纸锁屏」。
    ///
    /// 用 mpv 抽取：`mpv --no-config --no-audio --o=<out> --frames=1 --start=<secs> <video>`。
    /// `--start` 跳过开头可能存在的黑帧；输出格式由 `--o` 的扩展名推断（`.png` → PNG）。
    pub fn poster_frame(video: &Path, out: &Path) -> Result<(), String> {
        if !video.is_file() {
            return Err(format!("视频文件不存在：{}", video.display()));
        }
        let mpv = find_mpv().ok_or_else(|| {
            "未找到 mpv 播放器：请安装 mpv，或用环境变量 WALLPAPER_MPV 指定 mpv.exe 路径"
                .to_string()
        })?;
        if let Some(dir) = out.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("创建海报目录失败：{e}"))?;
        }
        let _ = std::fs::remove_file(out);
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new(mpv);
        cmd.arg("--no-config")
            .arg("--no-audio")
            .arg("--no-osc")
            .arg("--no-input-default-bindings")
            .arg("--keep-open=no")
            .arg("--idle=no")
            .arg("--hwdec=no")
            .arg(format!("--o={}", out.display()))
            .arg("--frames=1")
            .arg("--start=1.0")
            .arg(video);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let mut child = cmd.spawn().map_err(|e| format!("启动 mpv 失败：{e}"))?;
        // 部分 mpv 版本/文件在写完首帧后不会自行退出（会一直挂着），因此不能无限
        // `wait()`：改为轮询输出文件，出现且大小稳定即视为成功，随后结束 mpv；另有
        // 总超时兜底，保证永不卡死。
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let mut last_len = 0u64;
        let mut stable = 0u32;
        loop {
            if let Ok(meta) = std::fs::metadata(out) {
                let len = meta.len();
                stable = if len > 0 && len == last_len {
                    stable + 1
                } else {
                    0
                };
                last_len = len;
                if stable >= 3 {
                    break;
                }
            }
            if let Ok(Some(_)) = child.try_wait() {
                break;
            }
            if std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        let _ = child.kill();
        let wait_deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < wait_deadline {
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => break,
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        if out.is_file() {
            Ok(())
        } else {
            Err("截取视频帧失败（mpv 未在限时内输出图片）".to_string())
        }
    }

    /// 在桌面层创建铺满虚拟桌面的无边框子窗口。
    ///
    /// 依次尝试候选父窗口：经典 `WorkerW` 图标层 → `Progman` 桌面窗口，用第一个
    /// 创建成功的。部分系统（如 Win11 24H2，桌面图标直接由 `Progman` 承载）不允许
    /// 跨进程把子窗口挂到 `WorkerW`（返回「拒绝访问」），但 `Progman` 可以，因此
    /// 不能写死为 `WorkerW`。创建成功后把窗口压到同级最底部——位于桌面图标之下，
    /// 只在壁纸上显示，不遮挡图标。
    unsafe fn create_host_window() -> Result<Hwnd, String> {
        create_host_window_ex(0)
    }

    pub unsafe fn create_host_window_ex(extra_ex_style: u32) -> Result<Hwnd, String> {
        spawn_worker();
        let inst = GetModuleHandleW(std::ptr::null());
        ensure_class(inst);
        let class = to_wide(CLASS_NAME);
        let mut parents: Vec<Hwnd> = Vec::new();
        if let Some(wk) = classic_workerw() {
            parents.push(wk);
        }
        let progman = progman_window();
        if progman != 0 {
            parents.push(progman);
        }
        let mut last = std::io::Error::from_raw_os_error(0);
        for parent in parents {
            // A child window is clipped to its parent's client area. Using the
            // virtual-screen metrics here left the right/bottom cut off when the
            // desktop parent did not start at (0, 0) or had a different client
            // size (mixed-DPI / multi-monitor layouts).
            let (w, h) = parent_client_size(parent);
            let hwnd = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | extra_ex_style,
                class.as_ptr(),
                class.as_ptr(),
                WS_CHILD | WS_VISIBLE,
                0,
                0,
                w,
                h,
                parent,
                0,
                inst,
                std::ptr::null_mut(),
            );
            if hwnd != 0 {
                // 关键：把宿主窗口插到「桌面图标层」的正下方——位于壁纸之上、图标之下。
                // 不能直接压到同级最底部（HWND_BOTTOM）：Win11 上桌面壁纸由 Progman
                // 的同级 WorkerW 绘制，压到底部会被壁纸盖住——mpv 明明在跑、桌面却看不到
                // 动态壁纸（即「轮播动态壁纸不生效 / 原视频不可用」）。经典方案里父窗口
                // 本身就是图标后的 WorkerW，找不到 SHELLDLL_DefView，退回底部即可。
                let icons = FindWindowExW(
                    parent,
                    0,
                    to_wide("SHELLDLL_DefView").as_ptr(),
                    std::ptr::null(),
                );
                let insert_after = if icons != 0 {
                    icons as *mut c_void
                } else {
                    HWND_BOTTOM as *mut c_void
                };
                SetWindowPos(
                    hwnd as *mut c_void,
                    insert_after,
                    0,
                    0,
                    w,
                    h,
                    SWP_NOACTIVATE,
                );
                return Ok(hwnd);
            }
            last = std::io::Error::last_os_error();
        }
        Err(format!("创建动态壁纸窗口失败：{last}"))
    }

    /// Client size of the desktop parent window, in the parent's coordinate
    /// space. Falls back to the virtual-screen bounds if the OS returns an empty
    /// rectangle (for example while Explorer is restarting).
    unsafe fn parent_client_size(parent: Hwnd) -> (i32, i32) {
        let mut rect = Rect::default();
        if GetClientRect(parent, &mut rect) != 0 {
            let width = (rect.right - rect.left).max(1);
            let height = (rect.bottom - rect.top).max(1);
            if width > 1 && height > 1 {
                return (width, height);
            }
        }
        (
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
        )
    }

    unsafe fn sync_mpv_host_size(hwnd: Hwnd) {
        let parent = GetParent(hwnd);
        if parent == 0 {
            return;
        }
        let (w, h) = parent_client_size(parent);
        let mut cur = Rect::default();
        if GetClientRect(hwnd, &mut cur) != 0
            && (cur.right - cur.left) == w
            && (cur.bottom - cur.top) == h
        {
            return;
        }
        SetWindowPos(
            hwnd as *mut c_void,
            std::ptr::null_mut(),
            0,
            0,
            w,
            h,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
    }

    pub unsafe fn destroy_host_window(hwnd: Hwnd) {
        destroy_window(hwnd);
    }

    unsafe fn destroy_window(hwnd: Hwnd) {
        if hwnd != 0 && IsWindow(hwnd) != 0 && DestroyWindow(hwnd) == 0 {
            // 跨线程销毁（如 `hard_exit`）会失败，改发 WM_CLOSE 给所属线程处理。
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }

    /// 注册窗口类（进程内只注册一次）。
    fn ensure_class(inst: Hwnd) {
        static READY: OnceLock<()> = OnceLock::new();
        READY.get_or_init(|| unsafe {
            let class = to_wide(CLASS_NAME);
            let mut wc: WndClassExW = std::mem::zeroed();
            wc.cb_size = std::mem::size_of::<WndClassExW>() as u32;
            wc.lpfn_wndproc = Some(wnd_proc);
            wc.h_instance = inst;
            wc.lpsz_class_name = class.as_ptr();
            RegisterClassExW(&wc);
        });
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    /// 让 `Progman` 生成/刷新 `WorkerW`（经典桌面图标层的宿主）。
    unsafe fn spawn_worker() {
        let progman = progman_window();
        if progman != 0 {
            let mut res: usize = 0;
            // 用 SMTO_ABORTIFHUNG + 短超时：Explorer 卡住时立刻返回，不再等满 1 秒
            // （这是「切到动态壁纸瞬间未响应」的旧来源之一）。
            SendMessageTimeoutW(
                progman,
                WM_SPAWN_WORKER,
                0,
                0,
                SMTO_ABORTIFHUNG,
                300,
                &mut res,
            );
        }
    }

    /// 经典方案：`SHELLDLL_DefView` 所在窗口「之后」的同级 `WorkerW`（图标层宿主）。
    unsafe fn classic_workerw() -> Option<Hwnd> {
        let mut found: Hwnd = 0;
        EnumWindows(Some(enum_proc), &mut found as *mut Hwnd as isize);
        (found != 0).then_some(found)
    }

    /// 桌面窗口 `Progman`：跨进程挂子窗口最兼容的宿主。
    unsafe fn progman_window() -> Hwnd {
        FindWindowW(to_wide("Progman").as_ptr(), std::ptr::null())
    }

    unsafe extern "system" fn enum_proc(top: Hwnd, lparam: isize) -> i32 {
        let out = lparam as *mut Hwnd;
        let defview = FindWindowExW(
            top,
            0,
            to_wide("SHELLDLL_DefView").as_ptr(),
            std::ptr::null(),
        );
        if defview != 0 {
            let worker = FindWindowExW(0, top, to_wide("WorkerW").as_ptr(), std::ptr::null());
            if worker != 0 {
                *out = worker;
                return 0; // 找到即停止枚举
            }
        }
        1
    }

    /// 查找 mpv：环境变量 → PATH → 常见安装目录。
    fn find_mpv() -> Option<PathBuf> {
        if let Ok(p) = std::env::var("WALLPAPER_MPV") {
            let pb = PathBuf::from(p);
            if pb.is_file() {
                return Some(pb);
            }
        }
        // 随程序捆绑的 mpv：`<exe 所在目录>/mpv/mpv.exe` 或同目录的 `mpv.exe`。
        // 便携包把 mpv 放在 exe 旁边的 `mpv/` 子目录，优先于系统 PATH 使用。
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let bundled = dir.join("mpv").join("mpv.exe");
                if bundled.is_file() {
                    return Some(bundled);
                }
                let sibling = dir.join("mpv.exe");
                if sibling.is_file() {
                    return Some(sibling);
                }
            }
        }
        if let Some(p) = which_in_path("mpv.exe") {
            return Some(p);
        }
        let mut cands: Vec<PathBuf> = Vec::new();
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let local = PathBuf::from(local);
            cands.push(local.join("Programs").join("mpv").join("mpv.exe"));
            cands.push(
                local
                    .join("Microsoft")
                    .join("WinGet")
                    .join("Links")
                    .join("mpv.exe"),
            );
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            cands.push(
                PathBuf::from(profile)
                    .join("scoop")
                    .join("shims")
                    .join("mpv.exe"),
            );
        }
        cands.push(PathBuf::from(r"C:\Program Files\mpv\mpv.exe"));
        cands.push(PathBuf::from(r"C:\Program Files (x86)\mpv\mpv.exe"));
        cands.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin\mpv.exe"));
        if let Some(p) = cands.into_iter().find(|p| p.is_file()) {
            return Some(p);
        }
        // 按需下载的 mpv 缓存（见 ensure_mpv）：已解压到用户缓存目录时直接使用。
        if let Some(p) = cached_mpv() {
            return Some(p);
        }
        None
    }

    /// 缓存的 mpv 目录：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime`。
    fn mpv_cache_dir() -> Option<PathBuf> {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))?;
        Some(base.join("wallpaper-rs").join("mpv-runtime"))
    }

    fn mpv_in(dir: &Path) -> Option<PathBuf> {
        [dir.join("mpv.exe"), dir.join("mpv").join("mpv.exe")]
            .into_iter()
            .find(|p| p.is_file())
    }

    fn current_tag(dir: &Path) -> Option<String> {
        let tag = std::fs::read_to_string(dir.join("current.txt")).ok()?;
        let tag = tag.trim();
        (!tag.is_empty()
            && tag.len() <= 32
            && tag
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
        .then(|| tag.to_string())
    }

    fn set_current_tag(dir: &Path, tag: &str) -> Result<(), String> {
        let part = dir.join("current.txt.part");
        std::fs::write(&part, tag).map_err(|e| format!("写入 mpv 版本标记失败：{e}"))?;
        if dir.join("current.txt").exists() {
            let _ = std::fs::remove_file(dir.join("current.txt"));
        }
        std::fs::rename(&part, dir.join("current.txt"))
            .map_err(|e| format!("更新 mpv 版本标记失败：{e}"))
    }

    /// 之前由 [`ensure_mpv`] 下载并解压好的 mpv（若存在）。
    fn cached_mpv() -> Option<PathBuf> {
        let dir = mpv_cache_dir()?;
        if let Some(tag) = current_tag(&dir) {
            if let Some(p) = mpv_in(&dir.join(tag)) {
                return Some(p);
            }
        }
        // 兼容旧版直接解压到缓存根目录的布局。
        mpv_in(&dir)
    }

    /// mpv 是否已就绪（本机已安装、PATH 中可用，或已下载到缓存）。
    pub fn mpv_available() -> bool {
        find_mpv().is_some()
    }

    /// 确保有可用的 mpv：本机已安装则直接返回；否则从多个候选地址（官方直连 + 多个
    /// GitHub 加速镜像，见 [`mpv_download_urls`]）下载便携版并解压到版本化缓存目录
    /// （`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`），不随安装包分发。
    /// 已有缓存时立即返回，并在后台检查最新发行版；新版本下载、校验、解压成功后才
    /// 原子切换 `current.txt`，下次启动使用新版本并清理旧目录。
    ///
    /// **阻塞调用**（含网络下载与解压），应在后台线程中执行。
    pub fn ensure_mpv() -> Result<PathBuf, String> {
        if let Some(p) = find_mpv() {
            // 仅更新「由本应用下载并管理」的缓存。用户已有系统 mpv 时直接复用，
            // 不再为了“检查更新”额外下载一份 30 MB 的副本。
            if cached_mpv().is_some() {
                if let Some(root) = mpv_cache_dir() {
                    spawn_cached_update(root);
                }
            }
            return Ok(p);
        }
        let root = mpv_cache_dir().ok_or_else(|| "无法确定 mpv 缓存目录".to_string())?;
        std::fs::create_dir_all(&root).map_err(|e| format!("创建 mpv 缓存目录失败：{e}"))?;
        let release = resolve_mpv_release();
        let archive = root.join(format!("mpv-download-{}.7z", std::process::id()));
        // 先并发探测各地址的响应速度，挑最快的那个下载；其余作为兜底。
        let urls = order_by_speed(mpv_download_urls(&release.url));
        download_from_any(&urls, &archive, &release.sha256)?;
        install_mpv_release(&root, &release.tag, &archive)?;
        let _ = std::fs::remove_file(&archive);
        cached_mpv().ok_or_else(|| "下载完成但未找到 mpv.exe".to_string())
    }

    struct MpvRelease {
        tag: String,
        url: String,
        /// GitHub Release API 提供的 SHA-256；代理镜像无法篡改这个值。
        sha256: String,
    }

    /// 解析便携 mpv 的最新发行版：优先使用 GitHub API 直连，失败后才并发尝试
    /// 加速代理，全部失败时回退到内置的固定版本和哈希。只接受 x86_64 普通版
    /// `.7z`，排除 `-v3-` 变体以保证老 CPU 兼容。
    fn resolve_mpv_release() -> MpvRelease {
        const FALLBACK_TAG: &str = "20261111";
        const FALLBACK_SHA256: &str =
            "f259b5fd4b5c395617c948a4fadcdf55bba1c5282fb7c13e88626b3f71072baf";
        const FALLBACK_URL: &str = "https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261111/mpv-x86_64-20261111-git-bcde6b93cc.7z";
        const API: &str =
            "https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest";

        if let Some(release) = query_mpv_release(API) {
            return release;
        }

        let (tx, rx) = std::sync::mpsc::channel();
        for prefix in crate::infrastructure::config::mirrors::GITHUB_PROXIES {
            let url = format!("{prefix}{API}");
            let tx = tx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(query_mpv_release(&url));
            });
        }
        drop(tx);
        rx.into_iter()
            .flatten()
            .next()
            .unwrap_or_else(|| MpvRelease {
                tag: FALLBACK_TAG.to_string(),
                url: FALLBACK_URL.to_string(),
                sha256: FALLBACK_SHA256.to_string(),
            })
    }

    fn query_mpv_release(api: &str) -> Option<MpvRelease> {
        let value = crate::infrastructure::config::mirrors::fetch_github_json(
            api,
            concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")),
            std::time::Duration::from_secs(8),
            2 * 1024 * 1024,
        )?;
        let tag = value.get("tag_name")?.as_str()?.to_string();
        let asset = value.get("assets")?.as_array()?.iter().find(|asset| {
            asset
                .get("name")
                .and_then(|value| value.as_str())
                .is_some_and(|name| {
                    name.starts_with("mpv-x86_64-")
                        && name.ends_with(".7z")
                        && !name.contains("-v3-")
                })
        })?;
        let url = asset.get("browser_download_url")?.as_str()?;
        if !url.starts_with("https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/") {
            return None;
        }
        let sha256 = asset
            .get("digest")?
            .as_str()?
            .strip_prefix("sha256:")?
            .to_ascii_lowercase();
        if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        Some(MpvRelease {
            tag,
            url: url.to_string(),
            sha256,
        })
    }

    /// mpv 的候选下载地址列表：
    /// 1. 环境变量 `WALLPAPER_MPV_URL` 指定的自定义地址（若设置）；
    /// 2. 多个 GitHub 加速镜像（同一个文件的代理地址）；
    /// 3. 官方直连地址。
    ///
    /// 这里只给出候选集合；实际下载前会由 [`order_by_speed`] **并发测速**，
    /// 按「最快 → 最慢」排序，优先用最快的地址下载，失败再顺次回退。
    fn mpv_download_urls(direct: &str) -> Vec<String> {
        let mut urls: Vec<String> = Vec::new();
        for name in ["WALLPAPER_MPV_URLS", "WALLPAPER_MPV_URL"] {
            if let Ok(list) = std::env::var(name) {
                for url in list.split([',', ';', '\n', '\r', ' ', '\t']) {
                    let url = url.trim();
                    if !url.is_empty() && !urls.iter().any(|existing| existing == url) {
                        urls.push(url.to_string());
                    }
                }
            }
        }
        // 镜像前缀 + 原始地址（这些代理站点会把请求转发到 GitHub）。
        for p in crate::infrastructure::config::mirrors::GITHUB_PROXIES {
            urls.push(format!("{p}{direct}"));
        }
        // 官方直连兜底。
        urls.push(direct.to_string());
        urls
    }

    /// 探测单个地址的速度：发一个只取前 4 KB 的 Range 请求，返回「从发起请求到
    /// 收完这一小段」的耗时。只有当返回内容确实是 mpv 的 7z 开头（魔数校验通过）
    /// 才视为可用；超时 / 出错 / 返回错误页都返回 `None`。
    fn probe_speed(url: &str) -> Option<std::time::Duration> {
        use std::io::Read;
        let agent = ureq::AgentBuilder::new()
            .user_agent("wallpaper-rs")
            .timeout_connect(std::time::Duration::from_secs(6))
            .timeout_read(std::time::Duration::from_secs(8))
            .build();
        let t0 = std::time::Instant::now();
        let resp = agent.get(url).set("Range", "bytes=0-4095").call().ok()?;
        let mut buf = Vec::new();
        resp.into_reader().take(4096).read_to_end(&mut buf).ok()?;
        (buf.len() >= 6 && buf[..6] == [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]).then(|| t0.elapsed())
    }

    /// 并发探测所有候选地址，按速度从快到慢排序返回。探测失败的地址（可能只是
    /// 瞬时抖动或不允许 Range）排在最后，仍作为下载兜底。
    fn order_by_speed(urls: Vec<String>) -> Vec<String> {
        if urls.len() <= 1 {
            return urls;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        for (i, u) in urls.iter().enumerate() {
            let u = u.clone();
            let tx = tx.clone();
            std::thread::spawn(move || {
                let _ = tx.send((i, probe_speed(&u)));
            });
        }
        drop(tx);
        let mut ok: Vec<(usize, std::time::Duration)> = Vec::new();
        let mut bad: Vec<usize> = Vec::new();
        for (i, d) in rx {
            match d {
                Some(dt) => ok.push((i, dt)),
                None => bad.push(i),
            }
        }
        ok.sort_by_key(|(_, dt)| *dt);
        let mut out: Vec<String> = ok.into_iter().map(|(i, _)| urls[i].clone()).collect();
        for i in bad {
            out.push(urls[i].clone());
        }
        out
    }

    /// 依次尝试 `urls` 中的地址下载到 `dest`，任意一个成功即返回。
    fn download_from_any(urls: &[String], dest: &Path, sha256: &str) -> Result<(), String> {
        if urls.is_empty() {
            return Err("没有可用的 mpv 下载地址".to_string());
        }
        let mut last = String::new();
        for url in urls {
            match download_file(url, dest, sha256) {
                Ok(()) => {
                    // 某些镜像在出错时会返回 HTTP 200 的错误页；只认真正是 7z 的内容。
                    if is_7z(dest) {
                        return Ok(());
                    }
                    last = format!("下载内容不是有效的 7z 压缩包（{url}）");
                    let _ = std::fs::remove_file(dest);
                }
                Err(e) => {
                    // 清掉半截文件，避免影响下一次尝试。
                    let _ = std::fs::remove_file(dest.with_extension("part"));
                    last = e;
                }
            }
        }
        Err(format!("所有 mpv 下载地址均失败（最后错误：{last}）"))
    }

    /// 解压到独立暂存目录，确认 `mpv.exe` 存在后再整体改名到版本目录，最后原子
    /// 更新 `current.txt`。任何一步失败都不会破坏当前正在使用的旧版本。
    fn install_mpv_release(root: &Path, tag: &str, archive: &Path) -> Result<(), String> {
        if tag.is_empty()
            || tag.len() > 32
            || !tag
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return Err("mpv 版本号异常，拒绝解压".to_string());
        }
        let stage = root.join(format!(".stage-{}-{tag}", std::process::id()));
        if stage.exists() {
            std::fs::remove_dir_all(&stage).map_err(|e| format!("清理暂存目录失败：{e}"))?;
        }
        std::fs::create_dir_all(&stage).map_err(|e| format!("创建暂存目录失败：{e}"))?;
        extract_7z(archive, &stage)?;
        trim_mpv_dir(&stage);
        if mpv_in(&stage).is_none() {
            let _ = std::fs::remove_dir_all(&stage);
            return Err("下载的 mpv 包中未找到 mpv.exe".to_string());
        }

        let final_dir = root.join(tag);
        if final_dir.exists() && mpv_in(&final_dir).is_some() {
            let _ = std::fs::remove_dir_all(&stage);
        } else {
            if final_dir.exists() {
                std::fs::remove_dir_all(&final_dir)
                    .map_err(|e| format!("清理损坏的 mpv 版本目录失败：{e}"))?;
            }
            std::fs::rename(&stage, &final_dir).map_err(|e| format!("启用新 mpv 版本失败：{e}"))?;
        }
        set_current_tag(root, tag)?;
        cleanup_old_mpv(root, tag);
        Ok(())
    }

    fn trim_mpv_dir(dir: &Path) {
        // 只保留运行所需文件，删掉文档 / 安装脚本 / 更新器，省空间。
        for junk in [
            "doc",
            "installer",
            "mpv-register.bat",
            "mpv-unregister.bat",
            "updater.bat",
        ] {
            let p = dir.join(junk);
            if p.is_dir() {
                let _ = std::fs::remove_dir_all(&p);
            } else {
                let _ = std::fs::remove_file(&p);
            }
        }
    }

    fn cleanup_old_mpv(root: &Path, current: &str) {
        let Ok(entries) = std::fs::read_dir(root) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == current || name.starts_with(".stage-") || !entry.path().is_dir() {
                continue;
            }
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }

    /// 后台检查并更新已下载的 mpv。每个进程最多触发一次；不阻塞播放，下载失败时
    /// 继续使用旧版本。
    fn spawn_cached_update(root: PathBuf) {
        use std::sync::atomic::{AtomicBool, Ordering};
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::AcqRel) {
            return;
        }
        std::thread::spawn(move || {
            let release = resolve_mpv_release();
            if current_tag(&root)
                .as_deref()
                .is_some_and(|installed| installed >= release.tag.as_str())
            {
                return;
            }
            let archive = root.join(format!("mpv-update-{}.7z", std::process::id()));
            let urls = order_by_speed(mpv_download_urls(&release.url));
            if download_from_any(&urls, &archive, &release.sha256).is_ok()
                && install_mpv_release(&root, &release.tag, &archive).is_ok()
            {
                crate::application::service::report::note(&format!("mpv 已更新到 {}", release.tag));
            }
            let _ = std::fs::remove_file(&archive);
        });
    }

    /// 判断文件是否为 7z 压缩包（魔数 `37 7A BC AF 27 1C`）。
    fn is_7z(path: &Path) -> bool {
        use std::io::Read;
        let mut buf = [0u8; 6];
        match std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut buf)) {
            Ok(()) => buf == [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C],
            Err(_) => false,
        }
    }

    /// 下载 `url` 到 `dest`（先写 `.part` 再改名，避免半截文件被误用）。
    fn download_file(url: &str, dest: &Path, expected_sha256: &str) -> Result<(), String> {
        use sha2::{Digest, Sha256};

        const MAX_MPV_BYTES: u64 = 128 * 1024 * 1024;
        // 用「单次读取超时」而非「整体超时」：慢速网络下 30 MB 可能要十几分钟，
        // 整体超时会把正常下载也掐断；只在数据停滞（单次读取超时）时才算失败。
        let agent = ureq::AgentBuilder::new()
            .user_agent("wallpaper-rs")
            .timeout_connect(std::time::Duration::from_secs(30))
            .timeout_read(std::time::Duration::from_secs(120))
            .timeout(std::time::Duration::from_secs(3600))
            .build();
        let resp = agent
            .get(url)
            .call()
            .map_err(|e| format!("下载 mpv 失败：{e}"))?;
        let tmp = dest.with_extension("part");
        let result = (|| -> Result<(), String> {
            use std::io::Write;

            let mut reader = resp.into_reader();
            let mut file =
                std::fs::File::create(&tmp).map_err(|e| format!("创建下载文件失败：{e}"))?;
            let mut hasher = Sha256::new();
            let mut total = 0u64;
            let mut buf = [0u8; 64 * 1024];
            loop {
                let n = std::io::Read::read(&mut reader, &mut buf)
                    .map_err(|e| format!("读取下载文件失败：{e}"))?;
                if n == 0 {
                    break;
                }
                total = total.saturating_add(n as u64);
                if total > MAX_MPV_BYTES {
                    return Err("mpv 安装包超过 128 MiB 上限，已拒绝".to_string());
                }
                file.write_all(&buf[..n])
                    .map_err(|e| format!("写入下载文件失败：{e}"))?;
                hasher.update(&buf[..n]);
            }
            file.flush().map_err(|e| format!("写入下载文件失败：{e}"))?;
            drop(file);
            let got = format!("{:x}", hasher.finalize());
            if !got.eq_ignore_ascii_case(expected_sha256) {
                return Err(format!(
                    "mpv 安装包 SHA-256 校验失败（得到 {got}），可能是镜像被篡改或内容已更新"
                ));
            }
            std::fs::rename(&tmp, dest).map_err(|e| format!("保存下载文件失败：{e}"))?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result
    }

    /// 用系统自带的 `tar.exe`（bsdtar / libarchive，Windows 10 1803+ 内置，支持 7z）
    /// 解压 `.7z` 到 `dir`。
    fn extract_7z(archive: &Path, dir: &Path) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new("tar");
        cmd.arg("-xf").arg(archive).arg("-C").arg(dir);
        cmd.creation_flags(CREATE_NO_WINDOW);
        let status = cmd
            .status()
            .map_err(|e| format!("调用系统 tar 解压失败：{e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err("解压 mpv 失败（系统 tar 无法处理该压缩包）".to_string())
        }
    }

    fn which_in_path(exe: &str) -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path)
            .map(|d| d.join(exe))
            .find(|p| p.is_file())
    }

    /// 用 mpv 把 `video` 循环渲染进 `window`，并启用命名管道 IPC 以便切换视频时复用进程。
    fn spawn_mpv(mpv: &Path, window: Hwnd, video: &Path, ipc_pipe: &str) -> Result<Child, String> {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new(mpv);
        cmd.arg("--no-config")
            .arg(format!("--wid={window}"))
            .arg(format!("--input-ipc-server={ipc_pipe}"))
            .arg("--loop-file=inf")
            .arg("--no-audio")
            .arg("--no-osc")
            .arg("--no-input-default-bindings")
            .arg("--no-border")
            .arg("--keep-open=yes")
            // 动态壁纸不是「正在观看的视频」：不要阻止系统息屏 / 休眠。
            .arg("--stop-screensaver=no")
            .arg("--really-quiet")
            .arg("--vo=gpu")
            .arg("--hwdec=auto-safe")
            .arg("--force-window=yes")
            // Fit the complete frame into the host. User/global mpv profiles
            // could otherwise enable panscan/zoom and crop the wallpaper.
            .arg("--keepaspect=yes")
            .arg("--panscan=0")
            .arg("--video-zoom=0")
            .arg("--video-aspect-override=no")
            .arg("--background-color=#000000")
            .arg(video);
        cmd.creation_flags(CREATE_NO_WINDOW);
        // 诊断用：设置 `WALLPAPER_MPV_LOG` 可让 mpv 把日志写入该文件。
        // （mpv.exe 是 GUI 子系统程序，默认无 stdout/stderr，必须用 --log-file。）
        if let Ok(log) = std::env::var("WALLPAPER_MPV_LOG") {
            cmd.arg(format!("--log-file={log}"));
        }
        let child = cmd.spawn().map_err(|e| format!("启动 mpv 失败：{e}"))?;
        assign_to_kill_on_close_job(&child);
        Ok(child)
    }

    /// 生成以 NUL 结尾的 UTF-16 字符串。
    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wndproc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: isize,
        h_icon: isize,
        h_cursor: isize,
        hbr_background: isize,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: isize,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class: *const u16, window: *const u16) -> Hwnd;
        fn FindWindowExW(
            parent: Hwnd,
            child_after: Hwnd,
            class: *const u16,
            window: *const u16,
        ) -> Hwnd;
        fn EnumWindows(
            cb: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>,
            lparam: isize,
        ) -> i32;
        fn SendMessageTimeoutW(
            hwnd: Hwnd,
            msg: u32,
            wparam: usize,
            lparam: isize,
            flags: u32,
            timeout: u32,
            out: *mut usize,
        ) -> isize;
        fn CreateWindowExW(
            ex_style: u32,
            class: *const u16,
            name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Hwnd,
            menu: isize,
            inst: isize,
            param: *mut c_void,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn GetParent(hwnd: Hwnd) -> Hwnd;
        fn SetWindowPos(
            hwnd: *mut c_void,
            insert_after: *mut c_void,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            flags: u32,
        ) -> i32;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        fn GetSystemMetrics(index: i32) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn IsWindow(hwnd: Hwnd) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::Duration;

        /// 端到端冒烟：把 `WALLPAPER_TEST_MP4` 指向的视频设为动态壁纸，确认「宿主窗口 +
        /// mpv 子进程」能正常起停。需要本机已安装 mpv 且处于交互式桌面会话，故默认
        /// `#[ignore]`，手动运行：
        ///   $env:WALLPAPER_TEST_MP4="D:\..\sample.mp4"; cargo test --lib livewall_roundtrip -- --ignored --nocapture
        #[test]
        #[ignore]
        fn livewall_roundtrip() {
            let video = std::env::var("WALLPAPER_TEST_MP4")
                .expect("先设置 WALLPAPER_TEST_MP4 指向一个 .mp4 文件");
            let video = PathBuf::from(video);
            assert!(video.is_file(), "视频不存在：{}", video.display());
            assert!(supported(), "当前平台不支持动态壁纸");

            set_live_wallpaper(&video).expect("set_live_wallpaper 失败");
            std::thread::sleep(Duration::from_secs(3));
            let active = active_video();
            eprintln!("active_video（设置后）= {active:?}");
            assert_eq!(active.as_deref(), Some(video.as_path()));

            // 让 mpv 播放几秒，便于肉眼确认桌面图标层之下确有画面。
            std::thread::sleep(Duration::from_secs(6));
            stop().expect("stop 失败");
            assert!(active_video().is_none(), "停止后应无活动动态壁纸");
            eprintln!("live wallpaper roundtrip OK");
        }

        /// 解压 `.7z` 的离线冒烟：先把 `WALLPAPER_TEST_7Z` 指向便携 mpv 压缩包，再
        ///   cargo test --lib extract_7z_smoke -- --ignored --nocapture
        #[test]
        #[ignore]
        fn extract_7z_smoke() {
            let z = std::env::var("WALLPAPER_TEST_7Z").expect("先设置 WALLPAPER_TEST_7Z");
            let dir = std::env::temp_dir().join("wprs_extract_smoke");
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            extract_7z(Path::new(&z), &dir).expect("解压失败");
            assert!(dir.join("mpv.exe").is_file(), "解压后应存在 mpv.exe");
            eprintln!("extract 7z OK -> {}", dir.display());
        }

        /// 下载 + 解压 mpv 的端到端冒烟（走网络，默认 `#[ignore]`）：可先用
        /// `WALLPAPER_TEST_CACHE` 指定一个干净的缓存目录，再
        ///   cargo test --lib ensure_mpv_smoke -- --ignored --nocapture
        #[test]
        #[ignore]
        fn ensure_mpv_smoke() {
            if let Ok(dir) = std::env::var("WALLPAPER_TEST_CACHE") {
                std::env::set_var("LOCALAPPDATA", &dir);
            }
            std::env::remove_var("WALLPAPER_MPV");
            let p = ensure_mpv().expect("ensure_mpv 失败");
            let len = p.metadata().map(|m| m.len()).unwrap_or(0);
            eprintln!("mpv = {}（{} 字节）", p.display(), len);
            assert!(p.is_file(), "应得到可用的 mpv.exe");
        }

        /// 测速排序冒烟（只发小 Range 请求，不解压）：打印各候选地址的探测结果与排序。
        ///   cargo test --lib order_by_speed_smoke -- --ignored --nocapture
        #[test]
        #[ignore]
        fn order_by_speed_smoke() {
            let release = resolve_mpv_release();
            let urls = mpv_download_urls(&release.url);
            for u in &urls {
                eprintln!("probe {:>8?}  {}", probe_speed(u), u);
            }
            let ordered = order_by_speed(urls);
            eprintln!("--- 排序后（最快在前）---");
            for (i, u) in ordered.iter().enumerate() {
                eprintln!("{}: {}", i + 1, u);
            }
        }

        #[test]
        fn mpv_ipc_pipe_name_is_unique_and_well_formed() {
            let a = mpv_ipc_pipe_name();
            let b = mpv_ipc_pipe_name();
            assert_ne!(a, b);
            assert!(a.starts_with(r"\\.\pipe\wallpaper-rs-live-"));
            assert!(b.starts_with(r"\\.\pipe\wallpaper-rs-live-"));
        }
    }
}

#[cfg(test)]
mod livewall_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct FakeProc {
        pid: u32,
        exited: Arc<Mutex<bool>>,
    }

    impl Reapable for FakeProc {
        fn pid(&self) -> u32 {
            self.pid
        }

        fn is_exited(&mut self) -> bool {
            *self.exited.lock().unwrap()
        }
    }

    #[test]
    fn ipc_command_escapes_windows_path_and_unicode() {
        let cmd = build_ipc_command(
            &[
                "loadfile",
                r#"C:\Users\z\Pictures\网上壁纸库\a "b".mp4"#,
                "replace",
            ],
            7,
        );
        assert!(cmd.ends_with('\n'));
        let parsed: serde_json::Value = serde_json::from_str(cmd.trim_end()).unwrap();
        assert_eq!(parsed["request_id"], 7);
        assert_eq!(
            parsed["command"],
            serde_json::json!([
                "loadfile",
                r#"C:\Users\z\Pictures\网上壁纸库\a "b".mp4"#,
                "replace"
            ])
        );
    }

    #[test]
    fn parse_ipc_reply_handles_events_success_and_error() {
        assert_eq!(parse_ipc_reply(r#"{"event":"file-loaded"}"#, 1), None);
        assert_eq!(
            parse_ipc_reply(r#"{"error":"success","request_id":2}"#, 1),
            None
        );
        assert_eq!(
            parse_ipc_reply(r#"{"error":"success","request_id":1}"#, 1),
            Some(Ok(()))
        );
        let err = parse_ipc_reply(r#"{"error":"invalid parameter","request_id":1}"#, 1)
            .unwrap()
            .unwrap_err();
        assert!(err.contains("invalid parameter"), "got: {err}");
        assert!(parse_ipc_reply("not json", 1).is_none());
    }

    #[test]
    fn stuck_tracker_blocks_spawn_until_reaped_and_caps_entries() {
        let mut tracker = StuckProcessTracker::new();
        assert!(tracker.check_can_spawn().is_ok());

        let exited_flag = Arc::new(Mutex::new(false));
        tracker.record(FakeProc {
            pid: 1001,
            exited: Arc::clone(&exited_flag),
        });
        let err = tracker.check_can_spawn().unwrap_err();
        assert!(err.contains("1001"), "got: {err}");

        *exited_flag.lock().unwrap() = true;
        assert!(tracker.check_can_spawn().is_ok());
        assert!(tracker.active_pids().is_empty());

        let live = Arc::new(Mutex::new(false));
        for pid in 1..=(MAX_STUCK_MPV_TRACKED as u32 + 3) {
            tracker.record(FakeProc {
                pid,
                exited: Arc::clone(&live),
            });
        }
        let pids = tracker.active_pids();
        assert_eq!(pids.len(), MAX_STUCK_MPV_TRACKED);
        assert_eq!(pids[0], 4);
        assert_eq!(*pids.last().unwrap(), MAX_STUCK_MPV_TRACKED as u32 + 3);
    }
}
