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

use std::collections::VecDeque; // 引入模块 std::collections::VecDeque
use std::sync::{Mutex, OnceLock}; // 引入模块 std::sync::
use std::time::{Duration, Instant}; // 引入模块 std::time::
#[cfg(not(windows))] // 条件编译属性
use std::time::{SystemTime, UNIX_EPOCH}; // 引入模块 std::time::

/// 需要 App 处理的电源 / 显示事件。
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum PowerEvent { // 定义枚举 PowerEvent
    /// 系统即将进入休眠（`PBT_APMSUSPEND`）。
    Suspend, // 构造或分支 Suspend
    /// 系统已经从休眠 / 挂起中恢复。
    Resume, // 构造或分支 Resume
    /// 分辨率、DPI 或显示器布局发生变化。
    DisplayChanged, // 构造或分支 DisplayChanged
    /// 笔记本盖板状态变化：`true` 表示合上。
    LidClosed(bool), // 调用 LidClosed
    /// 主显示器电源状态变化：`true` 表示点亮。
    DisplayOn(bool), // 调用 DisplayOn
} // 结束代码块

#[derive(Default)] // 派生常用特征实现
struct State { // 定义结构体 State
    queue: VecDeque<PowerEvent>, // 字段/参数 queue
    last_resume: Option<Instant>, // 字段/参数 last_resume
    last_display: Option<Instant>, // 字段/参数 last_display
    ctx: Option<egui::Context>, // 字段/参数 ctx
} // 结束代码块

fn state() -> &'static Mutex<State> { // 定义函数 state
    static STATE: OnceLock<Mutex<State>> = OnceLock::new(); // 定义静态变量 STATE
    STATE.get_or_init(|| Mutex::new(State::default())) // 执行语句
} // 结束代码块

