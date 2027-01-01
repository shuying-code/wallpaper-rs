//! 桌面端内嵌直播视频宿主窗口（Windows `WS_CHILD`）。
//!
//! 直播 mpv 通过 `--wid=<hwnd>` 直接渲染到该子窗口内部：
//! - 非全屏：严格作为 `parent_hwnd` 的 `WS_CHILD` 窗口贴合 UI 舞台矩形，
//!   随主窗口拖动/缩放/切页无缝联动，无边框、无独立任务栏图标；
//! - 全屏：临时切回顶级 `WS_POPUP` 并铺满所在显示器（不重建 mpv、不断流）；
//!   退出全屏后重新 `SetParent` 回主窗口。

use wp_domain::contracts::live::LiveEmbedViewport;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbedEvent {
    ToggleFullscreen,
    ExitFullscreen,
}

#[cfg(windows)]
pub struct LiveEmbedHost {
    hwnd: isize,
    parent_hwnd: isize,
    fullscreen: bool,
    last_viewport: Option<LiveEmbedViewport>,
    events: std::sync::mpsc::Receiver<EmbedEvent>,
}

#[cfg(not(windows))]
pub struct LiveEmbedHost;

#[cfg(windows)]
impl LiveEmbedHost {
    pub fn ensure(parent_hwnd: isize) -> Result<Self, String> {
        win::create_host(parent_hwnd)
    }

    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    pub fn poll_event(&self) -> Option<EmbedEvent> {
        self.events.try_recv().ok()
    }

    pub fn sync(&mut self, viewport: LiveEmbedViewport, fullscreen: bool) {
        let same_mode = self.fullscreen == fullscreen;
        let same_vp = self.last_viewport == Some(viewport);
        if same_mode && same_vp {
            return;
        }
        win::sync_host(
            self.hwnd,
            viewport,
            fullscreen,
            self.fullscreen,
            &mut self.parent_hwnd,
        );
        self.fullscreen = fullscreen;
        self.last_viewport = Some(viewport);
    }

    pub fn hide(&mut self) {
        if let Some(mut vp) = self.last_viewport {
            if vp.visible {
                vp.visible = false;
                self.sync(vp, false);
            }
        } else {
            win::hide_window(self.hwnd);
        }
    }
}

#[cfg(windows)]
impl Drop for LiveEmbedHost {
    fn drop(&mut self) {
        win::destroy_host(self.hwnd);
        self.hwnd = 0;
    }
}

#[cfg(not(windows))]
impl LiveEmbedHost {
    pub fn ensure(_parent_hwnd: isize) -> Result<Self, String> {
        Err("内嵌直播宿主仅支持 Windows".to_string())
    }

    pub fn hwnd(&self) -> isize {
        0
    }

    pub fn poll_event(&self) -> Option<EmbedEvent> {
        None
    }

    pub fn sync(&mut self, _viewport: LiveEmbedViewport, _fullscreen: bool) {}

    pub fn hide(&mut self) {}
}

#[cfg(windows)]
mod win {
    use super::{EmbedEvent, LiveEmbedHost};
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use std::sync::{mpsc, Mutex, Once, OnceLock};
    use wp_domain::contracts::live::LiveEmbedViewport;

    type Hwnd = isize;
    type Hinstance = isize;
    type Hbrush = isize;
    type Hcursor = isize;
    type Hicon = isize;

