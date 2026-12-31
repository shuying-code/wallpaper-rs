//! 系统电源 / 显示状态监听。
//!
//! 动态壁纸由本进程创建的桌面宿主窗口 + mpv 子进程渲染。系统休眠会挂起
//! GPU / DWM，唤醒后旧的交换链可能失效；合盖、切换显示器或修改分辨率还会
//! 改变桌面父窗口的客户区大小。仅靠普通计时无法知道这些变化，因此这里：
//!
//! - **Windows**：创建一个隐藏的顶层窗口，监听 `WM_POWERBROADCAST`（休眠 /
//!   唤醒、盖板状态、显示器电源）与 `WM_DISPLAYCHANGE` / `WM_DPICHANGED`；
//! - **macOS / Linux 等非 Windows 桌面平台**：用「挂钟 vs 单调时钟」的跳变
//!   兜底检测休眠唤醒（这些平台没有统一的电源消息，或休眠时进程被整体冻结）。
//!
//! 事件只负责唤醒 UI 线程；具体的壁纸恢复由 `App` 处理，避免监听线程碰到
//! egui / 壁纸状态。

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
#[cfg(not(windows))]
use std::time::{SystemTime, UNIX_EPOCH};

/// 需要 App 处理的电源 / 显示事件。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerEvent {
    /// 系统即将进入休眠（`PBT_APMSUSPEND`）。
    Suspend,
    /// 系统已经从休眠 / 挂起中恢复。
    Resume,
    /// 分辨率、DPI 或显示器布局发生变化。
    DisplayChanged,
    /// 笔记本盖板状态变化：`true` 表示合上。
    LidClosed(bool),
    /// 主显示器电源状态变化：`true` 表示点亮。
    DisplayOn(bool),
}

#[derive(Default)]
struct State {
    queue: VecDeque<PowerEvent>,
    last_resume: Option<Instant>,
    last_display: Option<Instant>,
    ctx: Option<egui::Context>,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}

/// 安装监听器（进程内只需调用一次）。`ctx` 用于在收到事件时唤醒事件循环，
/// 这样即使窗口隐藏到托盘、没有周期性重绘，也能及时执行恢复逻辑。
pub fn install(ctx: egui::Context) {
    #[cfg(target_os = "android")]
    {
        // Android 的 Activity 生命周期由系统管理，动态壁纸由系统壁纸服务播放，
        // 不需要也不应该在这里重建桌面宿主。
        let _ = ctx;
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        static STARTED: OnceLock<()> = OnceLock::new();
        if let Ok(mut s) = state().lock() {
            s.ctx = Some(ctx);
        }
        STARTED.get_or_init(|| {
            #[cfg(windows)]
            windows::spawn();
            #[cfg(not(windows))]
            spawn_clock_monitor();
        });
    }
}

/// 取一条待处理事件。App 每帧轮询，直到返回 `None`。
pub fn try_recv() -> Option<PowerEvent> {
    state().lock().ok()?.queue.pop_front()
}

/// 处理当前线程窗口队列里的全部待处理消息（Windows）。
///
/// 任何创建了窗口的线程都必须持续泵消息。动态壁纸宿主线程会在等待命令的
/// 间隙调用这里，避免 Explorer / DWM / mpv 发来的同步消息把对方卡住。
#[cfg(windows)]
pub fn pump_thread_messages() {
    unsafe { windows::pump_messages() };
}

/// 记录事件并请求一次重绘。`Resume` / `DisplayChanged` 会做短时间去重：
/// Windows 唤醒时通常会连续发多条消息，显示模式切换也可能连续触发多次。
fn push(event: PowerEvent) {
    let ctx = {
        let Ok(mut s) = state().lock() else {
            return;
        };
        let now = Instant::now();
        match event {
            PowerEvent::Resume => {
                if s.last_resume
                    .is_some_and(|last| now.duration_since(last) < Duration::from_secs(8))
                {
                    return;
                }
                s.last_resume = Some(now);
            }
            PowerEvent::DisplayChanged => {
                if s.last_display
                    .is_some_and(|last| now.duration_since(last) < Duration::from_millis(1200))
                {
                    return;
                }
                s.last_display = Some(now);
            }
            _ => {}
        }
        if s.queue.len() >= 32 {
            s.queue.pop_front();
        }
        s.queue.push_back(event);
        s.ctx.clone()
    };
    if let Some(ctx) = ctx {
        ctx.request_repaint();
    }
}

