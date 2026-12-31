//! 华硕 `ADU.exe`（ASUS DriverHub）句柄泄漏守护服务。
//!
//! 后台低开销独立线程常驻巡检 `ADU.exe` 句柄数与内存占用（即使应用隐藏在托盘或
//! 停留在其他页面也会继续生效）。当句柄连续达到阈值（或单次超过 2 倍阈值）时，
//! 自动强制结束泄漏进程并持久化记录，避免内核句柄池耗尽拖垮桌面与任务管理器。

use crate::infrastructure::config::AduGuardCfg;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

const MIN_THRESHOLD: u32 = 500;
const MAX_HISTORY_EVENTS: usize = 50;
const MAX_CHART_POINTS: usize = 60;
const FAIL_COOLDOWN: Duration = Duration::from_secs(15);
const LOOP_SLICE: Duration = Duration::from_millis(250);

/// 单个正在运行的 `ADU.exe` 进程快照。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AduProcessInfo {
    pub pid: u32,
    pub handles: u32,
    pub working_set_mb: u32,
    pub over_threshold: bool,
}

/// 一条已执行（自动或手动）的 `ADU.exe` 强制结束记录。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct AduKillEvent {
    pub timestamp: String,
    pub pid: u32,
    pub handles: u32,
    pub threshold: u32,
    pub working_set_mb: u32,
    pub auto: bool,
    pub success: bool,
    pub message: String,
}

/// 提供给 UI 页面的只读状态快照。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AduGuardSnapshot {
    pub supported: bool,
    pub monitoring: bool,
    pub processes: Vec<AduProcessInfo>,
    pub current_handles: u32,
    pub peak_handles: u32,
    pub handle_history: Vec<f32>,
    pub total_kills: u64,
    pub kill_history: Vec<AduKillEvent>,
    pub last_check_time: Option<String>,
    pub needs_admin: bool,
    pub last_note: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
struct PersistedHistory {
    #[serde(default)]
    total_kills: u64,
    #[serde(default)]
    history: Vec<AduKillEvent>,
}

enum AduGuardCmd {
    CheckNow,
    KillNow(Option<u32>),
    ClearHistory,
    UpdateCfg(AduGuardCfg),
}

/// 句柄守护后台线程句柄。
pub struct AduGuardWorker {
    tx: Sender<AduGuardCmd>,
    cfg: Arc<RwLock<AduGuardCfg>>,
    snapshot: Arc<RwLock<AduGuardSnapshot>>,
    stop: Arc<AtomicBool>,
}

impl AduGuardWorker {
    /// 启动后台 `ADU.exe` 句柄监控线程。
    pub fn start(cfg: AduGuardCfg, history_path: PathBuf) -> Self {
        let store = load_history(&history_path);
        let initial = AduGuardSnapshot {
            supported: cfg!(windows),
            monitoring: cfg!(windows) && cfg.enabled,
            total_kills: store.total_kills,
            kill_history: store.history.clone(),
            ..AduGuardSnapshot::default()
        };
        let (tx, rx) = channel();
        let cfg_arc = Arc::new(RwLock::new(cfg));
        let snap_arc = Arc::new(RwLock::new(initial));
        let stop_arc = Arc::new(AtomicBool::new(false));

        let worker_cfg = Arc::clone(&cfg_arc);
        let worker_snap = Arc::clone(&snap_arc);
        let worker_stop = Arc::clone(&stop_arc);
        let _ = std::thread::Builder::new()
            .name("adu-guard".to_string())
            .spawn(move || {
                worker_loop(
                    rx,
                    worker_cfg,
                    worker_snap,
                    worker_stop,
                    history_path,
                    store,
                );
            });

        Self {
            tx,
            cfg: cfg_arc,
            snapshot: snap_arc,
            stop: stop_arc,
        }
    }

