//! 华硕硬件域：Aura 灯效（官方 COM）、Fan Xpert（只读 XML）、设备清单。
//!
//! 全部结论来自本机实测（见 `ac_api_findings.md`）：
//! - Aura：`AsRogAuraService.ServiceMediator.1`，免管理员，读 / 写均已验证；
//! - Fan：`\\.\Asusgio3` 的 SDDL 只给 SYSTEM / Administrators，
//!   `AsusFanControlService` 对普通会话返回 `E_ACCESSDENIED`，
//!   所以**首版只读**——读标定表与曲线，改配置只写本地，不假装能下发；
//! - 任何设备 IO 都不允许跑在 `update()` 里，统一走后台线程按 `poll_ms` 采样。

pub mod adu_guard; // 声明子模块 adu_guard
pub mod aura; // 声明子模块 aura
pub mod fan; // 声明子模块 fan
pub mod keyboard; // 声明子模块 keyboard
pub mod mouse; // 声明子模块 mouse
pub mod system; // 声明子模块 system
pub mod xml; // 声明子模块 xml

use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
use std::sync::mpsc::{channel, Receiver, Sender}; // 引入模块 std::sync::mpsc::
use std::sync::{Arc, RwLock}; // 引入模块 std::sync::
use std::time::Duration; // 引入模块 std::time::Duration

pub use wp_domain::contracts::hardware::{ // 引入模块 wp_domain::contracts::hardware::
    AuraDevice, AuraHealth, AuraSnapshot, FanChannel, FanSnapshot, LightMode, SystemSnapshot, // 构造或分支 AuraDevice
}; // 结束代码块

/// 后台采样线程回传的一条消息。
#[derive(Clone, Debug)] // 派生常用特征实现
pub enum ArmouryMsg { // 定义枚举 ArmouryMsg
    Aura(AuraSnapshot), // 调用 Aura
    Fans(FanSnapshot), // 调用 Fans
    Keyboard(keyboard::KeyboardSnapshot), // 调用 Keyboard
    Mouse(mouse::MouseSnapshot), // 调用 Mouse
    System(SystemSnapshot), // 调用 System
} // 结束代码块

/// 采样线程句柄。
pub struct ArmouryWorker { // 定义结构体 ArmouryWorker
    rx: Receiver<ArmouryMsg>, // 字段/参数 rx
    /// 与采样线程共享的最新配置：硬件设置改动无需重建线程即可生效。
    cfg: Arc<RwLock<ArmouryCfg>>, // 字段/参数 cfg
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>, // 字段/参数 stop
    /// 硬件页是否可见。不可见时暂停 Aura / 风扇采样，省掉跨进程 COM 调用。
    active: std::sync::Arc<std::sync::atomic::AtomicBool>, // 字段/参数 active
    /// 需要立即重采一次（用户点「刷新」）。
    kick: std::sync::Arc<std::sync::atomic::AtomicBool>, // 字段/参数 kick
    pub snap_aura: AuraSnapshot, // 字段/参数 snap_aura
    pub snap_fans: FanSnapshot, // 字段/参数 snap_fans
    pub snap_keyboard: keyboard::KeyboardSnapshot, // 字段/参数 snap_keyboard
    pub snap_mouse: mouse::MouseSnapshot, // 字段/参数 snap_mouse
    pub snap_system: SystemSnapshot, // 字段/参数 snap_system
} // 结束代码块

