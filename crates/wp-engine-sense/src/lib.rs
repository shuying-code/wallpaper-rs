//! 人脸感知功能域：三态状态机、离开判定、锁定动作。
//!
//! 设计约束（见 `智能感知与UI重设计方案.md` 第 3 节）：
//! - 状态机是**纯函数**，不依赖摄像头也能单测；
//! - 没有摄像头 / 摄像头不可用时**不进行智能感知**，也不再用键鼠空闲检测
//!   代替，避免在无法确认人脸的情况下自动锁屏；
//! - 「应用锁屏」可由命中的本地人脸解除；Windows 系统锁屏位于 secure desktop，
//!   普通进程无法绕过，只做「唤醒 + 提示」，不假装已登录。

use wp_domain::config::{LockAction, SenseCfg}; // 引入模块 wp_domain::config::
use std::time::{Duration, Instant}; // 引入模块 std::time::

pub mod blur; // 声明子模块 blur
pub mod camera; // 声明子模块 camera
pub mod face; // 声明子模块 face
mod infer; // 声明子模块 infer
pub use wp_domain::domain::sense::model; // 引入模块 wp_domain::domain::sense::model
pub use wp_domain::domain::sense::stats; // 引入模块 wp_domain::domain::sense::stats

pub use wp_domain::domain::sense::stats::DailyStats; // 引入模块 wp_domain::domain::sense::stats::Dail...
pub use infer::{prefetch_runtime, prefetch_runtime_manual, runtime_present}; // 引入模块 infer::

pub use wp_domain::contracts::sense::{FaceHit, Presence, SenseStatus}; // 引入模块 wp_domain::contracts::sense::

/// 喂给状态机的事件。
#[derive(Clone, Debug)] // 派生常用特征实现
pub enum SenseEvent { // 定义枚举 SenseEvent
    /// 检测到一张人脸。
    Face(FaceHit), // 调用 Face
    /// 本帧没有检测到人脸。
    NoFace, // 构造或分支 NoFace
    /// 摄像头不可用：暂停感知并取消倒计时，但不执行锁屏。
    CameraLost, // 构造或分支 CameraLost
    /// 键鼠 / 触控有输入。
    InputActivity, // 构造或分支 InputActivity
    /// 时间推进（由 UI 每帧调用，内部按 wall clock 计算）。
    Tick, // 构造或分支 Tick
    /// 用户手动「立即锁定」。
    ManualLock, // 构造或分支 ManualLock
    /// 连续多次定时身份验证未通过，立即锁定。
    VerificationFailed(u32), // 调用 VerificationFailed
    /// 用户手动「我还在」。
    ManualPresent, // 构造或分支 ManualPresent
} // 结束代码块

/// 状态机输出的副作用，由 UI / 执行器消费。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub enum SenseEffect { // 定义枚举 SenseEffect
    /// 进入倒计时，附剩余秒数。
    EnterCountdown(u32), // 调用 EnterCountdown
    /// 取消倒计时（人回来了）。
    CancelCountdown, // 构造或分支 CancelCountdown
    /// 立即执行锁定动作序列。
    Lock, // 构造或分支 Lock
    /// 识别到已授权本人，解除应用锁屏（或唤醒系统锁屏）。
    Unlock, // 构造或分支 Unlock
    /// 壁纸虚化开关。
    BlurWallpaper(bool), // 调用 BlurWallpaper
    /// 记录一条事件。
    Log(String), // 调用 Log
} // 结束代码块

/// 状态机。时间基准用注入的 `Instant`，便于单测。
pub struct SenseEngine { // 定义结构体 SenseEngine
    presence: Presence, // 字段/参数 presence
    present_since: Option<Instant>, // 字段/参数 present_since
    miss_since: Option<Instant>, // 字段/参数 miss_since
    countdown_deadline: Option<Instant>, // 字段/参数 countdown_deadline
    countdown_total: u32, // 字段/参数 countdown_total
    /// 倒计时到点后进入的「二次确认」宽限截止时间。
    confirm_deadline: Option<Instant>, // 字段/参数 confirm_deadline
    face: Option<FaceHit>, // 字段/参数 face
    stranger_latched: bool, // 字段/参数 stranger_latched
    last_event: String, // 字段/参数 last_event
    last_input: Instant, // 字段/参数 last_input
} // 结束代码块

impl Default for SenseEngine { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::new(Instant::now()) // 执行语句
    } // 结束代码块
} // 结束代码块