    pub fn snapshot(&self) -> AduGuardSnapshot {
        self.snapshot.read().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn update_cfg(&self, next: AduGuardCfg) {
        let changed = self
            .cfg
            .write()
            .map(|mut cur| {
                if *cur != next {
                    *cur = next.clone();
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if changed {
            let _ = self.tx.send(AduGuardCmd::UpdateCfg(next));
        }
    }

    pub fn request_check(&self) {
        let _ = self.tx.send(AduGuardCmd::CheckNow);
    }

    pub fn request_kill(&self, pid: Option<u32>) {
        let _ = self.tx.send(AduGuardCmd::KillNow(pid));
    }

    pub fn clear_history(&self) {
        let _ = self.tx.send(AduGuardCmd::ClearHistory);
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for AduGuardWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(crate) fn effective_threshold(threshold: u32) -> u32 {
    threshold.max(MIN_THRESHOLD)
}

/// 是否满足自动强制结束条件：
/// - 句柄数达到 2 倍阈值（严重泄漏）：单次命中立即结束；
/// - 句柄数达到阈值：连续 2 次命中后结束，减少瞬时波动误判。
pub(crate) fn should_trigger_auto_kill(
    handles: u32,
    threshold: u32,
    consecutive_hits: u32,
) -> bool {
    let th = effective_threshold(threshold);
    if handles >= th.saturating_mul(2) {
        consecutive_hits >= 1
    } else if handles >= th {
        consecutive_hits >= 2
    } else {
        false
    }
}

/// 千分位格式化句柄数（例如 `118765` → `"118,765"`）。
pub fn format_handles(n: u32) -> String {
    let digits = n.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn push_kill_event(store: &mut PersistedHistory, ev: AduKillEvent) {
    if ev.success {
        store.total_kills = store.total_kills.saturating_add(1);
    }
    store.history.insert(0, ev);
    if store.history.len() > MAX_HISTORY_EVENTS {
        store.history.truncate(MAX_HISTORY_EVENTS);
    }
}

fn load_history(path: &Path) -> PersistedHistory {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return PersistedHistory::default();
    };
    let mut store: PersistedHistory = serde_json::from_str(&raw).unwrap_or_default();
    if store.history.len() > MAX_HISTORY_EVENTS {
        store.history.truncate(MAX_HISTORY_EVENTS);
    }
    store
}

fn save_history(path: &Path, store: &PersistedHistory) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string_pretty(store) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, json).is_ok() {
        if path.exists() {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::rename(&tmp, path);
    }
}

fn worker_loop(
    rx: Receiver<AduGuardCmd>,
    cfg_arc: Arc<RwLock<AduGuardCfg>>,
    snap_arc: Arc<RwLock<AduGuardSnapshot>>,
    stop: Arc<AtomicBool>,
    history_path: PathBuf,
    mut store: PersistedHistory,
) {
    let mut cfg = cfg_arc.read().map(|c| c.clone()).unwrap_or_default();
    let mut consecutive_hits: HashMap<u32, u32> = HashMap::new();
    let mut fail_cooldown: HashMap<u32, Instant> = HashMap::new();
    let mut next_poll = Instant::now();

    while !stop.load(Ordering::Relaxed) {
        let mut force_check = false;
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                AduGuardCmd::CheckNow => force_check = true,
                AduGuardCmd::UpdateCfg(next) => {
                    cfg = next;
                    if let Ok(mut s) = snap_arc.write() {
                        s.monitoring = cfg!(windows) && cfg.enabled;
                    }
                    if cfg.enabled {
                        next_poll = Instant::now();
                    }
                }
                AduGuardCmd::ClearHistory => {
                    store.total_kills = 0;
                    store.history.clear();
                    save_history(&history_path, &store);
                    if let Ok(mut s) = snap_arc.write() {
                        s.total_kills = 0;
                        s.kill_history.clear();
                        s.last_note = Some("已清空强制结束记录".to_string());
                    }
                }
                AduGuardCmd::KillNow(target_pid) => {
                    handle_manual_kill(
                        target_pid,
                        &cfg,
                        &snap_arc,
                        &history_path,
                        &mut store,
                        &mut consecutive_hits,
                    );
                }
            }
        }

        let now = Instant::now();
        let should_poll = cfg!(windows) && (force_check || (cfg.enabled && now >= next_poll));
        if should_poll {
            let interval = Duration::from_secs(cfg.poll_secs.clamp(3, 300));
            next_poll = now + interval;
            run_check_cycle(
                &cfg,
                &snap_arc,
                &history_path,
                &mut store,
                &mut consecutive_hits,
                &mut fail_cooldown,
            );
        }

        std::thread::sleep(LOOP_SLICE);
    }
}

fn run_check_cycle(
    cfg: &AduGuardCfg,
    snap_arc: &Arc<RwLock<AduGuardSnapshot>>,
    history_path: &Path,
    store: &mut PersistedHistory,
    consecutive_hits: &mut HashMap<u32, u32>,
    fail_cooldown: &mut HashMap<u32, Instant>,
) {
    let th = effective_threshold(cfg.handle_threshold);
    let (mut procs, mut needs_admin) = probe_adu_processes(th);
    let (full_ts, short_ts) = local_timestamp();

    let active_pids: std::collections::HashSet<u32> = procs.iter().map(|p| p.pid).collect();
    consecutive_hits.retain(|pid, _| active_pids.contains(pid));
    fail_cooldown.retain(|pid, _| active_pids.contains(pid));

    let max_handles = procs.iter().map(|p| p.handles).max().unwrap_or(0);
    let mut note: Option<String> = None;
    let mut killed_any = false;
    let mut store_dirty = false;

    for p in &procs {
        if p.handles >= th {
            let hits = consecutive_hits.entry(p.pid).or_insert(0);
            *hits = hits.saturating_add(1);
            if cfg.auto_kill && should_trigger_auto_kill(p.handles, th, *hits) {
                let cooling = fail_cooldown
                    .get(&p.pid)
                    .is_some_and(|until| Instant::now() < *until);
                if !cooling {
                    match force_terminate_pid(p.pid) {
                        Ok(()) => {
                            let msg = format!(
                                "检测到句柄泄漏（{} ≥ 阈值 {}），已自动强制结束",
                                format_handles(p.handles),
                                format_handles(th)
                            );
                            crate::application::service::report::note(&format!(
                                "ADU 句柄守护：自动强制结束 PID {}（{} 句柄）",
                                p.pid, p.handles
                            ));
                            push_kill_event(
                                store,
                                AduKillEvent {
                                    timestamp: full_ts.clone(),
                                    pid: p.pid,
                                    handles: p.handles,
                                    threshold: th,
                                    working_set_mb: p.working_set_mb,
                                    auto: true,
                                    success: true,
                                    message: msg.clone(),
                                },
                            );
                            note = Some(format!("已自动强制结束 ADU.exe (PID {})", p.pid));
                            consecutive_hits.remove(&p.pid);
                            killed_any = true;
                            store_dirty = true;
                        }
                        Err((err_admin, err_msg)) => {
                            if err_admin {
                                needs_admin = true;
                            }
                            fail_cooldown.insert(p.pid, Instant::now() + FAIL_COOLDOWN);
                            crate::application::service::report::note(&format!(
                                "ADU 句柄守护：自动结束 PID {} 失败：{err_msg}",
                                p.pid
                            ));
                            push_kill_event(
                                store,
                                AduKillEvent {
                                    timestamp: full_ts.clone(),
                                    pid: p.pid,
                                    handles: p.handles,
                                    threshold: th,
                                    working_set_mb: p.working_set_mb,
                                    auto: true,
                                    success: false,
                                    message: err_msg.clone(),
                                },
                            );
                            note =
                                Some(format!("自动结束 ADU.exe (PID {}) 失败：{err_msg}", p.pid));
                            store_dirty = true;
                        }
                    }
                }
            }
        } else {
            consecutive_hits.remove(&p.pid);
        }
    }

    if store_dirty {
        save_history(history_path, store);
    }
    if killed_any {
        let (reprobed, re_admin) = probe_adu_processes(th);
        procs = reprobed;
        needs_admin = needs_admin || re_admin;
    }

    let current_handles = procs.iter().map(|p| p.handles).max().unwrap_or(0);
    if let Ok(mut s) = snap_arc.write() {
        s.supported = cfg!(windows);
        s.monitoring = cfg!(windows) && cfg.enabled;
        s.processes = procs;
        s.current_handles = current_handles;
        s.peak_handles = s.peak_handles.max(max_handles);
        s.handle_history.push(max_handles as f32);
        if s.handle_history.len() > MAX_CHART_POINTS {
            let drain = s.handle_history.len() - MAX_CHART_POINTS;
            s.handle_history.drain(..drain);
        }
        s.total_kills = store.total_kills;
        s.kill_history = store.history.clone();
        s.last_check_time = Some(short_ts);
        s.needs_admin = needs_admin;
        if let Some(n) = note {
            s.last_note = Some(n);
        }
    }
}

fn handle_manual_kill(
    target_pid: Option<u32>,
    cfg: &AduGuardCfg,
    snap_arc: &Arc<RwLock<AduGuardSnapshot>>,
    history_path: &Path,
    store: &mut PersistedHistory,
    consecutive_hits: &mut HashMap<u32, u32>,
) {
    let th = effective_threshold(cfg.handle_threshold);
    let (procs, mut needs_admin) = probe_adu_processes(th);
    let targets: Vec<AduProcessInfo> = procs
        .into_iter()
        .filter(|p| target_pid.is_none_or(|pid| p.pid == pid))
        .collect();
    let (full_ts, short_ts) = local_timestamp();

    if targets.is_empty() {
        if let Ok(mut s) = snap_arc.write() {
            s.last_note = Some("当前未检测到运行中的 ADU.exe".to_string());
            s.last_check_time = Some(short_ts);
            s.needs_admin = needs_admin;
            s.processes.clear();
            s.current_handles = 0;
        }
        return;
    }

    let mut ok_count = 0u32;
    let mut last_err: Option<String> = None;
    for p in targets {
        match force_terminate_pid(p.pid) {
            Ok(()) => {
                ok_count += 1;
                consecutive_hits.remove(&p.pid);
                crate::application::service::report::note(&format!(
                    "ADU 句柄守护：手动强制结束 PID {}（{} 句柄）",
                    p.pid, p.handles
                ));
                push_kill_event(
                    store,
                    AduKillEvent {
                        timestamp: full_ts.clone(),
                        pid: p.pid,
                        handles: p.handles,
                        threshold: th,
                        working_set_mb: p.working_set_mb,
                        auto: false,
                        success: true,
                        message: "已手动强制结束".to_string(),
                    },
                );
            }
            Err((err_admin, err_msg)) => {
                if err_admin {
                    needs_admin = true;
                }
                last_err = Some(err_msg.clone());
                push_kill_event(
                    store,
                    AduKillEvent {
                        timestamp: full_ts.clone(),
                        pid: p.pid,
                        handles: p.handles,
                        threshold: th,
                        working_set_mb: p.working_set_mb,
                        auto: false,
                        success: false,
                        message: err_msg,
                    },
                );
            }
        }
    }
    save_history(history_path, store);
    let (remaining, re_admin) = probe_adu_processes(th);
    needs_admin = needs_admin || re_admin;
    let current_handles = remaining.iter().map(|p| p.handles).max().unwrap_or(0);
    if let Ok(mut s) = snap_arc.write() {
        s.processes = remaining;
        s.current_handles = current_handles;
        s.total_kills = store.total_kills;
        s.kill_history = store.history.clone();
        s.last_check_time = Some(short_ts);
        s.needs_admin = needs_admin;
        s.last_note = Some(if let Some(err) = last_err {
            format!("结束操作部分或全部失败：{err}")
        } else {
            format!("已强制结束 {ok_count} 个 ADU.exe 进程")
        });
    }
}

#[cfg(windows)]
fn probe_adu_processes(threshold: u32) -> (Vec<AduProcessInfo>, bool) {
    let mut pids = Vec::new();
    crate::application::service::wallpaper::for_each_running_process(|name, pid| {
        if name == "adu.exe" {
            pids.push(pid);
        }
    });
    let mut out = Vec::with_capacity(pids.len());
    let mut needs_admin = false;
    for pid in pids {
        match query_process_stats(pid) {
            Ok((handles, working_set_mb)) => out.push(AduProcessInfo {
                pid,
                handles,
                working_set_mb,
                over_threshold: handles >= threshold,
            }),
            Err(true) => {
                needs_admin = true;
                out.push(AduProcessInfo {
                    pid,
                    handles: 0,
                    working_set_mb: 0,
                    over_threshold: false,
                });
            }
            Err(false) => {}
        }
    }
    out.sort_by(|a, b| b.handles.cmp(&a.handles).then_with(|| a.pid.cmp(&b.pid)));
    (out, needs_admin)
}

#[cfg(not(windows))]
fn probe_adu_processes(_threshold: u32) -> (Vec<AduProcessInfo>, bool) {
    (Vec::new(), false)
}

#[cfg(windows)]
fn query_process_stats(pid: u32) -> Result<(u32, u32), bool /* needs_admin */> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const ERROR_ACCESS_DENIED: u32 = 5;

    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        let err = last_os_error_code();
        return Err(err == ERROR_ACCESS_DENIED);
    }

    let mut handles: u32 = 0;
    let _ = unsafe { GetProcessHandleCount(handle, &mut handles) };

    let mut pmc = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ..ProcessMemoryCounters::default()
    };
    let mem_ok = unsafe { K32GetProcessMemoryInfo(handle, &mut pmc, pmc.cb) };
    let ws_mb = if mem_ok != 0 {
        (pmc.working_set_size / (1024 * 1024)) as u32
    } else {
        0
    };
    unsafe { CloseHandle(handle) };
    Ok((handles, ws_mb))
}

