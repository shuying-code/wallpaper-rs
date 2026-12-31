//! 运行期「看门狗」：监控未响应 / 崩溃 / 功能性错误，并自动上报到 GitHub Issues。
//!
//! ## 为什么需要它
//! 应用里有若干跨线程 / 跨进程调用（mpv 子进程、桌面宿主窗口、Explorer 消息、
//! UAC 提权…），偶发卡死或异常时用户往往只能看到「未响应」，拿不到现场。这里内置
//! 一个轻量监控线程，把现场自动收集并上报，方便快速定位与修复。
//!
//! ## 工作机制
//! * UI 线程每帧调用 [`heartbeat`] 打一个时间戳；后台监控线程定期比对，超过
//!   [`HANG_AFTER`] 没有打点即判定「未响应（卡死）」。同时用
//!   [`std::panic::set_hook`] 捕获 panic（发行版 `panic=abort`，钩子仍会先执行）。
//! * **只上报「非网络」问题**：网络请求 / 下载失败由 [`is_network`] 过滤，不上报。
//! * 上报方式（自动二选一）：
//!   1. 未配置 token（默认）：打开「预填好标题 / 正文的 GitHub 新建 issue 页面」，
//!      用户点一下「Create」即可 —— 进程内**不内置任何密钥**，最安全。
//!   2. 在「设置」里填了 GitHub token（或设 `WALLPAPER_REPORT_TOKEN` 环境变量）时：
//!      直接调用 GitHub REST API 静默创建 issue（无需用户操作）。
//! * 所有事件无论如何都会追加写入本地日志
//!   `%APPDATA%/wallpaper-rs/logs/report.log`（无网络 / 被禁用时也不会丢）。
//! * 去重 + 限速，避免同一问题反复刷屏。
//!
//! ## 上报里都带了什么
//! 为了让维护者不必来回追问，issue 正文会尽量自带现场：
//! * **运行环境快照**：版本、发行版、桌面会话（`XDG_CURRENT_DESKTOP` / 会话类型）、
//!   CI / 容器标记、配置目录、以及 mpv 探测详情（见 [`wp_engine_wallpaper::wallpaper::livewall::mpv_probe_report`]）。
//! * **最近操作面包屑**（[`note`]）：卡死 / 崩溃前的关键动作序列。
//! * **panic 位置与回溯**、功能错误的**调用位置**（[`report_error`]）。
//! * **本地日志尾部**：便于把同一时间线上的其它线索一并带上。

use wp_engine_wallpaper::wallpaper::system_snapshot; // 引入模块 wp_engine_wallpaper::wallpaper::syste...
use std::collections::VecDeque; // 引入模块 std::collections::VecDeque
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::{Mutex, OnceLock}; // 引入模块 std::sync::
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH}; // 引入模块 std::time::

/// 目标仓库的「新建 issue」页面（配合查询串预填标题 / 正文）。
const ISSUES_NEW: &str = "https://github.com/shuying-code/wallpaper-rs/issues/new"; // 定义常量 ISSUES_NEW
/// 目标仓库的 issue 列表页（供 UI「打开 Issues」入口使用）。
pub const ISSUES_URL: &str = "https://github.com/shuying-code/wallpaper-rs/issues"; // 定义常量 ISSUES_URL
/// GitHub REST API：创建 issue（需要 token）。
const API_ISSUES: &str = "https://api.github.com/repos/shuying-code/wallpaper-rs/issues"; // 定义常量 API_ISSUES

/// 超过这么久没有心跳就判定 UI 线程卡死。
///
/// 之所以远大于监控轮询间隔 [`POLL`]，是要给「偶发的一次慢帧」以及后台唤醒抖动
/// 留出余量：监控线程会主动请求重绘（见 [`bind_ui`]），正常空闲的界面也会持续
/// 打点，因此只有在 UI 线程**真的**被长时间阻塞时才会触发。
const HANG_AFTER: Duration = Duration::from_secs(12); // 定义常量 HANG_AFTER
/// 监控线程轮询间隔（同时也是主动请求重绘的节奏）。
const POLL: Duration = Duration::from_secs(2); // 定义常量 POLL
/// 判定卡死需要连续命中的轮数：单次抖动不算，避免误报。
const HANG_CONFIRM: u32 = 3; // 定义常量 HANG_CONFIRM
/// 单次心跳间隔超过该值，视为看门狗线程本身被挂起（系统休眠 / 进程冻结），
/// 而不是 UI 卡死：真实卡死会在 12 秒 + 确认轮次内先上报。
const SUSPEND_GAP: Duration = Duration::from_secs(300); // 定义常量 SUSPEND_GAP
/// 单次运行最多上报的条数（防止刷屏）。
const MAX_REPORTS: u64 = 12; // 定义常量 MAX_REPORTS
/// 无 token 时「打开网页」的最小间隔（同一条问题去重已挡掉大部分）。
const WEB_MIN_GAP: Duration = Duration::from_secs(600); // 定义常量 WEB_MIN_GAP
/// 跨进程去重窗口：同一「签名」在这个时间内只上报一次（防止多开实例重复建 Issue）。
const DEDUP_WINDOW: Duration = Duration::from_secs(1800); // 定义常量 DEDUP_WINDOW
/// 本地「最近操作」面包屑保留条数。
const MAX_NOTES: usize = 40; // 定义常量 MAX_NOTES
/// 上报正文里附带的本地日志行数。
const LOG_TAIL_LINES: usize = 60; // 定义常量 LOG_TAIL_LINES

/// 永远不要编译内置凭据：二进制里任何长期令牌都可被逆向提取并滥用。
/// 只在用户明确提供显式配置或环境变量时才使用 Token。
///
/// Token 解析优先级：显式传入（配置 / 设置）> 环境变量 `WALLPAPER_REPORT_TOKEN`。
fn resolve_token(explicit: &str) -> String { // 定义函数 resolve_token
    let e = explicit.trim(); // 绑定变量 e
    if !e.is_empty() { // 条件判断
        return e.to_string(); // 返回结果
    } // 结束代码块
    if let Ok(v) = std::env::var("WALLPAPER_REPORT_TOKEN") { // 模式匹配条件分支
        let v = v.trim(); // 绑定变量 v
        if !v.is_empty() { // 条件判断
            return v.to_string(); // 返回结果
        } // 结束代码块
    } // 结束代码块
    String::new() // 执行语句
} // 结束代码块

/// 当前是否有可用于静默提交的 Token（供设置页显示）。
pub fn has_token() -> bool { // 定义公开函数 has_token
    let cur = rep().token.lock().map(|g| g.clone()).unwrap_or_default(); // 绑定变量 cur
    !cur.is_empty() // 执行语句
} // 结束代码块

