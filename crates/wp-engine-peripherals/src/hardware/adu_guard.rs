//! 华硕 `ADU.exe`（ASUS DriverHub）句柄泄漏守护服务。
//!
//! 后台低开销独立线程常驻巡检 `ADU.exe` 句柄数与内存占用（即使应用隐藏在托盘或
//! 停留在其他页面也会继续生效）。当句柄连续达到阈值（或单次超过 2 倍阈值）时，
//! 自动强制结束泄漏进程并持久化记录，避免内核句柄池耗尽拖垮桌面与任务管理器。

use wp_domain::config::AduGuardCfg; // 引入模块 wp_domain::config::AduGuardCfg
use serde::{Deserialize, Serialize}; // 引入模块 serde::
use std::collections::HashMap; // 引入模块 std::collections::HashMap
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{channel, Receiver, Sender}; // 引入模块 std::sync::mpsc::
use std::sync::{Arc, RwLock}; // 引入模块 std::sync::
use std::time::{Duration, Instant}; // 引入模块 std::time::

pub use wp_domain::contracts::hardware::{ // 引入模块 wp_domain::contracts::hardware::
    effective_threshold, format_handles, AduGuardSnapshot, AduKillEvent, AduProcessInfo, // 执行语句
    MIN_THRESHOLD, // 构造或分支 MIN_THRESHOLD
}; // 结束代码块
const MAX_HISTORY_EVENTS: usize = 50; // 定义常量 MAX_HISTORY_EVENTS
const MAX_CHART_POINTS: usize = 60; // 定义常量 MAX_CHART_POINTS
const FAIL_COOLDOWN: Duration = Duration::from_secs(15); // 定义常量 FAIL_COOLDOWN
const LOOP_SLICE: Duration = Duration::from_millis(250); // 定义常量 LOOP_SLICE

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)] // 派生常用特征实现
struct PersistedHistory { // 定义结构体 PersistedHistory
    #[serde(default)] // 序列化/反序列化属性
    total_kills: u64, // 字段/参数 total_kills
    #[serde(default)] // 序列化/反序列化属性
    history: Vec<AduKillEvent>, // 字段/参数 history
} // 结束代码块

enum AduGuardCmd { // 定义枚举 AduGuardCmd
    CheckNow, // 构造或分支 CheckNow
    KillNow(Option<u32>), // 调用 KillNow
    ClearHistory, // 构造或分支 ClearHistory
    UpdateCfg(AduGuardCfg), // 调用 UpdateCfg
} // 结束代码块

/// 句柄守护后台线程句柄。
pub struct AduGuardWorker { // 定义结构体 AduGuardWorker
    tx: Sender<AduGuardCmd>, // 字段/参数 tx
    cfg: Arc<RwLock<AduGuardCfg>>, // 字段/参数 cfg
    snapshot: Arc<RwLock<AduGuardSnapshot>>, // 字段/参数 snapshot
    stop: Arc<AtomicBool>, // 字段/参数 stop
} // 结束代码块

impl AduGuardWorker { // 实现方法或特征
    /// 启动后台 `ADU.exe` 句柄监控线程。
    pub fn start(cfg: AduGuardCfg, history_path: PathBuf) -> Self { // 定义公开函数 start
        let store = load_history(&history_path); // 绑定变量 store
        let initial = AduGuardSnapshot { // 绑定变量 initial
            supported: cfg!(windows), // 字段/参数 supported
            monitoring: cfg!(windows) && cfg.enabled, // 字段/参数 monitoring
            total_kills: store.total_kills, // 字段/参数 total_kills
            kill_history: store.history.clone(), // 字段/参数 kill_history
            ..AduGuardSnapshot::default() // 链式调用
        }; // 结束代码块
        let (tx, rx) = channel(); // 解构绑定变量
        let cfg_arc = Arc::new(RwLock::new(cfg)); // 绑定变量 cfg_arc
        let snap_arc = Arc::new(RwLock::new(initial)); // 绑定变量 snap_arc
        let stop_arc = Arc::new(AtomicBool::new(false)); // 绑定变量 stop_arc

        let worker_cfg = Arc::clone(&cfg_arc); // 绑定变量 worker_cfg
        let worker_snap = Arc::clone(&snap_arc); // 绑定变量 worker_snap
        let worker_stop = Arc::clone(&stop_arc); // 绑定变量 worker_stop
        let _ = std::thread::Builder::new() // 绑定变量 _
            .name("adu-guard".to_string()) // 调用方法 name
            .spawn(move || { // 调用方法 spawn
                worker_loop( // 调用 worker_loop
                    rx, // 传入或列举 rx
                    worker_cfg, // 传入或列举 worker_cfg
                    worker_snap, // 传入或列举 worker_snap
                    worker_stop, // 传入或列举 worker_stop
                    history_path, // 传入或列举 history_path
                    store, // 传入或列举 store
                ); // 执行语句
            }); // 结束代码块

        Self { // 构造或分支 Self
            tx, // 传入或列举 tx
            cfg: cfg_arc, // 字段/参数 cfg
            snapshot: snap_arc, // 字段/参数 snapshot
            stop: stop_arc, // 字段/参数 stop
        } // 结束代码块
    } // 结束代码块