/// 挂钟与单调时钟的差值超过阈值，说明进程跨过了一段休眠 / 挂起。
#[cfg(any(not(windows), test))]
fn sleep_gap_detected(wall_secs: u64, mono_secs: u64) -> bool {
    wall_secs > mono_secs.saturating_add(20)
}

#[cfg(not(windows))]
fn now_wall() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 兜底监测：定期比较挂钟和单调时钟。部分平台（如 macOS / Linux）
/// 的 `Instant` 在休眠期间不会前进，而挂钟会前进，因此能检测到唤醒。
#[cfg(not(windows))]
fn spawn_clock_monitor() {
    std::thread::spawn(|| {
        const TICK: Duration = Duration::from_secs(5);
        let mut last_tick = Instant::now();
        let mut last_wall = now_wall();
        loop {
            std::thread::sleep(TICK);
            let now = Instant::now();
            let mono_secs = now.duration_since(last_tick).as_secs();
            let wall = now_wall();
            let wall_secs = wall.saturating_sub(last_wall);
            if sleep_gap_detected(wall_secs, mono_secs) {
                push(PowerEvent::Resume);
            }
            last_tick = now;
            last_wall = wall;
        }
    });
}

#[cfg(windows)]
mod windows {
    use super::PowerEvent;
    use std::ffi::c_void;

    type Hwnd = isize;

    const WM_POWERBROADCAST: u32 = 0x0218;
    const WM_DISPLAYCHANGE: u32 = 0x007E;
    const WM_DPICHANGED: u32 = 0x02E0;

    const PBT_APMSUSPEND: usize = 0x0004;
    const PBT_APMRESUMECRITICAL: usize = 0x0006;
    const PBT_APMRESUMESUSPEND: usize = 0x0007;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;
    const PBT_POWERSETTINGCHANGE: usize = 0x8013;

    const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const PM_REMOVE: u32 = 0x0001;
    const CLASS_NAME: &str = "WallpaperRsPowerMonitor";

    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    // {BA3E0F4D-B817-4094-A2D1-D56379E6A0F3}
    const GUID_LIDSWITCH_STATE_CHANGE: Guid = Guid {
        data1: 0xBA3E_0F4D,
        data2: 0xB817,
        data3: 0x4094,
        data4: [0xA2, 0xD1, 0xD5, 0x63, 0x79, 0xE6, 0xA0, 0xF3],
    };

    // {6FE69556-704A-47A0-8F24-C28D936FDA47}
    const GUID_CONSOLE_DISPLAY_STATE: Guid = Guid {
        data1: 0x6FE6_9556,
        data2: 0x704A,
        data3: 0x47A0,
        data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
    };