impl SenseEngine { // 实现方法或特征
    pub fn new(now: Instant) -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            presence: Presence::Unknown, // 字段/参数 presence
            present_since: None, // 字段/参数 present_since
            miss_since: None, // 字段/参数 miss_since
            countdown_deadline: None, // 字段/参数 countdown_deadline
            countdown_total: 0, // 字段/参数 countdown_total
            confirm_deadline: None, // 字段/参数 confirm_deadline
            face: None, // 字段/参数 face
            stranger_latched: false, // 字段/参数 stranger_latched
            last_event: "等待首帧".to_string(), // 字段/参数 last_event
            last_input: now, // 字段/参数 last_input
        } // 结束代码块
    } // 结束代码块

    pub fn presence(&self) -> Presence { // 定义公开函数 presence
        self.presence // 执行语句
    } // 结束代码块

    /// 推进状态机。`now` 由调用方提供，保证可测试。
    pub fn step(&mut self, now: Instant, ev: &SenseEvent, cfg: &SenseCfg) -> Vec<SenseEffect> { // 定义公开函数 step
        let mut out = Vec::new(); // 声明可变变量 out
        let grace = Duration::from_secs(cfg.grace_secs as u64); // 绑定变量 grace
        match ev { // 模式匹配分支
            SenseEvent::InputActivity => { // 匹配分支处理
                self.last_input = now; // 赋值 self.last_input
                if self.presence == Presence::Countdown { // 条件判断
                    self.presence = Presence::Present; // 赋值 self.presence
                    self.countdown_deadline = None; // 赋值 self.countdown_deadline
                    self.confirm_deadline = None; // 赋值 self.confirm_deadline
                    self.present_since = Some(now); // 赋值 self.present_since
                    self.miss_since = None; // 赋值 self.miss_since
                    out.push(SenseEffect::CancelCountdown); // 执行语句
                    out.push(SenseEffect::Log("检测到输入，取消离开倒计时".into())); // 执行语句
                } // 结束代码块
            } // 结束代码块
            SenseEvent::Face(hit) => { // 匹配分支处理
                // 锁定态只接受真正的验证结果；逐帧在场检测不能触发解锁。
                if self.presence == Presence::Locked && !hit.verified { // 条件判断
                    return out; // 返回结果
                } // 结束代码块
                if hit.verified || self.face.is_none() { // 条件判断
                    self.face = Some(hit.clone()); // 赋值 self.face
                } // 结束代码块
                let owner_present = hit.verified && hit.authorized && hit.enrolled; // 绑定变量 owner_present
                // 只要验证到已录入本人，就立即解除应用锁屏；不再要求保持时间，
                // 画面里有其他未授权人脸也不阻止本人解锁。
                if matches!(self.presence, Presence::Locked | Presence::Stranger) // 条件判断
                    && owner_present // 执行语句
                    && cfg.auto_unlock // 执行语句
                    && !cfg.require_pin // 执行语句
                { // 开始代码块
                    self.presence = Presence::Present; // 赋值 self.presence
                    self.present_since = Some(now); // 赋值 self.present_since
                    self.miss_since = None; // 赋值 self.miss_since
                    self.countdown_deadline = None; // 赋值 self.countdown_deadline
                    self.confirm_deadline = None; // 赋值 self.confirm_deadline
                    self.countdown_total = 0; // 赋值 self.countdown_total
                    self.stranger_latched = false; // 赋值 self.stranger_latched
                    out.push(SenseEffect::Unlock); // 执行语句
                    out.push(SenseEffect::Log(format!( // 执行语句
                        "识别到已录入本人，解除锁屏：{}", // 执行语句
                        hit.name // 执行语句
                    ))); // 执行语句
                    return out; // 返回结果
                } // 结束代码块
                if hit.intruder && !owner_present { // 条件判断
                    if cfg.stranger_lock && self.presence != Presence::Stranger { // 条件判断
                        let was_locked = self.presence == Presence::Locked; // 绑定变量 was_locked
                        self.presence = Presence::Stranger; // 赋值 self.presence
                        self.stranger_latched = true; // 赋值 self.stranger_latched
                        self.countdown_deadline = None; // 赋值 self.countdown_deadline
                        self.confirm_deadline = None; // 赋值 self.confirm_deadline
                        if !was_locked { // 条件判断
                            out.push(SenseEffect::Lock); // 执行语句
                        } // 结束代码块
                        out.push(SenseEffect::Log(format!( // 执行语句
                            "检测到陌生人脸（{}），已立即锁定", // 执行语句
                            hit.name // 执行语句
                        ))); // 执行语句
                    } // 结束代码块
                    return out; // 返回结果
                } // 结束代码块
                if !hit.authorized { // 条件判断
                    // 只是本次没匹配上（距离、角度、光照），保持原在场状态；
                    // 定时验证失败次数由 UI 侧单独累计，避免误锁本人。
                    return out; // 返回结果
                } // 结束代码块
                if self.presence == Presence::Locked { // 条件判断
                    return out; // 返回结果
                } // 结束代码块
                if self.presence == Presence::Stranger { // 条件判断
                    return out; // 返回结果
                } // 结束代码块
                if self.presence != Presence::Present { // 条件判断
                    out.push(SenseEffect::Log(format!("检测到 {} 在场", hit.name))); // 执行语句
                } // 结束代码块
                self.presence = Presence::Present; // 赋值 self.presence
                self.miss_since = None; // 赋值 self.miss_since
                self.countdown_deadline = None; // 赋值 self.countdown_deadline
                self.confirm_deadline = None; // 赋值 self.confirm_deadline
                self.countdown_total = 0; // 赋值 self.countdown_total
                if self.present_since.is_none() { // 条件判断
                    self.present_since = Some(now); // 赋值 self.present_since
                } // 结束代码块
            } // 结束代码块
            SenseEvent::NoFace => { // 匹配分支处理
                self.face = None; // 赋值 self.face
                match self.presence { // 模式匹配分支
                    Presence::Present => { // 匹配分支处理
                        let miss = *self.miss_since.get_or_insert(now); // 绑定变量 miss
                        // 宽限期内的短暂丢帧不算离开；超过宽限后立刻进入倒计时，
                        // 但锁定截止时间从第一次丢脸算起，保证「设置多少秒就等多少秒」。
                        let away = now.saturating_duration_since(miss); // 绑定变量 away
                        if cfg.away_secs > 0 && away >= grace { // 条件判断
                            let need = Duration::from_secs(cfg.away_secs.max(1) as u64); // 绑定变量 need
                            let deadline = miss + need; // 绑定变量 deadline
                            let left = // 绑定变量 left
                                deadline.saturating_duration_since(now).as_secs().max(1) as u32; // 执行语句
                            self.presence = Presence::Countdown; // 赋值 self.presence
                            self.countdown_total = cfg.away_secs; // 赋值 self.countdown_total
                            self.countdown_deadline = Some(deadline); // 赋值 self.countdown_deadline
                            self.confirm_deadline = None; // 赋值 self.confirm_deadline
                            out.push(SenseEffect::EnterCountdown(left)); // 执行语句
                            out.push(SenseEffect::Log(format!( // 执行语句
                                "连续 {} 秒无人脸，{} 秒后锁定", // 执行语句
                                away.as_secs(), // 执行语句
                                left // 执行语句
                            ))); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    Presence::Unknown => { // 匹配分支处理
                        // 启动即无人脸不锁，只记录。
                        self.present_since = None; // 赋值 self.present_since
                    } // 结束代码块
                    _ => {} // 匹配分支处理
                } // 结束代码块
            } // 结束代码块
            SenseEvent::CameraLost => { // 匹配分支处理
                self.face = None; // 赋值 self.face
                match self.presence { // 模式匹配分支
                    Presence::Present | Presence::Countdown => { // 匹配分支处理
                        let was_counting = self.presence == Presence::Countdown; // 绑定变量 was_counting
                        self.presence = Presence::Unknown; // 赋值 self.presence
                        self.present_since = None; // 赋值 self.present_since
                        self.miss_since = None; // 赋值 self.miss_since
                        self.countdown_deadline = None; // 赋值 self.countdown_deadline
                        self.confirm_deadline = None; // 赋值 self.confirm_deadline
                        self.countdown_total = 0; // 赋值 self.countdown_total
                        if was_counting { // 条件判断
                            out.push(SenseEffect::CancelCountdown); // 执行语句
                        } // 结束代码块
                        out.push(SenseEffect::Log( // 执行语句
                            "摄像头不可用：已暂停智能感知，不执行自动锁屏".into(), // 执行语句
                        )); // 执行语句
                    } // 结束代码块
                    Presence::Locked | Presence::Stranger => { // 匹配分支处理
                        // 已经锁定就保持锁定，只是暂停自动解锁。
                    } // 结束代码块
                    Presence::Unknown => {} // 匹配分支处理
                } // 结束代码块
            } // 结束代码块
            SenseEvent::Tick => { // 匹配分支处理
                if self.presence == Presence::Countdown { // 条件判断
                    if let Some(deadline) = self.confirm_deadline { // 模式匹配条件分支
                        // 二次确认窗口：仍然无人脸才真正锁屏。
                        if now >= deadline { // 条件判断
                            self.presence = Presence::Locked; // 赋值 self.presence
                            self.countdown_deadline = None; // 赋值 self.countdown_deadline
                            self.confirm_deadline = None; // 赋值 self.confirm_deadline
                            out.push(SenseEffect::Lock); // 执行语句
                            out.push(SenseEffect::Log("二次确认仍无人，执行锁定".into())); // 执行语句
                        } // 结束代码块
                    } else if let Some(deadline) = self.countdown_deadline { // 否则若满足条件
                        if now >= deadline { // 条件判断
                            if cfg.confirm_second_pass { // 条件判断
                                let grace = Duration::from_secs(cfg.grace_secs.max(1) as u64); // 绑定变量 grace
                                self.confirm_deadline = Some(now + grace); // 赋值 self.confirm_deadline
                                out.push(SenseEffect::Log(format!( // 执行语句
                                    "倒计时结束，再确认 {} 秒", // 执行语句
                                    grace.as_secs() // 执行语句
                                ))); // 执行语句
                            } else { // 否则分支
                                self.presence = Presence::Locked; // 赋值 self.presence
                                self.countdown_deadline = None; // 赋值 self.countdown_deadline
                                out.push(SenseEffect::Lock); // 执行语句
                                out.push(SenseEffect::Log("离开超时，执行锁定".into())); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                // 键鼠活动续期：有输入就重置离开计时。
                if cfg.input_reset_secs > 0 // 条件判断
                    && self.presence == Presence::Present // 执行语句
                    && now.saturating_duration_since(self.last_input) < Duration::from_secs(1) // 执行语句
                { // 开始代码块
                    self.miss_since = None; // 赋值 self.miss_since
                } // 结束代码块
            } // 结束代码块
            SenseEvent::ManualLock => { // 匹配分支处理
                self.presence = Presence::Locked; // 赋值 self.presence
                self.countdown_deadline = None; // 赋值 self.countdown_deadline
                self.confirm_deadline = None; // 赋值 self.confirm_deadline
                self.stranger_latched = false; // 赋值 self.stranger_latched
                out.push(SenseEffect::Lock); // 执行语句
                out.push(SenseEffect::Log("手动锁定".into())); // 执行语句
            } // 结束代码块
            SenseEvent::VerificationFailed(count) => { // 匹配分支处理
                if matches!( // 条件判断
                    self.presence, // 执行语句
                    Presence::Present | Presence::Countdown | Presence::Unknown // 执行语句
                ) { // 执行语句
                    self.presence = Presence::Locked; // 赋值 self.presence
                    self.countdown_deadline = None; // 赋值 self.countdown_deadline
                    self.confirm_deadline = None; // 赋值 self.confirm_deadline
                    self.stranger_latched = false; // 赋值 self.stranger_latched
                    out.push(SenseEffect::Lock); // 执行语句
                    out.push(SenseEffect::Log(format!( // 执行语句
                        "连续 {count} 次身份验证未通过，已立即锁定" // 执行语句
                    ))); // 执行语句
                } // 结束代码块
            } // 结束代码块
            SenseEvent::ManualPresent => { // 匹配分支处理
                self.presence = Presence::Present; // 赋值 self.presence
                self.face = None; // 赋值 self.face
                self.present_since = Some(now); // 赋值 self.present_since
                self.miss_since = None; // 赋值 self.miss_since
                self.countdown_deadline = None; // 赋值 self.countdown_deadline
                self.confirm_deadline = None; // 赋值 self.confirm_deadline
                self.countdown_total = 0; // 赋值 self.countdown_total
                self.stranger_latched = false; // 赋值 self.stranger_latched
                out.push(SenseEffect::CancelCountdown); // 执行语句
                out.push(SenseEffect::Log("我还在：重置离开计时".into())); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if let Some(SenseEffect::Log(l)) = out.last() { // 模式匹配条件分支
            self.last_event = l.clone(); // 赋值 self.last_event
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn status(&self, now: Instant) -> SenseStatus { // 定义公开函数 status
        SenseStatus { // 构造或分支 SenseStatus
            presence: self.presence, // 字段/参数 presence
            present_for: self // 字段/参数 present_for
                .present_since // 调用方法 present_since
                .map(|t| now.saturating_duration_since(t)) // 映射转换值
                .unwrap_or_default(), // 调用方法 unwrap_or_default
            away_for: self // 字段/参数 away_for
                .miss_since // 调用方法 miss_since
                .map(|t| now.saturating_duration_since(t)) // 映射转换值
                .unwrap_or_default(), // 调用方法 unwrap_or_default
            face: self.face.clone(), // 字段/参数 face
            countdown_total: self.countdown_total, // 字段/参数 countdown_total
            countdown_left: self // 字段/参数 countdown_left
                .confirm_deadline // 调用方法 confirm_deadline
                .or(self.countdown_deadline) // 调用方法 or
                .map(|d| d.saturating_duration_since(now)) // 映射转换值
                .unwrap_or_default(), // 调用方法 unwrap_or_default
            last_event: self.last_event.clone(), // 字段/参数 last_event
            stranger_latched: self.stranger_latched, // 字段/参数 stranger_latched
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 前台窗口是否覆盖整块显示器（视频 / 游戏 / 演示）。仅 Windows 有可靠实现；
/// 其它平台返回 `false`，避免误判成「一直在全屏」而永久跳过判定。
pub fn foreground_fullscreen() -> bool { // 定义公开函数 foreground_fullscreen
    platform_foreground_fullscreen() // 调用 platform_foreground_fullscreen
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn platform_foreground_fullscreen() -> bool { // 定义函数 platform_foreground_fullscreen
    #[repr(C)] // 指定内存布局方式
    struct MonitorInfo { // 定义结构体 MonitorInfo
        cb_size: u32, // 字段/参数 cb_size
        rc_monitor: MonitorRect, // 字段/参数 rc_monitor
        rc_work: MonitorRect, // 字段/参数 rc_work
        flags: u32, // 字段/参数 flags
    } // 结束代码块
    #[repr(C)] // 指定内存布局方式
    #[derive(Clone, Copy, Default)] // 派生常用特征实现
    struct MonitorRect { // 定义结构体 MonitorRect
        left: i32, // 字段/参数 left
        top: i32, // 字段/参数 top
        right: i32, // 字段/参数 right
        bottom: i32, // 字段/参数 bottom
    } // 结束代码块
    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize; // 定义函数 MonitorFromWindow
        fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32; // 定义函数 GetMonitorInfoW
        fn GetClassNameW(hwnd: isize, buf: *mut u16, max: i32) -> i32; // 定义函数 GetClassNameW
        fn IsWindowVisible(hwnd: isize) -> i32; // 定义函数 IsWindowVisible
    } // 结束代码块
    const MONITOR_DEFAULTTONEAREST: u32 = 2; // 定义常量 MONITOR_DEFAULTTONEAREST

    let hwnd = wp_infra_platform::platform::winhide::foreground_window(); // 绑定变量 hwnd
    if hwnd == 0 || unsafe { IsWindowVisible(hwnd) } == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    // 桌面 / 任务栏本身不算全屏内容。
    let mut class_buf = [0u16; 64]; // 声明可变变量 class_buf
    let n = unsafe { GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32) }; // 绑定变量 n
    if n > 0 { // 条件判断
        let class = String::from_utf16_lossy(&class_buf[..n as usize]); // 绑定变量 class
        if matches!( // 条件判断
            class.as_str(), // 执行语句
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" // 执行语句
        ) { // 执行语句
            return false; // 返回结果
        } // 结束代码块
    } // 结束代码块

    let Some((left, top, right, bottom)) = // 绑定变量 Some
        wp_infra_platform::platform::winhide::window_rect(hwnd) // 字段/参数 wp_infra_platform
    else { // 否则分支
        return false; // 返回结果
    }; // 结束代码块
    let mon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }; // 绑定变量 mon
    if mon == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let mut mi = MonitorInfo { // 声明可变变量 mi
        cb_size: std::mem::size_of::<MonitorInfo>() as u32, // 字段/参数 cb_size
        rc_monitor: MonitorRect::default(), // 字段/参数 rc_monitor
        rc_work: MonitorRect::default(), // 字段/参数 rc_work
        flags: 0, // 字段/参数 flags
    }; // 结束代码块
    if unsafe { GetMonitorInfoW(mon, &mut mi) } == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let tol = 2; // 绑定变量 tol
    let m = &mi.rc_monitor; // 绑定变量 m
    left <= m.left + tol && top <= m.top + tol && right >= m.right - tol && bottom >= m.bottom - tol // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn platform_foreground_fullscreen() -> bool { // 定义函数 platform_foreground_fullscreen
    false // 布尔常量值
} // 结束代码块

/// 执行「锁定动作」序列。返回每一步的结果，UI 按实际结果展示。
pub fn run_lock_actions(actions: &[LockAction]) -> Vec<(LockAction, Result<(), String>)> { // 定义公开函数 run_lock_actions
    actions.iter().map(|a| (*a, run_lock_action(*a))).collect() // 执行语句
} // 结束代码块

pub fn run_lock_action(action: LockAction) -> Result<(), String> { // 定义公开函数 run_lock_action
    match action { // 模式匹配分支
        LockAction::Blur => Ok(()), // 匹配分支处理
        LockAction::MonitorOff => monitor_off(), // 匹配分支处理
        LockAction::Mute => toggle_mute(), // 匹配分支处理
        LockAction::Lock => lock_workstation(), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 点亮显示器并临时阻止系统休眠。
///
/// 刻意不模拟鼠标 / 键盘：在系统锁屏（安全桌面）下注入输入会把 Windows 登录
/// 界面顶到前台，看起来像“解锁时突然要求验证”。应用锁屏不需要任何输入，
/// 系统锁屏也只能由 Windows 自己验证。
pub fn wake_screen() -> Result<(), String> { // 定义公开函数 wake_screen
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        #[link(name = "kernel32")] // 编译属性配置
        extern "system" { // 执行语句
            fn SetThreadExecutionState(flags: u32) -> u32; // 定义函数 SetThreadExecutionState
        } // 结束代码块
        const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001; // 定义常量 ES_SYSTEM_REQUIRED
        const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002; // 定义常量 ES_DISPLAY_REQUIRED
        unsafe { // 不安全代码块
            // 不带 ES_CONTINUOUS：本次调用唤醒显示 / 重置空闲计时后自动失效。
            SetThreadExecutionState(ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED); // 调用 SetThreadExecutionState
        } // 结束代码块
        // 这里必须异步广播。同步 SendMessage 会等待每个顶层窗口处理完消息；
        // 只要桌面里有一个进程（例如 WPS）没有及时抽消息，人脸解锁就会卡在
        // UI 线程上，Windows 会记录为 AppHangXProcB1，窗口永远回不到桌面。
        broadcast_monitor_power(true); // 调用 broadcast_monitor_power
        Ok(()) // 返回成功结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        Err("当前平台不支持唤醒".to_string()) // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn lock_workstation() -> Result<(), String> { // 定义公开函数 lock_workstation
    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn LockWorkStation() -> i32; // 定义函数 LockWorkStation
    } // 结束代码块
    if unsafe { LockWorkStation() } != 0 { // 条件判断
        Ok(()) // 返回成功结果
    } else { // 否则分支
        Err("LockWorkStation 调用失败".to_string()) // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn lock_workstation() -> Result<(), String> { // 定义公开函数 lock_workstation
    Err("当前平台不支持锁屏".to_string()) // 返回错误结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn monitor_off() -> Result<(), String> { // 定义公开函数 monitor_off
    broadcast_monitor_power(false); // 调用 broadcast_monitor_power
    Ok(()) // 返回成功结果
} // 结束代码块

/// 广播 `SC_MONITORPOWER`。
///
/// 使用 `PostMessage` 而不是 `SendMessage`：`HWND_BROADCAST` 的同步发送会逐个
/// 等待所有顶层窗口处理消息，任何未响应的进程都会把调用线程（这里是 UI 线程）
/// 一起拖死。异步投递只排队，不等待其他进程。
#[cfg(windows)] // 条件编译属性
fn broadcast_monitor_power(on: bool) { // 定义函数 broadcast_monitor_power
    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn PostMessageA(hwnd: isize, msg: u32, w: usize, l: isize) -> i32; // 定义函数 PostMessageA
    } // 结束代码块
    const WM_SYSCOMMAND: u32 = 0x0112; // 定义常量 WM_SYSCOMMAND
    const SC_MONITORPOWER: usize = 0xF170; // 定义常量 SC_MONITORPOWER
    const HWND_BROADCAST: isize = 0xFFFF; // 定义常量 HWND_BROADCAST
    unsafe { // 不安全代码块
        // -1 = 打开显示器；2 = 关闭。
        PostMessageA( // 调用 PostMessageA
            HWND_BROADCAST, // 构造或分支 HWND_BROADCAST
            WM_SYSCOMMAND, // 构造或分支 WM_SYSCOMMAND
            SC_MONITORPOWER, // 构造或分支 SC_MONITORPOWER
            if on { -1 } else { 2 }, // 条件判断
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn monitor_off() -> Result<(), String> { // 定义公开函数 monitor_off
    Err("当前平台不支持息屏".to_string()) // 返回错误结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn toggle_mute() -> Result<(), String> { // 定义公开函数 toggle_mute
    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize); // 定义函数 keybd_event
    } // 结束代码块
    const VK_VOLUME_MUTE: u8 = 0xAD; // 定义常量 VK_VOLUME_MUTE
    const KEYEVENTF_KEYUP: u32 = 0x0002; // 定义常量 KEYEVENTF_KEYUP
    unsafe { // 不安全代码块
        keybd_event(VK_VOLUME_MUTE, 0, 0, 0); // 调用 keybd_event
        keybd_event(VK_VOLUME_MUTE, 0, KEYEVENTF_KEYUP, 0); // 调用 keybd_event
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn toggle_mute() -> Result<(), String> { // 定义公开函数 toggle_mute
    Err("当前平台不支持静音".to_string()) // 返回错误结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    fn cfg(away: u32) -> SenseCfg { // 定义函数 cfg
        let mut c = SenseCfg::default(); // 声明可变变量 c
        c.away_secs = away; // 赋值 c.away_secs
        c.grace_secs = 3; // 赋值 c.grace_secs
        c.auto_unlock = true; // 赋值 c.auto_unlock
        c // 执行语句
    } // 结束代码块

    fn hit(authorized: bool) -> FaceHit { // 定义函数 hit
        FaceHit { // 构造或分支 FaceHit
            name: "张 Z".into(), // 字段/参数 name
            similarity: 0.98, // 字段/参数 similarity
            authorized, // 传入或列举 authorized
            enrolled: authorized, // 字段/参数 enrolled
            verified: true, // 字段/参数 verified
            intruder: !authorized, // 字段/参数 intruder
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn unknown_never_locks_on_startup() { // 定义函数 unknown_never_locks_on_startup
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let t0 = Instant::now(); // 绑定变量 t0
        let out = e.step(t0 + Duration::from_secs(60), &SenseEvent::NoFace, &cfg(10)); // 绑定变量 out
        assert!(out.is_empty()); // 断言校验结果
        assert_eq!(e.presence(), Presence::Unknown); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn face_present_then_away_enters_countdown_and_locks() { // 定义函数 face_present_then_away_enters_countdown_and_locks
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        // 本用例覆盖「倒计时到点即锁」的基线路径；二次确认另有专门用例。
        let mut c = cfg(10); // 声明可变变量 c
        c.confirm_second_pass = false; // 赋值 c.confirm_second_pass
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
        // 丢帧：进入 present 后第一次 miss 记录起点
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
        // 超过宽限 → 倒计时；截止时间从第一次丢脸（t+1）起算 10 秒
        let out = e.step(t0 + Duration::from_secs(4), &SenseEvent::NoFace, &c); // 绑定变量 out
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        assert!(out // 断言校验结果
            .iter() // 调用方法 iter
            .any(|x| matches!(x, SenseEffect::EnterCountdown(_)))); // 调用方法 any
        // 倒计时未到点：不锁
        let out = e.step(t0 + Duration::from_secs(10), &SenseEvent::Tick, &c); // 绑定变量 out
        assert!(out.is_empty()); // 断言校验结果
        // 到点锁屏
        let out = e.step(t0 + Duration::from_secs(11), &SenseEvent::Tick, &c); // 绑定变量 out
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
        assert!(out.contains(&SenseEffect::Lock)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn face_returns_cancels_countdown() { // 定义函数 face_returns_cancels_countdown
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(5); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        e.step(t0 + Duration::from_secs(4), &SenseEvent::NoFace, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_secs(5), // 执行语句
            &SenseEvent::Face(hit(true)), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn enrolled_owner_unlocks_even_after_stranger_lock() { // 定义函数 enrolled_owner_unlocks_even_after_stranger_lock
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(false)), &c); // 执行语句
        assert_eq!(e.presence(), Presence::Stranger); // 断言校验结果
        // 只要已录入本人重新出现，就立即解除陌生人锁定。
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_secs(2), // 执行语句
            &SenseEvent::Face(hit(true)), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert!(out.contains(&SenseEffect::Unlock)); // 断言校验结果
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn failed_verification_does_not_latch_stranger() { // 定义函数 failed_verification_does_not_latch_stranger
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::ManualLock, &c); // 执行语句
        let mut failed = hit(true); // 声明可变变量 failed
        failed.authorized = false; // 赋值 failed.authorized
        failed.enrolled = false; // 赋值 failed.enrolled
        failed.intruder = false; // 赋值 failed.intruder
        let out = e.step(t0 + Duration::from_secs(3), &SenseEvent::Face(failed), &c); // 绑定变量 out
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
        assert!(!e.status(t0).stranger_latched); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn verified_owner_wins_over_intruder_flag() { // 定义函数 verified_owner_wins_over_intruder_flag
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        let mut mixed = hit(true); // 声明可变变量 mixed
        mixed.intruder = true; // 赋值 mixed.intruder
        let out = e.step(t0, &SenseEvent::Face(mixed), &c); // 绑定变量 out
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn manual_lock_then_authorized_face_unlocks_immediately() { // 定义函数 manual_lock_then_authorized_face_unlocks_immediately
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::ManualLock, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_secs(3), // 执行语句
            &SenseEvent::Face(hit(true)), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert!(out.contains(&SenseEffect::Unlock)); // 断言校验结果
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn require_pin_suppresses_unlock_hint() { // 定义函数 require_pin_suppresses_unlock_hint
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let mut c = cfg(10); // 声明可变变量 c
        c.require_pin = true; // 赋值 c.require_pin
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::ManualLock, &c); // 执行语句
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_secs(3), // 执行语句
            &SenseEvent::Face(hit(true)), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert!(!out.contains(&SenseEffect::Unlock)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn failed_verification_does_not_block_later_owner_unlock() { // 定义函数 failed_verification_does_not_block_later_owner_unlock
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::ManualLock, &c); // 执行语句
        let mut failed = hit(true); // 声明可变变量 failed
        failed.authorized = false; // 赋值 failed.authorized
        failed.enrolled = false; // 赋值 failed.enrolled
        failed.intruder = false; // 赋值 failed.intruder
        let out = e.step(t0 + Duration::from_secs(2), &SenseEvent::Face(failed), &c); // 绑定变量 out
        assert!(!out.contains(&SenseEffect::Unlock)); // 断言校验结果
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_millis(2_100), // 执行语句
            &SenseEvent::Face(hit(true)), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert!(out.contains(&SenseEffect::Unlock)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn presence_only_face_never_unlocks() { // 定义函数 presence_only_face_never_unlocks
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::ManualLock, &c); // 执行语句
        let hit = FaceHit { // 绑定变量 hit
            name: "未录入人脸".into(), // 字段/参数 name
            similarity: 0.0, // 字段/参数 similarity
            authorized: true, // 字段/参数 authorized
            enrolled: false, // 字段/参数 enrolled
            verified: false, // 字段/参数 verified
            intruder: false, // 字段/参数 intruder
        }; // 结束代码块
        e.step( // 执行语句
            t0 + Duration::from_secs(3), // 执行语句
            &SenseEvent::Face(hit.clone()), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        let out = e.step(t0 + Duration::from_secs(8), &SenseEvent::Face(hit), &c); // 绑定变量 out
        assert!(!out.contains(&SenseEffect::Unlock)); // 断言校验结果
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn camera_lost_cancels_countdown_without_locking() { // 定义函数 camera_lost_cancels_countdown_without_locking
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(5); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        e.step(t0 + Duration::from_secs(4), &SenseEvent::NoFace, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        let out = e.step(t0 + Duration::from_secs(5), &SenseEvent::CameraLost, &c); // 绑定变量 out
        assert_eq!(e.presence(), Presence::Unknown); // 断言校验结果
        assert!(out.contains(&SenseEffect::CancelCountdown)); // 断言校验结果
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果
        // 后续 Tick 不能因为旧倒计时继续锁屏。
        let out = e.step(t0 + Duration::from_secs(30), &SenseEvent::Tick, &c); // 绑定变量 out
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn presence_only_hit_does_not_overwrite_verified_identity() { // 定义函数 presence_only_hit_does_not_overwrite_verified_identity
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        let mut presence = hit(true); // 声明可变变量 presence
        presence.name = "待验证人脸".into(); // 赋值 presence.name
        presence.similarity = 0.0; // 赋值 presence.similarity
        presence.enrolled = false; // 赋值 presence.enrolled
        presence.verified = false; // 赋值 presence.verified
        e.step(t0 + Duration::from_secs(1), &SenseEvent::Face(presence), &c); // 执行语句
        let face = e.status(t0 + Duration::from_secs(1)).face.expect("face"); // 绑定变量 face
        assert_eq!(face.name, "张 Z"); // 断言校验结果
        assert!(face.verified); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn input_activity_resets_countdown() { // 定义函数 input_activity_resets_countdown
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(5); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        e.step(t0 + Duration::from_secs(4), &SenseEvent::NoFace, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        let out = e.step(t0 + Duration::from_secs(5), &SenseEvent::InputActivity, &c); // 绑定变量 out
        assert!(out.contains(&SenseEffect::CancelCountdown)); // 断言校验结果
    } // 结束代码块

    /// 二次确认：倒计时到点先不锁，宽限期结束后仍无人脸才锁；
    /// 宽限期内人脸回来则取消。
    #[test] // 单元测试用例标记
    fn second_pass_delays_lock_until_grace_expires() { // 定义函数 second_pass_delays_lock_until_grace_expires
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let mut c = cfg(5); // 声明可变变量 c
        c.grace_secs = 2; // 赋值 c.grace_secs
        c.confirm_second_pass = true; // 赋值 c.confirm_second_pass
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        e.step(t0 + Duration::from_secs(3), &SenseEvent::NoFace, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果

        // 倒计时到点：进入二次确认，不立即锁。
        let out = e.step(t0 + Duration::from_secs(6), &SenseEvent::Tick, &c); // 绑定变量 out
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果

        // 宽限期内回来：取消，不锁。
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_secs(7), // 执行语句
            &SenseEvent::Face(hit(true)), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
        assert!(!out.contains(&SenseEffect::Lock)); // 断言校验结果
    } // 结束代码块

    /// 二次确认宽限结束仍无人：锁定。
    #[test] // 单元测试用例标记
    fn second_pass_locks_after_grace_when_still_away() { // 定义函数 second_pass_locks_after_grace_when_still_away
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let mut c = cfg(5); // 声明可变变量 c
        c.grace_secs = 2; // 赋值 c.grace_secs
        c.confirm_second_pass = true; // 赋值 c.confirm_second_pass
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        e.step(t0 + Duration::from_secs(3), &SenseEvent::NoFace, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        e.step(t0 + Duration::from_secs(6), &SenseEvent::Tick, &c); // 执行语句
        assert_eq!(e.presence(), Presence::Countdown); // 断言校验结果
        let out = e.step(t0 + Duration::from_secs(8), &SenseEvent::Tick, &c); // 绑定变量 out
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
        assert!(out.contains(&SenseEffect::Lock)); // 断言校验结果
    } // 结束代码块

    /// 关闭二次确认时，倒计时到点立即锁。
    #[test] // 单元测试用例标记
    fn no_second_pass_locks_at_deadline() { // 定义函数 no_second_pass_locks_at_deadline
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let mut c = cfg(5); // 声明可变变量 c
        c.confirm_second_pass = false; // 赋值 c.confirm_second_pass
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        e.step(t0 + Duration::from_secs(1), &SenseEvent::NoFace, &c); // 执行语句
        e.step(t0 + Duration::from_secs(4), &SenseEvent::NoFace, &c); // 执行语句
        let out = e.step(t0 + Duration::from_secs(6), &SenseEvent::Tick, &c); // 绑定变量 out
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
        assert!(out.contains(&SenseEffect::Lock)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn repeated_verification_failures_lock_immediately() { // 定义函数 repeated_verification_failures_lock_immediately
        let mut e = SenseEngine::new(Instant::now()); // 声明可变变量 e
        let c = cfg(10); // 绑定变量 c
        let t0 = Instant::now(); // 绑定变量 t0
        e.step(t0, &SenseEvent::Face(hit(true)), &c); // 执行语句
        assert_eq!(e.presence(), Presence::Present); // 断言校验结果
        let out = e.step( // 绑定变量 out
            t0 + Duration::from_secs(180), // 执行语句
            &SenseEvent::VerificationFailed(5), // 执行语句
            &c, // 执行语句
        ); // 执行语句
        assert_eq!(e.presence(), Presence::Locked); // 断言校验结果
        assert!(out.contains(&SenseEffect::Lock)); // 断言校验结果
        assert!(out.iter().any(|effect| matches!( // 断言校验结果
            effect, // 传入或列举 effect
            SenseEffect::Log(text) if text.contains("5 次") // 执行语句
        ))); // 执行语句
    } // 结束代码块
} // 结束代码块
