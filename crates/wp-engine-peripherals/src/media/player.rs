//! 音乐 / 视频媒体库与 mpv 播放控制。
//!
//! 这里刻意不引入新的解码依赖：项目已经为动态壁纸准备了 mpv，播放器和
//! 媒体库都复用它。扫描只在后台线程做文件枚举，UI 线程只消费结果；播放
//! 则通过 mpv 的 JSON IPC 通道发送命令、读取进度，避免卡住 egui 的事件循环。

use std::collections::VecDeque; // 引入模块 std::collections::VecDeque
use std::io::{BufRead, BufReader, Read, Write}; // 引入模块 std::io::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::process::{Child, Command, Stdio}; // 引入模块 std::process::
use std::sync::atomic::{AtomicU64, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{self, Receiver, TryRecvError}; // 引入模块 std::sync::mpsc::
use std::sync::Arc; // 引入模块 std::sync::Arc
use std::time::{Duration, Instant}; // 引入模块 std::time::

/// 一次性载入的媒体文件上限，避免超大音乐目录把内存撑爆。
pub const MEDIA_CAP: usize = 4000; // 定义常量 MEDIA_CAP

const AUDIO_EXT: &[&str] = &[ // 定义常量 AUDIO_EXT
    "mp3", "flac", "wav", "m4a", "aac", "ogg", "opus", "wma", "aiff", "aif", "ape", "wv", "mka", // 执行语句
]; // 执行语句
const VIDEO_EXT: &[&str] = &[ // 定义常量 VIDEO_EXT
    "mp4", "webm", "mkv", "mov", "m4v", "avi", "wmv", "flv", "ts", "mpg", "mpeg", "ogv", "3gp", // 执行语句
]; // 执行语句

static NEXT_ID: AtomicU64 = AtomicU64::new(1); // 定义静态变量 NEXT_ID

pub use wp_domain::contracts::media::{format_time, short_name, Kind, Library, State, Track}; // 引入模块 wp_domain::contracts::media::

fn new_track(path: PathBuf, kind: Kind) -> Track { // 定义函数 new_track
    let title = path // 绑定变量 title
        .file_stem() // 调用方法 file_stem
        .map(|s| s.to_string_lossy().to_string()) // 映射转换值
        .unwrap_or_else(|| path.display().to_string()); // 调用方法 unwrap_or_else
    let folder = path // 绑定变量 folder
        .parent() // 调用方法 parent
        .and_then(|p| p.file_name()) // 映射转换值
        .map(|s| s.to_string_lossy().to_string()) // 映射转换值
        .unwrap_or_else(|| "媒体".to_string()); // 调用方法 unwrap_or_else
    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0); // 绑定变量 bytes
    Track { // 构造或分支 Track
        id: NEXT_ID.fetch_add(1, Ordering::Relaxed), // 字段/参数 id
        path, // 传入或列举 path
        title, // 传入或列举 title
        folder, // 传入或列举 folder
        kind, // 传入或列举 kind
        bytes, // 传入或列举 bytes
    } // 结束代码块
} // 结束代码块

/// 后台扫描。空目录列表时返回空库（页面据此提示「添加文件夹」）。
pub fn scan_async(dirs: Vec<PathBuf>) -> Receiver<Library> { // 定义公开函数 scan_async
    let (tx, rx) = mpsc::channel(); // 解构绑定变量
    std::thread::spawn(move || { // 字段/参数 std
        let _ = tx.send(scan_blocking(dirs, None)); // 绑定变量 _
    }); // 结束代码块
    rx // 执行语句
} // 结束代码块

/// 只扫描指定种类的媒体，音乐 / 视频各自维护目录时互不串库。
pub fn scan_async_kind(dirs: Vec<PathBuf>, kind: Kind) -> Receiver<Library> { // 定义公开函数 scan_async_kind
    let (tx, rx) = mpsc::channel(); // 解构绑定变量
    std::thread::spawn(move || { // 字段/参数 std
        let _ = tx.send(scan_blocking(dirs, Some(kind))); // 绑定变量 _
    }); // 结束代码块
    rx // 执行语句
} // 结束代码块

/// 一次构建两个库：音频只走音乐目录，视频只走视频目录，互不串库。
pub fn scan_libraries_async( // 定义公开函数 scan_libraries_async
    audio_dirs: Vec<PathBuf>, // 字段/参数 audio_dirs
    video_dirs: Vec<PathBuf>, // 字段/参数 video_dirs
) -> Receiver<Library> { // 执行语句
    let (tx, rx) = mpsc::channel(); // 解构绑定变量
    std::thread::spawn(move || { // 字段/参数 std
        let _ = tx.send(scan_libraries_blocking(audio_dirs, video_dirs)); // 绑定变量 _
    }); // 结束代码块
    rx // 执行语句
} // 结束代码块