/// 上报器全局状态。
struct Reporter { // 定义结构体 Reporter
    /// 监控起点（所有时间戳相对它计算）。
    start: Instant, // 字段/参数 start
    /// 是否启用自动上报（跟随设置开关）。
    enabled: AtomicBool, // 字段/参数 enabled
    /// 可选的 GitHub token（用户在设置里填写，或取环境变量）。
    token: Mutex<String>, // 字段/参数 token
    /// 最近一次心跳（相对 `start` 的毫秒数）。
    beat_ms: AtomicU64, // 字段/参数 beat_ms
    /// 最近一次心跳的**挂钟**秒数（`UNIX_EPOCH` 起）。与 [`Self::beat_ms`] 一起
    /// 用来判断「这段时间系统是否休眠/挂起」（挂钟跳变远大于单调时钟跳变）。
    beat_wall: AtomicU64, // 字段/参数 beat_wall
    /// 是否已收到过至少一次心跳（未收到前不判定卡死，避免启动阶段误报）。
    beat_seen: AtomicBool, // 字段/参数 beat_seen
    /// 当前「场景」描述（如「轮播 → 动态壁纸」），供卡死上报定位。
    scene: Mutex<String>, // 字段/参数 scene
    /// 运行期「面包屑」：最近的若干次关键操作（供卡死/崩溃时还原现场）。
    notes: Mutex<VecDeque<(u64, String)>>, // 字段/参数 notes
    /// 运行期线程状态快照：最近一次更新时记录的线程名、状态与活动标记。
    thread_states: Mutex<Vec<String>>, // 字段/参数 thread_states
    /// egui 上下文：监控线程用它主动请求重绘，保证空闲/隐藏时界面仍在打点。
    ui: Mutex<Option<egui::Context>>, // 字段/参数 ui
    /// 窗口完全隐藏且没有后台任务：暂停看门狗重绘与卡死判定（休眠不是卡死）。
    ui_idle: AtomicBool, // 字段/参数 ui_idle
    /// 主窗口当前是否对用户可见（未隐藏、未最小化）。
    ///
    /// 最小化 / 托盘隐藏时 winit 只会在定时器到点时更新，心跳间隔本来就可能
    /// 超过 [`HANG_AFTER`]；此时不能把「没在重绘」当成卡死。
    ui_visible: AtomicBool, // 字段/参数 ui_visible
    /// 主窗口句柄（Windows）：用系统 `IsHungAppWindow` 判断真实无响应，
    /// 比单纯依赖 egui 心跳更准确，也不会把最小化窗口误报成卡死。
    main_hwnd: AtomicIsize, // 字段/参数 main_hwnd
    /// 已上报过的问题签名（去重）。
    seen: Mutex<std::collections::HashSet<String>>, // 字段/参数 seen
    /// 已上报条数。
    count: AtomicU64, // 字段/参数 count
    /// 上次「打开网页」上报的时间（限速用）。
    last_web: Mutex<Option<Instant>>, // 字段/参数 last_web
} // 结束代码块

static REPORTER: OnceLock<Reporter> = OnceLock::new(); // 定义静态变量 REPORTER

fn rep() -> &'static Reporter { // 定义函数 rep
    REPORTER.get_or_init(|| Reporter { // 执行语句
        start: Instant::now(), // 字段/参数 start
        enabled: AtomicBool::new(true), // 字段/参数 enabled
        token: Mutex::new(String::new()), // 字段/参数 token
        beat_ms: AtomicU64::new(0), // 字段/参数 beat_ms
        beat_wall: AtomicU64::new(0), // 字段/参数 beat_wall
        beat_seen: AtomicBool::new(false), // 字段/参数 beat_seen
        scene: Mutex::new(String::new()), // 字段/参数 scene
        notes: Mutex::new(VecDeque::new()), // 字段/参数 notes
        thread_states: Mutex::new(Vec::new()), // 字段/参数 thread_states
        ui: Mutex::new(None), // 字段/参数 ui
        ui_idle: AtomicBool::new(false), // 字段/参数 ui_idle
        ui_visible: AtomicBool::new(true), // 字段/参数 ui_visible
        main_hwnd: AtomicIsize::new(0), // 字段/参数 main_hwnd
        seen: Mutex::new(std::collections::HashSet::new()), // 字段/参数 seen
        count: AtomicU64::new(0), // 字段/参数 count
        last_web: Mutex::new(None), // 字段/参数 last_web
    }) // 结束代码块
} // 结束代码块

/// 启动监控线程并安装 panic 钩子。可安全地重复调用（只在首次真正安装线程 / 钩子）。
pub fn install(enabled: bool, token: String) { // 定义公开函数 install
    let r = rep(); // 绑定变量 r
    r.enabled.store(enabled, Ordering::Relaxed); // 执行语句
    if let Ok(mut t) = r.token.lock() { // 模式匹配条件分支
        *t = resolve_token(&token); // 赋值 *t
    } // 结束代码块
    static STARTED: OnceLock<()> = OnceLock::new(); // 定义静态变量 STARTED
    STARTED.get_or_init(|| { // 执行语句
        // 保留默认钩子（仍打印到 stderr），在其前面插入我们的上报。
        let prev = std::panic::take_hook(); // 绑定变量 prev
        std::panic::set_hook(Box::new(move |info| { // 字段/参数 std
            // panic=abort 之下进程即将终止：这里同步尽力上报一次。
            // 尽量把「位置 + 回溯」也带上，方便直接定位到崩溃点。
            let loc = info // 绑定变量 loc
                .location() // 调用方法 location
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column())) // 映射转换值
                .unwrap_or_else(|| "未知位置".to_string()); // 调用方法 unwrap_or_else
            let payload = panic_payload(info); // 绑定变量 payload
            let bt = std::backtrace::Backtrace::force_capture(); // 绑定变量 bt
            let detail = format!( // 绑定变量 detail
                "panic：{payload}\n位置：{loc}\n\n线程：{:?}\n\n回溯：\n{bt}", // 执行语句
                std::thread::current().name().unwrap_or("<未命名>"), // 字段/参数 std
            ); // 执行语句
            let summary = format!("panic @ {loc}：{}", truncate(&payload, 160)); // 绑定变量 summary
            report_event("panic", &summary, &detail, true); // 调用 report_event
            prev(info); // 调用 prev
        })); // 执行语句
        std::thread::spawn(watchdog); // 字段/参数 std
    }); // 结束代码块
} // 结束代码块

/// 把 egui 上下文交给监控线程：它会在每次轮询时主动 `request_repaint()`，让界面在
/// 空闲 / 隐藏到托盘时也持续打心跳，从而把「真的卡死」和「只是没在重绘」区分开。
pub fn bind_ui(ctx: egui::Context) { // 定义公开函数 bind_ui
    if let Ok(mut g) = rep().ui.lock() { // 模式匹配条件分支
        g.replace(ctx.clone()); // 执行语句
    } // 结束代码块
    ctx.request_repaint(); // 执行语句
} // 结束代码块

/// 标记 UI 是否处于「隐藏且无后台任务」的完全空闲状态。
///
/// 此状态下看门狗不再主动请求重绘，也不做卡死判定；窗口重新显示或后台任务
/// 开始时由 App 恢复为 `false`，下一帧心跳会重新接上。
pub fn set_ui_idle(idle: bool) { // 定义公开函数 set_ui_idle
    rep().ui_idle.store(idle, Ordering::Relaxed); // 调用 rep
} // 结束代码块

/// 标记主窗口是否对用户可见（未隐藏、未最小化）。
///
/// 窗口不可见时 egui 可能只在轮播定时点更新，心跳间隔天然大于卡死阈值；
/// 看门狗必须跳过这段时间的判定。
pub fn set_ui_visible(visible: bool) { // 定义公开函数 set_ui_visible
    rep().ui_visible.store(visible, Ordering::Relaxed); // 调用 rep
} // 结束代码块

/// 登记主窗口句柄（Windows）。看门狗用它调用系统 `IsHungAppWindow`，
/// 区分「窗口真的没响应」和「窗口只是没在重绘」。
pub fn set_main_window(hwnd: isize) { // 定义公开函数 set_main_window
    rep().main_hwnd.store(hwnd, Ordering::Relaxed); // 调用 rep
} // 结束代码块