    // {02731015-4510-4526-99E6-E5A17EBD1AEA}（旧版显示器电源事件，兼容 Win7）
    const GUID_MONITOR_POWER_ON: Guid = Guid {
        data1: 0x0273_1015,
        data2: 0x4510,
        data3: 0x4526,
        data4: [0x99, 0xE6, 0xE5, 0xA1, 0x7E, 0xBD, 0x1A, 0xEA],
    };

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
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
        private: u32,
    }

    pub(super) fn spawn() {
        std::thread::spawn(|| unsafe {
            run();
        });
    }

    /// 抽出当前线程消息队列里的全部消息并分发。
    pub(super) unsafe fn pump_messages() {
        let mut msg: Msg = std::mem::zeroed();
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    unsafe fn run() {
        let inst = GetModuleHandleW(std::ptr::null());
        let class = to_wide(CLASS_NAME);
        let mut wc: WndClassExW = std::mem::zeroed();
        wc.cb_size = std::mem::size_of::<WndClassExW>() as u32;
        wc.lpfn_wndproc = Some(wnd_proc);
        wc.h_instance = inst;
        wc.lpsz_class_name = class.as_ptr();
        if RegisterClassExW(&wc) == 0 {
            crate::application::service::report::note("电源事件监听：注册窗口类失败");
            return;
        }
        let title = to_wide("Wallpaper Studio Power Monitor");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            inst,
            std::ptr::null_mut(),
        );
        if hwnd == 0 {
            crate::application::service::report::note("电源事件监听：创建隐藏窗口失败");
            return;
        }
        crate::application::service::report::note("电源事件监听：已启动");
        let _ = RegisterPowerSettingNotification(
            hwnd as *mut c_void,
            &GUID_LIDSWITCH_STATE_CHANGE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        let _ = RegisterPowerSettingNotification(
            hwnd as *mut c_void,
            &GUID_CONSOLE_DISPLAY_STATE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        let _ = RegisterPowerSettingNotification(
            hwnd as *mut c_void,
            &GUID_MONITOR_POWER_ON,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );

        let mut msg: Msg = std::mem::zeroed();
        loop {
            if WaitMessage() == 0 {
                break;
            }
            while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if msg == WM_POWERBROADCAST {
            match wparam {
                PBT_APMSUSPEND => super::push(PowerEvent::Suspend),
                PBT_APMRESUMECRITICAL | PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC => {
                    super::push(PowerEvent::Resume)
                }
                PBT_POWERSETTINGCHANGE => {
                    if let Some((guid, value)) = read_power_setting(lparam) {
                        if guid == GUID_LIDSWITCH_STATE_CHANGE {
                            super::push(PowerEvent::LidClosed(value == 0));
                        } else if guid == GUID_CONSOLE_DISPLAY_STATE {
                            // 0=关闭、1=点亮、2=变暗（仍算点亮）
                            super::push(PowerEvent::DisplayOn(value != 0));
                        } else if guid == GUID_MONITOR_POWER_ON {
                            super::push(PowerEvent::DisplayOn(value != 0));
                        }
                    }
                }
                _ => {}
            }
            // 已处理：告诉系统可以继续休眠 / 唤醒流程。
            return 1;
        }
        if msg == WM_DISPLAYCHANGE || msg == WM_DPICHANGED {
            super::push(PowerEvent::DisplayChanged);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    /// `POWERBROADCAST_SETTING { GUID PowerSetting; DWORD DataLength; UCHAR Data[1]; }`
    unsafe fn read_power_setting(lparam: isize) -> Option<(Guid, u32)> {
        if lparam == 0 {
            return None;
        }
        let base = lparam as *const u8;
        let guid = std::ptr::read_unaligned(base as *const Guid);
        let len = std::ptr::read_unaligned(base.add(16) as *const u32);
        if len < 4 {
            return None;
        }
        let value = std::ptr::read_unaligned(base.add(20) as *const u32);
        Some((guid, value))
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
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
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
        fn WaitMessage() -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn RegisterPowerSettingNotification(
            recipient: *mut c_void,
            guid: *const Guid,
            flags: u32,
        ) -> *mut c_void;
        #[cfg(test)]
        fn FindWindowW(class: *const u16, window: *const u16) -> Hwnd;
        #[cfg(test)]
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::{Duration, Instant};

        #[test]
        fn parses_power_setting_payload() {
            #[repr(C)]
            struct Setting {
                guid: Guid,
                len: u32,
                value: u32,
            }
            let setting = Setting {
                guid: GUID_LIDSWITCH_STATE_CHANGE,
                len: 4,
                value: 0,
            };
            let parsed = unsafe { read_power_setting(&setting as *const Setting as isize) };
            assert_eq!(
                parsed,
                Some((GUID_LIDSWITCH_STATE_CHANGE, 0)),
                "盖板状态事件应解析为「合上」"
            );
        }

        #[test]
        fn hidden_window_receives_resume_broadcast() {
            spawn();
            let class = to_wide(CLASS_NAME);
            let deadline = Instant::now() + Duration::from_secs(2);
            let hwnd = loop {
                let hwnd = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
                if hwnd != 0 {
                    break hwnd;
                }
                assert!(Instant::now() < deadline, "电源监听窗口未创建");
                std::thread::sleep(Duration::from_millis(20));
            };
            assert_ne!(
                unsafe { PostMessageW(hwnd, WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC, 0,) },
                0
            );
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                match super::super::try_recv() {
                    Some(super::super::PowerEvent::Resume) => return,
                    Some(_) => {}
                    None => {
                        assert!(Instant::now() < deadline, "未收到唤醒事件");
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sleep_gap_detected;

    #[test]
    fn detects_suspend_when_wall_clock_jumps_ahead() {
        assert!(sleep_gap_detected(3600, 1));
        assert!(sleep_gap_detected(21, 0));
    }

    #[test]
    fn ignores_normal_scheduler_jitter() {
        assert!(!sleep_gap_detected(2, 2));
        assert!(!sleep_gap_detected(20, 2));
        assert!(!sleep_gap_detected(5, 4));
    }
}