    const WS_CHILD: u32 = 0x4000_0000;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CLIPCHILDREN: u32 = 0x0200_0000;
    const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
    const GWL_STYLE: i32 = -16;
    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    const SW_SHOW: i32 = 5;
    const HWND_TOP: isize = 0;
    const HWND_TOPMOST: isize = -1;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const SWP_HIDEWINDOW: u32 = 0x0080;
    const CS_DBLCLKS: u32 = 0x0008;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_KEYDOWN: u32 = 0x0100;
    const VK_ESCAPE: usize = 0x1B;
    const VK_F11: usize = 0x7A;
    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        wnd_proc: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        instance: Hinstance,
        icon: Hicon,
        cursor: Hcursor,
        background: Hbrush,
        menu_name: *const u16,
        class_name: *const u16,
        icon_sm: Hicon,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: isize,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn SetParent(child: Hwnd, new_parent: Hwnd) -> Hwnd;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: *mut c_void,
            insert_after: *mut c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn ShowWindow(hwnd: Hwnd, cmd_show: i32) -> i32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        fn SetFocus(hwnd: Hwnd) -> Hwnd;
        fn MonitorFromWindow(hwnd: Hwnd, flags: u32) -> isize;
        fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn GetStockObject(obj: i32) -> Hbrush;
    }

    const BLACK_BRUSH: i32 = 4;
    static REGISTER_ONCE: Once = Once::new();
    static EVENT_TX: OnceLock<Mutex<Option<mpsc::Sender<EmbedEvent>>>> = OnceLock::new();

    fn class_name() -> Vec<u16> {
        "WallpaperLiveEmbedHost\0".encode_utf16().collect()
    }

    fn emit_event(ev: EmbedEvent) {
        if let Some(lock) = EVENT_TX.get() {
            if let Ok(guard) = lock.lock() {
                if let Some(tx) = guard.as_ref() {
                    let _ = tx.send(ev);
                }
            }
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        match msg {
            WM_LBUTTONDBLCLK => {
                emit_event(EmbedEvent::ToggleFullscreen);
                0
            }
            WM_KEYDOWN => {
                if wparam == VK_ESCAPE {
                    emit_event(EmbedEvent::ExitFullscreen);
                    return 0;
                }
                if wparam == VK_F11 {
                    emit_event(EmbedEvent::ToggleFullscreen);
                    return 0;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn create_host(parent_hwnd: isize) -> Result<LiveEmbedHost, String> {
        if parent_hwnd == 0 {
            return Err("主窗口句柄无效，无法创建内嵌播放器".to_string());
        }
        let cname = class_name();
        let instance = unsafe { GetModuleHandleW(null()) };
        REGISTER_ONCE.call_once(|| unsafe {
            let wc = WndClassExW {
                cb_size: size_of::<WndClassExW>() as u32,
                style: CS_DBLCLKS,
                wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                instance,
                icon: 0,
                cursor: 0,
                background: GetStockObject(BLACK_BRUSH),
                menu_name: null(),
                class_name: cname.as_ptr(),
                icon_sm: 0,
            };
            RegisterClassExW(&wc);
        });

        let (tx, rx) = mpsc::channel();
        let slot = EVENT_TX.get_or_init(|| Mutex::new(None));
        if let Ok(mut guard) = slot.lock() {
            *guard = Some(tx);
        }

        let title: Vec<u16> = "Wallpaper Studio · 直播画面\0".encode_utf16().collect();
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                cname.as_ptr(),
                title.as_ptr(),
                WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                0,
                0,
                16,
                16,
                parent_hwnd,
                0,
                instance,
                null_mut(),
            )
        };
        if hwnd == 0 {
            return Err("创建内嵌直播子窗口失败".to_string());
        }
        Ok(LiveEmbedHost {
            hwnd,
            parent_hwnd,
            fullscreen: false,
            last_viewport: None,
            events: rx,
        })
    }

    pub fn sync_host(
        hwnd: Hwnd,
        viewport: LiveEmbedViewport,
        fullscreen: bool,
        was_fullscreen: bool,
        parent_hwnd: &mut isize,
    ) {
        if hwnd == 0 {
            return;
        }
        unsafe {
            if fullscreen {
                let ref_hwnd = if viewport.parent_hwnd != 0 {
                    viewport.parent_hwnd
                } else {
                    *parent_hwnd
                };
                let mon = MonitorFromWindow(ref_hwnd, MONITOR_DEFAULTTONEAREST);
                let mut info = MonitorInfo {
                    cb_size: size_of::<MonitorInfo>() as u32,
                    rc_monitor: Rect {
                        left: 0,
                        top: 0,
                        right: 1280,
                        bottom: 720,
                    },
                    rc_work: Rect {
                        left: 0,
                        top: 0,
                        right: 1280,
                        bottom: 720,
                    },
                    dw_flags: 0,
                };
                GetMonitorInfoW(mon, &mut info);
                if !was_fullscreen {
                    SetParent(hwnd, 0);
                    let style = (GetWindowLongPtrW(hwnd, GWL_STYLE) as u32)
                        & !(WS_CHILD | WS_CLIPSIBLINGS)
                        | WS_POPUP
                        | WS_VISIBLE;
                    SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
                }
                let r = info.rc_monitor;
                SetWindowPos(
                    hwnd as *mut c_void,
                    HWND_TOPMOST as *mut c_void,
                    r.left,
                    r.top,
                    (r.right - r.left).max(1),
                    (r.bottom - r.top).max(1),
                    SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
                ShowWindow(hwnd, SW_SHOW);
                SetForegroundWindow(hwnd);
                SetFocus(hwnd);
            } else {
                let target_parent = if viewport.parent_hwnd != 0 {
                    viewport.parent_hwnd
                } else {
                    *parent_hwnd
                };
                if was_fullscreen || target_parent != *parent_hwnd {
                    SetParent(hwnd, target_parent);
                    *parent_hwnd = target_parent;
                    let style = (GetWindowLongPtrW(hwnd, GWL_STYLE) as u32) & !WS_POPUP
                        | WS_CHILD
                        | WS_CLIPCHILDREN
                        | WS_CLIPSIBLINGS;
                    SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
                }
                if viewport.visible && viewport.width > 1 && viewport.height > 1 {
                    SetWindowPos(
                        hwnd as *mut c_void,
                        HWND_TOP as *mut c_void,
                        viewport.x,
                        viewport.y,
                        viewport.width,
                        viewport.height,
                        SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                    );
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                } else {
                    SetWindowPos(
                        hwnd as *mut c_void,
                        HWND_TOP as *mut c_void,
                        0,
                        0,
                        1,
                        1,
                        SWP_NOACTIVATE | SWP_HIDEWINDOW,
                    );
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
        }
    }

    pub fn hide_window(hwnd: Hwnd) {
        if hwnd != 0 {
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }

    pub fn destroy_host(hwnd: Hwnd) {
        if hwnd != 0 {
            unsafe {
                DestroyWindow(hwnd);
            }
        }
    }
}