#[cfg(windows)]
fn force_terminate_pid(pid: u32) -> Result<(), (bool /* needs_admin */, String)> {
    const PROCESS_TERMINATE: u32 = 0x0001;
    const PROCESS_SYNCHRONIZE: u32 = 0x0010_0000;
    const ERROR_ACCESS_DENIED: u32 = 5;

    let handle = unsafe { OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        let err = last_os_error_code();
        return if err == ERROR_ACCESS_DENIED {
            Err((true, "权限不足（请以管理员身份运行）".to_string()))
        } else {
            Err((false, format!("无法打开进程（错误码 {err}）")))
        };
    }

    let ok = unsafe { TerminateProcess(handle, 1) };
    if ok == 0 {
        let err = last_os_error_code();
        unsafe { CloseHandle(handle) };
        return Err((
            err == ERROR_ACCESS_DENIED,
            format!("强制结束失败（错误码 {err}）"),
        ));
    }

    let _ = unsafe { WaitForSingleObject(handle, 1500) };
    unsafe { CloseHandle(handle) };
    Ok(())
}

#[cfg(not(windows))]
fn force_terminate_pid(_pid: u32) -> Result<(), (bool, String)> {
    Err((false, "仅 Windows 支持强制结束 ADU.exe".to_string()))
}

