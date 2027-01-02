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
    currently_visible: bool,
    last_viewport: Option<LiveEmbedViewport>,
    last_applied_rect: Option<(i32, i32, i32, i32)>,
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
        win::sync_host(
            self.hwnd,
            viewport,
            fullscreen,
            self.fullscreen,
            &mut self.parent_hwnd,
            &mut self.currently_visible,
            &mut self.last_applied_rect,
        );
        self.fullscreen = fullscreen;
        self.last_viewport = Some(viewport);
    }

    pub fn hide(&mut self) {
        if let Some(mut vp) = self.last_viewport {
            vp.visible = false;
            self.sync(vp, false);
        } else {
            win::hide_window(self.hwnd);
            self.currently_visible = false;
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
    use crate::host::clamp_embed_rect;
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
    const WS_EX_LAYERED: u32 = 0x0008_0000;
    const LWA_ALPHA: u32 = 0x0000_0002;
    const GWL_STYLE: i32 = -16;
    const GWL_EXSTYLE: i32 = -20;
    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    const SW_SHOW: i32 = 5;
    const HWND_TOP: isize = 0;
    const HWND_TOPMOST: isize = -1;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const SWP_HIDEWINDOW: u32 = 0x0080;
    const SWP_ASYNCWINDOWPOS: u32 = 0x4000;
    const GW_HWNDNEXT: u32 = 2;
    const GW_CHILD: u32 = 5;
    const CS_DBLCLKS: u32 = 0x0008;
    const WM_SIZE: u32 = 0x0005;
    const SIZE_MINIMIZED: usize = 1;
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
        fn IsWindow(hwnd: Hwnd) -> i32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn IsIconic(hwnd: Hwnd) -> i32;
        fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
        fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
        fn GetWindow(hwnd: Hwnd, cmd: u32) -> Hwnd;
        fn GetLayeredWindowAttributes(
            hwnd: Hwnd,
            color_key: *mut u32,
            alpha: *mut u8,
            flags: *mut u32,
        ) -> i32;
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

    unsafe fn ensure_parent_clip_children(parent_hwnd: Hwnd) {
        if parent_hwnd == 0 || IsWindow(parent_hwnd) == 0 {
            return;
        }
        let style = GetWindowLongPtrW(parent_hwnd, GWL_STYLE) as u32;
        if style & WS_CLIPCHILDREN == 0 {
            SetWindowLongPtrW(parent_hwnd, GWL_STYLE, (style | WS_CLIPCHILDREN) as isize);
        }
    }

    unsafe fn parent_visible_client_size(parent_hwnd: Hwnd) -> Option<(i32, i32)> {
        if parent_hwnd == 0
            || IsWindow(parent_hwnd) == 0
            || IsWindowVisible(parent_hwnd) == 0
            || IsIconic(parent_hwnd) != 0
        {
            return None;
        }
        let ex = GetWindowLongPtrW(parent_hwnd, GWL_EXSTYLE) as u32;
        if ex & WS_EX_LAYERED != 0 {
            let mut key: u32 = 0;
            let mut alpha: u8 = 255;
            let mut flags: u32 = 0;
            if GetLayeredWindowAttributes(parent_hwnd, &mut key, &mut alpha, &mut flags) != 0
                && (flags & LWA_ALPHA) != 0
                && alpha == 0
            {
                return None;
            }
        }
        let mut client = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetClientRect(parent_hwnd, &mut client) == 0 {
            return None;
        }
        let cw = client.right - client.left;
        let ch = client.bottom - client.top;
        if cw <= 1 || ch <= 1 {
            return None;
        }
        Some((cw, ch))
    }

    unsafe fn sync_children_size(hwnd: Hwnd, width: i32, height: i32) {
        if hwnd == 0 || width <= 1 || height <= 1 {
            return;
        }
        let mut host_rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd as *mut c_void, &mut host_rect) == 0 {
            return;
        }
        let mut child = GetWindow(hwnd, GW_CHILD);
        let mut count = 0;
        while child != 0 && count < 16 {
            let mut child_rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let needs_resize = GetWindowRect(child as *mut c_void, &mut child_rect) == 0
                || child_rect.left != host_rect.left
                || child_rect.top != host_rect.top
                || (child_rect.right - child_rect.left) != width
                || (child_rect.bottom - child_rect.top) != height;
            if needs_resize {
                SetWindowPos(
                    child as *mut c_void,
                    null_mut(),
                    0,
                    0,
                    width,
                    height,
                    SWP_ASYNCWINDOWPOS | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            child = GetWindow(child, GW_HWNDNEXT);
            count += 1;
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        match msg {
            WM_SIZE => {
                if wparam != SIZE_MINIMIZED {
                    let bits = lparam as u32;
                    let w = (bits & 0xFFFF) as i32;
                    let h = ((bits >> 16) & 0xFFFF) as i32;
                    sync_children_size(hwnd, w, h);
                }
                0
            }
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

        unsafe { ensure_parent_clip_children(parent_hwnd) };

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
            currently_visible: false,
            last_viewport: None,
            last_applied_rect: None,
            events: rx,
        })
    }

    pub fn sync_host(
        hwnd: Hwnd,
        viewport: LiveEmbedViewport,
        fullscreen: bool,
        was_fullscreen: bool,
        parent_hwnd: &mut isize,
        currently_visible: &mut bool,
        last_applied_rect: &mut Option<(i32, i32, i32, i32)>,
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
                let r = info.rc_monitor;
                let w = (r.right - r.left).max(1);
                let h = (r.bottom - r.top).max(1);
                let target_rect = (r.left, r.top, w, h);
                if !was_fullscreen {
                    SetParent(hwnd, 0);
                    let style = (GetWindowLongPtrW(hwnd, GWL_STYLE) as u32)
                        & !(WS_CHILD | WS_CLIPSIBLINGS)
                        | WS_POPUP
                        | WS_VISIBLE;
                    SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
                }
                if !was_fullscreen || !*currently_visible || *last_applied_rect != Some(target_rect) {
                    SetWindowPos(
                        hwnd as *mut c_void,
                        HWND_TOPMOST as *mut c_void,
                        r.left,
                        r.top,
                        w,
                        h,
                        SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                    );
                    ShowWindow(hwnd, SW_SHOW);
                    SetForegroundWindow(hwnd);
                    SetFocus(hwnd);
                    *currently_visible = true;
                    *last_applied_rect = Some(target_rect);
                }
                sync_children_size(hwnd, w, h);
            } else {
                let target_parent = if viewport.parent_hwnd != 0 {
                    viewport.parent_hwnd
                } else {
                    *parent_hwnd
                };
                let reparented = was_fullscreen || target_parent != *parent_hwnd;
                if reparented {
                    ensure_parent_clip_children(target_parent);
                    SetParent(hwnd, target_parent);
                    *parent_hwnd = target_parent;
                    let style = (GetWindowLongPtrW(hwnd, GWL_STYLE) as u32) & !WS_POPUP
                        | WS_CHILD
                        | WS_CLIPCHILDREN
                        | WS_CLIPSIBLINGS;
                    SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
                }
                let parent_client = parent_visible_client_size(target_parent);
                let clamped_visible = if viewport.visible {
                    parent_client.and_then(|(cw, ch)| clamp_embed_rect(viewport, cw, ch))
                } else {
                    None
                };
                if let Some((x, y, w, h)) = clamped_visible {
                    let target_rect = (x, y, w, h);
                    if reparented || !*currently_visible || *last_applied_rect != Some(target_rect) {
                        let mut flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
                        if reparented {
                            flags |= SWP_FRAMECHANGED;
                        }
                        SetWindowPos(
                            hwnd as *mut c_void,
                            HWND_TOP as *mut c_void,
                            x,
                            y,
                            w,
                            h,
                            flags,
                        );
                        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                        *currently_visible = true;
                        *last_applied_rect = Some(target_rect);
                    }
                    sync_children_size(hwnd, w, h);
                } else {
                    // 隐藏时不缩成 1x1：保持真实舞台尺寸，避免 mpv 初始化尺寸错误或频繁重建交换链。
                    let keep_rect = parent_client
                        .and_then(|(cw, ch)| clamp_embed_rect(viewport, cw, ch))
                        .or_else(|| {
                            (viewport.width > 1 && viewport.height > 1)
                                .then_some((viewport.x, viewport.y, viewport.width, viewport.height))
                        });
                    if let Some((x, y, w, h)) = keep_rect {
                        let target_rect = (x, y, w, h);
                        if reparented || *currently_visible || *last_applied_rect != Some(target_rect)
                        {
                            let mut flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_HIDEWINDOW;
                            if reparented {
                                flags |= SWP_FRAMECHANGED;
                            }
                            SetWindowPos(hwnd as *mut c_void, null_mut(), x, y, w, h, flags);
                            ShowWindow(hwnd, SW_HIDE);
                            *currently_visible = false;
                            *last_applied_rect = Some(target_rect);
                        }
                    } else if reparented || *currently_visible {
                        ShowWindow(hwnd, SW_HIDE);
                        *currently_visible = false;
                    }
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
