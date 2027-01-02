//! The egui application: library grid, slideshow controls, settings, about.（中文说明）

use wp_engine_wallpaper::wallpaper::thumbs::Thumbnailer; // 引入依赖
use wp_engine_wallpaper::wallpaper::{self, Fit}; // 引入依赖
use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...
use wp_domain::config::{config_dir, Config, Mode}; // 引入依赖
use wp_ui_kit::kit as ui_kit; // v2 共享控件
use crate::pages_api::{HardwareView, PageAction, SenseView}; // v2 页面层
use wp_ui_kit::theme; // 引入依赖
use eframe::egui; // 引入依赖
use egui::{Color32, ColorImage, RichText, Rounding, Stroke, TextureHandle, Vec2}; // 引入依赖
use std::collections::{BTreeSet, HashMap, VecDeque}; // 引入依赖
use std::path::{Path, PathBuf}; // 引入依赖
use std::sync::mpsc::Receiver; // 引入依赖
use std::sync::{Arc, Condvar, Mutex, RwLock}; // 引入依赖
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH}; // 引入依赖

const CELL_W: f32 = 176.0; // 常量 CELL_W
const GAP: f32 = 10.0; // 常量 GAP
const CARD_PAD: f32 = 8.0; // 常量 CARD_PAD
/// 页面内容底板的最大宽度。宽屏上继续拉宽只会让卡片和背景比例失衡，
/// 超过这个宽度后改为居中留白。
const PAGE_MAX_W: f32 = 1280.0; // 定义常量 PAGE_MAX_W
/// 页面底板与内部卡片之间的安全间距，避免卡片贴到背景边缘。
const PAGE_PAD: f32 = 14.0; // 定义常量 PAGE_PAD
/// Below this content width (or on a phone/tablet) the layout switches to the（中文说明：表）
/// compact, touch-friendly single-pane mode with a bottom navigation bar.（中文说明）
// 平板（834 逻辑像素）也走底部 Dock / 单列布局：桌面双栏在 834 宽会把
// 工具栏挤到重叠。900 以上再进入侧栏桌面布局。
const COMPACT_BREAK: f32 = 900.0; // 常量 COMPACT_BREAK
/// 「窄桌面」断点：常见笔记本（1366×768 / 1280×720，或高 DPI 缩放后的较小逻辑
/// 宽度）低于此宽度时，收紧侧栏宽度与页面留白，把更多空间让给内容区——但仍保留
/// 桌面式侧栏（不进入手机/平板紧凑单栏）。
const NARROW_BREAK: f32 = 1400.0; // 常量 NARROW_BREAK
/// How many images each album shows before a "load more" button appears.（中文说明：加载）
/// Keeps very large folders from building thousands of card widgets per frame.（中文说明：获取、保持）
const PAGE_IMAGES: usize = 48; // 常量 PAGE_IMAGES
/// Upper bound on decoded thumbnail textures kept in RAM/VRAM. Cards that（中文说明）
/// scroll far out of view are evicted (and re-requested when visible again) so（中文说明：请求）
/// a 3000-image full-disk scan can't pin ~1.4 GB of textures.（中文说明）
const TEX_CAP: usize = 180; // 常量 TEX_CAP
/// 用户手动选择的文件夹最多收录多少条媒体；避免误选 C:\ 或异常目录时
/// 把内存和后续 UI 数据量推到老机器无法承受的程度。
const MAX_LIBRARY_IMAGES: usize = 50_000; // 定义常量 MAX_LIBRARY_IMAGES
/// 递归目录深度上限：防御符号链接 / 目录联接形成的环，避免栈溢出。
const MAX_SCAN_DEPTH: usize = 64; // 定义常量 MAX_SCAN_DEPTH
/// 依赖下载失败后的自动重试间隔。
const SENSE_DEP_RETRY: Duration = Duration::from_secs(10 * 60); // 定义常量 SENSE_DEP_RETRY

struct SenseEnrollUi { // 定义结构体 SenseEnrollUi
    name: String, // 字段/参数 name
    samples: usize, // 字段/参数 samples
    needed: usize, // 字段/参数 needed
    pose: crate::sense_api::face::FacePose, // 字段/参数 pose
    hint: String, // 字段/参数 hint
} // 结束代码块

pub use wp_domain::tab::{Section, Tab}; // 引入模块 wp_domain::tab::

/// 网上壁纸库中，原图下载完成后要执行的动作。
#[derive(Clone, Copy, PartialEq, Eq)] // 语句
enum WebApply { // 定义枚举 WebApply
    // 枚举 WebApply
    Wallpaper, // 语句
    Lock,      // 语句
    Save,      // 语句
} // 块结束

/// 网上壁纸库中，动态壁纸（原视频 mp4）下载完成后要执行的动作。
#[derive(Clone, Copy, PartialEq, Eq, Default)] // 语句
enum WebVideoAfter { // 定义枚举 WebVideoAfter
    // 枚举 WebVideoAfter
    /// 仅下载保存到「图片/网上壁纸库/<站点>」。
    #[default] // 语句
    Save, // 语句
    /// 下载后立即「设为动态壁纸」。
    Live, // 语句
    /// 下载后「加入轮播清单」：轮播轮到该条目时以原视频播放动态壁纸。
    Playlist, // 语句
    /// 下载后「设为锁屏」：从视频截取一帧作为锁屏海报图。
    Lock, // 语句
} // 块结束

/// mpv 缺失时按需下载完成后要执行的动作（桌面动态壁纸宿主依赖 mpv）。
#[derive(Clone)] // 语句
enum AfterMpv { // 定义枚举 AfterMpv
    // 枚举 AfterMpv
    /// 下载完成后把该视频设为动态壁纸。
    LiveWallpaper(PathBuf), // 语句
    /// 下载完成后从该视频截帧设为锁屏。
    LockVideo(PathBuf), // 语句
} // 块结束

/// 交给后台线程执行的「会阻塞 UI」的壁纸操作。
///
/// `wallpaper::set_wallpaper` 在 Windows 上会带 `SPIF_SENDCHANGE` 广播
/// `WM_SETTINGCHANGE`（同步等待所有顶层窗口响应），在老旧/繁忙系统上可能阻塞
/// 数秒；`poster_frame` 需要启动 mpv 截帧，最长可达 20 秒。两者都曾直接跑在
/// UI 线程上，是「未响应」的主因——现在统一丢给后台工作线程。
enum WallJob { // 定义枚举 WallJob
    // 枚举 WallJob
    /// 设置静态壁纸（含显示方式）。
    SetStatic(PathBuf, Fit), // 语句
    /// Android：通过 JNI 设置动态壁纸。
    #[cfg(target_os = "android")] // 条件编译属性
    SetDynamic(PathBuf), // 调用 SetDynamic
    /// 从视频截取一帧作为海报；`to_lock` 表示截好后设为锁屏。
    Poster { // 构造或分支 Poster
        video: PathBuf, // 字段/参数 video
        out: PathBuf, // 字段/参数 out
        to_lock: bool, // 字段/参数 to_lock
    }, // 语句
} // 块结束

/// 后台壁纸操作的结果。
enum WallDone { // 定义枚举 WallDone
    // 枚举 WallDone
    Static { // 构造或分支 Static
        path: PathBuf, // 字段/参数 path
        name: String, // 字段/参数 name
        /// Android：这是「动态壁纸」（已拉起系统预览，需用户点「设为壁纸」确认）。
        dynamic: bool, // 字段/参数 dynamic
        result: Result<(), String>, // 字段/参数 result
    }, // 语句
    Poster { // 构造或分支 Poster
        out: PathBuf, // 字段/参数 out
        to_lock: bool, // 字段/参数 to_lock
        result: Result<(), String>, // 字段/参数 result
    }, // 语句
} // 块结束

enum Action { // 定义枚举 Action
    // 枚举 Action
    SetPath(PathBuf), // 调用 SetPath
    Next,             // 语句
    Prev,             // 语句
    Random,           // 语句
    Rescan,           // 语句
    PickFolder,       // 语句
    OpenFolder,       // 语句
    OpenConfig,       // 语句
    Save,             // 语句
    ScanAllDisks,     // 语句
    HideToTray,       // 语句
    ToggleSidebar,    // 语句
    ToggleTheme,      // 语句
    /// 媒体页请求：打开目录选择 / 重新扫描 / 播放控制。
    Media(crate::pages_api::media::MediaAction), // 调用 Media
    /// 电视直播页请求：开始 / 停止 / 窗口控制。
    Live(crate::pages_api::live::LiveAction), // 调用 Live
    /// 远程桌面页请求：连接 / 断开 / 全屏 / 文件与目录选择。
    Remote(crate::pages_api::remote::RemoteAction), // 调用 Remote
    ExpandAllAlbums,    // 语句
    CollapseAllAlbums,  // 语句
    RetryPermissions,   // 语句
    OpenPermissionPage, // 语句
    RequestCameraPermission, // 构造或分支 RequestCameraPermission
    DownloadSenseDependencies, // 构造或分支 DownloadSenseDependencies
    /// 智能感知总开关：统一负责启动 / 停止摄像头、下载与后台任务。
    SetSenseEnabled(bool), // 调用 SetSenseEnabled
    SetFaceModel(FaceModelKind), // 调用 SetFaceModel
    RestartElevated, // 构造或分支 RestartElevated
    DismissPermissions, // 语句
    Quit,               // 语句
    ReapplyCurrent,     // 语句
    /// 把视频设为锁屏：Windows 锁屏只能设置静态图片，先截取一帧再设置。
    LockVideo(PathBuf), // 语句
    /// 移动端打开本地壁纸详情页。
    OpenDetail(PathBuf), // 调用 OpenDetail
    ToggleMode, // 构造或分支 ToggleMode
} // 块结束

/// Snapshot of the persisted config, used to detect changes and autosave.（中文说明：检测、用于）
#[derive(PartialEq)] // 语句
struct Snapshot { // 定义结构体 Snapshot
    // 结构体 Snapshot
    mode: Mode,                                         // 字段 mode
    interval: u64,                                      // 字段 interval
    shuffle: bool,                                      // 字段 shuffle
    fit: Fit,                                           // 字段 fit
    theme: usize,                                       // 字段 theme
    recursive: bool,                                    // 字段 recursive
    running: bool,                                      // 字段 running
    search: String,                                     // 字段 search
    folder: Option<PathBuf>,                            // 字段 folder
    last_path: Option<PathBuf>,                         // 字段 last_path
    close_bg: bool,                                     // 字段 close_bg
    autostart: bool,                                    // 字段 autostart
    collapsed_folders: BTreeSet<String>,                // 字段 collapsed_folders
    sidebar_hidden: bool,                               // 字段 sidebar_hidden
    daily_online: bool,                                 // 字段 daily_online
    online_auto_set: bool,                              // 字段 online_auto_set
    online_likes: i64,                                  // 字段 online_likes
    online_dislikes: i64,                               // 字段 online_dislikes
    last_online_date: String,                           // 字段 last_online_date
    wallpaper_only: bool,                               // 字段 wallpaper_only
    slideshow: Vec<PathBuf>,                            // 字段 slideshow
    report_enabled: bool,                               // 字段 report_enabled
    report_token: String,                               // 字段 report_token
    sense: wp_domain::config::SenseCfg,     // 人脸感知配置
    armoury: wp_domain::config::ArmouryCfg, // 华硕硬件配置
    media: wp_domain::config::MediaCfg,     // 音乐 / 视频播放器配置
    sections: wp_domain::config::SectionVisibilityCfg, // 扩展分区显示开关
} // 块结束

impl Snapshot { // 实现方法或特征
    // 实现
    fn of(c: &Config) -> Self { // 定义函数 of
        // 函数 of
        Self { // 构造或分支 Self
            // 语句
            mode: c.mode,                                   // 字段 mode
            interval: c.interval_secs,                      // 字段 interval
            shuffle: c.shuffle,                             // 字段 shuffle
            fit: c.fit,                                     // 字段 fit
            theme: c.theme,                                 // 字段 theme
            recursive: c.recursive,                         // 字段 recursive
            running: c.running,                             // 字段 running
            search: c.search.clone(),                       // 字段 search
            folder: c.folder.clone(),                       // 字段 folder
            last_path: c.last_path.clone(),                 // 字段 last_path
            close_bg: c.close_to_background,                // 字段 close_bg
            autostart: c.autostart,                         // 字段 autostart
            collapsed_folders: c.collapsed_folders.clone(), // 字段 collapsed_folders
            sidebar_hidden: c.sidebar_hidden,               // 字段 sidebar_hidden
            daily_online: c.daily_online,                   // 字段 daily_online
            online_auto_set: c.online_auto_set,             // 字段 online_auto_set
            online_likes: c.online_likes,                   // 字段 online_likes
            online_dislikes: c.online_dislikes,             // 字段 online_dislikes
            last_online_date: c.last_online_date.clone(),   // 字段 last_online_date
            wallpaper_only: c.wallpaper_only,               // 字段 wallpaper_only
            slideshow: c.slideshow.clone(),                 // 字段 slideshow
            report_enabled: c.report_enabled,               // 字段 report_enabled
            report_token: c.report_token.clone(),           // 字段 report_token
            sense: c.sense.clone(),                         // 字段 sense
            armoury: c.armoury.clone(),                     // 字段 armoury
            media: c.media.clone(),                         // 字段 media
            sections: c.sections,                           // 字段 sections
        } // 块结束
    } // 块结束
} // 块结束

/// 启动「壁纸操作」后台工作线程：串行执行会阻塞的静态壁纸设置与视频截帧，
/// 结果经通道回传由 UI 线程消费。串行是刻意的——SPI 广播本就不该并发，且
/// mpv 截帧很吃 CPU。
fn spawn_wall_worker() -> (std::sync::mpsc::Sender<WallJob>, Receiver<WallDone>) { // 定义函数 spawn_wall_worker
    let (tx, rx) = std::sync::mpsc::channel::<WallJob>(); // 调用 let
    let (dtx, drx) = std::sync::mpsc::channel::<WallDone>(); // 调用 let
    std::thread::spawn(move || { // 字段/参数 std
        // 调用 spawn
        wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
        while let Ok(job) = rx.recv() { // 模式匹配循环
            // 循环
            crate::report_api::thread_state( // 字段/参数 crate
                "wallpaper", // 执行语句
                "设置静态壁纸 / 截帧", // 执行语句
                true, // 布尔常量值
            ); // 执行语句
            let done = match job { // 绑定变量 done
                // 变量 done
                WallJob::SetStatic(p, fit) => { // 匹配分支处理
                    // 匹配分支
                    let name = p // 变量 name
                        .file_name() // 语句
                        .map(|s| s.to_string_lossy().to_string()) // 语句
                        .unwrap_or_default(); // 语句
                    WallDone::Static { // 执行语句
                        // 语句
                        path: p.clone(),                           // 字段 path
                        name,                                      // 语句
                        dynamic: false,                            // 字段 dynamic
                        result: wallpaper::set_wallpaper(&p, fit), // 字段 result
                    } // 块结束
                } // 块结束
                #[cfg(target_os = "android")] // 条件编译属性
                WallJob::SetDynamic(p) => { // 匹配分支处理
                    let name = p // 绑定变量 name
                        .file_name() // 调用方法 file_name
                        .map(|s| s.to_string_lossy().to_string()) // 映射转换值
                        .unwrap_or_default(); // 调用方法 unwrap_or_default
                    WallDone::Static { // 执行语句
                        path: p.clone(), // 字段/参数 path
                        name, // 传入或列举 name
                        dynamic: true, // 字段/参数 dynamic
                        result: wp_domain::android_bridge::set_dynamic_wallpaper(&p), // 字段/参数 result
                    } // 结束代码块
                } // 结束代码块
                WallJob::Poster { // 执行语句
                    video, // 传入或列举 video
                    out, // 传入或列举 out
                    to_lock, // 传入或列举 to_lock
                } => WallDone::Poster { // 匹配分支处理
                    // 匹配分支
                    out: out.clone(), // 字段 out
                    to_lock,          // 字段 to_lock
                    result: wp_engine_wallpaper::wallpaper::livewall::poster_frame( // 字段/参数 result
                        &video, &out, // 执行语句
                    ), // 字段 result
                }, // 块结束
            }; // 块结束
            crate::report_api::thread_state( // 字段/参数 crate
                "wallpaper", // 执行语句
                "设置静态壁纸 / 截帧", // 执行语句
                false, // 布尔常量值
            ); // 执行语句
            if dtx.send(done).is_err() { // 条件判断
                // 条件分支
                break; // 语句
            } // 块结束
        } // 块结束
    }); // 语句
    (tx, drx) // 语句
} // 块结束

/// 启动「动态壁纸首帧海报」后台生成线程（单线程，尽力而为）。
fn spawn_poster_worker() -> ( // 定义函数 spawn_poster_worker
    std::sync::mpsc::Sender<(PathBuf, PathBuf)>, // 字段/参数 std
    Receiver<(PathBuf, bool)>, // 执行语句
) { // 执行语句
    let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, PathBuf)>(); // 调用 let
    let (dtx, drx) = std::sync::mpsc::channel::<(PathBuf, bool)>(); // 调用 let
    std::thread::spawn(move || { // 字段/参数 std
        // 调用 spawn
        wp_infra_platform::platform::enter_background_thread(); // 字段/参数 wp_infra_platform
        while let Ok((video, out)) = rx.recv() { // 模式匹配循环
            // 循环
            crate::report_api::thread_state( // 字段/参数 crate
                "poster", // 执行语句
                "生成动态壁纸首帧海报", // 执行语句
                true, // 布尔常量值
            ); // 执行语句
            let ok = out.is_file() // 绑定变量 ok
                || wp_engine_wallpaper::wallpaper::livewall::poster_frame(&video, &out) // 执行语句
                    .is_ok(); // 变量 ok
            crate::report_api::thread_state( // 字段/参数 crate
                "poster", // 执行语句
                "生成动态壁纸首帧海报", // 执行语句
                false, // 布尔常量值
            ); // 执行语句
            if dtx.send((out, ok)).is_err() { // 条件判断
                // 条件分支
                break; // 语句
            } // 块结束
        } // 块结束
    }); // 语句
    (tx, drx) // 语句
} // 块结束

/// 动态壁纸宿主操作的命令。
#[derive(Clone)] // 派生常用特征实现
enum LiveCmd { // 定义枚举 LiveCmd
    /// 设为动态壁纸（内部会先停掉旧宿主）。
    Set(PathBuf), // 调用 Set
    /// 停止动态壁纸。
    Stop, // 构造或分支 Stop
} // 结束代码块

/// 提交给「动态壁纸宿主线程」的**最新一条**命令（只保留最后一次，自动合并）。
///
/// 轮播快速切换时可能连发多条命令；宿主操作本身要建窗口 / 起 mpv（数百毫秒），
/// 若逐条排队会越积越多。这里用「单槽 + 条件变量」只保留最后一条：中间那些
/// 已被后续命令覆盖，跳过它们是安全的（Set 内部本就会先停旧宿主）。
#[derive(Clone)] // 派生常用特征实现
struct LiveSlot { // 定义结构体 LiveSlot
    inner: std::sync::Arc<(std::sync::Mutex<Option<LiveCmd>>, std::sync::Condvar)>, // 字段/参数 inner
} // 结束代码块

impl LiveSlot { // 实现方法或特征
    fn submit(&self, cmd: LiveCmd) { // 定义函数 submit
        let (m, c) = &*self.inner; // 解构绑定变量
        if let Ok(mut g) = m.lock() { // 模式匹配条件分支
            *g = Some(cmd); // 赋值 *g
            c.notify_one(); // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 取走待处理命令（Windows 宿主线程用轮询 + 消息泵，不阻塞在条件变量）。
    #[cfg(windows)] // 条件编译属性
    fn take(&self) -> Option<LiveCmd> { // 定义函数 take
        let (m, _) = &*self.inner; // 解构绑定变量
        m.lock().ok().and_then(|mut g| g.take()) // 执行语句
    } // 结束代码块
} // 结束代码块

/// Windows 上把动态壁纸宿主操作放到后台线程执行：`create_host_window` 会与
/// Explorer 通信（`SendMessageTimeout`、跨进程 `CreateWindowEx/SetWindowPos`）、
/// 并 `kill + wait` 旧 mpv，跑在 UI 线程上正是「切到动态壁纸瞬间未响应」的主因。
/// macOS 的 `NSWindow` 必须在主线程创建，故只在 Windows 启用（见 `LIVE_ASYNC`）。
fn spawn_live_worker() -> (LiveSlot, Receiver<(Option<PathBuf>, Result<(), String>)>) { // 定义函数 spawn_live_worker
    let slot = LiveSlot { // 绑定变量 slot
        inner: std::sync::Arc::new(( // 字段/参数 inner
            std::sync::Mutex::new(None::<LiveCmd>), // 字段/参数 std
            std::sync::Condvar::new(), // 字段/参数 std
        )), // 执行语句
    }; // 结束代码块
    let (dtx, drx) = std::sync::mpsc::channel::<(Option<PathBuf>, Result<(), String>)>(); // 解构绑定变量
    let s = slot.clone(); // 绑定变量 s
    std::thread::spawn(move || loop { // 字段/参数 std
        #[cfg(windows)] // 条件编译属性
        let cmd = loop { // 绑定变量 cmd
            // 宿主窗口属于本线程：必须持续泵消息，否则 Explorer / DWM / mpv
            // 发来的同步消息会把对方一起阻塞（表现为整个桌面卡住）。
            wp_infra_platform::platform::power::pump_thread_messages(); // 字段/参数 wp_infra_platform
            if let Some(cmd) = s.take() { // 模式匹配条件分支
                break Some(cmd); // 跳出循环
            } // 结束代码块
            std::thread::sleep(Duration::from_millis(20)); // 字段/参数 std
        }; // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        let cmd = { // 绑定变量 cmd
            let (m, c) = &*s.inner; // 解构绑定变量
            let mut g = match m.lock() { // 声明可变变量 g
                Ok(g) => g, // 返回成功结果
                Err(_) => return, // 返回错误结果
            }; // 结束代码块
            while g.is_none() { // 条件循环
                g = match c.wait(g) { // 赋值 g
                    Ok(g) => g, // 返回成功结果
                    Err(_) => return, // 返回错误结果
                }; // 结束代码块
            } // 结束代码块
            g.take() // 执行语句
        }; // 结束代码块
        let Some(cmd) = cmd else { return }; // 绑定变量 Some
        crate::report_api::thread_state("live", "动态壁纸宿主", true); // 字段/参数 crate
        let (what, res) = match cmd { // 解构绑定变量
            LiveCmd::Set(p) => { // 匹配分支处理
                let r = wp_engine_wallpaper::wallpaper::livewall::set_live_wallpaper(&p); // 绑定变量 r
                (Some(p), r) // 执行语句
            } // 结束代码块
            LiveCmd::Stop => ( // 匹配分支处理
                None, // 空选项值
                wp_engine_wallpaper::wallpaper::livewall::stop(), // 字段/参数 wp_engine_wallpaper
            ), // 结束代码块
        }; // 结束代码块
        if dtx.send((what, res)).is_err() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        crate::report_api::thread_state("live", "动态壁纸宿主", false); // 字段/参数 crate
    }); // 结束代码块
    (slot, drx) // 执行语句
} // 结束代码块

/// 是否把动态壁纸宿主操作放到后台线程（仅 Windows）。
const LIVE_ASYNC: bool = cfg!(windows); // 定义常量 LIVE_ASYNC

/// 托盘隐藏时的后台唤醒闸门。
///
/// 只有轮播、每日壁纸、下载、媒体播放等确实需要 UI 线程推进的任务才置位；
/// 固定壁纸且无其他后台任务时线程阻塞在条件变量上，不再周期性空唤醒。
struct BackgroundPulse { // 定义结构体 BackgroundPulse
    demanded: Mutex<bool>, // 字段/参数 demanded
    wake: Condvar, // 字段/参数 wake
} // 结束代码块

impl BackgroundPulse { // 实现方法或特征
    fn new() -> Self { // 定义函数 new
        Self { // 构造或分支 Self
            demanded: Mutex::new(false), // 字段/参数 demanded
            wake: Condvar::new(), // 字段/参数 wake
        } // 结束代码块
    } // 结束代码块

    fn set(&self, on: bool) { // 定义函数 set
        let mut guard = match self.demanded.lock() { // 声明可变变量 guard
            Ok(g) => g, // 返回成功结果
            Err(e) => e.into_inner(), // 返回错误结果
        }; // 结束代码块
        if *guard == on { // 条件判断
            return; // 返回结果
        } // 结束代码块
        *guard = on; // 赋值 *guard
        if on { // 条件判断
            self.wake.notify_all(); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn wait(&self) { // 定义函数 wait
        let mut guard = match self.demanded.lock() { // 声明可变变量 guard
            Ok(g) => g, // 返回成功结果
            Err(e) => e.into_inner(), // 返回错误结果
        }; // 结束代码块
        while !*guard { // 条件循环
            guard = match self.wake.wait(guard) { // 赋值 guard
                Ok(g) => g, // 返回成功结果
                Err(e) => e.into_inner(), // 返回错误结果
            }; // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub struct App { // 定义结构体 App
    // 结构体 App
    cfg: Config,          // 字段 cfg
    images: Vec<PathBuf>, // 字段 images
    /// Images grouped by their containing folder (folders = albums).（中文说明）
    albums: Vec<wp_domain::domain::wallpaper::albums::Album>, // 字段 albums
    /// Folders the last scan could not read (used to prompt for permission).（中文说明：读取、用于）
    permission_issues: Vec<PathBuf>, // 字段 permission_issues
    current: Option<usize>, // 字段 current
    last_switch: Instant, // 字段 last_switch
    posters_warmed: bool, // 动态壁纸首帧海报是否已后台预热
    /// 后台大图预览解码（库/轮播大图、网上壁纸库详情大图）。
    previewer: wp_engine_wallpaper::wallpaper::thumbs::Previewer, // 字段 previewer
    /// 预览来源映射：`(逻辑路径, 实际解码路径)`——动态壁纸的逻辑路径是视频，
    /// 实际解码的是它的首帧海报 PNG。
    preview_src: Option<(PathBuf, PathBuf)>, // 字段 preview_src
    /// 后台「设置壁纸 / 视频截帧」工作线程。
    wall_tx: std::sync::mpsc::Sender<WallJob>, // 字段 wall_tx
    wall_rx: Receiver<WallDone>, // 字段 wall_rx
    /// 待启动的动态壁纸 `(视频, 海报)`：等底层首帧海报铺好（后台完成回调）再启动
    /// 宿主，避免「先停旧宿主、后铺海报」之间的空档闪出旧壁纸。
    pending_live: Option<(PathBuf, PathBuf)>, // 字段 pending_live
    /// 当前会话中用户期望运行的动态壁纸（唤醒 / 显示变化后据此恢复）。
    live_video_active: Option<PathBuf>, // 字段/参数 live_video_active
    /// 从动态壁纸切回静态图时：等底层静态壁纸真的设好，再收掉动态壁纸宿主，
    /// 才不会「闪过」上一张固定壁纸。
    stop_live_after_set: Option<PathBuf>, // 字段 stop_live_after_set
    /// 后台动态壁纸首帧海报生成（单线程队列）。
    poster_tx: std::sync::mpsc::Sender<(PathBuf, PathBuf)>, // 字段 poster_tx
    poster_rx: Receiver<(PathBuf, bool)>, // 字段 poster_rx
    /// 已排入生成队列、尚未出结果的海报路径（去重，避免重复启动 mpv）。
    posters_pending: std::collections::HashSet<PathBuf>, // 字段 posters_pending
    /// 动态壁纸宿主操作（建窗口 / 起停 mpv）的提交槽与结果回传（见 [`LiveSlot`]）。
    live_slot: LiveSlot, // 字段 live_slot
    live_rx: Receiver<(Option<PathBuf>, Result<(), String>)>, // 字段 live_rx
    /// 「设置锁屏」需要提权时，后台等待 UAC 子进程的结果（避免 UI 线程等待）。
    lock_elev_rx: Option<Receiver<wp_infra_platform::platform::elevate::ElevationResult>>, // 字段 lock_elev_rx
    status: String,                                     // 字段 status
    tab: Tab,                                           // 字段 tab
    thumb: Thumbnailer,                                 // 字段 thumb
    tex_cache: HashMap<PathBuf, Option<TextureHandle>>, // 字段 tex_cache
    /// Insertion order of `tex_cache` keys, used for bounded eviction.（中文说明：用于、缓存）
    tex_order: Vec<PathBuf>, // 字段 tex_order
    preview: Option<(PathBuf, TextureHandle)>,          // 字段 preview
    applied_theme: usize,                               // 字段 applied_theme
    hotkey: wp_infra_platform::platform::hotkey::Hotkey, // 字段 hotkey
    tray: Option<wp_infra_platform::platform::tray::Tray>, // 字段 tray
    scan_rx: Option<Receiver<Vec<PathBuf>>>,            // 字段 scan_rx
    scanning: bool,                                     // 字段 scanning
    window_hidden: bool,                                // 字段 window_hidden
    /// Windows 系统材质是否真正生效；失败时为 false，继续用程序化玻璃。
    window_material_active: bool, // 字段/参数 window_material_active
    /// 托盘隐藏时，后台定时线程是否还需要叫醒 UI。固定壁纸且无感知时保持关闭。
    background_pulse: Arc<BackgroundPulse>, // 字段/参数 background_pulse
    /// 上次清理 / 补全轮播清单的时间（`sync_playlist` 限流）。
    playlist_sync_at: Instant, // 字段/参数 playlist_sync_at
    force_quit: bool, // 字段 force_quit
    /// 「关于 → 遇到问题？」里的反馈描述（仅当前会话保存，不写入配置）。
    feedback_text: String, // 字段/参数 feedback_text
    feedback_note: Option<String>, // 字段/参数 feedback_note
    /// 智能感知开启时，点窗口 × 先询问「退出程序 / 隐藏到托盘」。
    quit_prompt: bool, // 字段/参数 quit_prompt
    #[cfg(windows)] // 语句
    window_hwnd: isize, // 字段 window_hwnd
    monitors: usize,         // 字段 monitors
    primary_res: (i32, i32), // 字段 primary_res
    /// 系统休眠 / 显示变化后的壁纸恢复时刻（延迟执行，等 DWM / Explorer 稳定）。
    power_recover_at: Option<Instant>, // 字段/参数 power_recover_at
    /// 是否收到过「显示器已关闭」：只在重新点亮时恢复，避免普通唤醒也重启动态壁纸。
    power_display_off: bool, // 字段/参数 power_display_off
    /// 盖板当前是否合上（用于区分真正的「开盖」和偶发的盖板状态通知）。
    power_lid_closed: bool, // 字段/参数 power_lid_closed
    // Online daily wallpaper (Bing) state.（中文说明：状态）
    online_rx: // 执行语句
        Option<Receiver<Result<wp_engine_wallpaper::provider::online::OnlineImage, String>>>, // 字段 online_rx
    online_loading: bool, // 字段 online_loading
    online_img: Option<wp_engine_wallpaper::provider::online::OnlineImage>, // 字段 online_img
    online_tex: Option<TextureHandle>, // 字段 online_tex
    online_idx: u32,      // 字段 online_idx
    online_boot_checked: bool, // 字段 online_boot_checked
    last_online_auto: Instant, // 字段 last_online_auto
    // 网上壁纸库（多站点汇总：必应 / 彼岸图网 / MoeWalls / MotionBGs）状态。
    /// 浏览大类：`false` = 静态壁纸，`true` = 动态壁纸。
    web_dynamic: bool, // 字段 web_dynamic
    /// 清晰度筛选（全部 / 4K / 1080P）。
    web_resolution: wp_domain::config::WebResFilter, // 字段/参数 web_resolution
    web_items: Vec<wp_engine_wallpaper::provider::websrc::Item>, // 字段 web_items
    web_page: u32,                                                 // 字段 web_page
    web_has_more: bool,                                            // 字段 web_has_more
    web_only_fav: bool,                                            // 只看收藏
    web_error: Option<String>,                                     // 上次列表加载错误
    web_category: usize,                                           // 字段 web_category
    web_query: String,                                             // 字段 web_query
    web_search_active: bool,                                       // 字段 web_search_active
    /// 各站点的搜索结果 id（彼岸图网翻页需要）。
    web_search_ids: Vec<Option<u32>>, // 字段 web_search_ids
    web_loading: bool,                                             // 字段 web_loading
    web_loaded_once: bool,                                         // 字段 web_loaded_once
    web_list_rx: // 执行语句
        Option<Receiver<Result<wp_engine_wallpaper::provider::websrc::MergedPage, String>>>, // 字段 web_list_rx
    web_thumb: wp_engine_wallpaper::provider::websrc::ThumbWorker, // 字段 web_thumb
    web_thumbs: HashMap<String, Option<TextureHandle>>,              // 字段 web_thumbs
    web_thumb_order: Vec<String>,                                    // 字段 web_thumb_order
    web_full: HashMap<u64, Option<wp_engine_wallpaper::provider::websrc::Full>>, // 字段 web_full
    web_pending_item: Option<wp_engine_wallpaper::provider::websrc::Item>, // 字段 web_pending_item
    web_full_rx: Option< // 字段/参数 web_full_rx
        Receiver<( // 执行语句
            u64, // 传入或列举 u64
            Result<wp_engine_wallpaper::provider::websrc::Full, String>, // 执行语句
        )>, // 执行语句
    >, // 字段 web_full_rx
    web_preview_id: Option<u64>,                                             // 字段 web_preview_id
    web_preview_tex: Option<TextureHandle>,                                  // 字段 web_preview_tex
    /// 网上壁纸库详情预览要解码的本地原图路径（后台解码完成后上传纹理）。
    web_preview_want: Option<PathBuf>, // 字段 web_preview_want
    web_pending: Option<(u64, WebApply)>,                                    // 字段 web_pending
    web_busy: bool,                                                          // 字段 web_busy
    /// 进行中的动态壁纸（mp4）下载：可并发多个，每个各自带「下载完成后动作」。
    web_video_jobs: Vec<(Receiver<Result<PathBuf, String>>, WebVideoAfter)>, // 字段 web_video_jobs
    /// mpv 按需下载中（仅 Windows；不随安装包分发，缺失时联网下载）。
    mpv_dl_busy: bool, // 字段 mpv_dl_busy
    /// mpv 下载完成后要执行的动作（设为动态壁纸 / 设为锁屏）。
    mpv_after: Option<AfterMpv>, // 字段 mpv_after
    mpv_dl_rx: Option<Receiver<Result<PathBuf, String>>>,                    // 字段 mpv_dl_rx
    wallpaper_managers: Vec<String>, // 字段 wallpaper_managers
    /// Compact (phone/tablet or narrow window) layout with a bottom nav bar.（中文说明：窗口、表）
    compact: bool, // 字段 compact
    /// Android 系统栏安全区（状态栏高度），单位为 egui 点。
    safe_top: f32, // 字段 safe_top
    /// Android 系统栏安全区（虚拟导航 / 手势条高度），单位为 egui 点。
    safe_bottom: f32, // 字段 safe_bottom
    /// 上次刷新系统栏安全区的时间（限流，避免每帧都做 JNI 调用）。
    #[cfg_attr(not(target_os = "android"), allow(dead_code))] // 语句
    safe_poll: Instant, // 字段 safe_poll
    /// Per-album display limit (pages of `PAGE_IMAGES`), grows via "load more".（中文说明：加载、显示器）
    album_limits: HashMap<String, usize>, // 字段 album_limits
    /// Active screen-size adaptation screenshot run (from `--shots <dir>`).（中文说明：运行、屏幕）
    shot: Option<wp_ui_kit::shot::Shooter>, // 字段 shot
    /// 是否已按显示器可用范围校正过初始窗口尺寸（只做一次）。
    window_fitted: bool, // 字段 window_fitted
    /// 移动端「壁纸详情」页：点开卡片后用整页展示预览和操作。
    detail_path: Option<PathBuf>, // 字段/参数 detail_path
    /// 手机端当前页是否由底部导航打开；用于切换到全屏页面并显示返回按钮。
    nav_from_mobile: bool, // 字段/参数 nav_from_mobile
    /// 由开机自启项启动：恢复上次壁纸后隐藏主窗口，避免抢焦点。
    autostart_launch: bool, // 字段/参数 autostart_launch
    // ---- v2：智能感知 ----
    /// 三态状态机（在场 / 倒计时 / 锁定 / 陌生人）。
    sense: crate::sense_api::SenseEngine, // 字段/参数 sense
    /// 摄像头采集线程；没有摄像头时智能感知暂停，不读取键鼠空闲。
    sense_cam: Option<crate::sense_api::camera::CameraWorker>, // 字段/参数 sense_cam
    /// 当前线程对应的摄像头配置（设备变化时重启）。
    sense_cam_key: String, // 字段/参数 sense_cam_key
    sense_cam_status: String, // 字段/参数 sense_cam_status
    sense_cam_error: Option<String>, // 字段/参数 sense_cam_error
    sense_cam_live: bool, // 字段/参数 sense_cam_live
    /// 最近一帧摄像头画面的到达时间；用于识别「线程未报错但画面已停顿」。
    sense_last_frame_at: Instant, // 字段/参数 sense_last_frame_at
    sense_cam_retry_at: Instant, // 字段/参数 sense_cam_retry_at
    /// 下一次定时身份验证；解锁期间的多脸巡检由采集线程独立执行。
    sense_next_verify: Instant, // 字段/参数 sense_next_verify
    sense_last_verify: Option<Instant>, // 字段/参数 sense_last_verify
    /// 本轮解锁期间连续失败的定时身份验证次数。
    sense_verify_failures: u32, // 字段/参数 sense_verify_failures
    /// 模型下载线程与进度。
    sense_model_rx: Option<( // 字段/参数 sense_model_rx
        FaceModelKind, // 构造或分支 FaceModelKind
        std::sync::mpsc::Receiver<wp_domain::domain::sense::model::DownloadMsg>, // 字段/参数 std
        Arc<std::sync::atomic::AtomicBool>, // 执行语句
    )>, // 执行语句
    sense_model_downloaded: u64, // 字段/参数 sense_model_downloaded
    sense_model_total: u64, // 字段/参数 sense_model_total
    sense_model_error: Option<String>, // 字段/参数 sense_model_error
    sense_model_errors: HashMap<FaceModelKind, String>, // 字段/参数 sense_model_errors
    sense_model_retry_at: HashMap<FaceModelKind, Instant>, // 字段/参数 sense_model_retry_at
    sense_model_queue: VecDeque<FaceModelKind>, // 字段/参数 sense_model_queue
    sense_runtime_rx: Option<Receiver<Result<String, String>>>, // 字段/参数 sense_runtime_rx
    /// 运行库下载线程的取消令牌，关闭总开关时置位。
    sense_runtime_cancel: Option<Arc<std::sync::atomic::AtomicBool>>, // 字段/参数 sense_runtime_cancel
    sense_runtime_ready: bool, // 字段/参数 sense_runtime_ready
    sense_runtime_error: Option<String>, // 字段/参数 sense_runtime_error
    sense_runtime_retry_at: Option<Instant>, // 字段/参数 sense_runtime_retry_at
    /// 下载模型后自动开始录入的姓名。
    sense_pending_enroll: Option<String>, // 字段/参数 sense_pending_enroll
    /// 实时预览纹理与最新识别结果。
    sense_preview_tex: Option<TextureHandle>, // 字段/参数 sense_preview_tex
    sense_latest: Option<crate::sense_api::camera::CamUpdate>, // 字段/参数 sense_latest
    /// 本地人脸库（与采集线程共享）。
    sense_gallery: Arc<RwLock<crate::sense_api::face::FaceStore>>, // 字段/参数 sense_gallery
    sense_enroll: Option<SenseEnrollUi>, // 字段/参数 sense_enroll
    /// 应用级锁屏覆盖层。
    sense_lock_ui: bool, // 字段/参数 sense_lock_ui
    sense_lock_apply: bool, // 字段/参数 sense_lock_apply
    sense_unlock_apply: bool, // 字段/参数 sense_unlock_apply
    sense_lock_prev_fullscreen: bool, // 字段/参数 sense_lock_prev_fullscreen
    sense_lock_prev_hidden: bool, // 字段/参数 sense_lock_prev_hidden
    sense_lock_prev_minimized: bool, // 字段/参数 sense_lock_prev_minimized
    /// 解锁后等一帧再隐藏，确保 Fullscreen(false) 已生效，托盘恢复尺寸不会丢。
    sense_pending_tray_hide: bool, // 字段/参数 sense_pending_tray_hide
    /// 解锁后等一帧再最小化，避免全屏切换与最小化同帧互相打架。
    sense_pending_minimize: bool, // 字段/参数 sense_pending_minimize
    /// 感知事件日志（倒序，最多 40 条）。
    sense_events: Vec<(String, String)>, // 字段/参数 sense_events
    /// 今日统计。
    sense_stats: crate::sense_api::DailyStats, // 字段/参数 sense_stats
    /// 上一次锁定动作的结果，用于 UI 如实反馈。
    sense_lock_result: Option<String>, // 字段/参数 sense_lock_result
    /// 壁纸是否因离开被虚化。
    sense_blurred: bool, // 字段/参数 sense_blurred
    /// 虚化前使用的壁纸（用于还原）。
    sense_blur_restore: Option<PathBuf>, // 字段/参数 sense_blur_restore
    /// 后台虚化 / 还原任务。
    sense_blur_rx: Option<Receiver<Result<PathBuf, String>>>, // 字段/参数 sense_blur_rx
    // ---- v2：华硕硬件 ----
    /// 后台采样线程（Aura / 风扇 / 系统概览）。
    armoury: Option<crate::hw_api::ArmouryWorker>, // 字段/参数 armoury
    /// 华硕 `ADU.exe` 句柄泄漏守护线程（后台常驻）。
    adu_guard: crate::hw_api::adu_guard::AduGuardWorker, // 字段/参数 adu_guard
    /// 灯效下发中的接收端（Aura 提交约 10 秒）。
    aura_apply_rx: Option<Receiver<Result<(), String>>>, // 字段/参数 aura_apply_rx
    /// 下发期间又有新改动：完成后自动用最新配置再下发一次。
    aura_apply_pending: bool, // 字段/参数 aura_apply_pending
    /// 最近一次下发结果。
    aura_apply_msg: Option<(bool, String)>, // 字段/参数 aura_apply_msg
    /// 键盘下发中的接收端。
    keyboard_apply_rx: Option<Receiver<Result<String, String>>>, // 字段/参数 keyboard_apply_rx
    /// 最近一次键盘下发结果。
    keyboard_apply_msg: Option<(bool, String)>, // 字段/参数 keyboard_apply_msg
    /// 键盘恢复出厂命令已发出，成功后把本地键盘配置同步回默认值。
    keyboard_reset_pending: bool, // 字段/参数 keyboard_reset_pending
    /// 鼠标下发中的接收端。
    mouse_apply_rx: Option<Receiver<Result<String, String>>>, // 字段/参数 mouse_apply_rx
    /// 最近一次鼠标下发结果。
    mouse_apply_msg: Option<(bool, String)>, // 字段/参数 mouse_apply_msg
    /// 鼠标恢复出厂命令已发出，成功后把本地鼠标配置同步回默认值。
    mouse_reset_pending: bool, // 字段/参数 mouse_reset_pending
    /// 硬件页是否已激活过后台采样。
    armoury_active: bool, // 字段/参数 armoury_active
    // ---- 媒体：音乐 / 视频 ----
    /// 后台扫描结果；`None` 表示还没有发起扫描。
    media_lib: Option<crate::media_api::Library>, // 字段/参数 media_lib
    media_scan_rx: Option<Receiver<crate::media_api::Library>>, // 字段/参数 media_scan_rx
    /// 已经发起过一次自动扫描（之后即使库为空也不重复扫描）。
    media_scanned: bool, // 字段/参数 media_scanned
    /// 正在后台准备 mpv（首次可能需要下载），避免阻塞 egui 主线程。
    media_start_rx: Option<Receiver<Result<crate::media_api::Mpv, String>>>, // 字段/参数 media_start_rx
    /// 等 mpv 就绪后要播放的媒体。
    media_pending: Option<(crate::media_api::Kind, u64)>, // 字段/参数 media_pending
    /// 播放器刚就绪时是否直接进入全屏（视频页「全屏播放」且尚未开播）。
    media_start_fullscreen: bool, // 字段/参数 media_start_fullscreen
    /// 当前音乐 / 视频播放器实例。两者共用一套控制，但只保留最近打开的那个。
    media_mpv: Option<crate::media_api::Mpv>, // 字段/参数 media_mpv
    /// 播放器实例对应的媒体种类（决定切歌时从哪里取列表）。
    media_kind: crate::media_api::Kind, // 字段/参数 media_kind
    /// 当前正在播放的媒体 id / 选中项（跨页保持）。
    media_playing: Option<u64>, // 字段/参数 media_playing
    media_selected: crate::media_api::Selection, // 字段/参数 media_selected
    media_error: Option<String>, // 字段/参数 media_error
    /// 播放器状态快照（每帧从 mpv 拉取，供页面无锁读取）。
    media_state: crate::media_api::State, // 字段/参数 media_state
    // ---- 视频分区：电视直播 ----
    /// 隐藏 WebView2 鉴权宿主 + 原生 mpv / 官方播放器状态机。
    live: crate::live_api::LiveController, // 字段/参数 live
    /// 直播页的筛选、搜索与选中频道（不持久化）。
    live_ui: crate::pages_api::live::LiveUiState, // 字段/参数 live_ui
    // ---- 远程桌面分区（Aurora Desk） ----
    remote: crate::remote_api::RemoteController, // 字段/参数 remote
    remote_ui: crate::pages_api::remote::RemoteUiState, // 字段/参数 remote_ui
    /// 本帧电视直播内嵌舞台矩形（逻辑坐标），每帧计算后同步给宿主窗口。
    live_stage_rect: Option<egui::Rect>, // 字段/参数 live_stage_rect
    /// 音乐库：咪咕音乐分类歌曲（只保留免费完整曲目，由本程序 mpv 播放）。
    music_library: crate::media_api::musiclib::MusicLibrary, // 字段/参数 music_library
    /// 音乐库专用播放器：与本地音乐播放器完全隔离。
    library_mpv: Option<crate::media_api::Mpv>, // 字段/参数 library_mpv
    library_state: crate::media_api::State, // 字段/参数 library_state
    library_start_rx: Option<Receiver<Result<crate::media_api::Mpv, String>>>, // 字段/参数 library_start_rx
    library_pending: Option<(crate::media_api::musiclib::Song, String)>, // 字段/参数 library_pending
    /// 音乐库封面图：后台下载 + 解码，UI 线程只消费纹理。
    music_cover_worker: wp_engine_wallpaper::provider::websrc::ThumbWorker, // 字段/参数 music_cover_worker
    music_covers: HashMap<String, Option<TextureHandle>>, // 字段/参数 music_covers
    music_cover_order: Vec<String>, // 字段/参数 music_cover_order
} // 块结束

impl App { // 实现方法或特征
    // 实现
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self { // 定义公开函数 new
        // 函数 new
        let mut cfg = Config::load(); // 变量 cfg
                                      // 本地人脸库是唯一事实来源；旧配置里的姓名仅同步用于兼容显示。
        let gallery_store = crate::sense_api::face::FaceStore::load(); // 绑定变量 gallery_store
        cfg.sense.authorized_faces = // 赋值 cfg.sense.authorized_...
            gallery_store // 执行语句
                .names() // 调用方法 names
                .into_iter() // 调用方法 into_iter
                .fold(Vec::new(), |mut names, name| { // 调用方法 fold
                    if !names.contains(&name) { // 条件判断
                        names.push(name); // 执行语句
                    } // 结束代码块
                    names // 执行语句
                }); // 结束代码块
        let sense_gallery = Arc::new(RwLock::new(gallery_store)); // 绑定变量 sense_gallery
        // Repair stale paths left by older builds, and mirror the persisted（中文说明：路径）
        // switch into the current platform's registration on every launch.（中文说明）
        let autostart_error = // 绑定变量 autostart_error
            wp_infra_platform::platform::autostart::reconcile(cfg.autostart).err(); // 字段/参数 wp_infra_platform
        theme::set_ui_style(&cfg.ui_style); // 字段/参数 theme
        theme::set_glass_quality(&cfg.glass_quality); // 字段/参数 theme
        theme::set_reduce_motion(cfg.reduce_motion); // 字段/参数 theme
        wp_engine_wallpaper::wallpaper::livewall::set_windows_options( // 字段/参数 wp_engine_wallpaper
            cfg.live_backend, // 执行语句
            cfg.live_gpu, // 执行语句
            cfg.live_pause_on_occluded, // 执行语句
        ); // 执行语句
        theme::apply(&cc.egui_ctx, cfg.theme == 1); // 调用 apply
        let window_material_active = cfg.window_material // 绑定变量 window_material_active
            && wp_infra_platform::platform::window_material::apply(cc, cfg.theme == 1); // 执行语句
        // 让滚动条常驻可见（实心、会占位）：右侧内容「可上下滑动」一目了然，
        // 且不会像浮动滚动条那样遮住最右侧的内容。
        cc.egui_ctx.style_mut(|s| { // 执行语句
            // 调用 style_mut
            s.spacing.scroll = egui::style::ScrollStyle::solid(); // 语句
        }); // 语句
            // 恢复上次「网上壁纸库」的分类 / 关键词 / 收藏筛选。
        let web_dynamic = cfg.web_dynamic; // 变量 web_dynamic
        let web_resolution = cfg.web_resolution; // 绑定变量 web_resolution
        let web_cat = cfg.web_category; // 变量 web_cat
        let web_query = cfg.web_query.clone(); // 变量 web_query
        let web_search_active = cfg.web_search_active; // 变量 web_search_active
        let web_only_fav = cfg.web_only_fav; // 变量 web_only_fav
                                             // 后台工作线程：静态壁纸设置 / 视频截帧、动态壁纸首帧海报生成。
        let (wall_tx, wall_rx) = spawn_wall_worker(); // 调用 let
        let (poster_tx, poster_rx) = spawn_poster_worker(); // 调用 let
        let (live_slot, live_rx) = spawn_live_worker(); // 调用 let
                                                        // 安装「问题看门狗」：卡死 / 崩溃 / 功能异常自动上报到 GitHub Issues。
        crate::report_api::install(cfg.report_enabled, cfg.report_token.clone()); // 调用 install
                                                                                                    // 把 egui 上下文交给监控线程：它会在空闲 / 隐藏到托盘时主动请求重绘，
                                                                                                    // 避免「界面没在重绘」被误判成卡死。
        crate::report_api::bind_ui(cc.egui_ctx.clone()); // 调用 bind_ui
                                                                           // 监听系统休眠 / 唤醒 / 合盖 / 显示器变化：唤醒后主动恢复壁纸，
                                                                           // 并保证动态壁纸不会阻止系统正常息屏 / 休眠。
        wp_infra_platform::platform::power::install(cc.egui_ctx.clone()); // 字段/参数 wp_infra_platform
        // 清理旧版本 Aura 采样留下的临时文件；只是读目录，不启动 PowerShell。
        crate::hw_api::aura::cleanup_stale_files(); // 字段/参数 crate
        let adu_guard = crate::hw_api::adu_guard::AduGuardWorker::start( // 绑定变量 adu_guard
            cfg.armoury.adu_guard.clone(), // 执行语句
            config_dir().join("adu-guard-history.json"), // 调用 config_dir
        ); // 执行语句
        crate::report_api::note("应用启动"); // 语句
        #[cfg(windows)] // 语句
        let window_hwnd = { // 绑定变量 window_hwnd
            // 变量 window_hwnd
            use raw_window_handle::{HasWindowHandle, RawWindowHandle}; // 引入依赖
            cc.window_handle() // 语句
                .ok() // 语句
                .and_then(|h| match h.as_raw() { // 映射转换值
                    // 语句
                    RawWindowHandle::Win32(w) => Some(w.hwnd.get()), // 匹配分支
                    _ => None,                                       // 匹配分支
                }) // 语句
                .unwrap_or(0) // 语句
        }; // 块结束
        #[cfg(windows)] // 语句
        crate::report_api::set_main_window(window_hwnd); // 让看门狗用系统「无响应」判定
        let initial_face_model = cfg.sense.face_model; // 绑定变量 initial_face_model
        let mut app = Self { // 变量 app
            applied_theme: cfg.theme, // 字段 applied_theme
            cfg, // 语句
            images: Vec::new(), // 字段 images
            albums: Vec::new(), // 字段 albums
            permission_issues: Vec::new(), // 字段 permission_issues
            current: None, // 字段 current
            last_switch: Instant::now(), // 字段 last_switch
            posters_warmed: false, // 字段 posters_warmed
            previewer: wp_engine_wallpaper::wallpaper::thumbs::Previewer::new(), // 字段 previewer
            preview_src: None, // 字段 preview_src
            wall_tx, // 字段 wall_tx
            wall_rx, // 字段 wall_rx
            pending_live: None, // 字段 pending_live
            live_video_active: None, // 字段/参数 live_video_active
            stop_live_after_set: None, // 字段 stop_live_after_set
            poster_tx, // 字段 poster_tx
            poster_rx, // 字段 poster_rx
            posters_pending: std::collections::HashSet::new(), // 字段 posters_pending
            live_slot, // 字段 live_slot
            live_rx, // 字段 live_rx
            lock_elev_rx: None, // 字段 lock_elev_rx
            status: String::new(), // 字段 status
            tab: Tab::Web4k, // 字段 tab（默认进入「网上壁纸库」）
            thumb: Thumbnailer::new(), // 字段 thumb
            tex_cache: HashMap::new(), // 字段 tex_cache
            tex_order: Vec::new(), // 字段 tex_order
            preview: None, // 字段 preview
            hotkey: wp_infra_platform::platform::hotkey::start(cc.egui_ctx.clone()), // 字段 hotkey
            tray: None, // 字段 tray
            scan_rx: None, // 字段 scan_rx
            scanning: false, // 字段 scanning
            window_hidden: false, // 字段 window_hidden
            window_material_active, // 字段 window_material_active
            background_pulse: Arc::new(BackgroundPulse::new()), // 字段/参数 background_pulse
            playlist_sync_at: Instant::now() - Duration::from_secs(60), // 字段/参数 playlist_sync_at
            force_quit: false, // 字段 force_quit
            feedback_text: String::new(), // 字段/参数 feedback_text
            feedback_note: None, // 字段/参数 feedback_note
            quit_prompt: false, // 字段/参数 quit_prompt
            #[cfg(windows)] // 语句
            window_hwnd, // 语句
            monitors: wallpaper::monitor_count(), // 字段 monitors
            primary_res: wallpaper::primary_resolution(), // 字段 primary_res
            power_recover_at: None, // 字段/参数 power_recover_at
            power_display_off: false, // 字段/参数 power_display_off
            power_lid_closed: false, // 字段/参数 power_lid_closed
            online_rx: None, // 字段 online_rx
            online_loading: false, // 字段 online_loading
            online_img: None, // 字段 online_img
            online_tex: None, // 字段 online_tex
            online_idx: 0, // 字段 online_idx
            online_boot_checked: false, // 字段 online_boot_checked
            last_online_auto: Instant::now(), // 字段 last_online_auto
            web_dynamic, // 字段 web_dynamic
            web_resolution, // 传入或列举 web_resolution
            web_items: Vec::new(), // 字段 web_items
            web_page: 1, // 字段 web_page
            web_has_more: false, // 字段 web_has_more
            web_only_fav, // 只看收藏
            web_error: None, // 上次列表加载错误
            web_category: web_cat // 字段/参数 web_category
                .min(wp_engine_wallpaper::provider::websrc::merged_categories_for(web_dynamic, web_resolution).len().saturating_sub(1)), // 调用方法 min
            web_query, // 字段 web_query
            web_search_active, // 字段 web_search_active
            web_search_ids: vec![None; wp_engine_wallpaper::provider::websrc::SOURCES.len()], // 字段 web_search_ids
            web_loading: false, // 字段 web_loading
            web_loaded_once: false, // 字段 web_loaded_once
            web_list_rx: None, // 字段 web_list_rx
            web_thumb: wp_engine_wallpaper::provider::websrc::ThumbWorker::new(config_dir().join("webwall")), // 字段 web_thumb
            web_thumbs: HashMap::new(), // 字段 web_thumbs
            web_thumb_order: Vec::new(), // 字段 web_thumb_order
            web_full: HashMap::new(), // 字段 web_full
            web_pending_item: None, // 字段 web_pending_item
            web_full_rx: None, // 字段 web_full_rx
            web_preview_id: None, // 字段 web_preview_id
            web_preview_tex: None, // 字段 web_preview_tex
            web_preview_want: None, // 字段 web_preview_want
            web_pending: None, // 字段 web_pending
            web_busy: false, // 字段 web_busy
            web_video_jobs: Vec::new(), // 字段 web_video_jobs
            mpv_dl_busy: false, // 字段 mpv_dl_busy
            mpv_after: None, // 字段 mpv_after
            mpv_dl_rx: None, // 字段 mpv_dl_rx
            wallpaper_managers: wallpaper::conflicting_wallpaper_managers(), // 字段 wallpaper_managers
            compact: false, // 字段 compact
            safe_top: 0.0, // 字段 safe_top
            safe_bottom: 0.0, // 字段 safe_bottom
            safe_poll: Instant::now() - Duration::from_secs(10), // 字段 safe_poll
            album_limits: HashMap::new(), // 字段 album_limits
            shot: wp_ui_kit::shot::Shooter::from_env(), // 字段 shot
            window_fitted: false, // 字段 window_fitted
            detail_path: None, // 字段/参数 detail_path
            nav_from_mobile: false, // 字段/参数 nav_from_mobile
            autostart_launch: wp_infra_platform::platform::autostart::started_from_autostart(), // 字段/参数 autostart_launch
            sense: crate::sense_api::SenseEngine::default(), // 字段/参数 sense
            sense_cam: None, // 字段/参数 sense_cam
            sense_cam_key: String::new(), // 字段/参数 sense_cam_key
            sense_cam_status: String::new(), // 字段/参数 sense_cam_status
            sense_cam_error: None, // 字段/参数 sense_cam_error
            sense_cam_live: false, // 字段/参数 sense_cam_live
            sense_last_frame_at: Instant::now(), // 字段/参数 sense_last_frame_at
            sense_cam_retry_at: Instant::now(), // 字段/参数 sense_cam_retry_at
            sense_next_verify: Instant::now() + Duration::from_secs(180), // 字段/参数 sense_next_verify
            sense_last_verify: None, // 字段/参数 sense_last_verify
            sense_verify_failures: 0, // 字段/参数 sense_verify_failures
            sense_model_rx: None, // 字段/参数 sense_model_rx
            sense_model_downloaded: 0, // 字段/参数 sense_model_downloaded
            sense_model_total: initial_face_model.size(), // 字段/参数 sense_model_total
            sense_model_error: None, // 字段/参数 sense_model_error
            sense_model_errors: HashMap::new(), // 字段/参数 sense_model_errors
            sense_model_retry_at: HashMap::new(), // 字段/参数 sense_model_retry_at
            sense_model_queue: VecDeque::new(), // 字段/参数 sense_model_queue
            sense_runtime_rx: None, // 字段/参数 sense_runtime_rx
            sense_runtime_cancel: None, // 字段/参数 sense_runtime_cancel
            sense_runtime_ready: !cfg!(windows), // 字段/参数 sense_runtime_ready
            sense_runtime_error: None, // 字段/参数 sense_runtime_error
            sense_runtime_retry_at: None, // 字段/参数 sense_runtime_retry_at
            sense_pending_enroll: None, // 字段/参数 sense_pending_enroll
            sense_preview_tex: None, // 字段/参数 sense_preview_tex
            sense_latest: None, // 字段/参数 sense_latest
            sense_gallery, // 传入或列举 sense_gallery
            sense_enroll: None, // 字段/参数 sense_enroll
            sense_lock_ui: false, // 字段/参数 sense_lock_ui
            sense_lock_apply: false, // 字段/参数 sense_lock_apply
            sense_unlock_apply: false, // 字段/参数 sense_unlock_apply
            sense_lock_prev_fullscreen: false, // 字段/参数 sense_lock_prev_fullscreen
            sense_lock_prev_hidden: false, // 字段/参数 sense_lock_prev_hidden
            sense_lock_prev_minimized: false, // 字段/参数 sense_lock_prev_minimized
            sense_pending_tray_hide: false, // 字段/参数 sense_pending_tray_hide
            sense_pending_minimize: false, // 字段/参数 sense_pending_minimize
            sense_events: Vec::new(), // 字段/参数 sense_events
            sense_stats: wp_domain::domain::sense::stats::DailyStats::load(), // 字段/参数 sense_stats
            sense_lock_result: None, // 字段/参数 sense_lock_result
            sense_blurred: false, // 字段/参数 sense_blurred
            sense_blur_restore: None, // 字段/参数 sense_blur_restore
            sense_blur_rx: None, // 字段/参数 sense_blur_rx
            armoury: None, // 字段/参数 armoury
            adu_guard, // 传入或列举 adu_guard
            aura_apply_rx: None, // 字段/参数 aura_apply_rx
            aura_apply_pending: false, // 字段/参数 aura_apply_pending
            aura_apply_msg: None, // 字段/参数 aura_apply_msg
            keyboard_apply_rx: None, // 字段/参数 keyboard_apply_rx
            keyboard_apply_msg: None, // 字段/参数 keyboard_apply_msg
            keyboard_reset_pending: false, // 字段/参数 keyboard_reset_pending
            mouse_apply_rx: None, // 字段/参数 mouse_apply_rx
            mouse_apply_msg: None, // 字段/参数 mouse_apply_msg
            mouse_reset_pending: false, // 字段/参数 mouse_reset_pending
            armoury_active: false, // 字段/参数 armoury_active
            media_lib: None, // 字段/参数 media_lib
            media_scan_rx: None, // 字段/参数 media_scan_rx
            media_scanned: false, // 字段/参数 media_scanned
            media_start_rx: None, // 字段/参数 media_start_rx
            media_pending: None, // 字段/参数 media_pending
            media_start_fullscreen: false, // 字段/参数 media_start_fullscreen
            media_mpv: None, // 字段/参数 media_mpv
            media_kind: crate::media_api::Kind::Audio, // 字段/参数 media_kind
            media_playing: None, // 字段/参数 media_playing
            media_selected: crate::media_api::Selection::default(), // 字段/参数 media_selected
            media_error: None, // 字段/参数 media_error
            media_state: crate::media_api::State::default(), // 字段/参数 media_state
            live: crate::live_api::LiveController::new(), // 字段/参数 live
            live_ui: crate::pages_api::live::LiveUiState::default(), // 字段/参数 live_ui
            remote: crate::remote_api::RemoteController::new(), // 字段/参数 remote
            remote_ui: crate::pages_api::remote::RemoteUiState::default(), // 字段/参数 remote_ui
            live_stage_rect: None, // 字段/参数 live_stage_rect
            music_library: crate::media_api::musiclib::MusicLibrary::new(), // 字段/参数 music_library
            library_mpv: None, // 字段/参数 library_mpv
            library_state: crate::media_api::State::default(), // 字段/参数 library_state
            library_start_rx: None, // 字段/参数 library_start_rx
            library_pending: None, // 字段/参数 library_pending
            music_cover_worker: wp_engine_wallpaper::provider::websrc::ThumbWorker::new( // 字段/参数 music_cover_worker
                config_dir().join("musiclib"), // 调用 config_dir
            ), // 结束代码块
            music_covers: HashMap::new(), // 字段/参数 music_covers
            music_cover_order: Vec::new(), // 字段/参数 music_cover_order
        }; // 块结束
           // Optional deep-link to a tab, e.g. `wallpaper-rs --tab settings`.（中文说明：可选）
        if let Some(pos) = std::env::args().position(|a| a == "--tab") { // 模式匹配条件分支
            // 条件分支
            if let Some(name) = std::env::args().nth(pos + 1) { // 模式匹配条件分支
                // 条件分支
                app.tab = match name.to_ascii_lowercase().as_str() { // 赋值 app.tab
                    // 语句
                    "sense" => Tab::Sense,                // 智能感知
                    "policy" => Tab::Policy,              // 锁屏策略
                    "dashboard" => Tab::Dashboard,        // 控制面板
                    "devices" => Tab::Devices,            // 设备
                    "keyboard" | "atk" => Tab::Keyboard,  // ATK 键盘
                    "mouse" | "em915" => Tab::Mouse,      // 达尔优 EM915 鼠标
                    "lighting" | "aura" => Tab::Lighting, // 灯效
                    "fan" | "fanxpert" => Tab::Fan,       // 风扇
                    "adu" | "aduguard" | "adu_guard" => Tab::AduGuard, // ADU 句柄守护
                    "web" | "netbian" | "web4k" => Tab::Web4k, // 匹配分支
                    "slideshow" => Tab::Slideshow,        // 匹配分支
                    "online" => Tab::Online,              // 匹配分支
                    "music" | "audio" => Tab::Music,      // 音乐
                    "music-library" | "musiclibrary" | "migu" => Tab::MusicLibrary, // 咪咕音乐库
                    "video" | "videos" => Tab::Video,     // 视频
                    "live" | "tv" | "television" => Tab::Live, // 电视直播
                    "remote" | "aurora" => Tab::RemoteConnect, // 远程连接
                    "remote-host" | "host" => Tab::RemoteHost, // 本机共享
                    "remote-settings" => Tab::RemoteSettings, // 远程设置
                    "settings" => Tab::Settings,          // 匹配分支
                    "about" => Tab::About,                // 匹配分支
                    _ => Tab::Library,                    // 匹配分支
                }; // 块结束
            } // 块结束
        } // 块结束
        if let Some(sh) = app.shot.as_ref() { // 模式匹配条件分支
            // 条件分支
            wp_ui_kit::shot::ensure_dir(&sh.dir); // 调用 ensure_dir
        } // 块结束
          // Install the system-tray icon (needed to restore the window after the（中文说明：窗口）
          // user hides it by clicking "X"). `None` means the platform has no tray;（中文说明）
          // in that case we fall back to the global-hotkey restore path.（中文说明：路径）
        #[cfg(windows)] // 语句
        let tray_hwnd = window_hwnd; // 变量 tray_hwnd
        #[cfg(not(windows))] // 语句
        let tray_hwnd = 0isize; // 变量 tray_hwnd
        app.tray = // 赋值 app.tray
            wp_infra_platform::platform::tray::Tray::install(cc.egui_ctx.clone(), tray_hwnd); // 语句
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            // The UI thread may stop receiving redraws while the window is（中文说明：读取、停止）
            // minimized. Handle single-instance activation on a dedicated（中文说明：处理）
            // thread so opening the app always restores the running window.（中文说明：读取、存储）
            let c = cc.egui_ctx.clone(); // 绑定变量 c
            let hwnd = window_hwnd; // 绑定变量 hwnd
            std::thread::spawn(move || { // 字段/参数 std
                let mut announced = false; // 声明可变变量 announced
                loop { // 持续循环
                    std::thread::sleep(Duration::from_millis(200)); // 字段/参数 std
                    if crate::instances::show_request_pending() { // 条件判断
                        unsafe { wp_infra_platform::platform::winhide::show_from_tray(hwnd) }; // 不安全代码块
                        if !announced { // 条件判断
                            crate::report_api::note("单实例：原生线程唤回主界面"); // 字段/参数 crate
                            announced = true; // 赋值 announced
                        } // 结束代码块
                        c.request_repaint(); // 执行语句
                    } else { // 否则分支
                        announced = false; // 赋值 announced
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        // 托盘隐藏时只为真正需要的后台任务叫醒 UI；固定壁纸 + 无感知时线程
        // 阻塞在条件变量上，不产生任何周期性唤醒。
        { // 开始代码块
            let c = cc.egui_ctx.clone(); // 绑定变量 c
            let pulse = app.background_pulse.clone(); // 绑定变量 pulse
            std::thread::spawn(move || loop { // 字段/参数 std
                pulse.wait(); // 执行语句
                c.request_repaint(); // 执行语句
                // 保持 1Hz 的后台定时精度；任务结束后下一轮会重新阻塞。
                std::thread::sleep(Duration::from_secs(1)); // 字段/参数 std
            }); // 结束代码块
        } // 块结束
        app.scan(); // 语句
        if app.cfg.sense.enable { // 条件判断
            app.start_sense_camera(); // 执行语句
            // 只有确实启用了智能感知（且本地有人脸档案）才准备大模型与 GPU 运行库。
            app.bootstrap_sense_dependencies(); // 执行语句
        } // 结束代码块
        #[cfg(target_os = "android")] // 条件编译属性
        if let Err(error) = wp_domain::android_bridge::request_media_permissions() { // 模式匹配条件分支
            app.status = format!("请求媒体权限失败：{error}"); // 赋值 app.status
        } // 结束代码块
        #[cfg(target_os = "android")] // 条件编译属性
        { // 开始代码块
            // BootReceiver posts this fallback in case Android refuses the（中文说明：回退）
            // background Activity launch. If we are now visible, it is stale.（中文说明）
            let _ = wp_domain::android_bridge::clear_boot_notification(); // 绑定变量 _
        } // 结束代码块
        // 打开软件时若播放模式已是「轮播」，默认就开始轮播，并**立刻先换一张**，
        // 随后按「间隔」一张一张地换（不必再点「▶ 开始轮播」）。
        if app.cfg.mode == Mode::Slideshow { // 条件判断
            // 条件分支
            app.cfg.running = true; // 语句
            app.advance(&cc.egui_ctx); // 打开瞬间立刻换下一张
        } else if app.autostart_launch { // 否则若满足条件
            // 固定壁纸模式的开机自启：把上次壁纸（包括动态视频）真正恢复，
            // 而不是只把主窗口打开。
            if let Some(path) = app.current_path().filter(|path| path.is_file()) { // 模式匹配条件分支
                app.apply_path(&cc.egui_ctx, &path); // 执行语句
            } // 结束代码块
        } // 块结束
        if let Some(error) = autostart_error { // 模式匹配条件分支
            app.status = format!("开机自启同步失败：{error}"); // 赋值 app.status
        } // 结束代码块
        app // 语句
    } // 块结束

    fn scan(&mut self) { // 定义函数 scan
        // 函数 scan
        self.images.clear(); // 语句
        self.albums.clear(); // 语句
        self.permission_issues.clear(); // 语句
        self.thumb.reset(); // 语句
        self.tex_cache.clear(); // 语句
        self.tex_order.clear(); // 语句
        self.preview = None; // 语句
        self.current = None; // 语句
        if let Some(folder) = self.cfg.folder.clone() { // 模式匹配条件分支
            // 条件分支
            if folder.exists() { // 条件判断
                // 条件分支
                let mut files = Vec::new(); // 变量 files
                let mut denied = Vec::new(); // 变量 denied
                if wp_infra_platform::platform::permissions::probe_dir(&folder) // 条件分支
                    == wp_infra_platform::platform::permissions::PermissionState::Denied // 执行语句
                // 语句
                { // 开始代码块
                    // 语句
                    denied.push(folder.clone()); // 语句
                } // 块结束
                collect_images(&folder, self.cfg.recursive, &mut files, &mut denied); // 调用 collect_images
                denied.sort(); // 语句
                denied.dedup(); // 语句
                files.sort(); // 语句
                if self.cfg.wallpaper_only { // 条件判断
                    // 条件分支
                    // 视频（动态壁纸）无法用图片头判断尺寸，直接保留。
                    files.retain(|p| { // 执行语句
                        // 调用 retain
                        wp_engine_wallpaper::wallpaper::thumbs::is_video_file(p) // 字段/参数 wp_engine_wallpaper
                            || wp_engine_wallpaper::wallpaper::thumbs::is_wallpaper_file(p) // 执行语句
                        // 语句
                    }); // 语句
                } // 块结束
                self.images = files; // 语句
                self.albums = // 赋值 self.albums
                    wp_domain::domain::wallpaper::albums::build_albums(&self.images, Some(&folder)); // 语句
                self.permission_issues = denied; // 语句
            } // 块结束
        } // 块结束
        if let Some(lp) = self.cfg.last_path.clone() { // 模式匹配条件分支
            // 条件分支
            if let Some(pos) = self.images.iter().position(|p| p == &lp) { // 模式匹配条件分支
                // 条件分支
                self.current = Some(pos); // 语句
            } // 块结束
        } // 块结束
        if self.current.is_none() && !self.images.is_empty() { // 条件判断
            // 条件分支
            self.current = Some(0); // 语句
        } // 块结束
        self.status = if self.images.is_empty() { // 赋值 self.status
            // 语句
            "尚未载入图片，请选择壁纸文件夹".to_string() // 语句
        } else { // 否则分支
            // 语句
            format!("已载入 {} 张图片", self.images.len()) // 语句
        }; // 块结束
        if !self.permission_issues.is_empty() { // 条件判断
            // 条件分支
            self.status = format!( // 赋值 self.status
                // 语句
                "已载入 {} 张图片，但有 {} 个目录无访问权限", // 语句
                self.images.len(),                            // 语句
                self.permission_issues.len()                  // 语句
            ); // 块结束
        } // 块结束
        self.last_switch = Instant::now(); // 语句
    } // 块结束

    fn load_preview(&mut self, _ctx: &egui::Context, path: &Path) { // 定义函数 load_preview
        // 函数 load_preview
        // 已经是这张（逻辑路径一致）→ 无需重复解码。
        if let Some((p, _)) = &self.preview { // 模式匹配条件分支
            // 条件分支
            if p == path { // 条件判断
                // 条件分支
                return; // 返回
            } // 块结束
        } // 块结束
          // 解码来源：动态壁纸（视频）没有静态图，改用已缓存的「首帧海报」当预览；
          // 海报还没生成就先在后台排队，本轮先清空，生成完成后自然会被重新请求。
        let src = if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 绑定变量 src
            // 变量 src
            let poster = self.live_poster_path(path); // 变量 poster
            if poster.is_file() { // 条件判断
                // 条件分支
                poster // 语句
            } else { // 否则分支
                // 语句
                self.queue_poster(path); // 语句
                self.preview = None; // 语句
                self.preview_src = None; // 语句
                return; // 返回
            } // 块结束
        } else { // 否则分支
            // 语句
            path.to_path_buf() // 语句
        }; // 块结束
           // 交给后台解码；UI 线程只等结果（在 `update` 里轮询上传纹理）。
        self.preview_src = Some((path.to_path_buf(), src.clone())); // 语句
        self.previewer.request(&src, 1400); // 调用 request
    } // 块结束

    /// The set of images the slideshow cycles through. When the user has curated（中文说明：设置）
    /// a playlist (`cfg.slideshow`, i.e. added / removed specific pictures) use（中文说明：列出）
    /// it; otherwise fall back to every image in the library. Missing files are（中文说明：文件）
    /// skipped so a deleted picture never wedges the rotation.（中文说明）
    fn slide_paths(&self) -> Vec<PathBuf> { // 定义函数 slide_paths
        // 函数 slide_paths
        let base = if self.cfg.slideshow.is_empty() { // 绑定变量 base
            // 变量 base
            self.images.clone() // 语句
        } else { // 否则分支
            // 语句
            self.cfg.slideshow.clone() // 语句
        }; // 块结束
        base.into_iter().filter(|p| p.is_file()).collect() // 语句
    } // 块结束

    /// Whether `path` is part of the slideshow (accounting for the "empty means（中文说明：路径）
    /// all library images" default).（中文说明）
    fn in_playlist(&self, path: &Path) -> bool { // 定义函数 in_playlist
        // 函数 in_playlist
        if self.cfg.slideshow.is_empty() { // 条件判断
            // 条件分支
            self.images.iter().any(|p| p == path) // 语句
        } else { // 否则分支
            // 语句
            self.cfg.slideshow.iter().any(|p| p == path) // 语句
        } // 块结束
    } // 块结束

    /// Add `path` to the slideshow playlist. Adding to an empty (="all") playlist（中文说明：路径）
    /// first materialises the current library so the implicit membership is kept.（中文说明）
    fn add_to_playlist(&mut self, path: &Path) { // 定义函数 add_to_playlist
        // 函数 add_to_playlist
        if self.cfg.slideshow.is_empty() { // 条件判断
            // 条件分支
            self.cfg.slideshow = self.images.clone(); // 语句
        } // 块结束
        self.cfg.slideshow.retain(|p| p.is_file() || p == path); // 语句
        if !self.cfg.slideshow.iter().any(|p| p == path) { // 条件判断
            // 条件分支
            self.cfg.slideshow.push(path.to_path_buf()); // 语句
        } // 块结束
          // 视频：后台生成首帧海报，供清单 / 卡片缩略图与进入动态壁纸时秒切。
        if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 条件判断
            // 条件分支
            self.queue_poster(path); // 语句
        } // 块结束
        let kind = if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 绑定变量 kind
            "动态" // 执行语句
        } else { // 否则分支
            "静态" // 执行语句
        }; // 结束代码块
        self.status = format!("已加入轮播清单（{kind}壁纸）"); // 语句
    } // 块结束

    /// Remove `path` from the slideshow playlist, materialising the "all" default（中文说明：移除、移动）
    /// first so removing one picture keeps the rest.（中文说明：保持）
    fn remove_from_playlist(&mut self, path: &Path) { // 定义函数 remove_from_playlist
        // 函数 remove_from_playlist
        if self.cfg.slideshow.is_empty() { // 条件判断
            // 条件分支
            self.cfg.slideshow = self.images.clone(); // 语句
        } // 块结束
        self.cfg.slideshow.retain(|p| p != path); // 语句
        let kind = if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 绑定变量 kind
            "动态" // 执行语句
        } else { // 否则分支
            "静态" // 执行语句
        }; // 结束代码块
        self.status = format!("已从轮播清单移除（{kind}壁纸）"); // 语句
    } // 块结束

    /// 保持自定义轮播清单可用：剔除丢失文件，并把当前桌面壁纸补入清单。
    ///
    /// 补入当前桌面壁纸时**必须排除 App 自己生成的海报缓存**：轮播轮到动态壁纸
    /// （视频）时会把它的首帧海报铺成桌面静态壁纸（见 [`Self::apply_live_wallpaper`]），
    /// 于是 [`wallpaper::current_wallpaper`] 会读回这张海报——它是「动态壁纸的静态
    /// 帧」，不是用户的壁纸，一旦被补进清单就会在后续轮播里当作独立一张轮播（bug）。
    /// 同理，之前版本误加进去的海报也要一并清掉。
    fn sync_playlist(&mut self) { // 定义函数 sync_playlist
        if self.cfg.slideshow.is_empty() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        // 这个函数会 stat 清单里的每个文件并查询系统当前壁纸（注册表级调用），
        // 不适合每一帧都跑。清单本身变化不频繁，半分钟同步一次足够。
        if self.playlist_sync_at.elapsed() < Duration::from_secs(30) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.playlist_sync_at = Instant::now(); // 赋值 self.playlist_sync_at
        self.cfg // 执行语句
            .slideshow // 调用方法 slideshow
            .retain(|p| p.is_file() && !is_generated_poster(p)); // 语句
        if let Some(wp) = wallpaper::current_wallpaper().filter(|p| p.is_file()) { // 模式匹配条件分支
            if !is_generated_poster(&wp) && !self.cfg.slideshow.iter().any(|p| p == &wp) { // 条件判断
                self.cfg.slideshow.push(wp); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn set_current(&mut self, ctx: &egui::Context, i: usize) { // 定义函数 set_current
        // 函数 set_current
        if self.images.is_empty() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let i = i % self.images.len(); // 变量 i
        let path = self.images[i].clone(); // 变量 path
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    /// Apply a specific picture as the current wallpaper (used by both the（中文说明：应用、供调用）
    /// library "set wallpaper" action and the slideshow rotation).（中文说明：设置）
    fn apply_path(&mut self, ctx: &egui::Context, path: &Path) { // 定义函数 apply_path
        // 函数 apply_path
        self.current = self.images.iter().position(|p| p == path); // 语句
        self.cfg.last_path = Some(path.to_path_buf()); // 语句
        self.load_preview(ctx, path); // 语句
        crate::report_api::app_state( // 字段/参数 crate
            match self.cfg.mode { // 模式匹配分支
                Mode::Slideshow => "slideshow", // 匹配分支处理
                _ => "fixed", // 匹配分支处理
            }, // 结束代码块
            self.cfg.running, // 执行语句
            self.slide_paths().len(), // 调用 slide_paths
            path, // 传入或列举 path
        ); // 执行语句
        let name = path // 变量 name
            .file_name() // 语句
            .map(|s| s.to_string_lossy().to_string()) // 语句
            .unwrap_or_default(); // 语句
        if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 条件判断
            // 条件分支
            // 视频 -> Android 走 WallpaperManager 动态壁纸通道；桌面走 mpv 宿主。
            #[cfg(target_os = "android")] // 条件编译属性
            { // 开始代码块
                crate::report_api::set_scene("切换 → 动态壁纸（Android）"); // 字段/参数 crate
                self.status = format!("正在设置动态壁纸：{name}"); // 赋值 self.status
                let _ = self.wall_tx.send(WallJob::SetDynamic(path.to_path_buf())); // 绑定变量 _
            } // 结束代码块
            #[cfg(not(target_os = "android"))] // 条件编译属性
            { // 开始代码块
                crate::report_api::set_scene("切换 → 动态壁纸（视频）"); // 记录场景，供卡死定位
                self.with_mpv_or_download(AfterMpv::LiveWallpaper(path.to_path_buf())); // 调用 with_mpv_or_download
            } // 结束代码块
        // 语句
        } else { // 否则分支
            // 语句
            // 静态壁纸设置放到后台（SPI 广播可能阻塞 UI 数秒）。从视频切回静态图时，
            // 要等新壁纸真的铺好（后台完成回调）再停掉动态壁纸宿主——露出桌面时就已经
            // 是新壁纸，不会「闪过」上一张固定壁纸。
            crate::report_api::set_scene("切换 → 静态壁纸"); // 语句
            self.pending_live = None; // 取消尚未启动的动态壁纸
            self.status = format!("正在设置静态壁纸：{name}"); // 语句
            self.submit_set_static(path); // 调用 submit_set_static
                                          // 新静态图铺好后收掉动态壁纸宿主（无宿主时为空操作）。不先判断
                                          // `active_video()`：宿主可能是刚刚提交、还没建好的（异步），此时它返回
                                          // `None`，但稍后仍会覆盖掉刚设的静态图。
            self.stop_live_after_set = Some(path.to_path_buf()); // 语句
        } // 块结束
        self.last_switch = Instant::now(); // 语句
    } // 块结束

    /// 把静态壁纸设置丢给后台工作线程（结果在 `update` 里消费）。
    fn submit_set_static(&mut self, path: &Path) { // 定义函数 submit_set_static
        // 函数 submit_set_static
        crate::report_api::note(&format!("设置静态壁纸：{}", path.display())); // 语句
        let _ = self // 变量 _
            .wall_tx // 语句
            .send(WallJob::SetStatic(path.to_path_buf(), self.cfg.fit)); // 语句
    } // 块结束

    /// 排队后台生成动态壁纸的首帧海报（去重；非支持平台直接跳过）。
    fn queue_poster(&mut self, video: &Path) { // 定义函数 queue_poster
        // 函数 queue_poster
        // 需要 mpv 才能截帧；未就绪时跳过（不为此触发下载），下次有 mpv 时再排队。
        if !wp_engine_wallpaper::wallpaper::livewall::supported() // 条件判断
            || !wp_engine_wallpaper::wallpaper::livewall::mpv_available() // 执行语句
        { // 开始代码块
            // 条件分支
            return; // 返回
        } // 块结束
        let out = self.live_poster_path(video); // 变量 out
        if out.is_file() || !self.posters_pending.insert(out.clone()) { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let _ = self.poster_tx.send((video.to_path_buf(), out)); // 变量 _
    } // 块结束

    /// 卡片/清单的纹理来源：普通图片用自身；动态壁纸优先用已缓存首帧海报，
    /// 没有海报时返回 `None`（调用方显示 ▶ 占位符）。
    fn thumb_source(&self, path: &Path) -> Option<PathBuf> { // 定义函数 thumb_source
        // 函数 thumb_source
        if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 条件判断
            // 条件分支
            self.live_poster(path) // 语句
        } else { // 否则分支
            // 语句
            Some(path.to_path_buf()) // 语句
        } // 块结束
    } // 块结束

    /// Android：轮播 / 随机切换要先跳过动态壁纸视频。
    ///
    /// 系统要求动态壁纸必须在预览页由用户手动确认，不能静默切换；轮播直接
    /// 轮换到视频、每次都弹系统预览会不断打断使用。因此轮换时只从静态壁纸里
    /// 挑选；整份清单都是视频时保持当前壁纸不动并提示（可在详情页手动设置）。
    #[cfg(target_os = "android")] // 条件编译属性
    fn rotation_list(&self, list: Vec<PathBuf>) -> Vec<PathBuf> { // 定义函数 rotation_list
        let statics: Vec<PathBuf> = list // 绑定变量 statics
            .iter() // 调用方法 iter
            .filter(|p| !wp_engine_wallpaper::wallpaper::thumbs::is_video_file(p)) // 按条件过滤
            .cloned() // 调用方法 cloned
            .collect(); // 收集为集合
        if statics.is_empty() { // 条件判断
            list // 执行语句
        } else { // 否则分支
            statics // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// Android：轮换目标落到了动态壁纸（整份清单都是视频）时保持当前壁纸不动。
    #[cfg(target_os = "android")] // 条件编译属性
    fn skip_live_video(&mut self, path: &Path) -> bool { // 定义函数 skip_live_video
        if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 条件判断
            self.status = "已跳过动态壁纸（Android 需在详情页手动设置并通过系统确认）".to_string(); // 赋值 self.status
            true // 布尔常量值
        } else { // 否则分支
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块

    fn advance(&mut self, ctx: &egui::Context) { // 定义函数 advance
        // 函数 advance
        let list = self.slide_paths(); // 变量 list
        #[cfg(target_os = "android")] // 条件编译属性
        let list = self.rotation_list(list); // Android 轮换跳过动态壁纸视频
        if list.is_empty() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let cur = self.current_path(); // 变量 cur
        let next = if self.cfg.shuffle { // 绑定变量 next
            // 变量 next
            let mut k = random_index(list.len()); // 变量 k
            if list.len() > 1 && list.get(k) == cur.as_ref() { // 条件判断
                k = (k + 1) % list.len(); // 避免随机到当前项
            } // 块结束
            k // 语句
        } else { // 否则分支
            // 语句
            match cur.and_then(|p| list.iter().position(|x| *x == p)) { // 模式匹配分支
                // 分支匹配
                Some(c) => (c + 1) % list.len(), // 匹配分支
                None => 0,                       // 匹配分支
            } // 块结束
        }; // 块结束
        let path = list[next].clone(); // 变量 path
        #[cfg(target_os = "android")] // 条件编译属性
        if self.skip_live_video(&path) { // 条件判断
            return; // 返回结果
        } // Android 清单均为动态壁纸时保持不动
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    fn step_back(&mut self, ctx: &egui::Context) { // 定义函数 step_back
        // 函数 step_back
        let list = self.slide_paths(); // 变量 list
        #[cfg(target_os = "android")] // 条件编译属性
        let list = self.rotation_list(list); // Android 轮换跳过动态壁纸视频
        if list.is_empty() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let cur = self.current_path(); // 变量 cur
        let prev = match cur.and_then(|p| list.iter().position(|x| *x == p)) { // 绑定变量 prev
            // 变量 prev
            Some(c) => (c + list.len() - 1) % list.len(), // 匹配分支
            None => 0,                                    // 匹配分支
        }; // 块结束
        let path = list[prev].clone(); // 变量 path
        #[cfg(target_os = "android")] // 条件编译属性
        if self.skip_live_video(&path) { // 条件判断
            return; // 返回结果
        } // Android 清单均为动态壁纸时保持不动
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    fn random_pick(&mut self, ctx: &egui::Context) { // 定义函数 random_pick
        // 函数 random_pick
        let list = self.slide_paths(); // 变量 list
        #[cfg(target_os = "android")] // 条件编译属性
        let list = self.rotation_list(list); // Android 轮换跳过动态壁纸视频
        if list.is_empty() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let cur = self.current_path(); // 变量 cur
        let mut k = random_index(list.len()); // 变量 k
        if list.len() > 1 && list.get(k) == cur.as_ref() { // 条件判断
            k = (k + 1) % list.len(); // 避免随机到当前项
        } // 块结束
        let path = list[k].clone(); // 变量 path
        #[cfg(target_os = "android")] // 条件编译属性
        if self.skip_live_video(&path) { // 条件判断
            return; // 返回结果
        } // Android 清单均为动态壁纸时保持不动
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    fn current_path(&self) -> Option<PathBuf> { // 定义函数 current_path
        // 函数 current_path
        let mut path = self // 声明可变变量 path
            .current // 语句
            .and_then(|i| self.images.get(i)) // 语句
            .cloned() // 语句
            .or_else(|| self.cfg.last_path.clone()); // 语句
        if path.as_ref().map(|p| !p.is_file()).unwrap_or(true) { // 条件判断
            path = wallpaper::current_wallpaper().filter(|p| p.is_file()); // 赋值 path
        } // 结束代码块
        path // 执行语句
    } // 块结束

    /// Cheap count of the pictures the slideshow will cycle (avoids cloning the（中文说明）
    /// whole list every frame; file existence is checked when actually rotating).（中文说明：列出、帧）
    fn slide_count(&self) -> usize { // 定义函数 slide_count
        // 函数 slide_count
        if self.cfg.slideshow.is_empty() { // 条件判断
            // 条件分支
            self.images.len() // 语句
        } else { // 否则分支
            // 语句
            self.cfg.slideshow.len() // 语句
        } // 块结束
    } // 块结束

    fn apply(&mut self, ctx: &egui::Context, actions: Vec<Action>) { // 定义函数 apply
        // 函数 apply
        for a in actions { // 遍历循环
            // 循环
            match a { // 模式匹配分支
                // 分支匹配
                Action::SetPath(p) => { // 匹配分支处理
                    // 匹配分支
                    if let Some(i) = self.images.iter().position(|x| x == &p) { // 模式匹配条件分支
                        // 条件分支
                        self.set_current(ctx, i); // 语句
                    } // 块结束
                } // 块结束
                Action::OpenDetail(p) => { // 匹配分支处理
                    self.detail_path = Some(p); // 赋值 self.detail_path
                    if let Some(path) = self.detail_path.clone() { // 模式匹配条件分支
                        self.load_preview(ctx, &path); // 调用 load_preview
                    } // 结束代码块
                } // 结束代码块
                Action::Next => self.advance(ctx),   // 匹配分支
                Action::Prev => self.step_back(ctx), // 匹配分支
                Action::Random => self.random_pick(ctx), // 匹配分支
                Action::Rescan => self.scan(),       // 匹配分支
                Action::PickFolder => { // 匹配分支处理
                    // 匹配分支
                    #[cfg(not(target_os = "android"))] // 语句
                    { // 开始代码块
                        // 语句
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() { // 模式匹配条件分支
                            // 条件分支
                            self.cfg.folder = Some(dir); // 语句
                            self.scan(); // 语句
                        } // 块结束
                    } // 块结束
                    #[cfg(target_os = "android")] // 语句
                    { // 开始代码块
                        // 语句
                        self.status = "移动端请在系统中选择图片文件夹".to_string(); // 赋值 self.status
                        // 语句
                    } // 块结束
                } // 块结束
                Action::OpenFolder => { // 匹配分支处理
                    // 匹配分支
                    if let Some(f) = &self.cfg.folder { // 模式匹配条件分支
                        // 条件分支
                        open_path(f); // 调用 open_path
                    } // 块结束
                } // 块结束
                Action::OpenConfig => { // 匹配分支处理
                    // 匹配分支
                    let _ = std::fs::create_dir_all(config_dir()); // 变量 _
                    open_path(&config_dir()); // 调用 open_path
                } // 块结束
                Action::Save => { // 匹配分支处理
                    // 匹配分支
                    self.cfg.save(); // 语句
                    self.status = "配置已保存".to_string(); // 语句
                } // 块结束
                Action::ScanAllDisks => self.start_full_scan(), // 匹配分支
                Action::HideToTray => self.hide_to_tray(ctx), // 匹配分支
                Action::ToggleSidebar => { // 匹配分支处理
                    // 匹配分支
                    self.cfg.sidebar_hidden = !self.cfg.sidebar_hidden; // 语句
                } // 块结束
                Action::ToggleTheme => { // 匹配分支处理
                    // 匹配分支
                    self.cfg.theme = if self.cfg.theme == 1 { 0 } else { 1 }; // 语句
                } // 块结束
                Action::Media(a) => self.run_media_action(ctx, a), // 匹配分支处理
                Action::Live(a) => self.run_live_action(a), // 匹配分支处理
                Action::Remote(a) => self.run_remote_action(ctx, a), // 匹配分支处理
                Action::ToggleMode => { // 匹配分支处理
                    if self.cfg.mode == Mode::Slideshow { // 条件判断
                        self.cfg.mode = Mode::Fixed; // 赋值 self.cfg.mode
                        self.cfg.running = false; // 赋值 self.cfg.running
                    } else { // 否则分支
                        self.cfg.mode = Mode::Slideshow; // 赋值 self.cfg.mode
                        self.cfg.running = true; // 赋值 self.cfg.running
                        self.last_switch = Instant::now(); // 赋值 self.last_switch
                    } // 结束代码块
                } // 结束代码块
                Action::ExpandAllAlbums => self.cfg.collapsed_folders.clear(), // 匹配分支
                Action::CollapseAllAlbums => { // 匹配分支处理
                    // 匹配分支
                    self.cfg.collapsed_folders = // 语句
                        self.albums.iter().map(|a| a.key.clone()).collect(); // 语句
                } // 块结束
                Action::RetryPermissions => { // 匹配分支处理
                    // 匹配分支
                    self.scan(); // 语句
                    if self.permission_issues.is_empty() { // 条件判断
                        // 条件分支
                        self.status = "权限已获取，图库已重新载入".to_string(); // 语句
                    } // 块结束
                } // 块结束
                Action::OpenPermissionPage => { // 匹配分支处理
                    // 匹配分支
                    // Reveal the denied folder itself: Explorer shows its（中文说明）
                    // "get access to this folder" confirmation dialog, which is（中文说明：获取）
                    // the OS-native way to let the operator grant permission.（中文说明）
                    // On macOS this instead opens the Full Disk Access page.（中文说明：打开）
                    let target = self.permission_issues.first().cloned(); // 变量 target
                    wp_infra_platform::platform::permissions::open_authorization( // 字段/参数 wp_infra_platform
                        target.as_deref(), // 执行语句
                    ); // 调用 open_authorization
                } // 块结束
                Action::RequestCameraPermission => { // 匹配分支处理
                    if wp_infra_platform::platform::permissions::open_camera_privacy() { // 条件判断
                        self.status = // 赋值 self.status
                            "已打开系统摄像头隐私设置；授权后回到本页即可重试".to_string(); // 执行语句
                    } else { // 否则分支
                        self.status = // 赋值 self.status
                            "当前系统没有可自动打开的摄像头授权页，请到系统隐私设置中授权" // 执行语句
                                .to_string(); // 类型/字符串转换
                    } // 结束代码块
                } // 结束代码块
                Action::DownloadSenseDependencies => { // 匹配分支处理
                    self.request_all_sense_dependencies(); // 调用 request_all_sense_dependencies
                } // 结束代码块
                Action::SetSenseEnabled(on) => { // 匹配分支处理
                    self.set_sense_enabled(ctx, on); // 调用 set_sense_enabled
                } // 结束代码块
                Action::SetFaceModel(kind) => { // 匹配分支处理
                    self.switch_sense_model(kind); // 调用 switch_sense_model
                } // 结束代码块
                Action::RestartElevated => { // 匹配分支处理
                    match wp_infra_platform::platform::elevate::relaunch_elevated() { // 模式匹配分支
                        Ok(true) => { // 返回成功结果
                            self.exit_for_elevated_restart(); // 调用 exit_for_elevated_restart
                        } // 结束代码块
                        Ok(false) => { // 返回成功结果
                            self.status = "当前已经是管理员权限".to_string(); // 赋值 self.status
                        } // 结束代码块
                        Err(error) => self.status = error, // 返回错误结果
                    } // 结束代码块
                } // 结束代码块
                Action::DismissPermissions => self.permission_issues.clear(), // 匹配分支
                Action::Quit => { // 匹配分支处理
                    // 匹配分支
                    // Explicit quit always truly ends the process, even if（中文说明）
                    // hide-to-tray is on or the window is currently hidden.（中文说明：窗口）
                    self.hard_exit(); // 语句
                } // 块结束
                Action::ReapplyCurrent => { // 匹配分支处理
                    // 匹配分支
                    if let Some(i) = self.current { // 模式匹配条件分支
                        // 条件分支
                        // Re-apply the current wallpaper so a display-mode change（中文说明：应用、显示器）
                        // takes effect immediately, without waiting for the next switch.（中文说明）
                        self.set_current(ctx, i); // 语句
                    } // 块结束
                } // 块结束
                Action::LockVideo(p) => self.with_mpv_or_download(AfterMpv::LockVideo(p)), // 匹配分支
            } // 块结束
        } // 块结束
    } // 块结束

    fn start_full_scan(&mut self) { // 定义函数 start_full_scan
        // 函数 start_full_scan
        if self.scanning { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        self.scanning = true; // 语句
        self.scan_rx = Some(wp_engine_wallpaper::wallpaper::diskscan::start( // 赋值 self.scan_rx
            self.cfg.wallpaper_only, // 执行语句
        )); // 语句
        self.status = if self.cfg.wallpaper_only { // 赋值 self.status
            // 语句
            "正在全盘扫描壁纸（仅载入 ≥1280×720 横屏）…".to_string() // 语句
        } else { // 否则分支
            // 语句
            "正在全盘扫描图片…（后台进行，完成后自动载入）".to_string() // 语句
        }; // 块结束
    } // 块结束

    /// 处理系统电源 / 显示事件。监听线程只负责把事件放进队列并唤醒 UI，
    /// 这里统一做状态机处理，避免跨线程操作壁纸与 mpv。
    fn handle_power_events(&mut self, ctx: &egui::Context) { // 定义函数 handle_power_events
        while let Some(event) = wp_infra_platform::platform::power::try_recv() { // 模式匹配循环
            match event { // 模式匹配分支
                wp_infra_platform::platform::power::PowerEvent::Suspend => { // 匹配分支处理
                    self.on_system_suspend() // 调用 on_system_suspend
                } // 结束代码块
                wp_infra_platform::platform::power::PowerEvent::Resume => { // 匹配分支处理
                    self.on_system_resume() // 调用 on_system_resume
                } // 结束代码块
                wp_infra_platform::platform::power::PowerEvent::DisplayChanged => { // 匹配分支处理
                    self.schedule_power_recovery(Duration::from_millis(900)); // 调用 schedule_power_recovery
                } // 结束代码块
                wp_infra_platform::platform::power::PowerEvent::DisplayOn(false) => { // 匹配分支处理
                    self.power_display_off = true; // 赋值 self.power_display_off
                } // 结束代码块
                wp_infra_platform::platform::power::PowerEvent::DisplayOn(true) => { // 匹配分支处理
                    // 只有「真的关过屏」才恢复：普通窗口重绘 / 屏保退出不重启动态壁纸。
                    if self.power_display_off { // 条件判断
                        self.power_display_off = false; // 赋值 self.power_display_off
                        self.schedule_power_recovery(Duration::from_millis(600)); // 调用 schedule_power_recovery
                    } // 结束代码块
                } // 结束代码块
                wp_infra_platform::platform::power::PowerEvent::LidClosed(true) => { // 匹配分支处理
                    self.power_lid_closed = true; // 赋值 self.power_lid_closed
                } // 结束代码块
                wp_infra_platform::platform::power::PowerEvent::LidClosed(false) => { // 匹配分支处理
                    // 有些机型合盖只发盖板事件、不发显示器电源事件；开盖统一按屏幕恢复处理。
                    if self.power_lid_closed { // 条件判断
                        self.power_lid_closed = false; // 赋值 self.power_lid_closed
                        self.power_display_off = false; // 赋值 self.power_display_off
                        self.schedule_power_recovery(Duration::from_millis(600)); // 调用 schedule_power_recovery
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        let Some(deadline) = self.power_recover_at else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let now = Instant::now(); // 绑定变量 now
        if now >= deadline { // 条件判断
            self.power_recover_at = None; // 赋值 self.power_recover_at
            self.recover_after_power_event(ctx); // 调用 recover_after_power_event
        } else { // 否则分支
            ctx.request_repaint_after((deadline - now).min(Duration::from_millis(500))); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn schedule_power_recovery(&mut self, delay: Duration) { // 定义函数 schedule_power_recovery
        self.power_recover_at = Some(Instant::now() + delay); // 赋值 self.power_recover_at
        crate::report_api::note("电源/显示变化：已安排壁纸恢复"); // 字段/参数 crate
    } // 结束代码块

    fn on_system_suspend(&mut self) { // 定义函数 on_system_suspend
        // 休眠期间 UI 线程不会打心跳，别把睡眠时长算成「未响应」。
        crate::report_api::reset_heartbeat(); // 字段/参数 crate
        crate::report_api::note("系统即将休眠：暂停媒体并结束直播"); // 字段/参数 crate
        // 音乐 / 视频暂停而不是继续播放：唤醒后音频设备可能已失效，避免卡顿或突然外放。
        if let Some(mpv) = self.media_mpv.as_mut() { // 模式匹配条件分支
            if mpv.state.active && !mpv.state.paused { // 条件判断
                let _ = mpv.set_paused(true); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
        if let Some(mpv) = self.library_mpv.as_mut() { // 模式匹配条件分支
            if mpv.state.active && !mpv.state.paused { // 条件判断
                let _ = mpv.set_paused(true); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
        // 直播依赖持续网络与解码，休眠后流已过期；主动收尾，唤醒后由用户重开。
        if self.live.snapshot().active() { // 条件判断
            self.live.stop(); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn on_system_resume(&mut self) { // 定义函数 on_system_resume
        // 唤醒后从当前时刻重新计算心跳，避免睡眠 / 挂起被误报为卡死。
        crate::report_api::reset_heartbeat(); // 字段/参数 crate
        crate::report_api::note("系统从休眠/挂起恢复：准备恢复壁纸"); // 字段/参数 crate
        // 休眠期间轮播计时可能跨过整个睡眠时长；先重置，避免刚唤醒就换图。
        self.last_switch = Instant::now(); // 赋值 self.last_switch
        self.window_fitted = false; // 赋值 self.window_fitted
        self.power_display_off = false; // 赋值 self.power_display_off
        self.power_lid_closed = false; // 赋值 self.power_lid_closed
        if self.cfg.sense.enable { // 条件判断
            // 刚唤醒先做一次身份验证，不必等满一个定时周期。
            self.sense_next_verify = Instant::now() + Duration::from_secs(2); // 赋值 self.sense_next_verify
        } // 结束代码块
        // 等 DWM / Explorer / 显卡驱动恢复稳定后再重建宿主，太早容易建到无效窗口。
        self.schedule_power_recovery(Duration::from_millis(1200)); // 调用 schedule_power_recovery
    } // 结束代码块

    /// 休眠 / 唤醒 / 合盖 / 分辨率变化后的统一恢复：刷新显示器信息并重新应用
    /// 当前壁纸。动态壁纸会因此重建桌面宿主与 mpv，解决唤醒后黑屏 / 卡帧。
    fn recover_after_power_event(&mut self, ctx: &egui::Context) { // 定义函数 recover_after_power_event
        self.monitors = wallpaper::monitor_count(); // 赋值 self.monitors
        self.primary_res = wallpaper::primary_resolution(); // 赋值 self.primary_res
        crate::report_api::note("恢复壁纸：重新应用当前壁纸"); // 字段/参数 crate
        if let Some(video) = self.live_video_active.clone().filter(|path| path.is_file()) { // 模式匹配条件分支
            // 动态壁纸在运行：重建桌面宿主与 mpv（唤醒后旧 GPU 上下文可能已失效）。
            self.apply_path(ctx, &video); // 调用 apply_path
        } else if let Some(path) = self.current_path().filter(|path| path.is_file()) { // 否则若满足条件
            if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(&path) { // 条件判断
                // 用户已手动停止动态壁纸：只把它的首帧海报重新铺成静态壁纸，
                // 不要把视频重新拉起来。
                if let Some(poster) = self.live_poster(&path) { // 模式匹配条件分支
                    self.submit_set_static(&poster); // 调用 submit_set_static
                } // 结束代码块
            } else { // 否则分支
                self.apply_path(ctx, &path); // 调用 apply_path
            } // 结束代码块
        } // 结束代码块
        ctx.request_repaint(); // 执行语句
    } // 结束代码块

    /// 窗口隐藏后，是否还有必须由 UI 线程继续推进的后台任务。
    ///
    /// 固定壁纸、无轮播、无下载、无感知是空闲场景：此时不请求重绘，让整个
    /// 事件循环真正休眠。注意这里宁可多算几项，也不能漏掉会在后台自动应用
    /// 壁纸 / 媒体播放的流程。
    fn background_pulse_needed(&self) -> bool { // 定义函数 background_pulse_needed
        if self.cfg.mode == Mode::Slideshow && self.cfg.running && self.slide_count() > 0 { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        if self.power_recover_at.is_some() { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        if self.scanning // 条件判断
            || self.scan_rx.is_some() // 执行语句
            || self.online_loading // 执行语句
            || self.online_rx.is_some() // 执行语句
            || self.web_loading // 执行语句
            || self.web_list_rx.is_some() // 执行语句
            || self.web_full_rx.is_some() // 执行语句
            || !self.web_video_jobs.is_empty() // 执行语句
            || self.mpv_dl_busy // 执行语句
            || self.mpv_dl_rx.is_some() // 执行语句
            || self.mpv_after.is_some() // 执行语句
            || self.lock_elev_rx.is_some() // 执行语句
        { // 开始代码块
            return true; // 返回结果
        } // 结束代码块
        if self.pending_live.is_some() // 条件判断
            || self.stop_live_after_set.is_some() // 执行语句
            || !self.posters_pending.is_empty() // 执行语句
            || self.media_start_rx.is_some() // 执行语句
            || self.media_mpv.is_some() // 执行语句
            || self.library_start_rx.is_some() // 执行语句
            || self.library_mpv.is_some() // 执行语句
            || self.music_library.loading_categories // 执行语句
            || self.music_library.loading_songs // 执行语句
            || self.live.snapshot().active() // 执行语句
            || self.aura_apply_rx.is_some() // 执行语句
            || self.keyboard_apply_rx.is_some() // 执行语句
            || self.mouse_apply_rx.is_some() // 执行语句
        { // 开始代码块
            return true; // 返回结果
        } // 结束代码块
        // 智能感知需要持续读取摄像头事件并执行锁屏 / 解锁动作。
        self.cfg.sense.enable // 执行语句
            || self.sense_enroll.is_some() // 执行语句
            || self.sense_blur_rx.is_some() // 执行语句
            || self.sense_model_rx.is_some() // 执行语句
            || self.sense_runtime_rx.is_some() // 执行语句
    } // 结束代码块

    /// 当前窗口是否被最小化。Windows 直接询问系统，避免 egui 状态滞后。
    fn window_minimized(&self, ctx: &egui::Context) -> bool { // 定义函数 window_minimized
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            let _ = ctx; // 绑定变量 _
            unsafe { wp_infra_platform::platform::winhide::is_minimized(self.window_hwnd) } // 不安全代码块
        } // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            ctx.input(|i| i.viewport().minimized.unwrap_or(false)) // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 同步「隐藏后是否需要唤醒」的闸门，并告诉看门狗：完全空闲的隐藏窗口
    /// 不再打心跳，避免把正常的休眠误报成卡死。
    fn sync_background_mode(&mut self, ctx: &egui::Context) { // 定义函数 sync_background_mode
        let minimized = self.window_minimized(ctx); // 绑定变量 minimized
        crate::report_api::set_ui_visible(!self.window_hidden && !minimized); // 字段/参数 crate
        if !self.window_hidden && !minimized { // 条件判断
            self.background_pulse.set(false); // 执行语句
            crate::report_api::set_ui_idle(false); // 字段/参数 crate
            return; // 返回结果
        } // 结束代码块
        // 托盘隐藏或最小化后硬件页不可见：立即释放采样线程，避免继续每秒读
        // 注册表 / 调 Aura COM，结果也没人消费。
        if self.armoury.take().is_some() { // 条件判断
            self.armoury_active = false; // 赋值 self.armoury_active
        } // 结束代码块
        let pulse = self.background_pulse_needed(); // 绑定变量 pulse
        self.background_pulse.set(pulse); // 执行语句
        crate::report_api::set_ui_idle(!pulse); // 字段/参数 crate
    } // 结束代码块

    /// Hide the main window into the system tray while keeping the app running（中文说明：窗口）
    /// (slideshow / daily wallpaper continue in the background).（中文说明）
    fn hide_to_tray(&mut self, ctx: &egui::Context) { // 定义函数 hide_to_tray
        // 函数 hide_to_tray
        self.quit_prompt = false; // 赋值 self.quit_prompt
        // On Windows we keep the HWND on-screen but fully transparent and（中文说明：窗口、屏幕）
        // click-through (and out of the taskbar). Keeping it on-screen preserves（中文说明：屏幕）
        // the egui event loop, so the tray menu / hotkey / timers keep working.（中文说明：事件）
        #[cfg(windows)] // 语句
        { // 开始代码块
            // 语句
            unsafe { wp_infra_platform::platform::winhide::hide_to_tray(self.window_hwnd) }; // 不安全代码块
            // 语句
        } // 块结束
        #[cfg(not(windows))] // 语句
        { // 开始代码块
            // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false)); // 语句
        } // 块结束
        let _ = ctx; // 变量 _
        self.window_hidden = true; // 语句
        self.sync_live_embed_viewport(ctx); // 立即同步隐藏内嵌直播窗口
        self.sync_background_mode(ctx); // 调用 sync_background_mode
        self.status = "已隐藏到系统托盘，点击托盘图标可唤回".to_string(); // 语句
    } // 块结束

    /// Restore and focus the main window (from the tray icon or global hotkey).（中文说明：窗口）
    fn show_window(&mut self, ctx: &egui::Context) { // 定义函数 show_window
        // 函数 show_window
        #[cfg(windows)] // 语句
        { // 开始代码块
            // 语句
            unsafe { wp_infra_platform::platform::winhide::show_from_tray(self.window_hwnd) }; // 不安全代码块
            // 语句
        } // 块结束
        #[cfg(not(windows))] // 语句
        { // 开始代码块
            // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true)); // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false)); // 语句
                                                                            // Centre roughly on the current monitor (macOS / Linux).（中文说明）
            let info = ctx.input(|i| { // 绑定变量 info
                // 变量 info
                let vp = i.viewport(); // 变量 vp
                (vp.monitor_size, vp.outer_rect.map(|r| r.size())) // 语句
            }); // 语句
            if let (Some(mon), Some(size)) = info { // 模式匹配条件分支
                // 条件分支
                let pos = egui::pos2( // 绑定变量 pos
                    // 变量 pos
                    ((mon.x - size.x).max(0.0)) * 0.5, // 语句
                    ((mon.y - size.y).max(0.0)) * 0.5, // 语句
                ); // 块结束
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos)); // 执行语句
                // 语句
            } // 块结束
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus); // 语句
        } // 块结束
        let _ = ctx; // 变量 _
        self.window_hidden = false; // 语句
        self.sync_background_mode(ctx); // 调用 sync_background_mode
        // Keep the status line consistent (otherwise it can keep showing（中文说明）
        // "已隐藏到系统托盘…" after the window is back).
        self.status = "已唤回窗口".to_string(); // 语句
    } // 块结束

    /// 智能感知运行中关闭窗口时的退出确认。
    ///
    /// 给用户一个明确的「彻底退出」入口：选它就会停摄像头、停动态壁纸、
    /// 结束所有 wallpaper-rs 实例并退出；选「隐藏到托盘」才继续后台感知。
    fn draw_quit_prompt(&mut self, ctx: &egui::Context) { // 定义函数 draw_quit_prompt
        if !self.quit_prompt { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let mut choice: Option<u8> = None; // 声明可变变量 choice
        egui::Window::new("退出 wallpaper-rs？") // 字段/参数 egui
            .id(egui::Id::new("quit_prompt")) // 调用方法 id
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO) // 调用方法 anchor
            .collapsible(false) // 调用方法 collapsible
            .resizable(false) // 调用方法 resizable
            .show(ctx, |ui| { // 调用方法 show
                ui.set_max_width(430.0); // 执行语句
                ui.add_space(4.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new("智能感知正在使用摄像头。") // 执行语句
                        .size(13.0) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui.label( // 执行语句
                    RichText::new( // 执行语句
                        "选择「退出程序」会停止智能感知、还原虚化壁纸并结束本机所有 wallpaper-rs 实例；\
                         选择「隐藏到托盘」则继续在后台轮播和感知。", // 执行语句
                    ) // 结束代码块
                    .size(11.5) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
                ); // 执行语句
                ui.add_space(12.0); // 执行语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    if primary_button(ui, "退出程序").clicked() { // 条件判断
                        choice = Some(0); // 赋值 choice
                    } // 结束代码块
                    if ghost_button(ui, "隐藏到托盘").clicked() { // 条件判断
                        choice = Some(1); // 赋值 choice
                    } // 结束代码块
                    if ghost_button(ui, "取消").clicked() { // 条件判断
                        choice = Some(2); // 赋值 choice
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        if choice.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) { // 条件判断
            choice = Some(2); // 赋值 choice
        } // 结束代码块
        match choice { // 模式匹配分支
            Some(0) => self.hard_exit(), // 构造有值选项
            Some(1) => { // 构造有值选项
                self.quit_prompt = false; // 赋值 self.quit_prompt
                self.hide_to_tray(ctx); // 调用 hide_to_tray
            } // 结束代码块
            Some(2) => self.quit_prompt = false, // 构造有值选项
            _ => {} // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// Really terminate the background process (used by the tray "Quit" item and（中文说明：供调用）
    /// the in-app Quit button). Saves config and removes the tray icon first so（中文说明：保存、移除）
    /// no stale notification-area icon is left behind, then exits the process.（中文说明）
    fn hard_exit(&mut self) -> ! { // 定义函数 hard_exit
        // 函数 hard_exit
        self.force_quit = true; // 语句
                                // 先显式停掉智能感知：CameraWorker 的 Drop 会发 Stop 并最多等待
                                // 1.5 秒，确保摄像头设备被释放后再结束进程（process::exit 不跑析构）。
        self.quit_prompt = false; // 赋值 self.quit_prompt
        self.shutdown_sense(); // 调用 shutdown_sense
        self.cfg.save(); // 语句
                         // 停掉动态壁纸宿主：结束 mpv 子进程并销毁桌面层窗口，避免残留。
        let _ = wp_engine_wallpaper::wallpaper::livewall::stop(); // 变量 _
        self.adu_guard.stop(); // 执行语句
        self.media_mpv = None; // 赋值 self.media_mpv
        self.library_mpv = None; // 赋值 self.library_mpv
        // Dropping the tray icon sends Shell_NotifyIcon(NIM_DELETE).（中文说明：发送）
        self.tray = None; // 语句
                          // "退出" means the whole app: take down every other wallpaper-rs copy
                          // (autostart + manual start, double-clicked exe, stale instances, ...)（中文说明：启动）
                          // so no background slideshow is left running.（中文说明）
        crate::instances::terminate_other_instances(); // 调用 terminate_other_instances
        std::process::exit(0) // 调用 exit
    } // 块结束

    /// 提权重启时只收掉本进程持有的桌面 / 播放器资源；不能调用
    /// `terminate_other_instances()`，否则会把刚拉起的提权副本一起关掉。
    fn exit_for_elevated_restart(&mut self) -> ! { // 定义函数 exit_for_elevated_restart
        self.force_quit = true; // 赋值 self.force_quit
        self.quit_prompt = false; // 赋值 self.quit_prompt
        self.shutdown_sense(); // 调用 shutdown_sense
        self.adu_guard.stop(); // 执行语句
        self.cfg.save(); // 执行语句
        let _ = wp_engine_wallpaper::wallpaper::livewall::stop(); // 绑定变量 _
        self.live.stop(); // 执行语句
        self.remote.shutdown(); // 执行语句
        self.media_mpv = None; // 赋值 self.media_mpv
        self.library_mpv = None; // 赋值 self.library_mpv
        self.tray = None; // 赋值 self.tray
        std::process::exit(0) // 字段/参数 std
    } // 结束代码块

    /// Handle an incoming screenshot result and advance the shot plan. Returns（中文说明：处理、屏幕）
    /// `true` when the whole run is finished (the app then closes).（中文说明：运行）
    fn shot_pre(&mut self, ctx: &egui::Context) -> bool { // 定义函数 shot_pre
        // 函数 shot_pre
        if self.shot.is_none() { // 条件判断
            // 条件分支
            return false; // 返回
        } // 块结束
          // Consume a screenshot from the previous frame's request.（中文说明：请求、帧）
        let img = if self.shot.as_ref().map(|s| s.pending).unwrap_or(false) { // 绑定变量 img
            // 变量 img
            wp_ui_kit::shot::take_screenshot(ctx) // 调用 take_screenshot
        } else { // 否则分支
            // 语句
            None // 语句
        }; // 块结束
        if let Some(img) = img { // 模式匹配条件分支
            // 条件分支
            if let Some(sh) = self.shot.as_mut() { // 模式匹配条件分支
                // 条件分支
                sh.store(&img); // 语句
            } // 块结束
        } // 块结束
          // Finished?（中文说明）
        let finished = self.shot.as_ref().map(|s| s.finished()).unwrap_or(false); // 变量 finished
        if finished { // 条件判断
            // 条件分支
            let (n, dir) = self // 调用 let
                .shot // 语句
                .as_ref() // 语句
                .map(|s| (s.saved.len(), s.dir.display().to_string())) // 语句
                .unwrap_or((0, String::new())); // 语句
            if let Some(sh) = self.shot.as_ref() { // 模式匹配条件分支
                // 条件分支
                sh.write_manifest(); // 语句
            } // 块结束
            self.status = format!("适配截图完成：{n} 张，已保存到 {dir}"); // 语句
            self.force_quit = true; // 语句
            self.cfg.save(); // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Close); // 语句
            return true; // 返回
        } // 块结束
          // Apply the current item's tab and (once) its window size.（中文说明：应用、窗口）
        let info = self.shot.as_ref().and_then(|s| { // 绑定变量 info
            // 变量 info
            s.current() // 执行语句
                .map(|it| (it.tab, it.w, it.h, s.settle, s.pending)) // 语句
        }); // 语句
        if let Some((tab, w, h, settle, pending)) = info { // 模式匹配条件分支
            // 条件分支
            self.tab = tab_from_index(tab); // 语句
                                            // 窄屏截取分区设置页时，模拟「从底部一级菜单进入该分区」的路径，
                                            // 让真实二级页签出现在画面里，而不是只证明页面本身能画出来。
            self.nav_from_mobile = self.tab.is_section_settings() && w < COMPACT_BREAK; // 赋值 self.nav_from_mobile
            if settle == 0 && !pending { // 条件判断
                // 条件分支
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h))); // 执行语句
                // 语句
            } // 块结束
              // In screenshot mode, open a preview on the web tab so the captured（中文说明：打开、屏幕）
              // frame shows the "preview + list together" layout we are verifying.（中文说明：列出、帧）
            if self.tab == Tab::Web4k && self.web_preview_id.is_none() { // 条件判断
                // 条件分支
                if let Some(first) = self.web_items.first().map(|i| i.uid()) { // 模式匹配条件分支
                    // 条件分支
                    self.web_open_preview(ctx, first); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        false // 语句
    } // 块结束

    /// Advance the settle timer and request the screenshot once the window has（中文说明：请求、窗口）
    /// had time to resize and render.（中文说明）
    fn shot_post(&mut self, ctx: &egui::Context) { // 定义函数 shot_post
        // 函数 shot_post
        let Some(sh) = self.shot.as_mut() else { // 绑定变量 Some
            // 变量 Some
            return; // 返回
        }; // 块结束
        if sh.pending || sh.finished() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        sh.settle += 1; // 语句
        ctx.request_repaint(); // 截图模式不等事件，持续推进 settle 计数
        if sh.settle >= wp_ui_kit::shot::settle_frames() { // 条件判断
            // 条件分支
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot); // 语句
            sh.pending = true; // 语句
        } // 块结束
    } // 块结束

    /// Keep the thumbnail texture cache bounded so scanning thousands of images（中文说明：缓存）
    /// cannot exhaust VRAM/RAM. Evicted paths are forgotten by the thumbnailer（中文说明：路径）
    /// so they are re-decoded if they scroll back into view.（中文说明）
    fn enforce_tex_cap(&mut self) { // 定义函数 enforce_tex_cap
        // 函数 enforce_tex_cap
        let plan = evict_plan(&self.tex_order, TEX_CAP); // 变量 plan
        if plan.is_empty() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        for k in &plan { // 遍历循环
            // 循环
            self.tex_cache.remove(k); // 语句
            self.thumb.forget(k); // 语句
        } // 块结束
        self.tex_order.retain(|k| self.tex_cache.contains_key(k)); // 语句
    } // 块结束

    // ---- Online daily wallpaper (Bing) ------------------------------------（中文说明）
    fn start_online_fetch(&mut self, idx: u32) { // 定义函数 start_online_fetch
        // 函数 start_online_fetch
        if self.online_loading { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        self.online_loading = true; // 语句
        self.online_idx = idx; // 语句
        self.status = format!("正在获取在线壁纸（第 {} 张）…", idx + 1); // 语句
        let (tx, rx) = std::sync::mpsc::channel(); // 调用 let
        self.online_rx = Some(rx); // 语句
        let cache = config_dir().join("online"); // 变量 cache
        std::thread::spawn(move || { // 字段/参数 std
            // 调用 spawn
            let r = wp_engine_wallpaper::provider::online::fetch(idx, &cache); // 变量 r
            let _ = tx.send(r); // 变量 _
        }); // 语句
    } // 块结束

    fn apply_online_wallpaper(&mut self) { // 定义函数 apply_online_wallpaper
        // 函数 apply_online_wallpaper
        let (path, title) = match &self.online_img { // 解构绑定变量
            // 调用 let
            Some(img) => (img.path.clone(), img.title.clone()), // 匹配分支
            None => { // 匹配分支处理
                // 匹配分支
                self.status = "请先获取在线壁纸".to_string(); // 语句
                return; // 返回
            } // 块结束
        }; // 块结束
        self.submit_set_static(&path); // 后台设置，避免 SPI 广播阻塞 UI
        self.status = format!("正在设置静态壁纸：{title}"); // 语句
    } // 块结束

    fn set_lock_from_current(&mut self) { // 定义函数 set_lock_from_current
        // 函数 set_lock_from_current
        let Some(path) = self.current_path() else { // 绑定变量 Some
            // 变量 Some
            self.status = "请先选择一张壁纸".to_string(); // 语句
            return; // 返回
        }; // 块结束
           // 当前是动态壁纸视频时，先截取一帧再设置（锁屏只支持静态图片）。
        if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(&path) { // 条件判断
            // 条件分支
            self.with_mpv_or_download(AfterMpv::LockVideo(path)); // 语句
        } else { // 否则分支
            // 语句
            self.apply_lock_screen(&path); // 语句
        } // 块结束
    } // 块结束

    fn set_lock_from_online(&mut self) { // 定义函数 set_lock_from_online
        // 函数 set_lock_from_online
        let Some(img) = &self.online_img else { // 绑定变量 Some
            // 变量 Some
            self.status = "请先获取在线壁纸".to_string(); // 语句
            return; // 返回
        }; // 块结束
        let path = img.path.clone(); // 变量 path
        self.apply_lock_screen(&path); // 语句
    } // 块结束

    /// 把视频设为锁屏壁纸。
    ///
    /// Windows 锁屏只接受静态图片、无法直接播放视频，因此先用 mpv 从视频中截取
    /// 一帧作为海报图（缓存于 `<配置目录>/lock_posters/<文件名>.png`），再按普通
    /// 静态壁纸设置锁屏（必要时走 UAC 提权）。
    fn set_lock_from_video(&mut self, video: &Path) { // 定义函数 set_lock_from_video
        // 函数 set_lock_from_video
        let stem = video // 变量 stem
            .file_stem() // 语句
            .map(|s| s.to_string_lossy().to_string()) // 语句
            .unwrap_or_else(|| "poster".to_string()); // 语句
        let out = config_dir() // 绑定变量 out
            .join("lock_posters") // 调用方法 join
            .join(format!("{stem}.png")); // 变量 out
                                          // 截帧要启动 mpv，最坏 20 秒：必须放后台，否则 UI 直接「未响应」。
        self.status = "正在从视频截取一帧用于锁屏…".to_string(); // 语句
        let _ = self.wall_tx.send(WallJob::Poster { // 绑定变量 _
            // 变量 _
            video: video.to_path_buf(), // 字段 video
            out,                        // 字段 out
            to_lock: true,              // 字段 to_lock
        }); // 语句
    } // 块结束

    /// Set the lock-screen image, transparently requesting administrator rights（中文说明：设置、请求）
    /// when needed. On Windows the write goes to `HKLM`, so a non-elevated（中文说明：写入、窗口）
    /// attempt is denied (code 5): rather than telling the user to "run as（中文说明：运行）
    /// administrator", we relaunch ourselves through the UAC prompt, perform the（中文说明）
    /// write in that elevated copy, then report the outcome and carry on.（中文说明：写入、端口）
    fn apply_lock_screen(&mut self, path: &Path) { // 定义函数 apply_lock_screen
        // 函数 apply_lock_screen
        match wallpaper::set_lock_screen(path) { // 模式匹配分支
            // 分支匹配
            Ok(_) => self.status = "已设置静态锁屏壁纸".to_string(), // 匹配分支
            Err(e) if e.needs_admin && !wp_infra_platform::platform::elevate::is_elevated() => { // 返回错误结果
                // 匹配分支
                // 提权会弹 UAC 并 `WaitForSingleObject(INFINITE)` 等子进程完成，可能阻塞
                // 很久——绝不能放在 UI 线程（否则就是「未响应」）。丢到后台线程，结果
                // 在 `update` 里消费。
                self.status = "正在请求管理员权限以设置锁屏…".to_string(); // 语句
                let arg = path.to_string_lossy().to_string(); // 变量 arg
                let (tx, rx) = std::sync::mpsc::channel(); // 调用 let
                self.lock_elev_rx = Some(rx); // 语句
                std::thread::spawn(move || { // 字段/参数 std
                    // 调用 spawn
                    let r = wp_infra_platform::platform::elevate::run_elevated( // 绑定变量 r
                        wp_infra_platform::platform::elevate::ACTION_LOCK_SCREEN, // 字段/参数 wp_infra_platform
                        &[arg], // 执行语句
                    ); // 变量 r
                    let _ = tx.send(r); // 变量 _
                }); // 语句
            } // 块结束
            Err(e) => { // 返回错误结果
                // 匹配分支
                self.status = format!("锁屏设置失败：{e}"); // 语句
                crate::report_api::report_error("锁屏", &e.to_string()); // 字段/参数 crate
                // 调用 report_error
            } // 块结束
        } // 块结束
    } // 块结束

    fn ui_online(&mut self, ui: &mut egui::Ui) { // 定义函数 ui_online
        // 函数 ui_online
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            ui.label( // 执行语句
                // 语句
                RichText::new("每日壁纸 · 在线") // 调用 new
                    .size(20.0) // 语句
                    .strong() // 语句
                    .color(theme::text()), // 语句
            ); // 块结束
            ui.add_space(8.0); // 语句
            chip( // 调用 chip
                ui, // 传入或列举 ui
                "Bing · cn.bing.com", // 执行语句
                theme::accent_soft(), // 字段/参数 theme
                theme::accent(), // 字段/参数 theme
            ); // 调用 chip
        }); // 语句
        ui.add_space(2.0); // 语句
        ui.label( // 语句
            RichText::new( // 调用 new
                "联网获取 Bing 每日静态壁纸（cn.bing.com，国内可直接访问）。可设为静态桌面 / 静态锁屏、赞或踩、切换上一张/下一张，并支持每日自动更换。", // 语句
            ) // 块结束
            .size(11.5) // 语句
            .color(theme::subtext()), // 语句
        ); // 块结束
        ui.add_space(12.0); // 语句

        if !self.wallpaper_managers.is_empty() { // 条件判断
            // 条件分支
            egui::Frame::none() // 调用 none
                .fill(theme::accent_soft()) // 语句
                .rounding(Rounding::same(10.0)) // 语句
                .inner_margin(egui::Margin::symmetric(12.0, 8.0)) // 语句
                .show(ui, |ui| { // 调用方法 show
                    // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!( // 调用 new
                            "⚠ 检测到可能在接管桌面壁纸的程序：{}。若点击「设为静态桌面壁纸」后桌面没有变化，请退出该程序（例如华硕 Armoury Crate 的 Aura 壁纸功能）后重试。", // 语句
                            self.wallpaper_managers.join("、") // 语句
                        )) // 语句
                        .size(11.5) // 语句
                        .color(theme::accent()), // 语句
                    ); // 块结束
                }); // 语句
            ui.add_space(10.0); // 语句
        } // 块结束

        // Toolbar ----------------------------------------------------------（中文说明）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 12.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                if self.compact { // 条件判断
                    // 条件分支
                    // 紧凑布局：动作按钮与复选框各占一行并自动换行，避免按钮被挤出屏幕。
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        if primary_button(ui, "获取今日壁纸").clicked() { // 条件判断
                            // 条件分支
                            self.start_online_fetch(0); // 语句
                        } // 块结束
                        if ghost_button(ui, "‹ 上一张").clicked() { // 条件判断
                            // 条件分支
                            let i = self.online_idx.saturating_sub(1); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if ghost_button(ui, "下一张 ›").clicked() { // 条件判断
                            // 条件分支
                            let i = (self.online_idx + 1).min(7); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if self.online_loading { // 条件判断
                            // 条件分支
                            chip(ui, "获取中…", theme::accent_soft(), theme::accent()); // 调用 chip
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        let mut d = self.cfg.daily_online; // 变量 d
                        if ui.checkbox(&mut d, "自动每日换壁纸").changed() { // 条件判断
                            // 条件分支
                            self.cfg.daily_online = d; // 语句
                            if d { // 条件判断
                                // 条件分支
                                self.online_boot_checked = true; // 语句
                                if self.online_img.is_none() { // 条件判断
                                    // 条件分支
                                    self.start_online_fetch(0); // 语句
                                } // 块结束
                            } // 块结束
                        } // 块结束
                        let mut a = self.cfg.online_auto_set; // 变量 a
                        if ui.checkbox(&mut a, "获取后自动设为静态桌面").changed() { // 条件判断
                            // 条件分支
                            self.cfg.online_auto_set = a; // 语句
                        } // 块结束
                    }); // 语句
                } else { // 否则分支
                    // 语句
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        if primary_button(ui, "获取今日壁纸").clicked() { // 条件判断
                            // 条件分支
                            self.start_online_fetch(0); // 语句
                        } // 块结束
                        if ghost_button(ui, "‹ 上一张").clicked() { // 条件判断
                            // 条件分支
                            let i = self.online_idx.saturating_sub(1); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if ghost_button(ui, "下一张 ›").clicked() { // 条件判断
                            // 条件分支
                            let i = (self.online_idx + 1).min(7); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if self.online_loading { // 条件判断
                            // 条件分支
                            chip(ui, "获取中…", theme::accent_soft(), theme::accent()); // 调用 chip
                            // 调用 chip
                        } // 块结束
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                            // 语句
                            let mut d = self.cfg.daily_online; // 变量 d
                            if ui.checkbox(&mut d, "自动每日换壁纸").changed() { // 条件判断
                                // 条件分支
                                self.cfg.daily_online = d; // 语句
                                if d { // 条件判断
                                    // 条件分支
                                    self.online_boot_checked = true; // 语句
                                    if self.online_img.is_none() { // 条件判断
                                        // 条件分支
                                        self.start_online_fetch(0); // 语句
                                    } // 块结束
                                } // 块结束
                            } // 块结束
                            let mut a = self.cfg.online_auto_set; // 变量 a
                            if ui.checkbox(&mut a, "获取后自动设为静态桌面").changed() { // 条件判断
                                // 条件分支
                                self.cfg.online_auto_set = a; // 语句
                            } // 块结束
                        }); // 语句
                    }); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Preview + info card ---------------------------------------------（中文说明）
        let tex_id = self.online_tex.as_ref().map(|t| t.id()); // 变量 tex_id
        let tex_size = self.online_tex.as_ref().map(|t| t.size()); // 变量 tex_size
        let info = self.online_img.as_ref().map(|i| { // 绑定变量 info
            // 变量 info
            ( // 开始代码块
                // 语句
                i.title.clone(),     // 语句
                i.copyright.clone(), // 语句
                i.date.clone(),      // 语句
                i.url.clone(),       // 语句
            ) // 块结束
        }); // 语句

        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(16.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 4.0), // 字段 offset
                blur: 16.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                let w = ui.available_width(); // 变量 w
                let h = preview_img_height(ui.ctx(), 0.5); // 变量 h
                let (rect, _) = // 调用 let
                    ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover()); // 语句
                { // 开始代码块
                    // 语句
                    let p = ui.painter(); // 变量 p
                    p.rect_filled(rect, Rounding::same(10.0), theme::extreme()); // 语句
                    match (tex_id, tex_size) { // 模式匹配分支
                        // 分支匹配
                        (Some(id), Some(ts)) => { // 匹配分支处理
                            // 匹配分支
                            let tw = ts[0] as f32; // 变量 tw
                            let th = ts[1] as f32; // 变量 th
                            if tw > 0.0 && th > 0.0 { // 条件判断
                                // 条件分支
                                let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                let size = Vec2::new(tw * s, th * s); // 变量 size
                                let ir = egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                p.image( // 执行语句
                                    // 语句
                                    id, // 语句
                                    ir, // 语句
                                    egui::Rect::from_min_max( // 字段/参数 egui
                                        // 调用 from_min_max
                                        egui::pos2(0.0, 0.0), // 字段 egui
                                        egui::pos2(1.0, 1.0), // 字段 egui
                                    ), // 语句
                                    Color32::WHITE, // 字段 Color32
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        _ => { // 匹配分支处理
                            // 匹配分支
                            let txt = if self.online_loading { // 绑定变量 txt
                                // 变量 txt
                                "正在联网获取…" // 语句
                            } else { // 否则分支
                                // 语句
                                "点击「获取今日壁纸」开始" // 语句
                            }; // 块结束
                            p.text( // 执行语句
                                // 语句
                                rect.center(),                    // 语句
                                egui::Align2::CENTER_CENTER,      // 字段 egui
                                txt,                              // 语句
                                egui::FontId::proportional(14.0), // 字段 egui
                                theme::subtext(),                 // 字段 theme
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                } // 块结束
                ui.add_space(12.0); // 语句

                // "了解有关此图片信息" info panel.
                egui::Frame::none() // 调用 none
                    .fill(theme::extreme()) // 语句
                    .rounding(Rounding::same(10.0)) // 语句
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0)) // 语句
                    .show(ui, |ui| { // 调用方法 show
                        // 语句
                        ui.horizontal_wrapped(|ui| { // 执行语句
                            // 语句
                            chip( // 调用 chip
                                // 调用 chip
                                ui,                      // 语句
                                "🔎 了解有关此图片信息", // 语句
                                theme::accent_soft(),    // 字段 theme
                                theme::accent(),         // 字段 theme
                            ); // 块结束
                            if let Some((title, _c, date, _u)) = &info { // 模式匹配条件分支
                                // 条件分支
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new(title) // 执行语句
                                        .size(13.5) // 调用方法 size
                                        .strong() // 调用方法 strong
                                        .color(theme::text()), // 字段 RichText
                                ); // 块结束
                                if !date.is_empty() { // 条件判断
                                    // 条件分支
                                    ui.label( // 执行语句
                                        // 语句
                                        RichText::new(date).size(11.0).color(theme::subtext()), // 字段 RichText
                                    ); // 块结束
                                } // 块结束
                            } else { // 否则分支
                                // 语句
                                ui.label( // 语句
                                    RichText::new("暂无图片信息") // 调用 new
                                        .size(12.0) // 语句
                                        .color(theme::subtext()), // 语句
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                        if let Some((_t, copyright, _d, _u)) = &info { // 模式匹配条件分支
                            // 条件分支
                            if !copyright.is_empty() { // 条件判断
                                // 条件分支
                                ui.add_space(4.0); // 语句
                                ui.label( // 语句
                                    RichText::new(copyright) // 调用 new
                                        .size(11.0) // 语句
                                        .color(theme::subtext()), // 语句
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                    }); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if primary_button(ui, "设为静态桌面壁纸").clicked() { // 条件判断
                        // 条件分支
                        self.apply_online_wallpaper(); // 语句
                    } // 块结束
                    if ghost_button(ui, "设为静态锁屏").clicked() { // 条件判断
                        // 条件分支
                        self.set_lock_from_online(); // 语句
                    } // 块结束
                      // Add / remove the fetched daily wallpaper from the slideshow.（中文说明：移除、移动）
                    if let Some(opath) = self.online_img.as_ref().map(|i| i.path.clone()) { // 模式匹配条件分支
                        // 条件分支
                        let in_pl = self.in_playlist(&opath); // 变量 in_pl
                        let lbl = if in_pl { // 绑定变量 lbl
                            "移出静态轮播" // 执行语句
                        } else { // 否则分支
                            "+ 加入静态轮播" // 执行语句
                        }; // 变量 lbl
                        if ghost_button(ui, lbl) // 条件分支
                            .on_hover_text(if in_pl { // 调用方法 on_hover_text
                                // 语句
                                "从轮播清单移除这张静态每日壁纸" // 语句
                            } else { // 否则分支
                                // 语句
                                "把这张静态每日壁纸加入轮播清单" // 语句
                            }) // 语句
                            .clicked() // 调用方法 clicked
                        // 语句
                        { // 开始代码块
                            // 语句
                            if in_pl { // 条件判断
                                // 条件分支
                                self.remove_from_playlist(&opath); // 语句
                            } else { // 否则分支
                                // 语句
                                self.add_to_playlist(&opath); // 语句
                            } // 块结束
                        } // 块结束
                    } // 块结束
                    if let Some((_t, _c, _d, url)) = &info { // 模式匹配条件分支
                        // 条件分支
                        if ghost_button(ui, "打开图片页面").clicked() { // 条件判断
                            // 条件分支
                            open_url(url); // 调用 open_url
                        } // 块结束
                    } // 块结束
                      // 点赞 / 踩：紧凑布局随按钮自动换行；桌面布局贴右显示。
                    if self.compact { // 条件判断
                        // 条件分支
                        if ghost_button(ui, &format!("👎 {}", self.cfg.online_dislikes)).clicked() // 条件判断
                        { // 开始代码块
                            // 条件分支
                            self.cfg.online_dislikes += 1; // 语句
                            self.status = "已记录：不喜欢这张".to_string(); // 语句
                        } // 块结束
                        if ghost_button(ui, &format!("👍 {}", self.cfg.online_likes)).clicked() { // 条件判断
                            // 条件分支
                            self.cfg.online_likes += 1; // 语句
                            self.status = "已记录：喜欢这张".to_string(); // 语句
                        } // 块结束
                    } else { // 否则分支
                        // 语句
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                            // 语句
                            if ghost_button(ui, &format!("👎 {}", self.cfg.online_dislikes)) // 条件判断
                                .clicked() // 调用方法 clicked
                            { // 开始代码块
                                // 条件分支
                                self.cfg.online_dislikes += 1; // 语句
                                self.status = "已记录：不喜欢这张".to_string(); // 语句
                            } // 块结束
                            if ghost_button(ui, &format!("👍 {}", self.cfg.online_likes)).clicked() // 条件判断
                            { // 开始代码块
                                // 条件分支
                                self.cfg.online_likes += 1; // 语句
                                self.status = "已记录：喜欢这张".to_string(); // 语句
                            } // 块结束
                        }); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
    } // 块结束

    // ---- UI sections ------------------------------------------------------（中文说明）
    // ---- 网上壁纸库（多站点） --------------------------------------------
    /// 汇总载入所有站点分类 / 搜索结果的第 `page` 页（1 基）。后台线程取数据，
    /// 结果在 `update()` 里轮询。
    fn web_load(&mut self, page: u32) { // 定义函数 web_load
        // 允许新请求顶替进行中的请求：新接收端会替换旧的，旧结果自动作废。
        self.web_loading = true; // 赋值 self.web_loading
        if self.web_only_fav { // 条件判断
            // 收藏视图不联网，只展示本地收藏。
            self.web_loading = false; // 赋值 self.web_loading
            self.web_persist(); // 调用 web_persist
            return; // 返回结果
        } // 结束代码块
        let page = page.max(1); // 绑定变量 page
        let keyword = if self.web_search_active { // 绑定变量 keyword
            self.web_query.trim().to_string() // 执行语句
        } else { // 否则分支
            String::new() // 执行语句
        }; // 结束代码块
        let cats = wp_engine_wallpaper::provider::websrc::merged_categories_for( // 绑定变量 cats
            self.web_dynamic, // 执行语句
            self.web_resolution, // 执行语句
        ); // 执行语句
        let category = cats // 绑定变量 category
            .get(self.web_category.min(cats.len().saturating_sub(1))) // 调用方法 get
            .copied() // 调用方法 copied
            .unwrap_or("全部") // 调用方法 unwrap_or
            .to_string(); // 类型/字符串转换
        let sids = self.web_search_ids.clone(); // 绑定变量 sids
        let dynamic = self.web_dynamic; // 绑定变量 dynamic
        let res = self.web_resolution; // 绑定变量 res
        let kind = if dynamic { // 绑定变量 kind
            "动态壁纸" // 执行语句
        } else { // 否则分支
            "静态壁纸" // 执行语句
        }; // 结束代码块
        let res_note = if res == wp_domain::config::WebResFilter::All { // 绑定变量 res_note
            String::new() // 执行语句
        } else { // 否则分支
            format!(" · {}", res.label()) // 格式化字符串
        }; // 结束代码块
        self.status = format!("正在汇总查询{kind}{res_note}（第 {page} 页）…"); // 赋值 self.status
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        self.web_list_rx = Some(rx); // 赋值 self.web_list_rx
        std::thread::spawn(move || { // 字段/参数 std
            let r = wp_engine_wallpaper::provider::websrc::fetch_all( // 绑定变量 r
                page, &keyword, &category, &sids, dynamic, res, // 执行语句
            ); // 执行语句
            let _ = tx.send(r); // 绑定变量 _
        }); // 结束代码块
        self.web_persist(); // 调用 web_persist
    } // 结束代码块

    /// 切换「静态壁纸 / 动态壁纸」大类：重置分类并重新汇总第一页。
    fn web_switch_kind(&mut self, dynamic: bool) { // 定义函数 web_switch_kind
        if self.web_dynamic == dynamic { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.web_dynamic = dynamic; // 赋值 self.web_dynamic
        self.web_category = 0; // 赋值 self.web_category
        self.web_search_ids = vec![None; wp_engine_wallpaper::provider::websrc::SOURCES.len()]; // 赋值 self.web_search_ids
        self.web_error = None; // 赋值 self.web_error
        self.web_preview_id = None; // 赋值 self.web_preview_id
        self.web_preview_tex = None; // 赋值 self.web_preview_tex
        self.web_preview_want = None; // 赋值 self.web_preview_want
        self.web_load(1); // 调用 web_load
        self.web_persist(); // 调用 web_persist
    } // 结束代码块

    /// 切换「全部 / 4K / 1080P」清晰度筛选：清空已解析缓存以便按新清晰度重新获取。
    fn web_switch_resolution(&mut self, res: wp_domain::config::WebResFilter) { // 定义函数 web_switch_resolution
        if self.web_resolution == res { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.web_resolution = res; // 赋值 self.web_resolution
        self.web_category = 0; // 赋值 self.web_category
        self.web_search_ids = vec![None; wp_engine_wallpaper::provider::websrc::SOURCES.len()]; // 赋值 self.web_search_ids
        self.web_error = None; // 赋值 self.web_error
        self.web_preview_id = None; // 赋值 self.web_preview_id
        self.web_preview_tex = None; // 赋值 self.web_preview_tex
        self.web_preview_want = None; // 赋值 self.web_preview_want
        self.web_full.clear(); // 执行语句
        self.web_load(1); // 调用 web_load
        self.web_persist(); // 调用 web_persist
    } // 结束代码块

    /// 后台取某张壁纸的原图（详情页 → 原图直链 → 下载到缓存）。
    fn web_prepare(&mut self, uid: u64) { // 定义函数 web_prepare
        if self.web_busy || matches!(self.web_full.get(&uid), Some(Some(_))) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let Some(item) = self.web_view_items().into_iter().find(|i| i.uid() == uid) else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        self.web_busy = true; // 赋值 self.web_busy
        self.web_pending_item = Some(item.clone()); // 赋值 self.web_pending_item
        let res = self.web_resolution; // 绑定变量 res
        self.status = format!("正在解析原图（#{}）…", item.id); // 赋值 self.status
        let cache = self.web_thumb.cache_dir().to_path_buf(); // 绑定变量 cache
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        self.web_full_rx = Some(rx); // 赋值 self.web_full_rx
        std::thread::spawn(move || { // 字段/参数 std
            crate::report_api::thread_state("web-full", "解析 / 下载原图", true); // 字段/参数 crate
            let r = wp_engine_wallpaper::provider::websrc::full(&item, &cache, res); // 绑定变量 r
            let _ = tx.send((uid, r)); // 绑定变量 _
            crate::report_api::thread_state("web-full", "解析 / 下载原图", false); // 字段/参数 crate
        }); // 结束代码块
    } // 结束代码块

    /// 原图就绪后执行选定的动作。
    fn apply_web_full( // 定义函数 apply_web_full
        &mut self, // 执行语句
        kind: WebApply, // 字段/参数 kind
        full: &wp_engine_wallpaper::provider::websrc::Full, // 字段/参数 full
    ) { // 执行语句
        let path = full.path.clone(); // 绑定变量 path
        self.add_to_playlist(&path); // 调用 add_to_playlist
        match kind { // 模式匹配分支
            WebApply::Wallpaper => { // 匹配分支处理
                self.submit_set_static(&path); // 后台设置，避免 SPI 广播阻塞 UI
                self.status = format!("正在设置静态壁纸：{}", full.title); // 赋值 self.status
            } // 结束代码块
            WebApply::Lock => self.apply_lock_screen(&path), // 匹配分支处理
            WebApply::Save => self.web_save(full), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 把已下载的 mp4 设为动态壁纸（自建桌面宿主 + mpv，Windows/macOS/Linux）。
    fn apply_live_wallpaper(&mut self, path: &Path) { // 定义函数 apply_live_wallpaper
        self.pending_live = None; // 覆盖上一次尚未启动的动态壁纸
                                  // 有已缓存的首帧海报：先把海报铺到底层（后台异步设壁纸，不阻塞 UI），铺好
                                  // 之后的工作线程回调里再启动宿主——避免「先停旧宿主、后铺海报」的空档闪出
                                  // 旧壁纸；mpv 初始化期间桌面显示的就是这一帧。
        if let Some(poster) = self.live_poster(path) { // 模式匹配条件分支
            self.pending_live = Some((path.to_path_buf(), poster.clone())); // 语句
            self.submit_set_static(&poster); // 调用 submit_set_static
        } else { // 否则分支
            // 还没有海报：后台生成（供下次/清单用），本次直接启动宿主。
            self.queue_poster(path); // 语句
            self.start_live_wallpaper(path); // 调用 start_live_wallpaper
        } // 结束代码块
    } // 结束代码块

    /// 启动动态壁纸宿主（停止旧宿主 + 建宿主窗口 + 用 mpv 播放）。
    ///
    /// Windows 把整个过程交给后台宿主线程 [`LiveSlot`]：建窗口要与 Explorer 通信、
    /// 还要 kill/wait 旧 mpv，跑在 UI 线程上就是「切到动态壁纸瞬间未响应」的主因。
    /// macOS 的 NSWindow 必须在主线程创建，故保持同步。
    fn start_live_wallpaper(&mut self, path: &Path) { // 定义函数 start_live_wallpaper
        // 函数 start_live_wallpaper
        let name = path // 变量 name
            .file_name() // 语句
            .map(|s| s.to_string_lossy().to_string()) // 语句
            .unwrap_or_default(); // 语句
        crate::report_api::set_scene("轮播/切换 → 动态壁纸"); // 语句
        self.status = format!("正在切换到动态壁纸：{name}"); // 语句
        self.live_video_active = Some(path.to_path_buf()); // 赋值 self.live_video_active
        self.dispatch_live(LiveCmd::Set(path.to_path_buf())); // 调用 dispatch_live
    } // 块结束

    /// 把一条动态壁纸命令交给后台宿主线程（非 Windows 平台同步执行）。
    fn dispatch_live(&mut self, cmd: LiveCmd) { // 定义函数 dispatch_live
        // 函数 dispatch_live
        if matches!(&cmd, LiveCmd::Stop) { // 条件判断
            self.live_video_active = None; // 赋值 self.live_video_active
        } // 结束代码块
        if LIVE_ASYNC { // 条件判断
            // 条件分支
            self.live_slot.submit(cmd); // 语句
        } else { // 否则分支
            // 语句
            match cmd { // 模式匹配分支
                // 分支匹配
                LiveCmd::Set(p) => { // 匹配分支处理
                    // 匹配分支
                    let r = // 绑定变量 r
                        wp_engine_wallpaper::wallpaper::livewall::set_live_wallpaper(&p); // 变量 r
                    self.on_live_done(Some(p), r); // 语句
                } // 块结束
                LiveCmd::Stop => { // 匹配分支处理
                    // 匹配分支
                    let _ = wp_engine_wallpaper::wallpaper::livewall::stop(); // 绑定变量 _
                    // 变量 _
                } // 块结束
            } // 块结束
        } // 块结束
    } // 块结束

    /// 处理动态壁纸宿主操作的结果（宿主线程回传或同步返回）。
    fn on_live_done(&mut self, what: Option<PathBuf>, res: Result<(), String>) { // 定义函数 on_live_done
        // 函数 on_live_done
        match res { // 模式匹配分支
            // 分支匹配
            Ok(_) => { // 返回成功结果
                // 匹配分支
                if let Some(p) = what { // 模式匹配条件分支
                    // 条件分支
                    self.status = format!("已设为动态壁纸：{}", p.display()); // 语句
                } // 块结束
            } // 块结束
            Err(e) => { // 返回错误结果
                // 匹配分支
                self.status = format!("动态壁纸设置失败：{e}"); // 语句
                                                                // 异步宿主线程可能已开始处理更新的壁纸；只清掉本次失败的目标，
                                                                // 不要误伤刚切换的新视频。
                if what.as_deref() == self.live_video_active.as_deref() { // 条件判断
                    self.live_video_active = None; // 赋值 self.live_video_active
                } // 结束代码块
                crate::report_api::note(&format!("动态壁纸失败：{e}")); // 语句
                crate::report_api::report_error("动态壁纸", &e); // 字段/参数 crate
                // 调用 report_error
            } // 块结束
        } // 块结束
    } // 块结束

    /// 动态壁纸「首帧海报」缓存路径：`<配置目录>/live_posters/<文件名>-<路径哈希>.png`。
    /// 加入路径哈希，避免不同目录下的同名视频共用缓存。
    fn live_poster_path(&self, video: &Path) -> PathBuf { // 定义函数 live_poster_path
        let stem = video // 绑定变量 stem
            .file_stem() // 调用方法 file_stem
            .map(|s| s.to_string_lossy().to_string()) // 映射转换值
            .unwrap_or_else(|| "poster".to_string()); // 调用方法 unwrap_or_else
        let mut h: u64 = 0xcbf2_9ce4_8422_2325; // 声明可变变量 h
        for b in video.to_string_lossy().as_bytes() { // 遍历循环
            h ^= *b as u64; // 执行语句
            h = h.wrapping_mul(0x0000_0100_0000_01b3); // 赋值 h
        } // 结束代码块
        config_dir() // 调用 config_dir
            .join("live_posters") // 调用方法 join
            .join(format!("{stem}-{:08x}.png", h as u32)) // 调用方法 join
    } // 结束代码块

    /// 已缓存的视频首帧海报路径；未缓存则返回 `None`。
    ///
    /// **不在这里截取**（mpv 截帧需几百毫秒到一秒，放 UI 线程会卡住轮播）；
    /// 截取统一交给后台预热 [`Self::precache_live_posters`]。
    fn live_poster(&self, video: &Path) -> Option<PathBuf> { // 定义函数 live_poster
        let out = self.live_poster_path(video); // 绑定变量 out
        out.is_file().then_some(out) // 执行语句
    } // 结束代码块

    /// 后台为轮播清单里的视频预截首帧海报（单线程队列、尽力而为），
    /// 这样轮播轮到动态壁纸时可以「秒切」，也能在清单 / 卡片里显示缩略图。
    fn precache_live_posters(&mut self) { // 定义函数 precache_live_posters
        let vids: Vec<PathBuf> = self // 绑定变量 vids
            .slide_paths() // 调用方法 slide_paths
            .into_iter() // 调用方法 into_iter
            .filter(|p| wp_engine_wallpaper::wallpaper::thumbs::is_video_file(p)) // 按条件过滤
            .collect(); // 收集为集合
        for v in vids { // 遍历循环
            self.queue_poster(&v); // 调用 queue_poster
        } // 结束代码块
    } // 结束代码块

    /// 需要 mpv 的动态壁纸 / 锁屏动作：mpv 已就绪则直接执行；缺失时（Windows）先在
    /// 后台按需下载 mpv，下载完成后再执行 `after`。mpv 不随安装包分发。
    fn with_mpv_or_download(&mut self, after: AfterMpv) { // 定义函数 with_mpv_or_download
        // 从网上壁纸库直接「设为动态壁纸」时不会经过 `apply_path`，
        // 这里统一记录目标视频，保证休眠唤醒 / 重启后仍能恢复正确的壁纸。
        if let AfterMpv::LiveWallpaper(path) = &after { // 模式匹配条件分支
            self.cfg.last_path = Some(path.clone()); // 赋值 self.cfg.last_path
            self.current = self.images.iter().position(|item| item == path); // 赋值 self.current
        } // 结束代码块
        #[cfg(target_os = "android")] // 条件编译属性
        if let AfterMpv::LiveWallpaper(path) = after { // 模式匹配条件分支
            self.status = format!("正在设置动态壁纸：{}", path.display()); // 赋值 self.status
            let _ = self.wall_tx.send(WallJob::SetDynamic(path)); // 绑定变量 _
            return; // 返回结果
        } // 结束代码块
        #[cfg(windows)] // 条件编译属性
        if let AfterMpv::LiveWallpaper(path) = &after { // 模式匹配条件分支
            if self.cfg.live_backend == wp_domain::config::LiveBackend::MediaFoundation // 条件判断
            { // 开始代码块
                let p = path.clone(); // 绑定变量 p
                self.apply_live_wallpaper(&p); // 调用 apply_live_wallpaper
                return; // 返回结果
            } // 结束代码块
        } // 结束代码块
        if wp_engine_wallpaper::wallpaper::livewall::mpv_available() // 条件判断
            || !wp_engine_wallpaper::wallpaper::livewall::supported() // 执行语句
        { // 开始代码块
            self.run_after_mpv(after); // 调用 run_after_mpv
            return; // 返回结果
        } // 结束代码块
        self.mpv_after = Some(after); // 赋值 self.mpv_after
        self.start_mpv_download(); // 调用 start_mpv_download
    } // 结束代码块

    /// 后台按需下载 mpv 到用户缓存目录（仅本机缺失时，第一次需要）。
    fn start_mpv_download(&mut self) { // 定义函数 start_mpv_download
        if self.mpv_dl_busy { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.mpv_dl_busy = true; // 赋值 self.mpv_dl_busy
        crate::report_api::note("开始按需下载 mpv（动态壁纸/锁屏所需）"); // 语句
        self.status = "正在准备动态壁纸所需的 mpv 播放器…（Windows 缺失时会按需下载）".to_string(); // 赋值 self.status
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        self.mpv_dl_rx = Some(rx); // 赋值 self.mpv_dl_rx
        std::thread::spawn(move || { // 字段/参数 std
            let _ = tx.send(wp_engine_wallpaper::wallpaper::livewall::ensure_mpv()); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块

    /// 执行「下载 mpv 完成后」的待办动作。
    fn run_after_mpv(&mut self, after: AfterMpv) { // 定义函数 run_after_mpv
        match after { // 模式匹配分支
            AfterMpv::LiveWallpaper(p) => self.apply_live_wallpaper(&p), // 匹配分支处理
            AfterMpv::LockVideo(p) => self.set_lock_from_video(&p), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 某个站点的保存目录：`图片/网上壁纸库/<站点>`。
    fn web_save_dir_for(&self, src: usize) -> PathBuf { // 定义函数 web_save_dir_for
        let src = src.min(wp_engine_wallpaper::provider::websrc::SOURCES.len() - 1); // 绑定变量 src
        wp_domain::config::home() // 字段/参数 wp_domain
            .join("Pictures") // 调用方法 join
            .join("网上壁纸库") // 调用方法 join
            .join(wp_engine_wallpaper::provider::websrc::SOURCES[src].key) // 调用方法 join
    } // 结束代码块

    /// 把原图另存到「图片/网上壁纸库/<站点>」目录。
    fn web_save(&mut self, full: &wp_engine_wallpaper::provider::websrc::Full) { // 定义函数 web_save
        let dir = self.web_save_dir_for(full.src); // 绑定变量 dir
        let _ = std::fs::create_dir_all(&dir); // 绑定变量 _
        let name = full // 绑定变量 name
            .path // 调用方法 path
            .file_name() // 调用方法 file_name
            .map(|s| s.to_string_lossy().to_string()) // 映射转换值
            .unwrap_or_else(|| format!("web_{}.jpg", full.id)); // 调用方法 unwrap_or_else
        let dest = dir.join(name); // 绑定变量 dest
        match std::fs::copy(&full.path, &dest) { // 模式匹配分支
            Ok(_) => self.status = format!("已下载原图到 {}", dest.display()), // 返回成功结果
            Err(e) => self.status = format!("保存失败：{e}"), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    /// 下载动态壁纸（mp4）到「图片/网上壁纸库/<站点>」目录。
    /// `after` 决定下载完成后执行的动作：保存 / 设为动态壁纸 / 加入轮播。
    fn web_video_download(&mut self, src: usize, url: String, name: String, after: WebVideoAfter) { // 定义函数 web_video_download
        // 允许多个下载并发进行（不同条目 / 保存 + 设为壁纸），各自完成后执行动作。
        if self.web_video_jobs.len() >= 4 { // 条件判断
            self.status = "动态壁纸下载队列已满，请稍候…".to_string(); // 赋值 self.status
            return; // 返回结果
        } // 结束代码块
        let src = src.min(wp_engine_wallpaper::provider::websrc::SOURCES.len() - 1); // 绑定变量 src
        let referer = wp_engine_wallpaper::provider::websrc::SOURCES[src].referer; // 绑定变量 referer
        let dir = self.web_save_dir_for(src); // 绑定变量 dir
        let _ = std::fs::create_dir_all(&dir); // 绑定变量 _
        let dest = dir.join(name); // 绑定变量 dest
        self.status = format!("正在下载动态壁纸…（{}）", dest.display()); // 赋值 self.status
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        self.web_video_jobs.push((rx, after)); // 执行语句
        std::thread::spawn(move || { // 字段/参数 std
            crate::report_api::thread_state("web-video", "下载动态壁纸", true); // 字段/参数 crate
            let r = wp_engine_wallpaper::provider::websrc::download_to(&url, &dest, referer) // 绑定变量 r
                .map(|_| dest.clone()); // 映射转换值
            let _ = tx.send(r); // 绑定变量 _
            crate::report_api::thread_state("web-video", "下载动态壁纸", false); // 字段/参数 crate
        }); // 结束代码块
    } // 结束代码块

    /// 是否有动态壁纸（mp4）正在下载。
    fn web_video_active(&self) -> bool { // 定义函数 web_video_active
        !self.web_video_jobs.is_empty() // 执行语句
    } // 结束代码块

    /// 当前要展示的条目：收藏视图（可按关键词过滤）或当前站点列表。
    fn web_view_items(&self) -> Vec<wp_engine_wallpaper::provider::websrc::Item> { // 定义函数 web_view_items
        if self.web_only_fav { // 条件判断
            let kw = if self.web_search_active { // 绑定变量 kw
                self.web_query.trim().to_lowercase() // 执行语句
            } else { // 否则分支
                String::new() // 执行语句
            }; // 结束代码块
            let dynamic = self.web_dynamic; // 绑定变量 dynamic
            let res = self.web_resolution; // 绑定变量 res
            self.cfg // 执行语句
                .web_favorites // 调用方法 web_favorites
                .iter() // 调用方法 iter
                .filter(|f| kw.is_empty() || f.title.to_lowercase().contains(&kw)) // 按条件过滤
                .map(|f| { // 映射转换值
                    let src = wp_engine_wallpaper::provider::websrc::source_index_by_key(&f.key); // 绑定变量 src
                    let is_video = f.is_video // 绑定变量 is_video
                        || wp_engine_wallpaper::provider::websrc::SOURCES // 执行语句
                            [src.min(wp_engine_wallpaper::provider::websrc::SOURCES.len() - 1)] // 执行语句
                        .video; // 调用方法 video
                    wp_engine_wallpaper::provider::websrc::Item { // 字段/参数 wp_engine_wallpaper
                        id: f.id, // 字段/参数 id
                        title: f.title.clone(), // 字段/参数 title
                        thumb: f.thumb.clone(), // 字段/参数 thumb
                        page: f.page.clone(), // 字段/参数 page
                        src, // 传入或列举 src
                        full_url: f.full_url.clone(), // 字段/参数 full_url
                        full_url_1080: f.full_url_1080.clone(), // 字段/参数 full_url_1080
                        video_url: f.video_url.clone(), // 字段/参数 video_url
                        video_url_4k: f.video_url_4k.clone(), // 字段/参数 video_url_4k
                        is_video, // 传入或列举 is_video
                        resolution: f.resolution, // 字段/参数 resolution
                    } // 结束代码块
                }) // 结束代码块
                .filter(|it| it.is_video == dynamic && it.resolution.matches(res)) // 按条件过滤
                .collect() // 收集为集合
        } else { // 否则分支
            self.web_items.clone() // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 该条目是否已收藏。
    fn web_is_fav(&self, it: &wp_engine_wallpaper::provider::websrc::Item) -> bool { // 定义函数 web_is_fav
        let key = wp_engine_wallpaper::provider::websrc::SOURCES[it // 绑定变量 key
            .src // 调用方法 src
            .min(wp_engine_wallpaper::provider::websrc::SOURCES.len() - 1)] // 调用方法 min
        .key; // 调用方法 key
        self.cfg // 执行语句
            .web_favorites // 调用方法 web_favorites
            .iter() // 调用方法 iter
            .any(|f| f.key == key && f.id == it.id) // 调用方法 any
    } // 结束代码块

    /// 切换收藏并持久化。
    fn web_toggle_fav(&mut self, it: &wp_engine_wallpaper::provider::websrc::Item) { // 定义函数 web_toggle_fav
        let key = wp_engine_wallpaper::provider::websrc::SOURCES[it // 绑定变量 key
            .src // 调用方法 src
            .min(wp_engine_wallpaper::provider::websrc::SOURCES.len() - 1)] // 调用方法 min
        .key; // 调用方法 key
        if let Some(pos) = self // 模式匹配条件分支
            .cfg // 调用方法 cfg
            .web_favorites // 调用方法 web_favorites
            .iter() // 调用方法 iter
            .position(|f| f.key == key && f.id == it.id) // 调用方法 position
        { // 开始代码块
            self.cfg.web_favorites.remove(pos); // 执行语句
            self.status = format!("已取消收藏：{}", ellipsis(&it.title, 24)); // 赋值 self.status
        } else { // 否则分支
            self.cfg // 执行语句
                .web_favorites // 调用方法 web_favorites
                .push(wp_domain::config::FavItem { // 追加元素
                    key: key.to_string(), // 字段/参数 key
                    id: it.id, // 字段/参数 id
                    title: it.title.clone(), // 字段/参数 title
                    thumb: it.thumb.clone(), // 字段/参数 thumb
                    page: it.page.clone(), // 字段/参数 page
                    full_url: it.full_url.clone(), // 字段/参数 full_url
                    full_url_1080: it.full_url_1080.clone(), // 字段/参数 full_url_1080
                    video_url: it.video_url.clone(), // 字段/参数 video_url
                    video_url_4k: it.video_url_4k.clone(), // 字段/参数 video_url_4k
                    is_video: it.is_video, // 字段/参数 is_video
                    resolution: it.resolution, // 字段/参数 resolution
                }); // 结束代码块
            self.status = format!( // 赋值 self.status
                "已收藏（共 {} 条）：{}", // 执行语句
                self.cfg.web_favorites.len(), // 执行语句
                ellipsis(&it.title, 24) // 调用 ellipsis
            ); // 执行语句
        } // 结束代码块
        self.cfg.save(); // 执行语句
    } // 结束代码块

    /// 打开预览：优先用已下载原图的纹理，否则请求原图。
    fn web_open_preview(&mut self, _ctx: &egui::Context, uid: u64) { // 定义函数 web_open_preview
        self.web_preview_id = Some(uid); // 赋值 self.web_preview_id
        self.web_preview_tex = None; // 赋值 self.web_preview_tex
        self.web_preview_want = None; // 赋值 self.web_preview_want
        if let Some(Some(f)) = self.web_full.get(&uid).cloned() { // 模式匹配条件分支
            // 大图解码放后台，UI 只负责在结果就绪后上传纹理。
            self.web_preview_want = Some(f.path.clone()); // 赋值 self.web_preview_want
            self.previewer.request(&f.path, 1600); // 执行语句
        } else { // 否则分支
            self.web_prepare(uid); // 调用 web_prepare
        } // 结束代码块
    } // 结束代码块

    /// 在当前列表 / 收藏内切换上一张 / 下一张预览。
    fn web_step(&mut self, ctx: &egui::Context, delta: i32) { // 定义函数 web_step
        let items = self.web_view_items(); // 绑定变量 items
        let Some(uid) = self.web_preview_id else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let Some(pos) = items.iter().position(|i| i.uid() == uid) else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let np = pos as i32 + delta; // 绑定变量 np
        if np < 0 || np >= items.len() as i32 { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let next = items[np as usize].uid(); // 绑定变量 next
        self.web_open_preview(ctx, next); // 调用 web_open_preview
    } // 结束代码块

    /// 清空缩略图磁盘缓存。
    fn web_clear_cache(&mut self) { // 定义函数 web_clear_cache
        let dir = self.web_thumb.cache_dir().to_path_buf(); // 绑定变量 dir
        let mut n = 0usize; // 声明可变变量 n
        if let Ok(rd) = std::fs::read_dir(&dir) { // 模式匹配条件分支
            for e in rd.flatten() { // 遍历循环
                if std::fs::remove_file(e.path()).is_ok() { // 条件判断
                    n += 1; // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        self.web_thumb.reset(); // 执行语句
        self.web_thumbs.clear(); // 执行语句
        self.web_thumb_order.clear(); // 执行语句
        self.status = format!("已清理缩略图缓存（{n} 个文件）"); // 赋值 self.status
    } // 结束代码块

    /// 持久化网上壁纸库的浏览状态。
    fn web_persist(&mut self) { // 定义函数 web_persist
        self.cfg.web_dynamic = self.web_dynamic; // 赋值 self.cfg.web_dynamic
        self.cfg.web_resolution = self.web_resolution; // 赋值 self.cfg.web_resolution
        self.cfg.web_category = self.web_category; // 赋值 self.cfg.web_category
        self.cfg.web_query = self.web_query.clone(); // 赋值 self.cfg.web_query
        self.cfg.web_search_active = self.web_search_active; // 赋值 self.cfg.web_search_a...
        self.cfg.web_only_fav = self.web_only_fav; // 赋值 self.cfg.web_only_fav
        self.cfg.save(); // 执行语句
    } // 结束代码块

    /// 网上壁纸库缩略图纹理上限（滚动出屏的会被逐出并允许重新拉取）。
    fn enforce_web_tex_cap(&mut self) { // 定义函数 enforce_web_tex_cap
        // 函数 enforce_web_tex_cap
        const WEB_CAP: usize = 100; // 常量 WEB_CAP
        if self.web_thumb_order.len() <= WEB_CAP { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let extra = self.web_thumb_order.len() - WEB_CAP; // 变量 extra
        let evicted: Vec<String> = self.web_thumb_order.drain(0..extra).collect(); // 变量 evicted
        for k in evicted { // 遍历循环
            // 循环
            self.web_thumbs.remove(&k); // 语句
            self.web_thumb.forget(&k); // 语句
        } // 块结束
    } // 块结束

    fn start_sense_camera(&mut self) { // 定义函数 start_sense_camera
        self.sense_cam = None; // 赋值 self.sense_cam
        self.sense_cam_live = false; // 赋值 self.sense_cam_live
        self.sense_latest = None; // 赋值 self.sense_latest
        self.sense_preview_tex = None; // 赋值 self.sense_preview_tex
        self.sense_cam_error = None; // 赋值 self.sense_cam_error
        self.sense_cam_key = self.cfg.sense.camera_id.clone(); // 赋值 self.sense_cam_key
        self.sense_cam_status = "正在加载人脸模型并打开摄像头…".to_string(); // 赋值 self.sense_cam_status
        match crate::sense_api::camera::CameraWorker::start( // 模式匹配分支
            &self.cfg.sense, // 执行语句
            self.sense_gallery.clone(), // 执行语句
        ) { // 执行语句
            Ok(cam) => { // 返回成功结果
                self.push_sense_event("摄像头后台线程已启动".to_string()); // 调用 push_sense_event
                self.sense_cam = Some(cam); // 赋值 self.sense_cam
                self.sense_cam_retry_at = Instant::now(); // 赋值 self.sense_cam_retry_at
            } // 结束代码块
            Err(e) => { // 返回错误结果
                self.sense_cam_error = Some(e.clone()); // 赋值 self.sense_cam_error
                self.sense_cam_status = e.clone(); // 赋值 self.sense_cam_status
                self.sense_cam_retry_at = Instant::now() + Duration::from_secs(8); // 赋值 self.sense_cam_retry_at
                self.push_sense_event(format!("摄像头不可用：{e}")); // 调用 push_sense_event
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 智能感知总开关：打开时恢复摄像头与依赖准备；关闭时停止全部后台任务。
    fn set_sense_enabled(&mut self, ctx: &egui::Context, enabled: bool) { // 定义函数 set_sense_enabled
        if self.cfg.sense.enable == enabled { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.cfg.sense.enable = enabled; // 赋值 self.cfg.sense.enable
        self.cfg.save(); // 执行语句
        if enabled { // 条件判断
            self.sense_cam_error = None; // 赋值 self.sense_cam_error
            self.sense_cam_status = "正在加载人脸模型并打开摄像头…".to_string(); // 赋值 self.sense_cam_status
            self.sense_cam_retry_at = Instant::now(); // 赋值 self.sense_cam_retry_at
            self.sense_next_verify = Instant::now() + self.sense_verify_interval(); // 赋值 self.sense_next_verify
            self.sense_last_verify = None; // 赋值 self.sense_last_verify
            self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
            self.push_sense_event("智能感知总开关已开启".to_string()); // 调用 push_sense_event
            self.status = "智能感知已开启：摄像头与人脸识别开始工作".to_string(); // 赋值 self.status
            self.bootstrap_sense_dependencies(); // 调用 bootstrap_sense_dependencies
            self.ensure_sense_camera(); // 调用 ensure_sense_camera
        } else { // 否则分支
            if self.sense_lock_ui { // 条件判断
                self.leave_sense_lock_ui(ctx); // 调用 leave_sense_lock_ui
            } // 结束代码块
            self.stop_sense_background(); // 调用 stop_sense_background
            self.push_sense_event("智能感知总开关已关闭，后台任务已清理".to_string()); // 调用 push_sense_event
            self.status = "智能感知已关闭：摄像头、模型下载与壁纸虚化均已停止".to_string(); // 赋值 self.status
        } // 结束代码块
        ctx.request_repaint(); // 执行语句
    } // 结束代码块

    /// 停止智能感知相关的全部后台工作：摄像头线程、模型 / 运行库下载、
    /// 待录入状态、状态机与壁纸虚化任务。
    fn stop_sense_background(&mut self) { // 定义函数 stop_sense_background
        self.stop_sense_camera(); // 调用 stop_sense_camera
        self.sense_enroll = None; // 赋值 self.sense_enroll
        self.sense_pending_enroll = None; // 赋值 self.sense_pending_en...
        self.sense_model_queue.clear(); // 执行语句
        self.sense_model_retry_at.clear(); // 执行语句
        self.sense_model_downloaded = 0; // 赋值 self.sense_model_down...
        self.sense_model_total = 0; // 赋值 self.sense_model_total
        if let Some((_, _, cancel)) = self.sense_model_rx.take() { // 模式匹配条件分支
            cancel.store(true, std::sync::atomic::Ordering::SeqCst); // 执行语句
        } // 结束代码块
        if let Some(cancel) = self.sense_runtime_cancel.take() { // 模式匹配条件分支
            cancel.store(true, std::sync::atomic::Ordering::SeqCst); // 执行语句
        } // 结束代码块
        self.sense_runtime_rx = None; // 赋值 self.sense_runtime_rx
        self.sense_runtime_retry_at = None; // 赋值 self.sense_runtime_re...
        self.sense_runtime_error = None; // 赋值 self.sense_runtime_error
        self.sense = crate::sense_api::SenseEngine::default(); // 赋值 self.sense
        self.sense_last_verify = None; // 赋值 self.sense_last_verify
        self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
        self.sense_next_verify = Instant::now(); // 赋值 self.sense_next_verify
        self.sense_pending_tray_hide = false; // 赋值 self.sense_pending_tr...
        self.sense_pending_minimize = false; // 赋值 self.sense_pending_mi...
        if self.sense_blur_rx.is_none() && self.sense_blurred { // 条件判断
            self.set_sense_blur(false); // 调用 set_sense_blur
        } // 结束代码块
    } // 结束代码块

    fn stop_sense_camera(&mut self) { // 定义函数 stop_sense_camera
        self.sense_cam = None; // 赋值 self.sense_cam
        self.sense_cam_live = false; // 赋值 self.sense_cam_live
        self.sense_latest = None; // 赋值 self.sense_latest
        self.sense_preview_tex = None; // 赋值 self.sense_preview_tex
        self.sense_cam_status = "摄像头已停止".to_string(); // 赋值 self.sense_cam_status
    } // 结束代码块

    /// 退出前彻底关闭智能感知：停止摄像头线程、取消锁屏 UI、还原被虚化的壁纸。
    ///
    /// `std::process::exit` 不会执行字段析构，所以必须在这里显式收尾；
    /// 否则摄像头可能一直占用到进程真正结束，壁纸也可能停在虚化版本。
    fn shutdown_sense(&mut self) { // 定义函数 shutdown_sense
        self.quit_prompt = false; // 赋值 self.quit_prompt
        self.sense_pending_tray_hide = false; // 赋值 self.sense_pending_tr...
        self.sense_pending_minimize = false; // 赋值 self.sense_pending_mi...
        self.sense_lock_ui = false; // 赋值 self.sense_lock_ui
        self.stop_sense_background(); // 调用 stop_sense_background
        // 先等在途的虚化 / 还原任务落地，再做最终还原，避免后台线程
        // 在退出瞬间又把壁纸改成模糊版。
        if let Some(rx) = self.sense_blur_rx.take() { // 模式匹配条件分支
            let _ = rx.recv_timeout(Duration::from_secs(3)); // 绑定变量 _
        } // 结束代码块
        if self.sense_blurred { // 条件判断
            if let Some(orig) = self.sense_blur_restore.take() { // 模式匹配条件分支
                let rx = crate::sense_api::blur::restore_async(orig); // 绑定变量 rx
                let _ = rx.recv_timeout(Duration::from_secs(2)); // 绑定变量 _
            } // 结束代码块
            self.sense_blurred = false; // 赋值 self.sense_blurred
        } // 结束代码块
    } // 结束代码块

    /// 两套模型都就绪后重启采集线程，一次性预加载 128 / 512，
    /// 避免下一次定时验证或录入才加载导致短暂停帧。
    fn restart_sense_camera_after_model(&mut self) { // 定义函数 restart_sense_camera_after_model
        if self.cfg.sense.enable // 条件判断
            && self.sense_cam.is_some() // 执行语句
            && self.sense_enroll.is_none() // 执行语句
            && wp_domain::domain::sense::model::ready_all() // 执行语句
        { // 开始代码块
            self.start_sense_camera(); // 调用 start_sense_camera
        } // 结束代码块
    } // 结束代码块

    /// 当前是否真的需要 128 / 512 维特征模型：已录入过人脸，或正在首次录入。
    /// 只做在场检测（没有档案）时用内嵌的 YuNet 即可。
    fn sense_needs_models(&self) -> bool { // 定义函数 sense_needs_models
        if self.sense_enroll.is_some() || self.sense_pending_enroll.is_some() { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        self.sense_gallery // 执行语句
            .read() // 调用方法 read
            .map(|gallery| !gallery.faces.is_empty()) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
    } // 结束代码块

    /// 启动后自动补齐双模型与 GPU 运行库；已经缓存的依赖不会重复下载。
    fn bootstrap_sense_dependencies(&mut self) { // 定义函数 bootstrap_sense_dependencies
        if !self.cfg.sense.enable || !self.sense_needs_models() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        for kind in FaceModelKind::ALL.into_iter().rev() { // 遍历循环
            if !wp_domain::domain::sense::model::ready(kind) { // 条件判断
                self.sense_model_queue.push_back(kind); // 执行语句
            } // 结束代码块
        } // 结束代码块
        self.pump_sense_model_downloads(); // 调用 pump_sense_model_downloads
        self.start_sense_runtime_prefetch(false); // 调用 start_sense_runtime_prefetch
    } // 结束代码块

    /// 手动下载入口：绕过 10 分钟等待并排到队首。
    fn request_sense_model_download(&mut self, kind: FaceModelKind) { // 定义函数 request_sense_model_download
        if wp_domain::domain::sense::model::ready(kind) { // 条件判断
            self.sense_model_errors.remove(&kind); // 执行语句
            self.sense_model_retry_at.remove(&kind); // 执行语句
            self.status = format!("{} 已就绪", kind.label()); // 赋值 self.status
            return; // 返回结果
        } // 结束代码块
        self.sense_model_retry_at.remove(&kind); // 执行语句
        self.sense_model_errors.remove(&kind); // 执行语句
        if self // 条件判断
            .sense_model_rx // 调用方法 sense_model_rx
            .as_ref() // 调用方法 as_ref
            .map(|(active, _, _)| *active == kind) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
        { // 开始代码块
            return; // 返回结果
        } // 结束代码块
        self.sense_model_queue.retain(|queued| *queued != kind); // 执行语句
        self.sense_model_queue.push_front(kind); // 执行语句
        self.pump_sense_model_downloads(); // 调用 pump_sense_model_downloads
    } // 结束代码块

    fn request_all_sense_dependencies(&mut self) { // 定义函数 request_all_sense_dependencies
        for kind in FaceModelKind::ALL { // 遍历循环
            if !wp_domain::domain::sense::model::ready(kind) { // 条件判断
                self.sense_model_retry_at.remove(&kind); // 执行语句
                self.sense_model_errors.remove(&kind); // 执行语句
                self.sense_model_queue.retain(|queued| *queued != kind); // 执行语句
                self.sense_model_queue.push_front(kind); // 执行语句
            } // 结束代码块
        } // 结束代码块
        self.pump_sense_model_downloads(); // 调用 pump_sense_model_downloads
        self.sense_runtime_retry_at = None; // 赋值 self.sense_runtime_re...
        self.sense_runtime_error = None; // 赋值 self.sense_runtime_error
        self.start_sense_runtime_prefetch(true); // 调用 start_sense_runtime_prefetch
    } // 结束代码块

    fn pump_sense_model_downloads(&mut self) { // 定义函数 pump_sense_model_downloads
        if self.sense_model_rx.is_some() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        while let Some(kind) = self.sense_model_queue.pop_front() { // 模式匹配循环
            if wp_domain::domain::sense::model::ready(kind) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            self.sense_model_error = None; // 赋值 self.sense_model_error
            self.sense_model_downloaded = 0; // 赋值 self.sense_model_down...
            self.sense_model_total = kind.size(); // 赋值 self.sense_model_total
            let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false)); // 绑定变量 cancel
            self.sense_model_rx = Some(( // 赋值 self.sense_model_rx
                kind, // 传入或列举 kind
                wp_domain::domain::sense::model::start_download(kind, cancel.clone()), // 字段/参数 wp_domain
                cancel, // 传入或列举 cancel
            )); // 执行语句
            self.push_sense_event(format!( // 调用 push_sense_event
                "开始下载 {}（约 {:.0} MB）：自动测速并选择最快渠道", // 执行语句
                kind.label(), // 执行语句
                kind.approx_mb() // 执行语句
            )); // 执行语句
            self.status = format!("正在测速并下载 {}…", kind.label()); // 赋值 self.status
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块

    fn retry_sense_dependencies(&mut self, now: Instant) { // 定义函数 retry_sense_dependencies
        // 关闭智能感知或还没有任何人脸档案时，不自动下载近 300 MB 的模型；
        // 首次录入会在 begin_face_enroll 里按需触发。
        if !self.cfg.sense.enable || !self.sense_needs_models() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if self.sense_model_rx.is_none() { // 条件判断
            for kind in FaceModelKind::ALL.into_iter().rev() { // 遍历循环
                if wp_domain::domain::sense::model::ready(kind) // 条件判断
                    || self.sense_model_queue.contains(&kind) // 执行语句
                    || self // 执行语句
                        .sense_model_retry_at // 调用方法 sense_model_retry_at
                        .get(&kind) // 调用方法 get
                        .is_some_and(|at| *at > now) // 调用方法 is_some_and
                { // 开始代码块
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                self.sense_model_queue.push_back(kind); // 执行语句
            } // 结束代码块
            self.pump_sense_model_downloads(); // 调用 pump_sense_model_downloads
        } // 结束代码块
        if !self.sense_runtime_ready // 条件判断
            && self.sense_runtime_rx.is_none() // 执行语句
            && self // 执行语句
                .sense_runtime_retry_at // 调用方法 sense_runtime_retry_at
                .map(|at| now >= at) // 映射转换值
                .unwrap_or(true) // 调用方法 unwrap_or
        { // 开始代码块
            self.start_sense_runtime_prefetch(false); // 调用 start_sense_runtime_prefetch
        } // 结束代码块
    } // 结束代码块

    fn start_sense_runtime_prefetch(&mut self, manual: bool) { // 定义函数 start_sense_runtime_prefetch
        if self.sense_runtime_ready || self.sense_runtime_rx.is_some() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if !manual // 条件判断
            && self // 执行语句
                .sense_runtime_retry_at // 调用方法 sense_runtime_retry_at
                .is_some_and(|at| Instant::now() < at) // 调用方法 is_some_and
        { // 开始代码块
            return; // 返回结果
        } // 结束代码块
        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
        self.sense_runtime_rx = Some(rx); // 赋值 self.sense_runtime_rx
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false)); // 绑定变量 cancel
        self.sense_runtime_cancel = Some(cancel.clone()); // 赋值 self.sense_runtime_ca...
        self.sense_runtime_error = None; // 赋值 self.sense_runtime_error
        self.push_sense_event( // 调用 push_sense_event
            "正在后台准备人脸推理运行库（Windows 优先 DirectML GPU，缺失时自动回退 CPU）" // 执行语句
                .to_string(), // 类型/字符串转换
        ); // 执行语句
        std::thread::spawn(move || { // 字段/参数 std
            let _ = tx.send(if manual { // 绑定变量 _
                crate::sense_api::prefetch_runtime_manual(cancel) // 字段/参数 crate
            } else { // 否则分支
                crate::sense_api::prefetch_runtime(cancel) // 字段/参数 crate
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    fn poll_sense_runtime(&mut self, now: Instant) { // 定义函数 poll_sense_runtime
        let result = self // 绑定变量 result
            .sense_runtime_rx // 调用方法 sense_runtime_rx
            .as_ref() // 调用方法 as_ref
            .and_then(|rx| match rx.try_recv() { // 映射转换值
                Ok(result) => Some(result), // 返回成功结果
                Err(std::sync::mpsc::TryRecvError::Empty) => None, // 返回错误结果
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    Some(Err("运行库下载线程意外结束".to_string())) // 构造有值选项
                } // 结束代码块
            }); // 结束代码块
        let Some(result) = result else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        self.sense_runtime_rx = None; // 赋值 self.sense_runtime_rx
        self.sense_runtime_cancel = None; // 赋值 self.sense_runtime_ca...
        match result { // 模式匹配分支
            Ok(path) => { // 返回成功结果
                self.sense_runtime_ready = true; // 赋值 self.sense_runtime_ready
                self.sense_runtime_error = None; // 赋值 self.sense_runtime_error
                self.sense_runtime_retry_at = None; // 赋值 self.sense_runtime_re...
                self.push_sense_event(format!("人脸推理运行库已就绪：{path}")); // 调用 push_sense_event
            } // 结束代码块
            Err(error) => { // 返回错误结果
                self.sense_runtime_error = Some(error.clone()); // 赋值 self.sense_runtime_error
                self.sense_runtime_retry_at = Some(now + SENSE_DEP_RETRY); // 赋值 self.sense_runtime_re...
                self.push_sense_event(format!("推理运行库下载失败：{error}；10 分钟后自动重试")); // 调用 push_sense_event
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 选择界面展示与阈值调节的主模型。识别本身始终同时使用 128 / 512，
    /// 因此切换不再需要重新录入，也不重启摄像头。
    fn switch_sense_model(&mut self, kind: FaceModelKind) { // 定义函数 switch_sense_model
        if self.cfg.sense.face_model == kind { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.cfg.sense.face_model = kind; // 赋值 self.cfg.sense.face_m...
        self.cfg.save(); // 执行语句
        self.sense_model_total = kind.size(); // 赋值 self.sense_model_total
        self.sync_face_config(); // 调用 sync_face_config
        let message = format!( // 绑定变量 message
            "已选择 {} 作为阈值调节主模型；128 / 512 仍同时参与识别，无需重新录入", // 执行语句
            kind.label() // 执行语句
        ); // 执行语句
        self.push_sense_event(message.clone()); // 调用 push_sense_event
        self.status = message; // 赋值 self.status
    } // 结束代码块

    fn poll_sense_model(&mut self, now: Instant) { // 定义函数 poll_sense_model
        let mut msgs = Vec::new(); // 声明可变变量 msgs
        let active = self.sense_model_rx.as_ref().map(|(kind, _, _)| *kind); // 绑定变量 active
        if let Some((_, rx, _)) = self.sense_model_rx.as_ref() { // 模式匹配条件分支
            loop { // 持续循环
                match rx.try_recv() { // 模式匹配分支
                    Ok(msg) => msgs.push(msg), // 返回成功结果
                    Err(std::sync::mpsc::TryRecvError::Empty) => break, // 返回错误结果
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                        msgs.push(wp_domain::domain::sense::model::DownloadMsg::Failed( // 执行语句
                            "下载线程意外结束".to_string(), // 执行语句
                        )); // 执行语句
                        break; // 跳出循环
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        for msg in msgs { // 遍历循环
            match msg { // 模式匹配分支
                wp_domain::domain::sense::model::DownloadMsg::Progress { done, total } => { // 匹配分支处理
                    self.sense_model_downloaded = done; // 赋值 self.sense_model_down...
                    self.sense_model_total = total.max(1); // 赋值 self.sense_model_total
                    let label = active.map(|kind| kind.label()).unwrap_or("人脸识别模型"); // 绑定变量 label
                    self.status = format!( // 赋值 self.status
                        "正在下载{label}：{:.1}/{:.1} MB", // 执行语句
                        done as f64 / 1_048_576.0, // 执行语句
                        total as f64 / 1_048_576.0 // 执行语句
                    ); // 执行语句
                } // 结束代码块
                wp_domain::domain::sense::model::DownloadMsg::Done(path) => { // 匹配分支处理
                    let Some(kind) = active.or_else(|| { // 绑定变量 Some
                        FaceModelKind::ALL // 执行语句
                            .into_iter() // 调用方法 into_iter
                            .find(|kind| wp_domain::domain::sense::model::ready(*kind)) // 调用方法 find
                    }) else { // 执行语句
                        self.sense_model_rx = None; // 赋值 self.sense_model_rx
                        continue; // 跳过本轮继续循环
                    }; // 结束代码块
                    self.sense_model_rx = None; // 赋值 self.sense_model_rx
                    self.sense_model_error = None; // 赋值 self.sense_model_error
                    self.sense_model_errors.remove(&kind); // 执行语句
                    self.sense_model_retry_at.remove(&kind); // 执行语句
                    self.sense_model_downloaded = kind.size(); // 赋值 self.sense_model_down...
                    self.push_sense_event(format!("{} 已就绪：{}", kind.label(), path.display())); // 调用 push_sense_event
                    self.status = if wp_domain::domain::sense::model::ready_all() { // 赋值 self.status
                        "128 维与 512 维模型均已就绪".to_string() // 执行语句
                    } else { // 否则分支
                        format!("{} 已就绪，继续准备另一套模型", kind.label()) // 格式化字符串
                    }; // 结束代码块
                    self.pump_sense_model_downloads(); // 调用 pump_sense_model_downloads
                    self.restart_sense_camera_after_model(); // 调用 restart_sense_camera_after_model
                    self.resume_pending_face_enroll(); // 调用 resume_pending_face_enroll
                    if !self // 条件判断
                        .sense_gallery // 调用方法 sense_gallery
                        .read() // 调用方法 read
                        .map(|g| !g.has_model(kind)) // 映射转换值
                        .unwrap_or(true) // 调用方法 unwrap_or
                    { // 开始代码块
                        self.sense_next_verify = now + Duration::from_secs(2); // 赋值 self.sense_next_verify
                    } // 结束代码块
                } // 结束代码块
                wp_domain::domain::sense::model::DownloadMsg::Failed(error) => { // 匹配分支处理
                    let kind = active.unwrap_or(self.cfg.sense.face_model); // 绑定变量 kind
                    self.sense_model_rx = None; // 赋值 self.sense_model_rx
                    self.sense_model_error = Some(error.clone()); // 赋值 self.sense_model_error
                    self.sense_model_errors.insert(kind, error.clone()); // 执行语句
                    self.sense_model_retry_at // 执行语句
                        .insert(kind, now + SENSE_DEP_RETRY); // 插入键值元素
                    self.push_sense_event(format!( // 调用 push_sense_event
                        "{} 下载失败：{error}；10 分钟后自动重试", // 执行语句
                        kind.label() // 执行语句
                    )); // 执行语句
                    self.status = format!( // 赋值 self.status
                        "{} 下载失败，10 分钟后自动重试；也可手动重新下载", // 执行语句
                        kind.label() // 执行语句
                    ); // 执行语句
                    if self.sense_pending_enroll.is_some() { // 条件判断
                        if let Some(enroll) = self.sense_enroll.as_mut() { // 模式匹配条件分支
                            enroll.hint = format!("模型下载失败：{error}；可取消后稍后重试"); // 赋值 enroll.hint
                        } // 结束代码块
                    } // 结束代码块
                    self.pump_sense_model_downloads(); // 调用 pump_sense_model_downloads
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn begin_face_enroll(&mut self, name: String) { // 定义函数 begin_face_enroll
        let name = name.trim().to_string(); // 绑定变量 name
        if name.is_empty() { // 条件判断
            self.status = "请先填写姓名".to_string(); // 赋值 self.status
            return; // 返回结果
        } // 结束代码块
        if self.sense_enroll.is_some() { // 条件判断
            self.status = "已有录入任务，请等待完成或先取消".to_string(); // 赋值 self.status
            return; // 返回结果
        } // 结束代码块
        let missing = wp_domain::domain::sense::model::missing(); // 绑定变量 missing
        if !missing.is_empty() { // 条件判断
            if self.sense_cam.is_none() { // 条件判断
                self.start_sense_camera(); // 调用 start_sense_camera
            } // 结束代码块
            self.sense_pending_enroll = Some(name.clone()); // 赋值 self.sense_pending_en...
            self.sense_enroll = Some(SenseEnrollUi { // 赋值 self.sense_enroll
                name: name.clone(), // 字段/参数 name
                samples: 0, // 字段/参数 samples
                needed: crate::sense_api::camera::ENROLL_POSES.len(), // 字段/参数 needed
                pose: crate::sense_api::face::FacePose::Front, // 字段/参数 pose
                hint: "正在准备 128 维与 512 维模型；画面可用于提前对准，完成后自动开始" // 字段/参数 hint
                    .to_string(), // 类型/字符串转换
            }); // 结束代码块
            for kind in missing { // 遍历循环
                self.request_sense_model_download(kind); // 调用 request_sense_model_download
            } // 结束代码块
            self.status = format!( // 赋值 self.status
                "首次录入需先准备 128 维与 512 维模型（共约 {:.0} MB）；下载完成后会自动开始", // 执行语句
                FaceModelKind::ALL // 执行语句
                    .iter() // 调用方法 iter
                    .map(|kind| kind.approx_mb()) // 映射转换值
                    .sum::<f64>() // 调用方法 sum
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块
        if self.sense_cam.is_none() { // 条件判断
            self.start_sense_camera(); // 调用 start_sense_camera
        } // 结束代码块
        let sent = self // 绑定变量 sent
            .sense_cam // 调用方法 sense_cam
            .as_ref() // 调用方法 as_ref
            .map(|cam| cam.begin_enroll(name.clone())) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        if sent { // 条件判断
            self.sense_enroll = Some(SenseEnrollUi { // 赋值 self.sense_enroll
                name: name.clone(), // 字段/参数 name
                samples: 0, // 字段/参数 samples
                needed: crate::sense_api::camera::ENROLL_POSES.len(), // 字段/参数 needed
                pose: crate::sense_api::face::FacePose::Front, // 字段/参数 pose
                hint: crate::sense_api::face::FacePose::Front // 字段/参数 hint
                    .instruction() // 调用方法 instruction
                    .to_string(), // 类型/字符串转换
            }); // 结束代码块
            self.status = format!("正在录入「{name}」：请按提示依次完成正面、左右侧脸、抬头和低头"); // 赋值 self.status
        } else { // 否则分支
            self.status = "摄像头尚未就绪，请等待模型加载完成后再点「开始录入」".to_string(); // 赋值 self.status
        } // 结束代码块
    } // 结束代码块

    fn resume_pending_face_enroll(&mut self) { // 定义函数 resume_pending_face_enroll
        if !wp_domain::domain::sense::model::ready_all() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let Some(name) = self.sense_pending_enroll.take() else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        self.sense_enroll = None; // 赋值 self.sense_enroll
        self.begin_face_enroll(name); // 调用 begin_face_enroll
    } // 结束代码块

    fn import_sense_model(&mut self, kind: FaceModelKind) { // 定义函数 import_sense_model
        #[cfg(target_os = "android")] // 条件编译属性
        { // 开始代码块
            let _ = kind; // 绑定变量 _
            self.status = "Android 端请将模型放入应用私有目录后重试".to_string(); // 赋值 self.status
            return; // 返回结果
        } // 结束代码块
        #[cfg(not(target_os = "android"))] // 条件编译属性
        { // 开始代码块
            let Some(path) = rfd::FileDialog::new() // 绑定变量 Some
                .add_filter(format!("{} ONNX 模型", kind.label()), &["onnx"]) // 调用方法 add_filter
                .set_title(format!("选择 {}", kind.file_name())) // 调用方法 set_title
                .pick_file() // 调用方法 pick_file
            else { // 否则分支
                return; // 返回结果
            }; // 结束代码块
            match wp_domain::domain::sense::model::install_from(kind, &path) { // 模式匹配分支
                Ok(dst) => { // 返回成功结果
                    self.sense_model_error = None; // 赋值 self.sense_model_error
                    self.sense_model_errors.remove(&kind); // 执行语句
                    self.sense_model_retry_at.remove(&kind); // 执行语句
                    self.sense_model_downloaded = kind.size(); // 赋值 self.sense_model_down...
                    self.push_sense_event(format!("已导入离线人脸模型：{}", dst.display())); // 调用 push_sense_event
                    self.status = "离线人脸模型已安装".to_string(); // 赋值 self.status
                    self.restart_sense_camera_after_model(); // 调用 restart_sense_camera_after_model
                    self.resume_pending_face_enroll(); // 调用 resume_pending_face_enroll
                    if !self // 条件判断
                        .sense_gallery // 调用方法 sense_gallery
                        .read() // 调用方法 read
                        .map(|g| !g.has_model(kind)) // 映射转换值
                        .unwrap_or(true) // 调用方法 unwrap_or
                    { // 开始代码块
                        self.sense_next_verify = Instant::now() + Duration::from_secs(2); // 赋值 self.sense_next_verify
                    } // 结束代码块
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    self.sense_model_error = Some(error.clone()); // 赋值 self.sense_model_error
                    self.push_sense_event(format!("导入离线模型失败：{error}")); // 调用 push_sense_event
                    self.status = format!("导入离线模型失败：{error}"); // 赋值 self.status
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn sync_face_config(&mut self) { // 定义函数 sync_face_config
        let mut names = Vec::new(); // 声明可变变量 names
        if let Ok(gallery) = self.sense_gallery.read() { // 模式匹配条件分支
            for face in &gallery.faces { // 遍历循环
                if !names.contains(&face.name) { // 条件判断
                    names.push(face.name.clone()); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        self.cfg.sense.authorized_faces = names; // 赋值 self.cfg.sense.author...
    } // 结束代码块

    /// 组装感知页所需的只读快照。
    fn sense_view(&self) -> SenseView { // 定义函数 sense_view
        let now = Instant::now(); // 绑定变量 now
        let status = self.sense.status(now); // 绑定变量 status
        let camera_live = self.sense_cam_live; // 绑定变量 camera_live
        let camera = self // 绑定变量 camera
            .sense_cam // 调用方法 sense_cam
            .as_ref() // 调用方法 as_ref
            .map(|c| c.device.clone()) // 映射转换值
            .or_else(|| (!self.sense_cam_status.is_empty()).then(|| self.sense_cam_status.clone())); // 调用方法 or_else
        let camera_error = self.sense_cam_error.clone(); // 绑定变量 camera_error
        let camera_status = if !self.cfg.sense.enable { // 绑定变量 camera_status
            "智能感知总开关已关闭".to_string() // 执行语句
        } else if !self.sense_cam_status.is_empty() { // 否则若满足条件
            self.sense_cam_status.clone() // 执行语句
        } else if let Some(err) = camera_error.as_ref() { // 否则若满足条件
            err.clone() // 执行语句
        } else { // 否则分支
            "等待摄像头".to_string() // 执行语句
        }; // 结束代码块

        let latest = self.sense_latest.as_ref(); // 绑定变量 latest
        let preview_size = latest.map(|f| (f.width, f.height)).unwrap_or_default(); // 绑定变量 preview_size
        let preview_bbox = latest.and_then(|f| f.detection.as_ref().map(|d| d.bbox)); // 绑定变量 preview_bbox
        let face_count = latest // 绑定变量 face_count
            .and_then(|f| f.detection.as_ref().map(|d| d.face_count)) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let known_faces = latest // 绑定变量 known_faces
            .and_then(|f| f.detection.as_ref().map(|d| d.known_faces)) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let unknown_faces = latest // 绑定变量 unknown_faces
            .and_then(|f| f.detection.as_ref().map(|d| d.unknown_faces)) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let identity_scanned = latest // 绑定变量 identity_scanned
            .and_then(|f| f.detection.as_ref().map(|d| d.scanned)) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        let latency_ms = latest.map(|f| f.latency_ms).unwrap_or(0); // 绑定变量 latency_ms
        let fps = latest.map(|f| f.fps).unwrap_or(0.0); // 绑定变量 fps
        let model_kind = self.cfg.sense.face_model; // 绑定变量 model_kind
        let mut faces: Vec<crate::pages_api::FaceCardView> = Vec::new(); // 声明可变变量 faces
        let mut face_index: HashMap<String, usize> = HashMap::new(); // 声明可变变量 face_index
        if let Ok(gallery) = self.sense_gallery.read() { // 模式匹配条件分支
            for profile in &gallery.faces { // 遍历循环
                let thumbnail = profile.thumbnail.as_ref().map(|p| { // 绑定变量 thumbnail
                    crate::sense_api::face::FaceStore::face_dir().join(p) // 字段/参数 crate
                }); // 结束代码块
                let idx = *face_index.entry(profile.name.clone()).or_insert_with(|| { // 绑定变量 idx
                    faces.push(crate::pages_api::FaceCardView { // 执行语句
                        name: profile.name.clone(), // 字段/参数 name
                        samples: 0, // 字段/参数 samples
                        thumbnail: None, // 字段/参数 thumbnail
                        models: Vec::new(), // 字段/参数 models
                        current: false, // 字段/参数 current
                    }); // 结束代码块
                    faces.len() - 1 // 执行语句
                }); // 结束代码块
                let face = &mut faces[idx]; // 绑定变量 face
                face.samples += profile.embeddings.len(); // 执行语句
                if !face.models.contains(&profile.model) { // 条件判断
                    face.models.push(profile.model); // 执行语句
                } // 结束代码块
                if face.thumbnail.is_none() { // 条件判断
                    face.thumbnail = thumbnail; // 赋值 face.thumbnail
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        for face in &mut faces { // 遍历循环
            face.current = face // 赋值 face.current
                .models // 调用方法 models
                .iter() // 调用方法 iter
                .any(|kind| wp_domain::domain::sense::model::ready(*kind)); // 调用方法 any
        } // 结束代码块
        let enrolling = // 绑定变量 enrolling
            self.sense_enroll // 执行语句
                .as_ref() // 调用方法 as_ref
                .map(|e| crate::pages_api::EnrollView { // 映射转换值
                    name: e.name.clone(), // 字段/参数 name
                    samples: e.samples, // 字段/参数 samples
                    needed: e.needed, // 字段/参数 needed
                    pose: e.pose, // 字段/参数 pose
                    hint: e.hint.clone(), // 字段/参数 hint
                }); // 结束代码块
        let model_ready = FaceModelKind::ALL // 绑定变量 model_ready
            .iter() // 调用方法 iter
            .all(|kind| wp_domain::domain::sense::model::ready(*kind)); // 调用方法 all
        let compute_backend = latest // 绑定变量 compute_backend
            .map(|f| f.compute_backend.clone()) // 映射转换值
            .filter(|s| !s.is_empty()) // 按条件过滤
            .unwrap_or_else(|| { // 调用方法 unwrap_or_else
                if cfg!(windows) { // 条件判断
                    "打开摄像头后自动选择 DirectML GPU / CPU".to_string() // 执行语句
                } else { // 否则分支
                    "CPU".to_string() // 执行语句
                } // 结束代码块
            }); // 结束代码块
        let has_current_faces = faces.iter().any(|f| f.current); // 绑定变量 has_current_faces
        let active_model = self.sense_model_rx.as_ref().map(|(kind, _, _)| *kind); // 绑定变量 active_model
        let model_statuses = FaceModelKind::ALL // 绑定变量 model_statuses
            .into_iter() // 调用方法 into_iter
            .map(|kind| crate::pages_api::FaceModelStatusView { // 映射转换值
                kind, // 传入或列举 kind
                ready: wp_domain::domain::sense::model::ready(kind), // 字段/参数 ready
                downloading: active_model == Some(kind), // 字段/参数 downloading
                downloaded: if active_model == Some(kind) { // 字段/参数 downloaded
                    self.sense_model_downloaded // 执行语句
                } else { // 否则分支
                    0 // 执行语句
                }, // 结束代码块
                total: if active_model == Some(kind) { // 字段/参数 total
                    self.sense_model_total.max(1) // 执行语句
                } else { // 否则分支
                    kind.size() // 执行语句
                }, // 结束代码块
                error: self.sense_model_errors.get(&kind).cloned(), // 字段/参数 error
                retry_in: self // 字段/参数 retry_in
                    .sense_model_retry_at // 调用方法 sense_model_retry_at
                    .get(&kind) // 调用方法 get
                    .map(|at| at.saturating_duration_since(now)) // 映射转换值
                    .filter(|_| !wp_domain::domain::sense::model::ready(kind)), // 按条件过滤
            }) // 结束代码块
            .collect(); // 收集为集合
        let runtime_ready = // 绑定变量 runtime_ready
            self.sense_runtime_ready || crate::sense_api::runtime_present(); // 执行语句
        let next_verify_in = if camera_live && has_current_faces && model_ready { // 绑定变量 next_verify_in
            Some(self.sense_next_verify.saturating_duration_since(now)) // 构造有值选项
        } else { // 否则分支
            None // 空选项值
        }; // 结束代码块
        SenseView { // 构造或分支 SenseView
            status, // 传入或列举 status
            camera, // 传入或列举 camera
            camera_live, // 传入或列举 camera_live
            camera_status, // 传入或列举 camera_status
            camera_error, // 传入或列举 camera_error
            events: self.sense_events.clone(), // 字段/参数 events
            locked_today: self.sense_stats.locked, // 字段/参数 locked_today
            unlock_hints_today: self.sense_stats.unlock_hints, // 字段/参数 unlock_hints_today
            strangers_today: self.sense_stats.strangers, // 字段/参数 strangers_today
            away_today: self.sense_stats.away_events, // 字段/参数 away_today
            can_lock: cfg!(windows), // 字段/参数 can_lock
            preview_tex: self.sense_preview_tex.clone(), // 字段/参数 preview_tex
            preview_size, // 传入或列举 preview_size
            preview_bbox, // 传入或列举 preview_bbox
            face_count, // 传入或列举 face_count
            known_faces, // 传入或列举 known_faces
            unknown_faces, // 传入或列举 unknown_faces
            identity_scanned, // 传入或列举 identity_scanned
            latency_ms, // 传入或列举 latency_ms
            fps, // 传入或列举 fps
            faces, // 传入或列举 faces
            enrolling, // 传入或列举 enrolling
            face_store_path: crate::sense_api::face::FaceStore::gallery_path(), // 字段/参数 face_store_path
            next_verify_in, // 传入或列举 next_verify_in
            last_verify_ago: self // 字段/参数 last_verify_ago
                .sense_last_verify // 调用方法 sense_last_verify
                .map(|t| now.saturating_duration_since(t)), // 映射转换值
            verify_failures: self.sense_verify_failures, // 字段/参数 verify_failures
            model_ready, // 传入或列举 model_ready
            compute_backend, // 传入或列举 compute_backend
            model_downloading: self.sense_model_rx.is_some(), // 字段/参数 model_downloading
            model_downloaded: self.sense_model_downloaded, // 字段/参数 model_downloaded
            model_total: self.sense_model_total, // 字段/参数 model_total
            model_error: self.sense_model_error.clone(), // 字段/参数 model_error
            model_kind, // 传入或列举 model_kind
            model_size_mb: model_kind.approx_mb(), // 字段/参数 model_size_mb
            model_statuses, // 传入或列举 model_statuses
            runtime_ready, // 传入或列举 runtime_ready
            runtime_downloading: self.sense_runtime_rx.is_some(), // 字段/参数 runtime_downloading
            runtime_error: self.sense_runtime_error.clone(), // 字段/参数 runtime_error
            runtime_retry_in: self // 字段/参数 runtime_retry_in
                .sense_runtime_retry_at // 调用方法 sense_runtime_retry_at
                .map(|at| at.saturating_duration_since(now)) // 映射转换值
                .filter(|_| !runtime_ready), // 按条件过滤
            dependency_retry_secs: SENSE_DEP_RETRY.as_secs(), // 字段/参数 dependency_retry_secs
        } // 结束代码块
    } // 结束代码块

    /// 组装硬件页所需的只读快照。
    fn hardware_view(&self) -> HardwareView { // 定义函数 hardware_view
        match self.armoury.as_ref() { // 模式匹配分支
            Some(w) => HardwareView { // 构造有值选项
                aura: w.snap_aura.clone(), // 字段/参数 aura
                fans: w.snap_fans.clone(), // 字段/参数 fans
                keyboard: w.snap_keyboard.clone(), // 字段/参数 keyboard
                mouse: w.snap_mouse.clone(), // 字段/参数 mouse
                system: w.snap_system.clone(), // 字段/参数 system
                adu_guard: self.adu_guard.snapshot(), // 字段/参数 adu_guard
                elevated: wp_infra_platform::platform::elevate::is_elevated(), // 字段/参数 elevated
            }, // 结束代码块
            None => HardwareView { // 匹配分支处理
                adu_guard: self.adu_guard.snapshot(), // 字段/参数 adu_guard
                elevated: wp_infra_platform::platform::elevate::is_elevated(), // 字段/参数 elevated
                ..HardwareView::default() // 链式调用
            }, // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 只有检测到对应的官方硬件时才在侧栏放出键盘 / 鼠标页；
    /// 采样尚未完成（health 为 None）或接口被官方驱动占用（Error）时仍保留入口，
    /// 避免首帧闪没或把「硬件在但读不到」误判成「没有硬件」。
    fn hardware_tab_visible(&self, tab: Tab) -> bool { // 定义函数 hardware_tab_visible
        let Some(worker) = self.armoury.as_ref() else { // 绑定变量 Some
            return true; // 返回结果
        }; // 结束代码块
        match tab { // 模式匹配分支
            Tab::Keyboard => !matches!( // 匹配分支处理
                worker.snap_keyboard.health.as_ref(), // 执行语句
                Some(crate::hw_api::keyboard::KeyboardHealth::Missing(_)) // 构造有值选项
                    | Some(crate::hw_api::keyboard::KeyboardHealth::Unsupported(_)) // 执行语句
                    | Some(crate::hw_api::keyboard::KeyboardHealth::Disabled) // 执行语句
            ), // 结束代码块
            Tab::Mouse => !matches!( // 匹配分支处理
                worker.snap_mouse.health.as_ref(), // 执行语句
                Some(crate::hw_api::mouse::MouseHealth::Missing(_)) // 构造有值选项
                    | Some(crate::hw_api::mouse::MouseHealth::Unsupported(_)) // 执行语句
                    | Some(crate::hw_api::mouse::MouseHealth::Disabled) // 执行语句
            ), // 结束代码块
            _ => true, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn ui_sense(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_sense
        let view = self.sense_view(); // 绑定变量 view
        let mut page_actions = Vec::new(); // 声明可变变量 page_actions
        { // 开始代码块
            let mut ctx = crate::pages_api::sense::SenseCtx { // 声明可变变量 ctx
                view: &view, // 字段/参数 view
                cfg: &mut self.cfg.sense, // 字段/参数 cfg
                actions: &mut page_actions, // 字段/参数 actions
                compact: self.compact, // 字段/参数 compact
            }; // 结束代码块
            match self.tab { // 模式匹配分支
                Tab::Policy => crate::pages_api::sense::policy::ui(&mut ctx, ui), // 匹配分支处理
                _ => crate::pages_api::sense::monitor::ui(&mut ctx, ui), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        self.run_page_actions(page_actions, actions); // 调用 run_page_actions
    } // 结束代码块

    fn ui_hardware(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_hardware
        let view = self.hardware_view(); // 绑定变量 view
        let mut page_actions = Vec::new(); // 声明可变变量 page_actions
        let applying = self.aura_apply_rx.is_some(); // 绑定变量 applying
        let keyboard_applying = self.keyboard_apply_rx.is_some(); // 绑定变量 keyboard_applying
        let mouse_applying = self.mouse_apply_rx.is_some(); // 绑定变量 mouse_applying
        { // 开始代码块
            let mut ctx = crate::pages_api::hardware::HwCtx { // 声明可变变量 ctx
                view: &view, // 字段/参数 view
                cfg: &mut self.cfg.armoury, // 字段/参数 cfg
                actions: &mut page_actions, // 字段/参数 actions
                compact: self.compact, // 字段/参数 compact
                applying, // 传入或列举 applying
                apply_msg: self.aura_apply_msg.clone(), // 字段/参数 apply_msg
                keyboard_applying, // 传入或列举 keyboard_applying
                keyboard_apply_msg: self.keyboard_apply_msg.clone(), // 字段/参数 keyboard_apply_msg
                mouse_applying, // 传入或列举 mouse_applying
                mouse_apply_msg: self.mouse_apply_msg.clone(), // 字段/参数 mouse_apply_msg
            }; // 结束代码块
            match self.tab { // 模式匹配分支
                Tab::Dashboard => { // 匹配分支处理
                    crate::pages_api::hardware::dashboard::ui(&mut ctx, ui) // 字段/参数 crate
                } // 结束代码块
                Tab::Devices => crate::pages_api::hardware::devices::ui(&mut ctx, ui), // 匹配分支处理
                Tab::Keyboard => crate::pages_api::hardware::keyboard::ui(&mut ctx, ui), // 匹配分支处理
                Tab::Mouse => crate::pages_api::hardware::mouse::ui(&mut ctx, ui), // 匹配分支处理
                Tab::Lighting => crate::pages_api::hardware::lighting::ui(&mut ctx, ui), // 匹配分支处理
                Tab::Fan => crate::pages_api::hardware::fan::ui(&mut ctx, ui), // 匹配分支处理
                Tab::AduGuard => { // 匹配分支处理
                    crate::pages_api::hardware::adu_guard::ui(&mut ctx, ui) // 字段/参数 crate
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        self.run_page_actions(page_actions, actions); // 调用 run_page_actions
    } // 结束代码块

    fn ui_media( // 定义函数 ui_media
        &mut self, // 执行语句
        ui: &mut egui::Ui, // 字段/参数 ui
        actions: &mut Vec<Action>, // 字段/参数 actions
        kind: crate::media_api::Kind, // 字段/参数 kind
    ) { // 执行语句
        let lib = self.media_lib.clone().unwrap_or_default(); // 绑定变量 lib
        let mut page_actions = Vec::new(); // 声明可变变量 page_actions
        { // 开始代码块
            let mut ctx = crate::pages_api::media::MediaCtx { // 声明可变变量 ctx
                kind, // 传入或列举 kind
                cfg: &mut self.cfg.media, // 字段/参数 cfg
                lib: &lib, // 字段/参数 lib
                state: &self.media_state, // 字段/参数 state
                selected: self.media_selected.get(kind), // 字段/参数 selected
                playing_id: if self.media_kind == kind { // 字段/参数 playing_id
                    self.media_playing // 执行语句
                } else { // 否则分支
                    None // 空选项值
                }, // 结束代码块
                actions: &mut page_actions, // 字段/参数 actions
                compact: self.compact, // 字段/参数 compact
                scanning: self.media_scan_rx.is_some(), // 字段/参数 scanning
                mpv_ready: crate::media_api::available(), // 字段/参数 mpv_ready
                error: self.media_error.clone(), // 字段/参数 error
                source: match kind { // 字段/参数 source
                    crate::media_api::Kind::Audio => { // 匹配分支处理
                        if self.media_state.source.is_empty() { // 条件判断
                            "本地音乐" // 执行语句
                        } else { // 否则分支
                            self.media_state.source.as_str() // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    crate::media_api::Kind::Video => "本地视频", // 匹配分支处理
                }, // 结束代码块
            }; // 结束代码块
            match kind { // 模式匹配分支
                crate::media_api::Kind::Audio => { // 匹配分支处理
                    crate::pages_api::media::music::ui(&mut ctx, ui) // 字段/参数 crate
                } // 结束代码块
                crate::media_api::Kind::Video => { // 匹配分支处理
                    crate::pages_api::media::video::ui(&mut ctx, ui) // 字段/参数 crate
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        for a in page_actions { // 遍历循环
            actions.push(Action::Media(a)); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn ui_music_library(&mut self, ui: &mut egui::Ui) { // 定义函数 ui_music_library
        use crate::pages_api::media::library::LibraryCtx; // 引入模块 crate::pages_api::media::library::Lib...
        self.music_library.ensure_loaded(); // 执行语句
        let mut page_actions = Vec::new(); // 声明可变变量 page_actions
        let mut cover_requests = Vec::new(); // 声明可变变量 cover_requests
        { // 开始代码块
            let mut ctx = LibraryCtx { // 声明可变变量 ctx
                lib: self.music_library.as_view(), // 字段/参数 lib
                state: &self.library_state, // 字段/参数 state
                covers: &self.music_covers, // 字段/参数 covers
                compact: self.compact, // 字段/参数 compact
                mpv_ready: crate::media_api::available(), // 字段/参数 mpv_ready
                actions: &mut page_actions, // 字段/参数 actions
                cover_requests: &mut cover_requests, // 字段/参数 cover_requests
            }; // 结束代码块
            crate::pages_api::media::library::ui(&mut ctx, ui); // 字段/参数 crate
        } // 结束代码块
        for (url, referer) in cover_requests { // 遍历循环
            if !self.music_covers.contains_key(&url) && !self.music_cover_worker.is_requested(&url) // 条件判断
            { // 开始代码块
                self.music_cover_worker.request(&url, &referer); // 执行语句
            } // 结束代码块
        } // 结束代码块
        for action in page_actions { // 遍历循环
            self.run_music_library_action(ui.ctx(), action); // 调用 run_music_library_action
        } // 结束代码块
    } // 结束代码块

    fn run_music_library_action( // 定义函数 run_music_library_action
        &mut self, // 执行语句
        ctx: &egui::Context, // 字段/参数 ctx
        action: crate::pages_api::media::library::MusicLibraryAction, // 字段/参数 action
    ) { // 执行语句
        use crate::pages_api::media::library::MusicLibraryAction; // 引入模块 crate::pages_api::media::library::Mus...
        match action { // 模式匹配分支
            MusicLibraryAction::SelectGroup(index) => { // 匹配分支处理
                self.music_library.select_group(index); // 执行语句
                self.status = "正在加载分类歌曲…".to_string(); // 赋值 self.status
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            MusicLibraryAction::SelectTag(tag) => { // 匹配分支处理
                self.music_library.select_tag(&tag); // 执行语句
                self.status = "正在加载分类歌曲…".to_string(); // 赋值 self.status
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            MusicLibraryAction::SetView(view) => { // 匹配分支处理
                self.music_library.view = view; // 赋值 self.music_library.view
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            MusicLibraryAction::Refresh => { // 匹配分支处理
                self.music_library.refresh(); // 执行语句
                self.status = "正在刷新音乐库…".to_string(); // 赋值 self.status
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            MusicLibraryAction::SearchInput(text) => { // 匹配分支处理
                self.music_library.search.keyword = text; // 赋值 self.music_library.se...
            } // 结束代码块
            MusicLibraryAction::SubmitSearch => { // 匹配分支处理
                let keyword = self.music_library.search.keyword.clone(); // 绑定变量 keyword
                if keyword.trim().is_empty() { // 条件判断
                    self.status = "请输入歌名或歌手再搜歌".to_string(); // 赋值 self.status
                } else { // 否则分支
                    self.music_library.search_keyword(&keyword); // 执行语句
                    self.status = "正在全渠道搜歌…".to_string(); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
            } // 结束代码块
            MusicLibraryAction::Play(index) => { // 匹配分支处理
                if let Some(song) = self.music_library.song_at(index) { // 模式匹配条件分支
                    self.music_library.start_play(song); // 执行语句
                    self.status = "正在获取免费播放地址…".to_string(); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
            } // 结束代码块
            MusicLibraryAction::SearchSong(index) => { // 匹配分支处理
                if let Some(song) = self.music_library.song_at(index) { // 模式匹配条件分支
                    self.music_library.search_song(&song); // 执行语句
                    self.status = format!("正在全渠道搜歌：{}", song.title); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
            } // 结束代码块
            MusicLibraryAction::PlaySearch(index) => { // 匹配分支处理
                if self.music_library.start_search_play(index).is_some() { // 条件判断
                    self.status = "正在获取免费播放地址…".to_string(); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
            } // 结束代码块
            MusicLibraryAction::CloseSearch => { // 匹配分支处理
                self.music_library.close_search(); // 执行语句
            } // 结束代码块
            MusicLibraryAction::Toggle => { // 匹配分支处理
                self.stop_live_for_local_media(); // 调用 stop_live_for_local_media
                if let Some(m) = self.library_mpv.as_mut() { // 模式匹配条件分支
                    if let Err(error) = m.toggle_pause() { // 模式匹配条件分支
                        self.music_library.play_error = Some(error); // 赋值 self.music_library.pl...
                    } // 结束代码块
                } else if let Some(song) = self.music_library.current.clone() { // 否则若满足条件
                    self.music_library.start_play(song); // 执行语句
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                self.sync_library_state(); // 调用 sync_library_state
            } // 结束代码块
            MusicLibraryAction::Prev => self.musiclib_step(ctx, -1), // 匹配分支处理
            MusicLibraryAction::Next => self.musiclib_step(ctx, 1), // 匹配分支处理
            MusicLibraryAction::Stop => self.stop_library_playback(), // 匹配分支处理
            MusicLibraryAction::Seek(time) => { // 匹配分支处理
                if let Some(m) = self.library_mpv.as_mut() { // 模式匹配条件分支
                    if let Err(error) = m.seek(time) { // 模式匹配条件分支
                        self.music_library.play_error = Some(error); // 赋值 self.music_library.pl...
                    } // 结束代码块
                } // 结束代码块
                self.sync_library_state(); // 调用 sync_library_state
            } // 结束代码块
            MusicLibraryAction::Volume(volume) => { // 匹配分支处理
                self.cfg.media.set_library_volume(volume); // 执行语句
                if let Some(m) = self.library_mpv.as_mut() { // 模式匹配条件分支
                    let _ = m.set_volume(volume); // 绑定变量 _
                } // 结束代码块
                self.sync_library_state(); // 调用 sync_library_state
            } // 结束代码块
            MusicLibraryAction::Mute => { // 匹配分支处理
                if let Some(m) = self.library_mpv.as_mut() { // 模式匹配条件分支
                    let _ = m.toggle_mute(); // 绑定变量 _
                } // 结束代码块
                self.sync_library_state(); // 调用 sync_library_state
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 每帧消费音乐库后台任务结果。
    fn tick_music_library(&mut self, ctx: &egui::Context) { // 定义函数 tick_music_library
        for event in self.music_library.poll() { // 遍历循环
            match event { // 模式匹配分支
                crate::media_api::musiclib::Event::CategoriesLoaded => { // 匹配分支处理
                    self.status = "音乐库分类已更新".to_string(); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                crate::media_api::musiclib::Event::SongsLoaded => { // 匹配分支处理
                    self.status = format!( // 赋值 self.status
                        "音乐库：{} · {} 首免费歌曲", // 执行语句
                        self.music_library.active_tag_name(), // 执行语句
                        self.music_library.songs.len() // 执行语句
                    ); // 执行语句
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                crate::media_api::musiclib::Event::SearchLoaded { count } => { // 匹配分支处理
                    self.status = format!("全渠道搜歌：找到 {count} 个可播放版本"); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                crate::media_api::musiclib::Event::SearchFailed { error } => { // 匹配分支处理
                    self.status = format!("全渠道搜歌失败：{error}"); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                crate::media_api::musiclib::Event::PlayReady { song, url } => { // 匹配分支处理
                    self.begin_library_play(ctx, song, url); // 调用 begin_library_play
                } // 结束代码块
                crate::media_api::musiclib::Event::PlayFailed { // 字段/参数 crate
                    error, .. // 执行语句
                } => { // 匹配分支处理
                    self.status = format!("音乐库：{error}"); // 赋值 self.status
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        self.poll_music_covers(ctx); // 调用 poll_music_covers

        if let Some(result) = self // 模式匹配条件分支
            .library_start_rx // 调用方法 library_start_rx
            .as_ref() // 调用方法 as_ref
            .and_then(|rx| rx.try_recv().ok()) // 映射转换值
        { // 开始代码块
            self.library_start_rx = None; // 赋值 self.library_start_rx
            match result { // 模式匹配分支
                Ok(mut player) => { // 返回成功结果
                    if let Some((song, url)) = self.library_pending.take() { // 模式匹配条件分支
                        let title = song.display_title(); // 绑定变量 title
                        match player.play_url( // 模式匹配分支
                            &url, // 执行语句
                            &title, // 执行语句
                            crate::media_api::musiclib::MUSIC_LIBRARY_SOURCE, // 字段/参数 crate
                        ) { // 执行语句
                            Ok(()) => { // 返回成功结果
                                self.music_library.mark_playing(song.clone()); // 执行语句
                                self.status = format!("正在播放：{}", song.title); // 赋值 self.status
                            } // 结束代码块
                            Err(error) => { // 返回错误结果
                                self.music_library.play_error = Some(error.clone()); // 赋值 self.music_library.pl...
                                self.status = format!("音乐库：{error}"); // 赋值 self.status
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                    self.library_mpv = Some(player); // 赋值 self.library_mpv
                    self.sync_library_state(); // 调用 sync_library_state
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    self.library_pending = None; // 赋值 self.library_pending
                    self.music_library.play_error = Some(error.clone()); // 赋值 self.music_library.pl...
                    self.status = format!("音乐库播放器不可用：{error}"); // 赋值 self.status
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        self.sync_library_state(); // 调用 sync_library_state
        let ended = self // 绑定变量 ended
            .library_mpv // 调用方法 library_mpv
            .as_mut() // 调用方法 as_mut
            .map(|player| player.take_ended()) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        if ended { // 条件判断
            self.musiclib_step(ctx, 1); // 调用 musiclib_step
        } // 结束代码块
        let running = self // 绑定变量 running
            .library_mpv // 调用方法 library_mpv
            .as_mut() // 调用方法 as_mut
            .map(|player| player.is_running()) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        if library_player_may_reset( // 条件判断
            running, // 传入或列举 running
            self.library_start_rx.is_some(), // 执行语句
            self.library_pending.is_some(), // 执行语句
            self.music_library.pending_play.is_some(), // 执行语句
            self.music_library.play_error.is_some(), // 执行语句
        ) { // 执行语句
            self.library_mpv = None; // 赋值 self.library_mpv
            self.library_state = crate::media_api::State::default(); // 赋值 self.library_state
            self.music_library.clear_playback(); // 执行语句
        } // 结束代码块
        if self.music_library.loading_categories // 条件判断
            || self.music_library.loading_songs // 执行语句
            || self.music_library.refining // 执行语句
            || self.music_library.pending_play.is_some() // 执行语句
            || self.library_start_rx.is_some() // 执行语句
            || self.library_pending.is_some() // 执行语句
            || self.music_library.search.loading // 执行语句
        { // 开始代码块
            ctx.request_repaint_after(Duration::from_millis(200)); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn poll_music_covers(&mut self, ctx: &egui::Context) { // 定义函数 poll_music_covers
        for (url, thumb) in self.music_cover_worker.poll() { // 遍历循环
            match thumb { // 模式匹配分支
                Some(thumb) => { // 构造有值选项
                    let image = ColorImage::from_rgba_unmultiplied([thumb.w, thumb.h], &thumb.rgba); // 绑定变量 image
                    let texture = ctx.load_texture( // 绑定变量 texture
                        format!("music-cover:{url}"), // 格式化字符串
                        image, // 传入或列举 image
                        egui::TextureOptions::LINEAR, // 字段/参数 egui
                    ); // 执行语句
                    if !self.music_covers.contains_key(&url) { // 条件判断
                        self.music_cover_order.push(url.clone()); // 执行语句
                    } // 结束代码块
                    self.music_covers.insert(url, Some(texture)); // 执行语句
                } // 结束代码块
                None => { // 匹配分支处理
                    if !self.music_covers.contains_key(&url) { // 条件判断
                        self.music_cover_order.push(url.clone()); // 执行语句
                    } // 结束代码块
                    self.music_covers.insert(url, None); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        self.enforce_music_cover_cap(); // 调用 enforce_music_cover_cap
    } // 结束代码块

    fn enforce_music_cover_cap(&mut self) { // 定义函数 enforce_music_cover_cap
        const MUSIC_COVER_CAP: usize = 150; // 定义常量 MUSIC_COVER_CAP
        if self.music_cover_order.len() <= MUSIC_COVER_CAP { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let extra = self.music_cover_order.len() - MUSIC_COVER_CAP; // 绑定变量 extra
        let evicted: Vec<String> = self.music_cover_order.drain(0..extra).collect(); // 绑定变量 evicted
        for key in evicted { // 遍历循环
            self.music_covers.remove(&key); // 执行语句
            self.music_cover_worker.forget(&key); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn begin_library_play( // 定义函数 begin_library_play
        &mut self, // 执行语句
        ctx: &egui::Context, // 字段/参数 ctx
        song: crate::media_api::musiclib::Song, // 字段/参数 song
        url: String, // 字段/参数 url
    ) { // 执行语句
        self.stop_live_for_local_media(); // 调用 stop_live_for_local_media
        self.stop_media(); // 调用 stop_media
        self.music_library.play_error = None; // 赋值 self.music_library.pl...
        if self.library_mpv.is_none() { // 条件判断
            if let Some(old) = self.library_mpv.take() { // 模式匹配条件分支
                drop(old); // 调用 drop
            } // 结束代码块
            self.library_start_rx = None; // 赋值 self.library_start_rx
            let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
            let volume = self.cfg.media.library_volume(); // 绑定变量 volume
            std::thread::spawn(move || { // 字段/参数 std
                let mut result = crate::media_api::Mpv::start(false); // 声明可变变量 result
                if let Ok(player) = result.as_mut() { // 模式匹配条件分支
                    let _ = player.set_volume(volume); // 绑定变量 _
                } // 结束代码块
                let _ = tx.send(result); // 绑定变量 _
            }); // 结束代码块
            self.library_start_rx = Some(rx); // 赋值 self.library_start_rx
            self.library_pending = Some((song, url)); // 赋值 self.library_pending
            self.status = "正在准备音乐库播放器…".to_string(); // 赋值 self.status
            ctx.request_repaint(); // 执行语句
            return; // 返回结果
        } // 结束代码块
        self.play_library_now(song, url); // 调用 play_library_now
    } // 结束代码块

    fn play_library_now( // 定义函数 play_library_now
        &mut self, // 执行语句
        song: crate::media_api::musiclib::Song, // 字段/参数 song
        url: String, // 字段/参数 url
    ) { // 执行语句
        let title = song.display_title(); // 绑定变量 title
        let Some(player) = self.library_mpv.as_mut() else { // 绑定变量 Some
            self.music_library.play_error = Some("播放器尚未就绪".to_string()); // 赋值 self.music_library.pl...
            return; // 返回结果
        }; // 结束代码块
        if let Err(error) = player.play_url( // 模式匹配条件分支
            &url, // 执行语句
            &title, // 执行语句
            crate::media_api::musiclib::MUSIC_LIBRARY_SOURCE, // 字段/参数 crate
        ) { // 执行语句
            self.music_library.play_error = Some(error.clone()); // 赋值 self.music_library.pl...
            return; // 返回结果
        } // 结束代码块
        self.music_library.mark_playing(song.clone()); // 执行语句
        self.status = format!("正在播放：{}", song.title); // 赋值 self.status
        self.sync_library_state(); // 调用 sync_library_state
    } // 结束代码块

    fn musiclib_step(&mut self, ctx: &egui::Context, step: isize) { // 定义函数 musiclib_step
        let repeat = self.cfg.media.library_repeat(); // 绑定变量 repeat
        if let Some(song) = self.music_library.step_target(step, repeat) { // 模式匹配条件分支
            self.music_library.start_play(song); // 执行语句
            self.status = "正在获取免费播放地址…".to_string(); // 赋值 self.status
            ctx.request_repaint(); // 执行语句
        } else if self.music_library.current.is_none() && !self.music_library.songs.is_empty() { // 否则若满足条件
            let song = if step < 0 { // 绑定变量 song
                self.music_library.songs.last().cloned() // 执行语句
            } else { // 否则分支
                self.music_library.songs.first().cloned() // 执行语句
            }; // 结束代码块
            if let Some(song) = song { // 模式匹配条件分支
                self.music_library.start_play(song); // 执行语句
                self.status = "正在获取免费播放地址…".to_string(); // 赋值 self.status
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
        } else if step > 0 { // 否则若满足条件
            self.status = "音乐库已播放到列表末尾".to_string(); // 赋值 self.status
        } // 结束代码块
    } // 结束代码块

    fn sync_library_state(&mut self) { // 定义函数 sync_library_state
        if let Some(player) = self.library_mpv.as_mut() { // 模式匹配条件分支
            player.poll(); // 执行语句
            self.library_state = player.state.clone(); // 赋值 self.library_state
        } // 结束代码块
    } // 结束代码块

    fn stop_library_playback(&mut self) { // 定义函数 stop_library_playback
        if let Some(player) = self.library_mpv.as_mut() { // 模式匹配条件分支
            let _ = player.stop(); // 绑定变量 _
        } // 结束代码块
        self.library_mpv = None; // 赋值 self.library_mpv
        self.library_start_rx = None; // 赋值 self.library_start_rx
        self.library_pending = None; // 赋值 self.library_pending
        self.library_state = crate::media_api::State::default(); // 赋值 self.library_state
        self.music_library.clear_playback(); // 执行语句
        self.status = "音乐库：已停止".to_string(); // 赋值 self.status
    } // 结束代码块

    fn stop_media(&mut self) { // 定义函数 stop_media
        if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
            let _ = m.stop(); // 绑定变量 _
        } // 结束代码块
        self.media_mpv = None; // 赋值 self.media_mpv
        self.media_start_rx = None; // 赋值 self.media_start_rx
        self.media_pending = None; // 赋值 self.media_pending
        self.media_start_fullscreen = false; // 赋值 self.media_start_full...
        self.media_playing = None; // 赋值 self.media_playing
        self.media_state = crate::media_api::State::default(); // 赋值 self.media_state
        self.sync_media_state(); // 调用 sync_media_state
    } // 结束代码块

    fn ui_live(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_live
        let snapshot = self.live.snapshot(); // 绑定变量 snapshot
        let mut page_actions = Vec::new(); // 声明可变变量 page_actions
        self.live_stage_rect = crate::pages_api::live::ui( // 字段/参数 crate
            ui, // 传入或列举 ui
            &snapshot, // 执行语句
            self.live.channels(), // 执行语句
            &mut self.live_ui, // 执行语句
            &mut page_actions, // 执行语句
            self.compact, // 执行语句
        ); // 执行语句
        actions.extend(page_actions.into_iter().map(Action::Live)); // 执行语句
    } // 结束代码块

    fn ui_remote(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let mut page_actions = Vec::new();
        match self.tab {
            Tab::RemoteConnect => crate::pages_api::remote::connect_ui(
                ui,
                &mut self.remote,
                &mut self.remote_ui,
                &mut page_actions,
                self.compact,
            ),
            Tab::RemoteHost => crate::pages_api::remote::host_ui(
                ui,
                &mut self.remote,
                &mut self.remote_ui,
                &mut page_actions,
                self.compact,
            ),
            Tab::RemoteSettings => crate::pages_api::remote::settings_ui(
                ui,
                &mut self.remote,
                &mut page_actions,
            ),
            _ => {}
        }
        actions.extend(page_actions.into_iter().map(Action::Remote));
    }

    fn native_window_hwnd(&self) -> isize {
        #[cfg(windows)]
        {
            self.window_hwnd
        }
        #[cfg(not(windows))]
        {
            0
        }
    }

    fn run_remote_action(
        &mut self,
        ctx: &egui::Context,
        action: crate::pages_api::remote::RemoteAction,
    ) {
        use crate::pages_api::remote::RemoteAction;
        match action {
            RemoteAction::Connect { code, password } => {
                self.remote.attach_window(self.native_window_hwnd());
                let repaint_ctx = ctx.clone();
                if let Err(err) = self.remote.connect(&code, &password, move || {
                    repaint_ctx.request_repaint();
                }) {
                    self.status = format!("远程连接失败：{err}");
                } else {
                    self.status = "正在连接远程桌面…".to_string();
                }
            }
            RemoteAction::Disconnect => {
                if self.remote.fullscreen {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                }
                self.remote.disconnect();
                self.status = "已断开远程桌面".to_string();
            }
            RemoteAction::ToggleFullscreen => {
                let want = !self.remote.fullscreen;
                self.remote.fullscreen = want;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(want));
            }
            RemoteAction::PickSendFile => {
                #[cfg(not(target_os = "android"))]
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.remote.send_file(path);
                }
            }
            RemoteAction::PickDownloadDir => {
                #[cfg(not(target_os = "android"))]
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.remote.settings.file_download_dir = dir.display().to_string();
                    self.remote.save_settings();
                }
            }
            RemoteAction::PickShareDir => {
                #[cfg(not(target_os = "android"))]
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.remote.settings.file_share_dir = dir.display().to_string();
                    self.remote.save_settings();
                }
            }
            RemoteAction::OpenHostTab => {
                self.tab = Tab::RemoteHost;
            }
            RemoteAction::OpenSettingsTab => {
                self.tab = Tab::RemoteSettings;
            }
            RemoteAction::RestartElevated => {
                match wp_infra_platform::platform::elevate::relaunch_elevated() {
                    Ok(true) => self.exit_for_elevated_restart(),
                    Ok(false) => self.status = "当前已经是管理员权限".to_string(),
                    Err(error) => self.status = error,
                }
            }
            RemoteAction::CopyText(text) => {
                ctx.copy_text(text);
                self.status = "已复制共享会话码与密码".to_string();
            }
        }
    }

    fn tick_remote(&mut self, ctx: &egui::Context) {
        self.remote.attach_window(self.native_window_hwnd());
        self.remote.tick(ctx);
        if self.remote.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(
                if self.remote.is_live() { 16 } else { 150 },
            ));
        }
    }

    fn sync_live_embed_viewport(&mut self, ctx: &egui::Context) {
        let modal_open = self.quit_prompt || self.sense_lock_ui || self.sense_enroll.is_some();
        let on_live_tab = self.tab == Tab::Live;
        let snapshot = self.live.snapshot();
        let playing_now = matches!(
            snapshot.phase,
            crate::live_api::LivePhase::Playing | crate::live_api::LivePhase::Official
        );
        let can_show = on_live_tab
            && !modal_open
            && !self.window_hidden
            && !self.window_minimized(ctx)
            && playing_now
            && !snapshot.fullscreen;
        let ppp = ctx.pixels_per_point();
        let parent_hwnd = self.native_window_hwnd();
        let vp = if let Some(rect) = self.live_stage_rect {
            let x0 = (rect.left() * ppp).round() as i32;
            let y0 = (rect.top() * ppp).round() as i32;
            let x1 = (rect.right() * ppp).round() as i32;
            let y1 = (rect.bottom() * ppp).round() as i32;
            let width = (x1 - x0).max(0);
            let height = (y1 - y0).max(0);
            wp_domain::contracts::live::LiveEmbedViewport {
                parent_hwnd,
                x: x0,
                y: y0,
                width,
                height,
                visible: can_show && width > 1 && height > 1,
            }
        } else {
            wp_domain::contracts::live::LiveEmbedViewport {
                parent_hwnd,
                visible: false,
                ..Default::default()
            }
        };
        self.live.sync_embed_viewport(vp);
    }

    fn run_live_action(&mut self, action: crate::pages_api::live::LiveAction) { // 定义函数 run_live_action
        use crate::pages_api::live::LiveAction; // 引入模块 crate::pages_api::live::LiveAction
        match action { // 模式匹配分支
            LiveAction::Play(pid) => { // 匹配分支处理
                // 电视直播与本地媒体都使用独立 mpv 窗口；开始新的直播前
                // 收掉本地媒体，避免两路声音同时播放。
                self.stop_media(); // 调用 stop_media
                self.stop_library_playback(); // 调用 stop_library_playback
                self.live_ui.selected_pid = Some(pid.clone()); // 赋值 self.live_ui.selected...
                self.live.play(&pid); // 执行语句
                let name = self // 绑定变量 name
                    .live // 调用方法 live
                    .channel(&pid) // 调用方法 channel
                    .map(|channel| channel.name.as_str()) // 映射转换值
                    .unwrap_or("频道"); // 调用方法 unwrap_or
                self.status = format!("正在连接「{name}」官方直播…"); // 赋值 self.status
            } // 结束代码块
            LiveAction::Switch(pid) => { // 匹配分支处理
                self.live_ui.selected_pid = Some(pid.clone()); // 赋值 self.live_ui.selected...
                self.live.switch_channel(&pid); // 执行语句
                let name = self // 绑定变量 name
                    .live // 调用方法 live
                    .channel(&pid) // 调用方法 channel
                    .map(|channel| channel.name.as_str()) // 映射转换值
                    .unwrap_or("频道"); // 调用方法 unwrap_or
                self.status = format!("正在切换到「{name}」…"); // 赋值 self.status
            } // 结束代码块
            LiveAction::Quality(definition) => { // 匹配分支处理
                self.live.set_quality(&definition); // 执行语句
                self.status = format!("正在切换清晰度（{definition}）…"); // 赋值 self.status
            } // 结束代码块
            LiveAction::Stop => { // 匹配分支处理
                self.live.stop(); // 执行语句
                self.status = "电视直播已关闭".to_string(); // 赋值 self.status
            } // 结束代码块
            LiveAction::TogglePause => {
                self.live.toggle_pause();
                self.status = if self.live.snapshot().paused {
                    "电视直播已暂停".to_string()
                } else {
                    "电视直播已继续播放".to_string()
                };
            }
            LiveAction::Fullscreen => self.live.set_fullscreen(true), // 匹配分支处理
            LiveAction::Windowed => self.live.set_fullscreen(false), // 匹配分支处理
            LiveAction::Volume(volume) => self.live.set_volume(volume as f64), // 匹配分支处理
            LiveAction::ToggleMute => self.live.toggle_mute(), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 本地媒体开始播放 / 恢复时结束直播，避免两路声音重叠。
    fn stop_live_for_local_media(&mut self) { // 定义函数 stop_live_for_local_media
        if self.live.snapshot().active() { // 条件判断
            self.live.stop(); // 执行语句
            self.status = "已停止电视直播，切换为本地媒体".to_string(); // 赋值 self.status
        } // 结束代码块
    } // 结束代码块

    fn run_media_action( // 定义函数 run_media_action
        &mut self, // 执行语句
        ctx: &egui::Context, // 字段/参数 ctx
        action: crate::pages_api::media::MediaAction, // 字段/参数 action
    ) { // 执行语句
        use crate::pages_api::media::MediaAction; // 引入模块 crate::pages_api::media::MediaAction
        match action { // 模式匹配分支
            MediaAction::PickFolder(kind) => { // 匹配分支处理
                #[cfg(not(target_os = "android"))] // 条件编译属性
                if let Some(dir) = rfd::FileDialog::new().pick_folder() { // 模式匹配条件分支
                    let list = media_dirs_mut(&mut self.cfg.media, kind); // 绑定变量 list
                    if !list.contains(&dir) { // 条件判断
                        list.push(dir); // 执行语句
                    } // 结束代码块
                    self.media_scanned = false; // 赋值 self.media_scanned
                    self.scan_media(kind); // 调用 scan_media
                    self.cfg.save(); // 执行语句
                } // 结束代码块
                if cfg!(target_os = "android") { // 条件判断
                    self.media_error = Some("移动端请使用系统文件选择器打开媒体".to_string()); // 赋值 self.media_error
                } // 结束代码块
            } // 结束代码块
            MediaAction::RemoveFolder(kind, idx) => { // 匹配分支处理
                let list = media_dirs_mut(&mut self.cfg.media, kind); // 绑定变量 list
                if idx < list.len() { // 条件判断
                    list.remove(idx); // 执行语句
                } // 结束代码块
                self.media_scanned = false; // 赋值 self.media_scanned
                self.scan_media(kind); // 调用 scan_media
                self.cfg.save(); // 执行语句
            } // 结束代码块
            MediaAction::Rescan(kind) => { // 匹配分支处理
                self.media_scanned = true; // 赋值 self.media_scanned
                self.scan_media(kind); // 调用 scan_media
            } // 结束代码块
            MediaAction::Play(kind, id) => { // 匹配分支处理
                self.stop_live_for_local_media(); // 调用 stop_live_for_local_media
                self.media_play(ctx, kind, id); // 调用 media_play
            } // 结束代码块
            MediaAction::Toggle => { // 匹配分支处理
                self.stop_live_for_local_media(); // 调用 stop_live_for_local_media
                if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
                    if let Err(e) = m.toggle_pause() { // 模式匹配条件分支
                        self.media_error = Some(e); // 赋值 self.media_error
                    } // 结束代码块
                } else if let Some(id) = self.media_selected.get(self.media_kind) { // 否则若满足条件
                    self.media_play(ctx, self.media_kind, id); // 调用 media_play
                } // 结束代码块
                self.sync_media_state(); // 调用 sync_media_state
            } // 结束代码块
            MediaAction::Next => self.media_step(ctx, 1), // 匹配分支处理
            MediaAction::Prev => self.media_step(ctx, -1), // 匹配分支处理
            MediaAction::Seek(t) => { // 匹配分支处理
                if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
                    if let Err(e) = m.seek(t) { // 模式匹配条件分支
                        self.media_error = Some(e); // 赋值 self.media_error
                    } // 结束代码块
                } // 结束代码块
                self.sync_media_state(); // 调用 sync_media_state
            } // 结束代码块
            MediaAction::Volume(kind, v) => { // 匹配分支处理
                self.cfg.media.set_volume_for(kind, v); // 执行语句
                // 只把音量发给正在播放、且属于同一分区的播放器实例。
                if self.media_kind == kind { // 条件判断
                    if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
                        let _ = m.set_volume(v); // 绑定变量 _
                    } // 结束代码块
                } // 结束代码块
                self.sync_media_state(); // 调用 sync_media_state
            } // 结束代码块
            MediaAction::Mute(kind) => { // 匹配分支处理
                if self.media_kind == kind { // 条件判断
                    if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
                        let _ = m.toggle_mute(); // 绑定变量 _
                    } // 结束代码块
                } // 结束代码块
                self.sync_media_state(); // 调用 sync_media_state
            } // 结束代码块
            MediaAction::Stop => { // 匹配分支处理
                // 停止即回收 mpv，避免空闲进程驻留、下次视频窗口延迟弹出。
                self.stop_media(); // 调用 stop_media
            } // 结束代码块
            MediaAction::Save => self.cfg.save(), // 匹配分支处理
            MediaAction::OpenMedia(kind, id) => { // 匹配分支处理
                if let Some(t) = self.media_track(kind, id) { // 模式匹配条件分支
                    open_path(&t.path); // 调用 open_path
                } // 结束代码块
            } // 结束代码块
            MediaAction::Reveal(kind, id) => { // 匹配分支处理
                if let Some(t) = self.media_track(kind, id) { // 模式匹配条件分支
                    #[cfg(windows)] // 条件编译属性
                    { // 开始代码块
                        let _ = std::process::Command::new("explorer") // 绑定变量 _
                            .arg(format!("/select,{}", t.path.display())) // 调用方法 arg
                            .spawn(); // 调用方法 spawn
                    } // 结束代码块
                    #[cfg(target_os = "macos")] // 条件编译属性
                    { // 开始代码块
                        let _ = std::process::Command::new("open") // 绑定变量 _
                            .arg("-R") // 调用方法 arg
                            .arg(&t.path) // 调用方法 arg
                            .spawn(); // 调用方法 spawn
                    } // 结束代码块
                    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
                    { // 开始代码块
                        if let Some(parent) = t.path.parent() { // 模式匹配条件分支
                            open_path(parent); // 调用 open_path
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            MediaAction::Fullscreen => { // 匹配分支处理
                self.stop_live_for_local_media(); // 调用 stop_live_for_local_media
                if self.media_kind == crate::media_api::Kind::Video { // 条件判断
                    if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
                        let _ = m.toggle_fullscreen(); // 绑定变量 _
                        return; // 返回结果
                    } // 结束代码块
                } // 结束代码块
                let id = self // 绑定变量 id
                    .media_selected // 调用方法 media_selected
                    .get(crate::media_api::Kind::Video) // 调用方法 get
                    .or_else(|| { // 调用方法 or_else
                        self.media_lib // 执行语句
                            .as_ref() // 调用方法 as_ref
                            .and_then(|lib| lib.video.first().map(|t| t.id)) // 映射转换值
                    }); // 结束代码块
                if let Some(id) = id { // 模式匹配条件分支
                    // 没有视频播放器（或当前是音乐实例）：新建视频实例，就绪后全屏。
                    if let Some(m) = self.media_mpv.take() { // 模式匹配条件分支
                        drop(m); // 调用 drop
                    } // 结束代码块
                    self.media_start_rx = None; // 赋值 self.media_start_rx
                    self.media_pending = None; // 赋值 self.media_pending
                    self.media_start_fullscreen = true; // 赋值 self.media_start_full...
                    self.media_play(ctx, crate::media_api::Kind::Video, id); // 调用 media_play
                } else { // 否则分支
                    self.media_error = Some("请先添加视频文件夹并选择要播放的视频".to_string()); // 赋值 self.media_error
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn scan_media(&mut self, _kind: crate::media_api::Kind) { // 定义函数 scan_media
        self.media_scanned = true; // 赋值 self.media_scanned
        let audio = self.cfg.media.music_dirs.clone(); // 绑定变量 audio
        let video = self.cfg.media.video_dirs.clone(); // 绑定变量 video
        if audio.is_empty() && video.is_empty() { // 条件判断
            self.media_lib = Some(crate::media_api::Library::default()); // 赋值 self.media_lib
            self.media_scan_rx = None; // 赋值 self.media_scan_rx
            self.media_error = None; // 赋值 self.media_error
            return; // 返回结果
        } // 结束代码块
        self.media_scan_rx = Some(crate::media_api::scan_libraries_async( // 赋值 self.media_scan_rx
            audio, video, // 执行语句
        )); // 执行语句
        self.media_error = None; // 赋值 self.media_error
    } // 结束代码块

    fn media_track( // 定义函数 media_track
        &self, // 执行语句
        kind: crate::media_api::Kind, // 字段/参数 kind
        id: u64, // 字段/参数 id
    ) -> Option<crate::media_api::Track> { // 执行语句
        self.media_lib // 执行语句
            .as_ref()? // 调用方法 as_ref
            .tracks(kind) // 调用方法 tracks
            .iter() // 调用方法 iter
            .find(|t| t.id == id) // 调用方法 find
            .cloned() // 调用方法 cloned
    } // 结束代码块

    fn media_play( // 定义函数 media_play
        &mut self, // 执行语句
        ctx: &egui::Context, // 字段/参数 ctx
        kind: crate::media_api::Kind, // 字段/参数 kind
        id: u64, // 字段/参数 id
    ) { // 执行语句
        let Some(track) = self.media_track(kind, id) else { // 绑定变量 Some
            self.media_error = Some("媒体文件已不在列表中，请重新扫描".to_string()); // 赋值 self.media_error
            return; // 返回结果
        }; // 结束代码块
        self.stop_library_playback(); // 调用 stop_library_playback
        self.media_selected.set(kind, Some(id)); // 执行语句
        if self.media_mpv.is_none() || self.media_kind != kind { // 条件判断
            if self.media_start_rx.is_none() { // 条件判断
                let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                let volume = self.cfg.media.volume_for(kind); // 绑定变量 volume
                let video = kind == crate::media_api::Kind::Video; // 绑定变量 video
                std::thread::spawn(move || { // 字段/参数 std
                    let mut result = crate::media_api::Mpv::start(video); // 声明可变变量 result
                    if let Ok(m) = result.as_mut() { // 模式匹配条件分支
                        let _ = m.set_volume(volume); // 绑定变量 _
                    } // 结束代码块
                    let _ = tx.send(result); // 绑定变量 _
                }); // 结束代码块
                self.media_start_rx = Some(rx); // 赋值 self.media_start_rx
                self.media_pending = Some((kind, id)); // 赋值 self.media_pending
                self.media_kind = kind; // 赋值 self.media_kind
                self.media_error = None; // 赋值 self.media_error
                self.status = "正在准备播放器…".to_string(); // 赋值 self.status
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            return; // 返回结果
        } // 结束代码块
        if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
            if let Err(e) = m.play(&track.path) { // 模式匹配条件分支
                self.media_error = Some(e); // 赋值 self.media_error
                return; // 返回结果
            } // 结束代码块
            m.set_source(match kind { // 执行语句
                crate::media_api::Kind::Audio => "本地音乐", // 匹配分支处理
                crate::media_api::Kind::Video => "本地视频", // 匹配分支处理
            }); // 结束代码块
        } // 结束代码块
        self.media_playing = Some(id); // 赋值 self.media_playing
        self.media_error = None; // 赋值 self.media_error
        self.status = format!("正在播放：{}", track.title); // 赋值 self.status
        self.sync_media_state(); // 调用 sync_media_state
        ctx.request_repaint(); // 执行语句
    } // 结束代码块

    fn media_step(&mut self, ctx: &egui::Context, step: isize) { // 定义函数 media_step
        let kind = self.media_kind; // 绑定变量 kind
        let list = self // 绑定变量 list
            .media_lib // 调用方法 media_lib
            .as_ref() // 调用方法 as_ref
            .map(|l| l.tracks(kind).to_vec()) // 映射转换值
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        let cur = self // 绑定变量 cur
            .media_playing // 调用方法 media_playing
            .and_then(|id| list.iter().position(|t| t.id == id)); // 映射转换值
        if let Some(i) = crate::media_api::next_index( // 模式匹配条件分支
            list.len(), // 执行语句
            cur, // 传入或列举 cur
            step, // 传入或列举 step
            self.cfg.media.repeat_for(kind), // 执行语句
        ) { // 执行语句
            self.media_play(ctx, kind, list[i].id); // 调用 media_play
        } // 结束代码块
    } // 结束代码块

    /// 媒体页首次打开时自动扫描；之后的扫描由按钮触发。
    fn ensure_media_scanned(&mut self, kind: crate::media_api::Kind) { // 定义函数 ensure_media_scanned
        if self.media_scanned || self.media_scan_rx.is_some() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.media_scanned = true; // 赋值 self.media_scanned
        self.scan_media(kind); // 调用 scan_media
    } // 结束代码块

    fn sync_media_state(&mut self) { // 定义函数 sync_media_state
        if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
            m.poll(); // 执行语句
            self.media_state = m.state.clone(); // 赋值 self.media_state
        } // 结束代码块
    } // 结束代码块

    /// 每帧消费后台扫描 / mpv 启动结果；播放器结束后自动切下一项。
    fn tick_media(&mut self, ctx: &egui::Context) { // 定义函数 tick_media
        if let Some(lib) = self // 模式匹配条件分支
            .media_scan_rx // 调用方法 media_scan_rx
            .as_ref() // 调用方法 as_ref
            .and_then(|rx| rx.try_recv().ok()) // 映射转换值
        { // 开始代码块
            self.media_scan_rx = None; // 赋值 self.media_scan_rx
            self.media_selected.audio = self // 赋值 self.media_selected.a...
                .media_selected // 调用方法 media_selected
                .audio // 调用方法 audio
                .filter(|id| lib.audio.iter().any(|t| t.id == *id)) // 按条件过滤
                .or_else(|| lib.audio.first().map(|t| t.id)); // 调用方法 or_else
            self.media_selected.video = self // 赋值 self.media_selected.v...
                .media_selected // 调用方法 media_selected
                .video // 调用方法 video
                .filter(|id| lib.video.iter().any(|t| t.id == *id)) // 按条件过滤
                .or_else(|| lib.video.first().map(|t| t.id)); // 调用方法 or_else
            self.status = format!( // 赋值 self.status
                "媒体库已更新：音乐 {} · 视频 {}", // 执行语句
                lib.audio.len(), // 执行语句
                lib.video.len() // 执行语句
            ); // 执行语句
            self.media_lib = Some(lib); // 赋值 self.media_lib
        } // 结束代码块

        if let Some(res) = self // 模式匹配条件分支
            .media_start_rx // 调用方法 media_start_rx
            .as_ref() // 调用方法 as_ref
            .and_then(|rx| rx.try_recv().ok()) // 映射转换值
        { // 开始代码块
            self.media_start_rx = None; // 赋值 self.media_start_rx
            match res { // 模式匹配分支
                Ok(m) => { // 返回成功结果
                    self.media_mpv = Some(m); // 赋值 self.media_mpv
                    self.sync_media_state(); // 调用 sync_media_state
                    if let Some((kind, id)) = self.media_pending.take() { // 模式匹配条件分支
                        self.media_play(ctx, kind, id); // 调用 media_play
                        if self.media_start_fullscreen // 条件判断
                            && kind == crate::media_api::Kind::Video // 执行语句
                        { // 开始代码块
                            self.media_start_fullscreen = false; // 赋值 self.media_start_full...
                            if let Some(m) = self.media_mpv.as_mut() { // 模式匹配条件分支
                                let _ = m.toggle_fullscreen(); // 绑定变量 _
                            } // 结束代码块
                        } else { // 否则分支
                            self.media_start_fullscreen = false; // 赋值 self.media_start_full...
                        } // 结束代码块
                    } // 结束代码块
                    // 让隐藏到托盘时也能继续播放 / 更新进度。
                    ctx.request_repaint(); // 执行语句
                } // 结束代码块
                Err(e) => { // 返回错误结果
                    self.media_pending = None; // 赋值 self.media_pending
                    self.media_start_fullscreen = false; // 赋值 self.media_start_full...
                    self.media_error = Some(e.clone()); // 赋值 self.media_error
                    self.status = format!("播放器不可用：{e}"); // 赋值 self.status
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        self.sync_media_state(); // 调用 sync_media_state
        let ended = self // 绑定变量 ended
            .media_mpv // 调用方法 media_mpv
            .as_mut() // 调用方法 as_mut
            .map(|m| m.take_ended()) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        let running = self // 绑定变量 running
            .media_mpv // 调用方法 media_mpv
            .as_mut() // 调用方法 as_mut
            .map(|m| m.is_running()) // 映射转换值
            .unwrap_or(false); // 调用方法 unwrap_or
        if ended { // 条件判断
            self.media_step(ctx, 1); // 调用 media_step
        } else if !running && self.media_start_rx.is_none() { // 否则若满足条件
            self.media_mpv = None; // 赋值 self.media_mpv
            self.media_playing = None; // 赋值 self.media_playing
            self.media_state = crate::media_api::State::default(); // 赋值 self.media_state
        } // 结束代码块
    } // 结束代码块

    fn tick_live(&mut self, ctx: &egui::Context) { // 定义函数 tick_live
        let before = self.live.snapshot(); // 绑定变量 before
        self.live.tick(); // 执行语句
        let after = self.live.snapshot(); // 绑定变量 after
        let channel_changed = before.channel.as_ref().map(|channel| &channel.pid) // 绑定变量 channel_changed
            != after.channel.as_ref().map(|channel| &channel.pid); // 执行语句
        if channel_changed && after.active() { // 条件判断
            let name = after // 绑定变量 name
                .channel // 调用方法 channel
                .as_ref() // 调用方法 as_ref
                .map(|channel| channel.name.as_str()) // 映射转换值
                .unwrap_or("频道"); // 调用方法 unwrap_or
            if let Some(channel) = after.channel.as_ref() { // 模式匹配条件分支
                self.live_ui.selected_pid = Some(channel.pid.clone()); // 赋值 self.live_ui.selected...
            } // 结束代码块
            self.status = format!("正在切换到「{name}」…"); // 赋值 self.status
        } // 结束代码块
        if after.busy && !before.busy { // 条件判断
            self.status = "正在切换清晰度，当前画面会保持到新流就绪…".to_string(); // 赋值 self.status
        } // 结束代码块
        if before.phase != after.phase { // 条件判断
            let name = after // 绑定变量 name
                .channel // 调用方法 channel
                .as_ref() // 调用方法 as_ref
                .map(|channel| channel.name.as_str()) // 映射转换值
                .unwrap_or("频道"); // 调用方法 unwrap_or
            match after.phase { // 模式匹配分支
                crate::live_api::LivePhase::StartingPlayer => { // 匹配分支处理
                    self.status = format!("「{name}」鉴权完成，正在启动 mpv…"); // 赋值 self.status
                } // 结束代码块
                crate::live_api::LivePhase::Playing => { // 匹配分支处理
                    self.status = if after.embedded {
                        format!("正在播放「{name}」（内嵌播放）")
                    } else {
                        format!("正在播放「{name}」（独立 mpv 窗口）")
                    };
                } // 结束代码块
                crate::live_api::LivePhase::Official => { // 匹配分支处理
                    self.status = format!("「{name}」正在官方播放器中播放"); // 赋值 self.status
                } // 结束代码块
                crate::live_api::LivePhase::Stopped => { // 匹配分支处理
                    self.status = "电视直播已结束".to_string(); // 赋值 self.status
                } // 结束代码块
                crate::live_api::LivePhase::Failed => { // 匹配分支处理
                    self.status = format!( // 赋值 self.status
                        "电视直播失败：{}", // 执行语句
                        after.error.as_deref().unwrap_or("未知错误") // 执行语句
                    ); // 执行语句
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块
            ctx.request_repaint(); // 立即重绘以同步舞台矩形与宿主显隐
        } // 结束代码块
        if after.active() { // 条件判断
            ctx.request_repaint_after(Duration::from_millis(150)); // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 页面只发「意图」，真正涉及硬件 / 线程 / 系统调用的动作在这里做。
    fn run_page_actions(&mut self, page: Vec<PageAction>, actions: &mut Vec<Action>) { // 定义函数 run_page_actions
        for a in page { // 遍历循环
            match a { // 模式匹配分支
                PageAction::SetDark(dark) => { // 匹配分支处理
                    self.cfg.theme = if dark { 1 } else { 0 }; // 赋值 self.cfg.theme
                } // 结束代码块
                PageAction::Save => { // 匹配分支处理
                    self.cfg.save(); // 执行语句
                    self.adu_guard // 执行语句
                        .update_cfg(self.cfg.armoury.adu_guard.clone()); // 调用方法 update_cfg
                    self.status = "配置已保存".to_string(); // 赋值 self.status
                } // 结束代码块
                PageAction::ApplyAura => { // 匹配分支处理
                    if self.aura_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        self.aura_apply_rx = Some( // 赋值 self.aura_apply_rx
                            crate::hw_api::aura::apply_async(cfg), // 字段/参数 crate
                        ); // 执行语句
                        self.aura_apply_pending = false; // 赋值 self.aura_apply_pending
                        self.aura_apply_msg = None; // 赋值 self.aura_apply_msg
                        self.status = "正在下发灯效（Aura 提交约 10 秒）".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.aura_apply_pending = true; // 赋值 self.aura_apply_pending
                        self.status = "已有下发任务，完成后再按最新配置重发".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::RefreshHardware => { // 匹配分支处理
                    if let Some(w) = self.armoury.as_ref() { // 模式匹配条件分支
                        w.request_refresh(); // 执行语句
                    } // 结束代码块
                    self.adu_guard.request_check(); // 执行语句
                } // 结束代码块
                PageAction::ApplyKeyboardLighting => { // 匹配分支处理
                    if self.keyboard_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::keyboard::apply_lighting( // 字段/参数 crate
                                    &cfg, // 执行语句
                                ), // 结束代码块
                            ); // 执行语句
                        }); // 结束代码块
                        self.keyboard_apply_rx = Some(rx); // 赋值 self.keyboard_apply_rx
                        self.keyboard_apply_msg = None; // 赋值 self.keyboard_apply_msg
                        self.status = "正在下发键盘灯效…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "键盘下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyKeyboardPerformance => { // 匹配分支处理
                    if self.keyboard_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::keyboard::apply_performance( // 字段/参数 crate
                                    &cfg, // 执行语句
                                ), // 结束代码块
                            ); // 执行语句
                        }); // 结束代码块
                        self.keyboard_apply_rx = Some(rx); // 赋值 self.keyboard_apply_rx
                        self.keyboard_apply_msg = None; // 赋值 self.keyboard_apply_msg
                        self.status = "正在下发键盘按键功能…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "键盘下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyKeyboardDotLight => { // 匹配分支处理
                    if self.keyboard_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::keyboard::apply_dot_light( // 字段/参数 crate
                                    &cfg, // 执行语句
                                ), // 结束代码块
                            ); // 执行语句
                        }); // 结束代码块
                        self.keyboard_apply_rx = Some(rx); // 赋值 self.keyboard_apply_rx
                        self.keyboard_apply_msg = None; // 赋值 self.keyboard_apply_msg
                        self.status = "正在下发键盘点阵屏…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "键盘下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyKeyboardMacros => { // 匹配分支处理
                    if self.keyboard_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::keyboard::apply_macros(&cfg), // 字段/参数 crate
                            ); // 执行语句
                        }); // 结束代码块
                        self.keyboard_apply_rx = Some(rx); // 赋值 self.keyboard_apply_rx
                        self.keyboard_apply_msg = None; // 赋值 self.keyboard_apply_msg
                        self.status = "正在写入键盘宏（写入前已备份本地宏定义）…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "键盘下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyKeyboardKeymap { // 执行语句
                    layer, // 传入或列举 layer
                    index, // 传入或列举 index
                    binding, // 传入或列举 binding
                } => { // 匹配分支处理
                    if self.keyboard_apply_rx.is_none() { // 条件判断
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::keyboard::apply_keymap( // 字段/参数 crate
                                    layer, index, &binding, // 执行语句
                                ), // 结束代码块
                            ); // 执行语句
                        }); // 结束代码块
                        self.keyboard_apply_rx = Some(rx); // 赋值 self.keyboard_apply_rx
                        self.keyboard_apply_msg = None; // 赋值 self.keyboard_apply_msg
                        self.status = "正在写入键盘键位（写入前已备份原矩阵）…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "键盘下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ResetKeyboardFactory => { // 匹配分支处理
                    if self.keyboard_apply_rx.is_none() { // 条件判断
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send(crate::hw_api::keyboard::apply_factory_reset()); // 绑定变量 _
                        }); // 结束代码块
                        self.keyboard_apply_rx = Some(rx); // 赋值 self.keyboard_apply_rx
                        self.keyboard_apply_msg = None; // 赋值 self.keyboard_apply_msg
                        self.keyboard_reset_pending = true; // 赋值 self.keyboard_reset_p...
                        self.status = // 赋值 self.status
                            "正在恢复键盘出厂设置（0x31 复位，键盘可能短暂离线）…".to_string(); // 执行语句
                    } else { // 否则分支
                        self.status = "键盘下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyMouseDpi => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::mouse::apply_dpi(&cfg), // 字段/参数 crate
                            ); // 执行语句
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.status = "正在下发鼠标 DPI 与档位颜色…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyMouseLighting => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::mouse::apply_lighting(&cfg), // 字段/参数 crate
                            ); // 执行语句
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.status = "正在下发鼠标灯效…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyMousePerformance => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::mouse::apply_performance( // 字段/参数 crate
                                    &cfg, // 执行语句
                                ), // 结束代码块
                            ); // 执行语句
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.status = "正在下发鼠标回报率与 X/Y 灵敏度…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyMouseMatrix => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::mouse::apply_matrix(&cfg), // 字段/参数 crate
                            ); // 执行语句
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.status = "正在写入鼠标按键矩阵…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyMouseProfile(profile) => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::mouse::apply_profile( // 字段/参数 crate
                                    profile, // 传入或列举 profile
                                ), // 结束代码块
                            ); // 执行语句
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.status = format!("正在切换鼠标设备配置 {profile}…"); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ApplyMouseOs => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx // 绑定变量 _
                                .send(crate::hw_api::mouse::apply_os(&cfg)); // 调用方法 send
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.status = "正在写入 Windows 鼠标设置…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::ResetMouseFactory => { // 匹配分支处理
                    if self.mouse_apply_rx.is_none() { // 条件判断
                        let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
                        std::thread::spawn(move || { // 字段/参数 std
                            let _ = tx.send( // 绑定变量 _
                                crate::hw_api::mouse::apply_factory_reset(), // 字段/参数 crate
                            ); // 执行语句
                        }); // 结束代码块
                        self.mouse_apply_rx = Some(rx); // 赋值 self.mouse_apply_rx
                        self.mouse_apply_msg = None; // 赋值 self.mouse_apply_msg
                        self.mouse_reset_pending = true; // 赋值 self.mouse_reset_pending
                        self.status = "正在恢复鼠标出厂设置（官方默认配置）…".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.status = "鼠标下发任务尚未完成".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                PageAction::LockNow => { // 匹配分支处理
                    let now = Instant::now(); // 绑定变量 now
                    let effects = self.sense.step( // 绑定变量 effects
                        now, // 传入或列举 now
                        &crate::sense_api::SenseEvent::ManualLock, // 执行语句
                        &self.cfg.sense, // 执行语句
                    ); // 执行语句
                    self.handle_sense_effects(effects); // 调用 handle_sense_effects
                    self.sense_next_verify = now + Duration::from_secs(1); // 赋值 self.sense_next_verify
                } // 结束代码块
                PageAction::StillHere => { // 匹配分支处理
                    let now = Instant::now(); // 绑定变量 now
                    let effects = self.sense.step( // 绑定变量 effects
                        now, // 传入或列举 now
                        &crate::sense_api::SenseEvent::ManualPresent, // 执行语句
                        &self.cfg.sense, // 执行语句
                    ); // 执行语句
                    self.handle_sense_effects(effects); // 调用 handle_sense_effects
                    self.sense_next_verify = now + self.sense_verify_interval(); // 赋值 self.sense_next_verify
                    self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
                } // 结束代码块
                PageAction::WakeScreen => match crate::sense_api::wake_screen() { // 匹配分支处理
                    Ok(()) => self.status = "已唤醒屏幕".to_string(), // 返回成功结果
                    Err(e) => self.status = e, // 返回错误结果
                }, // 结束代码块
                PageAction::ManageFaces => { // 匹配分支处理
                    self.tab = Tab::Policy; // 赋值 self.tab
                    self.nav_from_mobile = true; // 赋值 self.nav_from_mobile
                    self.status = "在「授权人脸」卡片中录入或删除本地人脸".to_string(); // 赋值 self.status
                } // 结束代码块
                PageAction::StartFaceEnroll(name) => { // 匹配分支处理
                    self.begin_face_enroll(name); // 调用 begin_face_enroll
                } // 结束代码块
                PageAction::CancelFaceEnroll => { // 匹配分支处理
                    if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
                        cam.cancel_enroll(); // 执行语句
                    } // 结束代码块
                    self.sense_enroll = None; // 赋值 self.sense_enroll
                    self.sense_pending_enroll = None; // 赋值 self.sense_pending_en...
                    self.status = "已取消人脸录入".to_string(); // 赋值 self.status
                } // 结束代码块
                PageAction::DeleteFace(name) => { // 匹配分支处理
                    let result = self // 绑定变量 result
                        .sense_gallery // 调用方法 sense_gallery
                        .write() // 调用方法 write
                        .map_err(|_| "人脸库锁失效".to_string()) // 错误处理与转换
                        .and_then(|mut g| { // 映射转换值
                            let removed = g.remove_name(&name); // 绑定变量 removed
                            if removed > 0 { // 条件判断
                                g.save()?; // 错误向上传播
                                Ok(removed) // 返回成功结果
                            } else { // 否则分支
                                Ok(0) // 返回成功结果
                            } // 结束代码块
                        }); // 结束代码块
                    match result { // 模式匹配分支
                        Ok(removed) if removed > 0 => { // 返回成功结果
                            self.sync_face_config(); // 调用 sync_face_config
                            self.push_sense_event(format!("已删除本地人脸：{name}（双模型）")); // 调用 push_sense_event
                            self.status = format!("已删除「{name}」的 128 / 512 双模型档案"); // 赋值 self.status
                        } // 结束代码块
                        Ok(_) => self.status = format!("没有找到「{name}」的人脸档案"), // 返回成功结果
                        Err(e) => self.status = format!("删除人脸失败：{e}"), // 返回错误结果
                    } // 结束代码块
                } // 结束代码块
                PageAction::OpenLockSettings => { // 匹配分支处理
                    #[cfg(windows)] // 条件编译属性
                    open_url("ms-settings:signinoptions"); // 调用 open_url
                    self.status = "已打开「登录选项」设置".to_string(); // 赋值 self.status
                } // 结束代码块
                PageAction::RequestCameraPermission => { // 匹配分支处理
                    if wp_infra_platform::platform::permissions::open_camera_privacy() { // 条件判断
                        self.status = // 赋值 self.status
                            "已打开系统摄像头隐私设置；授权后回到本页即可重试".to_string(); // 执行语句
                    } else { // 否则分支
                        self.status = // 赋值 self.status
                            "当前系统没有可自动打开的摄像头授权页，请到系统隐私设置中授权" // 执行语句
                                .to_string(); // 类型/字符串转换
                    } // 结束代码块
                } // 结束代码块
                PageAction::DownloadFaceModel(kind) => { // 匹配分支处理
                    self.request_sense_model_download(kind); // 调用 request_sense_model_download
                } // 结束代码块
                PageAction::ImportFaceModel(kind) => { // 匹配分支处理
                    self.import_sense_model(kind); // 调用 import_sense_model
                } // 结束代码块
                PageAction::DownloadSenseDependencies => { // 匹配分支处理
                    self.request_all_sense_dependencies(); // 调用 request_all_sense_dependencies
                } // 结束代码块
                PageAction::SetSenseEnabled(on) => { // 匹配分支处理
                    actions.push(Action::SetSenseEnabled(on)); // 执行语句
                } // 结束代码块
                PageAction::SetFaceModel(kind) => { // 匹配分支处理
                    self.switch_sense_model(kind); // 调用 switch_sense_model
                } // 结束代码块
                PageAction::RestartElevated => { // 匹配分支处理
                    match wp_infra_platform::platform::elevate::relaunch_elevated() { // 模式匹配分支
                        Ok(true) => { // 返回成功结果
                            self.exit_for_elevated_restart(); // 调用 exit_for_elevated_restart
                        } // 结束代码块
                        Ok(false) => { // 返回成功结果
                            self.status = "当前已经是管理员权限".to_string(); // 赋值 self.status
                        } // 结束代码块
                        Err(error) => self.status = error, // 返回错误结果
                    } // 结束代码块
                } // 结束代码块
                PageAction::AduGuardCheckNow => { // 匹配分支处理
                    self.adu_guard.request_check(); // 执行语句
                    self.status = "正在检测 ADU.exe 句柄状态…".to_string(); // 赋值 self.status
                } // 结束代码块
                PageAction::AduGuardKillNow(pid) => { // 匹配分支处理
                    self.adu_guard.request_kill(pid); // 执行语句
                    self.status = match pid { // 赋值 self.status
                        Some(p) => format!("正在强制结束 ADU.exe (PID {p})…"), // 构造有值选项
                        None => "正在强制结束 ADU.exe…".to_string(), // 匹配分支处理
                    }; // 结束代码块
                } // 结束代码块
                PageAction::AduGuardClearHistory => { // 匹配分支处理
                    self.adu_guard.clear_history(); // 执行语句
                    self.status = "已清空 ADU 强制结束记录".to_string(); // 赋值 self.status
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        let _ = actions; // 绑定变量 _
    } // 结束代码块

    /// 消化状态机副作用：锁屏 / 提示 / 日志 / 虚化。
    fn handle_sense_effects( // 定义函数 handle_sense_effects
        &mut self, // 执行语句
        effects: Vec<crate::sense_api::SenseEffect>, // 字段/参数 effects
    ) { // 执行语句
        for e in effects { // 遍历循环
            match e { // 模式匹配分支
                crate::sense_api::SenseEffect::Lock => { // 匹配分支处理
                    // 截图模式绝不能真的锁屏：`--shots` 是在用户桌面上跑的。
                    let app_lock = // 绑定变量 app_lock
                        self.cfg.sense.lock_mode == wp_domain::config::LockMode::App; // 执行语句
                    let mut skipped_actions = Vec::new(); // 声明可变变量 skipped_actions
                    let actions: Vec<wp_domain::config::LockAction> = if app_lock { // 绑定变量 actions
                        self.cfg // 执行语句
                            .sense // 调用方法 sense
                            .lock_actions // 调用方法 lock_actions
                            .iter() // 调用方法 iter
                            .copied() // 调用方法 copied
                            .filter(|a| { // 按条件过滤
                                let skip = matches!( // 绑定变量 skip
                                    a, // 传入或列举 a
                                    wp_domain::config::LockAction::Lock // 字段/参数 wp_domain
                                        | wp_domain::config::LockAction::MonitorOff // 执行语句
                                        | wp_domain::config::LockAction::Blur // 执行语句
                                ); // 执行语句
                                if skip { // 条件判断
                                    skipped_actions.push(*a); // 执行语句
                                } // 结束代码块
                                !skip // 执行语句
                            }) // 结束代码块
                            .collect() // 收集为集合
                    } else { // 否则分支
                        self.cfg.sense.lock_actions.clone() // 执行语句
                    }; // 结束代码块
                    let results: Vec<_> = if self.shot.is_some() { // 绑定变量 results
                        self.cfg // 执行语句
                            .sense // 调用方法 sense
                            .lock_actions // 调用方法 lock_actions
                            .iter() // 调用方法 iter
                            .map(|a| (*a, Ok(()))) // 映射转换值
                            .collect() // 收集为集合
                    } else { // 否则分支
                        crate::sense_api::run_lock_actions(&actions) // 字段/参数 crate
                    }; // 结束代码块
                    let mut ok = Vec::new(); // 声明可变变量 ok
                    let mut err = Vec::new(); // 声明可变变量 err
                    for (act, res) in results { // 遍历循环
                        match res { // 模式匹配分支
                            Ok(()) => ok.push(act.label()), // 返回成功结果
                            Err(m) => err.push(format!("{}：{m}", act.label())), // 返回错误结果
                        } // 结束代码块
                    } // 结束代码块
                    self.sense_stats.bump_lock(); // 执行语句
                    let mode = if app_lock { // 绑定变量 mode
                        "应用锁屏" // 执行语句
                    } else { // 否则分支
                        "系统锁屏" // 执行语句
                    }; // 结束代码块
                    self.push_sense_event(if err.is_empty() { // 调用 push_sense_event
                        if app_lock { // 条件判断
                            format!("{mode}已启用；已授权人脸返回可自动解锁") // 格式化字符串
                        } else { // 否则分支
                            format!("{mode}已启用（{}）", ok.join(" → ")) // 格式化字符串
                        } // 结束代码块
                    } else { // 否则分支
                        format!("锁定部分失败：{}", err.join("；")) // 格式化字符串
                    }); // 结束代码块
                    if skipped_actions // 条件判断
                        .contains(&wp_domain::config::LockAction::MonitorOff) // 调用方法 contains
                    { // 开始代码块
                        self.push_sense_event(format!( // 调用 push_sense_event
                            "应用锁屏已跳过「{}」：息屏会遮住识别画面；Win+L 会进入需 Windows 验证的安全桌面", // 执行语句
                            skipped_actions // 执行语句
                                .iter() // 调用方法 iter
                                .map(|a| a.label()) // 映射转换值
                                .collect::<Vec<_>>() // 收集为集合
                                .join("、") // 调用方法 join
                        )); // 执行语句
                    } // 结束代码块
                    self.sense_lock_result = Some(if self.shot.is_some() { // 赋值 self.sense_lock_result
                        "截图模式：已跳过实际锁屏".to_string() // 执行语句
                    } else if app_lock { // 否则若满足条件
                        "应用锁屏已启用（非 Windows 安全桌面）".to_string() // 执行语句
                    } else if err.is_empty() { // 否则若满足条件
                        format!("已执行：{}", ok.join(" → ")) // 格式化字符串
                    } else { // 否则分支
                        err.join("；") // 执行语句
                    }); // 结束代码块
                    if app_lock && self.shot.is_none() { // 条件判断
                        self.sense_lock_apply = true; // 赋值 self.sense_lock_apply
                        if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
                            cam.reset_tracking(); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    if !app_lock // 条件判断
                        && self // 执行语句
                            .cfg // 调用方法 cfg
                            .sense // 调用方法 sense
                            .lock_actions // 调用方法 lock_actions
                            .contains(&wp_domain::config::LockAction::Blur) // 调用方法 contains
                    { // 开始代码块
                        self.set_sense_blur(true); // 调用 set_sense_blur
                    } // 结束代码块
                    // 锁定后为了能“人回来自动解锁”，按 1 秒重试；这不是解锁状态下的实时验证。
                    self.sense_next_verify = Instant::now() + Duration::from_secs(1); // 赋值 self.sense_next_verify
                    self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
                } // 结束代码块
                crate::sense_api::SenseEffect::EnterCountdown(secs) => { // 匹配分支处理
                    self.sense_stats.bump_away(); // 执行语句
                    self.push_sense_event(format!("离开判定，{secs} 秒后锁定")); // 调用 push_sense_event
                } // 结束代码块
                crate::sense_api::SenseEffect::CancelCountdown => { // 匹配分支处理
                    self.push_sense_event("取消离开倒计时".to_string()); // 调用 push_sense_event
                    self.set_sense_blur(false); // 调用 set_sense_blur
                } // 结束代码块
                crate::sense_api::SenseEffect::Unlock => { // 匹配分支处理
                    let has_enrolled_faces = self // 绑定变量 has_enrolled_faces
                        .sense_gallery // 调用方法 sense_gallery
                        .read() // 调用方法 read
                        .map(|g| { // 映射转换值
                            FaceModelKind::ALL.iter().any(|kind| { // 执行语句
                                wp_domain::domain::sense::model::ready(*kind) && g.has_model(*kind) // 字段/参数 wp_domain
                            }) // 结束代码块
                        }) // 结束代码块
                        .unwrap_or(false); // 调用方法 unwrap_or
                    if !has_enrolled_faces { // 条件判断
                        self.push_sense_event( // 调用 push_sense_event
                            "本地人脸库为空，已拒绝自动解锁；请先录入授权人脸".to_string(), // 执行语句
                        ); // 执行语句
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
                        cam.reset_tracking(); // 执行语句
                    } // 结束代码块
                    self.sense_last_verify = Some(Instant::now()); // 赋值 self.sense_last_verify
                    self.sense_next_verify = Instant::now() + self.sense_verify_interval(); // 赋值 self.sense_next_verify
                    self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
                    match self.cfg.sense.lock_mode { // 模式匹配分支
                        wp_domain::config::LockMode::App => { // 匹配分支处理
                            self.sense_stats.bump_unlock_hint(); // 执行语句
                            // 先置位解锁，再做系统调用：即使点亮屏幕失败，下一帧
                            // 也必须退出应用锁屏，不能把人关在黑屏里。
                            self.sense_unlock_apply = true; // 赋值 self.sense_unlock_apply
                            self.set_sense_blur(false); // 调用 set_sense_blur
                            let _ = crate::sense_api::wake_screen(); // 绑定变量 _
                            self.push_sense_event("识别到已授权本人：解除应用锁屏".to_string()); // 调用 push_sense_event
                        } // 结束代码块
                        wp_domain::config::LockMode::System => { // 匹配分支处理
                            // 只点屏，不注入鼠标 / 键盘：否则 Windows 登录界面会被
                            // 顶到前台，看起来像“解锁时突然要求验证”。
                            let _ = crate::sense_api::wake_screen(); // 绑定变量 _
                            self.sense_next_verify = Instant::now() + Duration::from_secs(30); // 赋值 self.sense_next_verify
                            self.push_sense_event( // 调用 push_sense_event
                                "检测到授权人脸：已点亮屏幕；系统安全桌面仍需 Windows 认证，未模拟输入" // 执行语句
                                    .to_string(), // 类型/字符串转换
                            ); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                crate::sense_api::SenseEffect::BlurWallpaper(on) => { // 匹配分支处理
                    self.set_sense_blur(on); // 调用 set_sense_blur
                } // 结束代码块
                crate::sense_api::SenseEffect::Log(text) => { // 匹配分支处理
                    if text.contains("陌生人") { // 条件判断
                        self.sense_stats.bump_stranger(); // 执行语句
                    } // 结束代码块
                    self.push_sense_event(text); // 调用 push_sense_event
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn push_sense_event(&mut self, text: String) { // 定义函数 push_sense_event
        self.sense_events // 执行语句
            .insert(0, (wp_domain::domain::sense::stats::clock(), text)); // 插入键值元素
        self.sense_events.truncate(40); // 执行语句
    } // 结束代码块

    /// 虚化 / 还原壁纸。图片处理在后台线程，UI 线程不阻塞。
    fn set_sense_blur(&mut self, on: bool) { // 定义函数 set_sense_blur
        if on == self.sense_blurred || self.sense_blur_rx.is_some() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if on { // 条件判断
            let Some(cur) = wallpaper::current_wallpaper().filter(|p| p.is_file()) else { // 绑定变量 Some
                self.push_sense_event("找不到当前壁纸文件，跳过虚化".to_string()); // 调用 push_sense_event
                return; // 返回结果
            }; // 结束代码块
            self.sense_blur_restore = Some(cur.clone()); // 赋值 self.sense_blur_restore
            self.sense_blur_rx = Some(crate::sense_api::blur::apply_async(cur)); // 赋值 self.sense_blur_rx
            self.sense_blurred = true; // 赋值 self.sense_blurred
        } else { // 否则分支
            let Some(orig) = self.sense_blur_restore.take() else { // 绑定变量 Some
                self.sense_blurred = false; // 赋值 self.sense_blurred
                return; // 返回结果
            }; // 结束代码块
            let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
            std::thread::spawn(move || { // 字段/参数 std
                let r = crate::sense_api::blur::restore_async(orig); // 绑定变量 r
                if let Ok(res) = r.recv() { // 模式匹配条件分支
                    let _ = tx.send(res.map(|()| PathBuf::new())); // 绑定变量 _
                } // 结束代码块
            }); // 结束代码块
            self.sense_blur_rx = Some(rx); // 赋值 self.sense_blur_rx
            self.sense_blurred = false; // 赋值 self.sense_blurred
        } // 结束代码块
    } // 结束代码块

    fn poll_sense_blur(&mut self) { // 定义函数 poll_sense_blur
        let Some(rx) = self.sense_blur_rx.as_ref() else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        match rx.try_recv() { // 模式匹配分支
            Ok(Ok(_)) => { // 返回成功结果
                self.sense_blur_rx = None; // 赋值 self.sense_blur_rx
                if !self.cfg.sense.enable && self.sense_blurred { // 条件判断
                    // 总开关在虚化任务执行期间被关闭：任务完成后立即还原，
                    // 不能让壁纸停在模糊状态。
                    self.set_sense_blur(false); // 调用 set_sense_blur
                    return; // 返回结果
                } // 结束代码块
                self.push_sense_event(if self.sense_blurred { // 调用 push_sense_event
                    "壁纸已虚化".to_string() // 执行语句
                } else { // 否则分支
                    "壁纸已还原".to_string() // 执行语句
                }); // 结束代码块
            } // 结束代码块
            Ok(Err(e)) => { // 返回成功结果
                self.sense_blur_rx = None; // 赋值 self.sense_blur_rx
                self.push_sense_event(format!("壁纸虚化失败：{e}")); // 调用 push_sense_event
            } // 结束代码块
            Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                self.sense_blur_rx = None; // 赋值 self.sense_blur_rx
            } // 结束代码块
            Err(std::sync::mpsc::TryRecvError::Empty) => {} // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn ensure_sense_camera(&mut self) { // 定义函数 ensure_sense_camera
        if !self.cfg.sense.enable { // 条件判断
            if self.sense_cam.is_some() { // 条件判断
                self.stop_sense_camera(); // 调用 stop_sense_camera
            } // 结束代码块
            return; // 返回结果
        } // 结束代码块
        let desired_key = self.cfg.sense.camera_id.clone(); // 绑定变量 desired_key
        if self.sense_cam_key != desired_key { // 条件判断
            self.start_sense_camera(); // 调用 start_sense_camera
            return; // 返回结果
        } // 结束代码块
        if self.sense_cam.is_none() && Instant::now() >= self.sense_cam_retry_at { // 条件判断
            self.start_sense_camera(); // 调用 start_sense_camera
            return; // 返回结果
        } // 结束代码块
        if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
            cam.set_thresholds( // 执行语句
                self.cfg.sense.face_threshold_for(FaceModelKind::Sface128), // 执行语句
                self.cfg.sense.face_threshold_for(FaceModelKind::ArcFace512), // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn sense_verify_interval(&self) -> Duration { // 定义函数 sense_verify_interval
        Duration::from_secs(self.cfg.sense.verify_interval_secs.clamp(60, 3600) as u64) // 执行语句
    } // 结束代码块

    /// 到点才请求一次身份验证；平时的摄像头帧只做在场检测。
    fn maybe_request_sense_verify(&mut self, now: Instant, fullscreen: bool) { // 定义函数 maybe_request_sense_verify
        let retry_locked = matches!( // 绑定变量 retry_locked
            self.sense.presence(), // 执行语句
            crate::sense_api::Presence::Locked // 字段/参数 crate
                | crate::sense_api::Presence::Stranger // 执行语句
        ); // 执行语句
        if !self.cfg.sense.enable // 条件判断
            || !self.sense_cam_live // 执行语句
            || (fullscreen && !retry_locked && !self.sense_lock_ui) // 执行语句
        { // 开始代码块
            return; // 返回结果
        } // 结束代码块
        let has_faces = self // 绑定变量 has_faces
            .sense_gallery // 调用方法 sense_gallery
            .read() // 调用方法 read
            .map(|g| { // 映射转换值
                g.faces.iter().any(|face| { // 执行语句
                    wp_domain::domain::sense::model::ready(face.model) && !face.embeddings.is_empty() // 字段/参数 wp_domain
                }) // 结束代码块
            }) // 结束代码块
            .unwrap_or(false); // 调用方法 unwrap_or
        if !has_faces { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if retry_locked && (!self.cfg.sense.auto_unlock || self.cfg.sense.require_pin) { // 条件判断
            self.sense_next_verify = now + self.sense_verify_interval(); // 赋值 self.sense_next_verify
            return; // 返回结果
        } // 结束代码块
        let interval = self.sense_verify_interval(); // 绑定变量 interval
        // 用户把间隔调短后立即按新间隔收敛，不沿用旧的更远截止时间。
        if self.sense_next_verify > now + interval { // 条件判断
            self.sense_next_verify = now + interval; // 赋值 self.sense_next_verify
        } // 结束代码块
        if FaceModelKind::ALL // 条件判断
            .iter() // 调用方法 iter
            .all(|kind| !wp_domain::domain::sense::model::ready(*kind)) // 调用方法 all
        { // 开始代码块
            if self.sense_model_rx.is_none() && self.sense_model_error.is_none() { // 条件判断
                for kind in wp_domain::domain::sense::model::missing() { // 遍历循环
                    self.request_sense_model_download(kind); // 调用 request_sense_model_download
                } // 结束代码块
            } // 结束代码块
            self.sense_next_verify = now + Duration::from_secs(30); // 赋值 self.sense_next_verify
            return; // 返回结果
        } // 结束代码块
        if now < self.sense_next_verify { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
            cam.verify_once(); // 执行语句
        } // 结束代码块
        let next = if retry_locked { // 绑定变量 next
            Duration::from_secs(1) // 执行语句
        } else { // 否则分支
            interval // 执行语句
        }; // 结束代码块
        self.sense_next_verify = now + next; // 赋值 self.sense_next_verify
    } // 结束代码块

    fn poll_sense_camera( // 定义函数 poll_sense_camera
        &mut self, // 执行语句
        ctx: &egui::Context, // 字段/参数 ctx
    ) -> Vec<crate::sense_api::SenseEvent> { // 执行语句
        let mut events = Vec::new(); // 声明可变变量 events
        let mut failed = false; // 声明可变变量 failed
        loop { // 持续循环
            let msg = self.sense_cam.as_ref().and_then(|c| c.poll()); // 绑定变量 msg
            let Some(msg) = msg else { // 绑定变量 Some
                break; // 跳出循环
            }; // 结束代码块
            match msg { // 模式匹配分支
                crate::sense_api::camera::CamMsg::Frame(frame) => { // 匹配分支处理
                    let mut frame = *frame; // 声明可变变量 frame
                    self.sense_cam_live = true; // 赋值 self.sense_cam_live
                    self.sense_last_frame_at = Instant::now(); // 赋值 self.sense_last_frame_at
                    self.sense_cam_error = None; // 赋值 self.sense_cam_error
                    self.sense_cam_status = format!( // 赋值 self.sense_cam_status
                        "摄像头出帧中 · {}×{} · {:.1} FPS · 身份按间隔验证", // 执行语句
                        frame.width, frame.height, frame.fps // 执行语句
                    ); // 执行语句
                    // 只有感知页、录入页或应用锁屏真正显示画面时才做 RGB→RGBA 转换
                    // 和纹理上传；在壁纸 / 音乐等页面及托盘隐藏时不做无用的显存传输。
                    let preview_visible = self.sense_lock_ui // 绑定变量 preview_visible
                        || self.sense_enroll.is_some() // 执行语句
                        || (!self.window_hidden // 执行语句
                            && !self.window_minimized(ctx) // 执行语句
                            && self.tab == Tab::Sense); // 执行语句
                    if preview_visible { // 条件判断
                        let image = ColorImage::from_rgb( // 绑定变量 image
                            [frame.width as usize, frame.height as usize], // 执行语句
                            frame.rgb.as_slice(), // 执行语句
                        ); // 执行语句
                        match self.sense_preview_tex.as_mut() { // 模式匹配分支
                            Some(tex) => tex.set(image, egui::TextureOptions::LINEAR), // 构造有值选项
                            None => { // 匹配分支处理
                                self.sense_preview_tex = Some(ctx.load_texture( // 赋值 self.sense_preview_tex
                                    "sense_camera_preview", // 执行语句
                                    image, // 传入或列举 image
                                    egui::TextureOptions::LINEAR, // 字段/参数 egui
                                )); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                    } else if self.sense_preview_tex.is_some() { // 否则若满足条件
                        // 离开预览页 / 隐藏到托盘后释放这块显存，回来时按需重建。
                        self.sense_preview_tex = None; // 赋值 self.sense_preview_tex
                    } // 结束代码块
                    let locked = matches!( // 绑定变量 locked
                        self.sense.presence(), // 执行语句
                        crate::sense_api::Presence::Locked // 字段/参数 crate
                            | crate::sense_api::Presence::Stranger // 执行语句
                    ); // 执行语句
                    // 解锁状态：逐帧只在场检测；锁定状态只理会真正的验证结果，
                    // 避免普通的在场占位事件误触发解锁。
                    if !locked { // 条件判断
                        events.push(match frame.detection.as_ref() { // 执行语句
                            Some(d) => crate::sense_api::SenseEvent::Face( // 构造有值选项
                                crate::sense_api::FaceHit { // 字段/参数 crate
                                    name: d.name.clone(), // 字段/参数 name
                                    similarity: d.similarity, // 字段/参数 similarity
                                    authorized: d.authorized, // 字段/参数 authorized
                                    enrolled: d.enrolled, // 字段/参数 enrolled
                                    verified: d.verified, // 字段/参数 verified
                                    intruder: d.intruder, // 字段/参数 intruder
                                }, // 结束代码块
                            ), // 结束代码块
                            None => crate::sense_api::SenseEvent::NoFace, // 匹配分支处理
                        }); // 结束代码块
                    } // 结束代码块
                    if frame.verify_attempt { // 条件判断
                        self.sense_last_verify = Some(Instant::now()); // 赋值 self.sense_last_verify
                        let verified_ok = frame // 绑定变量 verified_ok
                            .verification // 调用方法 verification
                            .as_ref() // 调用方法 as_ref
                            .is_some_and(|d| d.verified && d.authorized && d.enrolled); // 调用方法 is_some_and
                        let compared = frame.verification.as_ref().is_some_and(|d| d.verified); // 绑定变量 compared
                        if verified_ok { // 条件判断
                            self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
                        } else if compared // 否则若满足条件
                            && !locked // 执行语句
                            && wp_domain::domain::sense::model::ready(self.cfg.sense.face_model) // 执行语句
                        { // 开始代码块
                            self.sense_verify_failures = // 赋值 self.sense_verify_fai...
                                self.sense_verify_failures.saturating_add(1); // 执行语句
                            let limit = self.cfg.sense.verify_fail_limit.clamp(1, 20); // 绑定变量 limit
                            if self.sense_verify_failures >= limit { // 条件判断
                                self.push_sense_event(format!( // 调用 push_sense_event
                                    "连续 {} 次身份验证未通过，立即锁定", // 执行语句
                                    self.sense_verify_failures // 执行语句
                                )); // 执行语句
                                events.push(crate::sense_api::SenseEvent::VerificationFailed( // 执行语句
                                    self.sense_verify_failures, // 执行语句
                                )); // 执行语句
                            } else { // 否则分支
                                self.push_sense_event(format!( // 调用 push_sense_event
                                    "身份验证未通过（{}/{}），达到上限将立即锁屏", // 执行语句
                                    self.sense_verify_failures, limit // 执行语句
                                )); // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                        if let Some(d) = frame.verification.as_ref().filter(|d| d.verified) { // 模式匹配条件分支
                            events.push(crate::sense_api::SenseEvent::Face( // 执行语句
                                crate::sense_api::FaceHit { // 字段/参数 crate
                                    name: d.name.clone(), // 字段/参数 name
                                    similarity: d.similarity, // 字段/参数 similarity
                                    authorized: d.authorized, // 字段/参数 authorized
                                    enrolled: d.enrolled, // 字段/参数 enrolled
                                    verified: d.verified, // 字段/参数 verified
                                    intruder: d.intruder, // 字段/参数 intruder
                                }, // 结束代码块
                            )); // 执行语句
                        } else if locked { // 否则若满足条件
                            // 锁定态本轮没拿到可用结论：清掉过期的姓名提示。
                            events.push(crate::sense_api::SenseEvent::NoFace); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    // 预览纹理已经上传，检测结果之外的整帧像素无需继续保留。
                    frame.rgb = Arc::new(Vec::new()); // 赋值 frame.rgb
                    self.sense_latest = Some(frame); // 赋值 self.sense_latest
                } // 结束代码块
                crate::sense_api::camera::CamMsg::Status(text) => { // 匹配分支处理
                    self.sense_cam_status = text.clone(); // 赋值 self.sense_cam_status
                    self.sense_cam_error = None; // 赋值 self.sense_cam_error
                    self.push_sense_event(text); // 调用 push_sense_event
                } // 结束代码块
                crate::sense_api::camera::CamMsg::EnrollProgress { // 字段/参数 crate
                    name, // 传入或列举 name
                    samples, // 传入或列举 samples
                    needed, // 传入或列举 needed
                    pose, // 传入或列举 pose
                    hint, // 传入或列举 hint
                } => { // 匹配分支处理
                    match self.sense_enroll.as_mut() { // 模式匹配分支
                        Some(e) if e.name == name => { // 构造有值选项
                            e.samples = samples; // 赋值 e.samples
                            e.needed = needed; // 赋值 e.needed
                            e.pose = pose; // 赋值 e.pose
                            e.hint = hint.clone(); // 赋值 e.hint
                        } // 结束代码块
                        _ => { // 匹配分支处理
                            self.sense_enroll = Some(SenseEnrollUi { // 赋值 self.sense_enroll
                                name: name.clone(), // 字段/参数 name
                                samples, // 传入或列举 samples
                                needed, // 传入或列举 needed
                                pose, // 传入或列举 pose
                                hint: hint.clone(), // 字段/参数 hint
                            }); // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                    self.status = format!( // 赋值 self.status
                        "正在录入「{name}」：{samples}/{needed} · {} · {hint}", // 执行语句
                        pose.label() // 执行语句
                    ); // 执行语句
                } // 结束代码块
                crate::sense_api::camera::CamMsg::Enrolled { // 字段/参数 crate
                    name, // 传入或列举 name
                    embeddings, // 传入或列举 embeddings
                    thumbnail, // 传入或列举 thumbnail
                } => { // 匹配分支处理
                    let result = self // 绑定变量 result
                        .sense_gallery // 调用方法 sense_gallery
                        .write() // 调用方法 write
                        .map_err(|_| "人脸库锁失效".to_string()) // 错误处理与转换
                        .and_then(|mut gallery| { // 映射转换值
                            for (model, samples) in embeddings { // 遍历循环
                                gallery.upsert(&name, model, samples, Some(&thumbnail))?; // 错误向上传播
                            } // 结束代码块
                            Ok(()) // 返回成功结果
                        }); // 结束代码块
                    match result { // 模式匹配分支
                        Ok(()) => { // 返回成功结果
                            self.sync_face_config(); // 调用 sync_face_config
                            self.sense_enroll = None; // 赋值 self.sense_enroll
                            self.push_sense_event(format!( // 调用 push_sense_event
                                "已录入本地人脸：{name}（128 / 512 双模型）" // 执行语句
                            )); // 执行语句
                            self.status = format!("「{name}」已录入，128 / 512 双模型特征库已更新"); // 赋值 self.status
                        } // 结束代码块
                        Err(e) => { // 返回错误结果
                            self.sense_enroll = None; // 赋值 self.sense_enroll
                            self.push_sense_event(format!("保存人脸失败：{e}")); // 调用 push_sense_event
                            self.status = format!("保存人脸失败：{e}"); // 赋值 self.status
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                crate::sense_api::camera::CamMsg::EnrollFailed { // 字段/参数 crate
                    name, // 传入或列举 name
                    error, // 传入或列举 error
                } => { // 匹配分支处理
                    if self // 条件判断
                        .sense_enroll // 调用方法 sense_enroll
                        .as_ref() // 调用方法 as_ref
                        .map(|e| e.name == name) // 映射转换值
                        .unwrap_or(true) // 调用方法 unwrap_or
                    { // 开始代码块
                        self.sense_enroll = None; // 赋值 self.sense_enroll
                    } // 结束代码块
                    self.push_sense_event(format!("人脸录入失败：{error}")); // 调用 push_sense_event
                    self.status = format!("「{name}」录入失败：{error}"); // 赋值 self.status
                } // 结束代码块
                crate::sense_api::camera::CamMsg::ModelMissing(error) => { // 匹配分支处理
                    self.sense_model_error = Some(error.clone()); // 赋值 self.sense_model_error
                    self.push_sense_event(format!("人脸识别模型尚未就绪：{error}")); // 调用 push_sense_event
                    let has_faces = self // 绑定变量 has_faces
                        .sense_gallery // 调用方法 sense_gallery
                        .read() // 调用方法 read
                        .map(|g| { // 映射转换值
                            g.faces.iter().any(|face| { // 执行语句
                                wp_domain::domain::sense::model::ready(face.model) // 字段/参数 wp_domain
                                    && !face.embeddings.is_empty() // 执行语句
                            }) // 结束代码块
                        }) // 结束代码块
                        .unwrap_or(false); // 调用方法 unwrap_or
                    if has_faces && wp_domain::domain::sense::model::ready_all() { // 条件判断
                        // 模型刚出现（离线导入/下载完成），下一轮验证会自动加载。
                        self.sense_next_verify = Instant::now() + Duration::from_secs(2); // 赋值 self.sense_next_verify
                    } else if has_faces { // 否则若满足条件
                        for kind in wp_domain::domain::sense::model::missing() { // 遍历循环
                            self.request_sense_model_download(kind); // 调用 request_sense_model_download
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                crate::sense_api::camera::CamMsg::Failed(error) => { // 匹配分支处理
                    self.sense_cam_live = false; // 赋值 self.sense_cam_live
                    self.sense_enroll = None; // 赋值 self.sense_enroll
                    self.sense_cam_error = Some(error.clone()); // 赋值 self.sense_cam_error
                    self.sense_cam_status = error.clone(); // 赋值 self.sense_cam_status
                    self.sense_cam_retry_at = Instant::now() + Duration::from_secs(8); // 赋值 self.sense_cam_retry_at
                    self.push_sense_event(format!("摄像头不可用：{error}")); // 调用 push_sense_event
                    failed = true; // 赋值 failed
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if failed { // 条件判断
            self.sense_cam = None; // 赋值 self.sense_cam
        } // 结束代码块
        events // 执行语句
    } // 结束代码块

    /// 每帧推进感知：轮询采集线程、喂状态机、按现实情况补充「输入活动」。
    fn tick_sense(&mut self, ctx: &egui::Context) { // 定义函数 tick_sense
        let now = Instant::now(); // 绑定变量 now
        self.poll_sense_blur(); // 调用 poll_sense_blur
        if !self.cfg.sense.enable && self.sense_blur_rx.is_none() && self.sense_blurred { // 条件判断
            self.set_sense_blur(false); // 调用 set_sense_blur
        } // 结束代码块
        self.poll_sense_model(now); // 调用 poll_sense_model
        self.poll_sense_runtime(now); // 调用 poll_sense_runtime
        self.retry_sense_dependencies(now); // 调用 retry_sense_dependencies
        if self.sense_pending_tray_hide && !self.sense_lock_ui { // 条件判断
            self.sense_pending_tray_hide = false; // 赋值 self.sense_pending_tr...
            self.sense_pending_minimize = false; // 赋值 self.sense_pending_mi...
            self.hide_to_tray(ctx); // 调用 hide_to_tray
        } // 结束代码块
        if self.sense_pending_minimize && !self.sense_lock_ui { // 条件判断
            self.sense_pending_minimize = false; // 赋值 self.sense_pending_mi...
            #[cfg(windows)] // 条件编译属性
            unsafe { // 不安全代码块
                wp_infra_platform::platform::winhide::minimize(self.window_hwnd); // 字段/参数 wp_infra_platform
            } // 结束代码块
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)); // 执行语句
        } // 结束代码块
        if !self.cfg.sense.enable { // 条件判断
            self.stop_sense_camera(); // 调用 stop_sense_camera
            return; // 返回结果
        } // 结束代码块
        let was_live = self.sense_cam_live; // 绑定变量 was_live
        if was_live && self.sense_last_frame_at.elapsed() > Duration::from_secs(3) { // 条件判断
            self.sense_cam_live = false; // 赋值 self.sense_cam_live
            self.sense_cam_status = "摄像头超过 3 秒没有新画面；智能感知已暂停".to_string(); // 赋值 self.sense_cam_status
            self.push_sense_event( // 调用 push_sense_event
                "摄像头画面停滞，已暂停智能感知（不会改用键鼠空闲锁屏）".to_string(), // 执行语句
            ); // 执行语句
            let effects = self.sense.step( // 绑定变量 effects
                now, // 传入或列举 now
                &crate::sense_api::SenseEvent::CameraLost, // 执行语句
                &self.cfg.sense, // 执行语句
            ); // 执行语句
            self.handle_sense_effects(effects); // 调用 handle_sense_effects
            self.sense_next_verify = now + self.sense_verify_interval(); // 赋值 self.sense_next_verify
        } // 结束代码块
        self.ensure_sense_camera(); // 调用 ensure_sense_camera
        let camera_events = self.poll_sense_camera(ctx); // 绑定变量 camera_events
        let camera_live = self.sense_cam_live; // 绑定变量 camera_live
        // 应用锁屏自身也是全屏窗口。若把它当成“视频 / 游戏全屏”，锁屏后会
        // 停止请求身份验证，并丢弃验证结果，表现为人一直正对镜头也不自动解锁。
        let locked = matches!( // 绑定变量 locked
            self.sense.presence(), // 执行语句
            crate::sense_api::Presence::Locked // 字段/参数 crate
                | crate::sense_api::Presence::Stranger // 执行语句
        ); // 执行语句
        let fullscreen = self.cfg.sense.exempt_fullscreen // 绑定变量 fullscreen
            && !self.sense_lock_ui // 执行语句
            && !locked // 执行语句
            && crate::sense_api::foreground_fullscreen(); // 执行语句

        if camera_live && !was_live { // 条件判断
            // 摄像头刚连上：从这一刻重新计算第一个验证间隔，不做即时比对。
            self.sense_next_verify = now + self.sense_verify_interval(); // 赋值 self.sense_next_verify
            self.sense_last_verify = None; // 赋值 self.sense_last_verify
            self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
        } // 结束代码块

        if !camera_live { // 条件判断
            // 没有摄像头就不感知：取消可能存在的离开倒计时，绝不自动锁屏。
            let effects = self.sense.step( // 绑定变量 effects
                now, // 传入或列举 now
                &crate::sense_api::SenseEvent::CameraLost, // 执行语句
                &self.cfg.sense, // 执行语句
            ); // 执行语句
            self.handle_sense_effects(effects); // 调用 handle_sense_effects
            self.sense_next_verify = now + self.sense_verify_interval(); // 赋值 self.sense_next_verify
            self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
        } else { // 否则分支
            // 键鼠活动只用于在摄像头仍出帧时打断误判倒计时，
            // 绝不会在没有摄像头时充当锁屏依据。
            let interacting = ctx.input(|i| { // 绑定变量 interacting
                i.pointer.any_down() // 执行语句
                    || i.pointer.is_moving() // 执行语句
                    || !i.events.is_empty() // 执行语句
                    || i.key_down(egui::Key::Space) // 执行语句
            }); // 结束代码块
            if interacting { // 条件判断
                let effects = self.sense.step( // 绑定变量 effects
                    now, // 传入或列举 now
                    &crate::sense_api::SenseEvent::InputActivity, // 执行语句
                    &self.cfg.sense, // 执行语句
                ); // 执行语句
                self.handle_sense_effects(effects); // 调用 handle_sense_effects
            } // 结束代码块
            for ev in camera_events { // 遍历循环
                // 全屏视频 / 游戏 / 演示：不因离开或本轮人脸结果触发锁屏。
                if fullscreen { // 条件判断
                    match &ev { // 模式匹配分支
                        crate::sense_api::SenseEvent::NoFace => continue, // 匹配分支处理
                        crate::sense_api::SenseEvent::Face(hit) // 字段/参数 crate
                            if hit.verified => // 条件判断
                        { // 开始代码块
                            continue // 跳过本轮继续循环
                        } // 结束代码块
                        _ => {} // 匹配分支处理
                    } // 结束代码块
                } // 结束代码块
                let effects = self.sense.step(now, &ev, &self.cfg.sense); // 绑定变量 effects
                self.handle_sense_effects(effects); // 调用 handle_sense_effects
            } // 结束代码块
            self.maybe_request_sense_verify(now, fullscreen); // 调用 maybe_request_sense_verify
            let effects = self.sense.step( // 绑定变量 effects
                now, // 传入或列举 now
                &crate::sense_api::SenseEvent::Tick, // 执行语句
                &self.cfg.sense, // 执行语句
            ); // 执行语句
            self.handle_sense_effects(effects); // 调用 handle_sense_effects
        } // 结束代码块

        if self.sense_lock_apply { // 条件判断
            self.sense_lock_apply = false; // 赋值 self.sense_lock_apply
            self.enter_sense_lock_ui(ctx); // 调用 enter_sense_lock_ui
        } // 结束代码块
        if self.sense_unlock_apply { // 条件判断
            self.sense_unlock_apply = false; // 赋值 self.sense_unlock_apply
            self.leave_sense_lock_ui(ctx); // 调用 leave_sense_lock_ui
        } // 结束代码块
        if self.sense_lock_ui { // 条件判断
            // 锁屏界面需要快速响应人脸解锁。
            ctx.request_repaint_after(Duration::from_millis(100)); // 执行语句
        } else if camera_live { // 否则若满足条件
            // 500ms 一次即可覆盖 220–450ms 的分析节奏；不必以 10fps 空转。
            ctx.request_repaint_after(Duration::from_millis(250)); // 执行语句
        } else if self.cfg.sense.enable { // 否则若满足条件
            // 摄像头未就绪时只需在重试时间点醒来，避免无摄像头也每 500ms 重绘。
            let wait = self // 绑定变量 wait
                .sense_cam_retry_at // 调用方法 sense_cam_retry_at
                .saturating_duration_since(Instant::now()) // 调用方法 saturating_duration_since
                .clamp(Duration::from_secs(1), Duration::from_secs(8)); // 调用方法 clamp
            ctx.request_repaint_after(wait); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn enter_sense_lock_ui(&mut self, ctx: &egui::Context) { // 定义函数 enter_sense_lock_ui
        if self.sense_lock_ui { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.sense_pending_tray_hide = false; // 赋值 self.sense_pending_tr...
        self.sense_pending_minimize = false; // 赋值 self.sense_pending_mi...
        self.sense_lock_ui = true; // 赋值 self.sense_lock_ui
        let (prev_fullscreen, prev_minimized) = ctx.input(|i| { // 解构绑定变量
            let v = i.viewport(); // 绑定变量 v
            (v.fullscreen.unwrap_or(false), v.minimized.unwrap_or(false)) // 执行语句
        }); // 结束代码块
        self.sense_lock_prev_fullscreen = prev_fullscreen; // 赋值 self.sense_lock_prev_...
        self.sense_lock_prev_hidden = self.window_hidden; // 赋值 self.sense_lock_prev_...
        #[cfg(windows)] // 条件编译属性
        let os_minimized = // 绑定变量 os_minimized
            unsafe { wp_infra_platform::platform::winhide::is_minimized(self.window_hwnd) }; // 不安全代码块
        #[cfg(not(windows))] // 条件编译属性
        let os_minimized = false; // 绑定变量 os_minimized
        self.sense_lock_prev_minimized = prev_minimized || os_minimized; // 赋值 self.sense_lock_prev_...
        if self.window_hidden { // 条件判断
            self.show_window(ctx); // 调用 show_window
        } // 结束代码块
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true)); // 执行语句
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false)); // 执行语句
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true)); // 执行语句
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel( // 执行语句
            egui::WindowLevel::AlwaysOnTop, // 字段/参数 egui
        )); // 执行语句
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus); // 执行语句
    } // 结束代码块

    fn leave_sense_lock_ui(&mut self, ctx: &egui::Context) { // 定义函数 leave_sense_lock_ui
        if !self.sense_lock_ui { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.sense_lock_ui = false; // 赋值 self.sense_lock_ui
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen( // 执行语句
            self.sense_lock_prev_fullscreen, // 执行语句
        )); // 执行语句
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel( // 执行语句
            egui::WindowLevel::Normal, // 字段/参数 egui
        )); // 执行语句
        if self.sense_lock_prev_hidden { // 条件判断
            // 锁屏前主窗口在托盘里：解锁后回到托盘，不能把主界面留在桌面上
            // 变成一块“看起来像黑屏”的深色全屏窗口。
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false)); // 执行语句
            self.sense_pending_tray_hide = true; // 赋值 self.sense_pending_tr...
        } else if self.sense_lock_prev_minimized { // 否则若满足条件
            self.sense_pending_minimize = true; // 赋值 self.sense_pending_mi...
            self.status = "应用锁屏已解除（窗口已最小化）".to_string(); // 赋值 self.status
        } else { // 否则分支
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false)); // 执行语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus); // 执行语句
            self.status = "应用锁屏已解除".to_string(); // 赋值 self.status
        } // 结束代码块
        self.sense_lock_prev_hidden = false; // 赋值 self.sense_lock_prev_...
        self.sense_lock_prev_minimized = false; // 赋值 self.sense_lock_prev_...
    } // 结束代码块

    fn manual_unlock_sense(&mut self, ctx: &egui::Context) { // 定义函数 manual_unlock_sense
        let effects = self.sense.step( // 绑定变量 effects
            Instant::now(), // 执行语句
            &crate::sense_api::SenseEvent::ManualPresent, // 执行语句
            &self.cfg.sense, // 执行语句
        ); // 执行语句
        self.handle_sense_effects(effects); // 调用 handle_sense_effects
        if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
            cam.reset_tracking(); // 执行语句
        } // 结束代码块
        self.set_sense_blur(false); // 调用 set_sense_blur
        self.leave_sense_lock_ui(ctx); // 调用 leave_sense_lock_ui
        self.sense_last_verify = None; // 赋值 self.sense_last_verify
        self.sense_next_verify = Instant::now() + self.sense_verify_interval(); // 赋值 self.sense_next_verify
        self.sense_verify_failures = 0; // 赋值 self.sense_verify_fai...
        self.push_sense_event("手动解除应用锁屏".to_string()); // 调用 push_sense_event
    } // 结束代码块

    fn draw_sense_lock_overlay(&mut self, ctx: &egui::Context) { // 定义函数 draw_sense_lock_overlay
        let now = Instant::now(); // 绑定变量 now
        let st = self.sense.status(now); // 绑定变量 st
        let presence = st.presence; // 绑定变量 presence
        let enrolled_count = self // 绑定变量 enrolled_count
            .sense_gallery // 调用方法 sense_gallery
            .read() // 调用方法 read
            .map(|g| g.faces_for(self.cfg.sense.face_model).len()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let (title, subtitle, color) = match presence { // 解构绑定变量
            crate::sense_api::Presence::Stranger => ( // 匹配分支处理
                "检测到未授权人脸", // 执行语句
                "已录入本人出现时会自动解除；也可让未授权人员离开后手动解除", // 执行语句
                theme::danger(), // 字段/参数 theme
            ), // 结束代码块
            crate::sense_api::Presence::Locked => ( // 匹配分支处理
                "屏幕已锁定", // 执行语句
                if enrolled_count == 0 { // 条件判断
                    "本地人脸库为空，自动解锁已禁用；请手动解除后先录入人脸" // 执行语句
                } else if !wp_domain::domain::sense::model::ready(self.cfg.sense.face_model) { // 否则若满足条件
                    "人脸识别模型未下载，自动解锁不可用；请手动解除后下载或导入模型" // 执行语句
                } else if self.cfg.sense.auto_unlock && !self.cfg.sense.require_pin { // 否则若满足条件
                    "识别到已录入本人即自动解锁，无需保持；画面中的其他人脸不会阻止本人解锁" // 执行语句
                } else { // 否则分支
                    "自动解锁已关闭或要求 PIN；请手动解除" // 执行语句
                }, // 结束代码块
                theme::mint(), // 字段/参数 theme
            ), // 结束代码块
            crate::sense_api::Presence::Present if enrolled_count == 0 => ( // 匹配分支处理
                "屏幕已锁定", // 执行语句
                "本地人脸库为空，自动解锁已禁用；请手动解除后先录入人脸", // 执行语句
                theme::amber(), // 字段/参数 theme
            ), // 结束代码块
            _ => ("屏幕已锁定", "等待人脸识别…", theme::mint()), // 匹配分支处理
        }; // 结束代码块
        let mut unlock_clicked = false; // 声明可变变量 unlock_clicked
        egui::CentralPanel::default() // 字段/参数 egui
            .frame( // 调用方法 frame
                egui::Frame::none() // 字段/参数 egui
                    .fill(Color32::from_rgb(8, 10, 16)) // 调用方法 fill
                    .inner_margin(egui::Margin::symmetric(24.0, 28.0)), // 调用方法 inner_margin
            ) // 结束代码块
            .show(ctx, |ui| { // 调用方法 show
                ui.vertical_centered(|ui| { // 执行语句
                    ui.add_space((ui.available_height() * 0.12).min(110.0)); // 执行语句
                    let (r, _) = // 解构绑定变量
                        ui.allocate_exact_size(Vec2::splat(54.0), egui::Sense::hover()); // 执行语句
                    ui.painter() // 执行语句
                        .circle_filled(r.center(), 27.0, theme::accent_soft()); // 调用方法 circle_filled
                    ui.painter().text( // 执行语句
                        r.center(), // 执行语句
                        egui::Align2::CENTER_CENTER, // 字段/参数 egui
                        "锁", // 执行语句
                        egui::FontId::proportional(24.0), // 字段/参数 egui
                        color, // 传入或列举 color
                    ); // 执行语句
                    ui.add_space(14.0); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(title) // 执行语句
                            .size(28.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(Color32::WHITE), // 调用方法 color
                    ); // 执行语句
                    ui.add_space(6.0); // 执行语句
                    ui.label(RichText::new(subtitle).size(12.0).color(theme::subtext())); // 执行语句
                    ui.add_space(8.0); // 执行语句
                    ui_kit::status_pill( // 字段/参数 ui_kit
                        ui, // 传入或列举 ui
                        if self.sense_cam_live { // 条件判断
                            "摄像头已连接" // 执行语句
                        } else { // 否则分支
                            "摄像头未连接" // 执行语句
                        }, // 结束代码块
                        if self.sense_cam_live { // 条件判断
                            theme::mint() // 字段/参数 theme
                        } else { // 否则分支
                            theme::amber() // 字段/参数 theme
                        }, // 结束代码块
                    ); // 执行语句
                    ui.add_space(18.0); // 执行语句

                    let w = ui.available_width().min(440.0); // 绑定变量 w
                    ui.allocate_ui_with_layout( // 执行语句
                        Vec2::new(w, 260.0), // 执行语句
                        egui::Layout::top_down(egui::Align::Center), // 字段/参数 egui
                        |ui| { // 执行语句
                            ui.set_width(w); // 执行语句
                            ui_kit::camera_frame( // 字段/参数 ui_kit
                                ui, // 传入或列举 ui
                                250.0, // 执行语句
                                &ui_kit::CamFrame { // 执行语句
                                    label: if self.sense_cam_live { // 字段/参数 label
                                        "本地识别 · 画面不上传".to_string() // 执行语句
                                    } else { // 否则分支
                                        "等待摄像头".to_string() // 执行语句
                                    }, // 结束代码块
                                    present: matches!( // 字段/参数 present
                                        presence, // 传入或列举 presence
                                        crate::sense_api::Presence::Present // 字段/参数 crate
                                    ), // 结束代码块
                                    authorized: st // 字段/参数 authorized
                                        .face // 调用方法 face
                                        .as_ref() // 调用方法 as_ref
                                        .map(|f| f.enrolled) // 映射转换值
                                        .unwrap_or(false), // 调用方法 unwrap_or
                                    masked: self.cfg.sense.privacy_mask, // 字段/参数 masked
                                    live: self.sense_cam_live, // 字段/参数 live
                                    texture: self.sense_preview_tex.clone(), // 字段/参数 texture
                                    bbox: self // 字段/参数 bbox
                                        .sense_latest // 调用方法 sense_latest
                                        .as_ref() // 调用方法 as_ref
                                        .and_then(|f| f.detection.as_ref().map(|d| d.bbox)), // 映射转换值
                                    face_count: self // 字段/参数 face_count
                                        .sense_latest // 调用方法 sense_latest
                                        .as_ref() // 调用方法 as_ref
                                        .and_then(|f| { // 映射转换值
                                            f.detection.as_ref().map(|d| d.face_count) // 执行语句
                                        }) // 结束代码块
                                        .unwrap_or(0), // 调用方法 unwrap_or
                                    overlay: None, // 字段/参数 overlay
                                }, // 结束代码块
                            ); // 执行语句
                        }, // 结束代码块
                    ); // 执行语句
                    ui.add_space(12.0); // 执行语句
                    if let Some(face) = st.face.as_ref() { // 模式匹配条件分支
                        if face.enrolled { // 条件判断
                            ui.label( // 执行语句
                                RichText::new(format!( // 执行语句
                                    "已识别：{} · 相似度 {:.1}%", // 执行语句
                                    face.name, // 执行语句
                                    face.similarity * 100.0 // 执行语句
                                )) // 执行语句
                                .size(12.0) // 调用方法 size
                                .strong() // 调用方法 strong
                                .color(theme::mint()), // 调用方法 color
                            ); // 执行语句
                        } else if face.authorized { // 否则若满足条件
                            ui.label( // 执行语句
                                RichText::new("画面中有人脸，但本地人脸库为空，不会自动解锁") // 执行语句
                                    .size(12.0) // 调用方法 size
                                    .color(theme::amber()), // 调用方法 color
                            ); // 执行语句
                        } else { // 否则分支
                            ui.label( // 执行语句
                                RichText::new("未授权人脸不会被用于自动解锁") // 执行语句
                                    .size(12.0) // 调用方法 size
                                    .color(theme::danger()), // 调用方法 color
                            ); // 执行语句
                        } // 结束代码块
                    } else { // 否则分支
                        ui.label( // 执行语句
                            RichText::new("未检测到人脸") // 执行语句
                                .size(12.0) // 调用方法 size
                                .color(theme::faint()), // 调用方法 color
                        ); // 执行语句
                    } // 结束代码块
                    let unknown_faces = self // 绑定变量 unknown_faces
                        .sense_latest // 调用方法 sense_latest
                        .as_ref() // 调用方法 as_ref
                        .and_then(|f| f.detection.as_ref().map(|d| d.unknown_faces)) // 映射转换值
                        .unwrap_or(0); // 调用方法 unwrap_or
                    if unknown_faces > 0 { // 条件判断
                        ui.add_space(4.0); // 执行语句
                        ui.label( // 执行语句
                            RichText::new(format!( // 执行语句
                                "画面中还有 {unknown_faces} 张未授权人脸；本人出现时仍会解锁" // 执行语句
                            )) // 执行语句
                            .size(11.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::danger()), // 调用方法 color
                        ); // 执行语句
                    } // 结束代码块
                    ui.add_space(14.0); // 执行语句
                    if ui_kit::small_button(ui, "手动解除应用锁屏").clicked() { // 条件判断
                        unlock_clicked = true; // 赋值 unlock_clicked
                    } // 结束代码块
                    ui.add_space(10.0); // 执行语句
                    ui.label( // 执行语句
                        RichText::new( // 执行语句
                            "这是应用级锁屏，不是 Windows 安全桌面；如需系统级防护，请在锁屏策略中切换为 Win+L。", // 执行语句
                        ) // 结束代码块
                        .size(9.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                }); // 结束代码块
            }); // 结束代码块
        if unlock_clicked { // 条件判断
            self.manual_unlock_sense(ctx); // 调用 manual_unlock_sense
        } // 结束代码块
        ctx.request_repaint_after(Duration::from_millis(100)); // 执行语句
    } // 结束代码块

    /// 录入人脸时的居中取景层。
    ///
    /// 录入入口在「锁屏策略」页的卡片里，但用户真正需要盯的是镜头画面。
    /// 因此开始录入后，把实时画面和当前应完成的动作提到窗口正中，并用
    /// 半透明遮罩压暗其余界面，避免在设置页里找小预览、错过采样时机。
    fn draw_face_enroll_overlay(&mut self, ctx: &egui::Context) { // 定义函数 draw_face_enroll_overlay
        let Some(enroll) = self.sense_enroll.as_ref() else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let name = enroll.name.clone(); // 绑定变量 name
        let samples = enroll.samples; // 绑定变量 samples
        let needed = enroll.needed.max(1); // 绑定变量 needed
        let pose = enroll.pose; // 绑定变量 pose
        let hint = enroll.hint.clone(); // 绑定变量 hint
        let live = self.sense_cam_live; // 绑定变量 live
        let camera_status = self.sense_cam_status.clone(); // 绑定变量 camera_status
        let texture = self.sense_preview_tex.clone(); // 绑定变量 texture
        let bbox = self // 绑定变量 bbox
            .sense_latest // 调用方法 sense_latest
            .as_ref() // 调用方法 as_ref
            .and_then(|f| f.detection.as_ref().map(|d| d.bbox)); // 映射转换值
        let face_count = self // 绑定变量 face_count
            .sense_latest // 调用方法 sense_latest
            .as_ref() // 调用方法 as_ref
            .and_then(|f| f.detection.as_ref().map(|d| d.face_count)) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or

        let screen = ctx.screen_rect(); // 绑定变量 screen
        let compact = screen.width() < COMPACT_BREAK; // 绑定变量 compact
        let width = (screen.width() * if compact { 0.92 } else { 0.58 }) // 绑定变量 width
            .clamp(300.0_f32, 700.0_f32) // 调用方法 clamp
            .min((screen.width() - 28.0).max(280.0)); // 调用方法 min
        let max_height = (screen.height() - 48.0).max(360.0); // 绑定变量 max_height
        let preview_height = (width * 0.56) // 绑定变量 preview_height
            .clamp(190.0_f32, 380.0_f32) // 调用方法 clamp
            .min((max_height - 178.0).max(170.0)); // 调用方法 min
        let height = (preview_height + 178.0).min(max_height); // 绑定变量 height

        egui::Area::new(egui::Id::new("face_enroll_dim")) // 字段/参数 egui
            .order(egui::Order::Middle) // 调用方法 order
            .fixed_pos(screen.min) // 调用方法 fixed_pos
            .show(ctx, |ui| { // 调用方法 show
                let (rect, _) = // 解构绑定变量
                    ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag()); // 执行语句
                ui.painter() // 执行语句
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(150)); // 调用方法 rect_filled
            }); // 结束代码块

        let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape)); // 声明可变变量 cancel
        egui::Window::new("face_enroll_modal") // 字段/参数 egui
            .id(egui::Id::new("face_enroll_modal")) // 调用方法 id
            .order(egui::Order::Foreground) // 调用方法 order
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO) // 调用方法 anchor
            .fixed_size(Vec2::new(width, height)) // 调用方法 fixed_size
            .title_bar(false) // 调用方法 title_bar
            .resizable(false) // 调用方法 resizable
            .collapsible(false) // 调用方法 collapsible
            .movable(false) // 调用方法 movable
            .frame( // 调用方法 frame
                egui::Frame::none() // 字段/参数 egui
                    .fill(theme::card()) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
                    .rounding(Rounding::same(18.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: Vec2::new(0.0, 10.0), // 字段/参数 offset
                        blur: 36.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: Color32::from_black_alpha(100), // 字段/参数 color
                    }) // 结束代码块
                    .inner_margin(egui::Margin::symmetric(18.0, 16.0)), // 调用方法 inner_margin
            ) // 结束代码块
            .show(ctx, |ui| { // 调用方法 show
                ui.set_width((width - 36.0).max(240.0)); // 执行语句
                ui.horizontal(|ui| { // 执行语句
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover()); // 解构绑定变量
                    ui.painter() // 执行语句
                        .circle_filled(dot.center(), 5.0, theme::accent()); // 调用方法 circle_filled
                    ui.label( // 执行语句
                        RichText::new("人脸录入") // 执行语句
                            .size(15.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!("· {}", ellipsis(&name, 18))) // 执行语句
                            .size(13.0) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 执行语句
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        if ui_kit::small_button(ui, "取消").clicked() { // 条件判断
                            cancel = true; // 赋值 cancel
                        } // 结束代码块
                    }); // 结束代码块
                }); // 结束代码块
                ui.add_space(8.0); // 执行语句

                ui.horizontal(|ui| { // 执行语句
                    for (i, step) in crate::sense_api::camera::ENROLL_POSES // 遍历循环
                        .iter() // 调用方法 iter
                        .enumerate() // 调用方法 enumerate
                    { // 开始代码块
                        let done = i < samples.min(needed); // 绑定变量 done
                        let current = !done && i == samples.min(needed.saturating_sub(1)); // 绑定变量 current
                        let fill = if current { // 绑定变量 fill
                            theme::accent() // 字段/参数 theme
                        } else if done { // 否则若满足条件
                            ui_kit::with_alpha(theme::mint(), 28) // 字段/参数 ui_kit
                        } else { // 否则分支
                            theme::extreme() // 字段/参数 theme
                        }; // 结束代码块
                        let color = if current { // 绑定变量 color
                            Color32::WHITE // 执行语句
                        } else if done { // 否则若满足条件
                            theme::mint() // 字段/参数 theme
                        } else { // 否则分支
                            theme::faint() // 字段/参数 theme
                        }; // 结束代码块
                        egui::Frame::none() // 字段/参数 egui
                            .fill(fill) // 调用方法 fill
                            .rounding(Rounding::same(10.0)) // 调用方法 rounding
                            .inner_margin(egui::Margin::symmetric(8.0, 4.0)) // 调用方法 inner_margin
                            .show(ui, |ui| { // 调用方法 show
                                ui.label( // 执行语句
                                    RichText::new(step.label()).size(9.5).strong().color(color), // 执行语句
                                ); // 执行语句
                            }); // 结束代码块
                    } // 结束代码块
                }); // 结束代码块
                ui.add_space(8.0); // 执行语句

                let current = (samples + 1).min(needed); // 绑定变量 current
                let frame_rect = ui_kit::camera_frame( // 绑定变量 frame_rect
                    ui, // 传入或列举 ui
                    preview_height, // 传入或列举 preview_height
                    &ui_kit::CamFrame { // 执行语句
                        label: if live { // 字段/参数 label
                            "实时取景 · 本地推理".to_string() // 执行语句
                        } else { // 否则分支
                            "等待摄像头画面".to_string() // 执行语句
                        }, // 结束代码块
                        present: false, // 字段/参数 present
                        authorized: false, // 字段/参数 authorized
                        masked: false, // 字段/参数 masked
                        live, // 传入或列举 live
                        texture, // 传入或列举 texture
                        bbox, // 传入或列举 bbox
                        face_count, // 传入或列举 face_count
                        overlay: Some(ui_kit::CamOverlay { // 字段/参数 overlay
                            title: format!("第 {current}/{needed} 步 · {}", pose.label()), // 字段/参数 title
                            detail: hint.clone(), // 字段/参数 detail
                            progress: Some((samples, needed)), // 字段/参数 progress
                        }), // 执行语句
                    }, // 结束代码块
                ); // 执行语句

                // 动作提示直接叠在实时画面顶部，镜头里一眼可见。
                let action = pose.action(); // 绑定变量 action
                let galley = ui.painter().layout_no_wrap( // 绑定变量 galley
                    action.to_string(), // 执行语句
                    egui::FontId::proportional(18.0), // 字段/参数 egui
                    Color32::WHITE, // 执行语句
                ); // 执行语句
                let pill = egui::Rect::from_center_size( // 绑定变量 pill
                    egui::pos2(frame_rect.center().x, frame_rect.top() + 34.0), // 字段/参数 egui
                    Vec2::new(galley.size().x + 34.0, 40.0), // 执行语句
                ); // 执行语句
                ui.painter().rect_filled( // 执行语句
                    pill, // 传入或列举 pill
                    Rounding::same(20.0), // 执行语句
                    Color32::from_black_alpha(185), // 执行语句
                ); // 执行语句
                ui.painter().rect_stroke( // 执行语句
                    pill, // 传入或列举 pill
                    Rounding::same(20.0), // 执行语句
                    Stroke::new(1.2_f32, ui_kit::with_alpha(theme::accent(), 220)), // 执行语句
                ); // 执行语句
                ui.painter().galley( // 执行语句
                    egui::pos2( // 字段/参数 egui
                        pill.center().x - galley.size().x * 0.5, // 执行语句
                        pill.center().y - galley.size().y * 0.5, // 执行语句
                    ), // 结束代码块
                    galley, // 传入或列举 galley
                    Color32::WHITE, // 执行语句
                ); // 执行语句

                ui.add_space(8.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new(if live { // 执行语句
                        "按提示完成动作；采样成功后会自动进入下一步。".to_string() // 执行语句
                    } else if camera_status.is_empty() { // 否则若满足条件
                        "正在等待摄像头出帧，请检查设备连接与系统隐私授权。".to_string() // 执行语句
                    } else { // 否则分支
                        format!("正在等待摄像头出帧：{camera_status}") // 格式化字符串
                    }) // 结束代码块
                    .size(9.8) // 调用方法 size
                    .color(if live { theme::faint() } else { theme::amber() }), // 调用方法 color
                ); // 执行语句
                ui.add_space(6.0); // 执行语句
                let frac = samples as f32 / needed as f32; // 绑定变量 frac
                ui.add( // 执行语句
                    egui::ProgressBar::new(frac) // 字段/参数 egui
                        .desired_width(ui.available_width()) // 调用方法 desired_width
                        .fill(theme::accent()) // 调用方法 fill
                        .text(format!("{samples} / {needed} 个角度")), // 调用方法 text
                ); // 执行语句
            }); // 结束代码块

        if cancel { // 条件判断
            if let Some(cam) = self.sense_cam.as_ref() { // 模式匹配条件分支
                cam.cancel_enroll(); // 执行语句
            } // 结束代码块
            self.sense_enroll = None; // 赋值 self.sense_enroll
            self.sense_pending_enroll = None; // 赋值 self.sense_pending_en...
            self.status = "已取消人脸录入".to_string(); // 赋值 self.status
        } // 结束代码块
        // 摄像头线程大约 5–6 fps 出分析帧；录入时按 30 fps 重绘，
        // 画面和提示都不会因为设置页的 500ms 空闲刷新而卡顿。
        ctx.request_repaint_after(Duration::from_millis(33)); // 执行语句
    } // 结束代码块

    /// 硬件后台采样：只有硬件页可见且功能开启时才创建线程；离开硬件页立即
    /// 释放线程，避免在后台持续唤醒、读取注册表并跨进程调用 Aura COM。
    fn tick_hardware(&mut self, ctx: &egui::Context) { // 定义函数 tick_hardware
        // 托盘隐藏或最小化时硬件页不可见，同样不启动采样线程。
        self.adu_guard // 执行语句
            .update_cfg(self.cfg.armoury.adu_guard.clone()); // 调用方法 update_cfg
        let minimized = self.window_minimized(ctx); // 绑定变量 minimized
        if self.tab == Tab::AduGuard && !self.window_hidden && !minimized { // 条件判断
            ctx.request_repaint_after(Duration::from_secs(2)); // 执行语句
        } // 结束代码块
        let want = // 绑定变量 want
            self.cfg.armoury.enabled && self.tab.is_hardware() && !self.window_hidden && !minimized; // 执行语句
        if want { // 条件判断
            if self.armoury.is_none() { // 条件判断
                let w = crate::hw_api::ArmouryWorker::start( // 绑定变量 w
                    self.cfg.armoury.clone(), // 执行语句
                ); // 执行语句
                w.set_active(true); // 执行语句
                w.request_refresh(); // 执行语句
                self.armoury = Some(w); // 赋值 self.armoury
                self.armoury_active = true; // 赋值 self.armoury_active
            } // 结束代码块
            if let Some(w) = self.armoury.as_mut() { // 模式匹配条件分支
                w.poll(); // 执行语句
                w.update_cfg(self.cfg.armoury.clone()); // 执行语句
            } // 结束代码块
        } else if self.armoury.take().is_some() { // 否则若满足条件
            self.armoury_active = false; // 赋值 self.armoury_active
        } // 结束代码块
        if let Some(rx) = self.aura_apply_rx.as_ref() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok(())) => { // 返回成功结果
                    self.aura_apply_rx = None; // 赋值 self.aura_apply_rx
                    if self.aura_apply_pending { // 条件判断
                        self.aura_apply_pending = false; // 赋值 self.aura_apply_pending
                        let cfg = self.cfg.armoury.clone(); // 绑定变量 cfg
                        self.aura_apply_rx = Some( // 赋值 self.aura_apply_rx
                            crate::hw_api::aura::apply_async(cfg), // 字段/参数 crate
                        ); // 执行语句
                        self.aura_apply_msg = None; // 赋值 self.aura_apply_msg
                        self.status = "灯效配置已更新，正在按最新开关重新下发".to_string(); // 赋值 self.status
                    } else { // 否则分支
                        self.aura_apply_msg = Some((true, "灯效已按设备开关下发完成".to_string())); // 赋值 self.aura_apply_msg
                        self.status = "灯效已下发".to_string(); // 赋值 self.status
                    } // 结束代码块
                } // 结束代码块
                Ok(Err(e)) => { // 返回成功结果
                    self.aura_apply_rx = None; // 赋值 self.aura_apply_rx
                    self.aura_apply_pending = false; // 赋值 self.aura_apply_pending
                    self.aura_apply_msg = Some((false, e.clone())); // 赋值 self.aura_apply_msg
                    self.status = format!("灯效下发失败：{e}"); // 赋值 self.status
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    self.aura_apply_rx = None; // 赋值 self.aura_apply_rx
                    self.aura_apply_pending = false; // 赋值 self.aura_apply_pending
                    self.aura_apply_msg = Some((false, "下发线程异常退出".to_string())); // 赋值 self.aura_apply_msg
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Empty) => {} // 返回错误结果
            } // 结束代码块
        } // 结束代码块
        if let Some(rx) = self.keyboard_apply_rx.as_ref() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok(msg)) => { // 返回成功结果
                    self.keyboard_apply_rx = None; // 赋值 self.keyboard_apply_rx
                    if self.keyboard_reset_pending { // 条件判断
                        self.keyboard_reset_pending = false; // 赋值 self.keyboard_reset_p...
                        let mut sync_cfg = wp_domain::config::KeyboardCfg::default(); // 声明可变变量 sync_cfg
                        sync_cfg.enabled = self.cfg.armoury.keyboard.enabled; // 赋值 sync_cfg.enabled
                        sync_cfg.macros = std::mem::take(&mut self.cfg.armoury.keyboard.macros); // 赋值 sync_cfg.macros
                        sync_cfg.remaps = std::mem::take(&mut self.cfg.armoury.keyboard.remaps); // 赋值 sync_cfg.remaps
                        sync_cfg.advanced = std::mem::take(&mut self.cfg.armoury.keyboard.advanced); // 赋值 sync_cfg.advanced
                        sync_cfg.profiles = std::mem::take(&mut self.cfg.armoury.keyboard.profiles); // 赋值 sync_cfg.profiles
                        sync_cfg.active_profile = // 赋值 sync_cfg.active_profile
                            std::mem::take(&mut self.cfg.armoury.keyboard.active_profile); // 字段/参数 std
                        self.cfg.armoury.keyboard = sync_cfg; // 赋值 self.cfg.armoury.keyb...
                        self.cfg.save(); // 执行语句
                    } // 结束代码块
                    self.keyboard_apply_msg = Some((true, msg.clone())); // 赋值 self.keyboard_apply_msg
                    self.status = msg; // 赋值 self.status
                    if let Some(w) = self.armoury.as_ref() { // 模式匹配条件分支
                        w.request_refresh(); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                Ok(Err(e)) => { // 返回成功结果
                    self.keyboard_apply_rx = None; // 赋值 self.keyboard_apply_rx
                    self.keyboard_reset_pending = false; // 赋值 self.keyboard_reset_p...
                    self.keyboard_apply_msg = Some((false, e.clone())); // 赋值 self.keyboard_apply_msg
                    self.status = format!("键盘下发失败：{e}"); // 赋值 self.status
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    self.keyboard_apply_rx = None; // 赋值 self.keyboard_apply_rx
                    self.keyboard_reset_pending = false; // 赋值 self.keyboard_reset_p...
                    self.keyboard_apply_msg = Some((false, "键盘下发线程异常退出".to_string())); // 赋值 self.keyboard_apply_msg
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Empty) => {} // 返回错误结果
            } // 结束代码块
        } // 结束代码块
        if let Some(rx) = self.mouse_apply_rx.as_ref() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok(msg)) => { // 返回成功结果
                    self.mouse_apply_rx = None; // 赋值 self.mouse_apply_rx
                    if self.mouse_reset_pending { // 条件判断
                        self.mouse_reset_pending = false; // 赋值 self.mouse_reset_pending
                        let mut sync_cfg = wp_domain::config::MouseCfg::default(); // 声明可变变量 sync_cfg
                        sync_cfg.enabled = self.cfg.armoury.mouse.enabled; // 赋值 sync_cfg.enabled
                        // 出厂灯效为呼吸 5 秒（设备读数 2,4,2），与本地滑杆档位对齐。
                        sync_cfg.lighting_mode = 2; // 赋值 sync_cfg.lighting_mode
                        sync_cfg.lighting_slider = 1; // 赋值 sync_cfg.lighting_slider
                        sync_cfg.profiles = std::mem::take(&mut self.cfg.armoury.mouse.profiles); // 赋值 sync_cfg.profiles
                        sync_cfg.active_profile = // 赋值 sync_cfg.active_profile
                            std::mem::take(&mut self.cfg.armoury.mouse.active_profile); // 字段/参数 std
                        self.cfg.armoury.mouse = sync_cfg; // 赋值 self.cfg.armoury.mouse
                        self.cfg.save(); // 执行语句
                    } // 结束代码块
                    self.mouse_apply_msg = Some((true, msg.clone())); // 赋值 self.mouse_apply_msg
                    self.status = msg; // 赋值 self.status
                    if let Some(w) = self.armoury.as_ref() { // 模式匹配条件分支
                        w.request_refresh(); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                Ok(Err(e)) => { // 返回成功结果
                    self.mouse_apply_rx = None; // 赋值 self.mouse_apply_rx
                    self.mouse_reset_pending = false; // 赋值 self.mouse_reset_pending
                    self.mouse_apply_msg = Some((false, e.clone())); // 赋值 self.mouse_apply_msg
                    self.status = format!("鼠标下发失败：{e}"); // 赋值 self.status
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    self.mouse_apply_rx = None; // 赋值 self.mouse_apply_rx
                    self.mouse_reset_pending = false; // 赋值 self.mouse_reset_pending
                    self.mouse_apply_msg = Some((false, "鼠标下发线程异常退出".to_string())); // 赋值 self.mouse_apply_msg
                } // 结束代码块
                Err(std::sync::mpsc::TryRecvError::Empty) => {} // 返回错误结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn ui_web4k(&mut self, ui: &mut egui::Ui) { // 定义函数 ui_web4k
        // 函数 ui_web4k
        // 「预览 + 操作」常驻：点开大图后固定成独立区域（宽屏在右侧、窄屏在底部），
        // 主列的来源选择 / 工具条 / 网格各自滚动——上下滑动列表时预览与操作按钮始终存在，
        // 不会像以前那样随整页滚出屏幕、变成「一滑动就没了」。
        if let Some(id) = self.web_preview_id { // 模式匹配条件分支
            // 条件分支
            if self.compact { // 条件判断
                // 条件分支
                // 手机 / 窄屏：预览固定在底部。这里必须给面板一个明确高度——没有尺寸
                // 提示的底部面板会塌缩到默认行高（约 30pt），预览被裁成一条细缝，
                // 看起来就像「预览被壁纸遮挡」。按可用高度的 55% 取高，内部各自滚动。
                let sheet_h = (ui.available_height() * 0.55).clamp(200.0, 560.0); // 变量 sheet_h
                egui::TopBottomPanel::bottom("web_preview") // 调用 bottom
                    .resizable(false) // 语句
                    .exact_height(sheet_h) // 语句
                    .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(0.0, 6.0))) // 语句
                    .show_inside(ui, |ui| { // 调用方法 show_inside
                        // 语句
                        egui::ScrollArea::vertical() // 调用 vertical
                            .auto_shrink([false, false]) // 语句
                            .scroll_bar_visibility( // 调用方法 scroll_bar_visibility
                                egui::containers::scroll_area::ScrollBarVisibility::AlwaysVisible, // 字段/参数 egui
                            ) // 语句
                            .show(ui, |ui| self.ui_web_preview(ui, id)); // 语句
                    }); // 语句
            } else { // 否则分支
                // 语句
                // 笔记本窄屏时预览栏收窄，给左侧列表留出更多列。
                let narrow = is_narrow(ui.ctx()); // 变量 narrow
                let frac = if narrow { 0.30 } else { 0.34 }; // 变量 frac
                let max_w = if narrow { 380.0 } else { 460.0 }; // 变量 max_w
                let w = (ui.available_width() * frac).clamp(280.0, max_w); // 变量 w
                egui::SidePanel::right("web_preview") // 调用 right
                    .resizable(false) // 语句
                    .exact_width(w) // 语句
                    .frame(egui::Frame::none().inner_margin(egui::Margin { // 调用方法 frame
                        left: 12.0, // 字段/参数 left
                        right: 0.0, // 字段/参数 right
                        top: 0.0, // 字段/参数 top
                        bottom: 0.0, // 字段/参数 bottom
                    })) // 语句
                    .show_inside(ui, |ui| { // 调用方法 show_inside
                        // 语句
                        vscroll() // 调用 vscroll
                            .show(ui, |ui| self.ui_web_preview(ui, id)); // 语句
                    }); // 语句
            } // 块结束
        } // 块结束

        // 主列单独滚动：来源选择 / 工具条 / 网格自上而下一起滚动（不再嵌套独立滚动区）。
        // 滚动条常驻可见：点开预览 / 操作后主列依然能上下滑动，不会「一操作就没有了」。
        vscroll() // 调用 vscroll
            .show(ui, |ui| { // 调用方法 show
                // 语句
                self.ui_web4k_body(ui); // 语句
                ui.add_space(24.0); // 底部留白，最后一行不被状态栏贴边
            }); // 语句
    } // 块结束

    fn ui_web4k_body(&mut self, ui: &mut egui::Ui) { // 定义函数 ui_web4k_body
        // 函数 ui_web4k_body
        ui.horizontal(|ui| { // 执行语句
            ui.spacing_mut().item_spacing.x = 8.0; // 赋值 ui.spacing_mut().item...
            ui.label( // 执行语句
                RichText::new("CURATED WALLPAPER FEED") // 执行语句
                    .font(egui::FontId::monospace(8.5)) // 调用方法 font
                    .color(theme::glow()), // 调用方法 color
            ); // 执行语句
            ui.label( // 执行语句
                RichText::new("// MULTI-SOURCE · STATIC + LIVE") // 执行语句
                    .font(egui::FontId::monospace(8.5)) // 调用方法 font
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(2.0); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            ui.label( // 执行语句
                RichText::new("网上壁纸库") // 执行语句
                    .size(22.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 语句
            ui.add_space(8.0); // 语句
            chip(ui, "多站点汇总", theme::accent_soft(), theme::accent()); // 调用 chip
        }); // 语句
        ui.add_space(2.0); // 语句
        let note = "自动汇总多个壁纸站点的静态 / 动态壁纸：先选大类，关键词只搜索当前大类，分类 / 翻页统一浏览；封面可设为静态桌面 / 静态锁屏，也可下载静态原图；动态壁纸还支持下载 MP4 或直接「设为动态壁纸（MP4）」。"; // 绑定变量 note
        ui.label( // 执行语句
            // 语句
            RichText::new(note) // 调用 new
                .size(11.5) // 语句
                .color(theme::subtext()), // 语句
        ); // 块结束
        ui.add_space(8.0); // 语句

        // 静态 / 动态两大类 + 清晰度筛选 -------------------------------
        ui.horizontal_wrapped(|ui| { // 执行语句
            if segment(ui, !self.web_dynamic, "🖼 静态壁纸") { // 条件判断
                self.web_switch_kind(false); // 调用 web_switch_kind
            } // 结束代码块
            if segment(ui, self.web_dynamic, "🎬 动态壁纸") { // 条件判断
                self.web_switch_kind(true); // 调用 web_switch_kind
            } // 结束代码块
            ui.add_space(10.0); // 执行语句
            ui.label(RichText::new("清晰度").size(10.5).color(theme::subtext())); // 执行语句
            for (rf, label) in [ // 遍历循环
                (wp_domain::config::WebResFilter::All, "全部"), // 执行语句
                (wp_domain::config::WebResFilter::Uhd4k, "4K"), // 执行语句
                (wp_domain::config::WebResFilter::P1080, "1080P"), // 执行语句
            ] { // 执行语句
                if segment(ui, self.web_resolution == rf, label) { // 条件判断
                    self.web_switch_resolution(rf); // 调用 web_switch_resolution
                } // 结束代码块
            } // 结束代码块
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("静态与动态壁纸均支持按 1080P / 4K 区分筛选与下载") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(10.0); // 语句

        // 收藏 & 缓存工具 ------------------------------------------------
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            let fav_n = self.cfg.web_favorites.len(); // 变量 fav_n
            let fav_label = if self.web_only_fav { // 绑定变量 fav_label
                // 变量 fav_label
                format!("★ 收藏中（{fav_n}）") // 语句
            } else { // 否则分支
                // 语句
                format!("☆ 仅看收藏（{fav_n}）") // 语句
            }; // 块结束
            if segment(ui, self.web_only_fav, &fav_label) { // 条件判断
                // 条件分支
                self.web_only_fav = !self.web_only_fav; // 语句
                self.web_preview_id = None; // 语句
                self.web_preview_tex = None; // 语句
                self.web_preview_want = None; // 语句
                self.web_error = None; // 语句
                self.web_load(1); // 语句
                self.web_persist(); // 语句
            } // 块结束
            if ghost_button(ui, "清理缩略图缓存").clicked() { // 条件判断
                // 条件分支
                self.web_clear_cache(); // 语句
            } // 块结束
        }); // 语句
        ui.add_space(10.0); // 语句

        // 工具条：搜索 / 分类 / 分页 -------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 12.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                ui.set_min_width(ui.available_width()); // 执行语句
                // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("🔍").size(13.0).color(theme::subtext())); // 语句
                    let w = if self.compact { // 绑定变量 w
                        ui.available_width() - 160.0 // 执行语句
                    } else { // 否则分支
                        260.0 // 执行语句
                    }; // 变量 w
                    egui::Frame::none() // 调用 none
                        .fill(theme::extreme()) // 语句
                        .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
                        .rounding(Rounding::same(8.0)) // 语句
                        .inner_margin(egui::Margin::symmetric(9.0, 4.0)) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            ui.add( // 语句
                                egui::TextEdit::singleline(&mut self.web_query) // 调用 singleline
                                    .hint_text(if self.web_only_fav { // 调用 hint_text
                                        "在收藏中按标题筛选…" // 语句
                                    } else { // 语句
                                        "搜索关键词，如：风景 / 星空…" // 语句
                                    }) // 块结束
                                    .desired_width(w.max(120.0)) // 语句
                                    .frame(false), // 语句
                            ); // 块结束
                        }); // 语句
                    if primary_button(ui, "搜索").clicked() && !self.web_query.trim().is_empty() { // 条件判断
                        // 条件分支
                        self.web_search_active = true; // 语句
                        self.web_search_ids = // 赋值 self.web_search_ids
                            vec![None; wp_engine_wallpaper::provider::websrc::SOURCES.len()]; // 语句
                        if self.web_only_fav { // 条件判断
                            // 条件分支
                            self.web_persist(); // 语句
                        } // 块结束
                        self.web_load(1); // 语句
                    } // 块结束
                    if ghost_button(ui, "返回分类").clicked() { // 条件判断
                        // 条件分支
                        self.web_search_active = false; // 语句
                        self.web_search_ids = // 赋值 self.web_search_ids
                            vec![None; wp_engine_wallpaper::provider::websrc::SOURCES.len()]; // 语句
                        self.web_query.clear(); // 语句
                        self.web_load(1); // 语句
                    } // 块结束
                    if self.web_loading { // 条件判断
                        // 条件分支
                        chip(ui, "加载中…", theme::accent_soft(), theme::accent()); // 调用 chip
                        // 调用 chip
                    } // 块结束
                    if let Some(e) = self.web_error.clone() { // 模式匹配条件分支
                        // 条件分支
                        chip( // 调用 chip
                            ui, // 传入或列举 ui
                            &format!("失败：{}", ellipsis(&e, 22)), // 执行语句
                            theme::accent_soft(), // 字段/参数 theme
                            theme::accent(), // 字段/参数 theme
                        ); // 调用 chip
                        if ghost_button(ui, "重试").clicked() { // 条件判断
                            // 条件分支
                            self.web_load(self.web_page.max(1)); // 语句
                        } // 块结束
                    } // 块结束
                }); // 语句
                ui.add_space(8.0); // 语句
                if !self.web_only_fav { // 条件判断
                    // 条件分支
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        let cats = wp_engine_wallpaper::provider::websrc::merged_categories_for( // 绑定变量 cats
                            self.web_dynamic, // 执行语句
                            self.web_resolution, // 执行语句
                        ); // 变量 cats
                        let cur = cats // 绑定变量 cur
                            .get(self.web_category.min(cats.len().saturating_sub(1))) // 调用方法 get
                            .copied() // 调用方法 copied
                            .unwrap_or("全部"); // 变量 cur
                        ui.label(RichText::new("分类").size(10.5).color(theme::subtext())); // 执行语句
                        egui::ComboBox::from_id_salt("web_cat_combo") // 字段/参数 egui
                            .selected_text(RichText::new(cur).size(11.5)) // 调用方法 selected_text
                            .width(132.0) // 调用方法 width
                            .show_ui(ui, |ui| { // 调用方法 show_ui
                                for (i, c) in cats.iter().enumerate() { // 遍历循环
                                    if ui // 条件判断
                                        .selectable_label( // 调用方法 selectable_label
                                            self.web_category == i && !self.web_search_active, // 执行语句
                                            *c, // 执行语句
                                        ) // 结束代码块
                                        .clicked() // 调用方法 clicked
                                    { // 开始代码块
                                        self.web_category = i; // 赋值 self.web_category
                                        self.web_search_active = false; // 赋值 self.web_search_active
                                        self.web_search_ids = vec![ // 赋值 self.web_search_ids
                                                None; // 执行语句
                                                wp_engine_wallpaper::provider::websrc::SOURCES // 字段/参数 wp_engine_wallpaper
                                                    .len() // 调用方法 len
                                            ]; // 执行语句
                                        self.web_preview_id = None; // 赋值 self.web_preview_id
                                        self.web_preview_tex = None; // 赋值 self.web_preview_tex
                                        self.web_preview_want = None; // 赋值 self.web_preview_want
                                        self.web_load(1); // 调用 web_load
                                        ui.close_menu(); // 执行语句
                                    } // 结束代码块
                                } // 结束代码块
                            }); // 结束代码块
                        if self.web_search_active { // 条件判断
                            chip( // 调用 chip
                                ui, // 传入或列举 ui
                                &format!("汇总搜索：{}", ellipsis(&self.web_query, 14)), // 执行语句
                                theme::accent_soft(), // 字段/参数 theme
                                theme::accent(), // 字段/参数 theme
                            ); // 执行语句
                        } else { // 否则分支
                            ui.label( // 执行语句
                                RichText::new("切换分类会重新汇总全部站点") // 执行语句
                                    .size(10.0) // 调用方法 size
                                    .color(theme::faint()), // 调用方法 color
                            ); // 执行语句
                        } // 结束代码块
                    }); // 语句
                } // 块结束
                ui.add_space(8.0); // 语句
                if self.web_only_fav { // 条件判断
                    // 条件分支
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        chip( // 调用 chip
                            ui, // 传入或列举 ui
                            &format!("收藏 {} 条", self.cfg.web_favorites.len()), // 执行语句
                            theme::accent_soft(), // 字段/参数 theme
                            theme::accent(), // 字段/参数 theme
                        ); // 调用 chip
                        if self.web_search_active { // 条件判断
                            // 条件分支
                            chip( // 调用 chip
                                ui, // 传入或列举 ui
                                &format!("筛选：{}", ellipsis(&self.web_query, 16)), // 执行语句
                                theme::extreme(), // 字段/参数 theme
                                theme::text(), // 字段/参数 theme
                            ); // 调用 chip
                        } // 块结束
                    }); // 语句
                } else { // 否则分支
                    // 语句
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        if ghost_button(ui, "‹ 上一页").clicked() && self.web_page > 1 { // 条件判断
                            // 条件分支
                            self.web_load(self.web_page - 1); // 语句
                        } // 块结束
                        let page_label = format!("第 {} 页", self.web_page); // 变量 page_label
                        chip( // 调用 chip
                            // 调用 chip
                            ui,                   // 语句
                            &page_label,          // 语句
                            theme::accent_soft(), // 字段 theme
                            theme::accent(),      // 字段 theme
                        ); // 块结束
                        if ghost_button(ui, "下一页 ›").clicked() && self.web_has_more { // 条件判断
                            // 条件分支
                            self.web_load(self.web_page + 1); // 语句
                        } // 块结束
                        chip( // 调用 chip
                            // 调用 chip
                            ui,                                           // 语句
                            &format!("本页 {} 张", self.web_items.len()), // 语句
                            theme::extreme(),                             // 字段 theme
                            theme::text(),                                // 字段 theme
                        ); // 块结束
                        if self.web_search_active { // 条件判断
                            // 条件分支
                            chip( // 调用 chip
                                // 调用 chip
                                ui,                                                  // 语句
                                &format!("搜索：{}", ellipsis(&self.web_query, 16)), // 语句
                                theme::accent_soft(),                                // 字段 theme
                                theme::accent(),                                     // 字段 theme
                            ); // 块结束
                        } // 块结束
                        if ghost_button(ui, "刷新").clicked() { // 条件判断
                            // 条件分支
                            self.web_load(self.web_page.max(1)); // 语句
                        } // 块结束
                    }); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // 预览 + 操作已移到主列之外常驻渲染（见 ui_web4k），这里只渲染网格。
        let items = self.web_view_items(); // 变量 items
        if items.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(20.0); // 语句
            let msg = if self.web_loading { // 绑定变量 msg
                // 变量 msg
                "正在加载…" // 语句
            } else if self.web_only_fav { // 否则若满足条件
                // 语句
                if self.web_search_active { // 条件判断
                    // 条件分支
                    "收藏里没有匹配的条目" // 语句
                } else { // 否则分支
                    // 语句
                    "还没有收藏，点卡片上的 ☆ 即可添加" // 语句
                } // 块结束
            } else if self.web_resolution != wp_domain::config::WebResFilter::All { // 否则若满足条件
                "当前清晰度筛选下本页暂无匹配壁纸" // 执行语句
            } else { // 否则分支
                // 语句
                "没有结果，换个关键词或分类试试" // 语句
            }; // 块结束
            ui.label(RichText::new(msg).size(13.0).color(theme::subtext())); // 语句
            if !self.web_loading // 条件判断
                && self.web_resolution != wp_domain::config::WebResFilter::All // 执行语句
            { // 开始代码块
                ui.add_space(6.0); // 执行语句
                if ghost_button(ui, "切到「全部」清晰度").clicked() { // 条件判断
                    self.web_switch_resolution(wp_domain::config::WebResFilter::All); // 调用 web_switch_resolution
                } // 结束代码块
            } // 结束代码块
            return; // 返回
        } // 块结束

        // 网格：直接跟随整页滚动（不再嵌套独立滚动区，避免出现「滑动即消失」）。
        let avail = ui.available_width(); // 变量 avail
        let cols = grid_cols(avail, self.compact); // 变量 cols
        let cell_w = grid_cell_w(avail, self.compact); // 变量 cell_w
        let mut idx = 0usize; // 变量 idx
        while idx < items.len() { // 条件循环
            // 循环
            ui.horizontal(|ui| { // 执行语句
                // 语句
                for _ in 0..cols { // 遍历循环
                    // 循环
                    if idx >= items.len() { // 条件判断
                        // 条件分支
                        break; // 语句
                    } // 块结束
                    let it = items[idx].clone(); // 变量 it
                    self.web_card(ui, &it, cell_w); // 语句
                    idx += 1; // 语句
                } // 块结束
            }); // 语句
            ui.add_space(GAP); // 语句
        } // 块结束
    } // 块结束

    fn ui_web_preview(&mut self, ui: &mut egui::Ui, id: u64) { // 定义函数 ui_web_preview
        // 函数 ui_web_preview
        let view = self.web_view_items(); // 变量 view
        let item = view.iter().find(|i| i.uid() == id).cloned(); // 变量 item
        let fav = item.as_ref().map(|i| self.web_is_fav(i)).unwrap_or(false); // 变量 fav
        let pos = view.iter().position(|i| i.uid() == id); // 变量 pos
        let has_prev = matches!(pos, Some(p) if p > 0); // 变量 has_prev
        let has_next = matches!(pos, Some(p) if p + 1 < view.len()); // 变量 has_next
        let full = self.web_full.get(&id).cloned().flatten(); // 变量 full
        let src_idx = item.as_ref().map(|i| i.src).unwrap_or(0); // 变量 src_idx
        let tex = self.web_preview_tex.as_ref().map(|t| (t.id(), t.size())); // 变量 tex
        let busy = self.web_busy; // 变量 busy
        let mut pending_apply: Option<WebApply> = None; // 变量 pending_apply
        let mut close = false; // 变量 close
        let mut toggle_fav = false; // 变量 toggle_fav
        let mut toggle_playlist = false; // 变量 toggle_playlist

        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(16.0)) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.horizontal(|ui| { // 执行语句
                    ui.spacing_mut().item_spacing.x = 8.0; // 赋值 ui.spacing_mut().item...
                    ui.label( // 执行语句
                        RichText::new("PREVIEW // LIVE SURFACE") // 执行语句
                            .font(egui::FontId::monospace(8.0)) // 调用方法 font
                            .color(theme::glow()), // 调用方法 color
                    ); // 执行语句
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        ui.label( // 执行语句
                            RichText::new(format!("ID {id}")) // 执行语句
                                .font(egui::FontId::monospace(8.0)) // 调用方法 font
                                .color(theme::faint()), // 调用方法 color
                        ); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                let w = ui.available_width(); // 变量 w
                                              // 侧栏 / 底部常驻面板里给更紧凑的预览高度（窄屏尤其要省空间）。
                let frac = if self.compact { 0.24 } else { 0.42 }; // 变量 frac
                let h = preview_img_height(ui.ctx(), frac); // 变量 h
                let (rect, _) = // 调用 let
                    ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover()); // 语句
                { // 开始代码块
                    // 语句
                    let p = ui.painter(); // 变量 p
                    p.rect_filled(rect, Rounding::same(10.0), theme::extreme()); // 语句
                    match tex { // 模式匹配分支
                        // 分支匹配
                        Some((tid, ts)) => { // 构造有值选项
                            // 匹配分支
                            let tw = ts[0] as f32; // 变量 tw
                            let th = ts[1] as f32; // 变量 th
                            if tw > 0.0 && th > 0.0 { // 条件判断
                                // 条件分支
                                let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                let size = Vec2::new(tw * s, th * s); // 变量 size
                                let ir = egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                p.image( // 执行语句
                                    // 语句
                                    tid, // 语句
                                    ir,  // 语句
                                    egui::Rect::from_min_max( // 字段/参数 egui
                                        egui::pos2(0.0, 0.0), // 字段/参数 egui
                                        egui::pos2(1.0, 1.0), // 字段/参数 egui
                                    ), // 字段 egui
                                    Color32::WHITE, // 字段 Color32
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        None => { // 匹配分支处理
                            // 匹配分支
                            p.text( // 执行语句
                                // 语句
                                rect.center(),               // 语句
                                egui::Align2::CENTER_CENTER, // 字段 egui
                                if busy { // 条件判断
                                    "正在下载原图…" // 执行语句
                                } else { // 否则分支
                                    "正在准备…" // 执行语句
                                }, // 语句
                                egui::FontId::proportional(14.0), // 字段 egui
                                theme::subtext(),            // 字段 theme
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                } // 块结束
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    let title = item.as_ref().map(|i| i.title.clone()).unwrap_or_default(); // 变量 title
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(ellipsis(&title, 46)) // 执行语句
                            .size(13.5) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 字段 RichText
                    ); // 块结束
                    if let Some(f) = &full { // 模式匹配条件分支
                        // 条件分支
                        ui.label( // 执行语句
                            // 语句
                            RichText::new(format!( // 执行语句
                                // 调用 new
                                "#{} · {} KB", // 语句
                                f.id,          // 语句
                                std::fs::metadata(&f.path) // 字段/参数 std
                                    .map(|m| m.len() / 1024) // 映射转换值
                                    .unwrap_or(0)  // 语句
                            )) // 语句
                            .size(10.5) // 语句
                            .color(theme::subtext()), // 语句
                        ); // 块结束
                    } // 块结束
                    if item.as_ref().map(|i| i.is_video).unwrap_or(false) { // 条件判断
                        chip(ui, "🎬 动态壁纸", theme::accent(), Color32::WHITE); // 调用 chip
                    } else { // 否则分支
                        chip(ui, "🖼 静态壁纸", theme::extreme(), theme::text()); // 调用 chip
                    } // 结束代码块
                    let res_tag = full // 绑定变量 res_tag
                        .as_ref() // 调用方法 as_ref
                        .map(|f| f.resolution) // 映射转换值
                        .or_else(|| item.as_ref().map(|i| i.resolution)) // 调用方法 or_else
                        .unwrap_or(wp_domain::config::ResolutionTag::Unknown); // 调用方法 unwrap_or
                    if let Some(badge) = res_tag.badge(self.web_resolution) { // 模式匹配条件分支
                        let is_4k = matches!( // 绑定变量 is_4k
                            res_tag, // 传入或列举 res_tag
                            wp_domain::config::ResolutionTag::Uhd4k // 字段/参数 wp_domain
                                | wp_domain::config::ResolutionTag::Both1080And4k // 执行语句
                        ) && self.web_resolution // 执行语句
                            != wp_domain::config::WebResFilter::P1080; // 执行语句
                        let (bg, fg) = if is_4k { // 解构绑定变量
                            (theme::accent_soft(), theme::accent()) // 执行语句
                        } else { // 否则分支
                            (theme::extreme(), theme::text()) // 执行语句
                        }; // 结束代码块
                        chip(ui, badge, bg, fg); // 调用 chip
                    } // 结束代码块
                    if let Some(f) = &full { // 模式匹配条件分支
                        if let Some((dw, dh)) = // 模式匹配条件分支
                            wp_engine_wallpaper::wallpaper::thumbs::image_dimensions( // 字段/参数 wp_engine_wallpaper
                                &f.path, // 执行语句
                            ) // 结束代码块
                        { // 开始代码块
                            ui.label( // 执行语句
                                RichText::new(format!("{dw}×{dh}")) // 执行语句
                                    .size(10.5) // 调用方法 size
                                    .color(theme::subtext()), // 调用方法 color
                            ); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                }); // 语句
                ui.add_space(8.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if primary_button(ui, "设为静态桌面壁纸").clicked() { // 条件判断
                        // 条件分支
                        if full.is_some() { // 条件判断
                            // 条件分支
                            pending_apply = Some(WebApply::Wallpaper); // 语句
                        } else { // 否则分支
                            // 语句
                            self.web_pending = Some((id, WebApply::Wallpaper)); // 语句
                            self.web_prepare(id); // 语句
                        } // 块结束
                    } // 块结束
                    if ghost_button(ui, "设为静态锁屏").clicked() { // 条件判断
                        // 条件分支
                        if full.is_some() { // 条件判断
                            // 条件分支
                            pending_apply = Some(WebApply::Lock); // 语句
                        } else { // 否则分支
                            // 语句
                            self.web_pending = Some((id, WebApply::Lock)); // 语句
                            self.web_prepare(id); // 语句
                        } // 块结束
                    } // 块结束
                    let static_save_lbl = match full // 绑定变量 static_save_lbl
                        .as_ref() // 调用方法 as_ref
                        .map(|f| (f.url_4k.is_some(), f.url_1080.is_some())) // 映射转换值
                    { // 开始代码块
                        Some((true, true)) => { // 构造有值选项
                            if self.web_resolution // 条件判断
                                == wp_domain::config::WebResFilter::P1080 // 执行语句
                            { // 开始代码块
                                "下载静态原图 (1080P)" // 执行语句
                            } else { // 否则分支
                                "下载静态原图 (4K)" // 执行语句
                            } // 结束代码块
                        } // 结束代码块
                        Some((true, false)) => "下载静态原图 (4K)", // 构造有值选项
                        Some((false, true)) => "下载静态原图 (1080P)", // 构造有值选项
                        _ => "下载静态原图", // 匹配分支处理
                    }; // 结束代码块
                    if ghost_button(ui, static_save_lbl).clicked() { // 条件判断
                        // 条件分支
                        if full.is_some() { // 条件判断
                            // 条件分支
                            pending_apply = Some(WebApply::Save); // 语句
                        } else { // 否则分支
                            // 语句
                            self.web_pending = Some((id, WebApply::Save)); // 语句
                            self.web_prepare(id); // 语句
                        } // 块结束
                    } // 块结束
                    if let Some(f) = &full { // 模式匹配条件分支
                        if f.url_4k.is_some() && f.url_1080.is_some() { // 条件判断
                            let (alt_res, alt_lbl) = if self.web_resolution // 解构绑定变量
                                == wp_domain::config::WebResFilter::P1080 // 执行语句
                            { // 开始代码块
                                ( // 开始代码块
                                    wp_domain::config::WebResFilter::Uhd4k, // 字段/参数 wp_domain
                                    "切换 4K 原图", // 执行语句
                                ) // 结束代码块
                            } else { // 否则分支
                                ( // 开始代码块
                                    wp_domain::config::WebResFilter::P1080, // 字段/参数 wp_domain
                                    "切换 1080P 原图", // 执行语句
                                ) // 结束代码块
                            }; // 结束代码块
                            if ghost_button(ui, alt_lbl).clicked() { // 条件判断
                                self.web_resolution = alt_res; // 赋值 self.web_resolution
                                self.web_full.remove(&id); // 执行语句
                                self.web_preview_tex = None; // 赋值 self.web_preview_tex
                                self.web_preview_want = None; // 赋值 self.web_preview_want
                                self.web_pending = Some((id, WebApply::Save)); // 赋值 self.web_pending
                                self.web_prepare(id); // 调用 web_prepare
                                self.web_persist(); // 调用 web_persist
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                    if let Some(f) = &full { // 模式匹配条件分支
                        // 条件分支
                        if let (Some(url), Some(name)) = (f.video.clone(), f.video_name.clone()) { // 模式匹配条件分支
                            let active_is_4k = f.video_4k.as_deref() == Some(url.as_str()); // 绑定变量 active_is_4k
                            let active_tag = if active_is_4k { // 绑定变量 active_tag
                                "4K" // 执行语句
                            } else if f.video_1080.as_deref() == Some(url.as_str()) { // 否则若满足条件
                                "1080P" // 执行语句
                            } else { // 否则分支
                                "" // 执行语句
                            }; // 结束代码块
                            let dl_lbl = if active_tag.is_empty() { // 绑定变量 dl_lbl
                                "下载动态壁纸 MP4".to_string() // 执行语句
                            } else { // 否则分支
                                format!("下载 {active_tag} MP4") // 格式化字符串
                            }; // 结束代码块
                            let live_lbl = if active_tag.is_empty() { // 绑定变量 live_lbl
                                "设为动态壁纸（MP4）".to_string() // 执行语句
                            } else { // 否则分支
                                format!("设为 {active_tag} 动态壁纸") // 格式化字符串
                            }; // 结束代码块
                            // 条件分支
                            if primary_button(ui, &dl_lbl).clicked() { // 条件判断
                                // 条件分支
                                self.web_video_download( // 调用 web_video_download
                                    src_idx, // 传入或列举 src_idx
                                    url.clone(), // 执行语句
                                    name.clone(), // 执行语句
                                    WebVideoAfter::Save, // 执行语句
                                ); // 语句
                            } // 块结束
                              // 设为动态壁纸：已下载过就直接设置，否则先下载再自动设置。
                            if ghost_button(ui, &live_lbl).clicked() { // 条件判断
                                // 条件分支
                                let dest = self.web_save_dir_for(src_idx).join(&name); // 变量 dest
                                if dest.is_file() { // 条件判断
                                    // 条件分支
                                    self.with_mpv_or_download(AfterMpv::LiveWallpaper(dest)); // 调用 with_mpv_or_download
                                // 语句
                                } else { // 否则分支
                                    // 语句
                                    self.web_video_download( // 调用 web_video_download
                                        src_idx, // 传入或列举 src_idx
                                        url.clone(), // 执行语句
                                        name.clone(), // 执行语句
                                        WebVideoAfter::Live, // 执行语句
                                    ); // 语句
                                } // 块结束
                            } // 块结束
                              // 双分辨率动态壁纸（如 MotionBGs 4K）：直接给出另一档 MP4 的下载与设置按钮。
                            let alt_pair = if active_is_4k { // 绑定变量 alt_pair
                                f.video_1080 // 执行语句
                                    .clone() // 克隆数据
                                    .map(|u| (u, format!("{}_1080p.mp4", f.id), "1080P")) // 映射转换值
                            } else { // 否则分支
                                f.video_4k // 执行语句
                                    .clone() // 克隆数据
                                    .map(|u| (u, format!("{}_4k.mp4", f.id), "4K")) // 映射转换值
                            }; // 结束代码块
                            if let Some((alt_url, alt_name, alt_tag)) = alt_pair { // 模式匹配条件分支
                                if ghost_button(ui, &format!("下载 {alt_tag} MP4")).clicked() { // 条件判断
                                    self.web_video_download( // 调用 web_video_download
                                        src_idx, // 传入或列举 src_idx
                                        alt_url.clone(), // 执行语句
                                        alt_name.clone(), // 执行语句
                                        WebVideoAfter::Save, // 执行语句
                                    ); // 执行语句
                                } // 结束代码块
                                if ghost_button(ui, &format!("设为 {alt_tag} 动态壁纸")).clicked() // 条件判断
                                { // 开始代码块
                                    let dest = self.web_save_dir_for(src_idx).join(&alt_name); // 绑定变量 dest
                                    if dest.is_file() { // 条件判断
                                        self.with_mpv_or_download(AfterMpv::LiveWallpaper(dest)); // 调用 with_mpv_or_download
                                    } else { // 否则分支
                                        self.web_video_download( // 调用 web_video_download
                                            src_idx, // 传入或列举 src_idx
                                            alt_url, // 传入或列举 alt_url
                                            alt_name, // 传入或列举 alt_name
                                            WebVideoAfter::Live, // 执行语句
                                        ); // 执行语句
                                    } // 结束代码块
                                } // 结束代码块
                            } // 结束代码块
                            // 设为锁屏：Windows 锁屏只能设置静态图片，这里从视频截取一帧作为锁屏海报。
                            if ghost_button(ui, "设为静态锁屏帧").clicked() { // 条件判断
                                // 条件分支
                                let dest = self.web_save_dir_for(src_idx).join(&name); // 变量 dest
                                if dest.is_file() { // 条件判断
                                    // 条件分支
                                    self.with_mpv_or_download(AfterMpv::LockVideo(dest)); // 调用 with_mpv_or_download
                                // 语句
                                } else { // 否则分支
                                    // 语句
                                    self.web_video_download( // 调用 web_video_download
                                        src_idx, // 传入或列举 src_idx
                                        url.clone(), // 执行语句
                                        name.clone(), // 执行语句
                                        WebVideoAfter::Lock, // 执行语句
                                    ); // 语句
                                } // 块结束
                            } // 块结束
                              // 用「原视频」加入轮播：轮播轮到该条目时以 mpv 播放动态壁纸（Windows）。
                            let dest = self.web_save_dir_for(src_idx).join(&name); // 变量 dest
                            let in_pl = self.in_playlist(&dest); // 变量 in_pl
                            let lbl = if in_pl { // 绑定变量 lbl
                                "移出轮播(原视频)" // 执行语句
                            } else { // 否则分支
                                "＋ 轮播(原视频)" // 执行语句
                            }; // 变量 lbl
                            if ghost_button(ui, lbl).clicked() { // 条件判断
                                // 条件分支
                                if in_pl { // 条件判断
                                    // 条件分支
                                    self.remove_from_playlist(&dest); // 语句
                                } else if dest.is_file() { // 否则若满足条件
                                    // 条件分支
                                    self.add_to_playlist(&dest); // 语句
                                    self.status = "原视频已加入轮播清单".to_string(); // 赋值 self.status
                                // 语句
                                } else { // 否则分支
                                    // 语句
                                    self.web_video_download( // 调用 web_video_download
                                        src_idx, // 传入或列举 src_idx
                                        url.clone(), // 执行语句
                                        name.clone(), // 执行语句
                                        WebVideoAfter::Playlist, // 执行语句
                                    ); // 语句
                                } // 块结束
                            } // 块结束
                        } // 块结束
                    } // 块结束
                    if wp_engine_wallpaper::wallpaper::livewall::active_video().is_some() { // 条件判断
                        // 条件分支
                        if ghost_button(ui, "停止动态壁纸").clicked() { // 条件判断
                            // 条件分支
                            self.dispatch_live(LiveCmd::Stop); // 语句
                            self.status = "已停止动态壁纸".to_string(); // 语句
                        } // 块结束
                    } // 块结束
                    if self.web_video_active() { // 条件判断
                        // 条件分支
                        chip(ui, "动态壁纸下载中…", theme::accent_soft(), theme::accent()); // 调用 chip
                        // 调用 chip
                    } // 块结束
                    if self.mpv_dl_busy { // 条件判断
                        // 条件分支
                        chip(ui, "正在下载 mpv…", theme::accent_soft(), theme::accent()); // 调用 chip
                        // 调用 chip
                    } // 块结束
                    if let Some(it) = &item { // 模式匹配条件分支
                        // 条件分支
                        if ghost_button(ui, "打开图片页面").clicked() { // 条件判断
                            // 条件分支
                            open_url(&it.page); // 调用 open_url
                        } // 块结束
                    } // 块结束
                    if star_button(ui, fav) { // 条件判断
                        // 条件分支
                        toggle_fav = true; // 语句
                    } // 块结束
                    if let Some(f) = &full { // 模式匹配条件分支
                        // 条件分支
                        let in_pl = self.in_playlist(&f.path); // 变量 in_pl
                                                               // 封面原图加入轮播；动态条目另有「＋ 轮播(原视频)」按钮。
                        let lbl = if in_pl { // 绑定变量 lbl
                            "移出静态轮播(原图)" // 执行语句
                        } else { // 否则分支
                            "＋ 静态轮播(原图)" // 执行语句
                        }; // 变量 lbl
                        if ghost_button(ui, lbl).clicked() { // 条件判断
                            // 条件分支
                            toggle_playlist = true; // 语句
                        } // 块结束
                    } // 块结束
                    if ghost_button(ui, "‹ 上一张").clicked() && has_prev { // 条件判断
                        // 条件分支
                        self.web_step(&ui.ctx().clone(), -1); // 语句
                    } // 块结束
                    if ghost_button(ui, "下一张 ›").clicked() && has_next { // 条件判断
                        // 条件分支
                        self.web_step(&ui.ctx().clone(), 1); // 语句
                    } // 块结束
                    if ghost_button(ui, "关闭预览").clicked() { // 条件判断
                        // 条件分支
                        close = true; // 语句
                    } // 块结束
                    if full.is_none() { // 条件判断
                        // 条件分支
                        ui.label( // 执行语句
                            // 语句
                            RichText::new("原图下载中，完成后自动执行所选操作") // 调用 new
                                .size(10.5) // 语句
                                .color(theme::subtext()), // 语句
                        ); // 块结束
                    } // 块结束
                }); // 语句
            }); // 语句

        if toggle_fav { // 条件判断
            // 条件分支
            if let Some(it) = &item { // 模式匹配条件分支
                // 条件分支
                self.web_toggle_fav(it); // 语句
            } // 块结束
        } // 块结束
        if toggle_playlist { // 条件判断
            // 条件分支
            if let Some(f) = self.web_full.get(&id).cloned().flatten() { // 模式匹配条件分支
                // 条件分支
                if self.in_playlist(&f.path) { // 条件判断
                    // 条件分支
                    self.remove_from_playlist(&f.path); // 语句
                } else { // 否则分支
                    // 语句
                    self.add_to_playlist(&f.path); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        if close { // 条件判断
            // 条件分支
            self.web_preview_id = None; // 语句
            self.web_preview_tex = None; // 语句
            self.web_preview_want = None; // 语句
        } // 块结束
        if let Some(kind) = pending_apply { // 模式匹配条件分支
            // 条件分支
            if let Some(Some(f)) = self.web_full.get(&id).cloned() { // 模式匹配条件分支
                // 条件分支
                self.apply_web_full(kind, &f); // 语句
            } // 块结束
        } // 块结束
    } // 块结束

    fn web_card( // 定义函数 web_card
        &mut self, // 执行语句
        ui: &mut egui::Ui, // 字段/参数 ui
        it: &wp_engine_wallpaper::provider::websrc::Item, // 字段/参数 it
        cell_w: f32, // 字段/参数 cell_w
    ) { // 执行语句
        // 函数 web_card
        let referer = wp_engine_wallpaper::provider::websrc::SOURCES[it // 绑定变量 referer
            .src // 调用方法 src
            .min(wp_engine_wallpaper::provider::websrc::SOURCES.len() - 1)] // 调用方法 min
        .referer; // 变量 referer
        let img_h = (cell_w * 0.6).round().max(72.0); // 变量 img_h
        let selected = self.web_preview_id == Some(it.uid()); // 变量 selected
        let stroke = if selected { // 绑定变量 stroke
            // 变量 stroke
            Stroke::new(2.0_f32, theme::accent()) // 调用 new
        } else { // 否则分支
            // 语句
            Stroke::new(1.0_f32, theme::border()) // 调用 new
        }; // 块结束
        let inner = egui::Frame::none() // 变量 inner
            .fill(theme::card()) // 语句
            .stroke(stroke) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .inner_margin(egui::Margin::same(CARD_PAD + 2.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.vertical(|ui| { // 执行语句
                    // 语句
                    ui.set_min_width(cell_w); // 语句
                    ui.set_max_width(cell_w); // 语句
                    let (rect, resp) = // 调用 let
                        ui.allocate_exact_size(Vec2::new(cell_w, img_h), egui::Sense::click()); // 语句
                    if ui.is_rect_visible(rect) // 条件分支
                        && !self.web_thumbs.contains_key(&it.thumb) // 语句
                        && !self.web_thumb.is_requested(&it.thumb) // 执行语句
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.web_thumb.request(&it.thumb, referer); // 语句
                    } // 块结束
                    { // 开始代码块
                        // 语句
                        let painter = ui.painter(); // 变量 painter
                        painter.rect_filled(rect, Rounding::same(9.0), theme::extreme()); // 语句
                        match self.web_thumbs.get(&it.thumb) { // 模式匹配分支
                            // 分支匹配
                            Some(Some(tex)) => { // 构造有值选项
                                // 匹配分支
                                let ts = tex.size(); // 变量 ts
                                let tw = ts[0] as f32; // 变量 tw
                                let th = ts[1] as f32; // 变量 th
                                if tw > 0.0 && th > 0.0 { // 条件判断
                                    // 条件分支
                                    let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                    let size = Vec2::new(tw * s, th * s); // 变量 size
                                    let ir = egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                    painter.image( // 执行语句
                                        // 语句
                                        tex.id(), // 语句
                                        ir,       // 语句
                                        egui::Rect::from_min_max( // 字段/参数 egui
                                            egui::pos2(0.0, 0.0), // 字段/参数 egui
                                            egui::pos2(1.0, 1.0), // 字段/参数 egui
                                        ), // 字段 egui
                                        Color32::WHITE, // 字段 Color32
                                    ); // 块结束
                                } // 块结束
                            } // 块结束
                            Some(None) => { // 构造有值选项
                                // 匹配分支
                                painter.text( // 执行语句
                                    // 语句
                                    rect.center(),                    // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "无法加载",                       // 语句
                                    egui::FontId::proportional(12.0), // 字段 egui
                                    theme::subtext(),                 // 字段 theme
                                ); // 块结束
                            } // 块结束
                            None => { // 匹配分支处理
                                // 匹配分支
                                painter.text( // 执行语句
                                    // 语句
                                    rect.center(),                    // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "载入中…",                        // 语句
                                    egui::FontId::proportional(12.0), // 字段 egui
                                    theme::subtext(),                 // 字段 theme
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        if it.is_video { // 条件判断
                            // 条件分支
                            let badge = egui::Rect::from_min_size( // 绑定变量 badge
                                rect.left_top() + Vec2::new(6.0, 6.0), // 执行语句
                                Vec2::new(92.0, 20.0), // 执行语句
                            ); // 变量 badge
                            painter.rect_filled(badge, Rounding::same(9.0), theme::accent()); // 语句
                            painter.text( // 执行语句
                                badge.center(), // 执行语句
                                egui::Align2::CENTER_CENTER, // 字段/参数 egui
                                "▶ 动态壁纸", // 执行语句
                                egui::FontId::proportional(10.0), // 字段/参数 egui
                                Color32::WHITE, // 执行语句
                            ); // 语句
                        } // 块结束
                        if let Some(res_label) = it.resolution.badge(self.web_resolution) { // 模式匹配条件分支
                            let badge_w = if res_label.len() > 6 { 64.0 } else { 48.0 }; // 绑定变量 badge_w
                            let rbadge = egui::Rect::from_min_size( // 绑定变量 rbadge
                                egui::pos2(rect.right() - badge_w - 6.0, rect.top() + 6.0), // 字段/参数 egui
                                Vec2::new(badge_w, 20.0), // 执行语句
                            ); // 执行语句
                            let is_4k = matches!( // 绑定变量 is_4k
                                it.resolution, // 执行语句
                                wp_domain::config::ResolutionTag::Uhd4k // 字段/参数 wp_domain
                                    | wp_domain::config::ResolutionTag::Both1080And4k // 执行语句
                            ) && self.web_resolution // 执行语句
                                != wp_domain::config::WebResFilter::P1080; // 执行语句
                            let bg = if is_4k { // 绑定变量 bg
                                theme::accent() // 字段/参数 theme
                            } else { // 否则分支
                                Color32::from_rgba_unmultiplied(24, 30, 44, 210) // 执行语句
                            }; // 结束代码块
                            painter.rect_filled(rbadge, Rounding::same(9.0), bg); // 执行语句
                            painter.text( // 执行语句
                                rbadge.center(), // 执行语句
                                egui::Align2::CENTER_CENTER, // 字段/参数 egui
                                res_label, // 传入或列举 res_label
                                egui::FontId::proportional(10.0), // 字段/参数 egui
                                Color32::WHITE, // 执行语句
                            ); // 执行语句
                        } // 结束代码块
                        if resp.hovered() { // 条件判断
                            // 条件分支
                            painter.rect_filled( // 执行语句
                                rect, // 传入或列举 rect
                                Rounding::same(9.0), // 执行语句
                                Color32::from_black_alpha(70), // 执行语句
                            ); // 语句
                            let pill = // 绑定变量 pill
                                egui::Rect::from_center_size(rect.center(), Vec2::new(104.0, 30.0)); // 变量 pill
                            painter.rect_filled(pill, Rounding::same(15.0), theme::accent()); // 语句
                            painter.text( // 执行语句
                                // 语句
                                pill.center(),                    // 语句
                                egui::Align2::CENTER_CENTER,      // 字段 egui
                                "查看 / 操作",                    // 语句
                                egui::FontId::proportional(12.5), // 字段 egui
                                Color32::WHITE,                   // 字段 Color32
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                    if resp.hovered() { // 条件判断
                        // 条件分支
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
                        // 语句
                    } // 块结束
                    if resp.clicked() { // 条件判断
                        // 条件分支
                        let ctx = ui.ctx().clone(); // 变量 ctx
                        self.web_open_preview(&ctx, it.uid()); // 语句
                    } // 块结束
                    ui.add_space(8.0); // 语句
                    ui.add(egui::Label::new( // 执行语句
                        // 语句
                        RichText::new(ellipsis(&it.title, 18)) // 调用 new
                            .size(12.0) // 语句
                            .strong() // 语句
                            .color(theme::text()), // 语句
                    )); // 语句
                    ui.add_space(3.0); // 语句
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        egui::Frame::none() // 调用 none
                            .fill(theme::extreme()) // 语句
                            .rounding(Rounding::same(6.0)) // 语句
                            .inner_margin(egui::Margin::symmetric(7.0, 2.0)) // 语句
                            .show(ui, |ui| { // 调用方法 show
                                // 语句
                                ui.label( // 执行语句
                                    RichText::new(format!("#{}", it.id)) // 执行语句
                                        .size(9.5) // 调用方法 size
                                        .color(theme::subtext()), // 调用方法 color
                                ); // 语句
                            }); // 语句
                        let fav = self.web_is_fav(it); // 变量 fav
                        if star_button(ui, fav) { // 条件判断
                            // 条件分支
                            self.web_toggle_fav(it); // 语句
                        } // 块结束
                        if selected { // 条件判断
                            // 条件分支
                            ui.label(RichText::new("● 预览中").size(11.0).color(theme::accent())); // 执行语句
                            // 语句
                        } // 块结束
                    }); // 语句
                }); // 语句
            }); // 语句
        if inner.response.hovered() && !selected { // 条件判断
            // 条件分支
            ui.painter().rect_stroke( // 执行语句
                // 语句
                inner.response.rect,                   // 语句
                Rounding::same(14.0),                  // 字段 Rounding
                Stroke::new(1.5_f32, theme::accent()), // 字段 Stroke
            ); // 块结束
        } // 块结束
        if selected { // 条件判断
            theme::paint_rect_glow( // 字段/参数 theme
                ui.painter(), // 执行语句
                inner.response.rect, // 执行语句
                Rounding::same(14.0), // 执行语句
                theme::glow(), // 字段/参数 theme
                34, // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 块结束

    fn draw_header(&self, ctx: &egui::Context, actions: &mut Vec<Action>) { // 定义函数 draw_header
        // 函数 draw_header
        if self.compact && self.nav_from_mobile { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let (mx, my) = if self.compact { // 解构绑定变量
            // 调用 let
            (12.0, 9.0) // 语句
        } else if is_narrow(ctx) { // 否则若满足条件
            // 条件分支
            (14.0, 10.0) // 语句
        } else { // 否则分支
            // 语句
            (20.0, 13.0) // 语句
        }; // 块结束
        let glass = theme::material(theme::GlassLevel::Modal); // 绑定变量 glass
        let edge = if self.compact { 6.0 } else { 10.0 }; // 绑定变量 edge
        egui::TopBottomPanel::top("hdr") // 调用 top
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(glass.fill_bottom) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, glass.stroke)) // 调用方法 stroke
                    .rounding(Rounding::same(16.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: egui::vec2(0.0, 8.0), // 字段/参数 offset
                        blur: 30.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: glass.shadow, // 字段/参数 color
                    }) // 结束代码块
                    .outer_margin(egui::Margin { // 调用方法 outer_margin
                        left: edge, // 字段/参数 left
                        right: edge, // 字段/参数 right
                        top: if self.compact { 4.0 } else { 8.0 }, // 字段/参数 top
                        bottom: 3.0, // 字段/参数 bottom
                    }) // 结束代码块
                    // 顶部再叠加 Android 状态栏安全区，标题不再被状态栏遮挡。
                    .inner_margin(egui::Margin::symmetric(mx, my + self.safe_top)), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                let full = ui.max_rect(); // 变量 full
                theme::paint_noise(ui, full, glass.noise_alpha); // 字段/参数 theme
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    if !self.compact { // 条件判断
                        // 条件分支
                        if ghost_button(ui, "☰") // 条件判断
                            .on_hover_text("显示 / 隐藏侧栏") // 调用方法 on_hover_text
                            .clicked() // 调用方法 clicked
                        { // 开始代码块
                            // 条件分支
                            actions.push(Action::ToggleSidebar); // 语句
                        } // 块结束
                        ui.add_space(2.0); // 语句
                    } // 块结束
                      // Brand mark（中文说明）
                    let logo_size = if self.compact { 34.0 } else { 40.0 }; // 变量 logo_size
                    let (logo, _) = // 调用 let
                        ui.allocate_exact_size(egui::vec2(logo_size, logo_size), egui::Sense::hover()); // 语句
                    theme::paint_brand_plate(ui.painter(), logo, 12.0); // 字段/参数 theme
                    paint_brand(ui.painter(), logo); // 调用 paint_brand
                    if self.compact { // 条件判断
                        // 手机 / 窄窗：品牌文字会把页面名和主题按钮挤出屏幕，
                        // 这里只保留品牌图标，后面直接接当前页名。
                        ui.add_space(8.0); // 执行语句
                    } else { // 否则分支
                        ui.add_space(2.0); // 执行语句
                        ui.vertical(|ui| { // 执行语句
                            ui.label( // 执行语句
                                RichText::new("Wallpaper Studio") // 执行语句
                                    .size(18.0) // 调用方法 size
                                    .strong() // 调用方法 strong
                                    .color(theme::text()), // 调用方法 color
                            ); // 执行语句
                            ui.label( // 执行语句
                                RichText::new("桌面壁纸 · 固定与轮播") // 执行语句
                                    .size(11.0) // 调用方法 size
                                    .color(theme::subtext()), // 调用方法 color
                            ); // 执行语句
                        }); // 结束代码块
                        ui.add_space(10.0); // 执行语句
                    } // 结束代码块
                    // v3：顶栏主体是「一级分区 › 当前页」面包屑 + 本页说明。
                    ui.vertical(|ui| { // 执行语句
                        ui.horizontal(|ui| { // 执行语句
                            ui.spacing_mut().item_spacing.x = 5.0; // 赋值 ui.spacing_mut().item...
                            // 窄窗顶部空间紧张，只留页名；面包屑只在桌面上出现。
                            if !self.compact { // 条件判断
                                let code = if self.tab.is_global() { // 绑定变量 code
                                    "SYSTEM" // 执行语句
                                } else { // 否则分支
                                    section_code(self.tab.section()) // 调用 section_code
                                }; // 结束代码块
                                ui.label( // 执行语句
                                    RichText::new(format!("{code} //")) // 执行语句
                                        .font(egui::FontId::monospace(8.5)) // 调用方法 font
                                        .color(theme::accent()), // 调用方法 color
                                ); // 执行语句
                            } // 结束代码块
                            ui.label( // 执行语句
                                RichText::new(self.tab.mobile_title()) // 执行语句
                                    .size(if self.compact { 14.5 } else { 16.0 }) // 调用方法 size
                                    .strong() // 调用方法 strong
                                    .color(theme::text()), // 调用方法 color
                            ); // 执行语句
                        }); // 结束代码块
                        if !self.compact { // 条件判断
                            ui.label( // 执行语句
                                RichText::new(tab_subtitle(self.tab)) // 执行语句
                                    .size(10.5) // 调用方法 size
                                    .color(theme::faint()), // 调用方法 color
                            ); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
                    if !self.compact { // 条件判断
                        ui.add_space(8.0); // 执行语句
                        // 按一级分区给对应的状态胶囊（下面是二级页的细分状态）。
                        match self.tab.section() { // 模式匹配分支
                            Section::Sense => { // 匹配分支处理
                                let st = self.sense.status(Instant::now()); // 绑定变量 st
                                let (text, color) = match st.presence { // 解构绑定变量
                                    crate::sense_api::Presence::Present => { // 匹配分支处理
                                        ("保护中 · 在场", theme::mint()) // 执行语句
                                    } // 结束代码块
                                    crate::sense_api::Presence::Countdown => { // 匹配分支处理
                                        ("倒计时中", theme::amber()) // 执行语句
                                    } // 结束代码块
                                    crate::sense_api::Presence::Locked => { // 匹配分支处理
                                        ("已锁定", theme::subtext()) // 执行语句
                                    } // 结束代码块
                                    crate::sense_api::Presence::Stranger => { // 匹配分支处理
                                        ("陌生人锁定", theme::danger()) // 执行语句
                                    } // 结束代码块
                                    crate::sense_api::Presence::Unknown => { // 匹配分支处理
                                        if self.sense_cam_live { // 条件判断
                                            ("等待首帧", theme::faint()) // 执行语句
                                        } else if self.sense_cam_error.is_some() { // 否则若满足条件
                                            ("无摄像头 · 感知暂停", theme::faint()) // 执行语句
                                        } else { // 否则分支
                                            ("摄像头连接中", theme::faint()) // 执行语句
                                        } // 结束代码块
                                    } // 结束代码块
                                }; // 结束代码块
                                ui_kit::status_pill(ui, text, color); // 字段/参数 ui_kit
                                if self.sense_cam_live { // 条件判断
                                    ui_kit::badge( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        &format!( // 执行语句
                                            "验证失败 {}/{}", // 执行语句
                                            self.sense_verify_failures, // 执行语句
                                            self.cfg.sense.verify_fail_limit // 执行语句
                                        ), // 结束代码块
                                        theme::extreme(), // 字段/参数 theme
                                        theme::subtext(), // 字段/参数 theme
                                    ); // 执行语句
                                } else { // 否则分支
                                    ui_kit::badge( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        if self.sense_cam_error.is_some() { // 条件判断
                                            "摄像头未连接" // 执行语句
                                        } else { // 否则分支
                                            "摄像头连接中" // 执行语句
                                        }, // 结束代码块
                                        theme::extreme(), // 字段/参数 theme
                                        theme::subtext(), // 字段/参数 theme
                                    ); // 执行语句
                                } // 结束代码块
                                ui_kit::badge( // 字段/参数 ui_kit
                                    ui, // 传入或列举 ui
                                    &format!("今日已锁 {}", self.sense_stats.locked), // 执行语句
                                    theme::extreme(), // 字段/参数 theme
                                    theme::subtext(), // 字段/参数 theme
                                ); // 执行语句
                            } // 结束代码块
                            Section::Hardware => { // 匹配分支处理
                                if self.tab == Tab::Keyboard { // 条件判断
                                    let ready = self // 绑定变量 ready
                                        .armoury // 调用方法 armoury
                                        .as_ref() // 调用方法 as_ref
                                        .map(|w| w.snap_keyboard.health_ok()) // 映射转换值
                                        .unwrap_or(false); // 调用方法 unwrap_or
                                    ui_kit::status_pill( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        if ready { // 条件判断
                                            "键盘在线" // 执行语句
                                        } else { // 否则分支
                                            "键盘未连接" // 执行语句
                                        }, // 结束代码块
                                        if ready { theme::mint() } else { theme::amber() }, // 条件判断
                                    ); // 执行语句
                                    if let Some(kb) = self // 模式匹配条件分支
                                        .armoury // 调用方法 armoury
                                        .as_ref() // 调用方法 as_ref
                                        .map(|w| &w.snap_keyboard) // 映射转换值
                                        .filter(|k| k.health_ok()) // 按条件过滤
                                    { // 开始代码块
                                        ui_kit::badge( // 字段/参数 ui_kit
                                            ui, // 传入或列举 ui
                                            &format!("固件 {}", kb.firmware), // 执行语句
                                            theme::extreme(), // 字段/参数 theme
                                            theme::subtext(), // 字段/参数 theme
                                        ); // 执行语句
                                    } // 结束代码块
                                } else if self.tab == Tab::Mouse { // 否则若满足条件
                                    let ready = self // 绑定变量 ready
                                        .armoury // 调用方法 armoury
                                        .as_ref() // 调用方法 as_ref
                                        .map(|w| w.snap_mouse.health_ok()) // 映射转换值
                                        .unwrap_or(false); // 调用方法 unwrap_or
                                    ui_kit::status_pill( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        if ready { // 条件判断
                                            "鼠标在线" // 执行语句
                                        } else { // 否则分支
                                            "鼠标未连接" // 执行语句
                                        }, // 结束代码块
                                        if ready { theme::mint() } else { theme::amber() }, // 条件判断
                                    ); // 执行语句
                                    if let Some(ms) = self // 模式匹配条件分支
                                        .armoury // 调用方法 armoury
                                        .as_ref() // 调用方法 as_ref
                                        .map(|w| &w.snap_mouse) // 映射转换值
                                        .filter(|m| m.health_ok()) // 按条件过滤
                                    { // 开始代码块
                                        ui_kit::badge( // 字段/参数 ui_kit
                                            ui, // 传入或列举 ui
                                            &format!("HID {}", ms.hid_version), // 执行语句
                                            theme::extreme(), // 字段/参数 theme
                                            theme::subtext(), // 字段/参数 theme
                                        ); // 执行语句
                                    } // 结束代码块
                                } else { // 否则分支
                                    let ready = self // 绑定变量 ready
                                        .armoury // 调用方法 armoury
                                        .as_ref() // 调用方法 as_ref
                                        .map(|w| { // 映射转换值
                                            w.snap_aura // 执行语句
                                                .health // 调用方法 health
                                                .as_ref() // 调用方法 as_ref
                                                .map(|h| h.ok()) // 映射转换值
                                                .unwrap_or(false) // 调用方法 unwrap_or
                                        }) // 结束代码块
                                        .unwrap_or(false); // 调用方法 unwrap_or
                                    ui_kit::status_pill( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        if ready { // 条件判断
                                            "Aura 在线" // 执行语句
                                        } else { // 否则分支
                                            "Aura 不可用" // 执行语句
                                        }, // 结束代码块
                                        if ready { theme::mint() } else { theme::amber() }, // 条件判断
                                    ); // 执行语句
                                } // 结束代码块
                            } // 结束代码块
                            Section::Wallpaper => { // 匹配分支处理
                                let mode = if self.cfg.mode == Mode::Slideshow { // 绑定变量 mode
                                    "轮播" // 执行语句
                                } else { // 否则分支
                                    "固定" // 执行语句
                                }; // 结束代码块
                                let mode_chip = ui.add( // 绑定变量 mode_chip
                                    egui::Button::new( // 字段/参数 egui
                                        RichText::new(mode) // 执行语句
                                            .size(11.5) // 调用方法 size
                                            .strong() // 调用方法 strong
                                            .color(theme::accent()), // 调用方法 color
                                    ) // 结束代码块
                                    .fill(theme::accent_soft()) // 调用方法 fill
                                    .rounding(Rounding::same(20.0)) // 调用方法 rounding
                                    .min_size(egui::vec2(0.0, 22.0)), // 调用方法 min_size
                                ); // 执行语句
                                if mode_chip.clicked() { // 条件判断
                                    actions.push(Action::ToggleMode); // 执行语句
                                } // 结束代码块
                                mode_chip.on_hover_text(if self.cfg.mode == Mode::Slideshow { // 执行语句
                                    "点击切换为固定壁纸" // 执行语句
                                } else { // 否则分支
                                    "点击切换为轮播" // 执行语句
                                }); // 结束代码块
                                if self.cfg.mode == Mode::Slideshow { // 条件判断
                                    if self.cfg.running { // 条件判断
                                        chip(ui, "● 运行中", theme::accent_soft(), theme::ok()); // 调用 chip
                                    } else { // 否则分支
                                        chip(ui, "已暂停", theme::extreme(), theme::subtext()); // 调用 chip
                                    } // 结束代码块
                                } // 结束代码块
                            } // 结束代码块
                            Section::Music | Section::Video => { // 匹配分支处理
                                if self.media_state.active { // 条件判断
                                    let label = if self.media_state.paused { // 绑定变量 label
                                        "已暂停" // 执行语句
                                    } else { // 否则分支
                                        "正在播放" // 执行语句
                                    }; // 结束代码块
                                    ui_kit::status_pill( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        label, // 传入或列举 label
                                        if self.media_state.paused { // 条件判断
                                            theme::amber() // 字段/参数 theme
                                        } else { // 否则分支
                                            theme::mint() // 字段/参数 theme
                                        }, // 结束代码块
                                    ); // 执行语句
                                    ui_kit::badge( // 字段/参数 ui_kit
                                        ui, // 传入或列举 ui
                                        &format!( // 执行语句
                                            "{} / {}", // 执行语句
                                            crate::media_api::format_time( // 字段/参数 crate
                                                self.media_state.time // 执行语句
                                            ), // 结束代码块
                                            crate::media_api::format_time( // 字段/参数 crate
                                                self.media_state.duration // 执行语句
                                            ) // 结束代码块
                                        ), // 结束代码块
                                        theme::extreme(), // 字段/参数 theme
                                        theme::subtext(), // 字段/参数 theme
                                    ); // 执行语句
                                } else { // 否则分支
                                    ui_kit::status_pill(ui, "待播放", theme::faint()); // 字段/参数 ui_kit
                                } // 结束代码块
                            } // 结束代码块
                            Section::Remote => {
                                if self.remote.is_live() {
                                    ui_kit::status_pill(ui, "远控已连接", theme::mint());
                                } else if self.remote.is_connecting() {
                                    ui_kit::status_pill(ui, "正在连接…", theme::amber());
                                } else {
                                    ui_kit::status_pill(ui, "未连接", theme::faint());
                                }
                                if self.remote.share_running {
                                    ui_kit::badge(
                                        ui,
                                        "本机共享中",
                                        theme::accent_soft(),
                                        theme::accent(),
                                    );
                                }
                            }
                        } // 结束代码块
                    } // 结束代码块
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        // 语句
                        if self.compact { // 条件判断
                            // 条件分支
                            // Theme toggle lives in the header on mobile (the（中文说明：头部）
                            // sidebar, where it normally sits, is hidden).（中文说明）
                            let dark = self.cfg.theme == 1; // 绑定变量 dark
                            let (br, resp) = ui // 解构绑定变量
                                .allocate_exact_size(egui::vec2(38.0, 34.0), egui::Sense::click()); // 调用方法 allocate_exact_size
                            paint_theme_icon(ui.painter(), br, dark, theme::subtext()); // 调用 paint_theme_icon
                            if resp.on_hover_text("切换浅色 / 深色主题").clicked() { // 条件判断
                                actions.push(Action::ToggleTheme); // 执行语句
                            } // 结束代码块
                        } // 块结束
                    }); // 语句
                }); // 语句
                    // 顶部内高光：悬浮玻璃舱的边界。
                ui.painter().line_segment( // 执行语句
                    [ // 开始代码块
                        egui::pos2(full.left() + 18.0, full.top() + 1.0), // 字段/参数 egui
                        egui::pos2(full.right() - 18.0, full.top() + 1.0), // 字段/参数 egui
                    ], // 结束代码块
                    Stroke::new(1.0_f32, glass.highlight), // 执行语句
                ); // 执行语句
            }); // 语句
    } // 块结束

    /// 移动端详情页标题栏：返回按钮 + 页面标题，保持独立页面的方向感。
    fn draw_detail_header(&self, ui: &mut egui::Ui, title: &str) -> bool { // 定义函数 draw_detail_header
        let mut close = false; // 声明可变变量 close
        egui::Frame::none() // 字段/参数 egui
            .fill(theme::card()) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
            .rounding(Rounding::same(14.0)) // 调用方法 rounding
            .inner_margin(egui::Margin::symmetric(10.0, 8.0)) // 调用方法 inner_margin
            .show(ui, |ui| { // 调用方法 show
                ui.horizontal(|ui| { // 执行语句
                    if ghost_button(ui, "‹ 返回").clicked() { // 条件判断
                        close = true; // 赋值 close
                    } // 结束代码块
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        ui.label( // 执行语句
                            RichText::new(title) // 执行语句
                                .size(16.0) // 调用方法 size
                                .strong() // 调用方法 strong
                                .color(theme::text()), // 调用方法 color
                        ); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        ui.add_space(10.0); // 执行语句
        close // 执行语句
    } // 结束代码块

    /// 本地壁纸详情页：大图、文件信息、壁纸 / 锁屏 / 轮播操作集中在一页。
    fn ui_local_detail(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) -> bool { // 定义函数 ui_local_detail
        let Some(path) = self.detail_path.clone() else { // 绑定变量 Some
            return true; // 返回结果
        }; // 结束代码块
        if self.draw_detail_header(ui, "壁纸详情") { // 条件判断
            return true; // 返回结果
        } // 结束代码块

        let name = path // 绑定变量 name
            .file_name() // 调用方法 file_name
            .map(|s| s.to_string_lossy().to_string()) // 映射转换值
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        let is_video = wp_engine_wallpaper::wallpaper::thumbs::is_video_file(&path); // 绑定变量 is_video
        let is_current = self.current_path().as_deref() == Some(path.as_path()); // 绑定变量 is_current
        let tex = self // 绑定变量 tex
            .preview // 调用方法 preview
            .as_ref() // 调用方法 as_ref
            .filter(|(p, _)| *p == path) // 按条件过滤
            .map(|(_, t)| t.clone()); // 映射转换值
        let meta = std::fs::metadata(&path).ok(); // 绑定变量 meta

        egui::Frame::none() // 字段/参数 egui
            .fill(theme::card()) // 调用方法 fill
            .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
            .rounding(Rounding::same(16.0)) // 调用方法 rounding
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                offset: egui::vec2(0.0, 3.0), // 字段/参数 offset
                blur: 14.0, // 字段/参数 blur
                spread: 0.0, // 字段/参数 spread
                color: theme::shadow(), // 字段/参数 color
            }) // 结束代码块
            .inner_margin(egui::Margin::same(14.0)) // 调用方法 inner_margin
            .show(ui, |ui| { // 调用方法 show
                let width = ui.available_width(); // 绑定变量 width
                let height = preview_img_height(ui.ctx(), 0.46); // 绑定变量 height
                let (rect, _) = // 解构绑定变量
                    ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover()); // 执行语句
                let painter = ui.painter(); // 绑定变量 painter
                painter.rect_filled(rect, Rounding::same(12.0), theme::extreme()); // 执行语句
                match &tex { // 模式匹配分支
                    Some(tex) => { // 构造有值选项
                        let ts = tex.size(); // 绑定变量 ts
                        let tw = ts[0] as f32; // 绑定变量 tw
                        let th = ts[1] as f32; // 绑定变量 th
                        if tw > 0.0 && th > 0.0 { // 条件判断
                            let scale = (rect.width() / tw).min(rect.height() / th); // 绑定变量 scale
                            let ir = egui::Rect::from_center_size( // 绑定变量 ir
                                rect.center(), // 执行语句
                                Vec2::new(tw * scale, th * scale), // 执行语句
                            ); // 执行语句
                            painter.image( // 执行语句
                                tex.id(), // 执行语句
                                ir, // 传入或列举 ir
                                egui::Rect::from_min_max( // 字段/参数 egui
                                    egui::pos2(0.0, 0.0), // 字段/参数 egui
                                    egui::pos2(1.0, 1.0), // 字段/参数 egui
                                ), // 结束代码块
                                Color32::WHITE, // 执行语句
                            ); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    None => { // 匹配分支处理
                        painter.text( // 执行语句
                            rect.center(), // 执行语句
                            egui::Align2::CENTER_CENTER, // 字段/参数 egui
                            if is_video { // 条件判断
                                "▶ 正在准备预览…" // 执行语句
                            } else { // 否则分支
                                "正在加载预览…" // 执行语句
                            }, // 结束代码块
                            egui::FontId::proportional(14.0), // 字段/参数 egui
                            theme::subtext(), // 字段/参数 theme
                        ); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                ui.add_space(12.0); // 执行语句
                ui.label( // 执行语句
                    RichText::new(ellipsis(&name, 44)) // 执行语句
                        .size(16.0) // 调用方法 size
                        .strong() // 调用方法 strong
                        .color(theme::text()), // 调用方法 color
                ); // 执行语句
                ui.add_space(5.0); // 执行语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    if is_video { // 条件判断
                        chip(ui, "🎬 动态壁纸", theme::accent(), Color32::WHITE); // 调用 chip
                    } else { // 否则分支
                        chip(ui, "🖼 静态壁纸", theme::extreme(), theme::text()); // 调用 chip
                    } // 结束代码块
                    if is_current { // 条件判断
                        chip(ui, "当前壁纸", theme::ok(), Color32::WHITE); // 调用 chip
                    } // 结束代码块
                    if let Some(m) = &meta { // 模式匹配条件分支
                        chip( // 调用 chip
                            ui, // 传入或列举 ui
                            &format!("{:.1} MB", m.len() as f32 / 1024.0 / 1024.0), // 执行语句
                            theme::extreme(), // 字段/参数 theme
                            theme::subtext(), // 字段/参数 theme
                        ); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                if let Some(folder) = path.parent() { // 模式匹配条件分支
                    ui.add_space(7.0); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(ellipsis(&folder.display().to_string(), 58)) // 执行语句
                            .size(11.5) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
                ui.add_space(14.0); // 执行语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    if primary_button(ui, "设为壁纸").clicked() { // 条件判断
                        actions.push(Action::SetPath(path.clone())); // 执行语句
                    } // 结束代码块
                    if is_video && ghost_button(ui, "设为静态锁屏帧").clicked() { // 条件判断
                        actions.push(Action::LockVideo(path.clone())); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                ui.add_space(8.0); // 执行语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    let in_pl = self.in_playlist(&path); // 绑定变量 in_pl
                    let label = if in_pl { // 绑定变量 label
                        "移出轮播" // 执行语句
                    } else { // 否则分支
                        "+ 加入轮播" // 执行语句
                    }; // 结束代码块
                    if ghost_button(ui, label).clicked() { // 条件判断
                        if in_pl { // 条件判断
                            self.remove_from_playlist(&path); // 调用 remove_from_playlist
                        } else { // 否则分支
                            self.add_to_playlist(&path); // 调用 add_to_playlist
                            self.precache_live_posters(); // 调用 precache_live_posters
                        } // 结束代码块
                    } // 结束代码块
                    if ghost_button(ui, "打开目录").clicked() { // 条件判断
                        actions.push(Action::OpenFolder); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        ui.add_space(14.0); // 执行语句
        false // 布尔常量值
    } // 结束代码块

    /// 左侧两级导航：72px 一级分区栏 + 152px 二级子页栏。
    ///
    /// 一级只放「壁纸 / 硬件 / 智能感知」这类大块，二级放该块下的具体页面。
    /// 一级栏底部固定「设置 / 关于 / 主题」，它们不属于任何业务分区。
    fn section_visible(&self, section: Section) -> bool {
        self.cfg.sections.is_visible(section)
    }

    fn draw_sidebar(&mut self, ctx: &egui::Context) { // 定义函数 draw_sidebar
        if self.cfg.sidebar_hidden { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let section = self.tab.section(); // 绑定变量 section
        // 设置 / 关于不属于任何业务分区，打开时一级栏不高亮任何分区。
        let on_global = self.tab.is_global(); // 绑定变量 on_global
        let mut goto: Option<Tab> = None; // 声明可变变量 goto
        let mut new_section: Option<Section> = None; // 声明可变变量 new_section

        // ---- 一级：分区栏 -------------------------------------------------
        let rail_glass = theme::material(theme::GlassLevel::Modal); // 绑定变量 rail_glass
        egui::SidePanel::left("nav_sections") // 字段/参数 egui
            .resizable(false) // 调用方法 resizable
            .exact_width(86.0) // 调用方法 exact_width
            .frame( // 调用方法 frame
                egui::Frame::none() // 字段/参数 egui
                    .fill(rail_glass.fill_bottom) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, rail_glass.stroke)) // 调用方法 stroke
                    .rounding(Rounding::same(16.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: egui::vec2(0.0, 10.0), // 字段/参数 offset
                        blur: 32.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: rail_glass.shadow, // 字段/参数 color
                    }) // 结束代码块
                    .outer_margin(egui::Margin { // 调用方法 outer_margin
                        left: 10.0, // 字段/参数 left
                        right: 6.0, // 字段/参数 right
                        top: 2.0, // 字段/参数 top
                        bottom: 10.0, // 字段/参数 bottom
                    }) // 结束代码块
                    .inner_margin(egui::Margin::symmetric(0.0, 12.0)), // 调用方法 inner_margin
            ) // 结束代码块
            .show(ctx, |ui| { // 调用方法 show
                let r = ui.max_rect(); // 绑定变量 r
                theme::paint_noise(ui, r, rail_glass.noise_alpha); // 字段/参数 theme
                ui.vertical_centered(|ui| { // 执行语句
                    let (logo, _) = ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover()); // 解构绑定变量
                    ui.painter() // 执行语句
                        .rect_filled(logo, Rounding::same(11.0), theme::accent()); // 调用方法 rect_filled
                    paint_brand(ui.painter(), logo); // 调用 paint_brand
                }); // 结束代码块
                ui.add_space(12.0); // 执行语句
                for s in Section::ALL { // 遍历循环
                    if !self.section_visible(s) {
                        continue;
                    }
                    if section_button(ui, s, !on_global && section == s) { // 条件判断
                        new_section = Some(s); // 赋值 new_section
                    } // 结束代码块
                    ui.add_space(3.0); // 执行语句
                } // 结束代码块
                // 底部：全局工具页 + 主题 + 版本。
                egui::TopBottomPanel::bottom("nav_rail_foot") // 字段/参数 egui
                    .frame(egui::Frame::none().fill(Color32::TRANSPARENT)) // 调用方法 frame
                    .show_inside(ui, |ui| { // 调用方法 show_inside
                        ui.vertical_centered(|ui| { // 执行语句
                            let dark = self.cfg.theme == 1; // 绑定变量 dark
                            if theme_rail_button(ui, dark) { // 条件判断
                                self.cfg.theme = if dark { 0 } else { 1 }; // 赋值 self.cfg.theme
                            } // 结束代码块
                            ui.add_space(2.0); // 执行语句
                            ui.label( // 执行语句
                                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))) // 执行语句
                                    .size(8.0) // 调用方法 size
                                    .color(theme::faint()), // 调用方法 color
                            ); // 执行语句
                        }); // 结束代码块
                    }); // 结束代码块
            }); // 结束代码块

        // ---- 二级：子页栏 -------------------------------------------------
        let page_glass = theme::material(theme::GlassLevel::Modal); // 绑定变量 page_glass
        egui::SidePanel::left("nav_pages") // 字段/参数 egui
            .resizable(false) // 调用方法 resizable
            .exact_width(168.0) // 调用方法 exact_width
            .frame( // 调用方法 frame
                egui::Frame::none() // 字段/参数 egui
                    .fill(page_glass.fill_bottom) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, page_glass.stroke)) // 调用方法 stroke
                    .rounding(Rounding::same(16.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: egui::vec2(0.0, 10.0), // 字段/参数 offset
                        blur: 32.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: page_glass.shadow, // 字段/参数 color
                    }) // 结束代码块
                    .outer_margin(egui::Margin { // 调用方法 outer_margin
                        left: 0.0, // 字段/参数 left
                        right: 10.0, // 字段/参数 right
                        top: 2.0, // 字段/参数 top
                        bottom: 10.0, // 字段/参数 bottom
                    }) // 结束代码块
                    .inner_margin(egui::Margin::symmetric(10.0, 12.0)), // 调用方法 inner_margin
            ) // 结束代码块
            .show(ctx, |ui| { // 调用方法 show
                let r = ui.max_rect(); // 绑定变量 r
                theme::paint_noise(ui, r, page_glass.noise_alpha); // 字段/参数 theme
                if on_global { // 条件判断
                    ui.label( // 执行语句
                        RichText::new("工具") // 执行语句
                            .size(13.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.label( // 执行语句
                        RichText::new("全局设置 · 关于本程序") // 执行语句
                            .size(9.5) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                    ui.add_space(10.0); // 执行语句
                } else { // 否则分支
                    ui.label( // 执行语句
                        RichText::new(section.label()) // 执行语句
                            .size(13.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(section_hint(section)) // 执行语句
                            .size(9.5) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                    ui.add_space(10.0); // 执行语句
                    for t in section.children() { // 遍历循环
                        if matches!(*t, Tab::Keyboard | Tab::Mouse) // 条件判断
                            && self.tab != *t // 执行语句
                            && !self.hardware_tab_visible(*t) // 执行语句
                        { // 开始代码块
                            continue; // 跳过本轮继续循环
                        } // 结束代码块
                        if subpage_button(ui, *t, self.tab == *t) { // 条件判断
                            goto = Some(*t); // 赋值 goto
                        } // 结束代码块
                        ui.add_space(2.0); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                // 全局工具页常驻在二级栏底部，任何分区都能一键到。
                egui::TopBottomPanel::bottom("nav_pages_foot") // 字段/参数 egui
                    .frame(egui::Frame::none().fill(Color32::TRANSPARENT)) // 调用方法 frame
                    .show_inside(ui, |ui| { // 调用方法 show_inside
                        // 工具页已经在正文里时不重复列一遍。
                        if !on_global { // 条件判断
                            ui.add_space(4.0); // 执行语句
                            let (sep, _) = ui.allocate_exact_size( // 解构绑定变量
                                Vec2::new(ui.available_width(), 1.0), // 执行语句
                                egui::Sense::hover(), // 字段/参数 egui
                            ); // 执行语句
                            ui.painter() // 执行语句
                                .rect_filled(sep, Rounding::ZERO, theme::border()); // 调用方法 rect_filled
                            ui.add_space(6.0); // 执行语句
                        } // 结束代码块
                        for t in [Tab::Settings, Tab::About] { // 遍历循环
                            if subpage_button(ui, t, self.tab == t) { // 条件判断
                                goto = Some(t); // 赋值 goto
                            } // 结束代码块
                            ui.add_space(2.0); // 执行语句
                        } // 结束代码块
                    }); // 结束代码块
            }); // 结束代码块

        if let Some(s) = new_section { // 模式匹配条件分支
            if s != section || self.tab.is_global() { // 条件判断
                goto = Some(s.default_tab()); // 赋值 goto
            } // 结束代码块
        } // 结束代码块
        if let Some(t) = goto { // 模式匹配条件分支
            self.tab = t; // 赋值 self.tab
            self.detail_path = None; // 赋值 self.detail_path
            self.web_preview_id = None; // 赋值 self.web_preview_id
            self.web_preview_tex = None; // 赋值 self.web_preview_tex
            self.web_preview_want = None; // 赋值 self.web_preview_want
        } // 结束代码块
    } // 结束代码块

    /// Compact bottom navigation bar (phones/tablets, narrow windows).（中文说明：窗口、表）
    fn draw_bottom_nav(&mut self, ctx: &egui::Context) { // 定义函数 draw_bottom_nav
        // 函数 draw_bottom_nav
        if self.nav_from_mobile { // 条件判断
            return; // 返回结果
        } // 结束代码块
        egui::TopBottomPanel::bottom("mobilenav") // 调用 bottom
            // 底部叠加 Android 虚拟导航 / 手势条安全区，避免被系统栏遮挡。
            .exact_height(74.0 + self.safe_bottom) // 语句
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(theme::surface()) // 调用方法 fill
                    .stroke(Stroke::new( // 调用方法 stroke
                        1.0_f32, // 执行语句
                        theme::material(theme::GlassLevel::Modal).stroke, // 字段/参数 theme
                    )) // 执行语句
                    .rounding(Rounding::same(18.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: egui::vec2(0.0, 8.0), // 字段/参数 offset
                        blur: 26.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: theme::material(theme::GlassLevel::Modal).shadow, // 字段/参数 color
                    }) // 结束代码块
                    .outer_margin(egui::Margin { // 调用方法 outer_margin
                        left: 8.0, // 字段/参数 left
                        right: 8.0, // 字段/参数 right
                        top: 2.0, // 字段/参数 top
                        bottom: 8.0 + self.safe_bottom, // 字段/参数 bottom
                    }) // 结束代码块
                    .inner_margin(egui::Margin { // 调用方法 inner_margin
                        // 语句
                        left: 6.0,   // 字段 left
                        right: 6.0,  // 字段 right
                        top: 6.0,    // 字段 top
                        bottom: 6.0, // 字段 bottom
                    }), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                theme::paint_noise(ui, ui.max_rect(), 4); // 字段/参数 theme
                // 移动端底部是一级菜单：与桌面侧栏共用 Section::ALL，
                // 这样以后加音乐 / 视频等分区时，手机端不会漏项。
                // 「设置」是全局工具页，在底栏最右侧保留一个紧凑入口，
                // 不占一级菜单的位数，也不把音乐 / 视频挤出去。
                let items: Vec<Section> = Section::ALL
                    .into_iter()
                    .filter(|&s| self.section_visible(s))
                    .collect();
                let slots = items.len().max(1) as f32; // 变量 slots
                                                // 最右侧留一个紧凑工具位给「设置」，5 个一级菜单平分其余宽度。
                let tool_w = (ui.available_width() * 0.15).clamp(42.0, 54.0); // 绑定变量 tool_w
                let w = (ui.available_width() - tool_w) / slots; // 变量 w
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.spacing_mut().item_spacing.x = 0.0; // 语句
                                                           // 全局工具页打开时，一级菜单一个都不高亮。
                    let cur_section = if self.tab.is_global() { // 绑定变量 cur_section
                        None // 空选项值
                    } else { // 否则分支
                        Some(self.tab.section()) // 构造有值选项
                    }; // 结束代码块
                    for sec in items { // 遍历循环
                        // 循环
                        let selected = cur_section == Some(sec); // 绑定变量 selected
                        if bottom_nav_section_button(ui, sec, selected, w) { // 条件判断
                            // 条件分支
                            self.tab = sec.default_tab(); // 语句
                            self.nav_from_mobile = true; // 赋值 self.nav_from_mobile
                            self.detail_path = None; // 赋值 self.detail_path
                            self.web_preview_id = None; // 赋值 self.web_preview_id
                            self.web_preview_tex = None; // 赋值 self.web_preview_tex
                            self.web_preview_want = None; // 赋值 self.web_preview_want
                        } // 块结束
                    } // 块结束
                    if bottom_nav_button( // 条件判断
                        ui, // 传入或列举 ui
                        Tab::Settings, // 执行语句
                        "通用设置", // 执行语句
                        self.tab == Tab::Settings, // 执行语句
                        tool_w, // 传入或列举 tool_w
                    ) { // 执行语句
                        self.tab = Tab::Settings; // 赋值 self.tab
                        self.nav_from_mobile = true; // 赋值 self.nav_from_mobile
                        self.detail_path = None; // 赋值 self.detail_path
                        self.web_preview_id = None; // 赋值 self.web_preview_id
                        self.web_preview_tex = None; // 赋值 self.web_preview_tex
                        self.web_preview_want = None; // 赋值 self.web_preview_want
                    } // 结束代码块
                }); // 语句
            }); // 语句
    } // 块结束

    fn draw_status_bar(&self, ctx: &egui::Context) { // 定义函数 draw_status_bar
        // 函数 draw_status_bar
        let glass = theme::material(theme::GlassLevel::Soft); // 绑定变量 glass
        egui::TopBottomPanel::bottom("status") // 调用 bottom
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(theme::surface()) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, glass.stroke)) // 调用方法 stroke
                    .rounding(Rounding::same(12.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: egui::vec2(0.0, 4.0), // 字段/参数 offset
                        blur: 18.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: glass.shadow, // 字段/参数 color
                    }) // 结束代码块
                    .outer_margin(egui::Margin { // 调用方法 outer_margin
                        left: 10.0, // 字段/参数 left
                        right: 10.0, // 字段/参数 right
                        top: 2.0, // 字段/参数 top
                        bottom: 8.0, // 字段/参数 bottom
                    }) // 结束代码块
                    .inner_margin(egui::Margin::symmetric(18.0, 6.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                let r = ui.max_rect(); // 绑定变量 r
                theme::paint_noise(ui, r, glass.noise_alpha); // 字段/参数 theme
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    let healthy = !self.status.contains("失败") // 绑定变量 healthy
                        && !self.status.contains("错误") // 执行语句
                        && !self.status.contains("不可用"); // 执行语句
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), egui::Sense::hover()); // 解构绑定变量
                    let color = if healthy { // 绑定变量 color
                        theme::mint() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber() // 字段/参数 theme
                    }; // 结束代码块
                    ui.painter() // 执行语句
                        .circle_filled(dot.center(), 6.0, ui_kit::with_alpha(color, 34)); // 调用方法 circle_filled
                    ui.painter().circle_filled(dot.center(), 2.6, color); // 执行语句
                    ui.label( // 执行语句
                        RichText::new("SYS //") // 执行语句
                            .font(egui::FontId::monospace(8.5)) // 调用方法 font
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(&self.status) // 执行语句
                            .size(12.0) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 语句
                    if !self.compact { // 条件判断
                        // 条件分支
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                            // 语句
                            let hint = if self.hotkey.is_registered() { // 绑定变量 hint
                                // 变量 hint
                                format!("{} 后台 / 唤回", self.hotkey.label()) // 语句
                            } else { // 否则分支
                                // 语句
                                "全局快捷键不可用".to_string() // 语句
                            }; // 块结束
                            ui.label(RichText::new(hint).size(11.0).color(theme::subtext())); // 执行语句
                            // 语句
                        }); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
    } // 块结束

    /// 手机端功能页顶部：返回上一级 + 页面标题 + 主题切换，固定在屏幕顶部。
    fn draw_mobile_page_header(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool { // 定义函数 draw_mobile_page_header
        let mut back = false; // 声明可变变量 back
        let glass = theme::material(theme::GlassLevel::Modal); // 绑定变量 glass
        egui::TopBottomPanel::top("mobile_page_header") // 字段/参数 egui
            .frame( // 调用方法 frame
                egui::Frame::none() // 字段/参数 egui
                    .fill(glass.fill_bottom) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, glass.stroke)) // 调用方法 stroke
                    .rounding(Rounding::same(16.0)) // 调用方法 rounding
                    .shadow(egui::epaint::Shadow { // 调用方法 shadow
                        offset: egui::vec2(0.0, 8.0), // 字段/参数 offset
                        blur: 28.0, // 字段/参数 blur
                        spread: 0.0, // 字段/参数 spread
                        color: glass.shadow, // 字段/参数 color
                    }) // 结束代码块
                    .outer_margin(egui::Margin { // 调用方法 outer_margin
                        left: 6.0, // 字段/参数 left
                        right: 6.0, // 字段/参数 right
                        top: 4.0, // 字段/参数 top
                        bottom: 2.0, // 字段/参数 bottom
                    }) // 结束代码块
                    .inner_margin(egui::Margin { // 调用方法 inner_margin
                        left: 12.0, // 字段/参数 left
                        right: 12.0, // 字段/参数 right
                        top: 9.0 + self.safe_top, // 字段/参数 top
                        bottom: 9.0, // 字段/参数 bottom
                    }), // 执行语句
            ) // 结束代码块
            .show(ctx, |ui| { // 调用方法 show
                theme::paint_noise(ui, ui.max_rect(), glass.noise_alpha); // 字段/参数 theme
                ui.horizontal(|ui| { // 执行语句
                    if ghost_button(ui, "‹ 返回").clicked() { // 条件判断
                        back = true; // 赋值 back
                    } // 结束代码块
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        let dark = self.cfg.theme == 1; // 绑定变量 dark
                        let (br, resp) = // 解构绑定变量
                            ui.allocate_exact_size(egui::vec2(34.0, 32.0), egui::Sense::click()); // 执行语句
                        paint_theme_icon(ui.painter(), br, dark, theme::subtext()); // 调用 paint_theme_icon
                        if resp.on_hover_text("切换浅色 / 深色主题").clicked() { // 条件判断
                            actions.push(Action::ToggleTheme); // 执行语句
                        } // 结束代码块
                        ui.label( // 执行语句
                            RichText::new(self.tab.mobile_title()) // 执行语句
                                .size(17.0) // 调用方法 size
                                .strong() // 调用方法 strong
                                .color(theme::text()), // 调用方法 color
                        ); // 执行语句
                    }); // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        back // 执行语句
    } // 结束代码块

    fn draw_center(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) { // 定义函数 draw_center
        // 函数 draw_center
        let cx = if is_narrow(ctx) { 12.0 } else { 18.0 }; // 变量 cx
        egui::CentralPanel::default() // 调用 default
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(Color32::TRANSPARENT) // 极光背景由窗口后台层统一绘制
                    .inner_margin(egui::Margin::symmetric(cx, 14.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                theme::paint_hud_corners( // 字段/参数 theme
                    ui.painter(), // 执行语句
                    ui.max_rect().shrink(7.0), // 执行语句
                    theme::glow(), // 字段/参数 theme
                    16.0, // 执行语句
                ); // 执行语句
                // 桌面端给整页内容一张统一的底板。滚动区、媒体卡片和设置卡片
                // 都缩进到这块底板内部，不再直接铺满中央背景。
                let mut page_ui = page_body(ui, self.compact); // 声明可变变量 page_ui
                let ui = &mut page_ui; // 绑定变量 ui
                if self.compact && self.nav_from_mobile { // 条件判断
                    // 手机端功能页：底部已有留白，让最后一项不被贴边。
                    ui.add_space(4.0); // 执行语句
                } // 结束代码块
                // 移动端：进入一级菜单后的功能页（非首页）在内容区顶部给一条
                // 二级页签，否则侧栏收起后无法再切换分区内的其它页。
                // 桌面端由左侧二级栏承担，这里不重复。
                if self.compact && self.nav_from_mobile && !self.tab.is_global() { // 条件判断
                    let sec = self.tab.section(); // 绑定变量 sec
                    let kids = sec.children(); // 绑定变量 kids
                    if kids.len() > 1 && kids.contains(&self.tab) { // 条件判断
                        if let Some(t) = mobile_subtabs(ui, kids, self.tab) { // 模式匹配条件分支
                            self.tab = t; // 赋值 self.tab
                            self.detail_path = None; // 赋值 self.detail_path
                            self.web_preview_id = None; // 赋值 self.web_preview_id
                            self.web_preview_tex = None; // 赋值 self.web_preview_tex
                            self.web_preview_want = None; // 赋值 self.web_preview_want
                        } // 结束代码块
                        ui.add_space(10.0); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                match self.tab { // 模式匹配分支
                    Tab::Music => { // 匹配分支处理
                        self.ensure_media_scanned(crate::media_api::Kind::Audio) // 调用 ensure_media_scanned
                    } // 结束代码块
                    Tab::Video => { // 匹配分支处理
                        self.ensure_media_scanned(crate::media_api::Kind::Video); // 调用 ensure_media_scanned
                    } // 结束代码块
                    _ => {} // 匹配分支处理
                } // 结束代码块
                match self.tab { // 模式匹配分支
                    // 分支匹配
                    // 「网上壁纸库」页面自带滚动区域，单独渲染，避免嵌套滚动。
                    Tab::Web4k => { // 匹配分支处理
                        if self.compact && self.web_preview_id.is_some() { // 条件判断
                            let Some(id) = self.web_preview_id else { // 绑定变量 Some
                                return; // 返回结果
                            }; // 结束代码块
                            if self.draw_detail_header(ui, "壁纸详情") { // 条件判断
                                self.web_preview_id = None; // 赋值 self.web_preview_id
                                self.web_preview_tex = None; // 赋值 self.web_preview_tex
                                self.web_preview_want = None; // 赋值 self.web_preview_want
                            } else { // 否则分支
                                vscroll().show(ui, |ui| { // 调用 vscroll
                                    self.ui_web_preview(ui, id); // 调用 ui_web_preview
                                    ui.add_space(24.0); // 执行语句
                                }); // 结束代码块
                            } // 结束代码块
                        } else { // 否则分支
                            self.ui_web4k(ui); // 调用 ui_web4k
                        } // 结束代码块
                    } // 结束代码块
                    Tab::Music => { // 匹配分支处理
                        vscroll().show(ui, |ui| { // 调用 vscroll
                            self.ui_media( // 调用 ui_media
                                ui, // 传入或列举 ui
                                actions, // 传入或列举 actions
                                crate::media_api::Kind::Audio, // 字段/参数 crate
                            ); // 执行语句
                            ui.add_space(24.0); // 执行语句
                        }); // 结束代码块
                    } // 结束代码块
                    Tab::Video => { // 匹配分支处理
                        vscroll().show(ui, |ui| { // 调用 vscroll
                            self.ui_media( // 调用 ui_media
                                ui, // 传入或列举 ui
                                actions, // 传入或列举 actions
                                crate::media_api::Kind::Video, // 字段/参数 crate
                            ); // 执行语句
                            ui.add_space(24.0); // 执行语句
                        }); // 结束代码块
                    } // 结束代码块
                    Tab::MusicLibrary => { // 匹配分支处理
                        vscroll().show(ui, |ui| { // 调用 vscroll
                            self.ui_music_library(ui); // 调用 ui_music_library
                            ui.add_space(24.0); // 执行语句
                        }); // 结束代码块
                    } // 结束代码块
                    Tab::Live => { // 匹配分支处理
                        if self.compact {
                            vscroll().show(ui, |ui| {
                                self.ui_live(ui, actions);
                                ui.add_space(24.0);
                            });
                        } else {
                            // 桌面端影院式内嵌布局：不包外层滚动，确保视频舞台与子窗口严丝合缝。
                            self.ui_live(ui, actions);
                        }
                    } // 结束代码块
                    Tab::RemoteConnect if self.remote.is_live() => {
                        // 远控活跃会话使用铺满画布，不包外层滚动。
                        self.ui_remote(ui, actions);
                    }
                    // 移动端 / 窄窗：硬件四页不在移动端实现（没有 Aura COM 与设备
                    // 通道）。这里给一张说明卡，而不是灰掉假装存在。
                    Tab::Dashboard // 执行语句
                    | Tab::Devices // 执行语句
                    | Tab::Keyboard // 执行语句
                    | Tab::Mouse // 执行语句
                    | Tab::Lighting // 执行语句
                    | Tab::Fan // 执行语句
                    | Tab::AduGuard // 执行语句
                        if wp_infra_platform::platform::is_mobile() => // 条件判断
                    { // 开始代码块
                        vscroll().show(ui, |ui| { // 调用 vscroll
                            ui.add_space(8.0); // 执行语句
                            crate::pages_api::hardware::mobile_notice(ui, self.tab); // 字段/参数 crate
                            ui.add_space(24.0); // 执行语句
                        }); // 结束代码块
                    } // 结束代码块
                    // 其余页面统一包一层可垂直滚动区域，并在底部补留白。
                    _ => { // 匹配分支处理
                        // 语句
                        vscroll() // 调用 vscroll
                            .show(ui, |ui| { // 调用方法 show
                                // 语句
                                if self.compact // 条件判断
                                    && self.tab == Tab::Library // 执行语句
                                    && self.detail_path.is_some() // 执行语句
                                { // 开始代码块
                                    if self.ui_local_detail(ui, actions) { // 条件判断
                                        self.detail_path = None; // 赋值 self.detail_path
                                    } // 结束代码块
                                } else { // 否则分支
                                    match self.tab { // 模式匹配分支
                                        // 分支匹配
                                        Tab::Sense => self.ui_sense(ui, actions), // 智能感知
                                        Tab::Policy => self.ui_sense(ui, actions), // 锁屏策略
                                        Tab::Dashboard => self.ui_hardware(ui, actions), // 控制面板
                                        Tab::Devices => self.ui_hardware(ui, actions), // 设备
                                        Tab::Keyboard => self.ui_hardware(ui, actions), // ATK 键盘
                                        Tab::Mouse => self.ui_hardware(ui, actions), // 鼠标
                                        Tab::Lighting => self.ui_hardware(ui, actions), // 灯效
                                        Tab::Fan => self.ui_hardware(ui, actions), // Fan Xpert（匹配分支处理）
                                        Tab::AduGuard => self.ui_hardware(ui, actions), // ADU 句柄守护
                                        Tab::Library => self.ui_library(ui, actions),   // 匹配分支
                                        Tab::Slideshow => self.ui_slideshow(ui, actions), // 匹配分支
                                        Tab::Online => self.ui_online(ui), // 匹配分支
                                        Tab::Music | Tab::MusicLibrary | Tab::Video | Tab::Live => { // 匹配分支处理
                                        } // 已在上方单独渲染
                                        Tab::Settings => self.ui_settings(ui, actions), // 匹配分支
                                        Tab::WallpaperSettings => { // 匹配分支处理
                                            self.ui_wallpaper_settings(ui, actions) // 调用 ui_wallpaper_settings
                                        } // 结束代码块
                                        Tab::MusicSettings => self.ui_music_settings(ui, actions), // 匹配分支处理
                                        Tab::VideoSettings => self.ui_video_settings(ui, actions), // 匹配分支处理
                                        Tab::HardwareSettings => { // 匹配分支处理
                                            self.ui_hardware_settings(ui, actions) // 调用 ui_hardware_settings
                                        } // 结束代码块
                                        Tab::SenseSettings => self.ui_sense_settings(ui, actions), // 匹配分支处理
                                        Tab::RemoteConnect | Tab::RemoteHost | Tab::RemoteSettings => {
                                            self.ui_remote(ui, actions)
                                        }
                                        Tab::About => self.ui_about(ui), // 匹配分支
                                        Tab::Web4k => {}                 // 已在上面单独渲染
                                    } // 块结束
                                } // 结束代码块
                                ui.add_space(24.0); // 底部留白，最后一项不被状态栏贴边
                            }); // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
    } // 块结束

    fn ui_library(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_library
        // 函数 ui_library
        let folder = self // 变量 folder
            .cfg // 语句
            .folder // 语句
            .as_ref() // 语句
            .map(|p| p.display().to_string()) // 语句
            .unwrap_or_else(|| "（未选择文件夹）".to_string()); // 语句
        let total = self.images.len(); // 变量 total
                                       // 窄桌面（1024×768 等）虽然仍是侧栏布局，但内容区宽度不足以放下
                                       // 路径 + 四个按钮，这里提前切成两行，避免文字与按钮重叠。
        let tight = self.compact || is_narrow(ui.ctx()); // 绑定变量 tight
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 2.0), // 字段 offset
                blur: 10.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 13.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                let folder_hint = if tight { 30 } else { 54 }; // 变量 folder_hint
                                                               // Folder path chip (own row on compact, inline on desktop).（中文说明：路径）
                if tight { // 条件判断
                    // 条件分支
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        ui.label(RichText::new("📁").size(15.0).color(theme::accent())); // 语句
                        folder_chip(ui, &ellipsis(&folder, folder_hint)); // 调用 folder_chip
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        if primary_button(ui, "选择文件夹…").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::PickFolder); // 语句
                        } // 块结束
                        if ghost_button(ui, "全盘扫描").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::ScanAllDisks); // 语句
                        } // 块结束
                        if ghost_button(ui, "重新扫描").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        if ghost_button(ui, "打开目录").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::OpenFolder); // 语句
                        } // 块结束
                    }); // 语句
                } else { // 否则分支
                    // 语句
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        ui.label(RichText::new("📁").size(15.0).color(theme::accent())); // 语句
                        folder_chip(ui, &ellipsis(&folder, folder_hint)); // 调用 folder_chip
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                            // 语句
                            if primary_button(ui, "选择文件夹…").clicked() { // 条件判断
                                // 条件分支
                                actions.push(Action::PickFolder); // 语句
                            } // 块结束
                            if ghost_button(ui, "全盘扫描").clicked() { // 条件判断
                                // 条件分支
                                actions.push(Action::ScanAllDisks); // 语句
                            } // 块结束
                            if ghost_button(ui, "重新扫描").clicked() { // 条件判断
                                // 条件分支
                                actions.push(Action::Rescan); // 语句
                            } // 块结束
                            if ghost_button(ui, "打开目录").clicked() { // 条件判断
                                // 条件分支
                                actions.push(Action::OpenFolder); // 语句
                            } // 块结束
                        }); // 语句
                    }); // 语句
                } // 块结束
                ui.add_space(11.0); // 语句
                                    // Filters + search. On compact screens the checkboxes, the（中文说明：过滤、屏幕）
                                    // search field and the count chip each get their own row so（中文说明：获取）
                                    // nothing overflows the narrow viewport.（中文说明：端口）
                let only_label = if tight { // 绑定变量 only_label
                    "仅壁纸尺寸" // 执行语句
                } else { // 否则分支
                    "仅壁纸尺寸(≥1280×720)" // 执行语句
                }; // 变量 only_label
                let search_w = if tight { // 绑定变量 search_w
                    ui.available_width() - 24.0 // 执行语句
                } else { // 否则分支
                    210.0 // 执行语句
                }; // 变量 search_w
                if tight { // 条件判断
                    // 条件分支
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        let mut rc = self.cfg.recursive; // 变量 rc
                        if ui.checkbox(&mut rc, "包含子文件夹").changed() { // 条件判断
                            // 条件分支
                            self.cfg.recursive = rc; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        ui.add_space(8.0); // 语句
                        let mut wo = self.cfg.wallpaper_only; // 变量 wo
                        if ui.checkbox(&mut wo, only_label).changed() { // 条件判断
                            // 条件分支
                            self.cfg.wallpaper_only = wo; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(6.0); // 语句
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        ui.label(RichText::new("🔍").size(13.0).color(theme::subtext())); // 语句
                        search_field(ui, &mut self.cfg.search, search_w.max(120.0)); // 调用 search_field
                        // 调用 search_field
                    }); // 语句
                    ui.add_space(6.0); // 语句
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        chip( // 调用 chip
                            // 调用 chip
                            ui,                        // 语句
                            &format!("共 {total} 张"), // 语句
                            theme::accent_soft(),      // 字段 theme
                            theme::accent(),           // 字段 theme
                        ); // 块结束
                        if self.scanning { // 条件判断
                            // 条件分支
                            chip(ui, "扫描中…", theme::accent_soft(), theme::accent()); // 调用 chip
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                } else { // 否则分支
                    // 语句
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        let mut rc = self.cfg.recursive; // 变量 rc
                        if ui.checkbox(&mut rc, "包含子文件夹").changed() { // 条件判断
                            // 条件分支
                            self.cfg.recursive = rc; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        ui.add_space(8.0); // 语句
                        let mut wo = self.cfg.wallpaper_only; // 变量 wo
                        if ui // 条件分支
                            .checkbox(&mut wo, only_label) // 语句
                            .on_hover_text("过滤掉图标、小图、竖图等不适合做壁纸的图片") // 语句
                            .changed() // 调用方法 changed
                        // 语句
                        { // 开始代码块
                            // 语句
                            self.cfg.wallpaper_only = wo; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        ui.add_space(8.0); // 语句
                        ui.label(RichText::new("🔍").size(13.0).color(theme::subtext())); // 语句
                        search_field(ui, &mut self.cfg.search, search_w); // 调用 search_field
                        ui.add_space(8.0); // 语句
                        chip( // 调用 chip
                            // 调用 chip
                            ui,                        // 语句
                            &format!("共 {total} 张"), // 语句
                            theme::accent_soft(),      // 字段 theme
                            theme::accent(),           // 字段 theme
                        ); // 块结束
                        if self.scanning { // 条件判断
                            // 条件分支
                            chip(ui, "扫描中…", theme::accent_soft(), theme::accent()); // 调用 chip
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Permission banner: folders the last scan couldn't read.（中文说明）
        if !self.permission_issues.is_empty() { // 条件判断
            // 条件分支
            self.ui_permission_banner(ui, actions); // 语句
            ui.add_space(12.0); // 语句
        } // 块结束

        if self.images.is_empty() { // 条件判断
            // 条件分支
            self.empty_state(ui, actions); // 语句
            return; // 返回
        } // 块结束

        let q = self.cfg.search.trim().to_lowercase(); // 变量 q
        let matches = |p: &PathBuf| { // 绑定变量 matches
            // 变量 matches
            q.is_empty() // 语句
                || p.file_name() // 语句
                    .map(|n| n.to_string_lossy().to_lowercase().contains(&q)) // 语句
                    .unwrap_or(false) // 语句
        }; // 块结束

        // Toolbar: album count + expand/collapse all.（中文说明）
        let album_label = // 变量 album_label
            format!("{} 个相册 · 按文件夹分类", self.albums.len()); // 语句
        if self.compact { // 条件判断
            // 条件分支
            ui.horizontal_wrapped(|ui| { // 执行语句
                // 语句
                ui.label( // 执行语句
                    RichText::new(album_label) // 执行语句
                        .size(12.0) // 调用方法 size
                        .color(theme::subtext()), // 调用方法 color
                ); // 语句
                if ghost_button(ui, "全部折叠").clicked() { // 条件判断
                    // 条件分支
                    actions.push(Action::CollapseAllAlbums); // 语句
                } // 块结束
                if ghost_button(ui, "全部展开").clicked() { // 条件判断
                    // 条件分支
                    actions.push(Action::ExpandAllAlbums); // 语句
                } // 块结束
            }); // 语句
        } else { // 否则分支
            // 语句
            ui.horizontal(|ui| { // 执行语句
                // 语句
                ui.label( // 执行语句
                    RichText::new(album_label) // 执行语句
                        .size(12.0) // 调用方法 size
                        .color(theme::subtext()), // 调用方法 color
                ); // 语句
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    // 语句
                    if ghost_button(ui, "全部折叠").clicked() { // 条件判断
                        // 条件分支
                        actions.push(Action::CollapseAllAlbums); // 语句
                    } // 块结束
                    if ghost_button(ui, "全部展开").clicked() { // 条件判断
                        // 条件分支
                        actions.push(Action::ExpandAllAlbums); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        } // 块结束
        ui.add_space(8.0); // 语句

        // Snapshot the albums to a local list so we can call `draw_card(&mut self)`（中文说明：列出）
        // while iterating without holding a borrow on `self.albums`.（中文说明）
        // Each entry: (key, name, images, collapsed, display_limit).（中文说明：显示器）
        let mut sections: Vec<(String, String, Vec<PathBuf>, bool, usize)> = Vec::new(); // 变量 sections
        for a in &self.albums { // 遍历循环
            // 循环
            let imgs: Vec<PathBuf> = a.images.iter().filter(|p| matches(p)).cloned().collect(); // 变量 imgs
            if imgs.is_empty() && !q.is_empty() { // 条件判断
                // 条件分支
                continue; // 语句
            } // 块结束
            let collapsed = self.cfg.collapsed_folders.contains(&a.key); // 变量 collapsed
            let limit = *self.album_limits.get(&a.key).unwrap_or(&PAGE_IMAGES); // 变量 limit
            sections.push((a.key.clone(), a.name.clone(), imgs, collapsed, limit)); // 执行语句
            // 语句
        } // 块结束

        let current_path = self.current_path(); // 变量 current_path
        let avail = ui.available_width(); // 变量 avail
                                          // Fluid grid: 2–3 columns on compact screens, fixed cells on desktop.（中文说明：屏幕、列）
        let (cols, cell_w) = if self.compact { // 解构绑定变量
            // 调用 let
            let n = if avail < 470.0 { 2 } else { 3 }; // 变量 n
            let cw = ((avail - GAP * (n as f32 - 1.0)) / n as f32 - CARD_PAD * 2.0).max(120.0); // 变量 cw
            (n, cw) // 语句
        } else { // 否则分支
            // 语句
            let item_w = CELL_W + CARD_PAD * 2.0; // 变量 item_w
            let n = (((avail + GAP) / (item_w + GAP)).floor() as usize).max(1); // 变量 n
            (n, CELL_W) // 语句
        }; // 块结束
        let mut toggles: Vec<String> = Vec::new(); // 变量 toggles
        let mut load_more: Vec<String> = Vec::new(); // 变量 load_more

        ui.scope(|ui| { // 执行语句
            // 相册列表统一交由外层滚动区域处理
            if sections.is_empty() { // 条件判断
                // 条件分支
                ui.add_space(24.0); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new(if q.is_empty() { // 执行语句
                        // 调用 new
                        "暂无相册" // 语句
                    } else { // 否则分支
                        // 语句
                        "没有匹配的图片" // 语句
                    }) // 语句
                    .size(13.0) // 语句
                    .color(theme::subtext()), // 语句
                ); // 块结束
                return; // 返回
            } // 块结束
            for (key, name, imgs, collapsed, limit) in &sections { // 遍历循环
                // 循环
                let arrow = if *collapsed { "▶" } else { "▼" }; // 变量 arrow
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    let label = RichText::new(format!("{arrow}  📁  {name}")) // 变量 label
                        .size(13.5) // 语句
                        .color(theme::text()); // 语句
                    let resp = ui.add( // 绑定变量 resp
                        // 变量 resp
                        egui::Button::new(label) // 调用 new
                            .frame(false) // 语句
                            .min_size(egui::vec2(0.0, 26.0)), // 语句
                    ); // 块结束
                    if resp.clicked() { // 条件判断
                        // 条件分支
                        toggles.push(key.clone()); // 语句
                    } // 块结束
                    chip( // 调用 chip
                        // 调用 chip
                        ui,                            // 语句
                        &format!("{} 张", imgs.len()), // 语句
                        theme::accent_soft(),          // 字段 theme
                        theme::accent(),               // 字段 theme
                    ); // 块结束
                }); // 语句
                if !*collapsed { // 条件判断
                    // 条件分支
                    ui.add_space(4.0); // 语句
                                       // Only build up to `limit` cards; large folders page in.（中文说明：构建）
                    let shown = (*limit).min(imgs.len()); // 变量 shown
                    let mut idx = 0usize; // 变量 idx
                    while idx < shown { // 条件循环
                        // 循环
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            for _ in 0..cols { // 遍历循环
                                // 循环
                                if idx >= shown { // 条件判断
                                    // 条件分支
                                    break; // 语句
                                } // 块结束
                                let path = imgs[idx].clone(); // 变量 path
                                self.draw_card(ui, &path, current_path.as_deref(), actions, cell_w); // 语句
                                idx += 1; // 语句
                            } // 块结束
                        }); // 语句
                        ui.add_space(GAP); // 语句
                    } // 块结束
                    if imgs.len() > shown { // 条件判断
                        // 条件分支
                        let remain = imgs.len() - shown; // 变量 remain
                        ui.add_space(2.0); // 语句
                        if ghost_button(ui, &format!("加载更多（还有 {remain} 张）")).clicked() // 条件判断
                        { // 开始代码块
                            // 条件分支
                            load_more.push(key.clone()); // 语句
                        } // 块结束
                    } // 块结束
                } // 块结束
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句
            } // 块结束
        }); // 语句

        // Apply collapse toggles requested while iterating.（中文说明：应用、请求）
        for k in toggles { // 遍历循环
            // 循环
            if !self.cfg.collapsed_folders.remove(&k) { // 条件判断
                // 条件分支
                self.cfg.collapsed_folders.insert(k); // 语句
            } // 块结束
        } // 块结束
          // Grow the page for albums whose "load more" button was clicked.（中文说明：加载）
        for k in load_more { // 遍历循环
            // 循环
            let e = self.album_limits.entry(k).or_insert(PAGE_IMAGES); // 变量 e
            *e += PAGE_IMAGES; // 语句
        } // 块结束
    } // 块结束

    /// Banner shown when a scan hits folders it cannot read. Offers to retry（中文说明：重试）
    /// (triggers the OS prompt where applicable) or jump to the authorization（中文说明）
    /// page / reveal the folder (platform-specific).（中文说明）
    fn ui_permission_banner(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_permission_banner
        // 函数 ui_permission_banner
        let g = wp_infra_platform::platform::permissions::guidance(); // 变量 g
        let count = self.permission_issues.len(); // 变量 count
        egui::Frame::none() // 调用 none
            .fill(theme::accent_soft()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::accent())) // 语句
            .rounding(Rounding::same(12.0)) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 12.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("🔒").size(16.0)); // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("{count} 个目录无访问权限 · {}", g.title)) // 调用 new
                            .size(13.5) // 语句
                            .strong() // 语句
                            .color(theme::text()), // 语句
                    ); // 块结束
                }); // 语句
                ui.add_space(4.0); // 语句
                for p in self.permission_issues.iter().take(3) { // 遍历循环
                    // 循环
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("• {}", ellipsis(&p.display().to_string(), 80))) // 调用 new
                            .size(11.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                } // 块结束
                if count > 3 { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("… 其余 {} 个目录", count - 3)) // 调用 new
                            .size(11.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                } // 块结束
                ui.add_space(4.0); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new(g.detail) // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(8.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if primary_button(ui, "请求权限 / 重试").clicked() { // 条件判断
                        // 条件分支
                        actions.push(Action::RetryPermissions); // 语句
                    } // 块结束
                    if ghost_button(ui, g.action).clicked() { // 条件判断
                        // 条件分支
                        actions.push(Action::OpenPermissionPage); // 语句
                    } // 块结束
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        // 语句
                        if ghost_button(ui, "忽略").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::DismissPermissions); // 语句
                        } // 块结束
                    }); // 语句
                }); // 语句
            }); // 语句
    } // 块结束

    fn empty_state(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 empty_state
        // 函数 empty_state
        ui.vertical_centered(|ui| { // 执行语句
            // 语句
            // 手机 / 窄窗上状态栏会占掉一截高度，空状态顶部留白收紧，
            // 保证标题与按钮完整可见、不被滚到边界外。
            ui.add_space(if self.compact { 10.0 } else { 70.0 }); // 执行语句
            let icon = if self.compact { 72.0 } else { 104.0 }; // 绑定变量 icon
            let (r, _) = ui.allocate_exact_size(Vec2::splat(icon), egui::Sense::hover()); // 解构绑定变量
            ui.painter() // 执行语句
                .circle_filled(r.center(), icon * 0.5, theme::accent_soft()); // 调用方法 circle_filled
            ui.painter().circle_stroke( // 执行语句
                r.center(), // 执行语句
                icon * 0.5 - 1.0, // 执行语句
                Stroke::new(1.0_f32, theme::accent()), // 执行语句
            ); // 执行语句
            ui.painter().text( // 执行语句
                // 语句
                r.center(),                  // 语句
                egui::Align2::CENTER_CENTER, // 字段 egui
                "🖼",                         // 语句
                egui::FontId::proportional(icon * 0.4), // 字段/参数 egui
                theme::accent(), // 字段 theme
            ); // 块结束
            ui.add_space(if self.compact { 8.0 } else { 16.0 }); // 执行语句
            ui.label( // 执行语句
                // 语句
                RichText::new("还没有壁纸") // 调用 new
                    .size(if self.compact { 18.0 } else { 20.0 }) // 调用方法 size
                    .strong() // 语句
                    .color(theme::text()), // 语句
            ); // 块结束
            ui.add_space(6.0); // 语句
            ui.label( // 执行语句
                // 语句
                RichText::new( // 执行语句
                    "选择一个包含图片（或动态壁纸视频）的文件夹，即可开始使用固定壁纸或轮播", // 执行语句
                ) // 调用 new
                .size(if self.compact { 12.0 } else { 13.0 }) // 调用方法 size
                .color(theme::subtext()), // 语句
            ); // 块结束
            ui.add_space(if self.compact { 8.0 } else { 18.0 }); // 执行语句
            if primary_button(ui, "选择壁纸文件夹…").clicked() { // 条件判断
                // 条件分支
                actions.push(Action::PickFolder); // 语句
            } // 块结束
        }); // 语句
    } // 块结束

    fn draw_card( // 定义函数 draw_card
        // 函数 draw_card
        &mut self,                 // 语句
        ui: &mut egui::Ui,         // 字段 ui
        path: &Path,               // 字段 path
        current: Option<&Path>,    // 字段 current
        actions: &mut Vec<Action>, // 字段 actions
        cell_w: f32,               // 字段 cell_w
    ) { // 执行语句
        // 语句
        let img_h = (cell_w * 0.58).round().max(70.0); // 变量 img_h
        let is_current = current == Some(path); // 变量 is_current
        let is_video = wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path); // 变量 is_video
        let base_stroke = if is_current { // 绑定变量 base_stroke
            // 变量 base_stroke
            Stroke::new(2.0_f32, theme::accent()) // 调用 new
        } else { // 否则分支
            // 语句
            Stroke::new(1.0_f32, theme::border()) // 调用 new
        }; // 块结束
        let inner = // 绑定变量 inner
            egui::Frame::none() // 变量 inner
                .fill(theme::card()) // 语句
                .stroke(base_stroke) // 语句
                .rounding(Rounding::same(14.0)) // 语句
                .inner_margin(egui::Margin::same(CARD_PAD + 2.0)) // 语句
                .shadow(egui::epaint::Shadow { // 调用方法 shadow
                    // 语句
                    offset: egui::vec2(0.0, 3.0), // 字段 offset
                    blur: 12.0,                   // 字段 blur
                    spread: 0.0,                  // 字段 spread
                    color: theme::shadow(),       // 字段 color
                }) // 语句
                .show(ui, |ui| { // 调用方法 show
                    // 语句
                    ui.vertical(|ui| { // 执行语句
                        // 语句
                        ui.set_min_width(cell_w); // 语句
                        ui.set_max_width(cell_w); // 语句
                        let (rect, resp) = // 调用 let
                        ui.allocate_exact_size(Vec2::new(cell_w, img_h), egui::Sense::click()); // 语句
                                                                                                // Lazy-load: only decode thumbnails for cards actually on（中文说明：解码）
                                                                                                // screen (or about to be), not all 3000 scanned files.（中文说明：屏幕、文件）
                                                                                                // 视频（动态壁纸）没有图片缩略图：若已缓存首帧海报，就用海报当缩略图。
                        let tex_key = self.thumb_source(path); // 变量 tex_key
                        if let Some(k) = tex_key.as_deref() { // 模式匹配条件分支
                            // 条件分支
                            if ui.is_rect_visible(rect) // 语句
                            && !self.tex_cache.contains_key(k) // 语句
                            && !self.thumb.is_requested(k) // 执行语句
                            // 语句
                            { // 开始代码块
                                // 语句
                                self.thumb.request(k); // 语句
                            } // 块结束
                        } // 块结束
                        { // 开始代码块
                            // 语句
                            let painter = ui.painter(); // 变量 painter
                            painter.rect_filled(rect, Rounding::same(9.0), theme::extreme()); // 语句
                            let mut drew = false; // 变量 drew
                            if let Some(k) = tex_key.as_deref() { // 模式匹配条件分支
                                // 条件分支
                                match self.tex_cache.get(k) { // 模式匹配分支
                                    // 分支匹配
                                    Some(Some(tex)) => { // 构造有值选项
                                        // 匹配分支
                                        let ts = tex.size(); // 变量 ts
                                        let tw = ts[0] as f32; // 变量 tw
                                        let th = ts[1] as f32; // 变量 th
                                        if tw > 0.0 && th > 0.0 { // 条件判断
                                            // 条件分支
                                            let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                            let size = Vec2::new(tw * s, th * s); // 变量 size
                                            let ir = // 绑定变量 ir
                                                egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                            painter.image( // 执行语句
                                                // 语句
                                                tex.id(), // 语句
                                                ir,       // 语句
                                                egui::Rect::from_min_max( // 字段/参数 egui
                                                    egui::pos2(0.0, 0.0), // 字段/参数 egui
                                                    egui::pos2(1.0, 1.0), // 字段/参数 egui
                                                ), // 字段 egui
                                                Color32::WHITE, // 字段 Color32
                                            ); // 块结束
                                        } // 块结束
                                        drew = true; // 语句
                                    } // 块结束
                                    Some(None) => { // 构造有值选项
                                        // 匹配分支
                                        painter.text( // 执行语句
                                            // 语句
                                            rect.center(),                    // 语句
                                            egui::Align2::CENTER_CENTER,      // 字段 egui
                                            "无法预览",                       // 语句
                                            egui::FontId::proportional(12.0), // 字段 egui
                                            theme::subtext(),                 // 字段 theme
                                        ); // 块结束
                                        drew = true; // 语句
                                    } // 块结束
                                    None => { // 匹配分支处理
                                        // 匹配分支
                                        painter.text( // 执行语句
                                            // 语句
                                            rect.center(),                    // 语句
                                            egui::Align2::CENTER_CENTER,      // 字段 egui
                                            "载入中…",                        // 语句
                                            egui::FontId::proportional(12.0), // 字段 egui
                                            theme::subtext(),                 // 字段 theme
                                        ); // 块结束
                                        drew = true; // 语句
                                    } // 块结束
                                } // 块结束
                            } // 块结束
                            if !drew { // 条件判断
                                // 条件分支
                                // 动态壁纸且尚无首帧海报：占位符 + 播放图标。
                                painter.text( // 执行语句
                                    // 语句
                                    egui::pos2(rect.center().x, rect.center().y - 8.0), // 字段 egui
                                    egui::Align2::CENTER_CENTER,                        // 字段 egui
                                    "▶",                                                // 语句
                                    egui::FontId::proportional(30.0),                   // 字段 egui
                                    theme::accent(), // 字段 theme
                                ); // 块结束
                                painter.text( // 执行语句
                                    // 语句
                                    egui::pos2(rect.center().x, rect.center().y + 18.0), // 字段 egui
                                    egui::Align2::CENTER_CENTER, // 字段 egui
                                    "动态壁纸",                  // 语句
                                    egui::FontId::proportional(11.0), // 字段 egui
                                    theme::subtext(),            // 字段 theme
                                ); // 块结束
                            } // 块结束
                              // Hover overlay with a call-to-action pill.（中文说明）
                            if resp.hovered() { // 条件判断
                                // 条件分支
                                painter.rect_filled( // 执行语句
                                    // 语句
                                    rect,                          // 语句
                                    Rounding::same(9.0),           // 字段 Rounding
                                    Color32::from_black_alpha(70), // 字段 Color32
                                ); // 块结束
                                let pill_w = if is_video { 118.0 } else { 96.0 }; // 变量 pill_w
                                let pill = // 变量 pill
                                egui::Rect::from_center_size(rect.center(), Vec2::new(pill_w, 30.0)); // 调用 from_center_size
                                painter.rect_filled(pill, Rounding::same(15.0), theme::accent()); // 语句
                                painter.text( // 执行语句
                                    // 语句
                                    pill.center(),               // 语句
                                    egui::Align2::CENTER_CENTER, // 字段 egui
                                    if is_video { // 条件判断
                                        "设为动态壁纸（MP4）" // 执行语句
                                    } else { // 否则分支
                                        "设为静态壁纸" // 执行语句
                                    }, // 语句
                                    egui::FontId::proportional(12.5), // 字段 egui
                                    Color32::WHITE,              // 字段 Color32
                                ); // 块结束
                            } // 块结束
                              // Current badge, top-right of the thumbnail.（中文说明）
                            if is_current { // 条件判断
                                // 条件分支
                                let badge = egui::Rect::from_min_size( // 绑定变量 badge
                                    // 变量 badge
                                    egui::pos2(rect.right() - 52.0, rect.top() + 8.0), // 字段 egui
                                    Vec2::new(44.0, 20.0),                             // 字段 Vec2
                                ); // 块结束
                                painter.rect_filled(badge, Rounding::same(10.0), theme::ok()); // 语句
                                painter.text( // 执行语句
                                    // 语句
                                    badge.center(),                   // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "当前",                           // 语句
                                    egui::FontId::proportional(11.0), // 字段 egui
                                    Color32::WHITE,                   // 字段 Color32
                                ); // 块结束
                            } // 块结束
                              // Playlist badge, top-left (only when a custom playlist（中文说明：列出）
                              // exists, so the default "all library" stays uncluttered).（中文说明：默认）
                            if !self.cfg.slideshow.is_empty() && self.in_playlist(path) { // 条件判断
                                // 条件分支
                                let badge = egui::Rect::from_min_size( // 绑定变量 badge
                                    // 变量 badge
                                    egui::pos2(rect.left() + 8.0, rect.top() + 8.0), // 字段 egui
                                    Vec2::new(50.0, 20.0),                           // 字段 Vec2
                                ); // 块结束
                                painter.rect_filled(badge, Rounding::same(10.0), theme::accent()); // 语句
                                painter.text( // 执行语句
                                    // 语句
                                    badge.center(),                   // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "🎞 轮播",                         // 语句
                                    egui::FontId::proportional(10.5), // 字段 egui
                                    Color32::WHITE,                   // 字段 Color32
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        if resp.hovered() { // 条件判断
                            // 条件分支
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
                            // 语句
                        } // 块结束
                        if resp.clicked() { // 条件判断
                            // 条件分支
                            if self.compact { // 条件判断
                                actions.push(Action::OpenDetail(path.to_path_buf())); // 执行语句
                            } else { // 否则分支
                                actions.push(Action::SetPath(path.to_path_buf())); // 执行语句
                                // 语句
                            } // 结束代码块
                        } // 块结束
                        ui.add_space(9.0); // 语句
                        let name = path // 变量 name
                            .file_name() // 语句
                            .map(|s| s.to_string_lossy().to_string()) // 语句
                            .unwrap_or_default(); // 语句
                        ui.add(egui::Label::new( // 执行语句
                            // 语句
                            RichText::new(ellipsis(&name, 20)) // 调用 new
                                .size(12.5) // 语句
                                .strong() // 语句
                                .color(theme::text()), // 语句
                        )); // 语句
                        ui.add_space(4.0); // 语句
                        ui.horizontal_wrapped(|ui| { // 执行语句
                            // 语句
                            let ext = path // 变量 ext
                                .extension() // 语句
                                .and_then(|s| s.to_str()) // 语句
                                .map(|s| s.to_ascii_uppercase()) // 语句
                                .unwrap_or_default(); // 语句
                            egui::Frame::none() // 调用 none
                                .fill(theme::extreme()) // 语句
                                .rounding(Rounding::same(6.0)) // 语句
                                .inner_margin(egui::Margin::symmetric(7.0, 2.0)) // 语句
                                .show(ui, |ui| { // 调用方法 show
                                    // 语句
                                    ui.label(RichText::new(ext).size(9.5).color(theme::subtext())); // 执行语句
                                    // 语句
                                }); // 语句
                            if is_video { // 条件判断
                                chip(ui, "🎬 动态壁纸", theme::accent(), Color32::WHITE); // 调用 chip
                            } else { // 否则分支
                                chip(ui, "🖼 静态壁纸", theme::extreme(), theme::text()); // 调用 chip
                            } // 结束代码块
                            if is_current { // 条件判断
                                // 条件分支
                                ui.label(RichText::new("● 当前").size(11.0).color(theme::ok())); // 执行语句
                            // 语句
                            } else if ui // 条件分支
                                .add( // 调用方法 add
                                    // 语句
                                    egui::Button::new( // 字段/参数 egui
                                        // 调用 new
                                        RichText::new(if is_video { // 执行语句
                                            "设为动态壁纸（MP4）" // 执行语句
                                        } else { // 否则分支
                                            "设为静态壁纸" // 执行语句
                                        }) // 调用 new
                                        .size(11.0) // 语句
                                        .color(theme::accent()), // 字段 RichText
                                    ) // 块结束
                                    .fill(theme::accent_soft()) // 语句
                                    .rounding(Rounding::same(7.0)), // 语句
                                ) // 块结束
                                .clicked() // 调用方法 clicked
                            // 语句
                            { // 开始代码块
                                // 语句
                                actions.push(Action::SetPath(path.to_path_buf())); // 执行语句
                                // 语句
                            } // 块结束
                              // 视频条目：额外提供「设为锁屏」，由视频截取一帧作为锁屏海报。
                            if is_video // 条件分支
                            && ui // 语句
                                .add( // 语句
                                    egui::Button::new( // 调用 new
                                        RichText::new("设为静态锁屏帧").size(11.0).color(theme::subtext()), // 调用 new
                                    ) // 块结束
                                    .fill(theme::extreme()) // 语句
                                    .rounding(Rounding::same(7.0)), // 语句
                                ) // 块结束
                                .on_hover_text("从动态壁纸截取一帧，作为静态锁屏图片") // 语句
                                .clicked() // 调用方法 clicked
                            // 语句
                            { // 开始代码块
                                // 语句
                                actions.push(Action::LockVideo(path.to_path_buf())); // 执行语句
                                // 语句
                            } // 块结束
                              // Add / remove this picture from the slideshow playlist.（中文说明：移除、移动）
                            let in_pl = self.in_playlist(path); // 变量 in_pl
                            let (lbl, fill, col) = if in_pl { // 解构绑定变量
                                // 调用 let
                                ("移出轮播", theme::extreme(), theme::subtext()) // 执行语句
                            // 语句
                            } else { // 否则分支
                                // 语句
                                ("+ 轮播", theme::accent_soft(), theme::accent()) // 执行语句
                                // 语句
                            }; // 块结束
                            if ui // 条件分支
                            .add( // 语句
                                egui::Button::new(RichText::new(lbl).size(11.0).color(col)) // 调用 new
                                    .fill(fill) // 语句
                                    .rounding(Rounding::same(7.0)), // 语句
                            ) // 块结束
                            .on_hover_text(if in_pl { // 语句
                                "从轮播清单移除该壁纸" // 语句
                            } else { // 语句
                                "加入轮播清单（静态图显示图片，视频播放动态壁纸）" // 语句
                            }) // 语句
                            .clicked() // 语句
                        { // 语句
                            if in_pl { // 条件分支
                                self.remove_from_playlist(path); // 语句
                            } else { // 语句
                                self.add_to_playlist(path); // 语句
                            } // 块结束
                        } // 块结束
                        }); // 语句
                    }); // 语句
                }); // 语句
                    // Accent outline on hover, drawn over the card.（中文说明）
        if inner.response.hovered() && !is_current { // 条件判断
            // 条件分支
            ui.painter().rect_stroke( // 执行语句
                // 语句
                inner.response.rect,                   // 语句
                Rounding::same(14.0),                  // 字段 Rounding
                Stroke::new(1.5_f32, theme::accent()), // 字段 Stroke
            ); // 块结束
        } // 块结束
    } // 块结束

    fn ui_slideshow(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_slideshow
        // 函数 ui_slideshow
        // Prefer the previewed picture so an online/daily wallpaper (not in the（中文说明）
        // library index) still shows here as the "current" slideshow image.（中文说明：索引）
        let cur = self // 变量 cur
            .preview // 语句
            .as_ref() // 语句
            .map(|(p, _)| p.clone()) // 语句
            .or_else(|| self.current_path()); // 语句
        let w = ui.available_width(); // 变量 w
        let h = preview_img_height(ui.ctx(), 0.56); // 变量 h

        // Preview card ------------------------------------------------------（中文说明）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(16.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 4.0), // 字段 offset
                blur: 16.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                let (rect, _resp) = // 调用 let
                    ui.allocate_exact_size(Vec2::new(w - 2.0, h), egui::Sense::hover()); // 语句
                { // 开始代码块
                    // 语句
                    let painter = ui.painter(); // 变量 painter
                    painter.rect_filled(rect, Rounding::same(16.0), theme::extreme()); // 语句
                    let inner = rect.shrink(12.0); // 变量 inner
                    let mut painted = false; // 变量 painted
                    if let (Some((p, tex)), Some(c)) = (&self.preview, &cur) { // 模式匹配条件分支
                        // 条件分支
                        if p == c { // 条件判断
                            // 条件分支
                            let ts = tex.size(); // 变量 ts
                            let tw = ts[0] as f32; // 变量 tw
                            let th = ts[1] as f32; // 变量 th
                            if tw > 0.0 && th > 0.0 { // 条件判断
                                // 条件分支
                                let s = (inner.width() / tw).min(inner.height() / th); // 变量 s
                                let size = Vec2::new(tw * s, th * s); // 变量 size
                                let ir = egui::Rect::from_center_size(inner.center(), size); // 变量 ir
                                painter.image( // 执行语句
                                    // 语句
                                    tex.id(), // 语句
                                    ir,       // 语句
                                    egui::Rect::from_min_max( // 字段/参数 egui
                                        // 调用 from_min_max
                                        egui::pos2(0.0, 0.0), // 字段 egui
                                        egui::pos2(1.0, 1.0), // 字段 egui
                                    ), // 语句
                                    Color32::WHITE, // 字段 Color32
                                ); // 块结束
                                painted = true; // 语句
                            } // 块结束
                        } // 块结束
                    } // 块结束
                    if !painted { // 条件判断
                        // 条件分支
                        // 视频（动态壁纸）没有静态预览，显示播放占位符。
                        let is_video = cur // 绑定变量 is_video
                            .as_deref() // 调用方法 as_deref
                            .map(wp_engine_wallpaper::wallpaper::thumbs::is_video_file) // 映射转换值
                            .unwrap_or(false); // 变量 is_video
                        painter.text( // 执行语句
                            // 语句
                            egui::pos2(rect.center().x, rect.center().y - 12.0), // 字段 egui
                            egui::Align2::CENTER_CENTER,                         // 字段 egui
                            if is_video { "▶" } else { "🖼" },                    // 语句
                            egui::FontId::proportional(46.0),                    // 字段 egui
                            theme::subtext(),                                    // 字段 theme
                        ); // 块结束
                        if is_video { // 条件判断
                            // 条件分支
                            painter.text( // 执行语句
                                // 语句
                                egui::pos2(rect.center().x, rect.center().y + 30.0), // 字段 egui
                                egui::Align2::CENTER_CENTER,                         // 字段 egui
                                "动态壁纸（视频）",                                  // 语句
                                egui::FontId::proportional(12.0),                    // 字段 egui
                                theme::subtext(),                                    // 字段 theme
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                      // status chip (top-left)（中文说明）
                    let (chip_txt, chip_fill, chip_col) = if self.cfg.mode == Mode::Slideshow { // 解构绑定变量
                        // 调用 let
                        if self.cfg.running { // 条件判断
                            // 条件分支
                            ("● 正在轮播", theme::accent2(), Color32::WHITE) // 语句
                        } else { // 否则分支
                            // 语句
                            ("已暂停", theme::extreme(), theme::subtext()) // 语句
                        } // 块结束
                    } else { // 否则分支
                        // 语句
                        ("● 固定壁纸", theme::accent_soft(), theme::accent()) // 语句
                    }; // 块结束
                    let g = painter.layout_no_wrap( // 绑定变量 g
                        // 变量 g
                        chip_txt.to_string(),             // 语句
                        egui::FontId::proportional(11.5), // 字段 egui
                        chip_col,                         // 语句
                    ); // 块结束
                    let is_current_video = cur // 绑定变量 is_current_video
                        .as_deref() // 调用方法 as_deref
                        .map(wp_engine_wallpaper::wallpaper::thumbs::is_video_file) // 映射转换值
                        .unwrap_or(false); // 调用方法 unwrap_or
                    let type_txt = if is_current_video { // 绑定变量 type_txt
                        "🎬 动态壁纸" // 执行语句
                    } else { // 否则分支
                        "🖼 静态壁纸" // 执行语句
                    }; // 结束代码块
                    let (type_fill, type_col) = if is_current_video { // 解构绑定变量
                        (theme::accent(), Color32::WHITE) // 执行语句
                    } else { // 否则分支
                        (theme::extreme(), theme::text()) // 执行语句
                    }; // 结束代码块
                    let tg = painter.layout_no_wrap( // 绑定变量 tg
                        type_txt.to_string(), // 执行语句
                        egui::FontId::proportional(11.5), // 字段/参数 egui
                        type_col, // 传入或列举 type_col
                    ); // 执行语句
                    let cw = g.size().x + 22.0; // 变量 cw
                    let pill = egui::Rect::from_min_size( // 绑定变量 pill
                        // 变量 pill
                        egui::pos2(rect.left() + 14.0, rect.top() + 14.0), // 字段 egui
                        egui::vec2(cw, 26.0),                              // 字段 egui
                    ); // 块结束
                    painter.rect_filled(pill, Rounding::same(13.0), chip_fill); // 语句
                    painter.galley( // 执行语句
                        // 语句
                        egui::pos2(pill.left() + 11.0, pill.center().y - g.size().y * 0.5), // 字段 egui
                        g,                                                                  // 语句
                        chip_col,                                                           // 语句
                    ); // 块结束
                    let tg_size = tg.size(); // 绑定变量 tg_size
                    let tpill = egui::Rect::from_min_size( // 绑定变量 tpill
                        egui::pos2(pill.right() + 8.0, pill.top()), // 字段/参数 egui
                        egui::vec2(tg_size.x + 22.0, pill.height()), // 字段/参数 egui
                    ); // 执行语句
                    painter.rect_filled(tpill, Rounding::same(13.0), type_fill); // 执行语句
                    painter.galley( // 执行语句
                        egui::pos2(tpill.left() + 11.0, tpill.center().y - tg_size.y * 0.5), // 字段/参数 egui
                        tg, // 传入或列举 tg
                        type_col, // 传入或列举 type_col
                    ); // 执行语句
                    // filename pill (bottom-left)（中文说明：文件）
                    if let Some(pth) = &cur { // 模式匹配条件分支
                        // 条件分支
                        let name = pth // 变量 name
                            .file_name() // 语句
                            .map(|s| s.to_string_lossy().to_string()) // 语句
                            .unwrap_or_default(); // 语句
                        let g2 = painter.layout_no_wrap( // 绑定变量 g2
                            // 变量 g2
                            ellipsis(&name, 46),              // 调用 ellipsis
                            egui::FontId::proportional(12.0), // 字段 egui
                            Color32::WHITE,                   // 字段 Color32
                        ); // 块结束
                        let pw = g2.size().x + 22.0; // 变量 pw
                        let p2 = egui::Rect::from_min_size( // 绑定变量 p2
                            // 变量 p2
                            egui::pos2(rect.left() + 14.0, rect.bottom() - 40.0), // 字段 egui
                            egui::vec2(pw, 26.0),                                 // 字段 egui
                        ); // 块结束
                        painter.rect_filled( // 执行语句
                            p2, // 传入或列举 p2
                            Rounding::same(13.0), // 执行语句
                            Color32::from_black_alpha(120), // 执行语句
                        ); // 语句
                        painter.galley( // 执行语句
                            // 语句
                            egui::pos2(p2.left() + 11.0, p2.center().y - g2.size().y * 0.5), // 字段 egui
                            g2,                                                              // 语句
                            Color32::WHITE, // 字段 Color32
                        ); // 块结束
                    } // 块结束
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Controls card -----------------------------------------------------（中文说明）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 14.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("播放模式").size(12.0).color(theme::subtext())); // 语句
                    ui.add_space(4.0); // 语句
                    if segment(ui, self.cfg.mode == Mode::Fixed, "固定壁纸") { // 条件判断
                        // 条件分支
                        self.cfg.mode = Mode::Fixed; // 语句
                    } // 块结束
                    if segment(ui, self.cfg.mode == Mode::Slideshow, "轮播") { // 条件判断
                        // 条件分支
                        self.cfg.mode = Mode::Slideshow; // 语句
                                                         // 选择「轮播」即视为要自动轮播：直接开始，避免停在「已暂停」
                                                         // 状态、只有点「下一张」才换（用户反馈的「轮播不生效」）。
                        self.cfg.running = true; // 语句
                        self.last_switch = Instant::now(); // 语句
                    } // 块结束
                    if self.cfg.mode == Mode::Slideshow { // 条件判断
                        // 条件分支
                        // 随机顺序：紧凑布局跟随模式选择自动换行，桌面布局贴右显示。
                        let mut sh = self.cfg.shuffle; // 变量 sh
                        let changed = if self.compact { // 绑定变量 changed
                            // 变量 changed
                            ui.checkbox(&mut sh, "随机顺序").changed() // 语句
                        } else { // 否则分支
                            // 语句
                            let mut c = false; // 变量 c
                            ui.with_layout( // 执行语句
                                egui::Layout::right_to_left(egui::Align::Center), // 字段/参数 egui
                                |ui| { // 执行语句
                                    // 语句
                                    c = ui.checkbox(&mut sh, "随机顺序").changed(); // 赋值 c
                                    // 语句
                                }, // 结束代码块
                            ); // 语句
                            c // 语句
                        }; // 块结束
                        if changed { // 条件判断
                            // 条件分支
                            self.cfg.shuffle = sh; // 语句
                        } // 块结束
                    } // 块结束
                }); // 语句
                ui.add_space(10.0); // 语句
                if self.cfg.mode == Mode::Slideshow { // 条件判断
                    // 条件分支
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        let start = if self.cfg.running { // 绑定变量 start
                            "暂停轮播" // 执行语句
                        } else { // 否则分支
                            "▶  开始轮播" // 执行语句
                        }; // 变量 start
                        if ui // 条件分支
                            .add( // 调用方法 add
                                // 语句
                                egui::Button::new( // 字段/参数 egui
                                    // 调用 new
                                    RichText::new(start) // 执行语句
                                        .size(13.0) // 调用方法 size
                                        .color(Color32::WHITE) // 调用方法 color
                                        .strong(), // 字段 RichText
                                ) // 块结束
                                .fill(theme::accent()) // 语句
                                .rounding(Rounding::same(10.0)) // 语句
                                .min_size(Vec2::new(124.0, 38.0)), // 语句
                            ) // 块结束
                            .clicked() // 调用方法 clicked
                        // 语句
                        { // 开始代码块
                            // 语句
                            self.cfg.running = !self.cfg.running; // 语句
                            if self.cfg.running { // 条件判断
                                // 条件分支
                                self.last_switch = Instant::now(); // 语句
                            } // 块结束
                        } // 块结束
                        ui.add_space(4.0); // 语句
                        if ghost_button(ui, "⏮ 上一张").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::Prev); // 语句
                        } // 块结束
                        if ghost_button(ui, "⏭ 下一张").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::Next); // 语句
                        } // 块结束
                        if ghost_button(ui, "🎲 随机").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::Random); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(12.0); // 语句
                    if self.compact { // 条件判断
                        // 条件分支
                        // 紧凑布局：时长标签与数值同行，滑杆占满下一行，便于手指拖动。
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            ui.label(RichText::new("间隔").size(12.5).color(theme::subtext())); // 语句
                            chip( // 调用 chip
                                // 调用 chip
                                ui,                                    // 语句
                                &fmt_duration(self.cfg.interval_secs), // 语句
                                theme::accent_soft(),                  // 字段 theme
                                theme::accent(),                       // 字段 theme
                            ); // 块结束
                        }); // 语句
                        ui.add_space(2.0); // 语句
                        ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(160.0); // 语句
                        ui.add( // 执行语句
                            // 语句
                            egui::Slider::new(&mut self.cfg.interval_secs, 5..=86400) // 调用 new
                                .logarithmic(true) // 语句
                                .show_value(false) // 语句
                                .text(""), // 语句
                        ); // 块结束
                    } else { // 否则分支
                        // 语句
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            ui.label(RichText::new("间隔").size(12.5).color(theme::subtext())); // 语句
                            ui.add( // 执行语句
                                // 语句
                                egui::Slider::new(&mut self.cfg.interval_secs, 5..=86400) // 调用 new
                                    .logarithmic(true) // 语句
                                    .show_value(false) // 语句
                                    .text(""), // 语句
                            ); // 块结束
                            chip( // 调用 chip
                                // 调用 chip
                                ui,                                    // 语句
                                &fmt_duration(self.cfg.interval_secs), // 语句
                                theme::accent_soft(),                  // 字段 theme
                                theme::accent(),                       // 字段 theme
                            ); // 块结束
                        }); // 语句
                    } // 块结束
                    ui.add_space(8.0); // 语句
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        for (label, secs) in PRESETS { // 遍历循环
                            // 循环
                            let selected = self.cfg.interval_secs == *secs; // 变量 selected
                            let fill = if selected { // 绑定变量 fill
                                theme::accent() // 字段/参数 theme
                            } else { // 否则分支
                                theme::extreme() // 字段/参数 theme
                            }; // 变量 fill
                            let color = if selected { // 绑定变量 color
                                Color32::WHITE // 执行语句
                            } else { // 否则分支
                                theme::text() // 字段/参数 theme
                            }; // 变量 color
                            if ui // 条件分支
                                .add( // 调用方法 add
                                    // 语句
                                    egui::Button::new( // 字段/参数 egui
                                        RichText::new(*label).size(12.0).color(color), // 执行语句
                                    ) // 调用 new
                                    .fill(fill) // 语句
                                    .rounding(Rounding::same(16.0)) // 语句
                                    .min_size(Vec2::new(0.0, 28.0)), // 语句
                                ) // 块结束
                                .clicked() // 调用方法 clicked
                            // 语句
                            { // 开始代码块
                                // 语句
                                self.cfg.interval_secs = *secs; // 语句
                            } // 块结束
                        } // 块结束
                    }); // 语句
                    if self.cfg.running { // 条件判断
                        // 条件分支
                        ui.add_space(12.0); // 语句
                        let iv = self.cfg.interval_secs.max(1); // 变量 iv
                        let el = self.last_switch.elapsed().as_secs(); // 变量 el
                        let frac = (el as f32 / iv as f32).clamp(0.0, 1.0); // 变量 frac
                        let remain = iv.saturating_sub(el); // 变量 remain
                        ui.add( // 语句
                            egui::ProgressBar::new(frac) // 调用 new
                                .desired_width(ui.available_width()) // 语句
                                .fill(theme::accent()) // 语句
                                .text(format!("距离下次更换：{}", fmt_duration(remain))), // 语句
                        ); // 块结束
                    } // 块结束
                } else { // 否则分支
                    // 语句
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        if ghost_button(ui, "换下一张").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::Next); // 语句
                        } // 块结束
                        if ghost_button(ui, "🎲 随机一张").clicked() { // 条件判断
                            // 条件分支
                            actions.push(Action::Random); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(6.0); // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new("固定模式：在「本地壁纸库」点击静态壁纸即可设为静态桌面壁纸；点击视频则设为动态壁纸。") // 调用 new
                            .size(12.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句
        self.draw_slideshow_playlist(ui, actions); // 语句
    } // 块结束

    /// "轮播清单" panel: shows the pictures the slideshow will cycle and lets the
    /// operator remove them or reset to the whole library.（中文说明：移除、设置）
    fn draw_slideshow_playlist(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 draw_slideshow_playlist
        // 函数 draw_slideshow_playlist
        let using_all = self.cfg.slideshow.is_empty(); // 变量 using_all
        let stored = if using_all { // 绑定变量 stored
            // 变量 stored
            self.images.clone() // 语句
        } else { // 否则分支
            // 语句
            self.cfg.slideshow.clone() // 语句
        }; // 块结束
        let n = stored.len(); // 变量 n
        let mut to_remove: Option<PathBuf> = None; // 变量 to_remove
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 14.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new("轮播清单") // 调用 new
                            .size(14.0) // 语句
                            .strong() // 语句
                            .color(theme::text()), // 语句
                    ); // 块结束
                    chip( // 调用 chip
                        ui, // 传入或列举 ui
                        &format!("{n} 张"), // 执行语句
                        theme::accent_soft(), // 字段/参数 theme
                        theme::accent(), // 字段/参数 theme
                    ); // 调用 chip
                    if using_all { // 条件判断
                        // 条件分支
                        chip( // 调用 chip
                            ui, // 传入或列举 ui
                            "默认 · 全部本地壁纸库", // 执行语句
                            theme::extreme(), // 字段/参数 theme
                            theme::subtext(), // 字段/参数 theme
                        ); // 调用 chip
                    } // 块结束
                    if !self.compact { // 条件判断
                        // 条件分支
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                            // 语句
                            if !using_all && ghost_button(ui, "恢复为全部本地壁纸库").clicked() // 条件判断
                            { // 开始代码块
                                // 条件分支
                                self.cfg.slideshow.clear(); // 语句
                                self.status = "轮播已恢复为全部本地壁纸库".to_string(); // 赋值 self.status
                                // 语句
                            } // 块结束
                        }); // 语句
                    } else if !using_all && ghost_button(ui, "恢复为全部本地壁纸库").clicked() // 否则若满足条件
                    { // 开始代码块
                        // 条件分支
                        self.cfg.slideshow.clear(); // 语句
                        self.status = "轮播已恢复为全部本地壁纸库".to_string(); // 语句
                    } // 块结束
                }); // 语句
                ui.add_space(4.0); // 语句
                ui.label( // 语句
                    RichText::new(if using_all { // 调用 new
                        "尚未自定义清单：当前轮播本地壁纸库全部内容。静态壁纸显示为桌面图片，动态壁纸用 MP4 循环播放。可在「本地壁纸库」或「每日壁纸」点「加入轮播 / 移出轮播」来自定义。" // 语句
                    } else { // 语句
                        "以下内容按顺序（或随机）轮播：静态壁纸显示为桌面图片，动态壁纸用 MP4 循环播放；点「移除」可从清单去掉，「设为当前」立即切换。" // 语句
                    }) // 语句
                    .size(11.5) // 语句
                    .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                if stored.is_empty() { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        // 语句
                        RichText::new( // 执行语句
                            "清单为空，请到「本地壁纸库」或「每日壁纸」添加静态壁纸或动态壁纸。", // 执行语句
                        ) // 调用 new
                        .size(12.0) // 语句
                        .color(theme::subtext()), // 语句
                    ); // 块结束
                    return; // 返回
                } // 块结束
                  // Cap rows rendered for very large lists; the rest stay in the（中文说明）
                  // rotation but are managed via the library cards.（中文说明）
                let cap = stored.len().min(400); // 变量 cap
                let current = self.current_path(); // 变量 current
                egui::ScrollArea::vertical() // 字段/参数 egui
                    .max_height(320.0) // 调用方法 max_height
                    .show(ui, |ui| { // 调用方法 show
                        // 调用 vertical
                        for path in stored.iter().take(cap) { // 遍历循环
                            // 循环
                            let is_current = current.as_deref() == Some(path.as_path()); // 绑定变量 is_current
                            let row_fill = if is_current { // 绑定变量 row_fill
                                theme::accent_soft() // 字段/参数 theme
                            } else { // 否则分支
                                Color32::TRANSPARENT // 执行语句
                            }; // 结束代码块
                            let row_stroke = if is_current { // 绑定变量 row_stroke
                                Stroke::new(1.5_f32, theme::accent()) // 执行语句
                            } else { // 否则分支
                                Stroke::NONE // 执行语句
                            }; // 结束代码块
                            egui::Frame::none() // 字段/参数 egui
                                .fill(row_fill) // 调用方法 fill
                                .stroke(row_stroke) // 调用方法 stroke
                                .rounding(Rounding::same(10.0)) // 调用方法 rounding
                                .inner_margin(egui::Margin::symmetric(8.0, 5.0)) // 调用方法 inner_margin
                                .show(ui, |ui| { // 调用方法 show
                                    ui.set_width(ui.available_width()); // 执行语句
                                    ui.horizontal(|ui| { // 执行语句
                                        // 语句
                                        let (rect, resp) = ui.allocate_exact_size( // 解构绑定变量
                                            // 调用 let
                                            Vec2::new(64.0, 40.0), // 字段 Vec2
                                            egui::Sense::click(),  // 字段 egui
                                        ); // 块结束
                                           // 视频（动态壁纸）：有首帧海报就用海报当缩略图，没有则显示 ▶。
                                        let tex_key = self.thumb_source(path); // 变量 tex_key
                                        if let Some(k) = tex_key.as_deref() { // 模式匹配条件分支
                                            // 条件分支
                                            if ui.is_rect_visible(rect) // 语句
                                    && !self.tex_cache.contains_key(k) // 语句
                                    && !self.thumb.is_requested(k) // 执行语句
                                            // 语句
                                            { // 开始代码块
                                                // 语句
                                                self.thumb.request(k); // 语句
                                            } // 块结束
                                        } // 块结束
                                        { // 开始代码块
                                            // 语句
                                            let painter = ui.painter(); // 变量 painter
                                            painter.rect_filled( // 执行语句
                                                rect, // 传入或列举 rect
                                                Rounding::same(6.0), // 执行语句
                                                if is_current { // 条件判断
                                                    theme::accent2() // 字段/参数 theme
                                                } else { // 否则分支
                                                    theme::extreme() // 字段/参数 theme
                                                }, // 结束代码块
                                            ); // 语句
                                            let mut drew = false; // 变量 drew
                                            if let Some(k) = tex_key.as_deref() { // 模式匹配条件分支
                                                // 条件分支
                                                if let Some(Some(tex)) = self.tex_cache.get(k) { // 模式匹配条件分支
                                                    // 条件分支
                                                    let ts = tex.size(); // 变量 ts
                                                    let (tw, th) = (ts[0] as f32, ts[1] as f32); // 调用 let
                                                    if tw > 0.0 && th > 0.0 { // 条件判断
                                                        // 条件分支
                                                        let s = (rect.width() / tw) // 绑定变量 s
                                                            .min(rect.height() / th); // 变量 s
                                                        let ir = egui::Rect::from_center_size( // 绑定变量 ir
                                                            // 变量 ir
                                                            rect.center(), // 语句
                                                            Vec2::new(tw * s, th * s), // 字段 Vec2
                                                        ); // 块结束
                                                        painter.image( // 执行语句
                                                            // 语句
                                                            tex.id(), // 语句
                                                            ir,       // 语句
                                                            egui::Rect::from_min_max( // 字段/参数 egui
                                                                // 调用 from_min_max
                                                                egui::pos2(0.0, 0.0), // 字段 egui
                                                                egui::pos2(1.0, 1.0), // 字段 egui
                                                            ), // 语句
                                                            Color32::WHITE, // 字段 Color32
                                                        ); // 块结束
                                                    } // 块结束
                                                    drew = true; // 语句
                                                } // 块结束
                                            } // 块结束
                                            if !drew { // 条件判断
                                                // 条件分支
                                                // 无海报的视频 / 载入失败的图片：占位符。
                                                painter.text( // 执行语句
                                                    // 语句
                                                    rect.center(),               // 语句
                                                    egui::Align2::CENTER_CENTER, // 字段 egui
                                                    if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 条件判断
                                                        "▶" // 执行语句
                                                    } else { // 否则分支
                                                        "🖼" // 执行语句
                                                    }, // 语句
                                                    egui::FontId::proportional(16.0), // 字段 egui
                                                    theme::accent(),             // 字段 theme
                                                ); // 块结束
                                            } // 块结束
                                        } // 块结束
                                        if resp.clicked() { // 条件判断
                                            // 条件分支
                                            actions.push(Action::SetPath(path.clone())); // 执行语句
                                            // 语句
                                        } // 块结束
                                        let name = path // 变量 name
                                    .file_name() // 语句
                                    .map(|s| s.to_string_lossy().to_string()) // 语句
                                    .unwrap_or_default(); // 语句
                                        ui.add_space(8.0); // 语句
                                        ui.add(egui::Label::new( // 执行语句
                                            // 语句
                                            RichText::new(if is_current { // 执行语句
                                                format!("● {}", ellipsis(&name, 28)) // 格式化字符串
                                            } else { // 否则分支
                                                ellipsis(&name, 30) // 调用 ellipsis
                                            }) // 结束代码块
                                            .size(12.0) // 调用方法 size
                                            .color(if is_current { // 调用方法 color
                                                Color32::WHITE // 执行语句
                                            } else { // 否则分支
                                                theme::text() // 字段/参数 theme
                                            }) // 结束代码块
                                            .strong(), // 调用方法 strong
                                        )); // 语句
                                        ui.label( // 执行语句
                                            RichText::new(if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 执行语句
                                                "🎬 动态壁纸" // 执行语句
                                            } else { // 否则分支
                                                "🖼 静态壁纸" // 执行语句
                                            }) // 结束代码块
                                            .size(10.5) // 调用方法 size
                                            .color(if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(path) { // 调用方法 color
                                                theme::accent() // 字段/参数 theme
                                            } else { // 否则分支
                                                theme::subtext() // 字段/参数 theme
                                            }) // 结束代码块
                                            .strong(), // 调用方法 strong
                                        ); // 执行语句
                                        if !self.compact { // 条件判断
                                            // 条件分支
                                            ui.with_layout( // 执行语句
                                                // 语句
                                                egui::Layout::right_to_left(egui::Align::Center), // 字段 egui
                                                |ui| { // 执行语句
                                                    // 语句
                                                    if ghost_button(ui, "移除").clicked() { // 条件判断
                                                        // 条件分支
                                                        to_remove = Some(path.clone()); // 赋值 to_remove
                                                        // 语句
                                                    } // 块结束
                                                    if ghost_button(ui, "设为当前").clicked() { // 条件判断
                                                        // 条件分支
                                                        actions.push(Action::SetPath(path.clone())); // 执行语句
                                                        // 语句
                                                    } // 块结束
                                                }, // 块结束
                                            ); // 块结束
                                        } // 块结束
                                    }); // 语句
                                    if self.compact { // 条件判断
                                        // 条件分支
                                        // 紧凑布局：操作按钮换到文件名下方一行，避免横向溢出。
                                        ui.horizontal_wrapped(|ui| { // 执行语句
                                            // 语句
                                            if ghost_button(ui, "设为当前").clicked() { // 条件判断
                                                // 条件分支
                                                actions.push(Action::SetPath(path.clone())); // 执行语句
                                                // 语句
                                            } // 块结束
                                            if ghost_button(ui, "移除").clicked() { // 条件判断
                                                // 条件分支
                                                to_remove = Some(path.clone()); // 语句
                                            } // 块结束
                                        }); // 语句
                                    } // 块结束
                                }); // 行高亮框结束
                            ui.add_space(4.0); // 语句
                        } // 块结束
                        if stored.len() > cap { // 条件判断
                            // 条件分支
                            ui.label( // 执行语句
                                // 语句
                                RichText::new(format!( // 调用 new
                                "仅显示前 {cap} 张（共 {} 张），其余仍在轮播；可在本地壁纸库卡片上管理。", // 语句
                                stored.len() // 语句
                            )) // 语句
                                .size(11.0) // 语句
                                .color(theme::subtext()), // 语句
                            ); // 块结束
                        } // 块结束
                    }); // 语句
            }); // 语句
        if let Some(p) = to_remove { // 模式匹配条件分支
            // 条件分支
            self.remove_from_playlist(&p); // 语句
        } // 块结束
    } // 块结束

    fn ui_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_settings
        // 函数 ui_settings
        page_title(ui, "通用设置", "外观 · 分区显示 · 行为 · 托盘 · 上报"); // 调用 page_title
        ui.add_space(14.0); // 语句

        // Appearance & display ---------------------------------------------（中文说明：显示器）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(ui.available_width()); // 执行语句
                section_header(ui, "外观"); // 调用 section_header
                ui.add_space(12.0); // 语句
                let compact = self.compact; // 变量 compact
                let _ = setting_row( // 绑定变量 _
                    ui, // 传入或列举 ui
                    compact, // 传入或列举 compact
                    "主题", // 执行语句
                    "浅色 / 深色，即时生效", // 执行语句
                    |ui| { // 执行语句
                        // 调用 setting_row
                        if segment(ui, self.cfg.theme == 1, "深色") { // 条件判断
                            // 条件分支
                            self.cfg.theme = 1; // 语句
                        } // 块结束
                        if segment(ui, self.cfg.theme == 0, "浅色") { // 条件判断
                            // 条件分支
                            self.cfg.theme = 0; // 语句
                        } // 块结束
                    }, // 结束代码块
                ); // 语句
                ui.add_space(2.0); // 执行语句
                let _ = setting_row( // 绑定变量 _
                    ui, // 传入或列举 ui
                    compact, // 传入或列举 compact
                    "界面皮肤", // 执行语句
                    "星雾玻璃为本版默认；经典皮肤保留完整回退", // 执行语句
                    |ui| { // 执行语句
                        if segment(ui, self.cfg.ui_style != "classic", "星雾玻璃") { // 条件判断
                            self.cfg.ui_style = "aurora".to_string(); // 赋值 self.cfg.ui_style
                            theme::set_ui_style("aurora"); // 字段/参数 theme
                            theme::apply(ui.ctx(), self.cfg.theme == 1); // 字段/参数 theme
                            ui.ctx().request_repaint(); // 执行语句
                        } // 结束代码块
                        if segment(ui, self.cfg.ui_style == "classic", "经典") { // 条件判断
                            self.cfg.ui_style = "classic".to_string(); // 赋值 self.cfg.ui_style
                            theme::set_ui_style("classic"); // 字段/参数 theme
                            theme::apply(ui.ctx(), self.cfg.theme == 1); // 字段/参数 theme
                            ui.ctx().request_repaint(); // 执行语句
                        } // 结束代码块
                    }, // 结束代码块
                ); // 执行语句
                ui.add_space(2.0); // 执行语句
                let _ = setting_row( // 绑定变量 _
                    ui, // 传入或列举 ui
                    compact, // 传入或列举 compact
                    "玻璃质感", // 执行语句
                    "高 = 噪点 + 高光；标准 = 轻量；关闭 = 纯色", // 赋值 "高
                    |ui| { // 执行语句
                        if segment(ui, self.cfg.glass_quality == "high", "高") { // 条件判断
                            self.cfg.glass_quality = "high".to_string(); // 赋值 self.cfg.glass_quality
                            theme::set_glass_quality("high"); // 字段/参数 theme
                            theme::apply(ui.ctx(), self.cfg.theme == 1); // 字段/参数 theme
                            ui.ctx().request_repaint(); // 执行语句
                        } // 结束代码块
                        if segment(ui, self.cfg.glass_quality == "standard", "标准") { // 条件判断
                            self.cfg.glass_quality = "standard".to_string(); // 赋值 self.cfg.glass_quality
                            theme::set_glass_quality("standard"); // 字段/参数 theme
                            theme::apply(ui.ctx(), self.cfg.theme == 1); // 字段/参数 theme
                            ui.ctx().request_repaint(); // 执行语句
                        } // 结束代码块
                        if segment(ui, self.cfg.glass_quality == "off", "关闭") { // 条件判断
                            self.cfg.glass_quality = "off".to_string(); // 赋值 self.cfg.glass_quality
                            theme::set_glass_quality("off"); // 字段/参数 theme
                            theme::apply(ui.ctx(), self.cfg.theme == 1); // 字段/参数 theme
                            ui.ctx().request_repaint(); // 执行语句
                        } // 结束代码块
                    }, // 结束代码块
                ); // 执行语句
                ui.add_space(2.0); // 执行语句
                let _ = setting_row( // 绑定变量 _
                    ui, // 传入或列举 ui
                    compact, // 传入或列举 compact
                    "减少动效", // 执行语句
                    "关闭悬停光效与多余动画，适合远程桌面 / 晕动敏感", // 执行语句
                    |ui| { // 执行语句
                        let mut value = self.cfg.reduce_motion; // 声明可变变量 value
                        if ui_kit::switch(ui, &mut value).changed() { // 条件判断
                            self.cfg.reduce_motion = value; // 赋值 self.cfg.reduce_motion
                            theme::set_reduce_motion(value); // 字段/参数 theme
                            ui.ctx().request_repaint(); // 执行语句
                        } // 结束代码块
                    }, // 结束代码块
                ); // 执行语句
                if cfg!(windows) { // 条件判断
                    ui.add_space(2.0); // 执行语句
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "Windows 系统材质", // 执行语句
                        "Win11 22H2+ 可尝试 Mica；失败自动回退，重启生效", // 执行语句
                        |ui| { // 执行语句
                            let mut value = self.cfg.window_material; // 声明可变变量 value
                            if ui_kit::switch(ui, &mut value).changed() { // 条件判断
                                self.cfg.window_material = value; // 赋值 self.cfg.window_material
                            } // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                    ui.add_space(2.0); // 执行语句
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "动态壁纸引擎", // 执行语句
                        "Media Foundation 原生低占用（失败自动回退 mpv）", // 执行语句
                        |ui| { // 执行语句
                            let mut changed = false; // 声明可变变量 changed
                            if segment( // 条件判断
                                ui, // 传入或列举 ui
                                self.cfg.live_backend == wp_domain::config::LiveBackend::MediaFoundation, // 执行语句
                                "Media Foundation", // 执行语句
                            ) { // 执行语句
                                self.cfg.live_backend = wp_domain::config::LiveBackend::MediaFoundation; // 赋值 self.cfg.live_backend
                                changed = true; // 赋值 changed
                            } // 结束代码块
                            if segment( // 条件判断
                                ui, // 传入或列举 ui
                                self.cfg.live_backend == wp_domain::config::LiveBackend::Mpv, // 执行语句
                                "mpv", // 执行语句
                            ) { // 执行语句
                                self.cfg.live_backend = wp_domain::config::LiveBackend::Mpv; // 赋值 self.cfg.live_backend
                                changed = true; // 赋值 changed
                            } // 结束代码块
                            if changed { // 条件判断
                                wp_engine_wallpaper::wallpaper::livewall::set_windows_options( // 字段/参数 wp_engine_wallpaper
                                    self.cfg.live_backend, // 执行语句
                                    self.cfg.live_gpu, // 执行语句
                                    self.cfg.live_pause_on_occluded, // 执行语句
                                ); // 执行语句
                                self.cfg.save(); // 执行语句
                                if let Some(active) = self.live_video_active.clone() { // 模式匹配条件分支
                                    self.dispatch_live(LiveCmd::Set(active)); // 调用 dispatch_live
                                } // 结束代码块
                            } // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                    ui.add_space(2.0); // 执行语句
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "动态壁纸显卡", // 执行语句
                        "仅 Media Foundation 生效；换卡后立即重建播放器", // 执行语句
                        |ui| { // 执行语句
                            let mut changed = false; // 声明可变变量 changed
                            for (mode, label) in [ // 遍历循环
                                (wp_domain::config::LiveGpuMode::HighPerformance, "独显"), // 执行语句
                                (wp_domain::config::LiveGpuMode::PowerSaving, "核显"), // 执行语句
                                (wp_domain::config::LiveGpuMode::Auto, "自动"), // 执行语句
                            ] { // 执行语句
                                if segment(ui, self.cfg.live_gpu == mode, label) { // 条件判断
                                    self.cfg.live_gpu = mode; // 赋值 self.cfg.live_gpu
                                    changed = true; // 赋值 changed
                                } // 结束代码块
                            } // 结束代码块
                            if changed { // 条件判断
                                wp_engine_wallpaper::wallpaper::livewall::set_windows_options( // 字段/参数 wp_engine_wallpaper
                                    self.cfg.live_backend, // 执行语句
                                    self.cfg.live_gpu, // 执行语句
                                    self.cfg.live_pause_on_occluded, // 执行语句
                                ); // 执行语句
                                self.cfg.save(); // 执行语句
                                if self.cfg.live_backend == wp_domain::config::LiveBackend::MediaFoundation { // 条件判断
                                    if let Some(active) = self.live_video_active.clone() { // 模式匹配条件分支
                                        self.dispatch_live(LiveCmd::Set(active)); // 调用 dispatch_live
                                    } // 结束代码块
                                } // 结束代码块
                            } // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                    ui.add_space(2.0); // 执行语句
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "窗口遮挡自动暂停", // 执行语句
                        "桌面被最大化/全屏窗口覆盖时自动暂停动态壁纸以省显卡", // 执行语句
                        |ui| { // 执行语句
                            let mut value = self.cfg.live_pause_on_occluded; // 声明可变变量 value
                            if ui_kit::switch(ui, &mut value).changed() { // 条件判断
                                self.cfg.live_pause_on_occluded = value; // 赋值 self.cfg.live_pause_o...
                                wp_engine_wallpaper::wallpaper::livewall::set_windows_options( // 字段/参数 wp_engine_wallpaper
                                    self.cfg.live_backend, // 执行语句
                                    self.cfg.live_gpu, // 执行语句
                                    self.cfg.live_pause_on_occluded, // 执行语句
                                ); // 执行语句
                                self.cfg.save(); // 执行语句
                            } // 结束代码块
                        }, // 结束代码块
                    ); // 执行语句
                } // 结束代码块
            }); // 语句
        ui.add_space(12.0); // 语句

        // Section visibility ------------------------------------------------
        egui::Frame::none()
            .fill(theme::card())
            .stroke(Stroke::new(1.0_f32, theme::border()))
            .rounding(Rounding::same(14.0))
            .shadow(egui::epaint::Shadow {
                offset: egui::vec2(0.0, 3.0),
                blur: 12.0,
                spread: 0.0,
                color: theme::shadow(),
            })
            .inner_margin(egui::Margin::symmetric(18.0, 16.0))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                section_header(ui, "功能分区显示");
                let compact = self.compact;
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "壁纸、音乐与视频始终显示；勾选控制其他扩展分区在侧栏与底栏中的显示，即时生效。",
                    )
                    .size(11.5)
                    .color(theme::subtext()),
                );
                ui.add_space(10.0);

                let rows = [
                    (
                        "硬件",
                        "Aura 灯效 · 键盘 · 鼠标 · 风扇 · ADU 守护",
                        Section::Hardware,
                    ),
                    (
                        "智能感知",
                        "人走锁屏 · 人回提示 · 摄像头识别",
                        Section::Sense,
                    ),
                    (
                        "远程桌面",
                        "远程连接 · 本机共享 · 端到端加密",
                        Section::Remote,
                    ),
                ];
                for (idx, (label, desc, section)) in rows.into_iter().enumerate() {
                    if idx > 0 {
                        ui.add_space(4.0);
                    }
                    let mut visible = match section {
                        Section::Hardware => self.cfg.sections.hardware,
                        Section::Sense => self.cfg.sections.sense,
                        Section::Remote => self.cfg.sections.remote,
                        _ => true,
                    };
                    let mut changed = false;
                    let _ = setting_row(ui, compact, label, desc, |ui| {
                        ui.with_layout(
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                if ui.checkbox(&mut visible, "显示").changed() {
                                    changed = true;
                                }
                            },
                        );
                    });
                    if changed {
                        match section {
                            Section::Hardware => self.cfg.sections.hardware = visible,
                            Section::Sense => self.cfg.sections.sense = visible,
                            Section::Remote => self.cfg.sections.remote = visible,
                            _ => {}
                        }
                        self.cfg.save();
                        self.status = if visible {
                            format!("已显示「{label}」分区")
                        } else {
                            format!("已隐藏「{label}」分区")
                        };
                        ui.ctx().request_repaint();
                    }
                }
            });
        ui.add_space(12.0);

        // Behaviour ---------------------------------------------------------（中文说明）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(ui.available_width()); // 执行语句
                section_header(ui, "启动与通用行为"); // 调用 section_header
                ui.add_space(12.0); // 语句
                let compact = self.compact; // 变量 compact
                                            // Windows/macOS/Linux use login items; Android uses a boot（中文说明：窗口）
                                            // receiver. iOS deliberately has no equivalent.（中文说明）
                if wp_infra_platform::platform::autostart::supported() { // 条件判断
                    // 条件分支
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "开机自动启动", // 执行语句
                        "登录系统后自动运行本程序", // 执行语句
                        |ui| { // 执行语句
                            // 调用 setting_row
                            let mut auto = self.cfg.autostart; // 变量 auto
                            let changed = ui_kit::switch(ui, &mut auto).changed(); // 绑定变量 changed
                            if changed { // 条件判断
                                // 条件分支
                                match wp_infra_platform::platform::autostart::set_enabled(auto) // 模式匹配分支
                                { // 开始代码块
                                    // 分支匹配
                                    Ok(_) => { // 返回成功结果
                                        // 匹配分支
                                        self.cfg.autostart = auto; // 语句
                                                                   // The toggle must survive closing to the（中文说明）
                                                                   // tray, not only a full process exit.（中文说明）
                                        self.cfg.save(); // 执行语句
                                        self.status = if auto { // 赋值 self.status
                                            // 语句
                                            "已开启开机自启".to_string() // 语句
                                        } else { // 否则分支
                                            // 语句
                                            "已关闭开机自启".to_string() // 语句
                                        }; // 块结束
                                    } // 块结束
                                    Err(e) => { // 返回错误结果
                                        // 匹配分支
                                        self.cfg.autostart = !auto; // 语句
                                        self.status = format!("开机自启设置失败：{e}"); // 赋值 self.status
                                        // 语句
                                    } // 块结束
                                } // 块结束
                            } // 块结束
                        }, // 结束代码块
                    ); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // 问题上报 -----------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(ui.available_width()); // 执行语句
                section_header(ui, "问题上报"); // 调用 section_header
                let compact = self.compact; // 变量 compact
                ui.add_space(4.0); // 语句
                ui.label( // 语句
                    RichText::new("内置监控线程：界面卡死 / 崩溃 / 功能异常会先写入本地日志，并自动上报到 GitHub Issues（不含网络错误）。上报内容包含运行环境、最近操作与本地日志尾部，便于定位。未填 Token 时改为打开「预填好内容的」提交页面，点一下即可。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                let _ = setting_row( // 绑定变量 _
                    ui, // 传入或列举 ui
                    compact, // 传入或列举 compact
                    "自动上报", // 执行语句
                    "出错时自动收集现场并上报，帮助快速定位修复", // 执行语句
                    |ui| { // 执行语句
                        // 调用 setting_row
                        let mut en = self.cfg.report_enabled; // 变量 en
                        let changed = ui_kit::switch(ui, &mut en).changed(); // 绑定变量 changed
                        if changed { // 条件判断
                            // 条件分支
                            self.cfg.report_enabled = en; // 语句
                            crate::report_api::set_enabled(en); // 调用 set_enabled
                        } // 块结束
                    }, // 结束代码块
                ); // 语句
                ui.add_space(8.0); // 语句
                ui.separator(); // 语句
                ui.add_space(8.0); // 语句
                let _ = setting_row( // 绑定变量 _
                    ui, // 传入或列举 ui
                    compact, // 传入或列举 compact
                    "GitHub Token", // 执行语句
                    "默认不内置令牌；通过环境变量 WALLPAPER_REPORT_TOKEN 配置后才静默提交，否则打开预填页面", // 执行语句
                    |ui| { // 执行语句
                        if crate::report_api::has_token() { // 条件判断
                            chip(ui, "已配置", theme::accent_soft(), theme::ok()); // 调用 chip
                        } else { // 否则分支
                            chip( // 调用 chip
                                ui, // 传入或列举 ui
                                "未配置 · 使用网页提交", // 执行语句
                                theme::accent_soft(), // 字段/参数 theme
                                theme::subtext(), // 字段/参数 theme
                            ); // 执行语句
                        } // 块结束
                    }, // 结束代码块
                ); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if ghost_button(ui, "立即上报当前状态").clicked() { // 条件判断
                        // 条件分支
                        crate::report_api::report_manual(); // 调用 report_manual
                        self.status = "已生成问题上报（本地日志 + GitHub）".to_string(); // 赋值 self.status
                        // 语句
                    } // 块结束
                    if ghost_button(ui, "打开 Issues 页面").clicked() { // 条件判断
                        // 条件分支
                        open_url(crate::report_api::ISSUES_URL); // 调用 open_url
                    } // 块结束
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("本地日志：{}", crate::report_api::log_path().display())) // 调用 new
                            .size(10.5) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                }); // 语句
            }); // 语句
        ui.add_space(12.0); // 语句

        // Resident & hotkey -------------------------------------------------（中文说明）
        if !wp_infra_platform::platform::is_mobile() { // 条件判断
            // 条件分支
            egui::Frame::none() // 调用 none
                .fill(theme::card()) // 语句
                .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
                .rounding(Rounding::same(14.0)) // 语句
                .shadow(egui::epaint::Shadow { // 调用方法 shadow
                    // 语句
                    offset: egui::vec2(0.0, 3.0), // 字段 offset
                    blur: 12.0,                   // 字段 blur
                    spread: 0.0,                  // 字段 spread
                    color: theme::shadow(),       // 字段 color
                }) // 语句
                .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
                .show(ui, |ui| { // 调用方法 show
                    // 语句
                    section_header(ui, "托盘与快捷键"); // 调用 section_header
                    let compact = self.compact; // 变量 compact
                    ui.add_space(4.0); // 语句
                    ui.label( // 语句
                    RichText::new("关闭窗口（右上角 ×）后会隐藏到系统托盘：Windows 右下角通知区域 / macOS 菜单栏 / Linux 状态区，程序继续在后台运行。托盘图标会尽量保持常驻显示；单击托盘图标可重新打开窗口，右键菜单可退出。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                    #[cfg(windows)] // 语句
                    { // 开始代码块
                        // 语句
                        if ghost_button(ui, "打开托盘设置（把图标设为始终显示）").clicked() // 条件判断
                        { // 开始代码块
                            // 条件分支
                            // Use rundll32 (GUI subsystem) so no console window flashes.（中文说明：窗口）
                            let _ = std::process::Command::new("rundll32.exe") // 变量 _
                                .args(["url.dll,FileProtocolHandler", "ms-settings:taskbar"]) // 语句
                                .spawn(); // 语句
                        } // 块结束
                    } // 块结束
                    ui.add_space(12.0); // 语句
                    let tray_desc = if self.tray.is_some() { // 绑定变量 tray_desc
                        // 变量 tray_desc
                        "托盘图标已就绪" // 语句
                    } else { // 否则分支
                        // 语句
                        "当前环境无系统托盘，将改用全局快捷键隐藏 / 唤回" // 语句
                    }; // 块结束
                    let _ = setting_row(ui, compact, "系统托盘", tray_desc, |ui| { // 绑定变量 _
                        // 调用 setting_row
                        if self.tray.is_some() { // 条件判断
                            // 条件分支
                            chip(ui, "可用", theme::accent_soft(), theme::ok()); // 调用 chip
                        // 调用 chip
                        } else { // 否则分支
                            // 语句
                            chip(ui, "不可用", theme::extreme(), theme::subtext()); // 调用 chip
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(8.0); // 语句
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "关闭时隐藏到托盘", // 执行语句
                        "关闭窗口后隐藏到通知区域，轮播 / 每日壁纸继续运行", // 执行语句
                        |ui| { // 执行语句
                            // 调用 setting_row
                            let mut cb = self.cfg.close_to_background; // 变量 cb
                            let changed = ui_kit::switch(ui, &mut cb).changed(); // 绑定变量 changed
                            if changed { // 条件判断
                                // 条件分支
                                self.cfg.close_to_background = cb; // 语句
                            } // 块结束
                        }, // 结束代码块
                    ); // 语句
                    ui.add_space(8.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(8.0); // 语句
                    let reg = self.hotkey.is_registered(); // 变量 reg
                    let hotkey_desc = if reg { // 绑定变量 hotkey_desc
                        // 变量 hotkey_desc
                        format!("{}：显示 / 隐藏窗口", self.hotkey.label()) // 语句
                    } else { // 否则分支
                        // 语句
                        "注册失败：快捷键可能被其它软件占用".to_string() // 语句
                    }; // 块结束
                    let _ = setting_row(ui, compact, "全局快捷键", &hotkey_desc, |ui| { // 绑定变量 _
                        // 调用 setting_row
                        if reg { // 条件判断
                            // 条件分支
                            let txt = format!("已注册 · {}", self.hotkey.label()); // 变量 txt
                            chip(ui, &txt, theme::accent_soft(), theme::ok()); // 调用 chip
                        } else { // 否则分支
                            // 语句
                            let txt = format!("注册失败 (code {})", self.hotkey.error_code()); // 变量 txt
                            chip(ui, &txt, theme::extreme(), theme::subtext()); // 调用 chip
                        } // 块结束
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(8.0); // 语句
                    let _ = setting_row( // 绑定变量 _
                        ui, // 传入或列举 ui
                        compact, // 传入或列举 compact
                        "隐藏 / 退出", // 执行语句
                        "隐藏到托盘继续运行（含智能感知），或彻底退出并停止摄像头", // 执行语句
                        |ui| { // 执行语句
                            // 调用 setting_row
                            if ghost_button(ui, "退出应用").clicked() { // 条件判断
                                // 条件分支
                                actions.push(Action::Quit); // 语句
                            } // 块结束
                            if ghost_button(ui, "隐藏到托盘").clicked() { // 条件判断
                                // 条件分支
                                actions.push(Action::HideToTray); // 语句
                            } // 块结束
                        }, // 结束代码块
                    ); // 语句
                }); // 语句
            ui.add_space(12.0); // 语句
        } // 块结束

        // Display & compatibility -------------------------------------------（中文说明：显示器）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                section_header(ui, "显示与兼容"); // 调用 section_header
                ui.add_space(10.0); // 语句
                let (pw, ph) = self.primary_res; // 调用 let
                let res_txt = if pw > 0 && ph > 0 { // 绑定变量 res_txt
                    // 变量 res_txt
                    format!("主屏 {}×{}", pw, ph) // 语句
                } else { // 否则分支
                    // 语句
                    "主屏分辨率未知".to_string() // 语句
                }; // 块结束
                ui.label( // 执行语句
                    // 语句
                    RichText::new(format!( // 执行语句
                        // 调用 new
                        "检测到 {} 台显示器 · {} · 当前主题 {}", // 语句
                        self.monitors,                           // 语句
                        res_txt,                                 // 语句
                        if self.cfg.theme == 1 { // 条件判断
                            "深色" // 执行语句
                        } else { // 否则分支
                            "浅色" // 执行语句
                        }  // 条件分支
                    )) // 语句
                    .size(12.0) // 语句
                    .color(theme::text()), // 语句
                ); // 块结束
                ui.add_space(6.0); // 语句
                ui.label( // 语句
                    RichText::new("壁纸将应用到所有显示器（Windows 通过系统 API）。高 DPI 缩放由系统自动适配。") // 调用 new
                        .size(11.0) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Lock screen -------------------------------------------------------（中文说明：加锁、屏幕）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                section_header(ui, "锁屏壁纸"); // 调用 section_header
                ui.add_space(4.0); // 语句
                ui.label( // 语句
                        RichText::new("把当前静态壁纸设为系统锁屏；动态壁纸会先截取一帧再设为静态锁屏。Windows 通过 PersonalizationCSP 写入 HKLM，首次点击会弹出系统管理员授权（UAC），点「是」后自动完成，无需手动以管理员身份运行；Ubuntu / GNOME 通过 gsettings 设置锁屏 picture-uri；macOS 锁屏跟随系统壁纸。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(12.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if primary_button(ui, "将当前静态壁纸设为静态锁屏").clicked() { // 条件判断
                        // 条件分支
                        self.set_lock_from_current(); // 语句
                    } // 块结束
                    ui.label( // 执行语句
                        // 语句
                        RichText::new("当前壁纸会同步应用到锁屏") // 调用 new
                            .size(11.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                }); // 语句
            }); // 语句
        ui.add_space(12.0); // 语句

        // Config file -------------------------------------------------------（中文说明：配置、文件）
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(ui.available_width()); // 执行语句
                section_header(ui, "配置文件"); // 调用 section_header
                ui.add_space(10.0); // 语句
                egui::Frame::none() // 调用 none
                    .fill(theme::extreme()) // 语句
                    .rounding(Rounding::same(8.0)) // 语句
                    .inner_margin(egui::Margin::symmetric(11.0, 7.0)) // 语句
                    .show(ui, |ui| { // 调用方法 show
                        // 语句
                        ui.label( // 执行语句
                            // 语句
                            RichText::new( // 执行语句
                                wp_domain::config::config_path() // 字段/参数 wp_domain
                                    .display() // 调用方法 display
                                    .to_string(), // 类型/字符串转换
                            ) // 调用 new
                            .size(12.0) // 语句
                            .color(theme::subtext()), // 语句
                        ); // 块结束
                    }); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if ghost_button(ui, "打开配置目录").clicked() { // 条件判断
                        // 条件分支
                        actions.push(Action::OpenConfig); // 语句
                    } // 块结束
                    if primary_button(ui, "立即保存").clicked() { // 条件判断
                        // 条件分支
                        actions.push(Action::Save); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        ui.add_space(12.0); // 语句
        ui.label( // 语句
            RichText::new("提示：Windows 使用系统 API 设置壁纸并写入显示方式；Linux 使用 GNOME(gsettings，含 picture-options) 或 feh；macOS 通过 System Events。开机自启在 Windows 写入 Run 注册表、macOS 写入 LaunchAgent、Linux 写入 autostart .desktop。") // 调用 new
                .size(11.5) // 语句
                .color(theme::subtext()), // 语句
        ); // 块结束
    } // 块结束

    fn ui_wallpaper_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_wallpaper_settings
        page_title(ui, "壁纸设置", "显示方式 · 扫描 · 每日壁纸"); // 调用 page_title
        ui.add_space(14.0); // 执行语句

        settings_card(ui, "显示方式", |ui| { // 调用 settings_card
            let compact = self.compact; // 绑定变量 compact
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "显示方式", // 执行语句
                "填充 / 适应 / 拉伸 / 居中 / 平铺", // 执行语句
                |ui| { // 执行语句
                    let before_fit = self.cfg.fit; // 绑定变量 before_fit
                    let fit_text = if compact { // 绑定变量 fit_text
                        self.cfg.fit.short() // 执行语句
                    } else { // 否则分支
                        self.cfg.fit.label() // 执行语句
                    }; // 结束代码块
                    egui::ComboBox::from_id_salt("fit_combo_wallpaper_settings") // 字段/参数 egui
                        .selected_text(fit_text) // 调用方法 selected_text
                        .width(if compact { 116.0 } else { 200.0 }) // 调用方法 width
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            for f in Fit::all() { // 遍历循环
                                let t = if compact { f.short() } else { f.label() }; // 绑定变量 t
                                ui.selectable_value(&mut self.cfg.fit, f, t); // 执行语句
                            } // 结束代码块
                        }); // 结束代码块
                    if self.cfg.fit != before_fit { // 条件判断
                        actions.push(Action::ReapplyCurrent); // 执行语句
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "检测到 {} 台显示器 · 主屏 {}×{}；壁纸会应用到所有显示器。", // 执行语句
                    self.monitors, self.primary_res.0, self.primary_res.1 // 执行语句
                )) // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "扫描", |ui| { // 调用 settings_card
            let compact = self.compact; // 绑定变量 compact
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "扫描包含子文件夹", // 执行语句
                "载入本地壁纸库时递归子目录", // 执行语句
                |ui| { // 执行语句
                    let mut rc = self.cfg.recursive; // 声明可变变量 rc
                    let changed = ui_kit::switch(ui, &mut rc).changed(); // 绑定变量 changed
                    if changed { // 条件判断
                        self.cfg.recursive = rc; // 赋值 self.cfg.recursive
                        actions.push(Action::Rescan); // 执行语句
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "仅壁纸尺寸", // 执行语句
                "过滤掉图标、小图、竖图（≥1280×720）", // 执行语句
                |ui| { // 执行语句
                    let mut wo = self.cfg.wallpaper_only; // 声明可变变量 wo
                    let changed = ui_kit::switch(ui, &mut wo).changed(); // 绑定变量 changed
                    if changed { // 条件判断
                        self.cfg.wallpaper_only = wo; // 赋值 self.cfg.wallpaper_only
                        actions.push(Action::Rescan); // 执行语句
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new("当前目录").size(10.0).color(theme::faint())); // 执行语句
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    self.cfg // 执行语句
                        .folder // 调用方法 folder
                        .as_ref() // 调用方法 as_ref
                        .map(|p| ellipsis(&p.display().to_string(), if compact { 44 } else { 92 })) // 映射转换值
                        .unwrap_or_else(|| "（未选择文件夹）".to_string()), // 调用方法 unwrap_or_else
                ) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "每日壁纸与锁屏", |ui| { // 调用 settings_card
            let compact = self.compact; // 绑定变量 compact
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "自动每日换壁纸", // 执行语句
                "每天获取必应每日图；首次开启会立即获取", // 执行语句
                |ui| { // 执行语句
                    let mut d = self.cfg.daily_online; // 声明可变变量 d
                    let changed = ui_kit::switch(ui, &mut d).changed(); // 绑定变量 changed
                    if changed { // 条件判断
                        self.cfg.daily_online = d; // 赋值 self.cfg.daily_online
                        if d { // 条件判断
                            self.online_boot_checked = true; // 赋值 self.online_boot_checked
                            if self.online_img.is_none() { // 条件判断
                                self.start_online_fetch(0); // 调用 start_online_fetch
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "获取后自动设为桌面", // 执行语句
                "每日图下载完成后直接应用到桌面", // 执行语句
                |ui| { // 执行语句
                    let mut a = self.cfg.online_auto_set; // 声明可变变量 a
                    let changed = ui_kit::switch(ui, &mut a).changed(); // 绑定变量 changed
                    if changed { // 条件判断
                        self.cfg.online_auto_set = a; // 赋值 self.cfg.online_auto_set
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(10.0); // 执行语句
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "把当前静态壁纸设为系统锁屏；Windows 首次会弹出管理员授权（UAC），\
                     动态壁纸会先截取一帧再设为静态锁屏。", // 执行语句
                ) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            if primary_button(ui, "将当前静态壁纸设为静态锁屏").clicked() { // 条件判断
                self.set_lock_from_current(); // 调用 set_lock_from_current
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "轮播", |ui| { // 调用 settings_card
            let compact = self.compact; // 绑定变量 compact
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "随机顺序", // 执行语句
                "自动轮播时按随机顺序切换", // 执行语句
                |ui| { // 执行语句
                    let mut sh = self.cfg.shuffle; // 声明可变变量 sh
                    let changed = ui_kit::switch(ui, &mut sh).changed(); // 绑定变量 changed
                    if changed { // 条件判断
                        self.cfg.shuffle = sh; // 赋值 self.cfg.shuffle
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "轮播间隔 {} 秒 · 清单 {} 项；详细控制见「轮播」页。", // 执行语句
                    self.cfg.interval_secs, // 执行语句
                    self.cfg.slideshow.len() // 执行语句
                )) // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
    } // 结束代码块

    fn ui_music_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_music_settings
        page_title(ui, "音乐设置", "音乐目录 · 音乐音量 · 音乐循环"); // 调用 page_title
        ui.add_space(14.0); // 执行语句
        self.ui_media_settings(ui, actions, crate::media_api::Kind::Audio); // 调用 ui_media_settings
    } // 结束代码块

    fn ui_video_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_video_settings
        page_title(ui, "视频设置", "视频目录 · 视频音量 · 视频循环"); // 调用 page_title
        ui.add_space(14.0); // 执行语句
        self.ui_media_settings(ui, actions, crate::media_api::Kind::Video); // 调用 ui_media_settings
    } // 结束代码块

    fn ui_media_settings( // 定义函数 ui_media_settings
        &mut self, // 执行语句
        ui: &mut egui::Ui, // 字段/参数 ui
        actions: &mut Vec<Action>, // 字段/参数 actions
        kind: crate::media_api::Kind, // 字段/参数 kind
    ) { // 执行语句
        let compact = self.compact; // 绑定变量 compact
        let dirs = media_dirs_mut(&mut self.cfg.media, kind).clone(); // 绑定变量 dirs
        settings_card(ui, "媒体文件夹", |ui| { // 调用 settings_card
            ui.label( // 执行语句
                RichText::new(match kind { // 执行语句
                    crate::media_api::Kind::Audio => { // 匹配分支处理
                        "音乐库会递归扫描这些目录中的常见音频格式。" // 执行语句
                    } // 结束代码块
                    crate::media_api::Kind::Video => { // 匹配分支处理
                        "视频库会递归扫描这些目录中的常见视频格式。" // 执行语句
                    } // 结束代码块
                }) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            ui.add_space(10.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ghost_button(ui, "＋ 添加文件夹").clicked() { // 条件判断
                    actions.push(Action::Media( // 执行语句
                        crate::pages_api::media::MediaAction::PickFolder(kind), // 字段/参数 crate
                    )); // 执行语句
                } // 结束代码块
                if ghost_button(ui, "重新扫描").clicked() { // 条件判断
                    actions.push(Action::Media( // 执行语句
                        crate::pages_api::media::MediaAction::Rescan(kind), // 字段/参数 crate
                    )); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
            if dirs.is_empty() { // 条件判断
                ui.label( // 执行语句
                    RichText::new("还没有选择目录。") // 执行语句
                        .size(10.5) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } else { // 否则分支
                let mut remove = None; // 声明可变变量 remove
                for (i, d) in dirs.iter().enumerate() { // 遍历循环
                    ui.horizontal(|ui| { // 执行语句
                        let full = d.display().to_string(); // 绑定变量 full
                        let path_w = (ui.available_width() - 64.0).max(48.0); // 绑定变量 path_w
                        let resp = ui // 绑定变量 resp
                            .scope(|ui| { // 调用方法 scope
                                ui.set_max_width(path_w); // 执行语句
                                ui.add( // 执行语句
                                    egui::Label::new( // 字段/参数 egui
                                        RichText::new(full.as_str()) // 执行语句
                                            .size(10.5) // 调用方法 size
                                            .color(theme::subtext()), // 调用方法 color
                                    ) // 结束代码块
                                    .truncate() // 调用方法 truncate
                                    .selectable(false), // 调用方法 selectable
                                ) // 结束代码块
                            }) // 结束代码块
                            .inner; // 调用方法 inner
                        let _ = resp.on_hover_text(&full); // 绑定变量 _
                        if ghost_button(ui, "移除").clicked() { // 条件判断
                            remove = Some(i); // 赋值 remove
                        } // 结束代码块
                    }); // 结束代码块
                } // 结束代码块
                if let Some(i) = remove { // 模式匹配条件分支
                    actions.push(Action::Media( // 执行语句
                        crate::pages_api::media::MediaAction::RemoveFolder(kind, i), // 字段/参数 crate
                    )); // 执行语句
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "播放", |ui| { // 调用 settings_card
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                match kind { // 模式匹配分支
                    crate::media_api::Kind::Audio => "音乐音量", // 匹配分支处理
                    crate::media_api::Kind::Video => "视频音量", // 匹配分支处理
                }, // 结束代码块
                "0–130%，只影响本分区；播放中调整立即生效", // 执行语句
                |ui| { // 执行语句
                    let mut vol = self.cfg.media.volume_for(kind) as f32; // 声明可变变量 vol
                    if ui // 条件判断
                        .add_sized( // 调用方法 add_sized
                            egui::vec2(if compact { 160.0 } else { 220.0 }, 18.0), // 字段/参数 egui
                            egui::Slider::new(&mut vol, 0.0..=130.0).show_value(false), // 字段/参数 egui
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        actions.push(Action::Media( // 执行语句
                            crate::pages_api::media::MediaAction::Volume( // 字段/参数 crate
                                kind, vol as f64, // 执行语句
                            ), // 结束代码块
                        )); // 执行语句
                    } // 结束代码块
                    ui.label( // 执行语句
                        RichText::new(format!("{:.0}%", self.cfg.media.volume_for(kind))) // 执行语句
                            .size(10.5) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 执行语句
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                match kind { // 模式匹配分支
                    crate::media_api::Kind::Audio => "音乐列表循环", // 匹配分支处理
                    crate::media_api::Kind::Video => "视频列表循环", // 匹配分支处理
                }, // 结束代码块
                "播完最后一项后回到第一项（仅本分区）", // 执行语句
                |ui| { // 执行语句
                    let mut repeat = self.cfg.media.repeat_for(kind); // 声明可变变量 repeat
                    let changed = ui_kit::switch(ui, &mut repeat).changed(); // 绑定变量 changed
                    if changed { // 条件判断
                        self.cfg.media.set_repeat_for(kind, repeat); // 执行语句
                        actions.push(Action::Media( // 执行语句
                            crate::pages_api::media::MediaAction::Save, // 字段/参数 crate
                        )); // 执行语句
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
    } // 结束代码块

    fn ui_hardware_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_hardware_settings
        page_title(ui, "硬件设置", "Aura 灯效 · 采样 · 风扇"); // 调用 page_title
        ui.add_space(14.0); // 执行语句
        let compact = self.compact; // 绑定变量 compact

        settings_card(ui, "服务", |ui| { // 调用 settings_card
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "华硕硬件控制", // 执行语句
                "Aura 灯效 / 设备 / 控制面板 / Fan Xpert（仅 Windows）", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.armoury.enabled; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.armoury.enabled = on; // 赋值 self.cfg.armoury.enabled
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "ATK 键盘控制", // 执行语句
                "ATK YOGO75 PRO 键盘页的 HID 采样与下发（Evision V2）", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.armoury.keyboard.enabled; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.armoury.keyboard.enabled = on; // 赋值 self.cfg.armoury.keyb...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "达尔优 EM915 鼠标控制", // 执行语句
                "EM915 鼠标页的 HID 只读采样与显式下发（私有协议 FF00）", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.armoury.mouse.enabled; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.armoury.mouse.enabled = on; // 赋值 self.cfg.armoury.mous...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "采样间隔", // 执行语句
                "后台读取 Aura / 风扇状态的频率（毫秒）", // 执行语句
                |ui| { // 执行语句
                    let mut ms = self.cfg.armoury.poll_ms as f32; // 声明可变变量 ms
                    if ui // 条件判断
                        .add_sized( // 调用方法 add_sized
                            egui::vec2(if compact { 150.0 } else { 200.0 }, 18.0), // 字段/参数 egui
                            egui::Slider::new(&mut ms, 300.0..=5000.0) // 字段/参数 egui
                                .show_value(false) // 调用方法 show_value
                                .step_by(100.0), // 调用方法 step_by
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        self.cfg.armoury.poll_ms = ms.round() as u64; // 赋值 self.cfg.armoury.poll_ms
                    } // 结束代码块
                    ui.label( // 执行语句
                        RichText::new(format!("{} ms", self.cfg.armoury.poll_ms)) // 执行语句
                            .size(10.5) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 执行语句
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "Fan Xpert 首版只读（曲线编辑仅写入本地配置）；Aura 下发约需 10 秒，\
                     期间界面会显示「下发中」。", // 执行语句
                ) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "系统授权", |ui| { // 调用 settings_card
            let elevated = wp_infra_platform::platform::elevate::is_elevated(); // 绑定变量 elevated
            ui.label( // 执行语句
                RichText::new(if elevated { // 执行语句
                    "当前以管理员权限运行，可访问仅限 Administrators 的硬件通道。" // 执行语句
                } else { // 否则分支
                    "风扇实时读数等受限硬件通道需要管理员权限；可在这里直接弹出系统 UAC 授权并重启。" // 执行语句
                }) // 结束代码块
                .size(10.5) // 调用方法 size
                .color(if elevated { // 调用方法 color
                    theme::subtext() // 字段/参数 theme
                } else { // 否则分支
                    theme::amber() // 字段/参数 theme
                }), // 执行语句
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                ui_kit::badge( // 字段/参数 ui_kit
                    ui, // 传入或列举 ui
                    if elevated { // 条件判断
                        "管理员模式" // 执行语句
                    } else { // 否则分支
                        "普通权限" // 执行语句
                    }, // 结束代码块
                    if elevated { // 条件判断
                        theme::mint_soft() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber_soft() // 字段/参数 theme
                    }, // 结束代码块
                    if elevated { // 条件判断
                        theme::mint() // 字段/参数 theme
                    } else { // 否则分支
                        theme::amber() // 字段/参数 theme
                    }, // 结束代码块
                ); // 执行语句
                if !elevated && ui_kit::primary_button(ui, "请求管理员授权并重启", false).clicked() // 条件判断
                { // 开始代码块
                    actions.push(Action::RestartElevated); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "灯效", |ui| { // 调用 settings_card
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "写入前解除独占", // 执行语句
                "关闭时直接覆盖，可能让 Armoury Crate 失联", // 执行语句
                |ui| { // 执行语句
                    let mut ex = self.cfg.armoury.lighting.exclusive_on_write; // 声明可变变量 ex
                    if ui_kit::switch(ui, &mut ex).changed() { // 条件判断
                        self.cfg.armoury.lighting.exclusive_on_write = ex; // 赋值 self.cfg.armoury.ligh...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "跟随壁纸取色", // 执行语句
                "从当前壁纸提取强调色（后续里程碑）", // 执行语句
                |ui| { // 执行语句
                    let mut sync = self.cfg.armoury.lighting.sync_with_wallpaper; // 声明可变变量 sync
                    if ui_kit::switch(ui, &mut sync).changed() { // 条件判断
                        self.cfg.armoury.lighting.sync_with_wallpaper = sync; // 赋值 self.cfg.armoury.ligh...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "当前模式 key {} · 颜色 {} · 亮度 {}% · 速度 {}%", // 执行语句
                    self.cfg.armoury.lighting.mode, // 执行语句
                    self.cfg.armoury.lighting.color, // 执行语句
                    self.cfg.armoury.lighting.brightness, // 执行语句
                    self.cfg.armoury.lighting.speed // 执行语句
                )) // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "风扇", |ui| { // 调用 settings_card
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "接管控制", // 执行语句
                "需要管理员权限；普通会话只保存配置", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.armoury.fans.takeover; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.armoury.fans.takeover = on; // 赋值 self.cfg.armoury.fans...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "滞回温度", // 执行语句
                "曲线拐点之间的温度缓冲，避免转速频繁抖动", // 执行语句
                |ui| { // 执行语句
                    let mut h = self.cfg.armoury.fans.hysteresis_c as f32; // 声明可变变量 h
                    if ui // 条件判断
                        .add_sized( // 调用方法 add_sized
                            egui::vec2(if compact { 140.0 } else { 180.0 }, 18.0), // 字段/参数 egui
                            egui::Slider::new(&mut h, 0.0..=10.0).show_value(false), // 字段/参数 egui
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        self.cfg.armoury.fans.hysteresis_c = h.round() as u8; // 赋值 self.cfg.armoury.fans...
                    } // 结束代码块
                    ui.label( // 执行语句
                        RichText::new(format!("{} °C", self.cfg.armoury.fans.hysteresis_c)) // 执行语句
                            .size(10.5) // 调用方法 size
                            .color(theme::subtext()), // 调用方法 color
                    ); // 执行语句
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "当前预设 {} · 曲线 {} 个点；逐点编辑见「散热 Fan Xpert」。", // 执行语句
                    self.cfg.armoury.fans.preset, // 执行语句
                    self.cfg.armoury.fans.curve.len() // 执行语句
                )) // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
    } // 结束代码块

    fn ui_sense_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) { // 定义函数 ui_sense_settings
        page_title(ui, "识别设置", "定时验证 · 无摄像头不感知 · 人走锁屏"); // 调用 page_title
        ui.add_space(14.0); // 执行语句
        let compact = self.compact; // 绑定变量 compact

        settings_card(ui, "总开关", |ui| { // 调用 settings_card
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "智能感知", // 执行语句
                "有摄像头才启用：在场检测 · 人走锁屏 · 按间隔验证身份", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.sense.enable; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        actions.push(Action::SetSenseEnabled(on)); // 执行语句
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "摄像头", // 执行语句
                &format!( // 执行语句
                    "{} · 设备 {}（填 auto 自动选择）", // 执行语句
                    if self.sense_cam_live { // 条件判断
                        "正在出帧" // 执行语句
                    } else { // 否则分支
                        "未连接" // 执行语句
                    }, // 结束代码块
                    self.cfg.sense.camera_id // 执行语句
                ), // 结束代码块
                |ui| { // 执行语句
                    egui::Frame::none() // 字段/参数 egui
                        .fill(theme::extreme()) // 调用方法 fill
                        .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
                        .rounding(Rounding::same(8.0)) // 调用方法 rounding
                        .inner_margin(egui::Margin::symmetric(9.0, 4.0)) // 调用方法 inner_margin
                        .show(ui, |ui| { // 调用方法 show
                            ui.add_sized( // 执行语句
                                egui::vec2(if compact { 180.0 } else { 240.0 }, 20.0), // 字段/参数 egui
                                egui::TextEdit::singleline(&mut self.cfg.sense.camera_id) // 字段/参数 egui
                                    .frame(false), // 调用方法 frame
                            ); // 执行语句
                        }); // 结束代码块
                    if ui_kit::small_button(ui, "自动选择").clicked() { // 条件判断
                        self.cfg.sense.camera_id = "auto".to_string(); // 赋值 self.cfg.sense.camera_id
                    } // 结束代码块
                    if ui_kit::small_button(ui, "请求系统摄像头权限").clicked() { // 条件判断
                        actions.push(Action::RequestCameraPermission); // 执行语句
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let model_kind = self.cfg.sense.face_model; // 绑定变量 model_kind
            let sface_ready = wp_domain::domain::sense::model::ready(FaceModelKind::Sface128); // 绑定变量 sface_ready
            let arcface_ready = wp_domain::domain::sense::model::ready(FaceModelKind::ArcFace512); // 绑定变量 arcface_ready
            let model_ready = sface_ready && arcface_ready; // 绑定变量 model_ready
            let downloading = self.sense_model_rx.as_ref().map(|(kind, _, _)| *kind); // 绑定变量 downloading
            let desc = if model_ready { // 绑定变量 desc
                "SFace 128 维 + ArcFace 512 维均已就绪，两套模型同时参与识别".to_string() // 执行语句
            } else { // 否则分支
                format!( // 格式化字符串
                    "128 维{} · 512 维{}；缺失项会在后台自动下载，失败后 10 分钟重试", // 执行语句
                    if sface_ready { // 条件判断
                        "已就绪" // 执行语句
                    } else { // 否则分支
                        "未就绪" // 执行语句
                    }, // 结束代码块
                    if arcface_ready { // 条件判断
                        "已就绪" // 执行语句
                    } else { // 否则分支
                        "未就绪" // 执行语句
                    } // 结束代码块
                ) // 结束代码块
            }; // 结束代码块
            let _ = setting_row(ui, compact, "双模型识别", &desc, |ui| { // 绑定变量 _
                if model_ready { // 条件判断
                    ui.label(RichText::new("已就绪").size(10.0).color(theme::mint())); // 执行语句
                } else if let Some(kind) = downloading { // 否则若满足条件
                    ui.label( // 执行语句
                        RichText::new(format!("{} 下载中", kind.label())) // 执行语句
                            .size(10.0) // 调用方法 size
                            .color(theme::amber()), // 调用方法 color
                    ); // 执行语句
                } else { // 否则分支
                    if ui_kit::small_button(ui, "下载缺失依赖").clicked() { // 条件判断
                        actions.push(Action::DownloadSenseDependencies); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let runtime_ready = // 绑定变量 runtime_ready
                self.sense_runtime_ready || crate::sense_api::runtime_present(); // 执行语句
            let runtime_busy = self.sense_runtime_rx.is_some(); // 绑定变量 runtime_busy
            let runtime_retry_in = self // 绑定变量 runtime_retry_in
                .sense_runtime_retry_at // 调用方法 sense_runtime_retry_at
                .map(|at| at.saturating_duration_since(Instant::now())) // 映射转换值
                .filter(|_| !runtime_ready); // 按条件过滤
            let runtime_desc = if runtime_ready { // 绑定变量 runtime_desc
                if cfg!(windows) { // 条件判断
                    "ONNX Runtime + DirectML 已就绪；推理优先使用 GPU，不可用时回退 CPU" // 执行语句
                } else { // 否则分支
                    "当前平台使用 CPU 推理，无需额外运行库" // 执行语句
                } // 结束代码块
            } else if runtime_busy { // 否则若满足条件
                "正在后台下载 ONNX Runtime + DirectML；下载期间仍可回退 CPU" // 执行语句
            } else { // 否则分支
                "Windows GPU 加速依赖未就绪；失败后每 10 分钟自动重试，也可手动下载" // 执行语句
            }; // 结束代码块
            let _ = setting_row(ui, compact, "推理运行库", runtime_desc, |ui| { // 绑定变量 _
                if runtime_ready { // 条件判断
                    ui.label(RichText::new("已就绪").size(10.0).color(theme::mint())); // 执行语句
                } else if runtime_busy { // 否则若满足条件
                    ui.label(RichText::new("下载中").size(10.0).color(theme::amber())); // 执行语句
                } else if ui_kit::small_button(ui, "手动下载运行库").clicked() { // 否则若满足条件
                    actions.push(Action::DownloadSenseDependencies); // 执行语句
                } // 结束代码块
            }); // 结束代码块
            if let Some(error) = self.sense_runtime_error.as_ref() { // 模式匹配条件分支
                ui.label( // 执行语句
                    RichText::new(format!("最近一次运行库下载失败：{error}")) // 执行语句
                        .size(9.0) // 调用方法 size
                        .color(theme::danger()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            if let Some(retry) = runtime_retry_in { // 模式匹配条件分支
                ui.label( // 执行语句
                    RichText::new(format!( // 执行语句
                        "{} 分 {} 秒后自动重试", // 执行语句
                        retry.as_secs() / 60, // 执行语句
                        retry.as_secs() % 60 // 执行语句
                    )) // 执行语句
                    .size(9.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
            ui.horizontal_wrapped(|ui| { // 执行语句
                ui.label(RichText::new("阈值主模型").size(9.5).color(theme::faint())); // 执行语句
                for kind in FaceModelKind::ALL { // 遍历循环
                    if ui // 条件判断
                        .selectable_label(kind == model_kind, kind.label()) // 调用方法 selectable_label
                        .clicked() // 调用方法 clicked
                        && kind != model_kind // 执行语句
                    { // 开始代码块
                        actions.push(Action::SetFaceModel(kind)); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "录入一次同时生成两套特征；512 维对侧脸、远距离和暗光更稳，128 维作为低开销补充，无需切换或重新录入。", // 执行语句
                ) // 结束代码块
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            if !self.sense_cam_status.is_empty() { // 条件判断
                ui.label(RichText::new(&self.sense_cam_status).size(9.5).color( // 执行语句
                    if self.sense_cam_live { // 条件判断
                        theme::mint() // 字段/参数 theme
                    } else { // 否则分支
                        theme::faint() // 字段/参数 theme
                    }, // 结束代码块
                )); // 执行语句
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "隐私与稳定性", |ui| { // 调用 settings_card
            let auto = self.cfg.sense.auto_unlock; // 绑定变量 auto
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "人回自动唤醒", // 执行语句
                if auto { // 条件判断
                    "应用锁屏可直接解除；系统锁屏只能唤醒，仍需 Windows 认证" // 执行语句
                } else { // 否则分支
                    "关闭后回到座位不会自动唤醒" // 执行语句
                }, // 结束代码块
                |ui| { // 执行语句
                    let mut on = self.cfg.sense.auto_unlock; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.sense.auto_unlock = on; // 赋值 self.cfg.sense.auto_u...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "预览打码", // 执行语句
                "在摄像头画面上遮挡人脸，避免旁观者看到细节", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.sense.privacy_mask; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.sense.privacy_mask = on; // 赋值 self.cfg.sense.privac...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "全屏时豁免", // 执行语句
                "视频 / 游戏 / 演示期间不判定离开", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.sense.exempt_fullscreen; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.sense.exempt_fullscreen = on; // 赋值 self.cfg.sense.exempt...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.separator(); // 执行语句
            ui.add_space(8.0); // 执行语句
            let _ = setting_row( // 绑定变量 _
                ui, // 传入或列举 ui
                compact, // 传入或列举 compact
                "陌生人快照", // 执行语句
                "检测到未授权人脸时保存一帧（隐私敏感，默认关）", // 执行语句
                |ui| { // 执行语句
                    let mut on = self.cfg.sense.stranger_snapshot; // 声明可变变量 on
                    if ui_kit::switch(ui, &mut on).changed() { // 条件判断
                        self.cfg.sense.stranger_snapshot = on; // 赋值 self.cfg.sense.strang...
                    } // 结束代码块
                }, // 结束代码块
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(12.0); // 执行语句

        settings_card(ui, "判定", |ui| { // 调用 settings_card
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "离开判定 {}s · 身份每 {} 分钟验证一次 · 连续失败 {} 次锁定 · SFace 128 阈值 {:.0}% · ArcFace 512 阈值 {:.0}% · 二次确认 {} · 陌生人锁定 {} · 授权人脸 {} 位", // 执行语句
                    self.cfg.sense.away_secs, // 执行语句
                    self.cfg.sense.verify_interval_secs / 60, // 执行语句
                    self.cfg.sense.verify_fail_limit, // 执行语句
                    self.cfg.sense.face_threshold_for(FaceModelKind::Sface128) * 100.0, // 执行语句
                    self.cfg.sense.face_threshold_for(FaceModelKind::ArcFace512) * 100.0, // 执行语句
                    if self.cfg.sense.confirm_second_pass { // 条件判断
                        "开" // 执行语句
                    } else { // 否则分支
                        "关" // 执行语句
                    }, // 结束代码块
                    if self.cfg.sense.stranger_lock { // 条件判断
                        "开" // 执行语句
                    } else { // 否则分支
                        "关" // 执行语句
                    }, // 结束代码块
                    self.cfg.sense.authorized_faces.len() // 执行语句
                )) // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            ui.add_space(8.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("两套模型分别判定，任一稳定命中已录入本人即可解锁") // 执行语句
                    .size(10.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            for kind in FaceModelKind::ALL { // 遍历循环
                let (lo, hi) = kind.threshold_range(); // 解构绑定变量
                let mut threshold = self.cfg.sense.face_threshold_for(kind).clamp(lo, hi); // 声明可变变量 threshold
                ui.horizontal(|ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(kind.label()) // 执行语句
                            .size(10.0) // 调用方法 size
                            .strong() // 调用方法 strong
                            .color(theme::text()), // 调用方法 color
                    ); // 执行语句
                    if ui // 条件判断
                        .add_sized( // 调用方法 add_sized
                            egui::vec2(180.0, 18.0), // 字段/参数 egui
                            egui::Slider::new(&mut threshold, lo..=hi) // 字段/参数 egui
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)), // 调用方法 custom_formatter
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        self.cfg.sense.set_face_threshold_for(kind, threshold); // 执行语句
                    } // 结束代码块
                    ui.label( // 执行语句
                        RichText::new(if self.sense_cam_live { // 执行语句
                            "即时生效" // 执行语句
                        } else { // 否则分支
                            "摄像头出帧后生效" // 执行语句
                        }) // 结束代码块
                        .size(9.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                }); // 结束代码块
            } // 结束代码块
            ui.label( // 执行语句
                RichText::new( // 执行语句
                    "判定使用最近约 3–4 秒的多帧综合相似度，至少两帧一致才用于解锁；单帧高分只作显示。", // 执行语句
                ) // 结束代码块
                .size(9.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.add_space(6.0); // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "锁屏方式：{}；特征库：{}", // 执行语句
                    self.cfg.sense.lock_mode.label(), // 执行语句
                    crate::sense_api::face::FaceStore::gallery_path().display() // 字段/参数 crate
                )) // 执行语句
                .size(10.5) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
            ui.add_space(10.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ghost_button(ui, "打开锁屏策略").clicked() { // 条件判断
                    self.tab = Tab::Policy; // 赋值 self.tab
                    self.nav_from_mobile = true; // 赋值 self.nav_from_mobile
                } // 结束代码块
                if ghost_button(ui, "打开实时感知").clicked() { // 条件判断
                    self.tab = Tab::Sense; // 赋值 self.tab
                    self.nav_from_mobile = true; // 赋值 self.nav_from_mobile
                } // 结束代码块
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    fn ui_about(&mut self, ui: &mut egui::Ui) { // 定义函数 ui_about
        // 函数 ui_about
        ui.vertical_centered(|ui| { // 执行语句
            // 语句
            ui.add_space(12.0); // 语句
            let (r, _) = ui.allocate_exact_size(Vec2::new(84.0, 84.0), egui::Sense::hover()); // 调用 let
            ui.painter() // 执行语句
                .rect_filled(r, Rounding::same(22.0), theme::accent()); // 语句
            paint_brand(ui.painter(), r); // 调用 paint_brand
            ui.add_space(12.0); // 语句
            ui.label( // 执行语句
                // 语句
                RichText::new("Wallpaper Studio") // 调用 new
                    .size(24.0) // 语句
                    .strong() // 语句
                    .color(theme::text()), // 语句
            ); // 块结束
            ui.add_space(6.0); // 语句
            let vtxt = format!("v{} · {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS); // 变量 vtxt
            let g = ui // 变量 g
                .painter() // 语句
                .layout_no_wrap(vtxt, egui::FontId::proportional(11.5), theme::accent()); // 语句
            let pw = g.size().x + 24.0; // 变量 pw
            let (vr, _) = ui.allocate_exact_size(Vec2::new(pw, 24.0), egui::Sense::hover()); // 调用 let
            ui.painter() // 执行语句
                .rect_filled(vr, Rounding::same(12.0), theme::accent_soft()); // 语句
            ui.painter().galley( // 执行语句
                // 语句
                egui::pos2(vr.left() + 12.0, vr.center().y - g.size().y * 0.5), // 字段 egui
                g,                                                              // 语句
                theme::accent(),                                                // 字段 theme
            ); // 块结束
            ui.add_space(10.0); // 语句
            ui.label( // 语句
                RichText::new("跨平台壁纸工具：Windows / macOS / Linux 桌面 + iOS / Android 自适应界面，支持固定壁纸与轮播。") // 调用 new
                    .size(13.0) // 语句
                    .color(theme::subtext()), // 语句
            ); // 块结束
            ui.add_space(6.0); // 语句
            let cap = wp_infra_platform::platform::wallpaper_support(); // 变量 cap
            ui.horizontal_wrapped(|ui| { // 执行语句
                // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new(format!( // 执行语句
                        "当前平台：{}", // 执行语句
                        wp_infra_platform::platform::name() // 字段/参数 wp_infra_platform
                    )) // 调用 new
                    .size(11.5) // 语句
                    .color(theme::subtext()), // 语句
                ); // 块结束
                let (fill, col, txt) = if cap.can_set { // 解构绑定变量
                    // 调用 let
                    ( // 开始代码块
                        theme::accent_soft(), // 字段/参数 theme
                        theme::ok(), // 字段/参数 theme
                        format!("{} · 可设置", cap.label), // 格式化字符串
                    ) // 语句
                } else { // 否则分支
                    // 语句
                    ( // 开始代码块
                        theme::extreme(), // 字段/参数 theme
                        theme::subtext(), // 字段/参数 theme
                        format!("{} · 仅浏览", cap.label), // 格式化字符串
                    ) // 语句
                }; // 块结束
                chip(ui, &txt, fill, col); // 调用 chip
            }); // 语句
            ui.label(RichText::new(cap.note).size(11.0).color(theme::subtext())); // 执行语句
            // 语句
        }); // 语句
        ui.add_space(18.0); // 语句
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(20.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                section_header(ui, "功能一览"); // 调用 section_header
                ui.add_space(10.0); // 语句
                let features = [ // 绑定变量 features
                    // 变量 features
                    ("📁", "批量载入", "从本地文件夹载入图片，可递归子目录"), // 语句
                    ("📌", "固定壁纸", "静态图片设为静态壁纸；视频设为动态壁纸"), // 语句
                    ( // 开始代码块
                        "🎞", // 执行语句
                        "自动轮播", // 执行语句
                        "按间隔更换，支持顺序 / 随机，动态壁纸视频亦可加入", // 执行语句
                    ), // 语句
                    ("🖥", "显示方式", "填充 / 适应 / 拉伸 / 居中 / 平铺"),    // 语句
                    ("🎨", "主题切换", "浅色 / 深色主题，即时生效"),          // 语句
                    ("💾", "配置保存", "设置自动持久化，开机自启可选"),       // 语句
                ]; // 语句
                   // 紧凑布局下功能卡片改为单列，避免双列在窄屏里被压得过窄。
                let ncols = if self.compact { 1 } else { 2 }; // 变量 ncols
                ui.columns(ncols, |cols| { // 执行语句
                    // 语句
                    for (i, (icon, title, desc)) in features.iter().enumerate() { // 遍历循环
                        // 循环
                        let col = &mut cols[i % ncols]; // 变量 col
                        col.horizontal(|ui| { // 执行语句
                            // 语句
                            let (ir, _) = // 解构绑定变量
                                ui // 调用 let
                                    .allocate_exact_size( // 调用方法 allocate_exact_size
                                        Vec2::new(30.0, 30.0), // 执行语句
                                        egui::Sense::hover(), // 字段/参数 egui
                                    ); // 语句
                            ui.painter() // 语句
                                .rect_filled(ir, Rounding::same(9.0), theme::accent_soft()); // 语句
                            ui.painter().text( // 执行语句
                                // 语句
                                ir.center(),                      // 语句
                                egui::Align2::CENTER_CENTER,      // 字段 egui
                                *icon,                            // 语句
                                egui::FontId::proportional(15.0), // 字段 egui
                                theme::accent(),                  // 字段 theme
                            ); // 块结束
                            ui.vertical(|ui| { // 执行语句
                                // 语句
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new(*title) // 调用 new
                                        .size(12.5) // 语句
                                        .strong() // 语句
                                        .color(theme::text()), // 语句
                                ); // 块结束
                                ui.label(RichText::new(*desc).size(11.0).color(theme::subtext())); // 执行语句
                                // 语句
                            }); // 语句
                        }); // 语句
                        col.add_space(8.0); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        ui.add_space(18.0); // 语句
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(20.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                section_header(ui, "下载（各平台）"); // 调用 section_header
                ui.add_space(10.0); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new("下载最新版安装包（点击「下载」在浏览器打开）：") // 调用 new
                        .size(12.0) // 语句
                        .color(theme::text()), // 语句
                ); // 块结束
                ui.add_space(6.0); // 语句
                let links = [ // 变量 links
                    ( // 语句
                        "Windows (x64) · .zip", // 语句
                        "https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip", // 语句
                    ), // 语句
                    ( // 语句
                        "macOS (Universal) · .tar.gz", // 语句
                        "https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz", // 语句
                    ), // 语句
                    ( // 语句
                        "Linux / Ubuntu (x64) · .tar.gz", // 语句
                        "https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz", // 语句
                    ), // 语句
                    ( // 语句
                        "全部版本 · Release 页面", // 语句
                        "https://github.com/shuying-code/wallpaper-rs/releases/latest", // 语句
                    ), // 语句
                ]; // 语句
                for (label, url) in links { // 遍历循环
                    // 循环
                    if self.compact { // 条件判断
                        // 条件分支
                        // 紧凑布局：下载按钮与名称一行，URL 另起一行完整显示，避免横向溢出。
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            if ghost_button(ui, "⬇ 下载").clicked() { // 条件判断
                                // 条件分支
                                open_url(url); // 调用 open_url
                            } // 块结束
                            ui.label(RichText::new(label).size(12.0).color(theme::accent())); // 执行语句
                            // 语句
                        }); // 语句
                        ui.label(RichText::new(url).size(10.0).color(theme::subtext())); // 执行语句
                    // 语句
                    } else { // 否则分支
                        // 语句
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            if ghost_button(ui, "⬇ 下载").clicked() { // 条件判断
                                // 条件分支
                                open_url(url); // 调用 open_url
                            } // 块结束
                            ui.label(RichText::new(label).size(12.0).color(theme::accent())); // 语句
                            ui.label(RichText::new(url).size(10.0).color(theme::subtext())); // 执行语句
                            // 语句
                        }); // 语句
                    } // 块结束
                    ui.add_space(4.0); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(18.0); // 语句
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow { // 调用方法 shadow
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(20.0, 16.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                section_header(ui, "遇到问题？"); // 调用 section_header
                ui.add_space(8.0); // 语句
                ui.label( // 语句
                    RichText::new("请先描述遇到的问题（操作步骤、现象、期望结果），再点击「上传到 Issues」。反馈会连同版本、平台、最近操作和日志一起提交；没有自动创建成功时会打开预填好的 GitHub 新建 Issue 页面。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                egui::Frame::none() // 字段/参数 egui
                    .fill(theme::extreme()) // 调用方法 fill
                    .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
                    .rounding(Rounding::same(10.0)) // 调用方法 rounding
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0)) // 调用方法 inner_margin
                    .show(ui, |ui| { // 调用方法 show
                        let resp = ui.add( // 绑定变量 resp
                            egui::TextEdit::multiline(&mut self.feedback_text) // 字段/参数 egui
                                .hint_text( // 调用方法 hint_text
                                    "例如：在「网上壁纸库 → MotionBGs → 全部」点「下一页」没有反应……", // 执行语句
                                ) // 结束代码块
                                .desired_rows(4) // 调用方法 desired_rows
                                .desired_width(f32::INFINITY) // 调用方法 desired_width
                                .char_limit(4000) // 调用方法 char_limit
                                .frame(false), // 调用方法 frame
                        ); // 执行语句
                        if resp.changed() { // 条件判断
                            self.feedback_note = None; // 赋值 self.feedback_note
                        } // 结束代码块
                    }); // 结束代码块
                ui.add_space(6.0); // 执行语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    let n = self.feedback_text.chars().count(); // 绑定变量 n
                    ui.label( // 执行语句
                        RichText::new(format!("{n} / 4000 字")) // 执行语句
                            .size(10.5) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                    if self.feedback_text.chars().count() > 4000 { // 条件判断
                        ui.label( // 执行语句
                            RichText::new("描述过长，提交时会截断") // 执行语句
                                .size(10.5) // 调用方法 size
                                .color(theme::accent()), // 调用方法 color
                        ); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
                if let Some(note) = self.feedback_note.as_ref() { // 模式匹配条件分支
                    ui.add_space(4.0); // 执行语句
                    ui.label( // 执行语句
                        RichText::new(note) // 执行语句
                            .size(11.0) // 调用方法 size
                            .color(theme::accent()), // 调用方法 color
                    ); // 执行语句
                } // 结束代码块
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    if primary_button(ui, "上传到 Issues").clicked() { // 条件判断
                        // 条件分支
                        let text: String = self // 绑定变量 text
                            .feedback_text // 调用方法 feedback_text
                            .chars() // 调用方法 chars
                            .take(4000) // 调用方法 take
                            .collect::<String>() // 收集为集合
                            .trim() // 调用方法 trim
                            .to_string(); // 类型/字符串转换
                        if text.is_empty() { // 条件判断
                            self.feedback_note = Some( // 赋值 self.feedback_note
                                "请先填写问题描述，再点击「上传到 Issues」。".to_string(), // 执行语句
                            ); // 执行语句
                        } else { // 否则分支
                            crate::report_api::report_manual_with_text(&text); // 字段/参数 crate
                            self.feedback_text.clear(); // 执行语句
                            self.feedback_note = Some( // 赋值 self.feedback_note
                                "正在提交到 GitHub Issues…若自动创建不可用，会打开预填好的 Issue 页面，请确认后提交。" // 执行语句
                                    .to_string(), // 类型/字符串转换
                            ); // 执行语句
                        } // 结束代码块
                    } // 块结束
                    if ghost_button(ui, "查看 Issues").clicked() { // 条件判断
                        // 条件分支
                        open_url(crate::report_api::ISSUES_URL); // 调用 open_url
                    } // 块结束
                }); // 语句
            }); // 语句
    } // 块结束
} // 块结束

impl eframe::App for App { // 实现方法或特征
    // 实现
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) { // 定义函数 update
        // 函数 update
        // 看门狗心跳：每帧打点，监控线程据此判断 UI 是否卡死。
        crate::report_api::heartbeat(); // 调用 heartbeat
                                                          // 先处理电源 / 显示事件：后续轮播计时、壁纸恢复都以唤醒后的时间为准。
        self.handle_power_events(ctx); // 调用 handle_power_events
        if crate::instances::take_show_request() { // 条件判断
            self.autostart_launch = false; // 赋值 self.autostart_launch
            crate::report_api::note("单实例：唤回主界面"); // 字段/参数 crate
            self.show_window(ctx); // 调用 show_window
            crate::instances::acknowledge_show_request(); // 字段/参数 crate
        } // 结束代码块
        // 本帧开始时的配置基线：必须在处理任何后台任务结果（下载完成 → 加入轮播 /
        // 在线壁纸日期等）之前取，否则这些异步改动会被算进基线，末尾的自动保存
        // 认为「没有变化」而不落盘——表现为「＋ 轮播(原视频)」提示已加入、重启后却丢失。
        let snap = Snapshot::of(&self.cfg); // 变量 snap
        if self.autostart_launch { // 条件判断
            self.autostart_launch = false; // 赋值 self.autostart_launch
            self.hide_to_tray(ctx); // 调用 hide_to_tray
        } // 结束代码块
        if self.applied_theme != self.cfg.theme { // 条件判断
            // 条件分支
            theme::apply(ctx, self.cfg.theme == 1); // 调用 apply
            self.applied_theme = self.cfg.theme; // 语句
        } // 块结束

        // 适配笔记本等不同屏幕尺寸：首帧把窗口收进当前显示器的可用范围
        // （预留任务栏 / 标题栏），只缩小不放大，也不打扰已最大化的窗口。
        if !self.window_fitted && self.shot.is_none() { // 条件判断
            // 条件分支
            self.window_fitted = true; // 语句
            let (mon, maximized, cur) = ctx.input(|i| { // 解构绑定变量
                // 调用 let
                let v = i.viewport(); // 变量 v
                (v.monitor_size, v.maximized, v.inner_rect.map(|r| r.size())) // 语句
            }); // 块结束
            if let (Some(mon), Some(cur)) = (mon, cur) { // 模式匹配条件分支
                // 条件分支
                if !maximized.unwrap_or(false) && mon.x > 1.0 && mon.y > 1.0 { // 条件判断
                    // 条件分支
                    let max = egui::vec2((mon.x - 48.0).max(360.0), (mon.y - 96.0).max(560.0)); // 变量 max
                    let want = egui::vec2(cur.x.min(max.x), cur.y.min(max.y)); // 变量 want
                    if (want.x - cur.x).abs() > 1.0 || (want.y - cur.y).abs() > 1.0 { // 条件判断
                        // 条件分支
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(want)); // 执行语句
                        // 语句
                    } // 块结束
                } // 块结束
            } // 块结束
        } // 块结束

        // Screen-size adaptation screenshot mode (`--shots <dir>`): drive the（中文说明：屏幕）
        // resize / capture state machine every frame and keep repainting.（中文说明：采集、状态）
        if self.shot.is_some() { // 条件判断
            // 条件分支
            ctx.request_repaint(); // 语句
            if self.shot_pre(ctx) { // 条件判断
                // 条件分支
                return; // 返回
            } // 块结束
        } // 块结束

        // System tray: react to menu / click actions queued by the tray handlers.（中文说明：处理器）
        let tray_actions = self.tray.as_ref().map(|t| t.drain()).unwrap_or_default(); // 变量 tray_actions
        for action in tray_actions { // 遍历循环
            // 循环
            match action { // 模式匹配分支
                // 分支匹配
                wp_infra_platform::platform::tray::TrayAction::Show => { // 匹配分支处理
                    // 匹配分支
                    crate::report_api::note("托盘：显示主界面"); // 语句
                    self.show_window(ctx) // 语句
                } // 块结束
                wp_infra_platform::platform::tray::TrayAction::Hide => { // 匹配分支处理
                    // 匹配分支
                    crate::report_api::note("托盘：隐藏到托盘"); // 语句
                    self.hide_to_tray(ctx) // 语句
                } // 块结束
                wp_infra_platform::platform::tray::TrayAction::Quit => { // 匹配分支处理
                    // 匹配分支
                    // Tray "Quit" must really terminate the background process（中文说明）
                    // and remove the notification-area icon, not just hide.（中文说明：移除、移动）
                    crate::report_api::note("托盘：退出应用"); // 语句
                    self.hard_exit(); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // Keep `window_hidden` in sync with the OS-level hidden state (tray menu（中文说明：同步、状态）
        // actions are applied directly on the native thread).（中文说明：线程）
        #[cfg(windows)] // 语句
        { // 开始代码块
            // 语句
            let was_hidden = self.window_hidden; // 绑定变量 was_hidden
            self.window_hidden = wp_infra_platform::platform::winhide::is_hidden(); // 语句
            if was_hidden && !self.window_hidden && self.status.contains("已隐藏到系统托盘") // 条件判断
            { // 开始代码块
                self.status = "已唤回窗口".to_string(); // 赋值 self.status
            } // 结束代码块
        } // 块结束
          // 隐藏或最小化时都视为「前台不可见」：不再为页面动效 / 缩略图轮询重绘。
        let ui_inactive = self.window_hidden || self.window_minimized(ctx); // 绑定变量 ui_inactive

        // Global hotkey: show / hide the window (bonus shortcut, tray optional).（中文说明：可选、窗口）
        if self.hotkey.take_toggle() { // 条件判断
            // 条件分支
            if self.window_hidden { // 条件判断
                // 条件分支
                self.show_window(ctx); // 语句
                self.status = "已唤回窗口".to_string(); // 语句
            } else { // 否则分支
                // 语句
                self.hide_to_tray(ctx); // 语句
            } // 块结束
        } // 块结束

        // "X" close -> hide to tray instead of quitting (unless the user chose（中文说明：关闭）
        // Quit). We can swallow the close as long as there is a way to bring the（中文说明：关闭）
        // window back: the system tray, or the global hotkey as a fallback.（中文说明：回退、窗口）
        let can_restore = self.tray.is_some() || self.hotkey.is_registered(); // 变量 can_restore
        if should_background_on_close( // 条件判断
            // 条件分支
            ctx.input(|i| i.viewport().close_requested()), // 语句
            self.cfg.close_to_background,                  // 语句
            can_restore,                                   // 语句
            self.force_quit,                               // 语句
        ) { // 执行语句
            // 关闭窗口时若智能感知仍在采集摄像头，不能悄悄躲进托盘——那正是
            // 「退出后智能感知还在跑」的来源。先询问：彻底退出 / 后台隐藏。
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose); // 语句
            if self.cfg.sense.enable { // 条件判断
                self.quit_prompt = true; // 赋值 self.quit_prompt
            } else { // 否则分支
                self.hide_to_tray(ctx); // 语句
            } // 结束代码块
        } // 块结束

        // Poll background full-disk scan.（中文说明）
        let scan_result = self.scan_rx.as_ref().and_then(|rx| rx.try_recv().ok()); // 变量 scan_result
        if let Some(found) = scan_result { // 模式匹配条件分支
            // 条件分支
            self.scan_rx = None; // 语句
            self.scanning = false; // 语句
            self.thumb.reset(); // 语句
            self.tex_cache.clear(); // 语句
            self.tex_order.clear(); // 语句
            self.preview = None; // 语句
            self.images = found; // 语句
            self.albums = wp_domain::domain::wallpaper::albums::build_albums(&self.images, None); // 语句
            self.permission_issues.clear(); // 语句
            self.current = if self.images.is_empty() { // 赋值 self.current
                None // 空选项值
            } else { // 否则分支
                Some(0) // 构造有值选项
            }; // 语句
            self.status = if self.images.is_empty() { // 赋值 self.status
                // 语句
                "全盘扫描完成，但未找到符合条件的壁纸".to_string() // 语句
            } else { // 否则分支
                // 语句
                format!( // 格式化字符串
                    // 语句
                    "全盘扫描完成：符合壁纸要求 {} 张{}", // 语句
                    self.images.len(),                    // 语句
                    if self.cfg.wallpaper_only { // 条件判断
                        // 条件分支
                        "（已过滤图标/小图/竖图等）" // 语句
                    } else { // 否则分支
                        // 语句
                        "" // 语句
                    }  // 块结束
                ) // 块结束
            }; // 块结束
            self.last_switch = Instant::now(); // 语句
        } // 块结束

        // Poll background online-wallpaper fetch.（中文说明）
        let online_result = self.online_rx.as_ref().and_then(|rx| rx.try_recv().ok()); // 变量 online_result
        if let Some(res) = online_result { // 模式匹配条件分支
            // 条件分支
            self.online_rx = None; // 语句
            self.online_loading = false; // 语句
            match res { // 模式匹配分支
                // 分支匹配
                Ok(img) => { // 返回成功结果
                    // 匹配分支
                    if let Some(t) = // 模式匹配条件分支
                        wp_engine_wallpaper::wallpaper::thumbs::load_image(&img.path, 1400) // 字段/参数 wp_engine_wallpaper
                    { // 开始代码块
                        // 条件分支
                        let ci = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 ci
                        let tex = ctx.load_texture( // 绑定变量 tex
                            // 变量 tex
                            format!("online:{}", img.path.display()), // 语句
                            ci,                                       // 语句
                            egui::TextureOptions::LINEAR,             // 字段 egui
                        ); // 块结束
                        self.online_tex = Some(tex); // 语句
                    } else { // 否则分支
                        // 语句
                        self.online_tex = None; // 语句
                    } // 块结束
                    self.cfg.last_online_date = img.date.clone(); // 语句
                    self.status = format!("已获取在线壁纸：{}", img.title); // 语句
                    self.online_img = Some(img); // 语句
                    if self.cfg.online_auto_set { // 条件判断
                        // 条件分支
                        self.apply_online_wallpaper(); // 语句
                    } // 块结束
                } // 块结束
                Err(e) => { // 返回错误结果
                    // 匹配分支
                    self.status = format!("在线壁纸获取失败：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // Daily online wallpaper: bootstrap on launch, then refresh every 24h.（中文说明：刷新）
        if self.cfg.daily_online && !self.online_loading { // 条件判断
            // 条件分支
            if !self.online_boot_checked { // 条件判断
                // 条件分支
                self.online_boot_checked = true; // 语句
                self.start_online_fetch(0); // 语句
            } else if self.last_online_auto.elapsed() >= Duration::from_secs(86_400) { // 否则若满足条件
                // 条件分支
                self.last_online_auto = Instant::now(); // 语句
                self.start_online_fetch(0); // 语句
            } // 块结束
        } // 块结束

        // 网上壁纸库：列表请求结果 → 换页 / 更新网格。
        if let Some(res) = self.web_list_rx.as_ref().and_then(|rx| rx.try_recv().ok()) { // 模式匹配条件分支
            // 条件分支
            self.web_list_rx = None; // 语句
            self.web_loading = false; // 语句
            match res { // 模式匹配分支
                // 分支匹配
                Ok(p) => { // 返回成功结果
                    // 匹配分支
                    self.web_error = None; // 语句
                    let failed = p.failed.len(); // 变量 failed
                    self.web_page = p.page.max(1); // 语句
                    self.web_has_more = p.has_more; // 语句
                    self.web_search_ids = p.search_ids; // 语句
                    self.web_items = p.items; // 语句
                    self.web_thumb.reset(); // 语句
                    self.web_thumbs.clear(); // 语句
                    self.web_thumb_order.clear(); // 语句
                    self.web_preview_id = None; // 语句
                    self.web_preview_tex = None; // 语句
                    self.web_preview_want = None; // 语句
                    let suffix = if failed > 0 { // 绑定变量 suffix
                        format!("（{failed} 个站点暂不可用）") // 格式化字符串
                    } else { // 否则分支
                        String::new() // 执行语句
                    }; // 结束代码块
                    let kind = if self.web_dynamic { // 绑定变量 kind
                        "动态壁纸" // 执行语句
                    } else { // 否则分支
                        "静态壁纸" // 执行语句
                    }; // 结束代码块
                    self.status = format!( // 赋值 self.status
                        "汇总查询（{kind}）：第 {} 页，本页 {} 张{}", // 执行语句
                        self.web_page, // 执行语句
                        self.web_items.len(), // 执行语句
                        suffix // 执行语句
                    ); // 语句
                } // 块结束
                Err(e) => { // 返回错误结果
                    // 匹配分支
                    self.web_error = Some(e.clone()); // 语句
                    self.web_pending_item = None; // 语句
                    self.status = format!("网上壁纸库汇总查询失败：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // 网上壁纸库：缩略图下载结果 → 纹理。
        for (url, t) in self.web_thumb.poll() { // 遍历循环
            // 循环
            match t { // 模式匹配分支
                // 分支匹配
                Some(t) => { // 构造有值选项
                    // 匹配分支
                    let img = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 img
                    let tex = ctx.load_texture( // 绑定变量 tex
                        // 变量 tex
                        format!("webt:{url}"),        // 语句
                        img,                          // 语句
                        egui::TextureOptions::LINEAR, // 字段 egui
                    ); // 块结束
                    if !self.web_thumbs.contains_key(&url) { // 条件判断
                        // 条件分支
                        self.web_thumb_order.push(url.clone()); // 语句
                    } // 块结束
                    self.web_thumbs.insert(url, Some(tex)); // 语句
                } // 块结束
                None => { // 匹配分支处理
                    // 匹配分支
                    if !self.web_thumbs.contains_key(&url) { // 条件判断
                        // 条件分支
                        self.web_thumb_order.push(url.clone()); // 语句
                    } // 块结束
                    self.web_thumbs.insert(url, None); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        self.enforce_web_tex_cap(); // 语句

        // 网上壁纸库：原图下载结果 → 预览纹理 + 待办动作。
        if let Some((id, res)) = self.web_full_rx.as_ref().and_then(|rx| rx.try_recv().ok()) { // 模式匹配条件分支
            // 条件分支
            self.web_full_rx = None; // 语句
            self.web_busy = false; // 语句
            match res { // 模式匹配分支
                // 分支匹配
                Ok(full) => { // 返回成功结果
                    // 匹配分支
                    if self.web_preview_id == Some(id) { // 条件判断
                        // 条件分支
                        // 大图解码交给后台（见 previewer 轮询），这里只登记目标。
                        self.web_preview_want = Some(full.path.clone()); // 语句
                        self.previewer.request(&full.path, 1600); // 调用 request
                    } // 块结束
                    self.status = format!("原图已就绪：{}", full.title); // 语句
                    self.web_full.insert(id, Some(full.clone())); // 语句
                    if let Some((pid, kind)) = self.web_pending { // 模式匹配条件分支
                        // 条件分支
                        if pid == id { // 条件判断
                            // 条件分支
                            self.web_pending = None; // 语句
                            self.apply_web_full(kind, &full); // 语句
                        } // 块结束
                    } // 块结束
                } // 块结束
                Err(e) => { // 返回错误结果
                    // 匹配分支
                    self.web_full.insert(id, None); // 语句
                    self.web_pending = None; // 语句
                    self.web_pending_item = None; // 语句
                    self.status = format!("原图下载失败：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // 网上壁纸库：动态壁纸（mp4）下载结果（可多个并发，各自执行对应动作）。
        let mut video_done: Vec<(Result<PathBuf, String>, WebVideoAfter)> = Vec::new(); // 变量 video_done
        self.web_video_jobs // 执行语句
            .retain(|(rx, after)| match rx.try_recv() { // 调用方法 retain
                // 调用 retain
                Ok(res) => { // 返回成功结果
                    // 匹配分支
                    video_done.push((res, *after)); // 语句
                    false // 语句
                } // 块结束
                Err(std::sync::mpsc::TryRecvError::Empty) => true, // 匹配分支
                Err(std::sync::mpsc::TryRecvError::Disconnected) => false, // 匹配分支
            }); // 语句
        for (res, after) in video_done { // 遍历循环
            // 循环
            match res { // 模式匹配分支
                // 分支匹配
                Ok(path) => { // 返回成功结果
                    // 匹配分支
                    match after { // 模式匹配分支
                        // 分支匹配
                        WebVideoAfter::Live => { // 匹配分支处理
                            self.with_mpv_or_download(AfterMpv::LiveWallpaper(path)) // 调用 with_mpv_or_download
                        } // 匹配分支
                        WebVideoAfter::Playlist => { // 匹配分支处理
                            // 匹配分支
                            self.add_to_playlist(&path); // 语句
                            self.precache_live_posters(); // 让新加入的视频也生成缩略图/首帧海报
                            self.status = format!("原视频已加入轮播：{}", path.display()); // 赋值 self.status
                            // 语句
                        } // 块结束
                        WebVideoAfter::Lock => self.with_mpv_or_download(AfterMpv::LockVideo(path)), // 匹配分支
                        WebVideoAfter::Save => { // 匹配分支处理
                            // 匹配分支
                            self.status = format!("动态壁纸已下载到 {}", path.display()); // 赋值 self.status
                            // 语句
                        } // 块结束
                    } // 块结束
                } // 块结束
                Err(e) => self.status = format!("动态壁纸下载失败：{e}"), // 匹配分支
            } // 块结束
        } // 块结束

        // mpv 按需下载结果：完成后若有待办动作（设为动态壁纸 / 锁屏）就执行。
        if let Some(res) = self.mpv_dl_rx.as_ref().and_then(|rx| rx.try_recv().ok()) { // 模式匹配条件分支
            // 条件分支
            self.mpv_dl_rx = None; // 语句
            self.mpv_dl_busy = false; // 语句
            match res { // 模式匹配分支
                // 分支匹配
                Ok(path) => { // 返回成功结果
                    // 匹配分支
                    if let Some(after) = self.mpv_after.take() { // 模式匹配条件分支
                        // 条件分支
                        self.run_after_mpv(after); // 语句
                    } else { // 否则分支
                        // 语句
                        self.status = format!("mpv 已就绪：{}", path.display()); // 赋值 self.status
                        // 语句
                    } // 块结束
                      // mpv 就绪后补生成动态壁纸首帧海报（供缩略图 / 秒切）。
                    self.precache_live_posters(); // 语句
                } // 块结束
                Err(e) => { // 返回错误结果
                    // 匹配分支
                    self.mpv_after = None; // 语句
                    self.status = format!("mpv 不可用：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // 首次进入「网上壁纸库」时自动载入第一页。
        if self.tab == Tab::Web4k && !self.web_loaded_once && !self.web_loading { // 条件判断
            // 条件分支
            self.web_loaded_once = true; // 语句
            self.web_load(1); // 语句
        } // 块结束

        // 后台大图预览解码结果 → 上传纹理（库/轮播「当前壁纸」大图、网上壁纸库详情大图）。
        for (src, _max, t) in self.previewer.poll() { // 遍历循环
            // 循环
            let Some(t) = t else { // 绑定变量 Some
                continue; // 跳过本轮继续循环
            }; // 变量 Some
            let img = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 img
            let tex = ctx.load_texture( // 绑定变量 tex
                // 变量 tex
                format!("preview:{}", src.display()), // 语句
                img,                                  // 语句
                egui::TextureOptions::LINEAR,         // 字段 egui
            ); // 块结束
            if let Some((logical, want)) = self.preview_src.clone() { // 模式匹配条件分支
                // 条件分支
                if want == src { // 条件判断
                    // 条件分支
                    self.preview = Some((logical, tex.clone())); // 语句
                } // 块结束
            } // 块结束
            if self.web_preview_want.as_deref() == Some(src.as_path()) { // 条件判断
                // 条件分支
                self.web_preview_tex = Some(tex); // 语句
            } // 块结束
        } // 块结束

        // 后台「设置壁纸 / 视频截帧」结果。
        loop { // 持续循环
            // 循环
            let done = match self.wall_rx.try_recv() { // 绑定变量 done
                // 变量 done
                Ok(d) => d,      // 匹配分支
                Err(_) => break, // 匹配分支
            }; // 块结束
            match done { // 模式匹配分支
                // 分支匹配
                WallDone::Static { // 执行语句
                    path, // 传入或列举 path
                    name, // 传入或列举 name
                    result, // 传入或列举 result
                    dynamic, // 传入或列举 dynamic
                } => { // 匹配分支处理
                    // 匹配分支
                    match result { // 模式匹配分支
                        // 分支匹配
                        // Android 动态壁纸要等用户在系统预览页点「设为壁纸」才真正生效，
                        // 这里只报告「已打开预览」。
                        Ok(_) if dynamic => { // 返回成功结果
                            self.status = // 赋值 self.status
                                format!("已打开系统壁纸预览：{name}（点「设为壁纸」生效）") // 格式化字符串
                        } // 结束代码块
                        Ok(_) => self.status = format!("已设置静态壁纸：{name}"), // 匹配分支
                        Err(e) => { // 返回错误结果
                            // 匹配分支
                            self.status = if dynamic { // 赋值 self.status
                                format!("设置动态壁纸失败：{e}") // 格式化字符串
                            } else { // 否则分支
                                format!("设置静态壁纸失败：{e}") // 格式化字符串
                            }; // 语句
                            crate::report_api::report_error("设置壁纸", &e); // 字段/参数 crate
                            // 调用 report_error
                        } // 块结束
                    } // 块结束
                      // 若这次设置的是「待启动动态壁纸」的首帧海报，且仍是当前目标，
                      // 就在此刻启动宿主（底层已铺好海报，不会闪旧壁纸）。
                    if self // 条件分支
                        .pending_live // 语句
                        .as_ref() // 语句
                        .map(|(v, p)| { // 映射转换值
                            // 调用 map
                            p.as_path() == path.as_path() // 语句
                                && self.cfg.last_path.as_deref() == Some(v.as_path()) // 执行语句
                            // 语句
                        }) // 语句
                        .unwrap_or(false) // 调用方法 unwrap_or
                    // 语句
                    { // 开始代码块
                        // 语句
                        if let Some((video, _)) = self.pending_live.take() { // 模式匹配条件分支
                            // 条件分支
                            self.start_live_wallpaper(&video); // 语句
                        } // 块结束
                    } // 块结束
                      // 只有在「仍是这张静态图」时才收掉动态壁纸宿主，避免误停新开的动态壁纸。
                    if self.stop_live_after_set.as_deref() == Some(path.as_path()) // 条件分支
                        && self.cfg.last_path.as_deref() == Some(path.as_path()) // 执行语句
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.stop_live_after_set = None; // 语句
                        self.dispatch_live(LiveCmd::Stop); // 语句
                    } // 块结束
                } // 块结束
                WallDone::Poster { // 执行语句
                    out, // 传入或列举 out
                    to_lock, // 传入或列举 to_lock
                    result, // 传入或列举 result
                } => { // 匹配分支处理
                    // 匹配分支
                    if to_lock { // 条件判断
                        // 条件分支
                        match result { // 模式匹配分支
                            // 分支匹配
                            Ok(_) => self.apply_lock_screen(&out), // 匹配分支
                            Err(e) => { // 返回错误结果
                                // 匹配分支
                                self.status = format!("动态壁纸锁屏失败：{e}"); // 语句
                                crate::report_api::report_error( // 字段/参数 crate
                                    "动态壁纸锁屏", // 执行语句
                                    &e, // 执行语句
                                ); // 执行语句
                                // 调用 report_error
                            } // 块结束
                        } // 块结束
                    } // 块结束
                } // 块结束
            } // 块结束
        } // 块结束

        // 动态壁纸宿主线程（Windows）的结果回传。
        while let Ok((what, res)) = self.live_rx.try_recv() { // 模式匹配循环
            // 循环
            self.on_live_done(what, res); // 语句
        } // 块结束

        // 后台「提权设置锁屏」的结果回传。
        if let Some(res) = self.lock_elev_rx.as_ref().and_then(|rx| rx.try_recv().ok()) { // 模式匹配条件分支
            // 条件分支
            self.lock_elev_rx = None; // 语句
            match res { // 模式匹配分支
                // 分支匹配
                wp_infra_platform::platform::elevate::ElevationResult::Ok => { // 匹配分支处理
                    // 匹配分支
                    self.status = "已设置锁屏壁纸（已通过管理员授权）".to_string(); // 赋值 self.status
                    // 语句
                } // 块结束
                wp_infra_platform::platform::elevate::ElevationResult::Cancelled => { // 匹配分支处理
                    // 匹配分支
                    self.status = "已取消管理员授权，未设置锁屏壁纸".to_string(); // 赋值 self.status
                    // 语句
                } // 块结束
                wp_infra_platform::platform::elevate::ElevationResult::Failed(msg) => { // 匹配分支处理
                    // 匹配分支
                    self.status = format!("锁屏设置失败：{msg}"); // 语句
                    crate::report_api::report_error("锁屏", &msg); // 字段/参数 crate
                    // 调用 report_error
                } // 块结束
            } // 块结束
        } // 块结束

        // 后台动态壁纸首帧海报生成结果（释放去重标记，缩略图下一帧自然拉取）。
        while let Ok((out, _ok)) = self.poster_rx.try_recv() { // 模式匹配循环
            // 循环
            self.posters_pending.remove(&out); // 语句
        } // 块结束

        // drain finished thumbnails（中文说明）
        for (p, t) in self.thumb.poll() { // 遍历循环
            // 循环
            match t { // 模式匹配分支
                // 分支匹配
                Some(t) => { // 构造有值选项
                    // 匹配分支
                    let img = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 img
                    let tex = ctx.load_texture( // 绑定变量 tex
                        // 变量 tex
                        format!("thumb:{}", p.display()), // 语句
                        img,                              // 语句
                        egui::TextureOptions::LINEAR,     // 字段 egui
                    ); // 块结束
                    if !self.tex_cache.contains_key(&p) { // 条件判断
                        // 条件分支
                        self.tex_order.push(p.clone()); // 语句
                    } // 块结束
                    self.tex_cache.insert(p, Some(tex)); // 语句
                } // 块结束
                None => { // 匹配分支处理
                    // 匹配分支
                    if !self.tex_cache.contains_key(&p) { // 条件判断
                        // 条件分支
                        self.tex_order.push(p.clone()); // 语句
                    } // 块结束
                    self.tex_cache.insert(p, None); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        self.enforce_tex_cap(); // 语句

        // keyboard shortcuts（中文说明：键盘）
        if self.slide_count() > 1 { // 条件判断
            // 条件分支
            let (right, left) = ctx.input(|i| { // 解构绑定变量
                // 调用 let
                ( // 开始代码块
                    // 语句
                    i.key_pressed(egui::Key::ArrowRight), // 语句
                    i.key_pressed(egui::Key::ArrowLeft),  // 语句
                ) // 块结束
            }); // 语句
            if right { // 条件判断
                // 条件分支
                self.advance(ctx); // 语句
            } else if left { // 否则若满足条件
                // 条件分支
                self.step_back(ctx); // 语句
            } // 块结束
        } // 块结束

        // ensure preview for current（中文说明：确保）
        if let Some(p) = self.current_path() { // 模式匹配条件分支
            // 条件分支
            // 视频（动态壁纸）也用其首帧海报当预览，所以这里不再排除视频。
            if self.preview.as_ref().map(|(q, _)| q != &p).unwrap_or(true) { // 条件判断
                // 条件分支
                self.load_preview(ctx, &p); // 语句
            } // 块结束
        } // 块结束

        // 轮播首次开始时，后台预热动态壁纸的首帧海报（供进入动态壁纸时秒切）。
        if self.cfg.mode == Mode::Slideshow && self.cfg.running && !self.posters_warmed { // 条件判断
            // 条件分支
            self.posters_warmed = true; // 语句
            self.precache_live_posters(); // 语句
        } // 块结束

        // slideshow ticking（中文说明）
        if self.cfg.mode == Mode::Slideshow && self.cfg.running && self.slide_count() > 0 { // 条件判断
            // 条件分支
            let iv = Duration::from_secs(self.cfg.interval_secs.max(1)); // 变量 iv
            if self.last_switch.elapsed() >= iv { // 条件判断
                // 条件分支
                self.advance(ctx); // 语句
            } // 块结束
            let remain = iv.saturating_sub(self.last_switch.elapsed()); // 变量 remain
                                                                        // 隐藏时只按轮播到点时间唤醒；可见时保留 400ms 以刷新倒计时。
            let cap = if ui_inactive { // 绑定变量 cap
                iv // 执行语句
            } else { // 否则分支
                Duration::from_millis(400) // 执行语句
            }; // 结束代码块
            ctx.request_repaint_after(remain.min(cap)); // 语句
        } else if !ui_inactive // 否则若满足条件
            && matches!(self.tab, Tab::Library | Tab::Slideshow) // 执行语句
            && !self.images.is_empty() // 执行语句
        { // 开始代码块
            // 条件分支
            ctx.request_repaint_after(Duration::from_millis(350)); // 语句
        } else if !ui_inactive && matches!(self.tab, Tab::Web4k | Tab::Online) { // 否则若满足条件
            // 网上壁纸 / 每日壁纸的缩略图与预览在后台解码，定期刷新让结果及时上屏。
            ctx.request_repaint_after(Duration::from_millis(350)); // 执行语句
        } // 块结束

        if !ui_inactive && self.media_mpv.is_some() && matches!(self.tab, Tab::Music | Tab::Video) { // 条件判断
            // 播放进度与音量状态需要低频刷新。
            ctx.request_repaint_after(Duration::from_millis(500)); // 执行语句
        } // 结束代码块

        // Responsive: use the compact, touch-friendly layout on phones/tablets（中文说明：表）
        // (or a narrow desktop window), and the sidebar layout otherwise.（中文说明：窗口）
        self.compact = // 语句
            wp_infra_platform::platform::is_mobile() || ctx.screen_rect().width() < COMPACT_BREAK; // 调用 is_mobile
                                                                                                       // Android：读取系统栏安全区，避免标题被状态栏遮挡、底部导航被虚拟
                                                                                                       // 导航栏 / 手势条遮挡。限流到每 300ms 一次，兼顾旋转 / 键盘变化的实时性。
        #[cfg(target_os = "android")] // 语句
        { // 开始代码块
            // 语句
            if self.safe_poll.elapsed() >= Duration::from_millis(300) { // 条件判断
                // 条件分支
                self.safe_poll = Instant::now(); // 语句
                if let Some((top, bottom)) = wp_domain::android_bridge::system_insets() { // 模式匹配条件分支
                    // 条件分支
                    let ppp = ctx.pixels_per_point().max(0.5); // 变量 ppp
                    self.safe_top = (top / ppp).clamp(0.0, 96.0); // 语句
                    self.safe_bottom = (bottom / ppp).clamp(0.0, 120.0); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        let (touch_h, pad) = if self.compact { // 解构绑定变量
            // 调用 let
            (46.0, egui::vec2(16.0, 10.0)) // 语句
        } else { // 否则分支
            // 语句
            (34.0, egui::vec2(15.0, 8.0)) // 语句
        }; // 块结束
        ctx.style_mut(|s| { // 执行语句
            // 语句
            s.spacing.interact_size.y = touch_h; // 语句
            s.spacing.button_padding = pad; // 语句
        }); // 语句

        let mut actions: Vec<Action> = Vec::new(); // 变量 actions
                                                   // 极光背景是整窗的底层：顶栏 / 侧栏 / 状态栏都是悬浮玻璃，从同一张环境图上透出。
        theme::paint_window_bg_alpha( // 字段/参数 theme
            ctx, // 传入或列举 ctx
            if self.window_material_active && self.shot.is_none() { // 条件判断
                128 // 执行语句
            } else { // 否则分支
                255 // 执行语句
            }, // 结束代码块
        ); // 执行语句
        self.tick_sense(ctx); // 调用 tick_sense
        if self.sense_lock_ui { // 条件判断
            self.sync_live_embed_viewport(ctx); // 锁屏遮罩打开时立即隐藏内嵌直播窗口
            self.draw_sense_lock_overlay(ctx); // 调用 draw_sense_lock_overlay
            self.draw_quit_prompt(ctx); // 调用 draw_quit_prompt
            return; // 返回结果
        } // 结束代码块
        self.tick_hardware(ctx); // 调用 tick_hardware
        self.tick_media(ctx); // 调用 tick_media
        self.tick_music_library(ctx); // 调用 tick_music_library
        self.tick_live(ctx); // 调用 tick_live
        self.tick_remote(ctx); // 调用 tick_remote
        let remote_fs = self.tab == Tab::RemoteConnect && self.remote.is_live() && self.remote.fullscreen;
        if self.shot.is_none() && !self.tab.is_global() && !self.section_visible(self.tab.section())
        {
            self.tab = Tab::Web4k;
        }
        if !remote_fs {
            self.draw_header(ctx, &mut actions); // 语句
            if self.compact { // 条件判断
                // 条件分支
                if self.nav_from_mobile { // 条件判断
                    if self.draw_mobile_page_header(ctx, &mut actions) { // 条件判断
                        self.nav_from_mobile = false; // 赋值 self.nav_from_mobile
                    } // 结束代码块
                } else { // 否则分支
                    self.draw_bottom_nav(ctx); // 语句
                } // 结束代码块
            } else { // 否则分支
                // 语句
                self.draw_sidebar(ctx); // 语句
            } // 块结束
            self.draw_status_bar(ctx); // 语句
        }
        self.live_stage_rect = None;
        self.draw_center(ctx, &mut actions); // 语句
        self.sync_live_embed_viewport(ctx); // 同步内嵌直播子窗口矩形与显隐
        self.draw_face_enroll_overlay(ctx); // 调用 draw_face_enroll_overlay
        self.apply(ctx, actions); // 语句
        self.draw_quit_prompt(ctx); // 智能感知开启时，关窗先确认是否彻底退出
        self.sync_live_embed_viewport(ctx); // apply/弹窗状态变更后同帧再次同步
        if self.live.snapshot().active() { // 条件判断
            // 页面动作在绘制后执行；补一次定时重绘，确保刚启动的宿主 /
            // mpv 状态在下一帧继续推进。
            ctx.request_repaint_after(Duration::from_millis(150)); // 执行语句
        } // 结束代码块

        self.sync_playlist(); // 调用 sync_playlist
        let snap2 = Snapshot::of(&self.cfg); // 变量 snap2
        if snap != snap2 { // 条件判断
            // 条件分支
            self.cfg.save(); // 语句
        } // 块结束

        self.shot_post(ctx); // 语句
        if self.cfg.daily_online { // 条件判断
            // 每日壁纸只需每 24 小时检查一次；隐藏时每分钟醒一次足够。
            ctx.request_repaint_after(Duration::from_secs(60)); // 执行语句
        } // 结束代码块
        // 前台页面上的异步任务（扫描 / 下载 / 虚化等）需要低频收结果；感知与
        // 直播在各自 tick 里已有更精确的调度，不再为它们额外空转。
        if !ui_inactive // 条件判断
            && (self.scanning // 执行语句
                || self.online_rx.is_some() // 执行语句
                || self.web_list_rx.is_some() // 执行语句
                || self.web_full_rx.is_some() // 执行语句
                || !self.web_video_jobs.is_empty() // 执行语句
                || self.mpv_dl_rx.is_some() // 执行语句
                || self.sense_blur_rx.is_some() // 执行语句
                || self.aura_apply_rx.is_some() // 执行语句
                || self.keyboard_apply_rx.is_some() // 执行语句
                || self.mouse_apply_rx.is_some() // 执行语句
                || (self.tab.is_hardware() && self.cfg.armoury.enabled)) // 执行语句
        { // 开始代码块
            ctx.request_repaint_after(Duration::from_millis(500)); // 执行语句
        } // 结束代码块
        // 每次更新都同步隐藏态：托盘线程可能直接改了 OS 窗口状态。
        self.sync_background_mode(ctx); // 调用 sync_background_mode
    } // 块结束

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] { // 定义函数 clear_color
        // Mica 生效时必须让 GL 清屏保持全透明；普通模式用主题底色，
        // 避免透明视口在极端情况下闪出桌面。
        if self.window_material_active && self.shot.is_none() { // 条件判断
            [0.0, 0.0, 0.0, 0.0] // 执行语句
        } else { // 否则分支
            theme::bg().to_normalized_gamma_f32() // 字段/参数 theme
        } // 结束代码块
    } // 结束代码块

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { // 定义函数 on_exit
        // 函数 on_exit
        self.shutdown_sense(); // 调用 shutdown_sense
        self.cfg.save(); // 语句
        self.live.stop(); // 执行语句
        self.remote.shutdown(); // 执行语句
        self.media_mpv = None; // 赋值 self.media_mpv
        self.library_mpv = None; // 赋值 self.library_mpv
    } // 块结束
} // 块结束

const PRESETS: &[(&str, u64)] = &[ // 定义常量 PRESETS
    // 常量 PRESETS
    ("10秒", 10),   // 语句
    ("30秒", 30),   // 语句
    ("1分", 60),    // 语句
    ("5分", 300),   // 语句
    ("15分", 900),  // 语句
    ("30分", 1800), // 语句
    ("1时", 3600),  // 语句
    ("6时", 21600), // 语句
    ("1天", 86400), // 语句
]; // 语句

fn chip(ui: &mut egui::Ui, text: &str, fill: Color32, color: Color32) { // 定义函数 chip
    // 函数 chip
    let compact = ui.ctx().screen_rect().width() < COMPACT_BREAK; // 绑定变量 compact
    // 标签始终保持单行：窄屏上的「动态壁纸 MP4」一旦逐字换行，
    // 会把右侧工具栏撑成竖排。宽度不够时应整体换到下一行。
    let font = egui::FontId::proportional(if compact { 10.5 } else { 11.5 }); // 绑定变量 font
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color); // 绑定变量 galley
    let pad_x = if compact { 7.0 } else { 10.0 }; // 绑定变量 pad_x
    let (rect, _) = ui.allocate_exact_size( // 解构绑定变量
        egui::vec2(galley.size().x + pad_x * 2.0, galley.size().y + 6.0), // 字段/参数 egui
        egui::Sense::hover(), // 字段/参数 egui
    ); // 执行语句
    ui.painter().rect_filled(rect, Rounding::same(20.0), fill); // 执行语句
    ui.painter().galley( // 执行语句
        egui::pos2( // 字段/参数 egui
            rect.center().x - galley.size().x * 0.5, // 执行语句
            rect.center().y - galley.size().y * 0.5, // 执行语句
        ), // 结束代码块
        galley, // 传入或列举 galley
        color, // 传入或列举 color
    ); // 执行语句
} // 块结束

/// Rounded chip used for the selected folder path.（中文说明：用于、路径）
fn folder_chip(ui: &mut egui::Ui, text: &str) { // 定义函数 folder_chip
    // 函数 folder_chip
    egui::Frame::none() // 调用 none
        .fill(theme::extreme()) // 语句
        .rounding(Rounding::same(8.0)) // 语句
        .inner_margin(egui::Margin::symmetric(11.0, 5.0)) // 语句
        .show(ui, |ui| { // 调用方法 show
            // 语句
            ui.label(RichText::new(text).size(12.5).color(theme::text())); // 语句
        }); // 语句
} // 块结束

/// Rounded search box used on the library toolbar.（中文说明）
fn search_field(ui: &mut egui::Ui, text: &mut String, width: f32) { // 定义函数 search_field
    // 函数 search_field
    egui::Frame::none() // 调用 none
        .fill(theme::extreme()) // 语句
        .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
        .rounding(Rounding::same(8.0)) // 语句
        .inner_margin(egui::Margin::symmetric(9.0, 4.0)) // 语句
        .show(ui, |ui| { // 调用方法 show
            // 语句
            ui.add( // 执行语句
                // 语句
                egui::TextEdit::singleline(text) // 调用 singleline
                    .hint_text("按文件名过滤…") // 语句
                    .desired_width(width) // 语句
                    .frame(false), // 语句
            ); // 块结束
        }); // 语句
} // 块结束

fn tab_from_index(i: usize) -> Tab { // 定义函数 tab_from_index
    // 函数 tab_from_index
    match i { // 模式匹配分支
        // 分支匹配
        0 => Tab::Sense,     // 匹配分支
        1 => Tab::Policy,    // 匹配分支
        2 => Tab::Dashboard, // 匹配分支
        3 => Tab::Devices,   // 匹配分支
        4 => Tab::Lighting,  // 匹配分支
        5 => Tab::Fan,       // 匹配分支
        6 => Tab::Library,   // 匹配分支
        7 => Tab::Slideshow, // 匹配分支
        8 => Tab::Online,    // 匹配分支
        9 => Tab::Settings,  // 匹配分支
        10 => Tab::About,    // 匹配分支
        11 => Tab::Music,    // 匹配分支
        12 => Tab::Video,    // 匹配分支
        13 => Tab::Online,   // 匹配分支
        14 => Tab::Web4k,    // 匹配分支
        15 => Tab::WallpaperSettings, // 匹配分支处理
        16 => Tab::MusicSettings, // 匹配分支处理
        17 => Tab::VideoSettings, // 匹配分支处理
        18 => Tab::HardwareSettings, // 匹配分支处理
        19 => Tab::SenseSettings, // 匹配分支处理
        20 => Tab::Live, // 匹配分支处理
        21 => Tab::MusicLibrary, // 匹配分支处理
        22 => Tab::Keyboard, // 匹配分支处理
        23 => Tab::Mouse, // 匹配分支处理
        24 => Tab::AduGuard, // 匹配分支处理
        25 => Tab::RemoteConnect, // 匹配分支处理
        26 => Tab::RemoteHost, // 匹配分支处理
        27 => Tab::RemoteSettings, // 匹配分支处理
        _ => Tab::Web4k, // 匹配分支
    } // 块结束
} // 块结束

/// 中央内容区底板。
///
/// 桌面端把页面限制在一条居中的内容带里，并在四周留出安全间距；手机 /
/// 平板保持原来的全宽布局，避免白白吃掉本就紧张的可视宽度。
fn page_body(ui: &mut egui::Ui, compact: bool) -> egui::Ui { // 定义函数 page_body
    let outer = ui.available_rect_before_wrap(); // 绑定变量 outer
    if compact { // 条件判断
        let mut child = ui.new_child( // 声明可变变量 child
            egui::UiBuilder::new() // 字段/参数 egui
                .max_rect(outer) // 调用方法 max_rect
                .layout(egui::Layout::top_down(egui::Align::Min)), // 调用方法 layout
        ); // 执行语句
        child.set_width(outer.width()); // 执行语句
        return child; // 返回结果
    } // 结束代码块

    let width = outer.width().min(PAGE_MAX_W).max(280.0); // 绑定变量 width
    let surface = egui::Rect::from_min_size( // 绑定变量 surface
        egui::pos2(outer.center().x - width * 0.5, outer.top()), // 字段/参数 egui
        Vec2::new(width, outer.height()), // 执行语句
    ); // 执行语句
    let m = theme::material(theme::GlassLevel::Soft); // 绑定变量 m
    let rounding = Rounding::same(22.0); // 绑定变量 rounding
    let painter = ui.painter(); // 绑定变量 painter
    painter.rect_filled(surface, rounding, m.fill_bottom); // 执行语句
    painter.rect_stroke(surface, rounding, Stroke::new(1.0_f32, m.stroke)); // 执行语句
    painter.line_segment( // 执行语句
        [ // 开始代码块
            egui::pos2(surface.left() + 24.0, surface.top() + 1.0), // 字段/参数 egui
            egui::pos2(surface.right() - 24.0, surface.top() + 1.0), // 字段/参数 egui
        ], // 结束代码块
        Stroke::new(1.0_f32, m.highlight), // 执行语句
    ); // 执行语句
    theme::paint_noise(ui, surface, m.noise_alpha); // 字段/参数 theme

    let inner = surface.shrink2(Vec2::splat(PAGE_PAD)); // 绑定变量 inner
    let mut child = ui.new_child( // 声明可变变量 child
        egui::UiBuilder::new() // 字段/参数 egui
            .max_rect(inner) // 调用方法 max_rect
            .layout(egui::Layout::top_down(egui::Align::Min)), // 调用方法 layout
    ); // 执行语句
    child.set_width(inner.width()); // 执行语句
    child.set_clip_rect(inner); // 执行语句
    child // 执行语句
} // 结束代码块

fn page_title(ui: &mut egui::Ui, title: &str, subtitle: &str) { // 定义函数 page_title
    // 函数 page_title
    ui.horizontal(|ui| { // 执行语句
        // 语句
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 38.0), egui::Sense::hover()); // 调用 let
        ui.painter().rect_filled( // 执行语句
            bar.expand2(Vec2::new(3.0, 1.0)), // 执行语句
            Rounding::same(2.5), // 执行语句
            ui_kit::with_alpha(theme::glow(), 28), // 字段/参数 ui_kit
        ); // 执行语句
        ui.painter() // 执行语句
            .rect_filled(bar, Rounding::same(1.5), theme::glow()); // 语句
        ui.add_space(6.0); // 语句
        ui.vertical(|ui| { // 执行语句
            // 语句
            ui.label( // 执行语句
                RichText::new(title) // 执行语句
                    .size(21.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 语句
            ui.label(RichText::new(subtitle).size(11.5).color(theme::subtext())); // 执行语句
            // 语句
        }); // 语句
    }); // 语句
} // 块结束

fn section_header(ui: &mut egui::Ui, text: &str) { // 定义函数 section_header
    // 函数 section_header
    ui.horizontal(|ui| { // 执行语句
        // 语句
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 16.0), egui::Sense::hover()); // 调用 let
        ui.painter() // 执行语句
            .rect_filled(bar, Rounding::same(1.5), theme::accent()); // 语句
        ui.add_space(4.0); // 语句
        ui.label(RichText::new(text).size(14.0).strong().color(theme::text())); // 语句
    }); // 语句
} // 块结束

/// 设置页统一卡片：圆角 + 细描边 + 轻阴影。
fn settings_card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) { // 定义函数 settings_card
    egui::Frame::none() // 字段/参数 egui
        .fill(theme::card()) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
        .rounding(Rounding::same(14.0)) // 调用方法 rounding
        .shadow(egui::epaint::Shadow { // 调用方法 shadow
            offset: egui::vec2(0.0, 3.0), // 字段/参数 offset
            blur: 12.0, // 字段/参数 blur
            spread: 0.0, // 字段/参数 spread
            color: theme::shadow(), // 字段/参数 color
        }) // 结束代码块
        .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.set_min_width(ui.available_width()); // 执行语句
            section_header(ui, title); // 调用 section_header
            ui.add_space(12.0); // 执行语句
            body(ui); // 调用 body
        }); // 结束代码块
} // 结束代码块

fn setting_label(ui: &mut egui::Ui, title: &str, desc: &str) { // 定义函数 setting_label
    // 函数 setting_label
    ui.vertical(|ui| { // 执行语句
        // 语句
        ui.label( // 执行语句
            RichText::new(title) // 执行语句
                .size(13.0) // 调用方法 size
                .strong() // 调用方法 strong
                .color(theme::text()), // 调用方法 color
        ); // 语句
        ui.label(RichText::new(desc).size(11.0).color(theme::subtext())); // 语句
    }); // 语句
} // 块结束

/// 单个设置项的一行：桌面端为「左侧标题 + 说明、右侧控件」同一行；紧凑端（手机 /
/// 窄屏）改为纵向堆叠（标题在上、控件在下），避免较长的说明文字把右侧控件挤出屏幕。
fn setting_row<R>( // 定义函数 setting_row
    ui: &mut egui::Ui, // 字段/参数 ui
    compact: bool, // 字段/参数 compact
    title: &str, // 字段/参数 title
    desc: &str, // 字段/参数 desc
    control: impl FnOnce(&mut egui::Ui) -> R, // 字段/参数 control
) -> Option<R> { // 执行语句
    let mut out = None; // 声明可变变量 out
    if compact { // 条件判断
        ui.vertical(|ui| { // 执行语句
            setting_label(ui, title, desc); // 调用 setting_label
            ui.add_space(8.0); // 执行语句
            out = Some(ui.horizontal(control).inner); // 赋值 out
        }); // 结束代码块
    } else { // 否则分支
        ui.horizontal(|ui| { // 执行语句
            setting_label(ui, title, desc); // 调用 setting_label
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                out = Some(control(ui)); // 赋值 out
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 顶栏副标题：每个页面回答一句「这页干什么」。
fn tab_subtitle(tab: Tab) -> &'static str { // 定义函数 tab_subtitle
    match tab { // 模式匹配分支
        Tab::Sense => "在场检测 · 人走自动锁屏 / 人回唤醒提示", // 匹配分支处理
        Tab::Policy => "离开多久锁 · 谁能解锁 · 安全兜底", // 匹配分支处理
        Tab::Dashboard => "整机状态 · 一键切换场景", // 匹配分支处理
        Tab::Devices => "本机灯效设备 · 风扇通道 · 接口", // 匹配分支处理
        Tab::Keyboard => "ATK 键盘 · 灯效 · 改键 · 高级键 · 点阵屏 · 性能 · 宏 · 配置 · 测试", // 匹配分支处理
        Tab::Mouse => "达尔优 EM915 · DPI · 灯效 · 按键 · 性能", // 匹配分支处理
        Tab::Lighting => "官方 Aura COM · 分区开关与实时预览", // 匹配分支处理
        Tab::Fan => "曲线编辑 · 实时转速需管理员", // 匹配分支处理
        Tab::AduGuard => "监控 ADU.exe 句柄泄漏 · 超阈值自动强制结束", // 匹配分支处理
        Tab::Web4k => "多站点在线壁纸库", // 匹配分支处理
        Tab::Library => "本地图库 · 一键设为壁纸", // 匹配分支处理
        Tab::Slideshow => "定时轮播 · 播放清单", // 匹配分支处理
        Tab::Online => "每日一图 · 自动更换", // 匹配分支处理
        Tab::Music => "本地音乐库 · 后台播放", // 匹配分支处理
        Tab::MusicLibrary => "全渠道在线乐库 · 分类歌曲 · 仅免费曲目", // 匹配分支处理
        Tab::Video => "本地视频库 · 独立播放窗口", // 匹配分支处理
        Tab::Live => "央视 / 卫视 · 官方鉴权 · 桌面内嵌播放", // 匹配分支处理
        Tab::WallpaperSettings => "显示方式 · 扫描 · 每日壁纸", // 匹配分支处理
        Tab::MusicSettings => "音乐目录 · 音乐音量 · 音乐循环", // 匹配分支处理
        Tab::VideoSettings => "视频目录 · 视频音量 · 视频循环", // 匹配分支处理
        Tab::HardwareSettings => "服务 · 灯效 · 风扇", // 匹配分支处理
        Tab::SenseSettings => "感知开关 · 摄像头 · 隐私", // 匹配分支处理
        Tab::RemoteConnect => "Aurora Desk · 远程连接与控制", // 匹配分支处理
        Tab::RemoteHost => "本机共享会话码 · 密码管理", // 匹配分支处理
        Tab::RemoteSettings => "中继 / P2P · 帧率 · 文件传输目录", // 匹配分支处理
        Tab::Settings => "外观 · 分区显示 · 行为 · 托盘 · 上报", // 匹配分支处理
        Tab::About => "版本 · 平台能力 · 反馈", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 矢量图标：不依赖字体里的几何字形（本机 msyh 缺 `◱ ⬒ ▦` 等，会渲染成豆腐块）。
fn paint_brand(p: &egui::Painter, rect: egui::Rect) { // 定义函数 paint_brand
    // 品牌标记：框 + 山（与「本地图库」图标同源，放大版）。
    let c = rect.center(); // 绑定变量 c
    let r = rect.width() * 0.5; // 绑定变量 r
    let inner = egui::Rect::from_center_size(c, Vec2::splat(r * 1.1)); // 绑定变量 inner
    p.rect_stroke( // 执行语句
        inner, // 传入或列举 inner
        Rounding::same(r * 0.14), // 执行语句
        Stroke::new(1.9_f32, Color32::WHITE), // 执行语句
    ); // 执行语句
    p.add(egui::Shape::line( // 执行语句
        vec![ // 执行语句
            egui::pos2(inner.left() + r * 0.06, inner.bottom() - r * 0.16), // 字段/参数 egui
            egui::pos2(c.x - r * 0.1, inner.top() + r * 0.28), // 字段/参数 egui
            egui::pos2(c.x + r * 0.06, inner.top() + r * 0.52), // 字段/参数 egui
            egui::pos2(inner.right() - r * 0.06, inner.top() + r * 0.28), // 字段/参数 egui
        ], // 结束代码块
        Stroke::new(1.8_f32, Color32::WHITE), // 执行语句
    )); // 执行语句
} // 结束代码块

fn paint_tab_icon(p: &egui::Painter, rect: egui::Rect, tab: Tab, color: Color32) { // 定义函数 paint_tab_icon
    let c = rect.center(); // 绑定变量 c
    let r = rect.width().min(rect.height()) * 0.5; // 绑定变量 r
    let s = Stroke::new(1.55_f32, color); // 绑定变量 s
    let line = |a: egui::Pos2, b: egui::Pos2| p.line_segment([a, b], s); // 绑定变量 line
    // `k` 是半径系数（0–1），保留参数让调用处读起来直观。
    let polar = |deg: f32, k: f32| { // 绑定变量 polar
        let rad = deg.to_radians(); // 绑定变量 rad
        egui::pos2(c.x + rad.cos() * r * k, c.y + rad.sin() * r * k) // 字段/参数 egui
    }; // 结束代码块
    match tab { // 模式匹配分支
        // 眼睛：在场检测。
        Tab::Sense => { // 匹配分支处理
            p.circle_stroke(c, r * 0.62, s); // 执行语句
            p.circle_filled(c, r * 0.22, color); // 执行语句
            line(polar(200.0, 0.78), polar(200.0, 1.05)); // 调用 line
            line(polar(340.0, 0.78), polar(340.0, 1.05)); // 调用 line
        } // 结束代码块
        // 盾牌：锁屏策略。
        Tab::Policy => { // 匹配分支处理
            let pts = vec![ // 绑定变量 pts
                egui::pos2(c.x - r * 0.6, c.y - r * 0.75), // 字段/参数 egui
                egui::pos2(c.x + r * 0.6, c.y - r * 0.75), // 字段/参数 egui
                egui::pos2(c.x + r * 0.55, c.y + r * 0.15), // 字段/参数 egui
                egui::pos2(c.x, c.y + r * 0.9), // 字段/参数 egui
                egui::pos2(c.x - r * 0.55, c.y + r * 0.15), // 字段/参数 egui
            ]; // 执行语句
            p.add(egui::Shape::closed_line(pts, s)); // 执行语句
        } // 结束代码块
        // 三条横杠 + 指针：控制面板。
        Tab::Dashboard => { // 匹配分支处理
            for (i, w) in [0.75_f32, 1.0, 0.55].iter().enumerate() { // 遍历循环
                let y = c.y - r * 0.5 + i as f32 * r * 0.5; // 绑定变量 y
                line( // 调用 line
                    egui::pos2(c.x - r * 0.8, y), // 字段/参数 egui
                    egui::pos2(c.x - r * 0.8 + r * 1.6 * w, y), // 字段/参数 egui
                ); // 执行语句
            } // 结束代码块
            p.circle_filled(egui::pos2(c.x + r * 0.55, c.y - r * 0.5), 1.9, color); // 执行语句
        } // 结束代码块
        // 四宫格：设备。
        Tab::Devices => { // 匹配分支处理
            let k = r * 0.44; // 绑定变量 k
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { // 遍历循环
                let rr = egui::Rect::from_center_size( // 绑定变量 rr
                    egui::pos2(c.x + dx * k * 1.15, c.y + dy * k * 1.15), // 字段/参数 egui
                    Vec2::splat(k * 1.5), // 执行语句
                ); // 执行语句
                p.rect_stroke(rr, Rounding::same(1.5), Stroke::new(1.4_f32, color)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        // 键盘：外框 + 两排键帽。
        Tab::Keyboard => { // 匹配分支处理
            let frame = egui::Rect::from_center_size(c, Vec2::new(r * 1.8, r * 1.15)); // 绑定变量 frame
            p.rect_stroke(frame, Rounding::same(2.5), s); // 执行语句
            let kw = r * 0.16; // 绑定变量 kw
            let kh = r * 0.14; // 绑定变量 kh
            for row in 0..2 { // 遍历循环
                let y = frame.top() + r * (0.28 + row as f32 * 0.34); // 绑定变量 y
                for i in 0..5 { // 遍历循环
                    let x = frame.left() + r * (0.28 + i as f32 * 0.27); // 绑定变量 x
                    p.rect_filled( // 执行语句
                        egui::Rect::from_center_size(egui::pos2(x, y), Vec2::new(kw, kh)), // 字段/参数 egui
                        Rounding::same(1.0), // 执行语句
                        color, // 传入或列举 color
                    ); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        // 鼠标：圆角机身 + 滚轮。
        Tab::Mouse => { // 匹配分支处理
            let body = egui::Rect::from_center_size(c, Vec2::new(r * 1.0, r * 1.55)); // 绑定变量 body
            let radius = r * 0.46; // 绑定变量 radius
            p.rect_stroke(body, Rounding::same(radius), s); // 执行语句
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x, body.top() + body.height() * 0.06), // 字段/参数 egui
                    egui::pos2(c.x, body.top() + body.height() * 0.38), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.2_f32, color), // 执行语句
            ); // 执行语句
            p.rect_filled( // 执行语句
                egui::Rect::from_center_size( // 字段/参数 egui
                    egui::pos2(c.x, body.top() + body.height() * 0.20), // 字段/参数 egui
                    Vec2::new(r * 0.13, r * 0.22), // 执行语句
                ), // 结束代码块
                Rounding::same(1.5), // 执行语句
                color, // 传入或列举 color
            ); // 执行语句
        } // 结束代码块
        // 灯泡：灯效。
        Tab::Lighting => { // 匹配分支处理
            p.circle_stroke(c + Vec2::new(0.0, -r * 0.2), r * 0.5, s); // 执行语句
            for i in 0..6 { // 遍历循环
                let a = i as f32 * 60.0 - 90.0; // 绑定变量 a
                line(polar(a, 0.72), polar(a, 1.0)); // 调用 line
            } // 结束代码块
            line( // 调用 line
                egui::pos2(c.x - r * 0.3, c.y + r * 0.45), // 字段/参数 egui
                egui::pos2(c.x + r * 0.3, c.y + r * 0.45), // 字段/参数 egui
            ); // 执行语句
        } // 结束代码块
        // 三叶风扇：散热。
        Tab::Fan => { // 匹配分支处理
            p.circle_stroke(c, r * 0.16, Stroke::new(1.4_f32, color)); // 执行语句
            for i in 0..3 { // 遍历循环
                let a0 = i as f32 * 120.0 - 90.0; // 绑定变量 a0
                let a1 = a0 + 62.0; // 绑定变量 a1
                let mut pts = Vec::new(); // 声明可变变量 pts
                for k in 0..7 { // 遍历循环
                    let t = k as f32 / 6.0; // 绑定变量 t
                    let a = a0 + (a1 - a0) * t; // 绑定变量 a
                    let rad = r * (0.42 + 0.5 * t); // 绑定变量 rad
                    let ang = a.to_radians(); // 绑定变量 ang
                    pts.push(egui::pos2(c.x + ang.cos() * rad, c.y + ang.sin() * rad)); // 执行语句
                } // 结束代码块
                p.add(egui::Shape::line(pts, Stroke::new(1.4_f32, color))); // 执行语句
            } // 结束代码块
        } // 结束代码块
        // 盾牌 + 脉冲线：ADU 句柄守护。
        Tab::AduGuard => { // 匹配分支处理
            let pts = vec![ // 绑定变量 pts
                egui::pos2(c.x - r * 0.6, c.y - r * 0.72), // 字段/参数 egui
                egui::pos2(c.x + r * 0.6, c.y - r * 0.72), // 字段/参数 egui
                egui::pos2(c.x + r * 0.54, c.y + r * 0.14), // 字段/参数 egui
                egui::pos2(c.x, c.y + r * 0.88), // 字段/参数 egui
                egui::pos2(c.x - r * 0.54, c.y + r * 0.14), // 字段/参数 egui
            ]; // 执行语句
            p.add(egui::Shape::closed_line(pts, s)); // 执行语句
            let pulse = vec![ // 绑定变量 pulse
                egui::pos2(c.x - r * 0.36, c.y + r * 0.04), // 字段/参数 egui
                egui::pos2(c.x - r * 0.16, c.y + r * 0.04), // 字段/参数 egui
                egui::pos2(c.x - r * 0.04, c.y - r * 0.24), // 字段/参数 egui
                egui::pos2(c.x + r * 0.10, c.y + r * 0.28), // 字段/参数 egui
                egui::pos2(c.x + r * 0.20, c.y + r * 0.04), // 字段/参数 egui
                egui::pos2(c.x + r * 0.36, c.y + r * 0.04), // 字段/参数 egui
            ]; // 执行语句
            p.add(egui::Shape::line(pulse, Stroke::new(1.3_f32, color))); // 执行语句
        } // 结束代码块
        // 地球：网上壁纸库。
        Tab::Web4k => { // 匹配分支处理
            p.circle_stroke(c, r * 0.72, s); // 执行语句
            line( // 调用 line
                egui::pos2(c.x - r * 0.72, c.y), // 字段/参数 egui
                egui::pos2(c.x + r * 0.72, c.y), // 字段/参数 egui
            ); // 执行语句
            line( // 调用 line
                egui::pos2(c.x, c.y - r * 0.72), // 字段/参数 egui
                egui::pos2(c.x, c.y + r * 0.72), // 字段/参数 egui
            ); // 执行语句
        } // 结束代码块
        // 相框 + 山：本地图库。
        Tab::Library => { // 匹配分支处理
            p.rect_stroke( // 执行语句
                egui::Rect::from_center_size(c, Vec2::splat(r * 1.6)), // 字段/参数 egui
                Rounding::same(2.0), // 执行语句
                s, // 传入或列举 s
            ); // 执行语句
            p.add(egui::Shape::line( // 执行语句
                vec![ // 执行语句
                    egui::pos2(c.x - r * 0.72, c.y + r * 0.62), // 字段/参数 egui
                    egui::pos2(c.x - r * 0.16, c.y - r * 0.2), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.12, c.y + r * 0.18), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.42, c.y - r * 0.32), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.72, c.y + r * 0.62), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.35_f32, color), // 执行语句
            )); // 执行语句
        } // 结束代码块
        // 播放三角：轮播。
        Tab::Slideshow => { // 匹配分支处理
            p.rect_stroke( // 执行语句
                egui::Rect::from_center_size(c, Vec2::new(r * 1.7, r * 1.4)), // 字段/参数 egui
                Rounding::same(3.0), // 执行语句
                s, // 传入或列举 s
            ); // 执行语句
            p.add(egui::Shape::convex_polygon( // 执行语句
                vec![ // 执行语句
                    egui::pos2(c.x - r * 0.22, c.y - r * 0.38), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.38, c.y), // 字段/参数 egui
                    egui::pos2(c.x - r * 0.22, c.y + r * 0.38), // 字段/参数 egui
                ], // 结束代码块
                color, // 传入或列举 color
                Stroke::NONE, // 执行语句
            )); // 执行语句
        } // 结束代码块
        // 音符：音乐播放器。
        Tab::Music => { // 匹配分支处理
            p.circle_stroke( // 执行语句
                egui::pos2(c.x - r * 0.38, c.y + r * 0.38), // 字段/参数 egui
                r * 0.26, // 执行语句
                Stroke::new(1.5_f32, color), // 执行语句
            ); // 执行语句
            line( // 调用 line
                egui::pos2(c.x - r * 0.14, c.y + r * 0.38), // 字段/参数 egui
                egui::pos2(c.x - r * 0.14, c.y - r * 0.62), // 字段/参数 egui
            ); // 执行语句
            line( // 调用 line
                egui::pos2(c.x - r * 0.14, c.y - r * 0.62), // 字段/参数 egui
                egui::pos2(c.x + r * 0.48, c.y - r * 0.48), // 字段/参数 egui
            ); // 执行语句
            line( // 调用 line
                egui::pos2(c.x + r * 0.48, c.y - r * 0.48), // 字段/参数 egui
                egui::pos2(c.x + r * 0.48, c.y + r * 0.28), // 字段/参数 egui
            ); // 执行语句
            p.circle_stroke( // 执行语句
                egui::pos2(c.x + r * 0.26, c.y + r * 0.48), // 字段/参数 egui
                r * 0.22, // 执行语句
                Stroke::new(1.5_f32, color), // 执行语句
            ); // 执行语句
        } // 结束代码块
        // 唱片架 + 音符：在线音乐库。
        Tab::MusicLibrary => { // 匹配分支处理
            let frame = egui::Rect::from_center_size(c, Vec2::new(r * 1.65, r * 1.45)); // 绑定变量 frame
            p.rect_stroke(frame, Rounding::same(2.0), s); // 执行语句
            for i in 0..2 { // 遍历循环
                let y = frame.center().y - r * 0.12 + i as f32 * r * 0.44; // 绑定变量 y
                line( // 调用 line
                    egui::pos2(frame.left() + r * 0.2, y), // 字段/参数 egui
                    egui::pos2(frame.right() - r * 0.3, y), // 字段/参数 egui
                ); // 执行语句
            } // 结束代码块
            p.circle_filled( // 执行语句
                egui::pos2(frame.right() - r * 0.34, frame.bottom() - r * 0.2), // 字段/参数 egui
                r * 0.12, // 执行语句
                color, // 传入或列举 color
            ); // 执行语句
            line( // 调用 line
                egui::pos2(frame.right() - r * 0.22, frame.bottom() - r * 0.2), // 字段/参数 egui
                egui::pos2(frame.right() - r * 0.22, frame.top() + r * 0.2), // 字段/参数 egui
            ); // 执行语句
        } // 结束代码块
        // 胶片 + 播放三角：视频播放器。
        Tab::Video | Tab::Live => { // 匹配分支处理
            let frame = egui::Rect::from_center_size(c, Vec2::new(r * 1.75, r * 1.3)); // 绑定变量 frame
            p.rect_stroke(frame, Rounding::same(2.5), s); // 执行语句
            for i in 0..3 { // 遍历循环
                let x = frame.left() + r * 0.22 + i as f32 * r * 0.56; // 绑定变量 x
                p.rect_filled( // 执行语句
                    egui::Rect::from_center_size( // 字段/参数 egui
                        egui::pos2(x, frame.top() + r * 0.12), // 字段/参数 egui
                        Vec2::new(r * 0.16, r * 0.12), // 执行语句
                    ), // 结束代码块
                    Rounding::ZERO, // 执行语句
                    color, // 传入或列举 color
                ); // 执行语句
                p.rect_filled( // 执行语句
                    egui::Rect::from_center_size( // 字段/参数 egui
                        egui::pos2(x, frame.bottom() - r * 0.12), // 字段/参数 egui
                        Vec2::new(r * 0.16, r * 0.12), // 执行语句
                    ), // 结束代码块
                    Rounding::ZERO, // 执行语句
                    color, // 传入或列举 color
                ); // 执行语句
            } // 结束代码块
            p.add(egui::Shape::convex_polygon( // 执行语句
                vec![ // 执行语句
                    egui::pos2(c.x - r * 0.22, c.y - r * 0.3), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.3, c.y), // 字段/参数 egui
                    egui::pos2(c.x - r * 0.22, c.y + r * 0.3), // 字段/参数 egui
                ], // 结束代码块
                color, // 传入或列举 color
                Stroke::NONE, // 执行语句
            )); // 执行语句
        } // 结束代码块
        // 日历：每日壁纸。
        Tab::Online => { // 匹配分支处理
            let rr = egui::Rect::from_center_size(c, Vec2::new(r * 1.6, r * 1.5)); // 绑定变量 rr
            p.rect_stroke(rr, Rounding::same(2.0), s); // 执行语句
            line( // 调用 line
                egui::pos2(rr.left(), rr.top() + r * 0.42), // 字段/参数 egui
                egui::pos2(rr.right(), rr.top() + r * 0.42), // 字段/参数 egui
            ); // 执行语句
            for i in 0..2 { // 遍历循环
                for j in 0..2 { // 遍历循环
                    p.circle_filled( // 执行语句
                        egui::pos2( // 字段/参数 egui
                            c.x - r * 0.32 + j as f32 * r * 0.64, // 执行语句
                            c.y + r * 0.02 + i as f32 * r * 0.4, // 执行语句
                        ), // 结束代码块
                        1.5, // 执行语句
                        color, // 传入或列举 color
                    ); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        // 齿轮：设置。
        Tab::Settings // 执行语句
        | Tab::WallpaperSettings // 执行语句
        | Tab::MusicSettings // 执行语句
        | Tab::VideoSettings // 执行语句
        | Tab::HardwareSettings // 执行语句
        | Tab::SenseSettings // 执行语句
        | Tab::RemoteSettings => { // 匹配分支处理
            p.circle_stroke(c, r * 0.42, s); // 执行语句
            p.circle_stroke(c, r * 0.78, Stroke::new(1.3_f32, color)); // 执行语句
            for i in 0..8 { // 遍历循环
                let a = i as f32 * 45.0; // 绑定变量 a
                line(polar(a, 0.78), polar(a, 0.98)); // 调用 line
            } // 结束代码块
        } // 结束代码块
        // 远程连接 / 本机共享：屏幕 + 双向连接线。
        Tab::RemoteConnect | Tab::RemoteHost => {
            let screen = egui::Rect::from_center_size(
                egui::pos2(c.x, c.y - r * 0.14),
                Vec2::new(r * 1.55, r * 1.1),
            );
            p.rect_stroke(screen, Rounding::same(2.2), s);
            line(
                egui::pos2(c.x - r * 0.45, c.y + r * 0.62),
                egui::pos2(c.x + r * 0.45, c.y + r * 0.62),
            );
            line(
                egui::pos2(c.x, screen.bottom()),
                egui::pos2(c.x, c.y + r * 0.62),
            );
            let arrow_dir = if tab == Tab::RemoteConnect { 1.0 } else { -1.0 };
            let ay = screen.center().y;
            line(
                egui::pos2(c.x - r * 0.34, ay),
                egui::pos2(c.x + r * 0.34, ay),
            );
            line(
                egui::pos2(c.x + r * 0.34 * arrow_dir, ay),
                egui::pos2(c.x + r * 0.1 * arrow_dir, ay - r * 0.22),
            );
            line(
                egui::pos2(c.x + r * 0.34 * arrow_dir, ay),
                egui::pos2(c.x + r * 0.1 * arrow_dir, ay + r * 0.22),
            );
        }
        // 信息：关于。
        Tab::About => { // 匹配分支处理
            p.circle_stroke(c, r * 0.8, s); // 执行语句
            p.circle_filled(egui::pos2(c.x, c.y - r * 0.36), 1.9, color); // 执行语句
            line( // 调用 line
                egui::pos2(c.x, c.y - r * 0.06), // 字段/参数 egui
                egui::pos2(c.x, c.y + r * 0.42), // 字段/参数 egui
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一级分区图标：壁纸 / 硬件 / 人脸。全部矢量绘制，不依赖图标字体。
fn paint_section_icon(p: &egui::Painter, rect: egui::Rect, s: Section, color: Color32) { // 定义函数 paint_section_icon
    let c = rect.center(); // 绑定变量 c
    let r = rect.width().min(rect.height()) * 0.5; // 绑定变量 r
    let stroke = Stroke::new(1.55_f32, color); // 绑定变量 stroke
    match s { // 模式匹配分支
        // 相框 + 山与太阳：壁纸。
        Section::Wallpaper => { // 匹配分支处理
            let frame = egui::Rect::from_center_size(c, Vec2::splat(r * 1.7)); // 绑定变量 frame
            p.rect_stroke(frame, Rounding::same(2.0), stroke); // 执行语句
            p.circle_stroke( // 执行语句
                egui::pos2(frame.left() + r * 0.45, frame.top() + r * 0.42), // 字段/参数 egui
                r * 0.16, // 执行语句
                Stroke::new(1.3_f32, color), // 执行语句
            ); // 执行语句
            p.add(egui::Shape::line( // 执行语句
                vec![ // 执行语句
                    egui::pos2(frame.left() + r * 0.12, frame.bottom() - r * 0.16), // 字段/参数 egui
                    egui::pos2(frame.left() + r * 0.52, frame.center().y + r * 0.1), // 字段/参数 egui
                    egui::pos2(frame.left() + r * 0.78, frame.bottom() - r * 0.34), // 字段/参数 egui
                    egui::pos2(frame.right() - r * 0.12, frame.bottom() - r * 0.16), // 字段/参数 egui
                ], // 结束代码块
                stroke, // 传入或列举 stroke
            )); // 执行语句
        } // 结束代码块
        // 芯片 + 引脚：硬件。
        Section::Hardware => { // 匹配分支处理
            let chip = egui::Rect::from_center_size(c, Vec2::splat(r * 1.15)); // 绑定变量 chip
            p.rect_stroke(chip, Rounding::same(2.0), stroke); // 执行语句
            p.rect_stroke( // 执行语句
                egui::Rect::from_center_size(c, Vec2::splat(r * 0.5)), // 字段/参数 egui
                Rounding::same(1.0), // 执行语句
                Stroke::new(1.2_f32, color), // 执行语句
            ); // 执行语句
            for k in [-0.5_f32, 0.0, 0.5] { // 遍历循环
                let d = r * 0.575 * k; // 绑定变量 d
                p.line_segment( // 执行语句
                    [ // 开始代码块
                        egui::pos2(chip.left(), c.y + d), // 字段/参数 egui
                        egui::pos2(chip.left() - r * 0.28, c.y + d), // 字段/参数 egui
                    ], // 结束代码块
                    Stroke::new(1.2_f32, color), // 执行语句
                ); // 执行语句
                p.line_segment( // 执行语句
                    [ // 开始代码块
                        egui::pos2(chip.right(), c.y + d), // 字段/参数 egui
                        egui::pos2(chip.right() + r * 0.28, c.y + d), // 字段/参数 egui
                    ], // 结束代码块
                    Stroke::new(1.2_f32, color), // 执行语句
                ); // 执行语句
                p.line_segment( // 执行语句
                    [ // 开始代码块
                        egui::pos2(c.x + d, chip.top()), // 字段/参数 egui
                        egui::pos2(c.x + d, chip.top() - r * 0.28), // 字段/参数 egui
                    ], // 结束代码块
                    Stroke::new(1.2_f32, color), // 执行语句
                ); // 执行语句
            } // 结束代码块
        } // 结束代码块
        // 取景框 + 人像：人脸识别。
        Section::Sense => { // 匹配分支处理
            let f = egui::Rect::from_center_size(c, Vec2::splat(r * 1.7)); // 绑定变量 f
            let k = r * 0.42; // 绑定变量 k
            for (pt, dx, dy) in [ // 遍历循环
                (f.left_top(), 1.0, 1.0), // 执行语句
                (f.right_top(), -1.0, 1.0), // 执行语句
                (f.left_bottom(), 1.0, -1.0), // 执行语句
                (f.right_bottom(), -1.0, -1.0), // 执行语句
            ] { // 执行语句
                p.line_segment( // 执行语句
                    [pt, pt + Vec2::new(dx * k, 0.0)], // 执行语句
                    Stroke::new(1.6_f32, color), // 执行语句
                ); // 执行语句
                p.line_segment( // 执行语句
                    [pt, pt + Vec2::new(0.0, dy * k)], // 执行语句
                    Stroke::new(1.6_f32, color), // 执行语句
                ); // 执行语句
            } // 结束代码块
            p.circle_stroke(egui::pos2(c.x, c.y - r * 0.3), r * 0.26, stroke); // 执行语句
            p.add(egui::Shape::line( // 执行语句
                vec![ // 执行语句
                    egui::pos2(c.x - r * 0.42, c.y + r * 0.62), // 字段/参数 egui
                    egui::pos2(c.x - r * 0.26, c.y + r * 0.18), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.26, c.y + r * 0.18), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.42, c.y + r * 0.62), // 字段/参数 egui
                ], // 结束代码块
                stroke, // 传入或列举 stroke
            )); // 执行语句
        } // 结束代码块
        // 黑胶唱片：音乐。
        Section::Music => { // 匹配分支处理
            let disc = egui::Rect::from_center_size(c, Vec2::splat(r * 1.6)); // 绑定变量 disc
            p.circle_stroke(disc.center(), r * 0.78, stroke); // 执行语句
            p.circle_stroke(disc.center(), r * 0.5, Stroke::new(1.2_f32, color)); // 执行语句
            p.circle_filled(disc.center(), r * 0.12, color); // 执行语句
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x + r * 0.18, c.y - r * 0.16), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.62, c.y - r * 0.62), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.4_f32, color), // 执行语句
            ); // 执行语句
        } // 结束代码块
        // 显示器 + 播放三角：视频。
        Section::Video => { // 匹配分支处理
            let screen = egui::Rect::from_center_size( // 绑定变量 screen
                egui::pos2(c.x, c.y - r * 0.12), // 字段/参数 egui
                Vec2::new(r * 1.65, r * 1.15), // 执行语句
            ); // 执行语句
            p.rect_stroke(screen, Rounding::same(2.5), stroke); // 执行语句
            p.add(egui::Shape::convex_polygon( // 执行语句
                vec![ // 执行语句
                    egui::pos2(screen.center().x - r * 0.2, screen.center().y - r * 0.3), // 字段/参数 egui
                    egui::pos2(screen.center().x + r * 0.34, screen.center().y), // 字段/参数 egui
                    egui::pos2(screen.center().x - r * 0.2, screen.center().y + r * 0.3), // 字段/参数 egui
                ], // 结束代码块
                color, // 传入或列举 color
                Stroke::NONE, // 执行语句
            )); // 执行语句
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x - r * 0.55, c.y + r * 0.64), // 字段/参数 egui
                    egui::pos2(c.x + r * 0.55, c.y + r * 0.64), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.4_f32, color), // 执行语句
            ); // 执行语句
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x, screen.bottom()), // 字段/参数 egui
                    egui::pos2(c.x, c.y + r * 0.64), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.3_f32, color), // 执行语句
            ); // 执行语句
        } // 结束代码块
        // 远程桌面：双显示器互联图标。
        Section::Remote => {
            let back = egui::Rect::from_center_size(
                egui::pos2(c.x + r * 0.24, c.y - r * 0.22),
                Vec2::new(r * 1.1, r * 0.78),
            );
            let front = egui::Rect::from_center_size(
                egui::pos2(c.x - r * 0.2, c.y + r * 0.18),
                Vec2::new(r * 1.18, r * 0.84),
            );
            p.rect_stroke(back, Rounding::same(2.0), Stroke::new(1.25_f32, color));
            p.rect_filled(front, Rounding::same(2.0), theme::bg());
            p.rect_stroke(front, Rounding::same(2.0), stroke);
            p.line_segment(
                [
                    egui::pos2(front.center().x - r * 0.3, front.bottom() + r * 0.2),
                    egui::pos2(front.center().x + r * 0.3, front.bottom() + r * 0.2),
                ],
                Stroke::new(1.25_f32, color),
            );
        }
    } // 结束代码块
} // 结束代码块

/// 一级分区按钮：56px 图标 + 10px 名称。选中时整块强调底 + 左侧竖条。
fn section_button(ui: &mut egui::Ui, section: Section, selected: bool) -> bool { // 定义函数 section_button
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(60.0, 58.0), egui::Sense::click()); // 解构绑定变量
    let hovered = resp.hovered(); // 绑定变量 hovered
    let t = if theme::reduce_motion() { // 绑定变量 t
        if hovered { // 条件判断
            1.0 // 执行语句
        } else { // 否则分支
            0.0 // 执行语句
        } // 结束代码块
    } else { // 否则分支
        ui.ctx().animate_bool(resp.id, hovered) // 执行语句
    }; // 结束代码块
    if selected { // 条件判断
        theme::paint_rect_glow( // 字段/参数 theme
            ui.painter(), // 执行语句
            rect.shrink2(Vec2::new(2.0, 2.0)), // 执行语句
            Rounding::same(12.0), // 执行语句
            theme::glow(), // 字段/参数 theme
            28, // 执行语句
        ); // 执行语句
        ui.painter().rect_filled( // 执行语句
            rect.shrink2(Vec2::new(2.0, 2.0)), // 执行语句
            Rounding::same(12.0), // 执行语句
            theme::accent_soft(), // 字段/参数 theme
        ); // 执行语句
        ui.painter().rect_filled( // 执行语句
            egui::Rect::from_min_size( // 字段/参数 egui
                egui::pos2(rect.left() + 1.0, rect.center().y - 11.0), // 字段/参数 egui
                egui::vec2(3.0, 22.0), // 字段/参数 egui
            ), // 结束代码块
            Rounding::same(2.0), // 执行语句
            theme::accent(), // 字段/参数 theme
        ); // 执行语句
    } else if t > 0.01 { // 否则若满足条件
        let base = theme::accent_soft(); // 绑定变量 base
        let c = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (70.0 * t) as u8); // 绑定变量 c
        ui.painter() // 执行语句
            .rect_filled(rect.shrink2(Vec2::new(2.0, 2.0)), Rounding::same(12.0), c); // 调用方法 rect_filled
    } // 结束代码块
    let color = if selected { // 绑定变量 color
        theme::accent() // 字段/参数 theme
    } else if hovered { // 否则若满足条件
        theme::text() // 字段/参数 theme
    } else { // 否则分支
        theme::subtext() // 字段/参数 theme
    }; // 结束代码块
    let icon_y = rect.center().y - 9.0; // 绑定变量 icon_y
    paint_section_icon( // 调用 paint_section_icon
        ui.painter(), // 执行语句
        egui::Rect::from_center_size(egui::pos2(rect.center().x, icon_y), Vec2::splat(18.0)), // 字段/参数 egui
        section, // 传入或列举 section
        color, // 传入或列举 color
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(rect.center().x, icon_y + 19.0), // 字段/参数 egui
        egui::Align2::CENTER_CENTER, // 字段/参数 egui
        section.label(), // 执行语句
        egui::FontId::proportional(9.0), // 字段/参数 egui
        color, // 传入或列举 color
    ); // 执行语句
    if hovered { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    resp.clicked() // 执行语句
} // 结束代码块

/// 二级子页按钮：整行 32px，图标 + 名称，选中时浅底 + 左侧色条。
fn subpage_button(ui: &mut egui::Ui, tab: Tab, selected: bool) -> bool { // 定义函数 subpage_button
    let w = ui.available_width(); // 绑定变量 w
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), egui::Sense::click()); // 解构绑定变量
    let hovered = resp.hovered(); // 绑定变量 hovered
    if selected { // 条件判断
        theme::paint_rect_glow(ui.painter(), rect, Rounding::same(8.0), theme::glow(), 18); // 字段/参数 theme
        ui.painter() // 执行语句
            .rect_filled(rect, Rounding::same(8.0), theme::accent_soft()); // 调用方法 rect_filled
        ui.painter().rect_filled( // 执行语句
            egui::Rect::from_min_size( // 字段/参数 egui
                egui::pos2(rect.left() + 1.0, rect.center().y - 7.0), // 字段/参数 egui
                egui::vec2(3.0, 14.0), // 字段/参数 egui
            ), // 结束代码块
            Rounding::same(2.0), // 执行语句
            theme::accent(), // 字段/参数 theme
        ); // 执行语句
    } else if hovered { // 否则若满足条件
        ui.painter() // 执行语句
            .rect_filled(rect, Rounding::same(8.0), theme::extreme()); // 调用方法 rect_filled
    } // 结束代码块
    let color = if selected { // 绑定变量 color
        theme::accent() // 字段/参数 theme
    } else if hovered { // 否则若满足条件
        theme::text() // 字段/参数 theme
    } else { // 否则分支
        theme::subtext() // 字段/参数 theme
    }; // 结束代码块
    let icon_center = egui::pos2(rect.left() + 20.0, rect.center().y); // 绑定变量 icon_center
    paint_tab_icon( // 调用 paint_tab_icon
        ui.painter(), // 执行语句
        egui::Rect::from_center_size(icon_center, Vec2::splat(14.0)), // 字段/参数 egui
        tab, // 传入或列举 tab
        color, // 传入或列举 color
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(icon_center.x + 15.0, rect.center().y), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        tab.short_page(), // 执行语句
        egui::FontId::proportional(11.5), // 字段/参数 egui
        color, // 传入或列举 color
    ); // 执行语句
    if hovered { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    resp.clicked() // 执行语句
} // 结束代码块

/// 二级栏顶部的一句话说明（一级菜单的定位）。
fn section_hint(s: Section) -> &'static str { // 定义函数 section_hint
    match s { // 模式匹配分支
        Section::Wallpaper => "图库 · 轮播 · 每日一图", // 匹配分支处理
        Section::Music => "本地音乐 · 在线乐库 · 后台播放", // 匹配分支处理
        Section::Video => "本地视频 · 电视直播", // 匹配分支处理
        Section::Hardware => "Aura 灯效 · 键盘 · 鼠标 · 风扇", // 匹配分支处理
        Section::Sense => "人走锁屏 · 人回提示", // 匹配分支处理
        Section::Remote => "远程连接 · 本机共享 · 端到端加密", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 顶栏 HUD 用的英文分区代号。
fn section_code(s: Section) -> &'static str { // 定义函数 section_code
    match s { // 模式匹配分支
        Section::Wallpaper => "WALLPAPER", // 匹配分支处理
        Section::Music => "AUDIO", // 匹配分支处理
        Section::Video => "VIDEO", // 匹配分支处理
        Section::Hardware => "HARDWARE", // 匹配分支处理
        Section::Sense => "SENTINEL", // 匹配分支处理
        Section::Remote => "REMOTE", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 移动端内容区顶部的二级页签：自动换行的胶囊。
///
/// 壁纸分区有 5 个页签，390px 宽放不下一行。之前用隐藏滚动条的横向
/// `ScrollArea`，第 5 个只露出半个圆角、也没有任何可横滑的提示，等于
/// 入口不可点。这里改用 `horizontal_wrapped`：一行放不下就换行，
/// 保证每个页签都完整可见、可点，不依赖手势。
fn mobile_subtabs(ui: &mut egui::Ui, kids: &'static [Tab], current: Tab) -> Option<Tab> { // 定义函数 mobile_subtabs
    let mut hit = None; // 声明可变变量 hit
    ui.horizontal_wrapped(|ui| { // 执行语句
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0); // 赋值 ui.spacing_mut().item...
        for t in kids { // 遍历循环
            let selected = *t == current; // 绑定变量 selected
            let text = t.short_page(); // 绑定变量 text
            let galley = ui.painter().layout_no_wrap( // 绑定变量 galley
                text.to_string(), // 执行语句
                egui::FontId::proportional(11.5), // 字段/参数 egui
                if selected { // 条件判断
                    theme::accent() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
            let w = galley.size().x + 26.0; // 绑定变量 w
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), egui::Sense::click()); // 解构绑定变量
            if selected { // 条件判断
                ui.painter() // 执行语句
                    .rect_filled(rect, Rounding::same(14.0), theme::accent_soft()); // 调用方法 rect_filled
            } else if resp.hovered() { // 否则若满足条件
                ui.painter() // 执行语句
                    .rect_filled(rect, Rounding::same(14.0), theme::extreme()); // 调用方法 rect_filled
            } // 结束代码块
            ui.painter().galley( // 执行语句
                egui::pos2( // 字段/参数 egui
                    rect.center().x - galley.size().x * 0.5, // 执行语句
                    rect.center().y - galley.size().y * 0.5, // 执行语句
                ), // 结束代码块
                galley, // 传入或列举 galley
                if selected { // 条件判断
                    theme::accent() // 字段/参数 theme
                } else { // 否则分支
                    theme::subtext() // 字段/参数 theme
                }, // 结束代码块
            ); // 执行语句
            if resp.hovered() { // 条件判断
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
            } // 结束代码块
            if resp.clicked() { // 条件判断
                hit = Some(*t); // 赋值 hit
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    hit // 执行语句
} // 结束代码块

/// 太阳 / 月亮：主题切换（同样是矢量，避免字形缺失）。
fn paint_theme_icon(p: &egui::Painter, rect: egui::Rect, dark: bool, color: Color32) { // 定义函数 paint_theme_icon
    let c = rect.center(); // 绑定变量 c
    let s = Stroke::new(1.5_f32, color); // 绑定变量 s
    if dark { // 条件判断
        // 当前是深色 → 显示太阳（点了会变浅色）。
        p.circle_stroke(c, rect.width() * 0.24, s); // 执行语句
        for i in 0..8 { // 遍历循环
            let a = (i as f32 * 45.0).to_radians(); // 绑定变量 a
            let (x, y) = (a.cos(), a.sin()); // 解构绑定变量
            let r = rect.width() * 0.5; // 绑定变量 r
            p.line_segment( // 执行语句
                [ // 开始代码块
                    egui::pos2(c.x + x * r * 0.6, c.y + y * r * 0.6), // 字段/参数 egui
                    egui::pos2(c.x + x * r * 0.9, c.y + y * r * 0.9), // 字段/参数 egui
                ], // 结束代码块
                Stroke::new(1.3_f32, color), // 执行语句
            ); // 执行语句
        } // 结束代码块
    } else { // 否则分支
        // 当前是浅色 → 显示月亮（点了会变深色）。
        p.circle_stroke(c, rect.width() * 0.36, s); // 执行语句
        p.circle_filled( // 执行语句
            c + Vec2::new(rect.width() * 0.16, -rect.width() * 0.14), // 执行语句
            rect.width() * 0.34, // 执行语句
            theme::surface(), // 字段/参数 theme
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

fn theme_rail_button(ui: &mut egui::Ui, dark: bool) -> bool { // 定义函数 theme_rail_button
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(56.0, 34.0), egui::Sense::click()); // 解构绑定变量
    if resp.hovered() { // 条件判断
        ui.painter().rect_filled( // 执行语句
            rect.shrink2(Vec2::new(2.0, 2.0)), // 执行语句
            Rounding::same(11.0), // 执行语句
            theme::accent_soft(), // 字段/参数 theme
        ); // 执行语句
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    paint_theme_icon( // 调用 paint_theme_icon
        ui.painter(), // 执行语句
        egui::Rect::from_center_size(rect.center(), Vec2::splat(16.0)), // 字段/参数 egui
        dark, // 传入或列举 dark
        if resp.hovered() { // 条件判断
            theme::text() // 字段/参数 theme
        } else { // 否则分支
            theme::subtext() // 字段/参数 theme
        }, // 结束代码块
    ); // 执行语句
    resp.clicked() // 执行语句
} // 结束代码块

/// A single bottom-nav item: stacked section icon + label with a soft selected pill.（中文说明）
fn bottom_nav_section_button( // 定义函数 bottom_nav_section_button
    ui: &mut egui::Ui, // 字段/参数 ui
    section: Section, // 字段/参数 section
    selected: bool, // 字段/参数 selected
    width: f32, // 字段/参数 width
) -> bool { // 执行语句
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click()); // 解构绑定变量
    let hovered = resp.hovered(); // 绑定变量 hovered
    if selected { // 条件判断
        ui.painter().rect_filled( // 执行语句
            rect.shrink2(egui::vec2(6.0, 4.0)), // 执行语句
            Rounding::same(12.0), // 执行语句
            theme::accent_soft(), // 字段/参数 theme
        ); // 执行语句
    } else if hovered { // 否则若满足条件
        ui.painter().rect_filled( // 执行语句
            rect.shrink2(egui::vec2(6.0, 4.0)), // 执行语句
            Rounding::same(12.0), // 执行语句
            theme::extreme(), // 字段/参数 theme
        ); // 执行语句
    } // 结束代码块
    let color = if selected { // 绑定变量 color
        theme::accent() // 字段/参数 theme
    } else { // 否则分支
        theme::subtext() // 字段/参数 theme
    }; // 结束代码块
    let center = rect.center(); // 绑定变量 center
    paint_section_icon( // 调用 paint_section_icon
        ui.painter(), // 执行语句
        egui::Rect::from_center_size(egui::pos2(center.x, center.y - 11.0), Vec2::splat(17.0)), // 字段/参数 egui
        section, // 传入或列举 section
        color, // 传入或列举 color
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(center.x, center.y + 12.0), // 字段/参数 egui
        egui::Align2::CENTER_CENTER, // 字段/参数 egui
        section.label(), // 执行语句
        egui::FontId::proportional(11.0), // 字段/参数 egui
        color, // 传入或列举 color
    ); // 执行语句
    if hovered { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    resp.clicked() // 执行语句
} // 结束代码块

/// A single bottom-nav item for a concrete page (kept for global tools).（中文说明）
#[allow(dead_code)] // 忽略指定编译警告
fn bottom_nav_button(ui: &mut egui::Ui, tab: Tab, label: &str, selected: bool, width: f32) -> bool { // 定义函数 bottom_nav_button
    // 函数 bottom_nav_button
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click()); // 调用 let
    let hovered = resp.hovered(); // 变量 hovered
    if selected { // 条件判断
        // 条件分支
        ui.painter() // 语句
            .rect_filled( // 调用方法 rect_filled
                rect.shrink2(egui::vec2(6.0, 4.0)), // 执行语句
                Rounding::same(12.0), // 执行语句
                theme::accent_soft(), // 字段/参数 theme
            ); // 语句
    } else if hovered { // 否则若满足条件
        // 条件分支
        ui.painter() // 语句
            .rect_filled( // 调用方法 rect_filled
                rect.shrink2(egui::vec2(6.0, 4.0)), // 执行语句
                Rounding::same(12.0), // 执行语句
                theme::extreme(), // 字段/参数 theme
            ); // 语句
    } // 块结束
    let color = if selected { // 绑定变量 color
        theme::accent() // 字段/参数 theme
    } else { // 否则分支
        theme::subtext() // 字段/参数 theme
    }; // 变量 color
    let center = rect.center(); // 变量 center
    paint_tab_icon( // 调用 paint_tab_icon
        ui.painter(), // 执行语句
        egui::Rect::from_center_size(egui::pos2(center.x, center.y - 11.0), Vec2::splat(17.0)), // 字段/参数 egui
        tab, // 传入或列举 tab
        color, // 传入或列举 color
    ); // 执行语句
    ui.painter().text( // 执行语句
        // 语句
        egui::pos2(center.x, center.y + 12.0), // 字段 egui
        egui::Align2::CENTER_CENTER,           // 字段 egui
        label,                                 // 语句
        egui::FontId::proportional(11.0),      // 字段 egui
        color,                                 // 语句
    ); // 块结束
    if hovered { // 条件判断
        // 条件分支
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 语句
    } // 块结束
    resp.clicked() // 语句
} // 块结束

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response { // 定义函数 primary_button
    // 函数 primary_button
    ui.add( // 执行语句
        // 语句
        egui::Button::new( // 字段/参数 egui
            RichText::new(text) // 执行语句
                .size(12.5) // 调用方法 size
                .color(Color32::WHITE) // 调用方法 color
                .strong(), // 调用方法 strong
        ) // 调用 new
        .fill(theme::accent()) // 语句
        .rounding(Rounding::same(9.0)) // 语句
        .min_size(Vec2::new(0.0, 30.0)), // 语句
    ) // 块结束
} // 块结束

fn ghost_button(ui: &mut egui::Ui, text: &str) -> egui::Response { // 定义函数 ghost_button
    // 函数 ghost_button
    ui.add( // 执行语句
        // 语句
        egui::Button::new(RichText::new(text).size(12.5).color(theme::text())) // 调用 new
            .fill(theme::extreme()) // 语句
            .rounding(Rounding::same(9.0)) // 语句
            .min_size(Vec2::new(0.0, 30.0)), // 语句
    ) // 块结束
} // 块结束

/// A small pill-style segmented option (e.g. 浅色 / 深色), themed to the palette.
fn segment(ui: &mut egui::Ui, selected: bool, text: &str) -> bool { // 定义函数 segment
    // 函数 segment
    let galley = ui // 变量 galley
        .painter() // 语句
        .layout_no_wrap( // 调用方法 layout_no_wrap
            text.to_string(), // 执行语句
            egui::FontId::proportional(12.5), // 字段/参数 egui
            theme::text(), // 字段/参数 theme
        ); // 语句
    let textw = (galley.size().x + 26.0).max(40.0); // 变量 textw
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(textw, 28.0), egui::Sense::click()); // 调用 let
    let fill = if selected { // 绑定变量 fill
        // 变量 fill
        theme::accent_soft() // 调用 accent_soft
    } else if resp.hovered() { // 否则若满足条件
        // 条件分支
        theme::extreme() // 调用 extreme
    } else { // 否则分支
        // 语句
        Color32::TRANSPARENT // 语句
    }; // 块结束
    if fill != Color32::TRANSPARENT { // 条件判断
        // 条件分支
        ui.painter().rect_filled(rect, Rounding::same(9.0), fill); // 语句
    } // 块结束
    let color = if selected { // 绑定变量 color
        theme::accent() // 字段/参数 theme
    } else { // 否则分支
        theme::subtext() // 字段/参数 theme
    }; // 变量 color
    ui.painter().text( // 执行语句
        // 语句
        rect.center(),                    // 语句
        egui::Align2::CENTER_CENTER,      // 字段 egui
        text,                             // 语句
        egui::FontId::proportional(12.5), // 字段 egui
        color,                            // 语句
    ); // 块结束
    if resp.hovered() { // 条件判断
        // 条件分支
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 语句
    } // 块结束
    resp.clicked() // 语句
} // 块结束

/// 卡片角落的收藏星标：已收藏为实心 ★（强调色），未收藏为空心 ☆。
fn star_button(ui: &mut egui::Ui, fav: bool) -> bool { // 定义函数 star_button
    // 函数 star_button
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 20.0), egui::Sense::click()); // 调用 let
    let color = if fav { // 绑定变量 color
        // 变量 color
        theme::accent() // 调用 accent
    } else if resp.hovered() { // 否则若满足条件
        // 条件分支
        theme::text() // 调用 text
    } else { // 否则分支
        // 语句
        theme::subtext() // 调用 subtext
    }; // 块结束
    ui.painter().text( // 执行语句
        // 语句
        rect.center(),                    // 语句
        egui::Align2::CENTER_CENTER,      // 字段 egui
        if fav { "★" } else { "☆" },      // 语句
        egui::FontId::proportional(15.0), // 字段 egui
        color,                            // 语句
    ); // 块结束
    if resp.hovered() { // 条件判断
        // 条件分支
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 语句
    } // 块结束
    resp.on_hover_text(if fav { "取消收藏" } else { "收藏" }) // 执行语句
        .clicked() // 语句
} // 块结束

fn collect_images( // 定义函数 collect_images
    // 函数 collect_images
    dir: &Path,                // 字段 dir
    recursive: bool,           // 字段 recursive
    out: &mut Vec<PathBuf>,    // 字段 out
    denied: &mut Vec<PathBuf>, // 字段 denied
) { // 执行语句
    collect_images_inner(dir, recursive, out, denied, 0); // 调用 collect_images_inner
} // 结束代码块

fn collect_images_inner( // 定义函数 collect_images_inner
    dir: &Path, // 字段/参数 dir
    recursive: bool, // 字段/参数 recursive
    out: &mut Vec<PathBuf>, // 字段/参数 out
    denied: &mut Vec<PathBuf>, // 字段/参数 denied
    depth: usize, // 字段/参数 depth
) { // 执行语句
    if out.len() >= MAX_LIBRARY_IMAGES || depth > MAX_SCAN_DEPTH { // 条件判断
        return; // 返回结果
    } // 结束代码块
    // 语句
    let rd = match std::fs::read_dir(dir) { // 绑定变量 rd
        // 变量 rd
        Ok(r) => r, // 匹配分支
        Err(e) => { // 返回错误结果
            // 匹配分支
            if e.kind() == std::io::ErrorKind::PermissionDenied { // 条件判断
                // 条件分支
                denied.push(dir.to_path_buf()); // 语句
            } // 块结束
            return; // 返回
        } // 块结束
    }; // 块结束
    for e in rd.flatten() { // 遍历循环
        if out.len() >= MAX_LIBRARY_IMAGES { // 条件判断
            return; // 返回结果
        } // 结束代码块
        // 循环
        let p = e.path(); // 变量 p
        let Ok(ft) = e.file_type() else { // 绑定变量 Ok
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        // 不跟随符号链接 / 目录联接，防止循环目录把扫描卡死。
        if ft.is_symlink() { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if ft.is_dir() { // 条件判断
            // 条件分支
            if recursive { // 条件判断
                // 条件分支
                collect_images_inner(&p, recursive, out, denied, depth + 1); // 调用 collect_images_inner
            } // 块结束
        } else if ft.is_file() && is_media(&p) { // 否则若满足条件
            // 条件分支
            out.push(p); // 语句
        } // 块结束
    } // 块结束
} // 块结束

/// 图片或视频（动态壁纸）。视频扩展名见 [`wp_engine_wallpaper::wallpaper::thumbs::is_video_file`]。
fn is_media(p: &Path) -> bool { // 定义函数 is_media
    // 函数 is_media
    if wp_engine_wallpaper::wallpaper::thumbs::is_video_file(p) { // 条件判断
        // 条件分支
        return true; // 返回
    } // 块结束
    match p // 模式匹配分支
        .extension() // 调用方法 extension
        .and_then(|s| s.to_str()) // 映射转换值
        .map(|s| s.to_ascii_lowercase()) // 映射转换值
    { // 开始代码块
        // 分支匹配
        Some(ext) => matches!( // 构造有值选项
            // 匹配分支
            ext.as_str(),                                                     // 语句
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "tif" | "tiff"  // 语句
        ), // 语句
        None => false, // 匹配分支
    } // 块结束
} // 块结束

fn fmt_duration(secs: u64) -> String { // 定义函数 fmt_duration
    // 函数 fmt_duration
    if secs >= 86400 { // 条件判断
        // 条件分支
        format!("{}天{}时", secs / 86400, (secs % 86400) / 3600) // 语句
    } else if secs >= 3600 { // 否则若满足条件
        // 条件分支
        format!("{}时{}分", secs / 3600, (secs % 3600) / 60) // 语句
    } else if secs >= 60 { // 否则若满足条件
        // 条件分支
        format!("{}分{}秒", secs / 60, secs % 60) // 语句
    } else { // 否则分支
        // 语句
        format!("{}秒", secs) // 语句
    } // 块结束
} // 块结束

fn ellipsis(s: &str, max: usize) -> String { // 定义函数 ellipsis
    // 函数 ellipsis
    let cs: Vec<char> = s.chars().collect(); // 变量 cs
    if cs.len() <= max { // 条件判断
        // 条件分支
        s.to_string() // 语句
    } else { // 否则分支
        // 语句
        let mut t: String = cs[..max].iter().collect(); // 变量 t
        t.push('…'); // 语句
        t // 语句
    } // 块结束
} // 块结束

fn open_path(path: &Path) { // 定义函数 open_path
    // 函数 open_path
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        let _ = std::process::Command::new("explorer").arg(path).spawn(); // 变量 _
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    { // 开始代码块
        // 语句
        let _ = std::process::Command::new("open").arg(path).spawn(); // 变量 _
    } // 块结束
    #[cfg(all(unix, not(target_os = "macos")))] // 语句
    { // 开始代码块
        // 语句
        let _ = std::process::Command::new("xdg-open").arg(path).spawn(); // 变量 _
    } // 块结束
} // 块结束

/// Open a URL in the system default browser.（中文说明：打开、默认）
fn open_url(url: &str) { // 定义函数 open_url
    let _ = wp_infra_platform::url_open::open(url); // 绑定变量 _
} // 块结束

/// Decide whether a window-close should be swallowed into the tray.（中文说明：关闭、窗口）
/// `can_restore` means there is some way to bring the window back (system tray（中文说明：窗口）
/// or global hotkey); if not, and the user explicitly quit, we fall through to a（中文说明）
/// real exit so the app can never get stuck un-closable and unrecoverable.（中文说明：获取）
fn should_background_on_close( // 定义函数 should_background_on_close
    // 函数 should_background_on_close
    close_requested: bool,     // 字段 close_requested
    close_to_background: bool, // 字段 close_to_background
    can_restore: bool,         // 字段 can_restore
    force_quit: bool,          // 字段 force_quit
) -> bool { // 执行语句
    // 语句
    close_requested && close_to_background && can_restore && !force_quit // 语句
} // 块结束

/// Return the oldest keys that must be dropped so `order` fits within `cap`.（中文说明：返回）
fn evict_plan(order: &[PathBuf], cap: usize) -> Vec<PathBuf> { // 定义函数 evict_plan
    // 函数 evict_plan
    if order.len() <= cap { // 条件判断
        // 条件分支
        return Vec::new(); // 返回
    } // 块结束
    order[..order.len() - cap].to_vec() // 语句
} // 块结束

/// 这张图是 App 自己生成的海报缓存吗（动态壁纸首帧 / 视频锁屏截帧）？
///
/// 海报统一写在配置目录下的 `live_posters` / `lock_posters` 子目录里（见
/// [`App::live_poster_path`] 与 [`App::set_lock_from_video`]），只是「动态壁纸的
/// 静态帧」缓存，并非用户的壁纸，因此不能进入轮播清单。这里只比较父目录名，
/// 以免 Windows 盘符 / 大小写差异导致路径前缀比对失效。
fn is_generated_poster(path: &Path) -> bool { // 定义函数 is_generated_poster
    // 函数 is_generated_poster
    path.parent() // 执行语句
        .and_then(|dir| dir.file_name()) // 映射转换值
        .and_then(|name| name.to_str()) // 映射转换值
        .map(|name| { // 映射转换值
            // 语句
            name.eq_ignore_ascii_case("live_posters") || name.eq_ignore_ascii_case("lock_posters") // 执行语句
        }) // 结束代码块
        .unwrap_or(false) // 调用方法 unwrap_or
} // 块结束

/// 网格列数：紧凑布局固定 2–3 列，桌面布局按可用宽度自适应（宽屏笔记本一屏放更多张）。
fn grid_cols(avail: f32, compact: bool) -> usize { // 定义函数 grid_cols
    if compact { // 条件判断
        if avail < 470.0 { // 条件判断
            2 // 执行语句
        } else { // 否则分支
            3 // 执行语句
        } // 结束代码块
    } else { // 否则分支
        let item_w = CELL_W + CARD_PAD * 2.0; // 绑定变量 item_w
        (((avail + GAP) / (item_w + GAP)).floor() as usize).max(1) // 执行语句
    } // 结束代码块
} // 结束代码块

fn media_dirs_mut( // 定义函数 media_dirs_mut
    cfg: &mut wp_domain::config::MediaCfg, // 字段/参数 cfg
    kind: crate::media_api::Kind, // 字段/参数 kind
) -> &mut Vec<PathBuf> { // 执行语句
    match kind { // 模式匹配分支
        crate::media_api::Kind::Audio => &mut cfg.music_dirs, // 匹配分支处理
        crate::media_api::Kind::Video => &mut cfg.video_dirs, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 网格单元宽度：紧凑布局把可用宽度按列数均分，桌面布局用固定宽度。
fn grid_cell_w(avail: f32, compact: bool) -> f32 { // 定义函数 grid_cell_w
    if compact { // 条件判断
        let n = grid_cols(avail, compact) as f32; // 绑定变量 n
        ((avail - GAP * (n - 1.0)) / n - CARD_PAD * 2.0).max(120.0) // 执行语句
    } else { // 否则分支
        CELL_W // 执行语句
    } // 结束代码块
} // 结束代码块

/// 预览大图区高度：按窗口高度自适应。矮屏笔记本给更矮的预览，避免把下方列表挤出
/// 可视区（这样在大图预览打开时列表依然能正常上下滑动查看）。
fn preview_img_height(ctx: &egui::Context, frac: f32) -> f32 { // 定义函数 preview_img_height
    let vh = ctx.screen_rect().height(); // 绑定变量 vh
    (vh * frac).clamp(150.0, 420.0) // 执行语句
} // 结束代码块

/// 常驻可见的垂直滚动区：滚动条始终显示（内容不足一屏也保留轨道），
/// 并占满可用高度。这样右侧「可上下滑动」一目了然，点击预览 / 操作后也不会消失。
fn vscroll() -> egui::ScrollArea { // 定义函数 vscroll
    let area = egui::ScrollArea::vertical() // 绑定变量 area
        .auto_shrink([false, false]) // 调用方法 auto_shrink
        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysVisible); // 调用方法 scroll_bar_visibility
    // 截图回归时可固定滚动位置，便于检查首屏以下的卡片 / 列表内容。
    if let Some(offset) = std::env::var("WP_SHOT_SCROLL_Y") // 模式匹配条件分支
        .ok() // 调用方法 ok
        .and_then(|value| value.trim().parse::<f32>().ok()) // 映射转换值
    { // 开始代码块
        return area.vertical_scroll_offset(offset); // 返回结果
    } // 结束代码块
    area // 执行语句
} // 结束代码块

/// 「窄桌面」布局判定：窗口宽度介于紧凑阈值与笔记本阈值之间（1366×768 / 1280×720
/// 等小尺寸笔记本，或高 DPI 缩放后的较小逻辑宽度）。用于收紧侧栏与页面留白。
fn is_narrow(ctx: &egui::Context) -> bool { // 定义函数 is_narrow
    let w = ctx.screen_rect().width(); // 绑定变量 w
    w >= COMPACT_BREAK && w < NARROW_BREAK // 执行语句
} // 结束代码块

/// 音乐库播放器空闲清理条件：解析播放地址、启动 mpv 或等待错误提示期间
/// 都不能清空状态，否则点击歌曲后会一直停在「正在获取免费播放地址」。
fn library_player_may_reset( // 定义函数 library_player_may_reset
    running: bool, // 字段/参数 running
    starting: bool, // 字段/参数 starting
    pending_start: bool, // 字段/参数 pending_start
    resolving_song: bool, // 字段/参数 resolving_song
    has_error: bool, // 字段/参数 has_error
) -> bool { // 执行语句
    !running && !starting && !pending_start && !resolving_song && !has_error // 执行语句
} // 结束代码块

/// 轻量随机索引：随机轮播只需要避免连续重复，不需要密码学随机数，
/// 因此用时间种子做一次整数混洗，省掉通用随机数库及其传递依赖。
fn random_index(len: usize) -> usize { // 定义函数 random_index
    if len <= 1 { // 条件判断
        return 0; // 返回结果
    } // 结束代码块
    let mut x = SystemTime::now() // 声明可变变量 x
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_nanos() as u64) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    x ^= x >> 30; // 执行语句
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9); // 赋值 x
    x ^= x >> 27; // 执行语句
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB); // 赋值 x
    x ^= x >> 31; // 执行语句
    (x as usize) % len // 执行语句
} // 结束代码块

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::{ // 引入模块 super::
        evict_plan, is_generated_poster, library_player_may_reset, should_background_on_close, // 执行语句
    }; // 引入依赖
    use std::path::{Path, PathBuf}; // 引入依赖

    #[test] // 语句
    fn close_logic_matrix() { // 定义函数 close_logic_matrix
        // 函数 close_logic_matrix
        // Normal close with everything enabled -> background.（中文说明：关闭、启用）
        assert!(should_background_on_close(true, true, true, false)); // 语句
                                                                      // Explicit quit always exits.（中文说明）
        assert!(!should_background_on_close(true, true, true, true)); // 语句
                                                                      // No way to restore the window -> must exit.（中文说明：窗口）
        assert!(!should_background_on_close(true, true, false, false)); // 语句
                                                                        // Setting off -> exit.（中文说明）
        assert!(!should_background_on_close(true, false, true, false)); // 语句
                                                                        // No close request -> nothing to do.（中文说明：关闭、请求）
        assert!(!should_background_on_close(false, true, true, false)); // 语句
    } // 块结束

    #[test] // 语句
    fn eviction_is_bounded_and_oldest_first() { // 定义函数 eviction_is_bounded_and_oldest_first
        // 函数 eviction_is_bounded_and_oldest_first
        let order: Vec<PathBuf> = (0..10).map(|i| PathBuf::from(format!("{i}.png"))).collect(); // 变量 order
                                                                                                // Under cap -> nothing evicted.（中文说明）
        assert!(evict_plan(&order, 10).is_empty()); // 语句
        assert!(evict_plan(&order, 20).is_empty()); // 语句
                                                    // Over cap -> drop the oldest (len - cap) entries.（中文说明）
        let plan = evict_plan(&order, 7); // 变量 plan
        assert_eq!(plan.len(), 3); // 语句
        assert_eq!(plan[0], PathBuf::from("0.png")); // 语句
        assert_eq!(plan[2], PathBuf::from("2.png")); // 语句
    } // 块结束

    #[test] // 语句
    fn posters_of_live_wallpapers_are_detected() { // 定义函数 posters_of_live_wallpapers_are_detected
        // 函数 posters_of_live_wallpapers_are_detected
        // 动态壁纸首帧海报 / 视频锁屏截帧都写在配置目录的海报子目录里，必须能识别出来；
        // 用户自己的壁纸（哪怕名字里就带 `live_posters`）则不应被误判。
        assert!(is_generated_poster(Path::new("/cfg/live_posters/a.png"))); // 语句
        assert!(is_generated_poster(Path::new("/cfg/lock_posters/a.png"))); // 语句
        assert!(!is_generated_poster(Path::new("/pics/loop.mp4"))); // 语句
        assert!(!is_generated_poster(Path::new("/pics/live_posters.png"))); // 语句
        assert!(!is_generated_poster(Path::new("/cfg/a.png"))); // 语句
        assert!(!is_generated_poster(Path::new("a.png"))); // 语句
    } // 块结束

    #[test] // 单元测试用例标记
    fn library_player_is_not_reset_while_resolving_or_showing_error() { // 定义函数 library_player_is_not_reset_while_resolving_or_showing_error
        assert!(!library_player_may_reset(false, false, false, true, false)); // 断言校验结果
        assert!(!library_player_may_reset(false, false, false, false, true)); // 断言校验结果
        assert!(!library_player_may_reset(true, false, false, false, false)); // 断言校验结果
        assert!(!library_player_may_reset(false, true, false, false, false)); // 断言校验结果
        assert!(library_player_may_reset(false, false, false, false, false)); // 断言校验结果
    } // 结束代码块
} // 块结束