#[cfg(windows)]
fn local_timestamp() -> (String, String) {
    let mut st = SystemTimeWin::default();
    unsafe { GetLocalTime(&mut st) };
    let full = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    );
    let short = format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second);
    (full, short)
}

#[cfg(not(windows))]
fn local_timestamp() -> (String, String) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let s = secs % 60;
    let m = (secs / 60) % 60;
    let h = (secs / 3600) % 24;
    let full = format!("UTC {:02}:{:02}:{:02}", h, m, s);
    let short = format!("{:02}:{:02}:{:02}", h, m, s);
    (full, short)
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[cfg(windows)]
#[repr(C)]
#[derive(Default)]
struct SystemTimeWin {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
fn last_os_error_code() -> u32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(
        desired_access: u32,
        inherit_handle: i32,
        process_id: u32,
    ) -> *mut std::ffi::c_void;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    fn GetProcessHandleCount(process: *mut std::ffi::c_void, count: *mut u32) -> i32;
    fn K32GetProcessMemoryInfo(
        process: *mut std::ffi::c_void,
        counters: *mut ProcessMemoryCounters,
        cb: u32,
    ) -> i32;
    fn TerminateProcess(process: *mut std::ffi::c_void, exit_code: u32) -> i32;
    fn WaitForSingleObject(handle: *mut std::ffi::c_void, milliseconds: u32) -> u32;
    fn GetLocalTime(system_time: *mut SystemTimeWin);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_detection_requires_two_hits_or_immediate_on_severe_leak() {
        assert!(!should_trigger_auto_kill(4999, 5000, 5));
        assert!(!should_trigger_auto_kill(5000, 5000, 1));
        assert!(should_trigger_auto_kill(5000, 5000, 2));
        // 超过 2 倍阈值时单次命中立即触发。
        assert!(should_trigger_auto_kill(10000, 5000, 1));
        // 最小阈值兜底保护。
        assert_eq!(effective_threshold(10), MIN_THRESHOLD);
        assert!(!should_trigger_auto_kill(499, 10, 3));
        assert!(should_trigger_auto_kill(1000, 10, 1));
    }