/// 安装监听器（进程内只需调用一次）。`ctx` 用于在收到事件时唤醒事件循环，
/// 这样即使窗口隐藏到托盘、没有周期性重绘，也能及时执行恢复逻辑。
pub fn install(ctx: egui::Context) { // 定义公开函数 install
    #[cfg(target_os = "android")] // 条件编译属性
    { // 开始代码块
        // Android 的 Activity 生命周期由系统管理，动态壁纸由系统壁纸服务播放，
        // 不需要也不应该在这里重建桌面宿主。
        let _ = ctx; // 绑定变量 _
        return; // 返回结果
    } // 结束代码块
    #[cfg(not(target_os = "android"))] // 条件编译属性
    { // 开始代码块
        static STARTED: OnceLock<()> = OnceLock::new(); // 定义静态变量 STARTED
        if let Ok(mut s) = state().lock() { // 模式匹配条件分支
            s.ctx = Some(ctx); // 赋值 s.ctx
        } // 结束代码块
        STARTED.get_or_init(|| { // 执行语句
            #[cfg(windows)] // 条件编译属性
            windows::spawn(); // 字段/参数 windows
            #[cfg(not(windows))] // 条件编译属性
            spawn_clock_monitor(); // 调用 spawn_clock_monitor
        }); // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 取一条待处理事件。App 每帧轮询，直到返回 `None`。
pub fn try_recv() -> Option<PowerEvent> { // 定义公开函数 try_recv
    state().lock().ok()?.queue.pop_front() // 调用 state
} // 结束代码块

/// 处理当前线程窗口队列里的全部待处理消息（Windows）。
///
/// 任何创建了窗口的线程都必须持续泵消息。动态壁纸宿主线程会在等待命令的
/// 间隙调用这里，避免 Explorer / DWM / mpv 发来的同步消息把对方卡住。
#[cfg(windows)] // 条件编译属性
pub fn pump_thread_messages() { // 定义公开函数 pump_thread_messages
    unsafe { windows::pump_messages() }; // 不安全代码块
} // 结束代码块

/// 记录事件并请求一次重绘。`Resume` / `DisplayChanged` 会做短时间去重：
/// Windows 唤醒时通常会连续发多条消息，显示模式切换也可能连续触发多次。
fn push(event: PowerEvent) { // 定义函数 push
    let ctx = { // 绑定变量 ctx
        let Ok(mut s) = state().lock() else { // 绑定变量 Ok
            return; // 返回结果
        }; // 结束代码块
        let now = Instant::now(); // 绑定变量 now
        match event { // 模式匹配分支
            PowerEvent::Resume => { // 匹配分支处理
                if s.last_resume // 条件判断
                    .is_some_and(|last| now.duration_since(last) < Duration::from_secs(8)) // 调用方法 is_some_and
                { // 开始代码块
                    return; // 返回结果
                } // 结束代码块
                s.last_resume = Some(now); // 赋值 s.last_resume
            } // 结束代码块
            PowerEvent::DisplayChanged => { // 匹配分支处理
                if s.last_display // 条件判断
                    .is_some_and(|last| now.duration_since(last) < Duration::from_millis(1200)) // 调用方法 is_some_and
                { // 开始代码块
                    return; // 返回结果
                } // 结束代码块
                s.last_display = Some(now); // 赋值 s.last_display
            } // 结束代码块
            _ => {} // 匹配分支处理
        } // 结束代码块
        if s.queue.len() >= 32 { // 条件判断
            s.queue.pop_front(); // 执行语句
        } // 结束代码块
        s.queue.push_back(event); // 执行语句
        s.ctx.clone() // 执行语句
    }; // 结束代码块
    if let Some(ctx) = ctx { // 模式匹配条件分支
        ctx.request_repaint(); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 挂钟与单调时钟的差值超过阈值，说明进程跨过了一段休眠 / 挂起。
#[cfg(any(not(windows), test))] // 条件编译属性
fn sleep_gap_detected(wall_secs: u64, mono_secs: u64) -> bool { // 定义函数 sleep_gap_detected
    wall_secs > mono_secs.saturating_add(20) // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn now_wall() -> u64 { // 定义函数 now_wall
    SystemTime::now() // 执行语句
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_secs()) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

/// 兜底监测：定期比较挂钟和单调时钟。部分平台（如 macOS / Linux）
/// 的 `Instant` 在休眠期间不会前进，而挂钟会前进，因此能检测到唤醒。
#[cfg(not(windows))] // 条件编译属性
fn spawn_clock_monitor() { // 定义函数 spawn_clock_monitor
    std::thread::spawn(|| { // 字段/参数 std
        const TICK: Duration = Duration::from_secs(5); // 定义常量 TICK
        let mut last_tick = Instant::now(); // 声明可变变量 last_tick
        let mut last_wall = now_wall(); // 声明可变变量 last_wall
        loop { // 持续循环
            std::thread::sleep(TICK); // 字段/参数 std
            let now = Instant::now(); // 绑定变量 now
            let mono_secs = now.duration_since(last_tick).as_secs(); // 绑定变量 mono_secs
            let wall = now_wall(); // 绑定变量 wall
            let wall_secs = wall.saturating_sub(last_wall); // 绑定变量 wall_secs
            if sleep_gap_detected(wall_secs, mono_secs) { // 条件判断
                push(PowerEvent::Resume); // 调用 push
            } // 结束代码块
            last_tick = now; // 赋值 last_tick
            last_wall = wall; // 赋值 last_wall
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
mod windows { // 声明子模块 windows
    use super::PowerEvent; // 引入模块 super::PowerEvent
    use std::ffi::c_void; // 引入模块 std::ffi::c_void

    type Hwnd = isize; // 定义类型别名 Hwnd

    const WM_POWERBROADCAST: u32 = 0x0218; // 定义常量 WM_POWERBROADCAST
    const WM_DISPLAYCHANGE: u32 = 0x007E; // 定义常量 WM_DISPLAYCHANGE
    const WM_DPICHANGED: u32 = 0x02E0; // 定义常量 WM_DPICHANGED

    const PBT_APMSUSPEND: usize = 0x0004; // 定义常量 PBT_APMSUSPEND
    const PBT_APMRESUMECRITICAL: usize = 0x0006; // 定义常量 PBT_APMRESUMECRITICAL
    const PBT_APMRESUMESUSPEND: usize = 0x0007; // 定义常量 PBT_APMRESUMESUSPEND
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012; // 定义常量 PBT_APMRESUMEAUTOMATIC
    const PBT_POWERSETTINGCHANGE: usize = 0x8013; // 定义常量 PBT_POWERSETTINGCHANGE

    const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0; // 定义常量 DEVICE_NOTIFY_WINDOW_HANDLE
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080; // 定义常量 WS_EX_TOOLWINDOW
    const PM_REMOVE: u32 = 0x0001; // 定义常量 PM_REMOVE
    const CLASS_NAME: &str = "WallpaperRsPowerMonitor"; // 定义常量 CLASS_NAME

    #[repr(C)] // 指定内存布局方式
    #[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
    struct Guid { // 定义结构体 Guid
        data1: u32, // 字段/参数 data1
        data2: u16, // 字段/参数 data2
        data3: u16, // 字段/参数 data3
        data4: [u8; 8], // 字段/参数 data4
    } // 结束代码块

    // {BA3E0F4D-B817-4094-A2D1-D56379E6A0F3}（中文说明）
    const GUID_LIDSWITCH_STATE_CHANGE: Guid = Guid { // 定义常量 GUID_LIDSWITCH_STATE_CHANGE
        data1: 0xBA3E_0F4D, // 字段/参数 data1
        data2: 0xB817, // 字段/参数 data2
        data3: 0x4094, // 字段/参数 data3
        data4: [0xA2, 0xD1, 0xD5, 0x63, 0x79, 0xE6, 0xA0, 0xF3], // 字段/参数 data4
    }; // 结束代码块

    // {6FE69556-704A-47A0-8F24-C28D936FDA47}（中文说明）
    const GUID_CONSOLE_DISPLAY_STATE: Guid = Guid { // 定义常量 GUID_CONSOLE_DISPLAY_STATE
        data1: 0x6FE6_9556, // 字段/参数 data1
        data2: 0x704A, // 字段/参数 data2
        data3: 0x47A0, // 字段/参数 data3
        data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47], // 字段/参数 data4
    }; // 结束代码块

    // {02731015-4510-4526-99E6-E5A17EBD1AEA}（旧版显示器电源事件，兼容 Win7）
    const GUID_MONITOR_POWER_ON: Guid = Guid { // 定义常量 GUID_MONITOR_POWER_ON
        data1: 0x0273_1015, // 字段/参数 data1
        data2: 0x4510, // 字段/参数 data2
        data3: 0x4526, // 字段/参数 data3
        data4: [0x99, 0xE6, 0xE5, 0xA1, 0x7E, 0xBD, 0x1A, 0xEA], // 字段/参数 data4
    }; // 结束代码块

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
    struct Msg { // 定义结构体 Msg
        hwnd: Hwnd, // 字段/参数 hwnd
        message: u32, // 字段/参数 message
        wparam: usize, // 字段/参数 wparam
        lparam: isize, // 字段/参数 lparam
        time: u32, // 字段/参数 time
        pt_x: i32, // 字段/参数 pt_x
        pt_y: i32, // 字段/参数 pt_y
        private: u32, // 字段/参数 private
    } // 结束代码块

    pub(super) fn spawn() { // 定义公开函数 spawn
        std::thread::spawn(|| unsafe { // 字段/参数 std
            run(); // 调用 run
        }); // 结束代码块
    } // 结束代码块

    /// 抽出当前线程消息队列里的全部消息并分发。
    pub(super) unsafe fn pump_messages() { // 定义公开函数 pump_messages
        let mut msg: Msg = std::mem::zeroed(); // 声明可变变量 msg
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) > 0 { // 条件循环
            TranslateMessage(&msg); // 调用 TranslateMessage
            DispatchMessageW(&msg); // 调用 DispatchMessageW
        } // 结束代码块
    } // 结束代码块

    unsafe fn run() { // 定义函数 run
        let inst = GetModuleHandleW(std::ptr::null()); // 绑定变量 inst
        let class = to_wide(CLASS_NAME); // 绑定变量 class
        let mut wc: WndClassExW = std::mem::zeroed(); // 声明可变变量 wc
        wc.cb_size = std::mem::size_of::<WndClassExW>() as u32; // 赋值 wc.cb_size
        wc.lpfn_wndproc = Some(wnd_proc); // 赋值 wc.lpfn_wndproc
        wc.h_instance = inst; // 赋值 wc.h_instance
        wc.lpsz_class_name = class.as_ptr(); // 赋值 wc.lpsz_class_name
        if RegisterClassExW(&wc) == 0 { // 条件判断
            wp_domain::diag::note("电源事件监听：注册窗口类失败"); // 字段/参数 wp_domain
            return; // 返回结果
        } // 结束代码块
        let title = to_wide("Wallpaper Studio Power Monitor"); // 绑定变量 title
        let hwnd = CreateWindowExW( // 绑定变量 hwnd
            WS_EX_TOOLWINDOW, // 构造或分支 WS_EX_TOOLWINDOW
            class.as_ptr(), // 执行语句
            title.as_ptr(), // 执行语句
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            inst, // 传入或列举 inst
            std::ptr::null_mut(), // 字段/参数 std
        ); // 执行语句
        if hwnd == 0 { // 条件判断
            wp_domain::diag::note("电源事件监听：创建隐藏窗口失败"); // 字段/参数 wp_domain
            return; // 返回结果
        } // 结束代码块
        wp_domain::diag::note("电源事件监听：已启动"); // 字段/参数 wp_domain
        let _ = RegisterPowerSettingNotification( // 绑定变量 _
            hwnd as *mut c_void, // 执行语句
            &GUID_LIDSWITCH_STATE_CHANGE, // 执行语句
            DEVICE_NOTIFY_WINDOW_HANDLE, // 构造或分支 DEVICE_NOTIFY_WINDOW_HANDLE
        ); // 执行语句
        let _ = RegisterPowerSettingNotification( // 绑定变量 _
            hwnd as *mut c_void, // 执行语句
            &GUID_CONSOLE_DISPLAY_STATE, // 执行语句
            DEVICE_NOTIFY_WINDOW_HANDLE, // 构造或分支 DEVICE_NOTIFY_WINDOW_HANDLE
        ); // 执行语句
        let _ = RegisterPowerSettingNotification( // 绑定变量 _
            hwnd as *mut c_void, // 执行语句
            &GUID_MONITOR_POWER_ON, // 执行语句
            DEVICE_NOTIFY_WINDOW_HANDLE, // 构造或分支 DEVICE_NOTIFY_WINDOW_HANDLE
        ); // 执行语句

        let mut msg: Msg = std::mem::zeroed(); // 声明可变变量 msg
        loop { // 持续循环
            if WaitMessage() == 0 { // 条件判断
                break; // 跳出循环
            } // 结束代码块
            while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) > 0 { // 条件循环
                TranslateMessage(&msg); // 调用 TranslateMessage
                DispatchMessageW(&msg); // 调用 DispatchMessageW
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    unsafe extern "system" fn wnd_proc( // 定义函数 wnd_proc
        hwnd: Hwnd, // 字段/参数 hwnd
        msg: u32, // 字段/参数 msg
        wparam: usize, // 字段/参数 wparam
        lparam: isize, // 字段/参数 lparam
    ) -> isize { // 执行语句
        if msg == WM_POWERBROADCAST { // 条件判断
            match wparam { // 模式匹配分支
                PBT_APMSUSPEND => super::push(PowerEvent::Suspend), // 匹配分支处理
                PBT_APMRESUMECRITICAL | PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC => { // 匹配分支处理
                    super::push(PowerEvent::Resume) // 字段/参数 super
                } // 结束代码块
                PBT_POWERSETTINGCHANGE => { // 匹配分支处理
                    if let Some((guid, value)) = read_power_setting(lparam) { // 模式匹配条件分支
                        if guid == GUID_LIDSWITCH_STATE_CHANGE { // 条件判断
                            super::push(PowerEvent::LidClosed(value == 0)); // 字段/参数 super
                        } else if guid == GUID_CONSOLE_DISPLAY_STATE { // 否则若满足条件
                            // 0=关闭、1=点亮、2=变暗（仍算点亮）
                            super::push(PowerEvent::DisplayOn(value != 0)); // 字段/参数 super
                        } else if guid == GUID_MONITOR_POWER_ON { // 否则若满足条件
                            super::push(PowerEvent::DisplayOn(value != 0)); // 字段/参数 super
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块
            // 已处理：告诉系统可以继续休眠 / 唤醒流程。
            return 1; // 返回结果
        } // 结束代码块
        if msg == WM_DISPLAYCHANGE || msg == WM_DPICHANGED { // 条件判断
            super::push(PowerEvent::DisplayChanged); // 字段/参数 super
        } // 结束代码块
        DefWindowProcW(hwnd, msg, wparam, lparam) // 调用 DefWindowProcW
    } // 结束代码块

    /// `POWERBROADCAST_SETTING { GUID PowerSetting; DWORD DataLength; UCHAR Data[1]; }`（中文说明）
    unsafe fn read_power_setting(lparam: isize) -> Option<(Guid, u32)> { // 定义函数 read_power_setting
        if lparam == 0 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let base = lparam as *const u8; // 绑定变量 base
        let guid = std::ptr::read_unaligned(base as *const Guid); // 绑定变量 guid
        let len = std::ptr::read_unaligned(base.add(16) as *const u32); // 绑定变量 len
        if len < 4 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let value = std::ptr::read_unaligned(base.add(20) as *const u32); // 绑定变量 value
        Some((guid, value)) // 构造有值选项
    } // 结束代码块

    fn to_wide(s: &str) -> Vec<u16> { // 定义函数 to_wide
        s.encode_utf16().chain(std::iter::once(0)).collect() // 执行语句
    } // 结束代码块

    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn RegisterClassExW(wc: *const WndClassExW) -> u16; // 定义函数 RegisterClassExW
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
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize; // 定义函数 DefWindowProcW
        fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32; // 定义函数 PeekMessageW
        fn WaitMessage() -> i32; // 定义函数 WaitMessage
        fn TranslateMessage(msg: *const Msg) -> i32; // 定义函数 TranslateMessage
        fn DispatchMessageW(msg: *const Msg) -> isize; // 定义函数 DispatchMessageW
        fn RegisterPowerSettingNotification( // 定义函数 RegisterPowerSettingNotification
            recipient: *mut c_void, // 字段/参数 recipient
            guid: *const Guid, // 字段/参数 guid
            flags: u32, // 字段/参数 flags
        ) -> *mut c_void; // 执行语句
        #[cfg(test)] // 仅测试环境编译
        fn FindWindowW(class: *const u16, window: *const u16) -> Hwnd; // 定义函数 FindWindowW
        #[cfg(test)] // 仅测试环境编译
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32; // 定义函数 PostMessageW
    } // 结束代码块

    #[link(name = "kernel32")] // 编译属性配置
    extern "system" { // 执行语句
        fn GetModuleHandleW(name: *const u16) -> isize; // 定义函数 GetModuleHandleW
    } // 结束代码块

    #[cfg(test)] // 仅测试环境编译
    mod tests { // 声明子模块 tests
        use super::*; // 引入模块 super::*
        use std::time::{Duration, Instant}; // 引入模块 std::time::

        #[test] // 单元测试用例标记
        fn parses_power_setting_payload() { // 定义函数 parses_power_setting_payload
            #[repr(C)] // 指定内存布局方式
            struct Setting { // 定义结构体 Setting
                guid: Guid, // 字段/参数 guid
                len: u32, // 字段/参数 len
                value: u32, // 字段/参数 value
            } // 结束代码块
            let setting = Setting { // 绑定变量 setting
                guid: GUID_LIDSWITCH_STATE_CHANGE, // 字段/参数 guid
                len: 4, // 字段/参数 len
                value: 0, // 字段/参数 value
            }; // 结束代码块
            let parsed = unsafe { read_power_setting(&setting as *const Setting as isize) }; // 绑定变量 parsed
            assert_eq!( // 断言校验结果
                parsed, // 传入或列举 parsed
                Some((GUID_LIDSWITCH_STATE_CHANGE, 0)), // 构造有值选项
                "盖板状态事件应解析为「合上」" // 执行语句
            ); // 执行语句
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn hidden_window_receives_resume_broadcast() { // 定义函数 hidden_window_receives_resume_broadcast
            spawn(); // 调用 spawn
            let class = to_wide(CLASS_NAME); // 绑定变量 class
            let deadline = Instant::now() + Duration::from_secs(2); // 绑定变量 deadline
            let hwnd = loop { // 绑定变量 hwnd
                let hwnd = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) }; // 绑定变量 hwnd
                if hwnd != 0 { // 条件判断
                    break hwnd; // 跳出循环
                } // 结束代码块
                assert!(Instant::now() < deadline, "电源监听窗口未创建"); // 断言校验结果
                std::thread::sleep(Duration::from_millis(20)); // 字段/参数 std
            }; // 结束代码块
            assert_ne!( // 断言校验结果
                unsafe { PostMessageW(hwnd, WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC, 0,) }, // 不安全代码块
                0 // 执行语句
            ); // 执行语句
            let deadline = Instant::now() + Duration::from_secs(2); // 绑定变量 deadline
            loop { // 持续循环
                match super::super::try_recv() { // 模式匹配分支
                    Some(super::super::PowerEvent::Resume) => return, // 构造有值选项
                    Some(_) => {} // 构造有值选项
                    None => { // 匹配分支处理
                        assert!(Instant::now() < deadline, "未收到唤醒事件"); // 断言校验结果
                        std::thread::sleep(Duration::from_millis(10)); // 字段/参数 std
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::sleep_gap_detected; // 引入模块 super::sleep_gap_detected

    #[test] // 单元测试用例标记
    fn detects_suspend_when_wall_clock_jumps_ahead() { // 定义函数 detects_suspend_when_wall_clock_jumps_ahead
        assert!(sleep_gap_detected(3600, 1)); // 断言校验结果
        assert!(sleep_gap_detected(21, 0)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn ignores_normal_scheduler_jitter() { // 定义函数 ignores_normal_scheduler_jitter
        assert!(!sleep_gap_detected(2, 2)); // 断言校验结果
        assert!(!sleep_gap_detected(20, 2)); // 断言校验结果
        assert!(!sleep_gap_detected(5, 4)); // 断言校验结果
    } // 结束代码块
} // 结束代码块