impl ArmouryWorker { // 实现方法或特征
    /// 启动采样线程。`poll_ms` 来自配置，最小 300ms。
    pub fn start(cfg: ArmouryCfg) -> Self { // 定义公开函数 start
        let (tx, rx) = channel::<ArmouryMsg>(); // 解构绑定变量
        let cfg = Arc::new(RwLock::new(cfg)); // 绑定变量 cfg
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)); // 绑定变量 stop
        let active = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)); // 绑定变量 active
        let kick = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)); // 绑定变量 kick
        let s = stop.clone(); // 绑定变量 s
        let a = active.clone(); // 绑定变量 a
        let k = kick.clone(); // 绑定变量 k
        let c = cfg.clone(); // 绑定变量 c
        std::thread::spawn(move || { // 字段/参数 std
            sample_loop(tx, s, a, k, c); // 调用 sample_loop
        }); // 结束代码块
        Self { // 构造或分支 Self
            rx, // 传入或列举 rx
            cfg, // 传入或列举 cfg
            stop, // 传入或列举 stop
            active, // 传入或列举 active
            kick, // 传入或列举 kick
            snap_aura: AuraSnapshot::default(), // 字段/参数 snap_aura
            snap_fans: FanSnapshot::default(), // 字段/参数 snap_fans
            snap_keyboard: keyboard::KeyboardSnapshot::default(), // 字段/参数 snap_keyboard
            snap_mouse: mouse::MouseSnapshot::default(), // 字段/参数 snap_mouse
            snap_system: SystemSnapshot::default(), // 字段/参数 snap_system
        } // 结束代码块
    } // 结束代码块

    /// 每帧调用：把后台采到的消息合并进快照（非阻塞）。
    pub fn poll(&mut self) { // 定义公开函数 poll
        while let Ok(msg) = self.rx.try_recv() { // 模式匹配循环
            match msg { // 模式匹配分支
                ArmouryMsg::Aura(s) => self.snap_aura = s, // 匹配分支处理
                ArmouryMsg::Fans(s) => self.snap_fans = s, // 匹配分支处理
                ArmouryMsg::Keyboard(s) => self.snap_keyboard = s, // 匹配分支处理
                ArmouryMsg::Mouse(s) => self.snap_mouse = s, // 匹配分支处理
                ArmouryMsg::System(s) => self.snap_system = s, // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 请求立即重新采样（例如用户点了「刷新」）。
    pub fn request_refresh(&self) { // 定义公开函数 request_refresh
        self.kick.store(true, std::sync::atomic::Ordering::Relaxed); // 执行语句
    } // 结束代码块

    /// 更新采样线程使用的配置。只读比较不相等时才写入，避免每帧无谓加锁写。
    pub fn update_cfg(&self, cfg: ArmouryCfg) { // 定义公开函数 update_cfg
        if let Ok(mut current) = self.cfg.write() { // 模式匹配条件分支
            if *current != cfg { // 条件判断
                *current = cfg; // 赋值 *current
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 硬件页可见时开启 Aura / 风扇采样。
    pub fn set_active(&self, on: bool) { // 定义公开函数 set_active
        self.active.store(on, std::sync::atomic::Ordering::Relaxed); // 执行语句
    } // 结束代码块

    pub fn stop(&self) { // 定义公开函数 stop
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed); // 执行语句
    } // 结束代码块
} // 结束代码块

impl Drop for ArmouryWorker { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.stop(); // 调用 stop
    } // 结束代码块
} // 结束代码块

/// 采样主循环。硬件 IO 全部在这里（后台线程）。
fn sample_loop( // 定义函数 sample_loop
    tx: Sender<ArmouryMsg>, // 字段/参数 tx
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>, // 字段/参数 stop
    active: std::sync::Arc<std::sync::atomic::AtomicBool>, // 字段/参数 active
    kick: std::sync::Arc<std::sync::atomic::AtomicBool>, // 字段/参数 kick
    cfg: Arc<RwLock<ArmouryCfg>>, // 字段/参数 cfg
) { // 执行语句
    let mut aura_slow = 0u32; // 声明可变变量 aura_slow
    let mut kb_slow = 0u32; // 声明可变变量 kb_slow
    let mut mouse_slow = 0u32; // 声明可变变量 mouse_slow
    let mut kb_first = true; // 声明可变变量 kb_first
    let mut mouse_first = true; // 声明可变变量 mouse_first
    let mut last_aura: Option<AuraSnapshot> = None; // 声明可变变量 last_aura
    let mut last_fans: Option<FanSnapshot> = None; // 声明可变变量 last_fans
    let mut last_kb: Option<keyboard::KeyboardSnapshot> = None; // 声明可变变量 last_kb
    let mut last_mouse: Option<mouse::MouseSnapshot> = None; // 声明可变变量 last_mouse
    while !stop.load(std::sync::atomic::Ordering::Relaxed) { // 条件循环
        let cfg = cfg.read().map(|c| c.clone()).unwrap_or_default(); // 绑定变量 cfg
        let interval = Duration::from_millis(cfg.poll_ms.max(300)); // 绑定变量 interval
        let active_now = active.load(std::sync::atomic::Ordering::Relaxed); // 绑定变量 active_now
        let kicked = kick.swap(false, std::sync::atomic::Ordering::Relaxed); // 绑定变量 kicked
        crate::report::thread_state( // 字段/参数 crate
            "armoury", // 执行语句
            "硬件采样（Aura / 风扇）", // 执行语句
            true, // 布尔常量值
        ); // 执行语句
        // 硬件页不可见：完全不采样（连系统概览也不读注册表 / 内存），只等信号。
        if !active_now && !kicked { // 条件判断
            crate::report::thread_state( // 字段/参数 crate
                "armoury", // 执行语句
                "硬件采样（Aura / 风扇）", // 执行语句
                false, // 布尔常量值
            ); // 执行语句
            std::thread::sleep(interval); // 字段/参数 std
            continue; // 跳过本轮继续循环
        } // 结束代码块
        // 系统概览：CPU / 内存 / 显卡，和硬件页同一节奏刷新。
        let sys = system::sample(); // 绑定变量 sys
        if tx.send(ArmouryMsg::System(sys)).is_err() { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        // Aura：COM 调用较重（LocalServer 跨进程），每 3 轮刷一次。
        if aura_slow % 3 == 0 || kicked { // 条件判断
            let snap = aura::sample(&cfg); // 绑定变量 snap
            if last_aura.as_ref() != Some(&snap) || aura_slow == 0 || kicked { // 条件判断
                last_aura = Some(snap.clone()); // 赋值 last_aura
                if tx.send(ArmouryMsg::Aura(snap)).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        aura_slow = aura_slow.wrapping_add(1); // 赋值 aura_slow
        // 风扇：只读几个小文件，每 10 轮（约 10s）刷一次即可。
        if aura_slow % 10 == 0 || kicked { // 条件判断
            let fans = fan::sample(&cfg); // 绑定变量 fans
            if last_fans.as_ref() != Some(&fans) || kicked { // 条件判断
                last_fans = Some(fans.clone()); // 赋值 last_fans
                if tx.send(ArmouryMsg::Fans(fans)).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        // 键盘：HID 读约 100ms；完整矩阵约 1s，只在首次 / 手动刷新时读。
        // 每 5 轮（约 5s）同步一次照明 / 功能状态即可，避免频繁打扰固件。
        if kb_slow % 5 == 0 || kicked || kb_first { // 条件判断
            let full = kb_first || kicked; // 绑定变量 full
            let mut kb = keyboard::sample(&cfg, full); // 声明可变变量 kb
            // 普通轮询只读设备信息 / 功能配置，不重读 4 份完整矩阵；
            // 把上一次的矩阵带过来，避免改键页在 5 秒后被空矩阵覆盖。
            if !full && kb.health_ok() { // 条件判断
                if let Some(prev) = last_kb.as_ref().filter(|prev| prev.health_ok()) { // 模式匹配条件分支
                    kb.default_base = prev.default_base.clone(); // 赋值 kb.default_base
                    kb.current_base = prev.current_base.clone(); // 赋值 kb.current_base
                    kb.default_fn = prev.default_fn.clone(); // 赋值 kb.default_fn
                    kb.current_fn = prev.current_fn.clone(); // 赋值 kb.current_fn
                } else { // 否则分支
                    // 刚插上键盘：立即补一次完整采样，改键页不用等手动刷新。
                    kb = keyboard::sample(&cfg, true); // 赋值 kb
                } // 结束代码块
            } // 结束代码块
            if last_kb.as_ref() != Some(&kb) || kicked || kb_first { // 条件判断
                last_kb = Some(kb.clone()); // 赋值 last_kb
                if tx.send(ArmouryMsg::Keyboard(kb)).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
            kb_first = false; // 赋值 kb_first
        } // 结束代码块
        kb_slow = kb_slow.wrapping_add(1); // 赋值 kb_slow
        // 鼠标：完整读取 DPI / 颜色 / 按键矩阵约 200ms，每 5 轮同步一次即可。
        if mouse_slow % 5 == 0 || kicked || mouse_first { // 条件判断
            let snap = mouse::sample(&cfg); // 绑定变量 snap
            if last_mouse.as_ref() != Some(&snap) || kicked || mouse_first { // 条件判断
                last_mouse = Some(snap.clone()); // 赋值 last_mouse
                if tx.send(ArmouryMsg::Mouse(snap)).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
            mouse_first = false; // 赋值 mouse_first
        } // 结束代码块
        mouse_slow = mouse_slow.wrapping_add(1); // 赋值 mouse_slow
        crate::report::thread_state( // 字段/参数 crate
            "armoury", // 执行语句
            "硬件采样（Aura / 风扇）", // 执行语句
            false, // 布尔常量值
        ); // 执行语句
        std::thread::sleep(interval); // 字段/参数 std
    } // 结束代码块
} // 结束代码块