    pub fn snapshot(&self) -> AduGuardSnapshot { // 定义公开函数 snapshot
        self.snapshot.read().map(|s| s.clone()).unwrap_or_default() // 执行语句
    } // 结束代码块

    pub fn update_cfg(&self, next: AduGuardCfg) { // 定义公开函数 update_cfg
        let changed = self // 绑定变量 changed
            .cfg // 调用方法 cfg
            .write() // 调用方法 write
            .map(|mut cur| { // 映射转换值
                if *cur != next { // 条件判断
                    *cur = next.clone(); // 赋值 *cur
                    true // 布尔常量值
                } else { // 否则分支
                    false // 布尔常量值
                } // 结束代码块
            }) // 结束代码块
            .unwrap_or(false); // 调用方法 unwrap_or
        if changed { // 条件判断
            let _ = self.tx.send(AduGuardCmd::UpdateCfg(next)); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    pub fn request_check(&self) { // 定义公开函数 request_check
        let _ = self.tx.send(AduGuardCmd::CheckNow); // 绑定变量 _
    } // 结束代码块

    pub fn request_kill(&self, pid: Option<u32>) { // 定义公开函数 request_kill
        let _ = self.tx.send(AduGuardCmd::KillNow(pid)); // 绑定变量 _
    } // 结束代码块

    pub fn clear_history(&self) { // 定义公开函数 clear_history
        let _ = self.tx.send(AduGuardCmd::ClearHistory); // 绑定变量 _
    } // 结束代码块

    pub fn stop(&self) { // 定义公开函数 stop
        self.stop.store(true, Ordering::Relaxed); // 执行语句
    } // 结束代码块
} // 结束代码块

impl Drop for AduGuardWorker { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.stop(); // 调用 stop
    } // 结束代码块
} // 结束代码块

/// 是否满足自动强制结束条件：
/// - 句柄数达到 2 倍阈值（严重泄漏）：单次命中立即结束；
/// - 句柄数达到阈值：连续 2 次命中后结束，减少瞬时波动误判。
pub(crate) fn should_trigger_auto_kill( // 定义公开函数 should_trigger_auto_kill
    handles: u32, // 字段/参数 handles
    threshold: u32, // 字段/参数 threshold
    consecutive_hits: u32, // 字段/参数 consecutive_hits
) -> bool { // 执行语句
    let th = effective_threshold(threshold); // 绑定变量 th
    if handles >= th.saturating_mul(2) { // 条件判断
        consecutive_hits >= 1 // 执行语句
    } else if handles >= th { // 否则若满足条件
        consecutive_hits >= 2 // 执行语句
    } else { // 否则分支
        false // 布尔常量值
    } // 结束代码块
} // 结束代码块

fn push_kill_event(store: &mut PersistedHistory, ev: AduKillEvent) { // 定义函数 push_kill_event
    if ev.success { // 条件判断
        store.total_kills = store.total_kills.saturating_add(1); // 赋值 store.total_kills
    } // 结束代码块
    store.history.insert(0, ev); // 执行语句
    if store.history.len() > MAX_HISTORY_EVENTS { // 条件判断
        store.history.truncate(MAX_HISTORY_EVENTS); // 执行语句
    } // 结束代码块
} // 结束代码块

fn load_history(path: &Path) -> PersistedHistory { // 定义函数 load_history
    let Ok(raw) = std::fs::read_to_string(path) else { // 绑定变量 Ok
        return PersistedHistory::default(); // 返回结果
    }; // 结束代码块
    let mut store: PersistedHistory = serde_json::from_str(&raw).unwrap_or_default(); // 声明可变变量 store
    if store.history.len() > MAX_HISTORY_EVENTS { // 条件判断
        store.history.truncate(MAX_HISTORY_EVENTS); // 执行语句
    } // 结束代码块
    store // 执行语句
} // 结束代码块

fn save_history(path: &Path, store: &PersistedHistory) { // 定义函数 save_history
    if let Some(parent) = path.parent() { // 模式匹配条件分支
        let _ = std::fs::create_dir_all(parent); // 绑定变量 _
    } // 结束代码块
    let Ok(json) = serde_json::to_string_pretty(store) else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块
    let tmp = path.with_extension("json.tmp"); // 绑定变量 tmp
    if std::fs::write(&tmp, json).is_ok() { // 条件判断
        if path.exists() { // 条件判断
            let _ = std::fs::remove_file(path); // 绑定变量 _
        } // 结束代码块
        let _ = std::fs::rename(&tmp, path); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

fn worker_loop( // 定义函数 worker_loop
    rx: Receiver<AduGuardCmd>, // 字段/参数 rx
    cfg_arc: Arc<RwLock<AduGuardCfg>>, // 字段/参数 cfg_arc
    snap_arc: Arc<RwLock<AduGuardSnapshot>>, // 字段/参数 snap_arc
    stop: Arc<AtomicBool>, // 字段/参数 stop
    history_path: PathBuf, // 字段/参数 history_path
    mut store: PersistedHistory, // 执行语句
) { // 执行语句
    let mut cfg = cfg_arc.read().map(|c| c.clone()).unwrap_or_default(); // 声明可变变量 cfg
    let mut consecutive_hits: HashMap<u32, u32> = HashMap::new(); // 声明可变变量 consecutive_hits
    let mut fail_cooldown: HashMap<u32, Instant> = HashMap::new(); // 声明可变变量 fail_cooldown
    let mut next_poll = Instant::now(); // 声明可变变量 next_poll

    while !stop.load(Ordering::Relaxed) { // 条件循环
        let mut force_check = false; // 声明可变变量 force_check
        while let Ok(cmd) = rx.try_recv() { // 模式匹配循环
            match cmd { // 模式匹配分支
                AduGuardCmd::CheckNow => force_check = true, // 匹配分支处理
                AduGuardCmd::UpdateCfg(next) => { // 匹配分支处理
                    cfg = next; // 赋值 cfg
                    if let Ok(mut s) = snap_arc.write() { // 模式匹配条件分支
                        s.monitoring = cfg!(windows) && cfg.enabled; // 赋值 s.monitoring
                    } // 结束代码块
                    if cfg.enabled { // 条件判断
                        next_poll = Instant::now(); // 赋值 next_poll
                    } // 结束代码块
                } // 结束代码块
                AduGuardCmd::ClearHistory => { // 匹配分支处理
                    store.total_kills = 0; // 赋值 store.total_kills
                    store.history.clear(); // 执行语句
                    save_history(&history_path, &store); // 调用 save_history
                    if let Ok(mut s) = snap_arc.write() { // 模式匹配条件分支
                        s.total_kills = 0; // 赋值 s.total_kills
                        s.kill_history.clear(); // 执行语句
                        s.last_note = Some("已清空强制结束记录".to_string()); // 赋值 s.last_note
                    } // 结束代码块
                } // 结束代码块
                AduGuardCmd::KillNow(target_pid) => { // 匹配分支处理
                    handle_manual_kill( // 调用 handle_manual_kill
                        target_pid, // 传入或列举 target_pid
                        &cfg, // 执行语句
                        &snap_arc, // 执行语句
                        &history_path, // 执行语句
                        &mut store, // 执行语句
                        &mut consecutive_hits, // 执行语句
                    ); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        let now = Instant::now(); // 绑定变量 now
        let should_poll = cfg!(windows) && (force_check || (cfg.enabled && now >= next_poll)); // 绑定变量 should_poll
        if should_poll { // 条件判断
            let interval = Duration::from_secs(cfg.poll_secs.clamp(3, 300)); // 绑定变量 interval
            next_poll = now + interval; // 赋值 next_poll
            run_check_cycle( // 调用 run_check_cycle
                &cfg, // 执行语句
                &snap_arc, // 执行语句
                &history_path, // 执行语句
                &mut store, // 执行语句
                &mut consecutive_hits, // 执行语句
                &mut fail_cooldown, // 执行语句
            ); // 执行语句
        } // 结束代码块

        std::thread::sleep(LOOP_SLICE); // 字段/参数 std
    } // 结束代码块
} // 结束代码块

fn run_check_cycle( // 定义函数 run_check_cycle
    cfg: &AduGuardCfg, // 字段/参数 cfg
    snap_arc: &Arc<RwLock<AduGuardSnapshot>>, // 字段/参数 snap_arc
    history_path: &Path, // 字段/参数 history_path
    store: &mut PersistedHistory, // 字段/参数 store
    consecutive_hits: &mut HashMap<u32, u32>, // 字段/参数 consecutive_hits
    fail_cooldown: &mut HashMap<u32, Instant>, // 字段/参数 fail_cooldown
) { // 执行语句
    let th = effective_threshold(cfg.handle_threshold); // 绑定变量 th
    let (mut procs, mut needs_admin) = probe_adu_processes(th); // 解构绑定变量
    let (full_ts, short_ts) = local_timestamp(); // 解构绑定变量

    let active_pids: std::collections::HashSet<u32> = procs.iter().map(|p| p.pid).collect(); // 绑定变量 active_pids
    consecutive_hits.retain(|pid, _| active_pids.contains(pid)); // 执行语句
    fail_cooldown.retain(|pid, _| active_pids.contains(pid)); // 执行语句

    let max_handles = procs.iter().map(|p| p.handles).max().unwrap_or(0); // 绑定变量 max_handles
    let mut note: Option<String> = None; // 声明可变变量 note
    let mut killed_any = false; // 声明可变变量 killed_any
    let mut store_dirty = false; // 声明可变变量 store_dirty

    for p in &procs { // 遍历循环
        if p.handles >= th { // 条件判断
            let hits = consecutive_hits.entry(p.pid).or_insert(0); // 绑定变量 hits
            *hits = hits.saturating_add(1); // 赋值 *hits
            if cfg.auto_kill && should_trigger_auto_kill(p.handles, th, *hits) { // 条件判断
                let cooling = fail_cooldown // 绑定变量 cooling
                    .get(&p.pid) // 调用方法 get
                    .is_some_and(|until| Instant::now() < *until); // 调用方法 is_some_and
                if !cooling { // 条件判断
                    match force_terminate_pid(p.pid) { // 模式匹配分支
                        Ok(()) => { // 返回成功结果
                            let msg = format!( // 绑定变量 msg
                                "检测到句柄泄漏（{} ≥ 阈值 {}），已自动强制结束", // 执行语句
                                format_handles(p.handles), // 调用 format_handles
                                format_handles(th) // 调用 format_handles
                            ); // 执行语句
                            crate::report::note(&format!( // 字段/参数 crate
                                "ADU 句柄守护：自动强制结束 PID {}（{} 句柄）", // 执行语句
                                p.pid, p.handles // 执行语句
                            )); // 执行语句
                            push_kill_event( // 调用 push_kill_event
                                store, // 传入或列举 store
                                AduKillEvent { // 构造或分支 AduKillEvent
                                    timestamp: full_ts.clone(), // 字段/参数 timestamp
                                    pid: p.pid, // 字段/参数 pid
                                    handles: p.handles, // 字段/参数 handles
                                    threshold: th, // 字段/参数 threshold
                                    working_set_mb: p.working_set_mb, // 字段/参数 working_set_mb
                                    auto: true, // 字段/参数 auto
                                    success: true, // 字段/参数 success
                                    message: msg.clone(), // 字段/参数 message
                                }, // 结束代码块
                            ); // 执行语句
                            note = Some(format!("已自动强制结束 ADU.exe (PID {})", p.pid)); // 赋值 note
                            consecutive_hits.remove(&p.pid); // 执行语句
                            killed_any = true; // 赋值 killed_any
                            store_dirty = true; // 赋值 store_dirty
                        } // 结束代码块
                        Err((err_admin, err_msg)) => { // 返回错误结果
                            if err_admin { // 条件判断
                                needs_admin = true; // 赋值 needs_admin
                            } // 结束代码块
                            fail_cooldown.insert(p.pid, Instant::now() + FAIL_COOLDOWN); // 执行语句
                            crate::report::note(&format!( // 字段/参数 crate
                                "ADU 句柄守护：自动结束 PID {} 失败：{err_msg}", // 执行语句
                                p.pid // 执行语句
                            )); // 执行语句
                            push_kill_event( // 调用 push_kill_event
                                store, // 传入或列举 store
                                AduKillEvent { // 构造或分支 AduKillEvent
                                    timestamp: full_ts.clone(), // 字段/参数 timestamp
                                    pid: p.pid, // 字段/参数 pid
                                    handles: p.handles, // 字段/参数 handles
                                    threshold: th, // 字段/参数 threshold
                                    working_set_mb: p.working_set_mb, // 字段/参数 working_set_mb
                                    auto: true, // 字段/参数 auto
                                    success: false, // 字段/参数 success
                                    message: err_msg.clone(), // 字段/参数 message
                                }, // 结束代码块
                            ); // 执行语句
                            note = // 赋值 note
                                Some(format!("自动结束 ADU.exe (PID {}) 失败：{err_msg}", p.pid)); // 构造有值选项
                            store_dirty = true; // 赋值 store_dirty
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } else { // 否则分支
            consecutive_hits.remove(&p.pid); // 执行语句
        } // 结束代码块
    } // 结束代码块

    if store_dirty { // 条件判断
        save_history(history_path, store); // 调用 save_history
    } // 结束代码块
    if killed_any { // 条件判断
        let (reprobed, re_admin) = probe_adu_processes(th); // 解构绑定变量
        procs = reprobed; // 赋值 procs
        needs_admin = needs_admin || re_admin; // 赋值 needs_admin
    } // 结束代码块

    let current_handles = procs.iter().map(|p| p.handles).max().unwrap_or(0); // 绑定变量 current_handles
    if let Ok(mut s) = snap_arc.write() { // 模式匹配条件分支
        s.supported = cfg!(windows); // 赋值 s.supported
        s.monitoring = cfg!(windows) && cfg.enabled; // 赋值 s.monitoring
        s.processes = procs; // 赋值 s.processes
        s.current_handles = current_handles; // 赋值 s.current_handles
        s.peak_handles = s.peak_handles.max(max_handles); // 赋值 s.peak_handles
        s.handle_history.push(max_handles as f32); // 执行语句
        if s.handle_history.len() > MAX_CHART_POINTS { // 条件判断
            let drain = s.handle_history.len() - MAX_CHART_POINTS; // 绑定变量 drain
            s.handle_history.drain(..drain); // 执行语句
        } // 结束代码块
        s.total_kills = store.total_kills; // 赋值 s.total_kills
        s.kill_history = store.history.clone(); // 赋值 s.kill_history
        s.last_check_time = Some(short_ts); // 赋值 s.last_check_time
        s.needs_admin = needs_admin; // 赋值 s.needs_admin
        if let Some(n) = note { // 模式匹配条件分支
            s.last_note = Some(n); // 赋值 s.last_note
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn handle_manual_kill( // 定义函数 handle_manual_kill
    target_pid: Option<u32>, // 字段/参数 target_pid
    cfg: &AduGuardCfg, // 字段/参数 cfg
    snap_arc: &Arc<RwLock<AduGuardSnapshot>>, // 字段/参数 snap_arc
    history_path: &Path, // 字段/参数 history_path
    store: &mut PersistedHistory, // 字段/参数 store
    consecutive_hits: &mut HashMap<u32, u32>, // 字段/参数 consecutive_hits
) { // 执行语句
    let th = effective_threshold(cfg.handle_threshold); // 绑定变量 th
    let (procs, mut needs_admin) = probe_adu_processes(th); // 解构绑定变量
    let targets: Vec<AduProcessInfo> = procs // 绑定变量 targets
        .into_iter() // 调用方法 into_iter
        .filter(|p| target_pid.is_none_or(|pid| p.pid == pid)) // 按条件过滤
        .collect(); // 收集为集合
    let (full_ts, short_ts) = local_timestamp(); // 解构绑定变量

    if targets.is_empty() { // 条件判断
        if let Ok(mut s) = snap_arc.write() { // 模式匹配条件分支
            s.last_note = Some("当前未检测到运行中的 ADU.exe".to_string()); // 赋值 s.last_note
            s.last_check_time = Some(short_ts); // 赋值 s.last_check_time
            s.needs_admin = needs_admin; // 赋值 s.needs_admin
            s.processes.clear(); // 执行语句
            s.current_handles = 0; // 赋值 s.current_handles
        } // 结束代码块
        return; // 返回结果
    } // 结束代码块

    let mut ok_count = 0u32; // 声明可变变量 ok_count
    let mut last_err: Option<String> = None; // 声明可变变量 last_err
    for p in targets { // 遍历循环
        match force_terminate_pid(p.pid) { // 模式匹配分支
            Ok(()) => { // 返回成功结果
                ok_count += 1; // 执行语句
                consecutive_hits.remove(&p.pid); // 执行语句
                crate::report::note(&format!( // 字段/参数 crate
                    "ADU 句柄守护：手动强制结束 PID {}（{} 句柄）", // 执行语句
                    p.pid, p.handles // 执行语句
                )); // 执行语句
                push_kill_event( // 调用 push_kill_event
                    store, // 传入或列举 store
                    AduKillEvent { // 构造或分支 AduKillEvent
                        timestamp: full_ts.clone(), // 字段/参数 timestamp
                        pid: p.pid, // 字段/参数 pid
                        handles: p.handles, // 字段/参数 handles
                        threshold: th, // 字段/参数 threshold
                        working_set_mb: p.working_set_mb, // 字段/参数 working_set_mb
                        auto: false, // 字段/参数 auto
                        success: true, // 字段/参数 success
                        message: "已手动强制结束".to_string(), // 字段/参数 message
                    }, // 结束代码块
                ); // 执行语句
            } // 结束代码块
            Err((err_admin, err_msg)) => { // 返回错误结果
                if err_admin { // 条件判断
                    needs_admin = true; // 赋值 needs_admin
                } // 结束代码块
                last_err = Some(err_msg.clone()); // 赋值 last_err
                push_kill_event( // 调用 push_kill_event
                    store, // 传入或列举 store
                    AduKillEvent { // 构造或分支 AduKillEvent
                        timestamp: full_ts.clone(), // 字段/参数 timestamp
                        pid: p.pid, // 字段/参数 pid
                        handles: p.handles, // 字段/参数 handles
                        threshold: th, // 字段/参数 threshold
                        working_set_mb: p.working_set_mb, // 字段/参数 working_set_mb
                        auto: false, // 字段/参数 auto
                        success: false, // 字段/参数 success
                        message: err_msg, // 字段/参数 message
                    }, // 结束代码块
                ); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    save_history(history_path, store); // 调用 save_history
    let (remaining, re_admin) = probe_adu_processes(th); // 解构绑定变量
    needs_admin = needs_admin || re_admin; // 赋值 needs_admin
    let current_handles = remaining.iter().map(|p| p.handles).max().unwrap_or(0); // 绑定变量 current_handles
    if let Ok(mut s) = snap_arc.write() { // 模式匹配条件分支
        s.processes = remaining; // 赋值 s.processes
        s.current_handles = current_handles; // 赋值 s.current_handles
        s.total_kills = store.total_kills; // 赋值 s.total_kills
        s.kill_history = store.history.clone(); // 赋值 s.kill_history
        s.last_check_time = Some(short_ts); // 赋值 s.last_check_time
        s.needs_admin = needs_admin; // 赋值 s.needs_admin
        s.last_note = Some(if let Some(err) = last_err { // 赋值 s.last_note
            format!("结束操作部分或全部失败：{err}") // 格式化字符串
        } else { // 否则分支
            format!("已强制结束 {ok_count} 个 ADU.exe 进程") // 格式化字符串
        }); // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn probe_adu_processes(threshold: u32) -> (Vec<AduProcessInfo>, bool) { // 定义函数 probe_adu_processes
    let mut pids = Vec::new(); // 声明可变变量 pids
    wp_engine_wallpaper::wallpaper::for_each_running_process(|name, pid| { // 字段/参数 wp_engine_wallpaper
        if name == "adu.exe" { // 条件判断
            pids.push(pid); // 执行语句
        } // 结束代码块
    }); // 结束代码块
    let mut out = Vec::with_capacity(pids.len()); // 声明可变变量 out
    let mut needs_admin = false; // 声明可变变量 needs_admin
    for pid in pids { // 遍历循环
        match query_process_stats(pid) { // 模式匹配分支
            Ok((handles, working_set_mb)) => out.push(AduProcessInfo { // 返回成功结果
                pid, // 传入或列举 pid
                handles, // 传入或列举 handles
                working_set_mb, // 传入或列举 working_set_mb
                over_threshold: handles >= threshold, // 字段/参数 over_threshold
            }), // 执行语句
            Err(true) => { // 返回错误结果
                needs_admin = true; // 赋值 needs_admin
                out.push(AduProcessInfo { // 执行语句
                    pid, // 传入或列举 pid
                    handles: 0, // 字段/参数 handles
                    working_set_mb: 0, // 字段/参数 working_set_mb
                    over_threshold: false, // 字段/参数 over_threshold
                }); // 结束代码块
            } // 结束代码块
            Err(false) => {} // 返回错误结果
        } // 结束代码块
    } // 结束代码块
    out.sort_by(|a, b| b.handles.cmp(&a.handles).then_with(|| a.pid.cmp(&b.pid))); // 执行语句
    (out, needs_admin) // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn probe_adu_processes(_threshold: u32) -> (Vec<AduProcessInfo>, bool) { // 定义函数 probe_adu_processes
    (Vec::new(), false) // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn query_process_stats(pid: u32) -> Result<(u32, u32), bool /* needs_admin */> { // 定义函数 query_process_stats
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000; // 定义常量 PROCESS_QUERY_LIMITED_INFORMATION
    const ERROR_ACCESS_DENIED: u32 = 5; // 定义常量 ERROR_ACCESS_DENIED

    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) }; // 绑定变量 handle
    if handle.is_null() { // 条件判断
        let err = last_os_error_code(); // 绑定变量 err
        return Err(err == ERROR_ACCESS_DENIED); // 返回结果
    } // 结束代码块

    let mut handles: u32 = 0; // 声明可变变量 handles
    let _ = unsafe { GetProcessHandleCount(handle, &mut handles) }; // 绑定变量 _

    let mut pmc = ProcessMemoryCounters { // 声明可变变量 pmc
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32, // 字段/参数 cb
        ..ProcessMemoryCounters::default() // 链式调用
    }; // 结束代码块
    let mem_ok = unsafe { K32GetProcessMemoryInfo(handle, &mut pmc, pmc.cb) }; // 绑定变量 mem_ok
    let ws_mb = if mem_ok != 0 { // 绑定变量 ws_mb
        (pmc.working_set_size / (1024 * 1024)) as u32 // 执行语句
    } else { // 否则分支
        0 // 执行语句
    }; // 结束代码块
    unsafe { CloseHandle(handle) }; // 不安全代码块
    Ok((handles, ws_mb)) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn force_terminate_pid(pid: u32) -> Result<(), (bool /* needs_admin */, String)> { // 定义函数 force_terminate_pid
    const PROCESS_TERMINATE: u32 = 0x0001; // 定义常量 PROCESS_TERMINATE
    const PROCESS_SYNCHRONIZE: u32 = 0x0010_0000; // 定义常量 PROCESS_SYNCHRONIZE
    const ERROR_ACCESS_DENIED: u32 = 5; // 定义常量 ERROR_ACCESS_DENIED

    let handle = unsafe { OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid) }; // 绑定变量 handle
    if handle.is_null() { // 条件判断
        let err = last_os_error_code(); // 绑定变量 err
        return if err == ERROR_ACCESS_DENIED { // 返回结果
            Err((true, "权限不足（请以管理员身份运行）".to_string())) // 返回错误结果
        } else { // 否则分支
            Err((false, format!("无法打开进程（错误码 {err}）"))) // 返回错误结果
        }; // 结束代码块
    } // 结束代码块

    let ok = unsafe { TerminateProcess(handle, 1) }; // 绑定变量 ok
    if ok == 0 { // 条件判断
        let err = last_os_error_code(); // 绑定变量 err
        unsafe { CloseHandle(handle) }; // 不安全代码块
        return Err(( // 返回结果
            err == ERROR_ACCESS_DENIED, // 执行语句
            format!("强制结束失败（错误码 {err}）"), // 格式化字符串
        )); // 执行语句
    } // 结束代码块

    let _ = unsafe { WaitForSingleObject(handle, 1500) }; // 绑定变量 _
    unsafe { CloseHandle(handle) }; // 不安全代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn force_terminate_pid(_pid: u32) -> Result<(), (bool, String)> { // 定义函数 force_terminate_pid
    Err((false, "仅 Windows 支持强制结束 ADU.exe".to_string())) // 返回错误结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn local_timestamp() -> (String, String) { // 定义函数 local_timestamp
    let mut st = SystemTimeWin::default(); // 声明可变变量 st
    unsafe { GetLocalTime(&mut st) }; // 不安全代码块
    let full = format!( // 绑定变量 full
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}", // 执行语句
        st.year, st.month, st.day, st.hour, st.minute, st.second // 执行语句
    ); // 执行语句
    let short = format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second); // 绑定变量 short
    (full, short) // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn local_timestamp() -> (String, String) { // 定义函数 local_timestamp
    let secs = std::time::SystemTime::now() // 绑定变量 secs
        .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_secs()) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    let s = secs % 60; // 绑定变量 s
    let m = (secs / 60) % 60; // 绑定变量 m
    let h = (secs / 3600) % 24; // 绑定变量 h
    let full = format!("UTC {:02}:{:02}:{:02}", h, m, s); // 绑定变量 full
    let short = format!("{:02}:{:02}:{:02}", h, m, s); // 绑定变量 short
    (full, short) // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
#[repr(C)] // 指定内存布局方式
#[derive(Default)] // 派生常用特征实现
struct ProcessMemoryCounters { // 定义结构体 ProcessMemoryCounters
    cb: u32, // 字段/参数 cb
    page_fault_count: u32, // 字段/参数 page_fault_count
    peak_working_set_size: usize, // 字段/参数 peak_working_set_size
    working_set_size: usize, // 字段/参数 working_set_size
    quota_peak_paged_pool_usage: usize, // 字段/参数 quota_peak_paged_pool_usage
    quota_paged_pool_usage: usize, // 字段/参数 quota_paged_pool_usage
    quota_peak_non_paged_pool_usage: usize, // 字段/参数 quota_peak_non_paged_pool_usage
    quota_non_paged_pool_usage: usize, // 字段/参数 quota_non_paged_pool_usage
    pagefile_usage: usize, // 字段/参数 pagefile_usage
    peak_pagefile_usage: usize, // 字段/参数 peak_pagefile_usage
} // 结束代码块

#[cfg(windows)] // 条件编译属性
#[repr(C)] // 指定内存布局方式
#[derive(Default)] // 派生常用特征实现
struct SystemTimeWin { // 定义结构体 SystemTimeWin
    year: u16, // 字段/参数 year
    month: u16, // 字段/参数 month
    day_of_week: u16, // 字段/参数 day_of_week
    day: u16, // 字段/参数 day
    hour: u16, // 字段/参数 hour
    minute: u16, // 字段/参数 minute
    second: u16, // 字段/参数 second
    milliseconds: u16, // 字段/参数 milliseconds
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn last_os_error_code() -> u32 { // 定义函数 last_os_error_code
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32 // 字段/参数 std
} // 结束代码块

#[cfg(windows)] // 条件编译属性
#[link(name = "kernel32")] // 编译属性配置
extern "system" { // 执行语句
    fn OpenProcess( // 定义函数 OpenProcess
        desired_access: u32, // 字段/参数 desired_access
        inherit_handle: i32, // 字段/参数 inherit_handle
        process_id: u32, // 字段/参数 process_id
    ) -> *mut std::ffi::c_void; // 执行语句
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32; // 定义函数 CloseHandle
    fn GetProcessHandleCount(process: *mut std::ffi::c_void, count: *mut u32) -> i32; // 定义函数 GetProcessHandleCount
    fn K32GetProcessMemoryInfo( // 定义函数 K32GetProcessMemoryInfo
        process: *mut std::ffi::c_void, // 字段/参数 process
        counters: *mut ProcessMemoryCounters, // 字段/参数 counters
        cb: u32, // 字段/参数 cb
    ) -> i32; // 执行语句
    fn TerminateProcess(process: *mut std::ffi::c_void, exit_code: u32) -> i32; // 定义函数 TerminateProcess
    fn WaitForSingleObject(handle: *mut std::ffi::c_void, milliseconds: u32) -> u32; // 定义函数 WaitForSingleObject
    fn GetLocalTime(system_time: *mut SystemTimeWin); // 定义函数 GetLocalTime
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn threshold_detection_requires_two_hits_or_immediate_on_severe_leak() { // 定义函数 threshold_detection_requires_two_hits_or_immediate_on_severe_leak
        assert!(!should_trigger_auto_kill(4999, 5000, 5)); // 断言校验结果
        assert!(!should_trigger_auto_kill(5000, 5000, 1)); // 断言校验结果
        assert!(should_trigger_auto_kill(5000, 5000, 2)); // 断言校验结果
        // 超过 2 倍阈值时单次命中立即触发。
        assert!(should_trigger_auto_kill(10000, 5000, 1)); // 断言校验结果
        // 最小阈值兜底保护。
        assert_eq!(effective_threshold(10), MIN_THRESHOLD); // 断言校验结果
        assert!(!should_trigger_auto_kill(499, 10, 3)); // 断言校验结果
        assert!(should_trigger_auto_kill(1000, 10, 1)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn history_persistence_roundtrips_and_caps_at_limit() { // 定义函数 history_persistence_roundtrips_and_caps_at_limit
        let dir = std::env::temp_dir().join(format!("wp_adu_guard_test_{}", std::process::id())); // 绑定变量 dir
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
        std::fs::create_dir_all(&dir).unwrap(); // 字段/参数 std
        let path = dir.join("adu-guard-history.json"); // 绑定变量 path

        let mut store = PersistedHistory::default(); // 声明可变变量 store
        for i in 0..(MAX_HISTORY_EVENTS + 5) { // 遍历循环
            push_kill_event( // 调用 push_kill_event
                &mut store, // 执行语句
                AduKillEvent { // 构造或分支 AduKillEvent
                    timestamp: format!("2026-12-31 16:00:{i:02}"), // 字段/参数 timestamp
                    pid: 1000 + i as u32, // 字段/参数 pid
                    handles: 10_000 + i as u32, // 字段/参数 handles
                    threshold: 5000, // 字段/参数 threshold
                    working_set_mb: 12, // 字段/参数 working_set_mb
                    auto: i % 2 == 0, // 字段/参数 auto
                    success: true, // 字段/参数 success
                    message: "ok".to_string(), // 字段/参数 message
                }, // 结束代码块
            ); // 执行语句
        } // 结束代码块
        save_history(&path, &store); // 调用 save_history

        let loaded = load_history(&path); // 绑定变量 loaded
        assert_eq!(loaded.total_kills, (MAX_HISTORY_EVENTS + 5) as u64); // 断言校验结果
        assert_eq!(loaded.history.len(), MAX_HISTORY_EVENTS); // 断言校验结果
        assert_eq!( // 断言校验结果
            loaded.history[0].pid, // 执行语句
            1000 + (MAX_HISTORY_EVENTS + 4) as u32 // 执行语句
        ); // 执行语句

        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn format_handles_adds_thousands_separators() { // 定义函数 format_handles_adds_thousands_separators
        assert_eq!(format_handles(0), "0"); // 断言校验结果
        assert_eq!(format_handles(999), "999"); // 断言校验结果
        assert_eq!(format_handles(1000), "1,000"); // 断言校验结果
        assert_eq!(format_handles(118_765), "118,765"); // 断言校验结果
        assert_eq!(format_handles(1_234_567), "1,234,567"); // 断言校验结果
    } // 结束代码块
} // 结束代码块