/// 追加一条「面包屑」：记录运行期的关键动作，供卡死 / 崩溃上报时还原现场。
pub fn note(msg: &str) { // 定义公开函数 note
    let r = rep(); // 绑定变量 r
    let at = r.start.elapsed().as_millis() as u64; // 绑定变量 at
    if let Ok(mut g) = r.notes.lock() { // 模式匹配条件分支
        if g.len() >= MAX_NOTES { // 条件判断
            g.pop_front(); // 执行语句
        } // 结束代码块
        g.push_back((at, msg.to_string())); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 把最近的面包屑拼成一段可读文本（供上报正文使用）。
fn notes_text() -> String { // 定义函数 notes_text
    let r = rep(); // 绑定变量 r
    let g = match r.notes.lock() { // 绑定变量 g
        Ok(g) => g, // 返回成功结果
        Err(_) => return String::new(), // 返回错误结果
    }; // 结束代码块
    g.iter() // 执行语句
        .map(|(ms, s)| format!("+{:.1}s  {}", *ms as f64 / 1000.0, s)) // 映射转换值
        .collect::<Vec<_>>() // 收集为集合
        .join("\n") // 调用方法 join
} // 结束代码块

/// 登记一个受监控线程的活动状态（例如后台下载、壁纸设置、宿主操作）。
/// `active` 表示该线程是否正处于已提交但未完成的阶段。
pub fn thread_state(thread: &str, stage: &str, active: bool) { // 定义公开函数 thread_state
    let r = rep(); // 绑定变量 r
    let at = r.start.elapsed().as_millis() as u64; // 绑定变量 at
    if let Ok(mut g) = r.thread_states.lock() { // 模式匹配条件分支
        let line = format!( // 绑定变量 line
            "+{:.1}s  [{thread}] {stage} · {}", // 执行语句
            at as f64 / 1000.0, // 执行语句
            if active { "进行中" } else { "完成" } // 条件判断
        ); // 执行语句
        if g.len() >= 120 { // 条件判断
            g.remove(0); // 执行语句
        } // 结束代码块
        g.push(line); // 执行语句
    } // 结束代码块
} // 结束代码块

/// 追加一条系统级诊断事件（如 Windows 事件日志条目 / 系统快照变化）。
pub fn system_event(source: &str, level: &str, message: &str) { // 定义公开函数 system_event
    let line = format!("[{source}] [{level}] {message}"); // 绑定变量 line
    write_diagnostics("system", &line); // 调用 write_diagnostics
    note(&format!("系统事件：{source} {level} {message}")); // 调用 note
} // 结束代码块

/// 追加一条应用诊断状态（模式、轮播状态、清单数量、当前壁纸、线程活动）。
pub fn app_state(mode: &str, running: bool, playlist_len: usize, current: &std::path::Path) { // 定义公开函数 app_state
    let threads = thread_states_text(); // 绑定变量 threads
    let line = format!( // 绑定变量 line
        "mode={mode} running={running} playlist={playlist_len} current={}\n{threads}", // 执行语句
        current.display() // 执行语句
    ); // 执行语句
    write_diagnostics("app", &line); // 调用 write_diagnostics
} // 结束代码块

/// 拼装线程状态历史（供 issue 正文与本地诊断日志使用）。
fn thread_states_text() -> String { // 定义函数 thread_states_text
    let r = rep(); // 绑定变量 r
    let g = match r.thread_states.lock() { // 绑定变量 g
        Ok(g) => g, // 返回成功结果
        Err(_) => return String::new(), // 返回错误结果
    }; // 结束代码块
    g.iter() // 执行语句
        .rev() // 调用方法 rev
        .take(40) // 调用方法 take
        .rev() // 调用方法 rev
        .cloned() // 调用方法 cloned
        .collect::<Vec<_>>() // 收集为集合
        .join("\n") // 调用方法 join
} // 结束代码块

/// 追加诊断日志（仅本地，供修复定位与 issue 附加）。
fn write_diagnostics(kind: &str, line: &str) { // 定义函数 write_diagnostics
    use std::io::Write; // 引入模块 std::io::Write
    let path = diagnostics_path(); // 绑定变量 path
    if let Some(dir) = path.parent() { // 模式匹配条件分支
        let _ = std::fs::create_dir_all(dir); // 绑定变量 _
    } // 结束代码块
    if let Ok(mut f) = std::fs::OpenOptions::new() // 模式匹配条件分支
        .create(true) // 调用方法 create
        .append(true) // 调用方法 append
        .open(&path) // 调用方法 open
    { // 开始代码块
        let _ = writeln!(f, "[{}] ({kind}) {line}", timestamp()); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

/// 更新「是否启用自动上报」。
pub fn set_enabled(v: bool) { // 定义公开函数 set_enabled
    rep().enabled.store(v, Ordering::Relaxed); // 调用 rep
} // 结束代码块

/// 更新 GitHub token（空串表示清除）。
pub fn set_token(t: &str) { // 定义公开函数 set_token
    if let Ok(mut g) = rep().token.lock() { // 模式匹配条件分支
        *g = resolve_token(t); // 赋值 *g
    } // 结束代码块
} // 结束代码块

/// 记录「当前场景」，供卡死上报定位（如「轮播 → 动态壁纸」）。
pub fn set_scene(s: &str) { // 定义公开函数 set_scene
    if let Ok(mut g) = rep().scene.lock() { // 模式匹配条件分支
        if g.as_str() != s { // 条件判断
            *g = s.to_string(); // 赋值 *g
            note(&format!("场景 → {s}")); // 调用 note
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 本地日志文件路径。
pub fn log_path() -> std::path::PathBuf { // 定义公开函数 log_path
    wp_domain::config::config_dir() // 字段/参数 wp_domain
        .join("logs") // 调用方法 join
        .join("report.log") // 调用方法 join
} // 结束代码块

/// 诊断日志路径：应用状态 / 系统事件 / 线程活动的详细时间线。
pub fn diagnostics_path() -> std::path::PathBuf { // 定义公开函数 diagnostics_path
    wp_domain::config::config_dir() // 字段/参数 wp_domain
        .join("logs") // 调用方法 join
        .join("diagnostics.log") // 调用方法 join
} // 结束代码块

/// 跨进程去重用的记录文件（同一签名在 [`DEDUP_WINDOW`] 内只上报一次）。
fn dedup_path() -> std::path::PathBuf { // 定义函数 dedup_path
    wp_domain::config::config_dir() // 字段/参数 wp_domain
        .join("logs") // 调用方法 join
        .join("report_dedup.tsv") // 调用方法 join
} // 结束代码块

/// 判断该签名是否刚被（本进程或其它进程）上报过；否则登记并返回 `false`。
fn dedup_recently_reported(sig: &str) -> bool { // 定义函数 dedup_recently_reported
    dedup_check(&dedup_path(), sig) // 调用 dedup_check
} // 结束代码块

/// [`dedup_recently_reported`] 的核心（显式传入文件路径，便于单测，且不依赖环境变量）。
fn dedup_check(path: &std::path::Path, sig: &str) -> bool { // 定义函数 dedup_check
    let key = sig.replace(['\t', '\n', '\r'], " "); // 绑定变量 key
    let now = now_wall(); // 绑定变量 now
    if let Some(dir) = path.parent() { // 模式匹配条件分支
        let _ = std::fs::create_dir_all(dir); // 绑定变量 _
    } // 结束代码块
    let mut kept: Vec<(String, u64)> = Vec::new(); // 声明可变变量 kept
    let mut hit = false; // 声明可变变量 hit
    if let Ok(text) = std::fs::read_to_string(path) { // 模式匹配条件分支
        for line in text.lines() { // 遍历循环
            let mut it = line.splitn(2, '\t'); // 声明可变变量 it
            let (k, t) = match (it.next(), it.next()) { // 解构绑定变量
                (Some(k), Some(t)) => (k, t), // 匹配分支处理
                _ => continue, // 匹配分支处理
            }; // 结束代码块
            let secs: u64 = t.trim().parse().unwrap_or(0); // 绑定变量 secs
            if now.saturating_sub(secs) > DEDUP_WINDOW.as_secs() { // 条件判断
                continue; // 过期，丢弃
            } // 结束代码块
            if k == key { // 条件判断
                hit = true; // 赋值 hit
            } // 结束代码块
            kept.push((k.to_string(), secs)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if !hit { // 条件判断
        kept.push((key, now)); // 执行语句
    } // 结束代码块
    let body: String = kept.iter().map(|(k, t)| format!("{k}\t{t}\n")).collect(); // 绑定变量 body
    let _ = std::fs::write(path, body); // 绑定变量 _
    hit // 执行语句
} // 结束代码块

/// UI 线程每帧调用：打一个心跳时间戳。卡死检测完全依赖它。
pub fn heartbeat() { // 定义公开函数 heartbeat
    let r = rep(); // 绑定变量 r
    r.beat_ms // 执行语句
        .store(r.start.elapsed().as_millis() as u64, Ordering::Relaxed); // 调用方法 store
    r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
    r.beat_seen.store(true, Ordering::Relaxed); // 执行语句
} // 结束代码块

/// 重置心跳基线（系统休眠 / 唤醒、显示重新点亮时调用）。
///
/// 这些场景下 UI 线程本来就可能长时间没有机会重绘；重置后看门狗从当前时刻
/// 重新计时，避免把睡眠时长误判成卡死。
pub fn reset_heartbeat() { // 定义公开函数 reset_heartbeat
    let r = rep(); // 绑定变量 r
    r.beat_ms // 执行语句
        .store(r.start.elapsed().as_millis() as u64, Ordering::Relaxed); // 调用方法 store
    r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
} // 结束代码块

/// 上报一个「非网络」的功能性错误（供各模块调用）。网络类错误会被忽略。
#[track_caller] // 编译属性配置
pub fn report_error(source: &str, msg: &str) { // 定义公开函数 report_error
    if is_network(msg) { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let loc = std::panic::Location::caller(); // 绑定变量 loc
    let summary = format!("{}：{}", source, truncate(msg, 160)); // 绑定变量 summary
    let detail = format!( // 绑定变量 detail
        "{msg}\n\n来源：{source}\n调用位置：{}:{}", // 执行语句
        loc.file(), // 执行语句
        loc.line() // 执行语句
    ); // 执行语句
    report_event("error", &summary, &detail, false); // 调用 report_event
} // 结束代码块

/// 用户主动触发的上报（设置页 / 关于页按钮）：不参与去重，总能上报一次。
pub fn report_manual() { // 定义公开函数 report_manual
    report_manual_with_text(""); // 调用 report_manual_with_text
} // 结束代码块

/// 带用户描述的手动反馈：描述会单独作为 Markdown 段落写进 Issue 正文。
///
/// 与 [`report_manual`] 一样不参与去重；有用户 Token 时直接调用 API
/// 建 Issue，否则回退到「预填好标题和正文的 GitHub 新建 Issue 页面」。
pub fn report_manual_with_text(user_text: &str) { // 定义公开函数 report_manual_with_text
    let user_text = user_text.trim(); // 绑定变量 user_text
    let scene = rep().scene.lock().map(|g| g.clone()).unwrap_or_default(); // 绑定变量 scene
    let first_line = user_text.lines().next().unwrap_or("").trim(); // 绑定变量 first_line
    let summary = if first_line.is_empty() { // 绑定变量 summary
        if scene.is_empty() { // 条件判断
            "用户反馈".to_string() // 执行语句
        } else { // 否则分支
            format!("用户反馈（{scene}）") // 格式化字符串
        } // 结束代码块
    } else if scene.is_empty() { // 否则若满足条件
        format!("用户反馈：{}", truncate(first_line, 100)) // 格式化字符串
    } else { // 否则分支
        format!("用户反馈（{scene}）：{}", truncate(first_line, 100)) // 格式化字符串
    }; // 结束代码块
    let detail = if user_text.is_empty() { // 绑定变量 detail
        "用户主动触发的问题上报（未填写描述）。" // 执行语句
    } else { // 否则分支
        "用户通过「关于 → 遇到问题？」提交了文字描述。" // 执行语句
    }; // 结束代码块
    note("用户主动上报"); // 调用 note
    let threads = thread_states_text(); // 绑定变量 threads
    let mut log_detail = detail.to_string(); // 声明可变变量 log_detail
    if !user_text.is_empty() { // 条件判断
        log_detail.push_str(&format!("\n\n用户描述：\n{user_text}")); // 执行语句
    } // 结束代码块
    if !threads.is_empty() { // 条件判断
        log_detail.push_str(&format!("\n\n线程状态：\n{threads}")); // 执行语句
    } // 结束代码块
    write_log("manual", &summary, &log_detail); // 调用 write_log
    let body = compose_body("manual", &summary, detail, Some(user_text)); // 绑定变量 body
    let title = format!("[反馈] {}", truncate(&summary, 110)); // 绑定变量 title
    submit_spawn(title, body); // 调用 submit_spawn
} // 结束代码块

/// 后台监控线程：定期比对心跳，判定卡死并上报。
fn watchdog() { // 定义函数 watchdog
    // 「连续命中」计数：只有连续多轮都发现心跳过期才判定卡死，抗单次抖动。
    let mut stale_hits: u32 = 0; // 声明可变变量 stale_hits
    loop { // 持续循环
        std::thread::sleep(POLL); // 字段/参数 std
        let r = rep(); // 绑定变量 r
        let ui_idle = r.ui_idle.load(Ordering::Relaxed); // 绑定变量 ui_idle
        // 主动请求重绘：空闲 / 隐藏到托盘时 egui 默认不再重绘，界面也就不会打点，
        // 会被误判成卡死。这里由监控线程推它一把，让「活着但空闲」的界面持续心跳。
        if !ui_idle { // 条件判断
            if let Ok(g) = r.ui.lock() { // 模式匹配条件分支
                if let Some(ctx) = g.as_ref() { // 模式匹配条件分支
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if ui_idle { // 条件判断
            // 完全隐藏且无任务：界面本来就不该重绘，重置心跳并跳过卡死判定。
            let now = r.start.elapsed().as_millis() as u64; // 绑定变量 now
            r.beat_ms.store(now, Ordering::Relaxed); // 执行语句
            r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
            stale_hits = 0; // 赋值 stale_hits
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if !r.ui_visible.load(Ordering::Relaxed) { // 条件判断
            // 最小化 / 托盘隐藏：egui 只在轮播到点等定时事件更新，长时间没有
            // 心跳是正常现象；重置心跳，不做卡死判定。
            let now = r.start.elapsed().as_millis() as u64; // 绑定变量 now
            r.beat_ms.store(now, Ordering::Relaxed); // 执行语句
            r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
            stale_hits = 0; // 赋值 stale_hits
            continue; // 跳过本轮继续循环
        } // 结束代码块
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            // Windows 上用系统级的「窗口无响应」判定作为闸门：窗口消息队列仍在
            // 正常处理时，即使没有每帧重绘也不能算卡死（最小化 / 被遮挡 / 锁屏
            // 都属于这种情况）。只有系统确认窗口真的无响应时才继续走下面的
            // 心跳超时判定，避免把空闲误报成 hang。
            let hwnd = r.main_hwnd.load(Ordering::Relaxed); // 绑定变量 hwnd
            if hwnd != 0 && !window_is_hung(hwnd) { // 条件判断
                stale_hits = 0; // 赋值 stale_hits
                continue; // 跳过本轮继续循环
            } // 结束代码块
        } // 结束代码块
        if !r.enabled.load(Ordering::Relaxed) || !r.beat_seen.load(Ordering::Relaxed) { // 条件判断
            // 上报关闭或尚未收到首个心跳：不累计时间，避免重新启用后把空档
            // 误当成一次超长卡死。
            let now = r.start.elapsed().as_millis() as u64; // 绑定变量 now
            r.beat_ms.store(now, Ordering::Relaxed); // 执行语句
            r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
            stale_hits = 0; // 赋值 stale_hits
            continue; // 跳过本轮继续循环
        } // 结束代码块
        // 移动端（Android）在切到后台时系统会暂停事件循环，界面不打点属于正常现象，
        // 并非卡死——因此在移动端不做「卡死」判定（panic / 功能错误仍照常上报）。
        if cfg!(target_os = "android") { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let last = r.beat_ms.load(Ordering::Relaxed); // 绑定变量 last
        let now = r.start.elapsed().as_millis() as u64; // 绑定变量 now
        let gaps = now.saturating_sub(last); // 绑定变量 gaps
        // 挂钟 vs 单调时钟：若挂钟这段时间前进得远多于单调时钟，多半是系统休眠 /
        // 挂起（或进程被冻结），此时界面当然不会打点——不是卡死。
        let wall_gap = now_wall().saturating_sub(r.beat_wall.load(Ordering::Relaxed)); // 绑定变量 wall_gap
        let mono_gap_s = gaps / 1000; // 绑定变量 mono_gap_s
        if wall_gap > mono_gap_s + 30 { // 条件判断
            r.beat_ms.store(now, Ordering::Relaxed); // 执行语句
            r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
            stale_hits = 0; // 赋值 stale_hits
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if gaps >= SUSPEND_GAP.as_millis() as u64 { // 条件判断
            // 看门狗线程和 UI 线程一起被系统挂起（休眠 / 休眠恢复、进程被冻结）：
            // 单个间隔可达几十分钟甚至数小时，绝不是 UI 单方面卡死。
            r.beat_ms.store(now, Ordering::Relaxed); // 执行语句
            r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
            stale_hits = 0; // 赋值 stale_hits
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if gaps >= HANG_AFTER.as_millis() as u64 { // 条件判断
            stale_hits = stale_hits.saturating_add(1); // 赋值 stale_hits
            if stale_hits < HANG_CONFIRM { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            // 确认卡死：先把心跳推到「现在」，避免持续卡死时每轮都触发（去重也会兜底）。
            r.beat_ms.store(now, Ordering::Relaxed); // 执行语句
            r.beat_wall.store(now_wall(), Ordering::Relaxed); // 执行语句
            stale_hits = 0; // 赋值 stale_hits
            let secs = gaps as f64 / 1000.0; // 绑定变量 secs
            let scene = scene_or_unknown(); // 绑定变量 scene
            let summary = format!("界面未响应约 {secs:.0} 秒（场景：{scene}）"); // 绑定变量 summary
            let detail = // 绑定变量 detail
                format!("UI 线程超过 {secs:.0} 秒没有响应任何界面事件，疑似卡死。\n场景：{scene}"); // 格式化字符串
            report_event("hang", &summary, &detail, false); // 调用 report_event
        } else { // 否则分支
            stale_hits = 0; // 赋值 stale_hits
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 当前场景（空则「未知」）。
fn scene_or_unknown() -> String { // 定义函数 scene_or_unknown
    let scene = rep().scene.lock().map(|g| g.clone()).unwrap_or_default(); // 绑定变量 scene
    if scene.is_empty() { // 条件判断
        "未知".to_string() // 执行语句
    } else { // 否则分支
        scene // 执行语句
    } // 结束代码块
} // 结束代码块

/// 系统是否认为该窗口已无响应（Windows）。
///
/// `IsHungAppWindow` 由 USER32 维护：窗口线程超过约 5 秒不处理消息才会返回
/// `true`。与 egui 心跳相比，它不会因为窗口最小化、被遮挡、锁屏或单纯空闲
/// 而误报。
#[cfg(windows)] // 条件编译属性
fn window_is_hung(hwnd: isize) -> bool { // 定义函数 window_is_hung
    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn IsHungAppWindow(hwnd: *mut std::ffi::c_void) -> i32; // 定义函数 IsHungAppWindow
    } // 结束代码块
    unsafe { IsHungAppWindow(hwnd as *mut std::ffi::c_void) != 0 } // 不安全代码块
} // 结束代码块

/// 记录事件：先写本地日志，再（在启用时、去重后）上报。
fn report_event(kind: &str, summary: &str, detail: &str, blocking: bool) { // 定义函数 report_event
    write_log(kind, summary, detail); // 调用 write_log
    let r = rep(); // 绑定变量 r
    if !r.enabled.load(Ordering::Relaxed) { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let sig = format!("{kind}|{summary}"); // 绑定变量 sig
    match r.seen.lock() { // 模式匹配分支
        Ok(mut seen) => { // 返回成功结果
            if !seen.insert(sig.clone()) { // 条件判断
                return; // 同一问题只报一次
            } // 结束代码块
        } // 结束代码块
        Err(_) => return, // 返回错误结果
    } // 结束代码块
    // 跨进程去重：多开实例时两个进程可能在同一时刻各触发一次同样的上报，
    // 只靠进程内 `seen` 挡不住——用配置目录下的去重文件兜底。
    if dedup_recently_reported(&sig) { // 条件判断
        write_log("dedup", summary, "命中跨进程去重窗口，未重复上报。"); // 调用 write_log
        return; // 返回结果
    } // 结束代码块
    if r.count.fetch_add(1, Ordering::Relaxed) >= MAX_REPORTS { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let body = compose_body(kind, summary, detail, None); // 绑定变量 body
    let title = format!("[自动上报] {}", truncate(summary, 110)); // 绑定变量 title
    if blocking { // 条件判断
        submit_blocking(&title, &body); // 调用 submit_blocking
    } else { // 否则分支
        submit_spawn(title, body); // 调用 submit_spawn
    } // 结束代码块
} // 结束代码块

/// 在后台线程里提交（不阻塞调用方，尤其是不阻塞 UI 线程）。
fn submit_spawn(title: String, body: String) { // 定义函数 submit_spawn
    std::thread::spawn(move || submit_blocking(&title, &body)); // 字段/参数 std
} // 结束代码块

/// 提交一次上报：有 token 就调 API 静默建 issue，否则回退到「打开预填网页」。
fn submit_blocking(title: &str, body: &str) { // 定义函数 submit_blocking
    // 诊断 / 测试用：设了该环境变量就只写本地日志，不真正提交。
    if std::env::var_os("WALLPAPER_REPORT_NO_SUBMIT").is_some() { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let token = rep().token.lock().map(|g| g.clone()).unwrap_or_default(); // 绑定变量 token
    if !token.is_empty() && post_issue(&token, title, body).is_ok() { // 条件判断
        return; // 返回结果
    } // 结束代码块
    open_prefilled(title, body); // 调用 open_prefilled
} // 结束代码块

/// 调用 GitHub REST API 创建 issue。
fn post_issue(token: &str, title: &str, body: &str) -> Result<(), String> { // 定义函数 post_issue
    let payload = serde_json::json!({ "title": title, "body": body }); // 绑定变量 payload
    wp_engine_wallpaper::provider::websrc::agent() // 字段/参数 wp_engine_wallpaper
        .post(API_ISSUES) // 调用方法 post
        .set("Accept", "application/vnd.github+json") // 调用方法 set
        .set("User-Agent", "wallpaper-rs") // 调用方法 set
        .set("X-GitHub-Api-Version", "2022-11-28") // 调用方法 set
        .set("Authorization", &format!("Bearer {token}")) // 调用方法 set
        .send_json(payload) // 调用方法 send_json
        .map(|_| ()) // 映射转换值
        .map_err(|e| format!("创建 issue 失败：{e}")) // 错误处理与转换
} // 结束代码块

/// 打开预填标题 / 正文的 GitHub 新建 issue 页面（限速）。
fn open_prefilled(title: &str, body: &str) { // 定义函数 open_prefilled
    { // 开始代码块
        let mut g = match rep().last_web.lock() { // 声明可变变量 g
            Ok(g) => g, // 返回成功结果
            Err(_) => return, // 返回错误结果
        }; // 结束代码块
        if let Some(t) = *g { // 模式匹配条件分支
            if t.elapsed() < WEB_MIN_GAP { // 条件判断
                return; // 返回结果
            } // 结束代码块
        } // 结束代码块
        *g = Some(Instant::now()); // 赋值 *g
    } // 结束代码块
    open_url(&prefilled_url(title, body)); // 调用 open_url
} // 结束代码块

/// 生成「预填标题 / 正文」的 GitHub 新建 issue 链接。
fn prefilled_url(title: &str, body: &str) -> String { // 定义函数 prefilled_url
    format!( // 格式化字符串
        "{ISSUES_NEW}?title={}&body={}", // 执行语句
        wp_engine_wallpaper::provider::websrc::urlencode(title), // 字段/参数 wp_engine_wallpaper
        wp_engine_wallpaper::provider::websrc::urlencode(body) // 字段/参数 wp_engine_wallpaper
    ) // 结束代码块
} // 结束代码块

/// 组装 issue 正文（Markdown）。
///
/// `feedback` 是用户在「关于」页填写的原始描述；有值时单独放在正文顶部，
/// 避免被后面的环境 / 日志细节淹没。
fn compose_body(kind: &str, summary: &str, detail: &str, feedback: Option<&str>) -> String { // 定义函数 compose_body
    let scene = scene_or_unknown(); // 绑定变量 scene
    let notes = notes_text(); // 绑定变量 notes
    let env_block = environment(); // 绑定变量 env_block
    let tail = log_tail(LOG_TAIL_LINES); // 绑定变量 tail
    let heading = if kind == "manual" { // 绑定变量 heading
        "用户反馈" // 执行语句
    } else { // 否则分支
        "自动上报" // 执行语句
    }; // 结束代码块
    let mut body = format!( // 声明可变变量 body
        "### {heading}（{kind}）\n\n\
         - **版本**：v{ver}\n\
         - **平台**：{os} / {arch}\n\
         - **时间**：{ts}\n\
         - **场景**：{scene}\n\
         - **实例**：{inst}\n\n\
         **摘要**：{summary}\n\n\
         **详情**：\n```\n{detail}\n```\n", // 执行语句
        kind = kind, // 赋值 kind
        ver = env!("CARGO_PKG_VERSION"), // 赋值 ver
        os = std::env::consts::OS, // 赋值 os
        arch = std::env::consts::ARCH, // 赋值 arch
        ts = timestamp(), // 赋值 ts
        scene = scene, // 赋值 scene
        inst = instance_id(), // 赋值 inst
        summary = summary, // 赋值 summary
        detail = fence(&truncate(detail, 4000)), // 赋值 detail
    ); // 执行语句
    if let Some(feedback) = feedback.map(str::trim).filter(|s| !s.is_empty()) { // 模式匹配条件分支
        body.push_str(&format!( // 执行语句
            "\n### 用户描述\n\n{}\n", // 执行语句
            fence(&truncate(feedback, 6000)) // 调用 fence
        )); // 执行语句
    } // 结束代码块
    body.push_str(&format!("\n**环境**：\n```\n{env_block}\n```\n")); // 执行语句
    if !notes.is_empty() { // 条件判断
        body.push_str(&format!( // 执行语句
            "\n**最近操作**：\n```\n{}\n```\n", // 执行语句
            fence(&truncate(&notes, 2000)) // 调用 fence
        )); // 执行语句
    } // 结束代码块
    let threads = thread_states_text(); // 绑定变量 threads
    if !threads.is_empty() { // 条件判断
        body.push_str(&format!( // 执行语句
            "\n**线程状态**：\n```\n{}\n```\n", // 执行语句
            fence(&truncate(&threads, 3000)) // 调用 fence
        )); // 执行语句
    } // 结束代码块
    if !tail.is_empty() { // 条件判断
        body.push_str(&format!( // 执行语句
            "\n<details><summary>本地日志（最近 {LOG_TAIL_LINES} 行）</summary>\n\n```\n{}\n```\n\n</details>\n", // 执行语句
            fence(&truncate(&tail, 6000)) // 调用 fence
        )); // 执行语句
    } // 结束代码块
    let diag = file_tail(&diagnostics_path(), 40); // 绑定变量 diag
    if !diag.is_empty() { // 条件判断
        body.push_str(&format!( // 执行语句
            "\n<details><summary>诊断日志（最近 40 行：应用 / 系统 / 线程）</summary>\n\n```\n{}\n```\n\n</details>\n", // 执行语句
            fence(&truncate(&diag, 6000)) // 调用 fence
        )); // 执行语句
    } // 结束代码块
    let sys = system_snapshot(); // 绑定变量 sys
    if !sys.is_empty() { // 条件判断
        body.push_str(&format!( // 执行语句
            "\n<details><summary>系统诊断快照</summary>\n\n```\n{}\n```\n\n</details>\n", // 执行语句
            fence(&truncate(&sys, 6000)) // 调用 fence
        )); // 执行语句
    } // 结束代码块
    body.push_str("\n<sub>由 wallpaper-rs 内置监控线程自动生成；如包含隐私路径请自行脱敏。</sub>"); // 执行语句
    body // 执行语句
} // 结束代码块

/// 去掉正文里可能出现的 ```（避免破坏 Markdown 代码块结构）。
fn fence(s: &str) -> String { // 定义函数 fence
    s.replace("```", "`\u{200b}`\u{200b}`") // 执行语句
} // 结束代码块

/// 拼装一份「环境快照」：版本 / 系统 / 桌面会话 / 关键依赖是否就绪，便于远程定位。
fn environment() -> String { // 定义函数 environment
    let mut out = String::new(); // 声明可变变量 out
    out.push_str(&format!("版本      : v{}\n", env!("CARGO_PKG_VERSION"))); // 执行语句
    out.push_str(&format!( // 执行语句
        "系统      : {} {}\n", // 执行语句
        std::env::consts::OS, // 字段/参数 std
        std::env::consts::ARCH // 字段/参数 std
    )); // 执行语句
    if let Some(t) = os_pretty_name() { // 模式匹配条件分支
        out.push_str(&format!("发行版    : {t}\n")); // 执行语句
    } // 结束代码块
    out.push_str(&format!( // 执行语句
        "进程      : pid={} 运行 {:.0}s\n", // 执行语句
        std::process::id(), // 字段/参数 std
        rep().start.elapsed().as_secs_f64() // 调用 rep
    )); // 执行语句
    // 桌面 / 会话相关（Linux 动态壁纸、托盘、全局热键都依赖这些）。
    for (k, label) in [ // 遍历循环
        ("XDG_CURRENT_DESKTOP", "桌面环境  "), // 执行语句
        ("XDG_SESSION_TYPE", "会话类型  "), // 执行语句
        ("KDE_FULL_SESSION", "KDE       "), // 执行语句
        ("GNOME_DESKTOP_SESSION_ID", "GNOME     "), // 执行语句
        ("WAYLAND_DISPLAY", "Wayland   "), // 执行语句
        ("DISPLAY", "X11 DISPLAY"), // 执行语句
        ("LANG", "语言      "), // 执行语句
    ] { // 执行语句
        if let Ok(v) = std::env::var(k) { // 模式匹配条件分支
            if !v.is_empty() { // 条件判断
                out.push_str(&format!("{label}: {v}\n")); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    // CI / 容器标记：便于一眼看出是自动化环境里跑出来的（而非真实用户）。
    let ci: Vec<&str> = [ // 绑定变量 ci
        "CI", // 执行语句
        "GITHUB_ACTIONS", // 执行语句
        "GITLAB_CI", // 执行语句
        "JENKINS_URL", // 执行语句
        "container", // 执行语句
    ] // 结束代码块
    .into_iter() // 调用方法 into_iter
    .filter(|k| std::env::var_os(k).is_some()) // 按条件过滤
    .collect(); // 收集为集合
    if !ci.is_empty() { // 条件判断
        out.push_str(&format!("CI/容器   : {}\n", ci.join(", "))); // 执行语句
    } // 结束代码块
    out.push_str(&format!( // 执行语句
        "配置目录  : {}\n", // 执行语句
        wp_domain::config::config_dir().display() // 字段/参数 wp_domain
    )); // 执行语句
    out.push_str(&format!("本地日志  : {}\n", log_path().display())); // 执行语句
    // 动态壁纸依赖：mpv 探测详情 + 平台是否支持。
    out.push_str(&format!( // 执行语句
        "动态壁纸  : supported={} mpv_available={}\n", // 执行语句
        wp_engine_wallpaper::wallpaper::livewall::supported(), // 字段/参数 wp_engine_wallpaper
        wp_engine_wallpaper::wallpaper::livewall::mpv_available() // 字段/参数 wp_engine_wallpaper
    )); // 执行语句
    out.push_str(wp_engine_wallpaper::wallpaper::livewall::mpv_probe_report().trim_end()); // 执行语句
    out.push('\n'); // 执行语句
    out // 执行语句
} // 结束代码块

/// 读取 `/etc/os-release` 的 `PRETTY_NAME`（仅 Linux 有意义）。
fn os_pretty_name() -> Option<String> { // 定义函数 os_pretty_name
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
    { // 开始代码块
        let text = std::fs::read_to_string("/etc/os-release").ok()?; // 绑定变量 text
        for line in text.lines() { // 遍历循环
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") { // 模式匹配条件分支
                return Some(rest.trim().trim_matches('"').to_string()); // 返回结果
            } // 结束代码块
        } // 结束代码块
        None // 空选项值
    } // 结束代码块
    #[cfg(not(all(unix, not(target_os = "macos"), not(target_os = "android"))))] // 条件编译属性
    { // 开始代码块
        std::env::var("OS").ok().filter(|s| !s.is_empty()) // 字段/参数 std
    } // 结束代码块
} // 结束代码块

/// 本地日志末尾 `n` 行（用于随上报附带，辅助定位）。
fn log_tail(n: usize) -> String { // 定义函数 log_tail
    let Ok(text) = std::fs::read_to_string(log_path()) else { // 绑定变量 Ok
        return String::new(); // 返回结果
    }; // 结束代码块
    let lines: Vec<&str> = text.lines().collect(); // 绑定变量 lines
    let start = lines.len().saturating_sub(n); // 绑定变量 start
    lines[start..].join("\n") // 执行语句
} // 结束代码块

/// 任意文本文件末尾 `n` 行；读取失败返回空。
fn file_tail(path: &std::path::Path, n: usize) -> String { // 定义函数 file_tail
    let Ok(text) = std::fs::read_to_string(path) else { // 绑定变量 Ok
        return String::new(); // 返回结果
    }; // 结束代码块
    let lines: Vec<&str> = text.lines().collect(); // 绑定变量 lines
    let start = lines.len().saturating_sub(n); // 绑定变量 start
    lines[start..].join("\n") // 执行语句
} // 结束代码块

/// 当前挂钟时间（`UNIX_EPOCH` 起的秒数）。
fn now_wall() -> u64 { // 定义函数 now_wall
    SystemTime::now() // 执行语句
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_secs()) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

/// 从 panic 载荷里安全取出可读文本（`&str` / `String` 最常见）。
fn panic_payload(info: &std::panic::PanicHookInfo<'_>) -> String { // 定义函数 panic_payload
    if let Some(s) = info.payload().downcast_ref::<&str>() { // 模式匹配条件分支
        (*s).to_string() // 执行语句
    } else if let Some(s) = info.payload().downcast_ref::<String>() { // 否则若满足条件
        s.clone() // 执行语句
    } else { // 否则分支
        format!("{info}") // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// 实例标识：`pid` + 进程启动秒，便于区分多开实例 / 同机多次运行。
fn instance_id() -> String { // 定义函数 instance_id
    static ID: OnceLock<String> = OnceLock::new(); // 定义静态变量 ID
    ID.get_or_init(|| { // 执行语句
        let started = now_wall().saturating_sub(rep().start.elapsed().as_secs()); // 绑定变量 started
        format!("{}-{}", std::process::id(), started) // 格式化字符串
    }) // 结束代码块
    .clone() // 克隆数据
} // 结束代码块

/// 判断错误信息是否「网络相关」（这类问题不上报）。
pub fn is_network(msg: &str) -> bool { // 定义公开函数 is_network
    const KEYS: &[&str] = &[ // 定义常量 KEYS
        "请求失败", // 执行语句
        "下载失败", // 执行语句
        "下载中断", // 执行语句
        "读取响应失败", // 执行语句
        "内容过小，可能被拦截", // 执行语句
        "连接", // 执行语句
        "超时", // 执行语句
        "timeout", // 执行语句
        "timed out", // 执行语句
        "dns", // 执行语句
        "tls", // 执行语句
        "证书", // 执行语句
        "unknownissuer", // 执行语句
        "connection", // 执行语句
        "refused", // 执行语句
        "unreachable", // 执行语句
        "network", // 执行语句
        "proxy", // 执行语句
        "socks", // 执行语句
        "http", // 执行语句
    ]; // 执行语句
    let lower = msg.to_ascii_lowercase(); // 绑定变量 lower
    KEYS.iter().any(|k| { // 执行语句
        let k = *k; // 绑定变量 k
        msg.contains(k) || lower.contains(k) // 执行语句
    }) // 结束代码块
} // 结束代码块

/// 追加写入本地日志（无论如何都写，不依赖网络 / 开关）。
fn write_log(kind: &str, summary: &str, detail: &str) { // 定义函数 write_log
    use std::io::Write; // 引入模块 std::io::Write
    let path = log_path(); // 绑定变量 path
    if let Some(dir) = path.parent() { // 模式匹配条件分支
        let _ = std::fs::create_dir_all(dir); // 绑定变量 _
    } // 结束代码块
    if let Ok(mut f) = std::fs::OpenOptions::new() // 模式匹配条件分支
        .create(true) // 调用方法 create
        .append(true) // 调用方法 append
        .open(&path) // 调用方法 open
    { // 开始代码块
        let _ = writeln!(f, "[{}] ({kind}) {summary}\n{detail}\n---", timestamp()); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

/// 打开系统默认浏览器（仅供上报使用；`&` 等字符需避开 cmd 解析，故用 `raw_arg`）。
fn open_url(url: &str) { // 定义函数 open_url
    let _ = wp_infra_platform::url_open::open(url); // 绑定变量 _
} // 结束代码块

/// 按字符数截断（超出补省略号）。
fn truncate(s: &str, max: usize) -> String { // 定义函数 truncate
    let t: String = s.chars().take(max).collect(); // 绑定变量 t
    if s.chars().count() > max { // 条件判断
        format!("{t}…") // 格式化字符串
    } else { // 否则分支
        t // 执行语句
    } // 结束代码块
} // 结束代码块

/// 当前 UTC 时间字符串（`YYYY-MM-DD HH:MM:SS UTC`），避免引入额外日期依赖。
fn timestamp() -> String { // 定义函数 timestamp
    let secs = SystemTime::now() // 绑定变量 secs
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_secs()) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    let days = (secs / 86_400) as i64; // 绑定变量 days
    let rem = secs % 86_400; // 绑定变量 rem
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60); // 解构绑定变量
    // Howard Hinnant 的 civil_from_days 算法。
    let z = days + 719_468; // 绑定变量 z
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097; // 绑定变量 era
    let doe = (z - era * 146_097) as u64; // 绑定变量 doe
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // 绑定变量 yoe
    let y0 = yoe as i64 + era * 400; // 绑定变量 y0
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 绑定变量 doy
    let mp = (5 * doy + 2) / 153; // 绑定变量 mp
    let d = doy - (153 * mp + 2) / 5 + 1; // 绑定变量 d
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // 绑定变量 m
    let y = if m <= 2 { y0 + 1 } else { y0 }; // 绑定变量 y
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02} UTC") // 格式化字符串
} // 结束代码块

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    #[test] // 语句
    fn network_classifier() { // 定义函数 network_classifier
        // 函数 network_classifier
        assert!(is_network("请求失败：连接超时")); // 语句
        assert!(is_network("下载失败：timed out")); // 语句
        assert!(is_network("读取响应失败：TLS")); // 语句
        assert!(!is_network("创建动态壁纸窗口失败：拒绝访问")); // 语句
        assert!(!is_network("未找到 mpv 播放器")); // 语句
        assert!(!is_network("截取视频帧失败（mpv 未在限时内输出图片）")); // 语句
    } // 块结束

    #[test] // 语句
    fn timestamp_shape() { // 定义函数 timestamp_shape
        // 函数 timestamp_shape
        let t = timestamp(); // 变量 t
        assert!(t.ends_with("UTC"), "{t}"); // 语句
        assert_eq!(t.len(), 23, "{t}"); // 语句
    } // 块结束

    #[test] // 语句
    fn truncate_rules() { // 定义函数 truncate_rules
        // 函数 truncate_rules
        assert_eq!(truncate("abc", 5), "abc"); // 语句
        assert_eq!(truncate("abcdef", 3), "abc…"); // 语句
    } // 块结束

    #[test] // 语句
    fn notes_capture_scene_and_steps() { // 定义函数 notes_capture_scene_and_steps
        // 函数 notes_capture_scene_and_steps
        set_scene("单测 → 场景"); // 调用 set_scene
        note("单测 → 步骤一"); // 调用 note
        let t = notes_text(); // 变量 t
        assert!(t.contains("单测 → 场景"), "{t}"); // 语句
        assert!(t.contains("单测 → 步骤一"), "{t}"); // 语句
    } // 块结束

    #[test] // 语句
    fn environment_has_version_and_log_path() { // 定义函数 environment_has_version_and_log_path
        // 函数 environment_has_version_and_log_path
        let e = environment(); // 变量 e
        assert!(e.contains(env!("CARGO_PKG_VERSION")), "{e}"); // 语句
        assert!(e.contains("mpv"), "{e}"); // 语句
    } // 块结束

    #[test] // 语句
    fn fence_breaks_nested_code_fence() { // 定义函数 fence_breaks_nested_code_fence
        // 函数 fence_breaks_nested_code_fence
        assert!(!fence("a ``` b").contains("```")); // 语句
    } // 块结束

    #[test] // 语句
    fn composed_body_has_env_notes_and_detail() { // 定义函数 composed_body_has_env_notes_and_detail
        // 函数 composed_body_has_env_notes_and_detail
        note("单测 → 正文面包屑"); // 调用 note
        let b = compose_body("error", "摘要示例", "详情示例\n第二行", None); // 变量 b
        assert!(b.contains("**摘要**：摘要示例"), "{b}"); // 语句
        assert!(b.contains("详情示例"), "{b}"); // 语句
        assert!(b.contains("**环境**"), "{b}"); // 语句
        assert!(b.contains("**最近操作**"), "{b}"); // 语句
        assert!(b.contains("单测 → 正文面包屑"), "{b}"); // 语句
        assert!(b.contains("版本"), "{b}"); // 语句
    } // 块结束

    #[test] // 单元测试用例标记
    fn composed_body_includes_user_feedback() { // 定义函数 composed_body_includes_user_feedback
        let b = compose_body( // 绑定变量 b
            "manual", // 执行语句
            "用户反馈：下一页没反应", // 执行语句
            "用户主动触发的问题上报。", // 执行语句
            Some("在 MotionBGs 全部页点下一页没有反应\n期望：能进入第 2 页"), // 构造有值选项
        ); // 执行语句
        assert!(b.contains("### 用户描述"), "{b}"); // 断言校验结果
        assert!(b.contains("MotionBGs 全部页"), "{b}"); // 断言校验结果
        assert!(b.contains("期望：能进入第 2 页"), "{b}"); // 断言校验结果
    } // 结束代码块

    #[test] // 语句
    fn dedup_suppresses_second_report_within_window() { // 定义函数 dedup_suppresses_second_report_within_window
        // 函数 dedup_suppresses_second_report_within_window
        // 直接测核心函数并显式给临时文件路径：不读写环境变量，避免与其它测试相互干扰。
        let dir = std::env::temp_dir().join(format!("wp_dedup_{}", std::process::id())); // 变量 dir
        let _ = std::fs::create_dir_all(&dir); // 变量 _
        let file = dir.join("dedup.tsv"); // 变量 file
        let _ = std::fs::remove_file(&file); // 变量 _

        let sig = format!("unittest-{}", std::process::id()); // 变量 sig
        assert!(!dedup_check(&file, &sig)); // 第一次：未上报过
        assert!(dedup_check(&file, &sig)); // 第二次：命中窗口
        assert!(!dedup_check(&file, &format!("{sig}-other"))); // 不同签名不受影响

        let _ = std::fs::remove_dir_all(&dir); // 变量 _
    } // 块结束

    #[test] // 语句
    fn prefilled_url_is_encoded() { // 定义函数 prefilled_url_is_encoded
        // 函数 prefilled_url_is_encoded
        let u = prefilled_url("[自动上报] 卡死", "版本 v0.14.7 & 平台"); // 变量 u
        assert!(u.starts_with(ISSUES_NEW)); // 语句
        assert!(u.contains("?title=")); // 语句
        assert!(u.contains("&body=")); // 语句
        assert!(!u.contains(' ')); // 空格必须被编码
        assert!(u.contains("%26")); // 正文里的 `&` 也被编码，避免截断查询串
    } // 块结束

    /// 端到端验证看门狗能发现「UI 卡死」并写入本地日志。
    /// 默认忽略（耗时约 24 秒）；用 `cargo test -- --ignored watchdog_detects_hang` 运行。
    #[test] // 语句
    #[ignore] // 语句
    fn watchdog_detects_hang() { // 定义函数 watchdog_detects_hang
        // 函数 watchdog_detects_hang
        std::env::set_var("WALLPAPER_REPORT_NO_SUBMIT", "1"); // 别在测试里真的打开浏览器
        install(true, String::new()); // 调用 install
        set_scene("测试 → 故意卡死"); // 调用 set_scene
        heartbeat(); // 调用 heartbeat
                     // 之后不再打心跳，模拟卡死。需要等过 HANG_AFTER(12s) 且连续 HANG_CONFIRM(3) 轮
                     // 命中，故留足余量。
        std::thread::sleep(Duration::from_secs(24)); // 调用 sleep
        let content = std::fs::read_to_string(log_path()).unwrap_or_default(); // 变量 content
        assert!(content.contains("界面未响应"), "log tail: {content}"); // 语句
        assert!(content.contains("测试 → 故意卡死"), "log tail: {content}"); // 语句
    } // 块结束
} // 块结束