    #[test]
    fn history_persistence_roundtrips_and_caps_at_limit() {
        let dir = std::env::temp_dir().join(format!("wp_adu_guard_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("adu-guard-history.json");

        let mut store = PersistedHistory::default();
        for i in 0..(MAX_HISTORY_EVENTS + 5) {
            push_kill_event(
                &mut store,
                AduKillEvent {
                    timestamp: format!("2026-12-31 16:00:{i:02}"),
                    pid: 1000 + i as u32,
                    handles: 10_000 + i as u32,
                    threshold: 5000,
                    working_set_mb: 12,
                    auto: i % 2 == 0,
                    success: true,
                    message: "ok".to_string(),
                },
            );
        }
        save_history(&path, &store);

        let loaded = load_history(&path);
        assert_eq!(loaded.total_kills, (MAX_HISTORY_EVENTS + 5) as u64);
        assert_eq!(loaded.history.len(), MAX_HISTORY_EVENTS);
        assert_eq!(
            loaded.history[0].pid,
            1000 + (MAX_HISTORY_EVENTS + 4) as u32
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn format_handles_adds_thousands_separators() {
        assert_eq!(format_handles(0), "0");
        assert_eq!(format_handles(999), "999");
        assert_eq!(format_handles(1000), "1,000");
        assert_eq!(format_handles(118_765), "118,765");
        assert_eq!(format_handles(1_234_567), "1,234,567");
    }
}