/// 阻塞版本，供已经在后台线程中的调用方复用。
pub fn scan_blocking(dirs: Vec<PathBuf>, only: Option<Kind>) -> Library { // 定义公开函数 scan_blocking
    let mut lib = Library::default(); // 声明可变变量 lib
    for dir in dirs { // 遍历循环
        if !dir.is_dir() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        lib.scanned_dirs.push(dir.clone()); // 执行语句
        if lib.audio.len() >= MEDIA_CAP && lib.video.len() >= MEDIA_CAP { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        walk(&dir, &mut lib, 0, only); // 调用 walk
    } // 结束代码块
    sort_tracks(&mut lib.audio); // 调用 sort_tracks
    sort_tracks(&mut lib.video); // 调用 sort_tracks
    lib.audio.truncate(MEDIA_CAP); // 执行语句
    lib.video.truncate(MEDIA_CAP); // 执行语句
    lib // 执行语句
} // 结束代码块

pub fn scan_libraries_blocking(audio_dirs: Vec<PathBuf>, video_dirs: Vec<PathBuf>) -> Library { // 定义公开函数 scan_libraries_blocking
    let mut lib = Library::default(); // 声明可变变量 lib
    for dir in audio_dirs { // 遍历循环
        if !dir.is_dir() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        lib.scanned_dirs.push(dir.clone()); // 执行语句
        if lib.audio.len() >= MEDIA_CAP { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        walk(&dir, &mut lib, 0, Some(Kind::Audio)); // 调用 walk
    } // 结束代码块
    for dir in video_dirs { // 遍历循环
        if !dir.is_dir() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        lib.scanned_dirs.push(dir.clone()); // 执行语句
        if lib.video.len() >= MEDIA_CAP { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        walk(&dir, &mut lib, 0, Some(Kind::Video)); // 调用 walk
    } // 结束代码块
    sort_tracks(&mut lib.audio); // 调用 sort_tracks
    sort_tracks(&mut lib.video); // 调用 sort_tracks
    lib.audio.truncate(MEDIA_CAP); // 执行语句
    lib.video.truncate(MEDIA_CAP); // 执行语句
    lib // 执行语句
} // 结束代码块

fn sort_tracks(list: &mut [Track]) { // 定义函数 sort_tracks
    list.sort_by(|a, b| { // 执行语句
        a.folder // 执行语句
            .to_ascii_lowercase() // 调用方法 to_ascii_lowercase
            .cmp(&b.folder.to_ascii_lowercase()) // 调用方法 cmp
            .then_with(|| { // 调用方法 then_with
                a.title // 执行语句
                    .to_ascii_lowercase() // 调用方法 to_ascii_lowercase
                    .cmp(&b.title.to_ascii_lowercase()) // 调用方法 cmp
            }) // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn walk(dir: &Path, lib: &mut Library, depth: usize, only: Option<Kind>) { // 定义函数 walk
    if depth > 24 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let Ok(reader) = std::fs::read_dir(dir) else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块
    for entry in reader.flatten() { // 遍历循环
        if lib.audio.len() >= MEDIA_CAP && lib.video.len() >= MEDIA_CAP { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let path = entry.path(); // 绑定变量 path
        let Ok(meta) = entry.metadata() else { // 绑定变量 Ok
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if meta.is_dir() { // 条件判断
            if is_skip_dir(&path) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            walk(&path, lib, depth + 1, only); // 调用 walk
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if !meta.is_file() || meta.len() < 4_096 { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if let Some(kind) = kind_of(&path) { // 模式匹配条件分支
            if only.is_some_and(|k| k != kind) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            let list = match kind { // 绑定变量 list
                Kind::Audio => &mut lib.audio, // 匹配分支处理
                Kind::Video => &mut lib.video, // 匹配分支处理
            }; // 结束代码块
            if list.len() < MEDIA_CAP { // 条件判断
                list.push(new_track(path, kind)); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn is_skip_dir(path: &Path) -> bool { // 定义函数 is_skip_dir
    let name = path // 绑定变量 name
        .file_name() // 调用方法 file_name
        .map(|s| s.to_string_lossy().to_ascii_lowercase()) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    matches!( // 执行语句
        name.as_str(), // 执行语句
        "windows" // 执行语句
            | "program files" // 执行语句
            | "program files (x86)" // 执行语句
            | "programdata" // 执行语句
            | "$recycle.bin" // 执行语句
            | "system volume information" // 执行语句
            | "node_modules" // 执行语句
            | ".git" // 执行语句
            | "appdata" // 执行语句
            | "windows.old" // 执行语句
            | "recovery" // 执行语句
    ) // 结束代码块
} // 结束代码块

/// 按扩展名识别媒体类型。与 `thumbs::is_video_file` 保持一致，音频额外覆盖常见格式。
pub fn kind_of(path: &Path) -> Option<Kind> { // 定义公开函数 kind_of
    let ext = path // 绑定变量 ext
        .extension() // 调用方法 extension
        .and_then(|s| s.to_str()) // 映射转换值
        .map(|s| s.to_ascii_lowercase())?; // 映射转换值
    if AUDIO_EXT.contains(&ext.as_str()) { // 条件判断
        Some(Kind::Audio) // 构造有值选项
    } else if VIDEO_EXT.contains(&ext.as_str()) { // 否则若满足条件
        Some(Kind::Video) // 构造有值选项
    } else { // 否则分支
        None // 空选项值
    } // 结束代码块
} // 结束代码块

/// mpv 进程与 IPC 客户端。
///
/// 只能用 `Mpv::start` 创建；退出时 `Drop` 会结束子进程，避免常驻后台。
pub struct Mpv { // 定义结构体 Mpv
    child: Child, // 字段/参数 child
    writer: Option<Box<dyn Write + Send>>, // 字段/参数 writer
    events: Option<std::thread::JoinHandle<()>>, // 字段/参数 events
    stop: Arc<std::sync::atomic::AtomicBool>, // 字段/参数 stop
    rx: Receiver<Answer>, // 字段/参数 rx
    pending: VecDeque<i64>, // 字段/参数 pending
    next_id: i64, // 字段/参数 next_id
    pub state: State, // 字段/参数 state
    volume_before_mute: f64, // 字段/参数 volume_before_mute
    clock: PollClock, // 字段/参数 clock
} // 结束代码块

#[derive(Debug)] // 派生常用特征实现
enum Answer { // 定义枚举 Answer
    Ok { // 构造或分支 Ok
        id: i64, // 字段/参数 id
        data: Option<serde_json::Value>, // 字段/参数 data
    }, // 结束代码块
    Err { // 构造或分支 Err
        id: i64, // 字段/参数 id
        error: String, // 字段/参数 error
    }, // 结束代码块
    Event { // 构造或分支 Event
        name: String, // 字段/参数 name
        value: Option<serde_json::Value>, // 字段/参数 value
    }, // 结束代码块
    Eof, // 构造或分支 Eof
} // 结束代码块

impl Mpv { // 实现方法或特征
    /// 启动一个无窗口 mpv 实例并连接 IPC。`video_window` 为 `Some` 时视频会
    /// 渲染进宿主窗口（桌面播放器则传 `None`，由 mpv 自己创建窗口）。
    pub fn start(video: bool) -> Result<Self, String> { // 定义公开函数 start
        Self::start_impl(video, None, 80.0, false) // 执行语句
    } // 结束代码块

    /// 启动专用直播 mpv：直接以 HLS 地址开窗（`idle=no`），因此用户关闭
    /// mpv 窗口或流结束时进程会退出，会话层能可靠收尾。不会把地址写进
    /// 状态或错误文本。
    pub fn start_live( // 定义公开函数 start_live
        stream_url: &str, // 字段/参数 stream_url
        title: &str, // 字段/参数 title
        volume: f64, // 字段/参数 volume
        muted: bool, // 字段/参数 muted
    ) -> Result<Self, String> { // 执行语句
        Self::start_live_embedded(stream_url, title, volume, muted, None) // 执行语句
    } // 结束代码块

    /// 启动可内嵌到桌面窗口（`--wid=<hwnd>`）的直播 mpv。
    pub fn start_live_embedded( // 定义公开函数 start_live_embedded
        stream_url: &str, // 字段/参数 stream_url
        title: &str, // 字段/参数 title
        volume: f64, // 字段/参数 volume
        muted: bool, // 字段/参数 muted
        wid: Option<isize>, // 字段/参数 wid
    ) -> Result<Self, String> { // 执行语句
        Self::start_live_embedded_with_referer(
            stream_url,
            title,
            volume,
            muted,
            wid,
            "https://yangshipin.cn/",
        )
    } // 结束代码块

    /// 启动可内嵌到桌面窗口并指定来源 Referer 的直播 mpv。
    pub fn start_live_embedded_with_referer(
        stream_url: &str,
        title: &str,
        volume: f64,
        muted: bool,
        wid: Option<isize>,
        referer: &str,
    ) -> Result<Self, String> {
        if !safe_live_url(stream_url) { // 条件判断
            return Err("直播地址不是安全的 HTTPS 直播流".to_string()); // 返回结果
        } // 结束代码块
        Self::start_impl(true, Some((stream_url, title, wid, referer)), volume, muted) // 执行语句
    }

    fn start_impl( // 定义函数 start_impl
        video: bool, // 字段/参数 video
        live: Option<(&str, &str, Option<isize>, &str)>, // 字段/参数 live
        initial_volume: f64, // 字段/参数 initial_volume
        initial_muted: bool, // 字段/参数 initial_muted
    ) -> Result<Self, String> { // 执行语句
        let exe = wp_engine_wallpaper::wallpaper::livewall::ensure_mpv()?; // 绑定变量 exe
        let pipe = ipc_name(); // 绑定变量 pipe
        let initial_volume = initial_volume.clamp(0.0, 130.0); // 绑定变量 initial_volume
        let is_live = live.is_some(); // 绑定变量 is_live
        let mut cmd = Command::new(&exe); // 声明可变变量 cmd
        cmd.arg("--no-config") // 执行语句
            .arg("--no-terminal") // 调用方法 arg
            .arg("--keep-open=no") // 调用方法 arg
            .arg(format!("--input-ipc-server={pipe}")) // 调用方法 arg
            .arg(format!("--volume={initial_volume:.0}")) // 调用方法 arg
            .arg("--hwdec=auto-safe") // 调用方法 arg
            .stdin(Stdio::null()) // 调用方法 stdin
            .stdout(Stdio::null()) // 调用方法 stdout
            .stderr(Stdio::null()); // 调用方法 stderr
        if initial_muted { // 条件判断
            cmd.arg("--mute=yes"); // 执行语句
        } // 结束代码块
        if let Some(log) = std::env::var_os("WP_MPV_LOG") { // 模式匹配条件分支
            cmd.arg(format!( // 执行语句
                "--log-file={}", // 执行语句
                std::path::PathBuf::from(log).display() // 字段/参数 std
            )); // 执行语句
        } // 结束代码块
        if let Some((_, title, wid, referer)) = live { // 模式匹配条件分支
            let referer = if referer.trim().is_empty() {
                "https://yangshipin.cn/"
            } else {
                referer.trim()
            };
            let origin = referer.trim_end_matches('/');
            let header_fields = if referer == "https://yangshipin.cn/" {
                format!(
                    "--http-header-fields=Referer: {referer}\r\n\
                     User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                     AppleWebKit/537.36 (KHTML, like Gecko) \
                     Chrome/131.0.0.0 Safari/537.36"
                )
            } else {
                format!(
                    "--http-header-fields=Referer: {referer}\r\n\
                     Origin: {origin}\r\n\
                     User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                     AppleWebKit/537.36 (KHTML, like Gecko) \
                     Chrome/131.0.0.0 Safari/537.36"
                )
            };
            cmd.arg("--idle=no") // 执行语句
                .arg("--cache=yes") // 调用方法 arg
                .arg("--demuxer-max-bytes=128MiB") // 调用方法 arg
                .arg("--network-timeout=15") // 调用方法 arg
                .arg(format!("--title={title}")) // 调用方法 arg
                .arg(header_fields); // 执行语句
            if let Some(hwnd) = wid.filter(|h| *h != 0) { // 模式匹配条件分支
                cmd.arg(format!("--wid={hwnd}")) // 调用方法 arg
                    .arg("--osc=no") // 调用方法 arg
                    .arg("--osd-bar=no") // 调用方法 arg
                    .arg("--border=no") // 调用方法 arg
                    .arg("--auto-window-resize=no") // 调用方法 arg
                    .arg("--keepaspect=yes"); // 调用方法 arg
            } // 结束代码块
        } else { // 否则分支
            cmd.arg("--idle=yes") // 执行语句
                .arg("--title=Wallpaper Studio · 媒体播放器"); // 调用方法 arg
        } // 结束代码块
        if !video { // 条件判断
            cmd.arg("--force-window=no").arg("--audio-display=no"); // 执行语句
        } else { // 否则分支
            cmd.arg("--force-window=yes"); // 执行语句
        } // 结束代码块
        if let Some((stream_url, _, _, _)) = live { // 模式匹配条件分支
            cmd.arg(stream_url); // 执行语句
        } // 结束代码块
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
            const CREATE_NO_WINDOW: u32 = 0x0800_0000; // 定义常量 CREATE_NO_WINDOW
            cmd.creation_flags(CREATE_NO_WINDOW); // 执行语句
        } // 结束代码块
        let mut child = cmd.spawn().map_err(|e| format!("启动 mpv 失败：{e}"))?; // 声明可变变量 child
        let mut pair = None; // 声明可变变量 pair
        // Windows 命名管道需要 mpv 先创建；Unix socket 同理，轮询几百毫秒即可。
        let deadline = Instant::now() + Duration::from_secs(5); // 绑定变量 deadline
        while Instant::now() < deadline { // 条件循环
            if let Some(p) = connect(&pipe) { // 模式匹配条件分支
                pair = Some(p); // 赋值 pair
                break; // 跳出循环
            } // 结束代码块
            if let Ok(Some(status)) = child.try_wait() { // 模式匹配条件分支
                return Err(format!("mpv 启动后立即退出（{status}）")); // 返回结果
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(40)); // 字段/参数 std
        } // 结束代码块
        let Some((writer, stream)) = pair else { // 绑定变量 Some
            let _ = child.kill(); // 绑定变量 _
            let _ = child.wait(); // 绑定变量 _
            return Err("无法连接 mpv IPC（播放器初始化超时）".to_string()); // 返回结果
        }; // 结束代码块
        // 命名管道客户端在 Rust 的 `File` 写入上可能阻塞；给写端加超时包装，
        // 保证任何异常都不会把 UI 线程卡死。
        let writer: IpcWriter = Box::new(TimeoutWriter::new(writer)); // 绑定变量 writer
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false)); // 绑定变量 stop
        let mut mpv = Self { // 声明可变变量 mpv
            child, // 传入或列举 child
            writer: Some(writer), // 字段/参数 writer
            events: None, // 字段/参数 events
            stop, // 传入或列举 stop
            rx, // 传入或列举 rx
            pending: VecDeque::new(), // 字段/参数 pending
            next_id: 1, // 字段/参数 next_id
            state: State { // 字段/参数 state
                active: true, // 字段/参数 active
                title: live.map(|(_, title, _, _)| title.to_string()).unwrap_or_default(), // 字段/参数 title
                volume: initial_volume, // 字段/参数 volume
                muted: initial_muted, // 字段/参数 muted
                ..State::default() // 链式调用
            }, // 结束代码块
            volume_before_mute: if initial_volume > 0.0 { // 字段/参数 volume_before_mute
                initial_volume // 执行语句
            } else { // 否则分支
                80.0 // 执行语句
            }, // 结束代码块
            clock: PollClock::default(), // 字段/参数 clock
        }; // 结束代码块
        // 先启动读线程，再发命令：mpv 启动时会先写一批事件，读端必须已在消费。
        let stop_thread = Arc::clone(&mpv.stop); // 绑定变量 stop_thread
        let events = std::thread::spawn(move || { // 绑定变量 events
            let mut reader = stream; // 声明可变变量 reader
            let mut line = String::new(); // 声明可变变量 line
            loop { // 持续循环
                if stop_thread.load(Ordering::Relaxed) { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
                line.clear(); // 执行语句
                let Ok(n) = std::io::BufRead::read_line(&mut reader, &mut line) else { // 绑定变量 Ok
                    break; // 跳出循环
                }; // 结束代码块
                if n == 0 { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
                if let Some(ans) = parse_answer(line.trim_end()) { // 模式匹配条件分支
                    if tx.send(ans).is_err() { // 条件判断
                        break; // 跳出循环
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            let _ = tx.send(Answer::Eof); // 绑定变量 _
        }); // 结束代码块
        mpv.events = Some(events); // 赋值 mpv.events
        let _ = mpv.command(&["set_property", "pause", "no"]); // 绑定变量 _
        let _ = mpv.observe(!is_live); // 绑定变量 _
        if is_live { // 条件判断
            let embedded = live.is_some_and(|(_, _, wid, _)| wid.is_some_and(|h| h != 0));
            if !embedded {
                let _ = mpv.command(&["keybind", "ESC", "quit"]); // 绑定变量 _
            }
            let _ = mpv.command(&["keybind", "Ctrl+q", "quit"]); // 绑定变量 _
        } // 结束代码块
        Ok(mpv) // 返回成功结果
    } // 结束代码块

    /// 子进程 PID，供诊断 / 测试确认独立播放器窗口归属。
    pub fn pid(&self) -> u32 { // 定义公开函数 pid
        self.child.id() // 执行语句
    } // 结束代码块

    pub fn play(&mut self, path: &Path) -> Result<(), String> { // 定义公开函数 play
        if !path.is_file() { // 条件判断
            return Err(format!("文件不存在：{}", path.display())); // 返回结果
        } // 结束代码块
        self.command(&["loadfile", &path.to_string_lossy(), "replace"])?; // 调用 command
        self.state.path = Some(path.to_path_buf()); // 赋值 self.state.path
        self.state.online = false; // 赋值 self.state.online
        self.state.source.clear(); // 执行语句
        self.state.active = true; // 赋值 self.state.active
        self.state.title = path // 赋值 self.state.title
            .file_stem() // 调用方法 file_stem
            .map(|s| s.to_string_lossy().to_string()) // 映射转换值
            .unwrap_or_else(|| path.display().to_string()); // 调用方法 unwrap_or_else
        self.state.time = 0.0; // 赋值 self.state.time
        self.state.duration = 0.0; // 赋值 self.state.duration
        self.state.paused = false; // 赋值 self.state.paused
        self.state.ended = false; // 赋值 self.state.ended
        self.state.error = None; // 赋值 self.state.error
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 播放网络音频（音乐库歌曲）。播放地址由调用方在播放前即时解析。
    pub fn play_url(&mut self, url: &str, title: &str, source: &str) -> Result<(), String> { // 定义公开函数 play_url
        if !(url.starts_with("https://") || url.starts_with("http://")) { // 条件判断
            return Err("播放地址不是有效的网络音频".to_string()); // 返回结果
        } // 结束代码块
        self.command(&["loadfile", url, "replace"])?; // 调用 command
        self.state.path = None; // 赋值 self.state.path
        self.state.online = true; // 赋值 self.state.online
        self.state.source = source.to_string(); // 赋值 self.state.source
        self.state.title = title.to_string(); // 赋值 self.state.title
        self.state.active = true; // 赋值 self.state.active
        self.state.time = 0.0; // 赋值 self.state.time
        self.state.duration = 0.0; // 赋值 self.state.duration
        self.state.paused = false; // 赋值 self.state.paused
        self.state.ended = false; // 赋值 self.state.ended
        self.state.error = None; // 赋值 self.state.error
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 设置当前媒体来源（本地音乐 / 本地视频）。
    pub fn set_source(&mut self, source: &str) { // 定义公开函数 set_source
        self.state.source = source.to_string(); // 赋值 self.state.source
    } // 结束代码块

    pub fn toggle_pause(&mut self) -> Result<(), String> { // 定义公开函数 toggle_pause
        let pause = !self.state.paused; // 绑定变量 pause
        self.command(&["set_property", "pause", if pause { "yes" } else { "no" }])?; // 调用 command
        self.state.paused = pause; // 赋值 self.state.paused
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn set_paused(&mut self, paused: bool) -> Result<(), String> { // 定义公开函数 set_paused
        self.command(&["set_property", "pause", if paused { "yes" } else { "no" }])?; // 调用 command
        self.state.paused = paused; // 赋值 self.state.paused
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn seek(&mut self, seconds: f64) -> Result<(), String> { // 定义公开函数 seek
        let t = seconds.max(0.0); // 绑定变量 t
        self.command(&["seek", &format!("{t:.3}"), "absolute"])?; // 调用 command
        self.state.time = t; // 赋值 self.state.time
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn set_volume(&mut self, volume: f64) -> Result<(), String> { // 定义公开函数 set_volume
        let v = volume.clamp(0.0, 130.0); // 绑定变量 v
        self.command(&["set_property", "volume", &format!("{v:.0}")])?; // 调用 command
        self.state.volume = v; // 赋值 self.state.volume
        if v > 0.0 { // 条件判断
            self.volume_before_mute = v; // 赋值 self.volume_before_mute
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn toggle_mute(&mut self) -> Result<(), String> { // 定义公开函数 toggle_mute
        let muted = !self.state.muted; // 绑定变量 muted
        self.set_muted(muted) // 调用 set_muted
    } // 结束代码块

    pub fn set_muted(&mut self, muted: bool) -> Result<(), String> { // 定义公开函数 set_muted
        self.command(&["set_property", "mute", if muted { "yes" } else { "no" }])?; // 调用 command
        self.state.muted = muted; // 赋值 self.state.muted
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn stop(&mut self) -> Result<(), String> { // 定义公开函数 stop
        self.command(&["stop"])?; // 调用 command
        self.state.paused = false; // 赋值 self.state.paused
        self.state.active = false; // 赋值 self.state.active
        self.state.ended = false; // 赋值 self.state.ended
        self.state.time = 0.0; // 赋值 self.state.time
        self.state.duration = 0.0; // 赋值 self.state.duration
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 视频窗口的放大 / 全屏由 mpv 自己处理，UI 只发命令。
    pub fn toggle_fullscreen(&mut self) -> Result<(), String> { // 定义公开函数 toggle_fullscreen
        self.command(&["cycle", "fullscreen"])?; // 调用 command
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn set_fullscreen(&mut self, fullscreen: bool) -> Result<(), String> { // 定义公开函数 set_fullscreen
        self.command(&[ // 调用 command
            "set_property", // 执行语句
            "fullscreen", // 执行语句
            if fullscreen { "yes" } else { "no" }, // 条件判断
        ])?; // 错误向上传播
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 非阻塞读取 IPC 回复并更新状态。每帧调用一次即可。
    pub fn poll(&mut self) { // 定义公开函数 poll
        loop { // 持续循环
            match self.rx.try_recv() { // 模式匹配分支
                Ok(Answer::Ok { id, data }) => { // 返回成功结果
                    if self.pending.front() == Some(&id) { // 条件判断
                        self.pending.pop_front(); // 执行语句
                    } // 结束代码块
                    if let Some(v) = data { // 模式匹配条件分支
                        apply_data(&mut self.state, &v); // 调用 apply_data
                    } // 结束代码块
                } // 结束代码块
                Ok(Answer::Err { id, error }) => { // 返回成功结果
                    if self.pending.front() == Some(&id) { // 条件判断
                        self.pending.pop_front(); // 执行语句
                    } // 结束代码块
                    self.state.error = Some(error); // 赋值 self.state.error
                } // 结束代码块
                Ok(Answer::Event { name, value }) => { // 返回成功结果
                    if let Some(v) = value { // 模式匹配条件分支
                        apply_event(&mut self.state, &name, &v); // 调用 apply_event
                    } // 结束代码块
                } // 结束代码块
                Ok(Answer::Eof) | Err(TryRecvError::Disconnected) => { // 返回成功结果
                    self.state.active = false; // 赋值 self.state.active
                    self.state.paused = false; // 赋值 self.state.paused
                    break; // 跳出循环
                } // 结束代码块
                Err(TryRecvError::Empty) => break, // 返回错误结果
            } // 结束代码块
        } // 结束代码块
        // 文件真正加载出 duration 之前查询会被 mpv 回成 property unavailable，
        // 不要把它当成播放错误显示在 UI 上。
        if self.state.active // 条件判断
            && self.state.duration > 0.0 // 执行语句
            && self.clock.due(Duration::from_millis(350)) // 执行语句
        { // 开始代码块
            let _ = self.command(&["get_property", "time-pos"]); // 绑定变量 _
        } // 结束代码块
        if self.state.duration > 0.0 { // 条件判断
            // 让进度条在没有事件时也平滑推进；真实值仍以 mpv 的 time-pos 为准。
            self.state.time = self.state.time.min(self.state.duration); // 赋值 self.state.time
        } // 结束代码块
    } // 结束代码块

    pub fn is_running(&mut self) -> bool { // 定义公开函数 is_running
        match self.child.try_wait() { // 模式匹配分支
            Ok(None) => true, // 返回成功结果
            Ok(Some(_)) => { // 返回成功结果
                self.state.active = false; // 赋值 self.state.active
                false // 布尔常量值
            } // 结束代码块
            Err(_) => false, // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    pub fn process_id(&self) -> Option<u32> { // 定义公开函数 process_id
        Some(self.child.id()) // 构造有值选项
    } // 结束代码块

    /// 有界关闭：不向可能已卡死的管道写命令，直接终止子进程并限时回收。
    fn shutdown(&mut self) { // 定义函数 shutdown
        self.stop.store(true, Ordering::Relaxed); // 执行语句
        self.writer = None; // 赋值 self.writer
        let _ = self.child.kill(); // 绑定变量 _
        let deadline = Instant::now() + Duration::from_secs(2); // 绑定变量 deadline
        while Instant::now() < deadline { // 条件循环
            match self.child.try_wait() { // 模式匹配分支
                Ok(Some(_)) | Err(_) => break, // 返回成功结果
                Ok(None) => std::thread::sleep(Duration::from_millis(25)), // 返回成功结果
            } // 结束代码块
        } // 结束代码块
        if let Some(t) = self.events.take() { // 模式匹配条件分支
            // 读线程可能仍阻塞在命名管道上：用短轮询代替无界 join。
            let deadline = Instant::now() + Duration::from_millis(250); // 绑定变量 deadline
            while !t.is_finished() && Instant::now() < deadline { // 条件循环
                std::thread::sleep(Duration::from_millis(10)); // 字段/参数 std
            } // 结束代码块
            if t.is_finished() { // 条件判断
                let _ = t.join(); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 自然播放结束只触发一次（由 UI 决定是否切下一首）。
    pub fn take_ended(&mut self) -> bool { // 定义公开函数 take_ended
        if self.state.ended { // 条件判断
            self.state.ended = false; // 赋值 self.state.ended
            true // 布尔常量值
        } else { // 否则分支
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块

    fn command(&mut self, args: &[&str]) -> Result<(), String> { // 定义函数 command
        let args = args // 绑定变量 args
            .iter() // 调用方法 iter
            .map(|a| serde_json::Value::String((*a).to_string())) // 映射转换值
            .collect::<Vec<_>>(); // 收集为集合
        self.command_json(&args) // 调用 command_json
    } // 结束代码块

    fn command_json(&mut self, args: &[serde_json::Value]) -> Result<(), String> { // 定义函数 command_json
        let Some(w) = self.writer.as_mut() else { // 绑定变量 Some
            return Err("播放器 IPC 已关闭".to_string()); // 返回结果
        }; // 结束代码块
        let mut line = format!("{{\"command\":["); // 声明可变变量 line
        for (i, a) in args.iter().enumerate() { // 遍历循环
            if i > 0 { // 条件判断
                line.push(','); // 执行语句
            } // 结束代码块
            line.push_str(&serde_json::to_string(a).map_err(|e| e.to_string())?); // 执行语句
        } // 结束代码块
        line.push_str(&format!("],\"request_id\":{}}}", self.next_id)); // 执行语句
        line.push('\n'); // 执行语句
        w.write_all(line.as_bytes()) // 执行语句
            .and_then(|_| w.flush()) // 映射转换值
            .map_err(|e| format!("向 mpv 发送命令失败：{e}"))?; // 错误处理与转换
        self.pending.push_back(self.next_id); // 执行语句
        self.next_id += 1; // 执行语句
        Ok(()) // 返回成功结果
    } // 结束代码块

    fn observe(&mut self, include_path: bool) -> Result<(), String> { // 定义函数 observe
        let mut properties = vec![ // 声明可变变量 properties
            "time-pos", // 执行语句
            "duration", // 执行语句
            "pause", // 执行语句
            "volume", // 执行语句
            "mute", // 执行语句
            "media-title", // 执行语句
            "idle-active", // 执行语句
        ]; // 执行语句
        if include_path { // 条件判断
            properties.insert(properties.len() - 1, "path"); // 执行语句
        } // 结束代码块
        for (index, prop) in properties.into_iter().enumerate() { // 遍历循环
            self.command_json(&[ // 调用 command_json
                serde_json::Value::String("observe_property".to_string()), // 字段/参数 serde_json
                serde_json::Value::from(index as i64 + 1), // 字段/参数 serde_json
                serde_json::Value::String(prop.to_string()), // 字段/参数 serde_json
            ])?; // 错误向上传播
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

impl Drop for Mpv { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.shutdown(); // 调用 shutdown
    } // 结束代码块
} // 结束代码块

fn apply_data(state: &mut State, v: &serde_json::Value) { // 定义函数 apply_data
    let Some(obj) = v.as_object() else { // 绑定变量 Some
        return; // 返回结果
    }; // 结束代码块
    for (key, val) in obj { // 遍历循环
        apply_property(state, key, val); // 调用 apply_property
    } // 结束代码块
} // 结束代码块

fn apply_event(state: &mut State, name: &str, v: &serde_json::Value) { // 定义函数 apply_event
    let Some(obj) = v.as_object() else { // 绑定变量 Some
        return; // 返回结果
    }; // 结束代码块
    let prop = obj.get("name").and_then(|n| n.as_str()).unwrap_or(name); // 绑定变量 prop
    if let Some(val) = obj.get("data") { // 模式匹配条件分支
        apply_property(state, prop, val); // 调用 apply_property
    } // 结束代码块
    if name == "end-file" { // 条件判断
        state.active = false; // 赋值 state.active
        let reason = obj // 绑定变量 reason
            .get("reason") // 调用方法 get
            .and_then(|r| r.as_str()) // 映射转换值
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        // 用户关闭播放器窗口或主动停止时会收到 `quit` / `stop`；只有流真正
        // 结束或解码失败才应触发“已结束 / 切下一首 / 官方回退”逻辑。
        state.ended = matches!(reason, "eof" | "error" | "redirect"); // 赋值 state.ended
    } // 结束代码块
    if name == "idle" { // 条件判断
        state.active = false; // 赋值 state.active
        state.time = 0.0; // 赋值 state.time
    } // 结束代码块
} // 结束代码块

fn apply_property(state: &mut State, key: &str, val: &serde_json::Value) { // 定义函数 apply_property
    match key { // 模式匹配分支
        "time-pos" => { // 匹配分支处理
            if let Some(t) = val.as_f64() { // 模式匹配条件分支
                state.time = t.max(0.0); // 赋值 state.time
            } // 结束代码块
        } // 结束代码块
        "duration" => { // 匹配分支处理
            if let Some(d) = val.as_f64() { // 模式匹配条件分支
                state.duration = d.max(0.0); // 赋值 state.duration
            } // 结束代码块
        } // 结束代码块
        "pause" => { // 匹配分支处理
            state.paused = val.as_bool().unwrap_or(false); // 赋值 state.paused
        } // 结束代码块
        "volume" => { // 匹配分支处理
            if let Some(v) = val.as_f64() { // 模式匹配条件分支
                state.volume = v; // 赋值 state.volume
            } // 结束代码块
        } // 结束代码块
        "mute" => { // 匹配分支处理
            state.muted = val.as_bool().unwrap_or(false); // 赋值 state.muted
        } // 结束代码块
        "media-title" => { // 匹配分支处理
            if let Some(t) = val.as_str() { // 模式匹配条件分支
                // 网络音频的 media-title 是签名 URL 的文件名片段，不能当歌名；
                // 标题始终保留音乐库传入的「歌曲名 · 歌手」。
                if !state.online { // 条件判断
                    state.title = t.to_string(); // 赋值 state.title
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        "path" => { // 匹配分支处理
            if let Some(p) = val.as_str() { // 模式匹配条件分支
                if !p.is_empty() { // 条件判断
                    if p.starts_with("http://") || p.starts_with("https://") { // 条件判断
                        // 网络流不写入本地路径，避免播放器页把它当成文件显示。
                        state.online = true; // 赋值 state.online
                    } else { // 否则分支
                        state.path = Some(PathBuf::from(p)); // 赋值 state.path
                        state.online = false; // 赋值 state.online
                    } // 结束代码块
                    state.active = true; // 赋值 state.active
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        "idle-active" => { // 匹配分支处理
            if val.as_bool().unwrap_or(false) { // 条件判断
                state.active = false; // 赋值 state.active
            } // 结束代码块
        } // 结束代码块
        _ => {} // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn parse_answer(line: &str) -> Option<Answer> { // 定义函数 parse_answer
    let v: serde_json::Value = serde_json::from_str(line).ok()?; // 绑定变量 v
    if let Some(event) = v.get("event").and_then(|e| e.as_str()) { // 模式匹配条件分支
        return Some(Answer::Event { // 返回结果
            name: event.to_string(), // 字段/参数 name
            value: Some(v), // 字段/参数 value
        }); // 结束代码块
    } // 结束代码块
    let id = v.get("request_id").and_then(|i| { // 绑定变量 id
        i.as_i64() // 执行语句
            .or_else(|| i.as_u64().map(|n| n as i64)) // 调用方法 or_else
            .or_else(|| i.as_str().and_then(|s| s.parse::<i64>().ok())) // 调用方法 or_else
    })?; // 错误向上传播
    if v.get("error").and_then(|e| e.as_str()).unwrap_or("success") != "success" { // 条件判断
        return Some(Answer::Err { // 返回结果
            id, // 传入或列举 id
            error: v // 字段/参数 error
                .get("error") // 调用方法 get
                .and_then(|e| e.as_str()) // 映射转换值
                .unwrap_or("mpv 返回错误") // 调用方法 unwrap_or
                .to_string(), // 类型/字符串转换
        }); // 结束代码块
    } // 结束代码块
    Some(Answer::Ok { // 构造有值选项
        id, // 传入或列举 id
        data: v.get("data").cloned(), // 字段/参数 data
    }) // 结束代码块
} // 结束代码块

type IpcWriter = Box<dyn Write + Send>; // 定义类型别名 IpcWriter
type IpcReader = Box<dyn BufRead + Send>; // 定义类型别名 IpcReader
type IpcPair = (IpcWriter, IpcReader); // 定义类型别名 IpcPair

/// Windows 命名管道的同步读写会按「文件对象」串行化：读线程一旦阻塞在
/// `ReadFile`，同一连接上的 `WriteFile` 也会被卡住。读取前先用
/// `PeekNamedPipe` 确认有数据，保证任何时候都不会留下挂起的同步读。
#[cfg(windows)] // 条件编译属性
struct PipeReader { // 定义结构体 PipeReader
    file: std::fs::File, // 字段/参数 file
} // 结束代码块

#[cfg(windows)] // 条件编译属性
impl Read for PipeReader { // 实现方法或特征
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> { // 定义函数 read
        loop { // 持续循环
            match peek_available(&self.file) { // 模式匹配分支
                Some(0) => std::thread::sleep(Duration::from_millis(2)), // 构造有值选项
                Some(_) => return self.file.read(buf), // 构造有值选项
                None => return Ok(0), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn peek_available(file: &std::fs::File) -> Option<u32> { // 定义函数 peek_available
    use std::os::windows::io::AsRawHandle; // 引入模块 std::os::windows::io::AsRawHandle
    use windows_sys::Win32::System::Pipes::PeekNamedPipe; // 引入模块 windows_sys::Win32::System::Pipes::Pe...
    let mut available = 0u32; // 声明可变变量 available
    let ok = unsafe { // 绑定变量 ok
        PeekNamedPipe( // 调用 PeekNamedPipe
            file.as_raw_handle() as _, // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            0, // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            &mut available, // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
        ) // 结束代码块
    }; // 结束代码块
    (ok != 0).then_some(available) // 执行语句
} // 结束代码块

/// 写端包装：实际写入放到独立线程，调用方最多等一小段时间。
/// Windows 命名管道在不可写时会阻塞 `write_all`，这里保证播放器 API 不会挂住 UI。
struct TimeoutWriter { // 定义结构体 TimeoutWriter
    tx: mpsc::Sender<Vec<u8>>, // 字段/参数 tx
    handle: Option<std::thread::JoinHandle<()>>, // 字段/参数 handle
} // 结束代码块

impl TimeoutWriter { // 实现方法或特征
    fn new(mut inner: IpcWriter) -> Self { // 定义函数 new
        let (tx, rx) = mpsc::channel::<Vec<u8>>(); // 解构绑定变量
        let handle = std::thread::spawn(move || { // 绑定变量 handle
            while let Ok(bytes) = rx.recv() { // 模式匹配循环
                if inner.write_all(&bytes).and_then(|_| inner.flush()).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
        Self { // 构造或分支 Self
            tx, // 传入或列举 tx
            handle: Some(handle), // 字段/参数 handle
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl Write for TimeoutWriter { // 实现方法或特征
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> { // 定义函数 write
        self.tx // 执行语句
            .send(buf.to_vec()) // 调用方法 send
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::BrokenPipe, "IPC 写线程已退出"))?; // 错误处理与转换
        Ok(buf.len()) // 返回成功结果
    } // 结束代码块

    fn flush(&mut self) -> std::io::Result<()> { // 定义函数 flush
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

impl Drop for TimeoutWriter { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        let (tx, _) = mpsc::channel(); // 解构绑定变量
        let _ = std::mem::replace(&mut self.tx, tx); // 绑定变量 _
        if let Some(h) = self.handle.take() { // 模式匹配条件分支
            let deadline = Instant::now() + Duration::from_millis(200); // 绑定变量 deadline
            while !h.is_finished() && Instant::now() < deadline { // 条件循环
                std::thread::sleep(Duration::from_millis(5)); // 字段/参数 std
            } // 结束代码块
            if h.is_finished() { // 条件判断
                let _ = h.join(); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn ipc_name() -> String { // 定义函数 ipc_name
    format!( // 格式化字符串
        r"\\.\pipe\wallpaper-rs-{}-{}", // 执行语句
        std::process::id(), // 字段/参数 std
        NEXT_ID.fetch_add(1, Ordering::Relaxed) // 执行语句
    ) // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn ipc_name() -> String { // 定义函数 ipc_name
    std::env::temp_dir() // 字段/参数 std
        .join(format!( // 调用方法 join
            "wallpaper-rs-{}-{}.sock", // 执行语句
            std::process::id(), // 字段/参数 std
            NEXT_ID.fetch_add(1, Ordering::Relaxed) // 执行语句
        )) // 执行语句
        .to_string_lossy() // 调用方法 to_string_lossy
        .to_string() // 类型/字符串转换
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn connect(name: &str) -> Option<IpcPair> { // 定义函数 connect
    let file = std::fs::OpenOptions::new() // 绑定变量 file
        .read(true) // 调用方法 read
        .write(true) // 调用方法 write
        .open(name) // 调用方法 open
        .ok()?; // 调用方法 ok
    let reader = file.try_clone().ok()?; // 绑定变量 reader
    Some(( // 构造有值选项
        Box::new(file), // 执行语句
        Box::new(BufReader::new(PipeReader { file: reader })) as IpcReader, // 执行语句
    )) // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn connect(name: &str) -> Option<IpcPair> { // 定义函数 connect
    use std::os::unix::net::UnixStream; // 引入模块 std::os::unix::net::UnixStream
    let stream = UnixStream::connect(name).ok()?; // 绑定变量 stream
    let read = stream.try_clone().ok()?; // 绑定变量 read
    Some(( // 构造有值选项
        Box::new(stream), // 执行语句
        Box::new(BufReader::new(read)) as IpcReader, // 执行语句
    )) // 执行语句
} // 结束代码块

/// 获取当前系统时间点，供页面显示「正在播放」脉冲等轻动画。
pub fn now_tick() -> u64 { // 定义公开函数 now_tick
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); // 定义静态变量 START
    let start = START.get_or_init(Instant::now); // 绑定变量 start
    start.elapsed().as_millis() as u64 // 执行语句
} // 结束代码块

/// 把磁盘路径显示成短名，避免页面被长路径撑破。
/// 扫描时跳过不可读目录的共享状态（供 UI 显示「已扫描 N 个目录」）。
pub use wp_domain::contracts::media::dirs_label; // 引入模块 wp_domain::contracts::media::dirs_label

/// 按扩展名推断媒体类型，供外部（如拖放）复用。
pub fn kind_from_path(path: &Path) -> Option<Kind> { // 定义公开函数 kind_from_path
    kind_of(path) // 调用 kind_of
} // 结束代码块

/// 给播放器页面提供「播放列表内下一首」的纯函数，便于测试。
pub fn next_index(len: usize, current: Option<usize>, step: isize, repeat: bool) -> Option<usize> { // 定义公开函数 next_index
    if len == 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let Some(current) = current else { // 绑定变量 Some
        return Some(if step < 0 { len - 1 } else { 0 }); // 返回结果
    }; // 结束代码块
    let cur = current as isize; // 绑定变量 cur
    let mut next = cur + step; // 声明可变变量 next
    if next < 0 || next >= len as isize { // 条件判断
        if !repeat { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        next = next.rem_euclid(len as isize); // 赋值 next
    } // 结束代码块
    Some(next as usize) // 构造有值选项
} // 结束代码块

/// UI 侧只需要知道「当前是哪个实例」时用的轻量 ID。
pub fn fresh_id() -> u64 { // 定义公开函数 fresh_id
    NEXT_ID.fetch_add(1, Ordering::Relaxed) // 执行语句
} // 结束代码块

/// 供测试 / 诊断：mpv 是否可用。
pub fn available() -> bool { // 定义公开函数 available
    wp_engine_wallpaper::wallpaper::livewall::mpv_available() // 字段/参数 wp_engine_wallpaper
} // 结束代码块

/// 直播只接受 HTTPS 的 HLS 清单。上游桥允许 HTTP 以便兼容旧接口，但真正
/// 交给 mpv 前必须再收紧一次；这里只返回布尔值，不把地址带进错误文本。
fn safe_live_url(url: &str) -> bool { // 定义函数 safe_live_url
    let without_fragment = url.split('#').next().unwrap_or_default(); // 绑定变量 without_fragment
    let path = without_fragment // 绑定变量 path
        .split('?') // 调用方法 split
        .next() // 调用方法 next
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_ascii_lowercase(); // 调用方法 to_ascii_lowercase
    url.starts_with("https://") && (path.ends_with(".m3u8") || path.ends_with(".flv")) // 执行语句
} // 结束代码块

/// 媒体进度更新的节流器：避免每帧都向 mpv 发查询。
pub struct PollClock { // 定义结构体 PollClock
    last: Instant, // 字段/参数 last
} // 结束代码块

impl Default for PollClock { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            last: Instant::now() - Duration::from_secs(5), // 字段/参数 last
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl PollClock { // 实现方法或特征
    pub fn due(&mut self, every: Duration) -> bool { // 定义公开函数 due
        if self.last.elapsed() >= every { // 条件判断
            self.last = Instant::now(); // 赋值 self.last
            true // 布尔常量值
        } else { // 否则分支
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一个极简的共享游标：页面切换时记住上次选中的媒体。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct Selection { // 定义结构体 Selection
    pub audio: Option<u64>, // 字段/参数 audio
    pub video: Option<u64>, // 字段/参数 video
} // 结束代码块

impl Selection { // 实现方法或特征
    pub fn get(&self, kind: Kind) -> Option<u64> { // 定义公开函数 get
        match kind { // 模式匹配分支
            Kind::Audio => self.audio, // 匹配分支处理
            Kind::Video => self.video, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn set(&mut self, kind: Kind, id: Option<u64>) { // 定义公开函数 set
        match kind { // 模式匹配分支
            Kind::Audio => self.audio = id, // 匹配分支处理
            Kind::Video => self.video = id, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn media_kinds_by_extension() { // 定义函数 media_kinds_by_extension
        assert_eq!(kind_of(Path::new("a.MP3")), Some(Kind::Audio)); // 断言校验结果
        assert_eq!(kind_of(Path::new("a.flac")), Some(Kind::Audio)); // 断言校验结果
        assert_eq!(kind_of(Path::new("a.MP4")), Some(Kind::Video)); // 断言校验结果
        assert_eq!(kind_of(Path::new("a.mkv")), Some(Kind::Video)); // 断言校验结果
        assert_eq!(kind_of(Path::new("a.txt")), None); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn live_stream_requires_https_hls() { // 定义函数 live_stream_requires_https_hls
        assert!(safe_live_url( // 断言校验结果
            "https://live.example.cctv.cn/path/channel.m3u8?token=secret" // 执行语句
        )); // 执行语句
        assert!(safe_live_url( // 断言校验结果
            "https://live.example.cctv.cn/path/channel.M3U8" // 执行语句
        )); // 执行语句
        assert!(!safe_live_url( // 断言校验结果
            "http://live.example.cctv.cn/path/channel.m3u8" // 执行语句
        )); // 执行语句
        assert!(!safe_live_url( // 断言校验结果
            "https://live.example.cctv.cn/path/channel.mp4" // 执行语句
        )); // 执行语句
        assert!(!safe_live_url("file:///tmp/channel.m3u8")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn closing_player_is_not_treated_as_stream_end() { // 定义函数 closing_player_is_not_treated_as_stream_end
        let mut state = State::default(); // 声明可变变量 state
        let event = serde_json::json!({"event": "end-file", "reason": "quit"}); // 绑定变量 event
        apply_event(&mut state, "end-file", &event); // 调用 apply_event
        assert!(!state.active); // 断言校验结果
        assert!(!state.ended); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn natural_eof_still_counts_as_stream_end() { // 定义函数 natural_eof_still_counts_as_stream_end
        let mut state = State::default(); // 声明可变变量 state
        let event = serde_json::json!({"event": "end-file", "reason": "eof"}); // 绑定变量 event
        apply_event(&mut state, "end-file", &event); // 调用 apply_event
        assert!(!state.active); // 断言校验结果
        assert!(state.ended); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn progress_is_bounded() { // 定义函数 progress_is_bounded
        let s = State { // 绑定变量 s
            time: 12.0, // 字段/参数 time
            duration: 60.0, // 字段/参数 duration
            ..State::default() // 链式调用
        }; // 结束代码块
        assert!((s.progress() - 0.2).abs() < 1e-6); // 断言校验结果
        let s = State { // 绑定变量 s
            time: 90.0, // 字段/参数 time
            duration: 60.0, // 字段/参数 duration
            ..State::default() // 链式调用
        }; // 结束代码块
        assert_eq!(s.progress(), 1.0); // 断言校验结果
        assert_eq!(State::default().progress(), 0.0); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn time_formatting() { // 定义函数 time_formatting
        assert_eq!(format_time(0.0), "0:00"); // 断言校验结果
        assert_eq!(format_time(65.0), "1:05"); // 断言校验结果
        assert_eq!(format_time(3661.0), "1:01:01"); // 断言校验结果
        assert_eq!(format_time(f64::NAN), "--:--"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn playlist_stepping() { // 定义函数 playlist_stepping
        assert_eq!(next_index(0, None, 1, true), None); // 断言校验结果
        assert_eq!(next_index(3, Some(1), 1, false), Some(2)); // 断言校验结果
        assert_eq!(next_index(3, Some(2), 1, false), None); // 断言校验结果
        assert_eq!(next_index(3, Some(2), 1, true), Some(0)); // 断言校验结果
        assert_eq!(next_index(3, Some(0), -1, true), Some(2)); // 断言校验结果
        assert_eq!(next_index(3, None, 1, true), Some(0)); // 断言校验结果
        assert_eq!(next_index(3, None, -1, true), Some(2)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn scan_finds_audio_and_video() { // 定义函数 scan_finds_audio_and_video
        let root = std::env::temp_dir().join(format!("wp_media_test_{}", std::process::id())); // 绑定变量 root
        let _ = std::fs::remove_dir_all(&root); // 绑定变量 _
        std::fs::create_dir_all(root.join("sub")).unwrap(); // 字段/参数 std
        let bytes = vec![0u8; 8_192]; // 绑定变量 bytes
        std::fs::write(root.join("a.mp3"), &bytes).unwrap(); // 字段/参数 std
        std::fs::write(root.join("b.mp4"), &bytes).unwrap(); // 字段/参数 std
        std::fs::write(root.join("sub").join("c.flac"), &bytes).unwrap(); // 字段/参数 std
        std::fs::write(root.join("notes.txt"), &bytes).unwrap(); // 字段/参数 std

        let lib = scan_async(vec![root.clone()]).recv().unwrap(); // 绑定变量 lib
        assert_eq!(lib.audio.len(), 2); // 断言校验结果
        assert_eq!(lib.video.len(), 1); // 断言校验结果
        let _ = std::fs::remove_dir_all(&root); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn libraries_do_not_mix_audio_and_video_dirs() { // 定义函数 libraries_do_not_mix_audio_and_video_dirs
        let root = std::env::temp_dir().join(format!("wp_media_split_{}", std::process::id())); // 绑定变量 root
        let _ = std::fs::remove_dir_all(&root); // 绑定变量 _
        let music = root.join("music"); // 绑定变量 music
        let videos = root.join("videos"); // 绑定变量 videos
        std::fs::create_dir_all(&music).unwrap(); // 字段/参数 std
        std::fs::create_dir_all(&videos).unwrap(); // 字段/参数 std
        let bytes = vec![0u8; 8_192]; // 绑定变量 bytes
        std::fs::write(music.join("song.mp3"), &bytes).unwrap(); // 字段/参数 std
        std::fs::write(music.join("wrong.mp4"), &bytes).unwrap(); // 字段/参数 std
        std::fs::write(videos.join("clip.mkv"), &bytes).unwrap(); // 字段/参数 std
        std::fs::write(videos.join("wrong.flac"), &bytes).unwrap(); // 字段/参数 std

        let lib = scan_libraries_blocking(vec![music.clone()], vec![videos.clone()]); // 绑定变量 lib
        assert_eq!(lib.audio.len(), 1); // 断言校验结果
        assert_eq!(lib.audio[0].title, "song"); // 断言校验结果
        assert_eq!(lib.video.len(), 1); // 断言校验结果
        assert_eq!(lib.video[0].title, "clip"); // 断言校验结果
        assert!(lib.scanned_dirs.contains(&music)); // 断言校验结果
        assert!(lib.scanned_dirs.contains(&videos)); // 断言校验结果
        let _ = std::fs::remove_dir_all(&root); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn player_roundtrip_with_real_mpv() { // 定义函数 player_roundtrip_with_real_mpv
        if !available() { // 条件判断
            eprintln!("skipping: mpv not available"); // 输出控制台信息
            return; // 返回结果
        } // 结束代码块
        let wav = std::env::temp_dir().join(format!("wp_media_play_{}.wav", std::process::id())); // 绑定变量 wav
        let mut bytes = Vec::new(); // 声明可变变量 bytes
        let rate = 44_100u32; // 绑定变量 rate
        let secs = 2u32; // 绑定变量 secs
        let data_len = rate * secs * 4; // 绑定变量 data_len
        bytes.extend_from_slice(b"RIFF"); // 执行语句
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes()); // 执行语句
        bytes.extend_from_slice(b"WAVEfmt "); // 执行语句
        bytes.extend_from_slice(&16u32.to_le_bytes()); // 执行语句
        bytes.extend_from_slice(&1u16.to_le_bytes()); // 执行语句
        bytes.extend_from_slice(&2u16.to_le_bytes()); // 执行语句
        bytes.extend_from_slice(&rate.to_le_bytes()); // 执行语句
        bytes.extend_from_slice(&(rate * 4).to_le_bytes()); // 执行语句
        bytes.extend_from_slice(&4u16.to_le_bytes()); // 执行语句
        bytes.extend_from_slice(&16u16.to_le_bytes()); // 执行语句
        bytes.extend_from_slice(b"data"); // 执行语句
        bytes.extend_from_slice(&data_len.to_le_bytes()); // 执行语句
        for i in 0..(rate * secs) { // 遍历循环
            let sample = // 绑定变量 sample
                ((i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 8000.0) as i16; // 执行语句
            bytes.extend_from_slice(&sample.to_le_bytes()); // 执行语句
            bytes.extend_from_slice(&sample.to_le_bytes()); // 执行语句
        } // 结束代码块
        std::fs::write(&wav, &bytes).unwrap(); // 字段/参数 std

        eprintln!("media-test: start"); // 输出控制台信息
        let mut player = Mpv::start(false).expect("start mpv"); // 声明可变变量 player
        eprintln!("media-test: started"); // 输出控制台信息
        player.set_volume(0.0).unwrap(); // 执行语句
        eprintln!("media-test: volume set"); // 输出控制台信息
        player.play(&wav).unwrap(); // 执行语句
        eprintln!("media-test: play sent"); // 输出控制台信息
        let deadline = Instant::now() + Duration::from_secs(5); // 绑定变量 deadline
        let mut got_duration = false; // 声明可变变量 got_duration
        while Instant::now() < deadline { // 条件循环
            player.poll(); // 执行语句
            if player.state.duration > 0.0 { // 条件判断
                got_duration = true; // 赋值 got_duration
                break; // 跳出循环
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(80)); // 字段/参数 std
        } // 结束代码块
        eprintln!("media-test: duration={}", player.state.duration); // 输出控制台信息
        assert!(got_duration, "mpv should report duration"); // 断言校验结果
        assert_eq!(player.state.path.as_deref(), Some(wav.as_path())); // 断言校验结果
        player.toggle_pause().unwrap(); // 执行语句
        eprintln!("media-test: pause sent"); // 输出控制台信息
        std::thread::sleep(Duration::from_millis(200)); // 字段/参数 std
        player.poll(); // 执行语句
        assert!(player.state.paused, "pause state should round-trip"); // 断言校验结果
        player.seek(0.5).unwrap(); // 执行语句
        let seek_deadline = Instant::now() + Duration::from_secs(3); // 绑定变量 seek_deadline
        let mut sought = false; // 声明可变变量 sought
        while Instant::now() < seek_deadline { // 条件循环
            player.poll(); // 执行语句
            if player.state.time >= 0.45 { // 条件判断
                sought = true; // 赋值 sought
                break; // 跳出循环
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(40)); // 字段/参数 std
        } // 结束代码块
        eprintln!("media-test: seek={}", player.state.time); // 输出控制台信息
        assert!(sought, "seek should move playback position"); // 断言校验结果
        player.stop().unwrap(); // 执行语句
        eprintln!("media-test: stop sent"); // 输出控制台信息
        drop(player); // 调用 drop
        eprintln!("media-test: dropped"); // 输出控制台信息
        let _ = std::fs::remove_file(&wav); // 绑定变量 _
    } // 结束代码块

    /// 真实视频窗口（mpv 独立窗口）+ seek / 暂停 / 退出清理。
    ///
    /// 用一段 2 秒、160x120 的未压缩 AVI，避免测试依赖网络素材。
    #[test] // 单元测试用例标记
    fn player_opens_real_video_window_and_exits_cleanly() { // 定义函数 player_opens_real_video_window_and_exits_cleanly
        if !available() { // 条件判断
            eprintln!("skipping: mpv not available"); // 输出控制台信息
            return; // 返回结果
        } // 结束代码块
        let avi = std::env::temp_dir().join(format!("wp_media_video_{}.avi", std::process::id())); // 绑定变量 avi
        write_test_avi(&avi, 160, 120, 10, 2); // 调用 write_test_avi

        let started = Instant::now(); // 绑定变量 started
        let mut player = Mpv::start(true).expect("start video mpv"); // 声明可变变量 player
        let start_ms = started.elapsed().as_millis(); // 绑定变量 start_ms
        let pid = player.pid(); // 绑定变量 pid
        player.set_volume(0.0).unwrap(); // 执行语句
        player.play(&avi).unwrap(); // 执行语句

        let deadline = Instant::now() + Duration::from_secs(6); // 绑定变量 deadline
        let mut ready_ms = None; // 声明可变变量 ready_ms
        while Instant::now() < deadline { // 条件循环
            player.poll(); // 执行语句
            if player.state.duration > 0.0 && player.state.path.is_some() { // 条件判断
                ready_ms = Some(started.elapsed().as_millis()); // 赋值 ready_ms
                break; // 跳出循环
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(40)); // 字段/参数 std
        } // 结束代码块
        assert!( // 断言校验结果
            ready_ms.is_some(), // 执行语句
            "mpv should load the video and report duration" // 执行语句
        ); // 执行语句
        assert!(player.state.active, "video should be active"); // 断言校验结果

        player.seek(0.6).unwrap(); // 执行语句
        let seek_deadline = Instant::now() + Duration::from_secs(3); // 绑定变量 seek_deadline
        let mut sought = false; // 声明可变变量 sought
        while Instant::now() < seek_deadline { // 条件循环
            player.poll(); // 执行语句
            if player.state.time >= 0.55 { // 条件判断
                sought = true; // 赋值 sought
                break; // 跳出循环
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(40)); // 字段/参数 std
        } // 结束代码块
        assert!(sought, "video seek should move playback position"); // 断言校验结果

        player.set_paused(true).unwrap(); // 执行语句
        std::thread::sleep(Duration::from_millis(150)); // 字段/参数 std
        player.poll(); // 执行语句
        assert!(player.state.paused, "video pause should round-trip"); // 断言校验结果

        let stopped = Instant::now(); // 绑定变量 stopped
        drop(player); // 调用 drop
        let drop_ms = stopped.elapsed().as_millis(); // 绑定变量 drop_ms
        eprintln!( // 输出控制台信息
            "media-video: start={start_ms}ms ready={}ms drop={drop_ms}ms pid={pid}", // 执行语句
            ready_ms.unwrap_or_default() // 执行语句
        ); // 执行语句
        assert!(drop_ms < 3000, "drop must be bounded"); // 断言校验结果
        let mut still_alive = false; // 声明可变变量 still_alive
        for _ in 0..20 { // 遍历循环
            let out = std::process::Command::new("tasklist") // 绑定变量 out
                .args(["/FI", &format!("PID eq {pid}"), "/NH"]) // 调用方法 args
                .output(); // 调用方法 output
            if let Ok(out) = out { // 模式匹配条件分支
                let text = String::from_utf8_lossy(&out.stdout); // 绑定变量 text
                if text.contains(&pid.to_string()) { // 条件判断
                    still_alive = true; // 赋值 still_alive
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(50)); // 字段/参数 std
        } // 结束代码块
        assert!(!still_alive, "mpv child process must exit after drop"); // 断言校验结果
        let _ = std::fs::remove_file(&avi); // 绑定变量 _
    } // 结束代码块

    fn write_test_avi(path: &Path, w: u32, h: u32, fps: u32, secs: u32) { // 定义函数 write_test_avi
        let n = fps * secs; // 绑定变量 n
        let row = w * 3; // 绑定变量 row
        let pad = (4 - row % 4) % 4; // 绑定变量 pad
        let row_padded = row + pad; // 绑定变量 row_padded
        let frame_size = 40 + row_padded * h; // 绑定变量 frame_size
        let movi_payload = 4 + n * (8 + frame_size); // 绑定变量 movi_payload
        let strl_payload = 4 + (8 + 56) + (8 + 40); // 绑定变量 strl_payload
        let hdrl_payload = 4 + (8 + 56) + (8 + strl_payload); // 绑定变量 hdrl_payload
        let mut b = Vec::new(); // 声明可变变量 b
        b.extend_from_slice(b"RIFF"); // 执行语句
        b.extend_from_slice(&(4 + 8 + hdrl_payload + 8 + movi_payload).to_le_bytes()); // 执行语句
        b.extend_from_slice(b"AVI "); // 执行语句
        b.extend_from_slice(b"LIST"); // 执行语句
        b.extend_from_slice(&(hdrl_payload as u32).to_le_bytes()); // 执行语句
        b.extend_from_slice(b"hdrl"); // 执行语句
        b.extend_from_slice(b"avih"); // 执行语句
        b.extend_from_slice(&56u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&(1_000_000 / fps).to_le_bytes()); // 执行语句
        b.extend_from_slice(&(row_padded * h * fps).to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0x10u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&n.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&1u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&(frame_size as u32).to_le_bytes()); // 执行语句
        b.extend_from_slice(&w.to_le_bytes()); // 执行语句
        b.extend_from_slice(&h.to_le_bytes()); // 执行语句
        for _ in 0..4 { // 遍历循环
            b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        } // 结束代码块
        b.extend_from_slice(b"LIST"); // 执行语句
        b.extend_from_slice(&(strl_payload as u32).to_le_bytes()); // 执行语句
        b.extend_from_slice(b"strl"); // 执行语句
        b.extend_from_slice(b"strh"); // 执行语句
        b.extend_from_slice(&56u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(b"vids"); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u16.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u16.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&1u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&fps.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&n.to_le_bytes()); // 执行语句
        b.extend_from_slice(&(frame_size as u32).to_le_bytes()); // 执行语句
        b.extend_from_slice(&u32::MAX.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        for _ in 0..4 { // 遍历循环
            b.extend_from_slice(&0u16.to_le_bytes()); // 执行语句
        } // 结束代码块
        b.extend_from_slice(b"strf"); // 执行语句
        b.extend_from_slice(&40u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&40u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&w.to_le_bytes()); // 执行语句
        b.extend_from_slice(&h.to_le_bytes()); // 执行语句
        b.extend_from_slice(&1u16.to_le_bytes()); // 执行语句
        b.extend_from_slice(&24u16.to_le_bytes()); // 执行语句
        b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        b.extend_from_slice(&(row_padded * h).to_le_bytes()); // 执行语句
        for _ in 0..4 { // 遍历循环
            b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
        } // 结束代码块
        b.extend_from_slice(b"LIST"); // 执行语句
        b.extend_from_slice(&(movi_payload as u32).to_le_bytes()); // 执行语句
        b.extend_from_slice(b"movi"); // 执行语句
        let mut row_bytes = vec![0u8; row_padded as usize]; // 声明可变变量 row_bytes
        for frame in 0..n { // 遍历循环
            b.extend_from_slice(b"00db"); // 执行语句
            b.extend_from_slice(&(frame_size as u32).to_le_bytes()); // 执行语句
            b.extend_from_slice(&40u32.to_le_bytes()); // 执行语句
            b.extend_from_slice(&w.to_le_bytes()); // 执行语句
            b.extend_from_slice(&h.to_le_bytes()); // 执行语句
            b.extend_from_slice(&1u16.to_le_bytes()); // 执行语句
            b.extend_from_slice(&24u16.to_le_bytes()); // 执行语句
            b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
            b.extend_from_slice(&(row_padded * h).to_le_bytes()); // 执行语句
            for _ in 0..4 { // 遍历循环
                b.extend_from_slice(&0u32.to_le_bytes()); // 执行语句
            } // 结束代码块
            for x in 0..w { // 遍历循环
                let v = ((x + frame * 12) % 255) as u8; // 绑定变量 v
                let i = (x * 3) as usize; // 绑定变量 i
                row_bytes[i] = v; // 赋值 row_bytes[i]
                row_bytes[i + 1] = 255u8.wrapping_sub(v); // 赋值 row_bytes[i + 1]
                row_bytes[i + 2] = 128; // 赋值 row_bytes[i + 2]
            } // 结束代码块
            for _ in 0..h { // 遍历循环
                b.extend_from_slice(&row_bytes); // 执行语句
            } // 结束代码块
        } // 结束代码块
        std::fs::write(path, b).unwrap(); // 字段/参数 std
    } // 结束代码块
} // 结束代码块
