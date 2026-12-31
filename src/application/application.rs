//! The egui application: library grid, slideshow controls, settings, about.

use crate::application::service::wallpaper::thumbs::Thumbnailer; // 引入依赖
use crate::application::service::wallpaper::{self, Fit}; // 引入依赖
use crate::domain::sense::model::FaceModelKind;
use crate::infrastructure::config::{config_dir, Config, Mode}; // 引入依赖
use crate::interfaces::ui::kit as ui_kit; // v2 共享控件
use crate::interfaces::ui::pages::{HardwareView, PageAction, SenseView}; // v2 页面层
use crate::interfaces::ui::theme; // 引入依赖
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
const PAGE_MAX_W: f32 = 1280.0;
/// 页面底板与内部卡片之间的安全间距，避免卡片贴到背景边缘。
const PAGE_PAD: f32 = 14.0;
/// Below this content width (or on a phone/tablet) the layout switches to the
/// compact, touch-friendly single-pane mode with a bottom navigation bar.
// 平板（834 逻辑像素）也走底部 Dock / 单列布局：桌面双栏在 834 宽会把
// 工具栏挤到重叠。900 以上再进入侧栏桌面布局。
const COMPACT_BREAK: f32 = 900.0; // 常量 COMPACT_BREAK
/// 「窄桌面」断点：常见笔记本（1366×768 / 1280×720，或高 DPI 缩放后的较小逻辑
/// 宽度）低于此宽度时，收紧侧栏宽度与页面留白，把更多空间让给内容区——但仍保留
/// 桌面式侧栏（不进入手机/平板紧凑单栏）。
const NARROW_BREAK: f32 = 1400.0; // 常量 NARROW_BREAK
/// How many images each album shows before a "load more" button appears.
/// Keeps very large folders from building thousands of card widgets per frame.
const PAGE_IMAGES: usize = 48; // 常量 PAGE_IMAGES
/// Upper bound on decoded thumbnail textures kept in RAM/VRAM. Cards that
/// scroll far out of view are evicted (and re-requested when visible again) so
/// a 3000-image full-disk scan can't pin ~1.4 GB of textures.
const TEX_CAP: usize = 180; // 常量 TEX_CAP
/// 用户手动选择的文件夹最多收录多少条媒体；避免误选 C:\ 或异常目录时
/// 把内存和后续 UI 数据量推到老机器无法承受的程度。
const MAX_LIBRARY_IMAGES: usize = 50_000;
/// 递归目录深度上限：防御符号链接 / 目录联接形成的环，避免栈溢出。
const MAX_SCAN_DEPTH: usize = 64;
/// 依赖下载失败后的自动重试间隔。
const SENSE_DEP_RETRY: Duration = Duration::from_secs(10 * 60);

struct SenseEnrollUi {
    name: String,
    samples: usize,
    needed: usize,
    pose: crate::application::service::sense::face::FacePose,
    hint: String,
}

/// 一级菜单。壁纸 / 音乐 / 视频 / 硬件 / 智能感知并列，各自带二级页。
///
/// 以后要加「音乐」「视频」等分区，只需在这里加一个变体、在 [`Section::children`]
/// 里列出子页，再补一个图标画法即可，外壳不用改。
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Section {
    Wallpaper,
    Music,
    Video,
    Hardware,
    Sense,
}

impl Section {
    /// 一级菜单的显示名（侧栏 / 移动端底部导航 / 顶栏面包屑共用）。
    pub fn label(self) -> &'static str {
        match self {
            Section::Wallpaper => "壁纸",
            Section::Music => "音乐",
            Section::Video => "视频",
            Section::Hardware => "硬件",
            Section::Sense => "智能感知",
        }
    }

    /// 该一级菜单下的二级页，顺序即侧栏顺序。
    pub fn children(self) -> &'static [Tab] {
        match self {
            Section::Wallpaper => &[
                Tab::Web4k,
                Tab::Library,
                Tab::Slideshow,
                Tab::Online,
                Tab::WallpaperSettings,
            ],
            Section::Music => &[Tab::MusicLibrary, Tab::Music, Tab::MusicSettings],
            Section::Video => &[Tab::Video, Tab::Live, Tab::VideoSettings],
            Section::Hardware => &[
                Tab::Dashboard,
                Tab::Devices,
                Tab::Keyboard,
                Tab::Mouse,
                Tab::Lighting,
                Tab::Fan,
                Tab::AduGuard,
                Tab::HardwareSettings,
            ],
            Section::Sense => &[Tab::Sense, Tab::Policy, Tab::SenseSettings],
        }
    }

    /// 从别的分区切进来时先落在哪一页。
    pub fn default_tab(self) -> Tab {
        self.children()[0]
    }

    /// 依次排列，侧栏按这个顺序画。
    pub const ALL: [Section; 5] = [
        Section::Wallpaper,
        Section::Music,
        Section::Video,
        Section::Hardware,
        Section::Sense,
    ];
}

#[derive(PartialEq, Eq, Clone, Copy)] // 语句
pub enum Tab {
    // 枚举 Tab
    Sense,        // 智能感知（默认首屏）
    Policy,       // 锁屏策略
    Dashboard,    // 控制面板
    Devices,      // 设备
    Keyboard,     // ATK 键盘
    Mouse,        // 达尔优鼠标
    Lighting,     // 灯效 & Aura Sync
    Fan,          // 散热 Fan Xpert
    AduGuard,     // ADU.exe 句柄泄漏守护
    Web4k,        // 语句
    Library,      // 语句
    Slideshow,    // 语句
    Online,       // 语句
    Music,        // 本地音乐播放器
    MusicLibrary, // 咪咕音乐在线乐库
    Video,        // 本地视频播放器
    Live,         // 央视 / 卫视直播
    WallpaperSettings,
    MusicSettings,
    VideoSettings,
    HardwareSettings,
    SenseSettings,
    Settings, // 通用设置（全局工具页）
    About,    // 语句
} // 块结束

impl Tab {
    /// 这个子页归属哪个一级菜单。
    pub fn section(self) -> Section {
        match self {
            Tab::Web4k | Tab::Library | Tab::Slideshow | Tab::Online | Tab::WallpaperSettings => {
                Section::Wallpaper
            }
            Tab::Music | Tab::MusicLibrary | Tab::MusicSettings => Section::Music,
            Tab::Video | Tab::Live | Tab::VideoSettings => Section::Video,
            Tab::Dashboard
            | Tab::Devices
            | Tab::Keyboard
            | Tab::Mouse
            | Tab::Lighting
            | Tab::Fan
            | Tab::AduGuard
            | Tab::HardwareSettings => Section::Hardware,
            Tab::Sense | Tab::Policy | Tab::SenseSettings => Section::Sense,
            // 通用设置 / 关于是全局工具页，挂在「壁纸」下只为让面包屑有落点；
            // 它们真正的入口固定在侧栏底部。
            Tab::Settings | Tab::About => Section::Wallpaper,
        }
    }

    /// 每个一级菜单的「设置」页（该分区的专属配置）。
    pub fn is_section_settings(self) -> bool {
        matches!(
            self,
            Tab::WallpaperSettings
                | Tab::MusicSettings
                | Tab::VideoSettings
                | Tab::HardwareSettings
                | Tab::SenseSettings
        )
    }

    /// 全局工具页（通用设置 / 关于），不属于任何业务分区。
    pub fn is_global(self) -> bool {
        matches!(self, Tab::Settings | Tab::About)
    }

    /// 手机端全屏页标题栏文案。
    fn mobile_title(self) -> &'static str {
        match self {
            Tab::Sense => "智能感知",
            Tab::Policy => "锁屏策略",
            Tab::Dashboard => "控制面板",
            Tab::Devices => "设备",
            Tab::Keyboard => "键盘",
            Tab::Mouse => "鼠标",
            Tab::Lighting => "灯效 & Aura Sync",
            Tab::Fan => "散热 Fan Xpert",
            Tab::AduGuard => "ADU 守护",
            Tab::Web4k => "网上壁纸库",
            Tab::Library => "本地壁纸库",
            Tab::Slideshow => "轮播",
            Tab::Online => "每日壁纸",
            Tab::Music => "音乐播放器",
            Tab::MusicLibrary => "音乐库",
            Tab::Video => "视频播放器",
            Tab::Live => "电视直播",
            Tab::WallpaperSettings => "壁纸设置",
            Tab::MusicSettings => "音乐设置",
            Tab::VideoSettings => "视频设置",
            Tab::HardwareSettings => "硬件设置",
            Tab::SenseSettings => "识别设置",
            Tab::Settings => "通用设置",
            Tab::About => "关于",
        }
    }

    /// 是否属于华硕硬件域（决定后台采样是否挂起）。
    fn is_hardware(self) -> bool {
        matches!(
            self,
            Tab::Dashboard
                | Tab::Devices
                | Tab::Keyboard
                | Tab::Mouse
                | Tab::Lighting
                | Tab::Fan
                | Tab::AduGuard
                | Tab::HardwareSettings
        )
    }

    /// 二级栏用的完整页面名（比 `short()` 长一点，栏宽够）。
    fn short_page(self) -> &'static str {
        match self {
            Tab::Sense => "实时感知",
            Tab::Policy => "锁屏策略",
            Tab::Dashboard => "控制面板",
            Tab::Devices => "设备清单",
            Tab::Keyboard => "键盘",
            Tab::Mouse => "鼠标",
            Tab::Lighting => "灯效 & Aura",
            Tab::Fan => "散热 Fan Xpert",
            Tab::AduGuard => "ADU 守护",
            Tab::Web4k => "在线壁纸库",
            Tab::Library => "本地壁纸库",
            Tab::Slideshow => "轮播播放",
            Tab::Online => "每日壁纸",
            Tab::Music => "音乐播放器",
            Tab::MusicLibrary => "音乐库",
            Tab::Video => "视频播放器",
            Tab::Live => "电视直播",
            Tab::WallpaperSettings => "壁纸设置",
            Tab::MusicSettings => "音乐设置",
            Tab::VideoSettings => "视频设置",
            Tab::HardwareSettings => "硬件设置",
            Tab::SenseSettings => "识别设置",
            Tab::Settings => "通用设置",
            Tab::About => "关于",
        }
    }
}

/// 网上壁纸库中，原图下载完成后要执行的动作。
#[derive(Clone, Copy, PartialEq, Eq)] // 语句
enum WebApply {
    // 枚举 WebApply
    Wallpaper, // 语句
    Lock,      // 语句
    Save,      // 语句
} // 块结束

/// 网上壁纸库中，动态壁纸（原视频 mp4）下载完成后要执行的动作。
#[derive(Clone, Copy, PartialEq, Eq, Default)] // 语句
enum WebVideoAfter {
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
enum AfterMpv {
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
enum WallJob {
    // 枚举 WallJob
    /// 设置静态壁纸（含显示方式）。
    SetStatic(PathBuf, Fit), // 语句
    /// Android：通过 JNI 设置动态壁纸。
    #[cfg(target_os = "android")]
    SetDynamic(PathBuf),
    /// 从视频截取一帧作为海报；`to_lock` 表示截好后设为锁屏。
    Poster {
        video: PathBuf,
        out: PathBuf,
        to_lock: bool,
    }, // 语句
} // 块结束

/// 后台壁纸操作的结果。
enum WallDone {
    // 枚举 WallDone
    Static {
        path: PathBuf,
        name: String,
        /// Android：这是「动态壁纸」（已拉起系统预览，需用户点「设为壁纸」确认）。
        dynamic: bool,
        result: Result<(), String>,
    }, // 语句
    Poster {
        out: PathBuf,
        to_lock: bool,
        result: Result<(), String>,
    }, // 语句
} // 块结束

enum Action {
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
    Media(crate::interfaces::ui::pages::media::MediaAction),
    /// 电视直播页请求：开始 / 停止 / 窗口控制。
    Live(crate::interfaces::ui::pages::live::LiveAction),
    ExpandAllAlbums,    // 语句
    CollapseAllAlbums,  // 语句
    RetryPermissions,   // 语句
    OpenPermissionPage, // 语句
    RequestCameraPermission,
    DownloadSenseDependencies,
    /// 智能感知总开关：统一负责启动 / 停止摄像头、下载与后台任务。
    SetSenseEnabled(bool),
    SetFaceModel(FaceModelKind),
    RestartElevated,
    DismissPermissions, // 语句
    Quit,               // 语句
    ReapplyCurrent,     // 语句
    /// 把视频设为锁屏：Windows 锁屏只能设置静态图片，先截取一帧再设置。
    LockVideo(PathBuf), // 语句
    /// 移动端打开本地壁纸详情页。
    OpenDetail(PathBuf),
    ToggleMode,
} // 块结束

/// Snapshot of the persisted config, used to detect changes and autosave.
#[derive(PartialEq)] // 语句
struct Snapshot {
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
    sense: crate::infrastructure::config::SenseCfg,     // 人脸感知配置
    armoury: crate::infrastructure::config::ArmouryCfg, // 华硕硬件配置
    media: crate::infrastructure::config::MediaCfg,     // 音乐 / 视频播放器配置
} // 块结束

impl Snapshot {
    // 实现
    fn of(c: &Config) -> Self {
        // 函数 of
        Self {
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
        } // 块结束
    } // 块结束
} // 块结束

/// 启动「壁纸操作」后台工作线程：串行执行会阻塞的静态壁纸设置与视频截帧，
/// 结果经通道回传由 UI 线程消费。串行是刻意的——SPI 广播本就不该并发，且
/// mpv 截帧很吃 CPU。
fn spawn_wall_worker() -> (std::sync::mpsc::Sender<WallJob>, Receiver<WallDone>) {
    let (tx, rx) = std::sync::mpsc::channel::<WallJob>(); // 调用 let
    let (dtx, drx) = std::sync::mpsc::channel::<WallDone>(); // 调用 let
    std::thread::spawn(move || {
        // 调用 spawn
        crate::infrastructure::platform::enter_background_thread();
        while let Ok(job) = rx.recv() {
            // 循环
            crate::application::service::report::thread_state(
                "wallpaper",
                "设置静态壁纸 / 截帧",
                true,
            );
            let done = match job {
                // 变量 done
                WallJob::SetStatic(p, fit) => {
                    // 匹配分支
                    let name = p // 变量 name
                        .file_name() // 语句
                        .map(|s| s.to_string_lossy().to_string()) // 语句
                        .unwrap_or_default(); // 语句
                    WallDone::Static {
                        // 语句
                        path: p.clone(),                           // 字段 path
                        name,                                      // 语句
                        dynamic: false,                            // 字段 dynamic
                        result: wallpaper::set_wallpaper(&p, fit), // 字段 result
                    } // 块结束
                } // 块结束
                #[cfg(target_os = "android")]
                WallJob::SetDynamic(p) => {
                    let name = p
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    WallDone::Static {
                        path: p.clone(),
                        name,
                        dynamic: true,
                        result: crate::interfaces::android_jni::set_dynamic_wallpaper(&p),
                    }
                }
                WallJob::Poster {
                    video,
                    out,
                    to_lock,
                } => WallDone::Poster {
                    // 匹配分支
                    out: out.clone(), // 字段 out
                    to_lock,          // 字段 to_lock
                    result: crate::application::service::wallpaper::livewall::poster_frame(
                        &video, &out,
                    ), // 字段 result
                }, // 块结束
            }; // 块结束
            crate::application::service::report::thread_state(
                "wallpaper",
                "设置静态壁纸 / 截帧",
                false,
            );
            if dtx.send(done).is_err() {
                // 条件分支
                break; // 语句
            } // 块结束
        } // 块结束
    }); // 语句
    (tx, drx) // 语句
} // 块结束

/// 启动「动态壁纸首帧海报」后台生成线程（单线程，尽力而为）。
fn spawn_poster_worker() -> (
    std::sync::mpsc::Sender<(PathBuf, PathBuf)>,
    Receiver<(PathBuf, bool)>,
) {
    let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, PathBuf)>(); // 调用 let
    let (dtx, drx) = std::sync::mpsc::channel::<(PathBuf, bool)>(); // 调用 let
    std::thread::spawn(move || {
        // 调用 spawn
        crate::infrastructure::platform::enter_background_thread();
        while let Ok((video, out)) = rx.recv() {
            // 循环
            crate::application::service::report::thread_state(
                "poster",
                "生成动态壁纸首帧海报",
                true,
            );
            let ok = out.is_file()
                || crate::application::service::wallpaper::livewall::poster_frame(&video, &out)
                    .is_ok(); // 变量 ok
            crate::application::service::report::thread_state(
                "poster",
                "生成动态壁纸首帧海报",
                false,
            );
            if dtx.send((out, ok)).is_err() {
                // 条件分支
                break; // 语句
            } // 块结束
        } // 块结束
    }); // 语句
    (tx, drx) // 语句
} // 块结束

/// 动态壁纸宿主操作的命令。
#[derive(Clone)]
enum LiveCmd {
    /// 设为动态壁纸（内部会先停掉旧宿主）。
    Set(PathBuf),
    /// 停止动态壁纸。
    Stop,
}

/// 提交给「动态壁纸宿主线程」的**最新一条**命令（只保留最后一次，自动合并）。
///
/// 轮播快速切换时可能连发多条命令；宿主操作本身要建窗口 / 起 mpv（数百毫秒），
/// 若逐条排队会越积越多。这里用「单槽 + 条件变量」只保留最后一条：中间那些
/// 已被后续命令覆盖，跳过它们是安全的（Set 内部本就会先停旧宿主）。
#[derive(Clone)]
struct LiveSlot {
    inner: std::sync::Arc<(std::sync::Mutex<Option<LiveCmd>>, std::sync::Condvar)>,
}

impl LiveSlot {
    fn submit(&self, cmd: LiveCmd) {
        let (m, c) = &*self.inner;
        if let Ok(mut g) = m.lock() {
            *g = Some(cmd);
            c.notify_one();
        }
    }

    /// 取走待处理命令（Windows 宿主线程用轮询 + 消息泵，不阻塞在条件变量）。
    #[cfg(windows)]
    fn take(&self) -> Option<LiveCmd> {
        let (m, _) = &*self.inner;
        m.lock().ok().and_then(|mut g| g.take())
    }
}

/// Windows 上把动态壁纸宿主操作放到后台线程执行：`create_host_window` 会与
/// Explorer 通信（`SendMessageTimeout`、跨进程 `CreateWindowEx/SetWindowPos`）、
/// 并 `kill + wait` 旧 mpv，跑在 UI 线程上正是「切到动态壁纸瞬间未响应」的主因。
/// macOS 的 `NSWindow` 必须在主线程创建，故只在 Windows 启用（见 `LIVE_ASYNC`）。
fn spawn_live_worker() -> (LiveSlot, Receiver<(Option<PathBuf>, Result<(), String>)>) {
    let slot = LiveSlot {
        inner: std::sync::Arc::new((
            std::sync::Mutex::new(None::<LiveCmd>),
            std::sync::Condvar::new(),
        )),
    };
    let (dtx, drx) = std::sync::mpsc::channel::<(Option<PathBuf>, Result<(), String>)>();
    let s = slot.clone();
    std::thread::spawn(move || loop {
        #[cfg(windows)]
        let cmd = loop {
            // 宿主窗口属于本线程：必须持续泵消息，否则 Explorer / DWM / mpv
            // 发来的同步消息会把对方一起阻塞（表现为整个桌面卡住）。
            crate::infrastructure::platform::power::pump_thread_messages();
            if let Some(cmd) = s.take() {
                break Some(cmd);
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        #[cfg(not(windows))]
        let cmd = {
            let (m, c) = &*s.inner;
            let mut g = match m.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            while g.is_none() {
                g = match c.wait(g) {
                    Ok(g) => g,
                    Err(_) => return,
                };
            }
            g.take()
        };
        let Some(cmd) = cmd else { return };
        crate::application::service::report::thread_state("live", "动态壁纸宿主", true);
        let (what, res) = match cmd {
            LiveCmd::Set(p) => {
                let r = crate::application::service::wallpaper::livewall::set_live_wallpaper(&p);
                (Some(p), r)
            }
            LiveCmd::Stop => (
                None,
                crate::application::service::wallpaper::livewall::stop(),
            ),
        };
        if dtx.send((what, res)).is_err() {
            return;
        }
        crate::application::service::report::thread_state("live", "动态壁纸宿主", false);
    });
    (slot, drx)
}

/// 是否把动态壁纸宿主操作放到后台线程（仅 Windows）。
const LIVE_ASYNC: bool = cfg!(windows);

/// 托盘隐藏时的后台唤醒闸门。
///
/// 只有轮播、每日壁纸、下载、媒体播放等确实需要 UI 线程推进的任务才置位；
/// 固定壁纸且无其他后台任务时线程阻塞在条件变量上，不再周期性空唤醒。
struct BackgroundPulse {
    demanded: Mutex<bool>,
    wake: Condvar,
}

impl BackgroundPulse {
    fn new() -> Self {
        Self {
            demanded: Mutex::new(false),
            wake: Condvar::new(),
        }
    }

    fn set(&self, on: bool) {
        let mut guard = match self.demanded.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        if *guard == on {
            return;
        }
        *guard = on;
        if on {
            self.wake.notify_all();
        }
    }

    fn wait(&self) {
        let mut guard = match self.demanded.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        while !*guard {
            guard = match self.wake.wait(guard) {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
        }
    }
}

pub struct App {
    // 结构体 App
    cfg: Config,          // 字段 cfg
    images: Vec<PathBuf>, // 字段 images
    /// Images grouped by their containing folder (folders = albums).
    albums: Vec<crate::domain::wallpaper::albums::Album>, // 字段 albums
    /// Folders the last scan could not read (used to prompt for permission).
    permission_issues: Vec<PathBuf>, // 字段 permission_issues
    current: Option<usize>, // 字段 current
    last_switch: Instant, // 字段 last_switch
    posters_warmed: bool, // 动态壁纸首帧海报是否已后台预热
    /// 后台大图预览解码（库/轮播大图、网上壁纸库详情大图）。
    previewer: crate::application::service::wallpaper::thumbs::Previewer, // 字段 previewer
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
    live_video_active: Option<PathBuf>,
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
    lock_elev_rx: Option<Receiver<crate::infrastructure::platform::elevate::ElevationResult>>, // 字段 lock_elev_rx
    status: String,                                     // 字段 status
    tab: Tab,                                           // 字段 tab
    thumb: Thumbnailer,                                 // 字段 thumb
    tex_cache: HashMap<PathBuf, Option<TextureHandle>>, // 字段 tex_cache
    /// Insertion order of `tex_cache` keys, used for bounded eviction.
    tex_order: Vec<PathBuf>, // 字段 tex_order
    preview: Option<(PathBuf, TextureHandle)>,          // 字段 preview
    applied_theme: usize,                               // 字段 applied_theme
    hotkey: crate::infrastructure::platform::hotkey::Hotkey, // 字段 hotkey
    tray: Option<crate::infrastructure::platform::tray::Tray>, // 字段 tray
    scan_rx: Option<Receiver<Vec<PathBuf>>>,            // 字段 scan_rx
    scanning: bool,                                     // 字段 scanning
    window_hidden: bool,                                // 字段 window_hidden
    /// Windows 系统材质是否真正生效；失败时为 false，继续用程序化玻璃。
    window_material_active: bool,
    /// 托盘隐藏时，后台定时线程是否还需要叫醒 UI。固定壁纸且无感知时保持关闭。
    background_pulse: Arc<BackgroundPulse>,
    /// 上次清理 / 补全轮播清单的时间（`sync_playlist` 限流）。
    playlist_sync_at: Instant,
    force_quit: bool, // 字段 force_quit
    /// 「关于 → 遇到问题？」里的反馈描述（仅当前会话保存，不写入配置）。
    feedback_text: String,
    feedback_note: Option<String>,
    /// 智能感知开启时，点窗口 × 先询问「退出程序 / 隐藏到托盘」。
    quit_prompt: bool,
    #[cfg(windows)] // 语句
    window_hwnd: isize, // 字段 window_hwnd
    monitors: usize,         // 字段 monitors
    primary_res: (i32, i32), // 字段 primary_res
    /// 系统休眠 / 显示变化后的壁纸恢复时刻（延迟执行，等 DWM / Explorer 稳定）。
    power_recover_at: Option<Instant>,
    /// 是否收到过「显示器已关闭」：只在重新点亮时恢复，避免普通唤醒也重启动态壁纸。
    power_display_off: bool,
    /// 盖板当前是否合上（用于区分真正的「开盖」和偶发的盖板状态通知）。
    power_lid_closed: bool,
    // Online daily wallpaper (Bing) state.
    online_rx:
        Option<Receiver<Result<crate::infrastructure::provider::online::OnlineImage, String>>>, // 字段 online_rx
    online_loading: bool, // 字段 online_loading
    online_img: Option<crate::infrastructure::provider::online::OnlineImage>, // 字段 online_img
    online_tex: Option<TextureHandle>, // 字段 online_tex
    online_idx: u32,      // 字段 online_idx
    online_boot_checked: bool, // 字段 online_boot_checked
    last_online_auto: Instant, // 字段 last_online_auto
    // 网上壁纸库（多站点汇总：必应 / 彼岸图网 / MoeWalls / MotionBGs）状态。
    /// 浏览大类：`false` = 静态壁纸，`true` = 动态壁纸。
    web_dynamic: bool, // 字段 web_dynamic
    /// 清晰度筛选（全部 / 4K / 1080P）。
    web_resolution: crate::infrastructure::config::WebResFilter,
    web_items: Vec<crate::infrastructure::provider::websrc::Item>, // 字段 web_items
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
    web_list_rx:
        Option<Receiver<Result<crate::infrastructure::provider::websrc::MergedPage, String>>>, // 字段 web_list_rx
    web_thumb: crate::infrastructure::provider::websrc::ThumbWorker, // 字段 web_thumb
    web_thumbs: HashMap<String, Option<TextureHandle>>,              // 字段 web_thumbs
    web_thumb_order: Vec<String>,                                    // 字段 web_thumb_order
    web_full: HashMap<u64, Option<crate::infrastructure::provider::websrc::Full>>, // 字段 web_full
    web_pending_item: Option<crate::infrastructure::provider::websrc::Item>, // 字段 web_pending_item
    web_full_rx: Option<
        Receiver<(
            u64,
            Result<crate::infrastructure::provider::websrc::Full, String>,
        )>,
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
    /// Compact (phone/tablet or narrow window) layout with a bottom nav bar.
    compact: bool, // 字段 compact
    /// Android 系统栏安全区（状态栏高度），单位为 egui 点。
    safe_top: f32, // 字段 safe_top
    /// Android 系统栏安全区（虚拟导航 / 手势条高度），单位为 egui 点。
    safe_bottom: f32, // 字段 safe_bottom
    /// 上次刷新系统栏安全区的时间（限流，避免每帧都做 JNI 调用）。
    #[cfg_attr(not(target_os = "android"), allow(dead_code))] // 语句
    safe_poll: Instant, // 字段 safe_poll
    /// Per-album display limit (pages of `PAGE_IMAGES`), grows via "load more".
    album_limits: HashMap<String, usize>, // 字段 album_limits
    /// Active screen-size adaptation screenshot run (from `--shots <dir>`).
    shot: Option<crate::interfaces::ui::shot::Shooter>, // 字段 shot
    /// 是否已按显示器可用范围校正过初始窗口尺寸（只做一次）。
    window_fitted: bool, // 字段 window_fitted
    /// 移动端「壁纸详情」页：点开卡片后用整页展示预览和操作。
    detail_path: Option<PathBuf>,
    /// 手机端当前页是否由底部导航打开；用于切换到全屏页面并显示返回按钮。
    nav_from_mobile: bool,
    /// 由开机自启项启动：恢复上次壁纸后隐藏主窗口，避免抢焦点。
    autostart_launch: bool,
    // ---- v2：智能感知 ----
    /// 三态状态机（在场 / 倒计时 / 锁定 / 陌生人）。
    sense: crate::application::service::sense::SenseEngine,
    /// 摄像头采集线程；没有摄像头时智能感知暂停，不读取键鼠空闲。
    sense_cam: Option<crate::application::service::sense::camera::CameraWorker>,
    /// 当前线程对应的摄像头配置（设备变化时重启）。
    sense_cam_key: String,
    sense_cam_status: String,
    sense_cam_error: Option<String>,
    sense_cam_live: bool,
    /// 最近一帧摄像头画面的到达时间；用于识别「线程未报错但画面已停顿」。
    sense_last_frame_at: Instant,
    sense_cam_retry_at: Instant,
    /// 下一次定时身份验证；解锁期间的多脸巡检由采集线程独立执行。
    sense_next_verify: Instant,
    sense_last_verify: Option<Instant>,
    /// 本轮解锁期间连续失败的定时身份验证次数。
    sense_verify_failures: u32,
    /// 模型下载线程与进度。
    sense_model_rx: Option<(
        FaceModelKind,
        std::sync::mpsc::Receiver<crate::domain::sense::model::DownloadMsg>,
        Arc<std::sync::atomic::AtomicBool>,
    )>,
    sense_model_downloaded: u64,
    sense_model_total: u64,
    sense_model_error: Option<String>,
    sense_model_errors: HashMap<FaceModelKind, String>,
    sense_model_retry_at: HashMap<FaceModelKind, Instant>,
    sense_model_queue: VecDeque<FaceModelKind>,
    sense_runtime_rx: Option<Receiver<Result<String, String>>>,
    /// 运行库下载线程的取消令牌，关闭总开关时置位。
    sense_runtime_cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
    sense_runtime_ready: bool,
    sense_runtime_error: Option<String>,
    sense_runtime_retry_at: Option<Instant>,
    /// 下载模型后自动开始录入的姓名。
    sense_pending_enroll: Option<String>,
    /// 实时预览纹理与最新识别结果。
    sense_preview_tex: Option<TextureHandle>,
    sense_latest: Option<crate::application::service::sense::camera::CamUpdate>,
    /// 本地人脸库（与采集线程共享）。
    sense_gallery: Arc<RwLock<crate::application::service::sense::face::FaceStore>>,
    sense_enroll: Option<SenseEnrollUi>,
    /// 应用级锁屏覆盖层。
    sense_lock_ui: bool,
    sense_lock_apply: bool,
    sense_unlock_apply: bool,
    sense_lock_prev_fullscreen: bool,
    sense_lock_prev_hidden: bool,
    sense_lock_prev_minimized: bool,
    /// 解锁后等一帧再隐藏，确保 Fullscreen(false) 已生效，托盘恢复尺寸不会丢。
    sense_pending_tray_hide: bool,
    /// 解锁后等一帧再最小化，避免全屏切换与最小化同帧互相打架。
    sense_pending_minimize: bool,
    /// 感知事件日志（倒序，最多 40 条）。
    sense_events: Vec<(String, String)>,
    /// 今日统计。
    sense_stats: crate::application::service::sense::DailyStats,
    /// 上一次锁定动作的结果，用于 UI 如实反馈。
    sense_lock_result: Option<String>,
    /// 壁纸是否因离开被虚化。
    sense_blurred: bool,
    /// 虚化前使用的壁纸（用于还原）。
    sense_blur_restore: Option<PathBuf>,
    /// 后台虚化 / 还原任务。
    sense_blur_rx: Option<Receiver<Result<PathBuf, String>>>,
    // ---- v2：华硕硬件 ----
    /// 后台采样线程（Aura / 风扇 / 系统概览）。
    armoury: Option<crate::application::service::hardware::ArmouryWorker>,
    /// 华硕 `ADU.exe` 句柄泄漏守护线程（后台常驻）。
    adu_guard: crate::application::service::hardware::adu_guard::AduGuardWorker,
    /// 灯效下发中的接收端（Aura 提交约 10 秒）。
    aura_apply_rx: Option<Receiver<Result<(), String>>>,
    /// 下发期间又有新改动：完成后自动用最新配置再下发一次。
    aura_apply_pending: bool,
    /// 最近一次下发结果。
    aura_apply_msg: Option<(bool, String)>,
    /// 键盘下发中的接收端。
    keyboard_apply_rx: Option<Receiver<Result<String, String>>>,
    /// 最近一次键盘下发结果。
    keyboard_apply_msg: Option<(bool, String)>,
    /// 键盘恢复出厂命令已发出，成功后把本地键盘配置同步回默认值。
    keyboard_reset_pending: bool,
    /// 鼠标下发中的接收端。
    mouse_apply_rx: Option<Receiver<Result<String, String>>>,
    /// 最近一次鼠标下发结果。
    mouse_apply_msg: Option<(bool, String)>,
    /// 鼠标恢复出厂命令已发出，成功后把本地鼠标配置同步回默认值。
    mouse_reset_pending: bool,
    /// 硬件页是否已激活过后台采样。
    armoury_active: bool,
    // ---- 媒体：音乐 / 视频 ----
    /// 后台扫描结果；`None` 表示还没有发起扫描。
    media_lib: Option<crate::application::service::media::Library>,
    media_scan_rx: Option<Receiver<crate::application::service::media::Library>>,
    /// 已经发起过一次自动扫描（之后即使库为空也不重复扫描）。
    media_scanned: bool,
    /// 正在后台准备 mpv（首次可能需要下载），避免阻塞 egui 主线程。
    media_start_rx: Option<Receiver<Result<crate::application::service::media::Mpv, String>>>,
    /// 等 mpv 就绪后要播放的媒体。
    media_pending: Option<(crate::application::service::media::Kind, u64)>,
    /// 播放器刚就绪时是否直接进入全屏（视频页「全屏播放」且尚未开播）。
    media_start_fullscreen: bool,
    /// 当前音乐 / 视频播放器实例。两者共用一套控制，但只保留最近打开的那个。
    media_mpv: Option<crate::application::service::media::Mpv>,
    /// 播放器实例对应的媒体种类（决定切歌时从哪里取列表）。
    media_kind: crate::application::service::media::Kind,
    /// 当前正在播放的媒体 id / 选中项（跨页保持）。
    media_playing: Option<u64>,
    media_selected: crate::application::service::media::Selection,
    media_error: Option<String>,
    /// 播放器状态快照（每帧从 mpv 拉取，供页面无锁读取）。
    media_state: crate::application::service::media::State,
    // ---- 视频分区：电视直播 ----
    /// 隐藏 WebView2 鉴权宿主 + 原生 mpv / 官方播放器状态机。
    live: crate::application::service::live::LiveController,
    /// 直播页的筛选、搜索与选中频道（不持久化）。
    live_ui: crate::interfaces::ui::pages::live::LiveUiState,
    /// 音乐库：咪咕音乐分类歌曲（只保留免费完整曲目，由本程序 mpv 播放）。
    music_library: crate::application::service::media::musiclib::MusicLibrary,
    /// 音乐库专用播放器：与本地音乐播放器完全隔离。
    library_mpv: Option<crate::application::service::media::Mpv>,
    library_state: crate::application::service::media::State,
    library_start_rx: Option<Receiver<Result<crate::application::service::media::Mpv, String>>>,
    library_pending: Option<(crate::application::service::media::musiclib::Song, String)>,
    /// 音乐库封面图：后台下载 + 解码，UI 线程只消费纹理。
    music_cover_worker: crate::infrastructure::provider::websrc::ThumbWorker,
    music_covers: HashMap<String, Option<TextureHandle>>,
    music_cover_order: Vec<String>,
} // 块结束

impl App {
    // 实现
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 函数 new
        let mut cfg = Config::load(); // 变量 cfg
                                      // 本地人脸库是唯一事实来源；旧配置里的姓名仅同步用于兼容显示。
        let gallery_store = crate::application::service::sense::face::FaceStore::load();
        cfg.sense.authorized_faces =
            gallery_store
                .names()
                .into_iter()
                .fold(Vec::new(), |mut names, name| {
                    if !names.contains(&name) {
                        names.push(name);
                    }
                    names
                });
        let sense_gallery = Arc::new(RwLock::new(gallery_store));
        // Repair stale paths left by older builds, and mirror the persisted
        // switch into the current platform's registration on every launch.
        let autostart_error =
            crate::infrastructure::platform::autostart::reconcile(cfg.autostart).err();
        theme::set_ui_style(&cfg.ui_style);
        theme::set_glass_quality(&cfg.glass_quality);
        theme::set_reduce_motion(cfg.reduce_motion);
        crate::application::service::wallpaper::livewall::set_windows_options(
            cfg.live_backend,
            cfg.live_gpu,
            cfg.live_pause_on_occluded,
        );
        theme::apply(&cc.egui_ctx, cfg.theme == 1); // 调用 apply
        let window_material_active = cfg.window_material
            && crate::infrastructure::platform::window_material::apply(cc, cfg.theme == 1);
        // 让滚动条常驻可见（实心、会占位）：右侧内容「可上下滑动」一目了然，
        // 且不会像浮动滚动条那样遮住最右侧的内容。
        cc.egui_ctx.style_mut(|s| {
            // 调用 style_mut
            s.spacing.scroll = egui::style::ScrollStyle::solid(); // 语句
        }); // 语句
            // 恢复上次「网上壁纸库」的分类 / 关键词 / 收藏筛选。
        let web_dynamic = cfg.web_dynamic; // 变量 web_dynamic
        let web_resolution = cfg.web_resolution;
        let web_cat = cfg.web_category; // 变量 web_cat
        let web_query = cfg.web_query.clone(); // 变量 web_query
        let web_search_active = cfg.web_search_active; // 变量 web_search_active
        let web_only_fav = cfg.web_only_fav; // 变量 web_only_fav
                                             // 后台工作线程：静态壁纸设置 / 视频截帧、动态壁纸首帧海报生成。
        let (wall_tx, wall_rx) = spawn_wall_worker(); // 调用 let
        let (poster_tx, poster_rx) = spawn_poster_worker(); // 调用 let
        let (live_slot, live_rx) = spawn_live_worker(); // 调用 let
                                                        // 安装「问题看门狗」：卡死 / 崩溃 / 功能异常自动上报到 GitHub Issues。
        crate::application::service::report::install(cfg.report_enabled, cfg.report_token.clone()); // 调用 install
                                                                                                    // 把 egui 上下文交给监控线程：它会在空闲 / 隐藏到托盘时主动请求重绘，
                                                                                                    // 避免「界面没在重绘」被误判成卡死。
        crate::application::service::report::bind_ui(cc.egui_ctx.clone()); // 调用 bind_ui
                                                                           // 监听系统休眠 / 唤醒 / 合盖 / 显示器变化：唤醒后主动恢复壁纸，
                                                                           // 并保证动态壁纸不会阻止系统正常息屏 / 休眠。
        crate::infrastructure::platform::power::install(cc.egui_ctx.clone());
        // 清理旧版本 Aura 采样留下的临时文件；只是读目录，不启动 PowerShell。
        crate::application::service::hardware::aura::cleanup_stale_files();
        let adu_guard = crate::application::service::hardware::adu_guard::AduGuardWorker::start(
            cfg.armoury.adu_guard.clone(),
            config_dir().join("adu-guard-history.json"),
        );
        crate::application::service::report::note("应用启动"); // 语句
        #[cfg(windows)] // 语句
        let window_hwnd = {
            // 变量 window_hwnd
            use raw_window_handle::{HasWindowHandle, RawWindowHandle}; // 引入依赖
            cc.window_handle() // 语句
                .ok() // 语句
                .and_then(|h| match h.as_raw() {
                    // 语句
                    RawWindowHandle::Win32(w) => Some(w.hwnd.get()), // 匹配分支
                    _ => None,                                       // 匹配分支
                }) // 语句
                .unwrap_or(0) // 语句
        }; // 块结束
        #[cfg(windows)] // 语句
        crate::application::service::report::set_main_window(window_hwnd); // 让看门狗用系统「无响应」判定
        let initial_face_model = cfg.sense.face_model;
        let mut app = Self { // 变量 app
            applied_theme: cfg.theme, // 字段 applied_theme
            cfg, // 语句
            images: Vec::new(), // 字段 images
            albums: Vec::new(), // 字段 albums
            permission_issues: Vec::new(), // 字段 permission_issues
            current: None, // 字段 current
            last_switch: Instant::now(), // 字段 last_switch
            posters_warmed: false, // 字段 posters_warmed
            previewer: crate::application::service::wallpaper::thumbs::Previewer::new(), // 字段 previewer
            preview_src: None, // 字段 preview_src
            wall_tx, // 字段 wall_tx
            wall_rx, // 字段 wall_rx
            pending_live: None, // 字段 pending_live
            live_video_active: None,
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
            hotkey: crate::infrastructure::platform::hotkey::start(cc.egui_ctx.clone()), // 字段 hotkey
            tray: None, // 字段 tray
            scan_rx: None, // 字段 scan_rx
            scanning: false, // 字段 scanning
            window_hidden: false, // 字段 window_hidden
            window_material_active, // 字段 window_material_active
            background_pulse: Arc::new(BackgroundPulse::new()),
            playlist_sync_at: Instant::now() - Duration::from_secs(60),
            force_quit: false, // 字段 force_quit
            feedback_text: String::new(),
            feedback_note: None,
            quit_prompt: false,
            #[cfg(windows)] // 语句
            window_hwnd, // 语句
            monitors: wallpaper::monitor_count(), // 字段 monitors
            primary_res: wallpaper::primary_resolution(), // 字段 primary_res
            power_recover_at: None,
            power_display_off: false,
            power_lid_closed: false,
            online_rx: None, // 字段 online_rx
            online_loading: false, // 字段 online_loading
            online_img: None, // 字段 online_img
            online_tex: None, // 字段 online_tex
            online_idx: 0, // 字段 online_idx
            online_boot_checked: false, // 字段 online_boot_checked
            last_online_auto: Instant::now(), // 字段 last_online_auto
            web_dynamic, // 字段 web_dynamic
            web_resolution,
            web_items: Vec::new(), // 字段 web_items
            web_page: 1, // 字段 web_page
            web_has_more: false, // 字段 web_has_more
            web_only_fav, // 只看收藏
            web_error: None, // 上次列表加载错误
            web_category: web_cat
                .min(crate::infrastructure::provider::websrc::merged_categories_for(web_dynamic, web_resolution).len().saturating_sub(1)),
            web_query, // 字段 web_query
            web_search_active, // 字段 web_search_active
            web_search_ids: vec![None; crate::infrastructure::provider::websrc::SOURCES.len()], // 字段 web_search_ids
            web_loading: false, // 字段 web_loading
            web_loaded_once: false, // 字段 web_loaded_once
            web_list_rx: None, // 字段 web_list_rx
            web_thumb: crate::infrastructure::provider::websrc::ThumbWorker::new(config_dir().join("webwall")), // 字段 web_thumb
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
            shot: crate::interfaces::ui::shot::Shooter::from_env(), // 字段 shot
            window_fitted: false, // 字段 window_fitted
            detail_path: None,
            nav_from_mobile: false,
            autostart_launch: crate::infrastructure::platform::autostart::started_from_autostart(),
            sense: crate::application::service::sense::SenseEngine::default(),
            sense_cam: None,
            sense_cam_key: String::new(),
            sense_cam_status: String::new(),
            sense_cam_error: None,
            sense_cam_live: false,
            sense_last_frame_at: Instant::now(),
            sense_cam_retry_at: Instant::now(),
            sense_next_verify: Instant::now() + Duration::from_secs(180),
            sense_last_verify: None,
            sense_verify_failures: 0,
            sense_model_rx: None,
            sense_model_downloaded: 0,
            sense_model_total: initial_face_model.size(),
            sense_model_error: None,
            sense_model_errors: HashMap::new(),
            sense_model_retry_at: HashMap::new(),
            sense_model_queue: VecDeque::new(),
            sense_runtime_rx: None,
            sense_runtime_cancel: None,
            sense_runtime_ready: !cfg!(windows),
            sense_runtime_error: None,
            sense_runtime_retry_at: None,
            sense_pending_enroll: None,
            sense_preview_tex: None,
            sense_latest: None,
            sense_gallery,
            sense_enroll: None,
            sense_lock_ui: false,
            sense_lock_apply: false,
            sense_unlock_apply: false,
            sense_lock_prev_fullscreen: false,
            sense_lock_prev_hidden: false,
            sense_lock_prev_minimized: false,
            sense_pending_tray_hide: false,
            sense_pending_minimize: false,
            sense_events: Vec::new(),
            sense_stats: crate::domain::sense::stats::DailyStats::load(),
            sense_lock_result: None,
            sense_blurred: false,
            sense_blur_restore: None,
            sense_blur_rx: None,
            armoury: None,
            adu_guard,
            aura_apply_rx: None,
            aura_apply_pending: false,
            aura_apply_msg: None,
            keyboard_apply_rx: None,
            keyboard_apply_msg: None,
            keyboard_reset_pending: false,
            mouse_apply_rx: None,
            mouse_apply_msg: None,
            mouse_reset_pending: false,
            armoury_active: false,
            media_lib: None,
            media_scan_rx: None,
            media_scanned: false,
            media_start_rx: None,
            media_pending: None,
            media_start_fullscreen: false,
            media_mpv: None,
            media_kind: crate::application::service::media::Kind::Audio,
            media_playing: None,
            media_selected: crate::application::service::media::Selection::default(),
            media_error: None,
            media_state: crate::application::service::media::State::default(),
            live: crate::application::service::live::LiveController::new(),
            live_ui: crate::interfaces::ui::pages::live::LiveUiState::default(),
            music_library: crate::application::service::media::musiclib::MusicLibrary::new(),
            library_mpv: None,
            library_state: crate::application::service::media::State::default(),
            library_start_rx: None,
            library_pending: None,
            music_cover_worker: crate::infrastructure::provider::websrc::ThumbWorker::new(
                config_dir().join("musiclib"),
            ),
            music_covers: HashMap::new(),
            music_cover_order: Vec::new(),
        }; // 块结束
           // Optional deep-link to a tab, e.g. `wallpaper-rs --tab settings`.
        if let Some(pos) = std::env::args().position(|a| a == "--tab") {
            // 条件分支
            if let Some(name) = std::env::args().nth(pos + 1) {
                // 条件分支
                app.tab = match name.to_ascii_lowercase().as_str() {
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
                    "settings" => Tab::Settings,          // 匹配分支
                    "about" => Tab::About,                // 匹配分支
                    _ => Tab::Library,                    // 匹配分支
                }; // 块结束
            } // 块结束
        } // 块结束
        if let Some(sh) = app.shot.as_ref() {
            // 条件分支
            crate::interfaces::ui::shot::ensure_dir(&sh.dir); // 调用 ensure_dir
        } // 块结束
          // Install the system-tray icon (needed to restore the window after the
          // user hides it by clicking "X"). `None` means the platform has no tray;
          // in that case we fall back to the global-hotkey restore path.
        #[cfg(windows)] // 语句
        let tray_hwnd = window_hwnd; // 变量 tray_hwnd
        #[cfg(not(windows))] // 语句
        let tray_hwnd = 0isize; // 变量 tray_hwnd
        app.tray =
            crate::infrastructure::platform::tray::Tray::install(cc.egui_ctx.clone(), tray_hwnd); // 语句
        #[cfg(windows)]
        {
            // The UI thread may stop receiving redraws while the window is
            // minimized. Handle single-instance activation on a dedicated
            // thread so opening the app always restores the running window.
            let c = cc.egui_ctx.clone();
            let hwnd = window_hwnd;
            std::thread::spawn(move || {
                let mut announced = false;
                loop {
                    std::thread::sleep(Duration::from_millis(200));
                    if crate::application::instances::show_request_pending() {
                        unsafe { crate::infrastructure::platform::winhide::show_from_tray(hwnd) };
                        if !announced {
                            crate::application::service::report::note("单实例：原生线程唤回主界面");
                            announced = true;
                        }
                        c.request_repaint();
                    } else {
                        announced = false;
                    }
                }
            });
        }
        // 托盘隐藏时只为真正需要的后台任务叫醒 UI；固定壁纸 + 无感知时线程
        // 阻塞在条件变量上，不产生任何周期性唤醒。
        {
            let c = cc.egui_ctx.clone();
            let pulse = app.background_pulse.clone();
            std::thread::spawn(move || loop {
                pulse.wait();
                c.request_repaint();
                // 保持 1Hz 的后台定时精度；任务结束后下一轮会重新阻塞。
                std::thread::sleep(Duration::from_secs(1));
            });
        } // 块结束
        app.scan(); // 语句
        if app.cfg.sense.enable {
            app.start_sense_camera();
            // 只有确实启用了智能感知（且本地有人脸档案）才准备大模型与 GPU 运行库。
            app.bootstrap_sense_dependencies();
        }
        #[cfg(target_os = "android")]
        if let Err(error) = crate::interfaces::android_jni::request_media_permissions() {
            app.status = format!("请求媒体权限失败：{error}");
        }
        #[cfg(target_os = "android")]
        {
            // BootReceiver posts this fallback in case Android refuses the
            // background Activity launch. If we are now visible, it is stale.
            let _ = crate::interfaces::android_jni::clear_boot_notification();
        }
        // 打开软件时若播放模式已是「轮播」，默认就开始轮播，并**立刻先换一张**，
        // 随后按「间隔」一张一张地换（不必再点「▶ 开始轮播」）。
        if app.cfg.mode == Mode::Slideshow {
            // 条件分支
            app.cfg.running = true; // 语句
            app.advance(&cc.egui_ctx); // 打开瞬间立刻换下一张
        } else if app.autostart_launch {
            // 固定壁纸模式的开机自启：把上次壁纸（包括动态视频）真正恢复，
            // 而不是只把主窗口打开。
            if let Some(path) = app.current_path().filter(|path| path.is_file()) {
                app.apply_path(&cc.egui_ctx, &path);
            }
        } // 块结束
        if let Some(error) = autostart_error {
            app.status = format!("开机自启同步失败：{error}");
        }
        app // 语句
    } // 块结束

    fn scan(&mut self) {
        // 函数 scan
        self.images.clear(); // 语句
        self.albums.clear(); // 语句
        self.permission_issues.clear(); // 语句
        self.thumb.reset(); // 语句
        self.tex_cache.clear(); // 语句
        self.tex_order.clear(); // 语句
        self.preview = None; // 语句
        self.current = None; // 语句
        if let Some(folder) = self.cfg.folder.clone() {
            // 条件分支
            if folder.exists() {
                // 条件分支
                let mut files = Vec::new(); // 变量 files
                let mut denied = Vec::new(); // 变量 denied
                if crate::infrastructure::platform::permissions::probe_dir(&folder) // 条件分支
                    == crate::infrastructure::platform::permissions::PermissionState::Denied
                // 语句
                {
                    // 语句
                    denied.push(folder.clone()); // 语句
                } // 块结束
                collect_images(&folder, self.cfg.recursive, &mut files, &mut denied); // 调用 collect_images
                denied.sort(); // 语句
                denied.dedup(); // 语句
                files.sort(); // 语句
                if self.cfg.wallpaper_only {
                    // 条件分支
                    // 视频（动态壁纸）无法用图片头判断尺寸，直接保留。
                    files.retain(|p| {
                        // 调用 retain
                        crate::application::service::wallpaper::thumbs::is_video_file(p)
                            || crate::application::service::wallpaper::thumbs::is_wallpaper_file(p)
                        // 语句
                    }); // 语句
                } // 块结束
                self.images = files; // 语句
                self.albums =
                    crate::domain::wallpaper::albums::build_albums(&self.images, Some(&folder)); // 语句
                self.permission_issues = denied; // 语句
            } // 块结束
        } // 块结束
        if let Some(lp) = self.cfg.last_path.clone() {
            // 条件分支
            if let Some(pos) = self.images.iter().position(|p| p == &lp) {
                // 条件分支
                self.current = Some(pos); // 语句
            } // 块结束
        } // 块结束
        if self.current.is_none() && !self.images.is_empty() {
            // 条件分支
            self.current = Some(0); // 语句
        } // 块结束
        self.status = if self.images.is_empty() {
            // 语句
            "尚未载入图片，请选择壁纸文件夹".to_string() // 语句
        } else {
            // 语句
            format!("已载入 {} 张图片", self.images.len()) // 语句
        }; // 块结束
        if !self.permission_issues.is_empty() {
            // 条件分支
            self.status = format!(
                // 语句
                "已载入 {} 张图片，但有 {} 个目录无访问权限", // 语句
                self.images.len(),                            // 语句
                self.permission_issues.len()                  // 语句
            ); // 块结束
        } // 块结束
        self.last_switch = Instant::now(); // 语句
    } // 块结束

    fn load_preview(&mut self, _ctx: &egui::Context, path: &Path) {
        // 函数 load_preview
        // 已经是这张（逻辑路径一致）→ 无需重复解码。
        if let Some((p, _)) = &self.preview {
            // 条件分支
            if p == path {
                // 条件分支
                return; // 返回
            } // 块结束
        } // 块结束
          // 解码来源：动态壁纸（视频）没有静态图，改用已缓存的「首帧海报」当预览；
          // 海报还没生成就先在后台排队，本轮先清空，生成完成后自然会被重新请求。
        let src = if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            // 变量 src
            let poster = self.live_poster_path(path); // 变量 poster
            if poster.is_file() {
                // 条件分支
                poster // 语句
            } else {
                // 语句
                self.queue_poster(path); // 语句
                self.preview = None; // 语句
                self.preview_src = None; // 语句
                return; // 返回
            } // 块结束
        } else {
            // 语句
            path.to_path_buf() // 语句
        }; // 块结束
           // 交给后台解码；UI 线程只等结果（在 `update` 里轮询上传纹理）。
        self.preview_src = Some((path.to_path_buf(), src.clone())); // 语句
        self.previewer.request(&src, 1400); // 调用 request
    } // 块结束

    /// The set of images the slideshow cycles through. When the user has curated
    /// a playlist (`cfg.slideshow`, i.e. added / removed specific pictures) use
    /// it; otherwise fall back to every image in the library. Missing files are
    /// skipped so a deleted picture never wedges the rotation.
    fn slide_paths(&self) -> Vec<PathBuf> {
        // 函数 slide_paths
        let base = if self.cfg.slideshow.is_empty() {
            // 变量 base
            self.images.clone() // 语句
        } else {
            // 语句
            self.cfg.slideshow.clone() // 语句
        }; // 块结束
        base.into_iter().filter(|p| p.is_file()).collect() // 语句
    } // 块结束

    /// Whether `path` is part of the slideshow (accounting for the "empty means
    /// all library images" default).
    fn in_playlist(&self, path: &Path) -> bool {
        // 函数 in_playlist
        if self.cfg.slideshow.is_empty() {
            // 条件分支
            self.images.iter().any(|p| p == path) // 语句
        } else {
            // 语句
            self.cfg.slideshow.iter().any(|p| p == path) // 语句
        } // 块结束
    } // 块结束

    /// Add `path` to the slideshow playlist. Adding to an empty (="all") playlist
    /// first materialises the current library so the implicit membership is kept.
    fn add_to_playlist(&mut self, path: &Path) {
        // 函数 add_to_playlist
        if self.cfg.slideshow.is_empty() {
            // 条件分支
            self.cfg.slideshow = self.images.clone(); // 语句
        } // 块结束
        self.cfg.slideshow.retain(|p| p.is_file() || p == path); // 语句
        if !self.cfg.slideshow.iter().any(|p| p == path) {
            // 条件分支
            self.cfg.slideshow.push(path.to_path_buf()); // 语句
        } // 块结束
          // 视频：后台生成首帧海报，供清单 / 卡片缩略图与进入动态壁纸时秒切。
        if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            // 条件分支
            self.queue_poster(path); // 语句
        } // 块结束
        let kind = if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            "动态"
        } else {
            "静态"
        };
        self.status = format!("已加入轮播清单（{kind}壁纸）"); // 语句
    } // 块结束

    /// Remove `path` from the slideshow playlist, materialising the "all" default
    /// first so removing one picture keeps the rest.
    fn remove_from_playlist(&mut self, path: &Path) {
        // 函数 remove_from_playlist
        if self.cfg.slideshow.is_empty() {
            // 条件分支
            self.cfg.slideshow = self.images.clone(); // 语句
        } // 块结束
        self.cfg.slideshow.retain(|p| p != path); // 语句
        let kind = if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            "动态"
        } else {
            "静态"
        };
        self.status = format!("已从轮播清单移除（{kind}壁纸）"); // 语句
    } // 块结束

    /// 保持自定义轮播清单可用：剔除丢失文件，并把当前桌面壁纸补入清单。
    ///
    /// 补入当前桌面壁纸时**必须排除 App 自己生成的海报缓存**：轮播轮到动态壁纸
    /// （视频）时会把它的首帧海报铺成桌面静态壁纸（见 [`Self::apply_live_wallpaper`]），
    /// 于是 [`wallpaper::current_wallpaper`] 会读回这张海报——它是「动态壁纸的静态
    /// 帧」，不是用户的壁纸，一旦被补进清单就会在后续轮播里当作独立一张轮播（bug）。
    /// 同理，之前版本误加进去的海报也要一并清掉。
    fn sync_playlist(&mut self) {
        if self.cfg.slideshow.is_empty() {
            return;
        }
        // 这个函数会 stat 清单里的每个文件并查询系统当前壁纸（注册表级调用），
        // 不适合每一帧都跑。清单本身变化不频繁，半分钟同步一次足够。
        if self.playlist_sync_at.elapsed() < Duration::from_secs(30) {
            return;
        }
        self.playlist_sync_at = Instant::now();
        self.cfg
            .slideshow
            .retain(|p| p.is_file() && !is_generated_poster(p)); // 语句
        if let Some(wp) = wallpaper::current_wallpaper().filter(|p| p.is_file()) {
            if !is_generated_poster(&wp) && !self.cfg.slideshow.iter().any(|p| p == &wp) {
                self.cfg.slideshow.push(wp);
            }
        }
    }

    fn set_current(&mut self, ctx: &egui::Context, i: usize) {
        // 函数 set_current
        if self.images.is_empty() {
            // 条件分支
            return; // 返回
        } // 块结束
        let i = i % self.images.len(); // 变量 i
        let path = self.images[i].clone(); // 变量 path
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    /// Apply a specific picture as the current wallpaper (used by both the
    /// library "set wallpaper" action and the slideshow rotation).
    fn apply_path(&mut self, ctx: &egui::Context, path: &Path) {
        // 函数 apply_path
        self.current = self.images.iter().position(|p| p == path); // 语句
        self.cfg.last_path = Some(path.to_path_buf()); // 语句
        self.load_preview(ctx, path); // 语句
        crate::application::service::report::app_state(
            match self.cfg.mode {
                Mode::Slideshow => "slideshow",
                _ => "fixed",
            },
            self.cfg.running,
            self.slide_paths().len(),
            path,
        );
        let name = path // 变量 name
            .file_name() // 语句
            .map(|s| s.to_string_lossy().to_string()) // 语句
            .unwrap_or_default(); // 语句
        if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            // 条件分支
            // 视频 -> Android 走 WallpaperManager 动态壁纸通道；桌面走 mpv 宿主。
            #[cfg(target_os = "android")]
            {
                crate::application::service::report::set_scene("切换 → 动态壁纸（Android）");
                self.status = format!("正在设置动态壁纸：{name}");
                let _ = self.wall_tx.send(WallJob::SetDynamic(path.to_path_buf()));
            }
            #[cfg(not(target_os = "android"))]
            {
                crate::application::service::report::set_scene("切换 → 动态壁纸（视频）"); // 记录场景，供卡死定位
                self.with_mpv_or_download(AfterMpv::LiveWallpaper(path.to_path_buf()));
            }
        // 语句
        } else {
            // 语句
            // 静态壁纸设置放到后台（SPI 广播可能阻塞 UI 数秒）。从视频切回静态图时，
            // 要等新壁纸真的铺好（后台完成回调）再停掉动态壁纸宿主——露出桌面时就已经
            // 是新壁纸，不会「闪过」上一张固定壁纸。
            crate::application::service::report::set_scene("切换 → 静态壁纸"); // 语句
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
    fn submit_set_static(&mut self, path: &Path) {
        // 函数 submit_set_static
        crate::application::service::report::note(&format!("设置静态壁纸：{}", path.display())); // 语句
        let _ = self // 变量 _
            .wall_tx // 语句
            .send(WallJob::SetStatic(path.to_path_buf(), self.cfg.fit)); // 语句
    } // 块结束

    /// 排队后台生成动态壁纸的首帧海报（去重；非支持平台直接跳过）。
    fn queue_poster(&mut self, video: &Path) {
        // 函数 queue_poster
        // 需要 mpv 才能截帧；未就绪时跳过（不为此触发下载），下次有 mpv 时再排队。
        if !crate::application::service::wallpaper::livewall::supported()
            || !crate::application::service::wallpaper::livewall::mpv_available()
        {
            // 条件分支
            return; // 返回
        } // 块结束
        let out = self.live_poster_path(video); // 变量 out
        if out.is_file() || !self.posters_pending.insert(out.clone()) {
            // 条件分支
            return; // 返回
        } // 块结束
        let _ = self.poster_tx.send((video.to_path_buf(), out)); // 变量 _
    } // 块结束

    /// 卡片/清单的纹理来源：普通图片用自身；动态壁纸优先用已缓存首帧海报，
    /// 没有海报时返回 `None`（调用方显示 ▶ 占位符）。
    fn thumb_source(&self, path: &Path) -> Option<PathBuf> {
        // 函数 thumb_source
        if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            // 条件分支
            self.live_poster(path) // 语句
        } else {
            // 语句
            Some(path.to_path_buf()) // 语句
        } // 块结束
    } // 块结束

    /// Android：轮播 / 随机切换要先跳过动态壁纸视频。
    ///
    /// 系统要求动态壁纸必须在预览页由用户手动确认，不能静默切换；轮播直接
    /// 轮换到视频、每次都弹系统预览会不断打断使用。因此轮换时只从静态壁纸里
    /// 挑选；整份清单都是视频时保持当前壁纸不动并提示（可在详情页手动设置）。
    #[cfg(target_os = "android")]
    fn rotation_list(&self, list: Vec<PathBuf>) -> Vec<PathBuf> {
        let statics: Vec<PathBuf> = list
            .iter()
            .filter(|p| !crate::application::service::wallpaper::thumbs::is_video_file(p))
            .cloned()
            .collect();
        if statics.is_empty() {
            list
        } else {
            statics
        }
    }

    /// Android：轮换目标落到了动态壁纸（整份清单都是视频）时保持当前壁纸不动。
    #[cfg(target_os = "android")]
    fn skip_live_video(&mut self, path: &Path) -> bool {
        if crate::application::service::wallpaper::thumbs::is_video_file(path) {
            self.status = "已跳过动态壁纸（Android 需在详情页手动设置并通过系统确认）".to_string();
            true
        } else {
            false
        }
    }

    fn advance(&mut self, ctx: &egui::Context) {
        // 函数 advance
        let list = self.slide_paths(); // 变量 list
        #[cfg(target_os = "android")]
        let list = self.rotation_list(list); // Android 轮换跳过动态壁纸视频
        if list.is_empty() {
            // 条件分支
            return; // 返回
        } // 块结束
        let cur = self.current_path(); // 变量 cur
        let next = if self.cfg.shuffle {
            // 变量 next
            let mut k = random_index(list.len()); // 变量 k
            if list.len() > 1 && list.get(k) == cur.as_ref() {
                k = (k + 1) % list.len(); // 避免随机到当前项
            } // 块结束
            k // 语句
        } else {
            // 语句
            match cur.and_then(|p| list.iter().position(|x| *x == p)) {
                // 分支匹配
                Some(c) => (c + 1) % list.len(), // 匹配分支
                None => 0,                       // 匹配分支
            } // 块结束
        }; // 块结束
        let path = list[next].clone(); // 变量 path
        #[cfg(target_os = "android")]
        if self.skip_live_video(&path) {
            return;
        } // Android 清单均为动态壁纸时保持不动
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    fn step_back(&mut self, ctx: &egui::Context) {
        // 函数 step_back
        let list = self.slide_paths(); // 变量 list
        #[cfg(target_os = "android")]
        let list = self.rotation_list(list); // Android 轮换跳过动态壁纸视频
        if list.is_empty() {
            // 条件分支
            return; // 返回
        } // 块结束
        let cur = self.current_path(); // 变量 cur
        let prev = match cur.and_then(|p| list.iter().position(|x| *x == p)) {
            // 变量 prev
            Some(c) => (c + list.len() - 1) % list.len(), // 匹配分支
            None => 0,                                    // 匹配分支
        }; // 块结束
        let path = list[prev].clone(); // 变量 path
        #[cfg(target_os = "android")]
        if self.skip_live_video(&path) {
            return;
        } // Android 清单均为动态壁纸时保持不动
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    fn random_pick(&mut self, ctx: &egui::Context) {
        // 函数 random_pick
        let list = self.slide_paths(); // 变量 list
        #[cfg(target_os = "android")]
        let list = self.rotation_list(list); // Android 轮换跳过动态壁纸视频
        if list.is_empty() {
            // 条件分支
            return; // 返回
        } // 块结束
        let cur = self.current_path(); // 变量 cur
        let mut k = random_index(list.len()); // 变量 k
        if list.len() > 1 && list.get(k) == cur.as_ref() {
            k = (k + 1) % list.len(); // 避免随机到当前项
        } // 块结束
        let path = list[k].clone(); // 变量 path
        #[cfg(target_os = "android")]
        if self.skip_live_video(&path) {
            return;
        } // Android 清单均为动态壁纸时保持不动
        self.apply_path(ctx, &path); // 语句
    } // 块结束

    fn current_path(&self) -> Option<PathBuf> {
        // 函数 current_path
        let mut path = self
            .current // 语句
            .and_then(|i| self.images.get(i)) // 语句
            .cloned() // 语句
            .or_else(|| self.cfg.last_path.clone()); // 语句
        if path.as_ref().map(|p| !p.is_file()).unwrap_or(true) {
            path = wallpaper::current_wallpaper().filter(|p| p.is_file());
        }
        path
    } // 块结束

    /// Cheap count of the pictures the slideshow will cycle (avoids cloning the
    /// whole list every frame; file existence is checked when actually rotating).
    fn slide_count(&self) -> usize {
        // 函数 slide_count
        if self.cfg.slideshow.is_empty() {
            // 条件分支
            self.images.len() // 语句
        } else {
            // 语句
            self.cfg.slideshow.len() // 语句
        } // 块结束
    } // 块结束

    fn apply(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
        // 函数 apply
        for a in actions {
            // 循环
            match a {
                // 分支匹配
                Action::SetPath(p) => {
                    // 匹配分支
                    if let Some(i) = self.images.iter().position(|x| x == &p) {
                        // 条件分支
                        self.set_current(ctx, i); // 语句
                    } // 块结束
                } // 块结束
                Action::OpenDetail(p) => {
                    self.detail_path = Some(p);
                    if let Some(path) = self.detail_path.clone() {
                        self.load_preview(ctx, &path);
                    }
                }
                Action::Next => self.advance(ctx),   // 匹配分支
                Action::Prev => self.step_back(ctx), // 匹配分支
                Action::Random => self.random_pick(ctx), // 匹配分支
                Action::Rescan => self.scan(),       // 匹配分支
                Action::PickFolder => {
                    // 匹配分支
                    #[cfg(not(target_os = "android"))] // 语句
                    {
                        // 语句
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            // 条件分支
                            self.cfg.folder = Some(dir); // 语句
                            self.scan(); // 语句
                        } // 块结束
                    } // 块结束
                    #[cfg(target_os = "android")] // 语句
                    {
                        // 语句
                        self.status = "移动端请在系统中选择图片文件夹".to_string();
                        // 语句
                    } // 块结束
                } // 块结束
                Action::OpenFolder => {
                    // 匹配分支
                    if let Some(f) = &self.cfg.folder {
                        // 条件分支
                        open_path(f); // 调用 open_path
                    } // 块结束
                } // 块结束
                Action::OpenConfig => {
                    // 匹配分支
                    let _ = std::fs::create_dir_all(config_dir()); // 变量 _
                    open_path(&config_dir()); // 调用 open_path
                } // 块结束
                Action::Save => {
                    // 匹配分支
                    self.cfg.save(); // 语句
                    self.status = "配置已保存".to_string(); // 语句
                } // 块结束
                Action::ScanAllDisks => self.start_full_scan(), // 匹配分支
                Action::HideToTray => self.hide_to_tray(ctx), // 匹配分支
                Action::ToggleSidebar => {
                    // 匹配分支
                    self.cfg.sidebar_hidden = !self.cfg.sidebar_hidden; // 语句
                } // 块结束
                Action::ToggleTheme => {
                    // 匹配分支
                    self.cfg.theme = if self.cfg.theme == 1 { 0 } else { 1 }; // 语句
                } // 块结束
                Action::Media(a) => self.run_media_action(ctx, a),
                Action::Live(a) => self.run_live_action(a),
                Action::ToggleMode => {
                    if self.cfg.mode == Mode::Slideshow {
                        self.cfg.mode = Mode::Fixed;
                        self.cfg.running = false;
                    } else {
                        self.cfg.mode = Mode::Slideshow;
                        self.cfg.running = true;
                        self.last_switch = Instant::now();
                    }
                }
                Action::ExpandAllAlbums => self.cfg.collapsed_folders.clear(), // 匹配分支
                Action::CollapseAllAlbums => {
                    // 匹配分支
                    self.cfg.collapsed_folders = // 语句
                        self.albums.iter().map(|a| a.key.clone()).collect(); // 语句
                } // 块结束
                Action::RetryPermissions => {
                    // 匹配分支
                    self.scan(); // 语句
                    if self.permission_issues.is_empty() {
                        // 条件分支
                        self.status = "权限已获取，图库已重新载入".to_string(); // 语句
                    } // 块结束
                } // 块结束
                Action::OpenPermissionPage => {
                    // 匹配分支
                    // Reveal the denied folder itself: Explorer shows its
                    // "get access to this folder" confirmation dialog, which is
                    // the OS-native way to let the operator grant permission.
                    // On macOS this instead opens the Full Disk Access page.
                    let target = self.permission_issues.first().cloned(); // 变量 target
                    crate::infrastructure::platform::permissions::open_authorization(
                        target.as_deref(),
                    ); // 调用 open_authorization
                } // 块结束
                Action::RequestCameraPermission => {
                    if crate::infrastructure::platform::permissions::open_camera_privacy() {
                        self.status =
                            "已打开系统摄像头隐私设置；授权后回到本页即可重试".to_string();
                    } else {
                        self.status =
                            "当前系统没有可自动打开的摄像头授权页，请到系统隐私设置中授权"
                                .to_string();
                    }
                }
                Action::DownloadSenseDependencies => {
                    self.request_all_sense_dependencies();
                }
                Action::SetSenseEnabled(on) => {
                    self.set_sense_enabled(ctx, on);
                }
                Action::SetFaceModel(kind) => {
                    self.switch_sense_model(kind);
                }
                Action::RestartElevated => {
                    match crate::infrastructure::platform::elevate::relaunch_elevated() {
                        Ok(true) => {
                            self.exit_for_elevated_restart();
                        }
                        Ok(false) => {
                            self.status = "当前已经是管理员权限".to_string();
                        }
                        Err(error) => self.status = error,
                    }
                }
                Action::DismissPermissions => self.permission_issues.clear(), // 匹配分支
                Action::Quit => {
                    // 匹配分支
                    // Explicit quit always truly ends the process, even if
                    // hide-to-tray is on or the window is currently hidden.
                    self.hard_exit(); // 语句
                } // 块结束
                Action::ReapplyCurrent => {
                    // 匹配分支
                    if let Some(i) = self.current {
                        // 条件分支
                        // Re-apply the current wallpaper so a display-mode change
                        // takes effect immediately, without waiting for the next switch.
                        self.set_current(ctx, i); // 语句
                    } // 块结束
                } // 块结束
                Action::LockVideo(p) => self.with_mpv_or_download(AfterMpv::LockVideo(p)), // 匹配分支
            } // 块结束
        } // 块结束
    } // 块结束

    fn start_full_scan(&mut self) {
        // 函数 start_full_scan
        if self.scanning {
            // 条件分支
            return; // 返回
        } // 块结束
        self.scanning = true; // 语句
        self.scan_rx = Some(crate::application::service::wallpaper::diskscan::start(
            self.cfg.wallpaper_only,
        )); // 语句
        self.status = if self.cfg.wallpaper_only {
            // 语句
            "正在全盘扫描壁纸（仅载入 ≥1280×720 横屏）…".to_string() // 语句
        } else {
            // 语句
            "正在全盘扫描图片…（后台进行，完成后自动载入）".to_string() // 语句
        }; // 块结束
    } // 块结束

    /// 处理系统电源 / 显示事件。监听线程只负责把事件放进队列并唤醒 UI，
    /// 这里统一做状态机处理，避免跨线程操作壁纸与 mpv。
    fn handle_power_events(&mut self, ctx: &egui::Context) {
        while let Some(event) = crate::infrastructure::platform::power::try_recv() {
            match event {
                crate::infrastructure::platform::power::PowerEvent::Suspend => {
                    self.on_system_suspend()
                }
                crate::infrastructure::platform::power::PowerEvent::Resume => {
                    self.on_system_resume()
                }
                crate::infrastructure::platform::power::PowerEvent::DisplayChanged => {
                    self.schedule_power_recovery(Duration::from_millis(900));
                }
                crate::infrastructure::platform::power::PowerEvent::DisplayOn(false) => {
                    self.power_display_off = true;
                }
                crate::infrastructure::platform::power::PowerEvent::DisplayOn(true) => {
                    // 只有「真的关过屏」才恢复：普通窗口重绘 / 屏保退出不重启动态壁纸。
                    if self.power_display_off {
                        self.power_display_off = false;
                        self.schedule_power_recovery(Duration::from_millis(600));
                    }
                }
                crate::infrastructure::platform::power::PowerEvent::LidClosed(true) => {
                    self.power_lid_closed = true;
                }
                crate::infrastructure::platform::power::PowerEvent::LidClosed(false) => {
                    // 有些机型合盖只发盖板事件、不发显示器电源事件；开盖统一按屏幕恢复处理。
                    if self.power_lid_closed {
                        self.power_lid_closed = false;
                        self.power_display_off = false;
                        self.schedule_power_recovery(Duration::from_millis(600));
                    }
                }
            }
        }

        let Some(deadline) = self.power_recover_at else {
            return;
        };
        let now = Instant::now();
        if now >= deadline {
            self.power_recover_at = None;
            self.recover_after_power_event(ctx);
        } else {
            ctx.request_repaint_after((deadline - now).min(Duration::from_millis(500)));
        }
    }

    fn schedule_power_recovery(&mut self, delay: Duration) {
        self.power_recover_at = Some(Instant::now() + delay);
        crate::application::service::report::note("电源/显示变化：已安排壁纸恢复");
    }

    fn on_system_suspend(&mut self) {
        // 休眠期间 UI 线程不会打心跳，别把睡眠时长算成「未响应」。
        crate::application::service::report::reset_heartbeat();
        crate::application::service::report::note("系统即将休眠：暂停媒体并结束直播");
        // 音乐 / 视频暂停而不是继续播放：唤醒后音频设备可能已失效，避免卡顿或突然外放。
        if let Some(mpv) = self.media_mpv.as_mut() {
            if mpv.state.active && !mpv.state.paused {
                let _ = mpv.set_paused(true);
            }
        }
        if let Some(mpv) = self.library_mpv.as_mut() {
            if mpv.state.active && !mpv.state.paused {
                let _ = mpv.set_paused(true);
            }
        }
        // 直播依赖持续网络与解码，休眠后流已过期；主动收尾，唤醒后由用户重开。
        if self.live.snapshot().active() {
            self.live.stop();
        }
    }

    fn on_system_resume(&mut self) {
        // 唤醒后从当前时刻重新计算心跳，避免睡眠 / 挂起被误报为卡死。
        crate::application::service::report::reset_heartbeat();
        crate::application::service::report::note("系统从休眠/挂起恢复：准备恢复壁纸");
        // 休眠期间轮播计时可能跨过整个睡眠时长；先重置，避免刚唤醒就换图。
        self.last_switch = Instant::now();
        self.window_fitted = false;
        self.power_display_off = false;
        self.power_lid_closed = false;
        if self.cfg.sense.enable {
            // 刚唤醒先做一次身份验证，不必等满一个定时周期。
            self.sense_next_verify = Instant::now() + Duration::from_secs(2);
        }
        // 等 DWM / Explorer / 显卡驱动恢复稳定后再重建宿主，太早容易建到无效窗口。
        self.schedule_power_recovery(Duration::from_millis(1200));
    }

    /// 休眠 / 唤醒 / 合盖 / 分辨率变化后的统一恢复：刷新显示器信息并重新应用
    /// 当前壁纸。动态壁纸会因此重建桌面宿主与 mpv，解决唤醒后黑屏 / 卡帧。
    fn recover_after_power_event(&mut self, ctx: &egui::Context) {
        self.monitors = wallpaper::monitor_count();
        self.primary_res = wallpaper::primary_resolution();
        crate::application::service::report::note("恢复壁纸：重新应用当前壁纸");
        if let Some(video) = self.live_video_active.clone().filter(|path| path.is_file()) {
            // 动态壁纸在运行：重建桌面宿主与 mpv（唤醒后旧 GPU 上下文可能已失效）。
            self.apply_path(ctx, &video);
        } else if let Some(path) = self.current_path().filter(|path| path.is_file()) {
            if crate::application::service::wallpaper::thumbs::is_video_file(&path) {
                // 用户已手动停止动态壁纸：只把它的首帧海报重新铺成静态壁纸，
                // 不要把视频重新拉起来。
                if let Some(poster) = self.live_poster(&path) {
                    self.submit_set_static(&poster);
                }
            } else {
                self.apply_path(ctx, &path);
            }
        }
        ctx.request_repaint();
    }

    /// 窗口隐藏后，是否还有必须由 UI 线程继续推进的后台任务。
    ///
    /// 固定壁纸、无轮播、无下载、无感知是空闲场景：此时不请求重绘，让整个
    /// 事件循环真正休眠。注意这里宁可多算几项，也不能漏掉会在后台自动应用
    /// 壁纸 / 媒体播放的流程。
    fn background_pulse_needed(&self) -> bool {
        if self.cfg.mode == Mode::Slideshow && self.cfg.running && self.slide_count() > 0 {
            return true;
        }
        if self.power_recover_at.is_some() {
            return true;
        }
        if self.scanning
            || self.scan_rx.is_some()
            || self.online_loading
            || self.online_rx.is_some()
            || self.web_loading
            || self.web_list_rx.is_some()
            || self.web_full_rx.is_some()
            || !self.web_video_jobs.is_empty()
            || self.mpv_dl_busy
            || self.mpv_dl_rx.is_some()
            || self.mpv_after.is_some()
            || self.lock_elev_rx.is_some()
        {
            return true;
        }
        if self.pending_live.is_some()
            || self.stop_live_after_set.is_some()
            || !self.posters_pending.is_empty()
            || self.media_start_rx.is_some()
            || self.media_mpv.is_some()
            || self.library_start_rx.is_some()
            || self.library_mpv.is_some()
            || self.music_library.loading_categories
            || self.music_library.loading_songs
            || self.live.snapshot().active()
            || self.aura_apply_rx.is_some()
            || self.keyboard_apply_rx.is_some()
            || self.mouse_apply_rx.is_some()
        {
            return true;
        }
        // 智能感知需要持续读取摄像头事件并执行锁屏 / 解锁动作。
        self.cfg.sense.enable
            || self.sense_enroll.is_some()
            || self.sense_blur_rx.is_some()
            || self.sense_model_rx.is_some()
            || self.sense_runtime_rx.is_some()
    }

    /// 当前窗口是否被最小化。Windows 直接询问系统，避免 egui 状态滞后。
    fn window_minimized(&self, ctx: &egui::Context) -> bool {
        #[cfg(windows)]
        {
            let _ = ctx;
            unsafe { crate::infrastructure::platform::winhide::is_minimized(self.window_hwnd) }
        }
        #[cfg(not(windows))]
        {
            ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        }
    }

    /// 同步「隐藏后是否需要唤醒」的闸门，并告诉看门狗：完全空闲的隐藏窗口
    /// 不再打心跳，避免把正常的休眠误报成卡死。
    fn sync_background_mode(&mut self, ctx: &egui::Context) {
        let minimized = self.window_minimized(ctx);
        crate::application::service::report::set_ui_visible(!self.window_hidden && !minimized);
        if !self.window_hidden && !minimized {
            self.background_pulse.set(false);
            crate::application::service::report::set_ui_idle(false);
            return;
        }
        // 托盘隐藏或最小化后硬件页不可见：立即释放采样线程，避免继续每秒读
        // 注册表 / 调 Aura COM，结果也没人消费。
        if self.armoury.take().is_some() {
            self.armoury_active = false;
        }
        let pulse = self.background_pulse_needed();
        self.background_pulse.set(pulse);
        crate::application::service::report::set_ui_idle(!pulse);
    }

    /// Hide the main window into the system tray while keeping the app running
    /// (slideshow / daily wallpaper continue in the background).
    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        // 函数 hide_to_tray
        self.quit_prompt = false;
        // On Windows we keep the HWND on-screen but fully transparent and
        // click-through (and out of the taskbar). Keeping it on-screen preserves
        // the egui event loop, so the tray menu / hotkey / timers keep working.
        #[cfg(windows)] // 语句
        {
            // 语句
            unsafe { crate::infrastructure::platform::winhide::hide_to_tray(self.window_hwnd) };
            // 语句
        } // 块结束
        #[cfg(not(windows))] // 语句
        {
            // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false)); // 语句
        } // 块结束
        let _ = ctx; // 变量 _
        self.window_hidden = true; // 语句
        self.sync_background_mode(ctx);
        self.status = "已隐藏到系统托盘，点击托盘图标可唤回".to_string(); // 语句
    } // 块结束

    /// Restore and focus the main window (from the tray icon or global hotkey).
    fn show_window(&mut self, ctx: &egui::Context) {
        // 函数 show_window
        #[cfg(windows)] // 语句
        {
            // 语句
            unsafe { crate::infrastructure::platform::winhide::show_from_tray(self.window_hwnd) };
            // 语句
        } // 块结束
        #[cfg(not(windows))] // 语句
        {
            // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true)); // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false)); // 语句
                                                                            // Centre roughly on the current monitor (macOS / Linux).
            let info = ctx.input(|i| {
                // 变量 info
                let vp = i.viewport(); // 变量 vp
                (vp.monitor_size, vp.outer_rect.map(|r| r.size())) // 语句
            }); // 语句
            if let (Some(mon), Some(size)) = info {
                // 条件分支
                let pos = egui::pos2(
                    // 变量 pos
                    ((mon.x - size.x).max(0.0)) * 0.5, // 语句
                    ((mon.y - size.y).max(0.0)) * 0.5, // 语句
                ); // 块结束
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                // 语句
            } // 块结束
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus); // 语句
        } // 块结束
        let _ = ctx; // 变量 _
        self.window_hidden = false; // 语句
        self.sync_background_mode(ctx);
        // Keep the status line consistent (otherwise it can keep showing
        // "已隐藏到系统托盘…" after the window is back).
        self.status = "已唤回窗口".to_string(); // 语句
    } // 块结束

    /// 智能感知运行中关闭窗口时的退出确认。
    ///
    /// 给用户一个明确的「彻底退出」入口：选它就会停摄像头、停动态壁纸、
    /// 结束所有 wallpaper-rs 实例并退出；选「隐藏到托盘」才继续后台感知。
    fn draw_quit_prompt(&mut self, ctx: &egui::Context) {
        if !self.quit_prompt {
            return;
        }
        let mut choice: Option<u8> = None;
        egui::Window::new("退出 wallpaper-rs？")
            .id(egui::Id::new("quit_prompt"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_max_width(430.0);
                ui.add_space(4.0);
                ui.label(
                    RichText::new("智能感知正在使用摄像头。")
                        .size(13.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.label(
                    RichText::new(
                        "选择「退出程序」会停止智能感知、还原虚化壁纸并结束本机所有 wallpaper-rs 实例；\
                         选择「隐藏到托盘」则继续在后台轮播和感知。",
                    )
                    .size(11.5)
                    .color(theme::subtext()),
                );
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, "退出程序").clicked() {
                        choice = Some(0);
                    }
                    if ghost_button(ui, "隐藏到托盘").clicked() {
                        choice = Some(1);
                    }
                    if ghost_button(ui, "取消").clicked() {
                        choice = Some(2);
                    }
                });
            });
        if choice.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            choice = Some(2);
        }
        match choice {
            Some(0) => self.hard_exit(),
            Some(1) => {
                self.quit_prompt = false;
                self.hide_to_tray(ctx);
            }
            Some(2) => self.quit_prompt = false,
            _ => {}
        }
    }

    /// Really terminate the background process (used by the tray "Quit" item and
    /// the in-app Quit button). Saves config and removes the tray icon first so
    /// no stale notification-area icon is left behind, then exits the process.
    fn hard_exit(&mut self) -> ! {
        // 函数 hard_exit
        self.force_quit = true; // 语句
                                // 先显式停掉智能感知：CameraWorker 的 Drop 会发 Stop 并最多等待
                                // 1.5 秒，确保摄像头设备被释放后再结束进程（process::exit 不跑析构）。
        self.quit_prompt = false;
        self.shutdown_sense();
        self.cfg.save(); // 语句
                         // 停掉动态壁纸宿主：结束 mpv 子进程并销毁桌面层窗口，避免残留。
        let _ = crate::application::service::wallpaper::livewall::stop(); // 变量 _
        self.adu_guard.stop();
        self.media_mpv = None;
        self.library_mpv = None;
        // Dropping the tray icon sends Shell_NotifyIcon(NIM_DELETE).
        self.tray = None; // 语句
                          // "退出" means the whole app: take down every other wallpaper-rs copy
                          // (autostart + manual start, double-clicked exe, stale instances, ...)
                          // so no background slideshow is left running.
        crate::application::instances::terminate_other_instances(); // 调用 terminate_other_instances
        std::process::exit(0) // 调用 exit
    } // 块结束

    /// 提权重启时只收掉本进程持有的桌面 / 播放器资源；不能调用
    /// `terminate_other_instances()`，否则会把刚拉起的提权副本一起关掉。
    fn exit_for_elevated_restart(&mut self) -> ! {
        self.force_quit = true;
        self.quit_prompt = false;
        self.shutdown_sense();
        self.adu_guard.stop();
        self.cfg.save();
        let _ = crate::application::service::wallpaper::livewall::stop();
        self.live.stop();
        self.media_mpv = None;
        self.library_mpv = None;
        self.tray = None;
        std::process::exit(0)
    }

    /// Handle an incoming screenshot result and advance the shot plan. Returns
    /// `true` when the whole run is finished (the app then closes).
    fn shot_pre(&mut self, ctx: &egui::Context) -> bool {
        // 函数 shot_pre
        if self.shot.is_none() {
            // 条件分支
            return false; // 返回
        } // 块结束
          // Consume a screenshot from the previous frame's request.
        let img = if self.shot.as_ref().map(|s| s.pending).unwrap_or(false) {
            // 变量 img
            crate::interfaces::ui::shot::take_screenshot(ctx) // 调用 take_screenshot
        } else {
            // 语句
            None // 语句
        }; // 块结束
        if let Some(img) = img {
            // 条件分支
            if let Some(sh) = self.shot.as_mut() {
                // 条件分支
                sh.store(&img); // 语句
            } // 块结束
        } // 块结束
          // Finished?
        let finished = self.shot.as_ref().map(|s| s.finished()).unwrap_or(false); // 变量 finished
        if finished {
            // 条件分支
            let (n, dir) = self // 调用 let
                .shot // 语句
                .as_ref() // 语句
                .map(|s| (s.saved.len(), s.dir.display().to_string())) // 语句
                .unwrap_or((0, String::new())); // 语句
            if let Some(sh) = self.shot.as_ref() {
                // 条件分支
                sh.write_manifest(); // 语句
            } // 块结束
            self.status = format!("适配截图完成：{n} 张，已保存到 {dir}"); // 语句
            self.force_quit = true; // 语句
            self.cfg.save(); // 语句
            ctx.send_viewport_cmd(egui::ViewportCommand::Close); // 语句
            return true; // 返回
        } // 块结束
          // Apply the current item's tab and (once) its window size.
        let info = self.shot.as_ref().and_then(|s| {
            // 变量 info
            s.current()
                .map(|it| (it.tab, it.w, it.h, s.settle, s.pending)) // 语句
        }); // 语句
        if let Some((tab, w, h, settle, pending)) = info {
            // 条件分支
            self.tab = tab_from_index(tab); // 语句
                                            // 窄屏截取分区设置页时，模拟「从底部一级菜单进入该分区」的路径，
                                            // 让真实二级页签出现在画面里，而不是只证明页面本身能画出来。
            self.nav_from_mobile = self.tab.is_section_settings() && w < COMPACT_BREAK;
            if settle == 0 && !pending {
                // 条件分支
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                // 语句
            } // 块结束
              // In screenshot mode, open a preview on the web tab so the captured
              // frame shows the "preview + list together" layout we are verifying.
            if self.tab == Tab::Web4k && self.web_preview_id.is_none() {
                // 条件分支
                if let Some(first) = self.web_items.first().map(|i| i.uid()) {
                    // 条件分支
                    self.web_open_preview(ctx, first); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        false // 语句
    } // 块结束

    /// Advance the settle timer and request the screenshot once the window has
    /// had time to resize and render.
    fn shot_post(&mut self, ctx: &egui::Context) {
        // 函数 shot_post
        let Some(sh) = self.shot.as_mut() else {
            // 变量 Some
            return; // 返回
        }; // 块结束
        if sh.pending || sh.finished() {
            // 条件分支
            return; // 返回
        } // 块结束
        sh.settle += 1; // 语句
        ctx.request_repaint(); // 截图模式不等事件，持续推进 settle 计数
        if sh.settle >= crate::interfaces::ui::shot::settle_frames() {
            // 条件分支
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot); // 语句
            sh.pending = true; // 语句
        } // 块结束
    } // 块结束

    /// Keep the thumbnail texture cache bounded so scanning thousands of images
    /// cannot exhaust VRAM/RAM. Evicted paths are forgotten by the thumbnailer
    /// so they are re-decoded if they scroll back into view.
    fn enforce_tex_cap(&mut self) {
        // 函数 enforce_tex_cap
        let plan = evict_plan(&self.tex_order, TEX_CAP); // 变量 plan
        if plan.is_empty() {
            // 条件分支
            return; // 返回
        } // 块结束
        for k in &plan {
            // 循环
            self.tex_cache.remove(k); // 语句
            self.thumb.forget(k); // 语句
        } // 块结束
        self.tex_order.retain(|k| self.tex_cache.contains_key(k)); // 语句
    } // 块结束

    // ---- Online daily wallpaper (Bing) ------------------------------------
    fn start_online_fetch(&mut self, idx: u32) {
        // 函数 start_online_fetch
        if self.online_loading {
            // 条件分支
            return; // 返回
        } // 块结束
        self.online_loading = true; // 语句
        self.online_idx = idx; // 语句
        self.status = format!("正在获取在线壁纸（第 {} 张）…", idx + 1); // 语句
        let (tx, rx) = std::sync::mpsc::channel(); // 调用 let
        self.online_rx = Some(rx); // 语句
        let cache = config_dir().join("online"); // 变量 cache
        std::thread::spawn(move || {
            // 调用 spawn
            let r = crate::infrastructure::provider::online::fetch(idx, &cache); // 变量 r
            let _ = tx.send(r); // 变量 _
        }); // 语句
    } // 块结束

    fn apply_online_wallpaper(&mut self) {
        // 函数 apply_online_wallpaper
        let (path, title) = match &self.online_img {
            // 调用 let
            Some(img) => (img.path.clone(), img.title.clone()), // 匹配分支
            None => {
                // 匹配分支
                self.status = "请先获取在线壁纸".to_string(); // 语句
                return; // 返回
            } // 块结束
        }; // 块结束
        self.submit_set_static(&path); // 后台设置，避免 SPI 广播阻塞 UI
        self.status = format!("正在设置静态壁纸：{title}"); // 语句
    } // 块结束

    fn set_lock_from_current(&mut self) {
        // 函数 set_lock_from_current
        let Some(path) = self.current_path() else {
            // 变量 Some
            self.status = "请先选择一张壁纸".to_string(); // 语句
            return; // 返回
        }; // 块结束
           // 当前是动态壁纸视频时，先截取一帧再设置（锁屏只支持静态图片）。
        if crate::application::service::wallpaper::thumbs::is_video_file(&path) {
            // 条件分支
            self.with_mpv_or_download(AfterMpv::LockVideo(path)); // 语句
        } else {
            // 语句
            self.apply_lock_screen(&path); // 语句
        } // 块结束
    } // 块结束

    fn set_lock_from_online(&mut self) {
        // 函数 set_lock_from_online
        let Some(img) = &self.online_img else {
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
    fn set_lock_from_video(&mut self, video: &Path) {
        // 函数 set_lock_from_video
        let stem = video // 变量 stem
            .file_stem() // 语句
            .map(|s| s.to_string_lossy().to_string()) // 语句
            .unwrap_or_else(|| "poster".to_string()); // 语句
        let out = config_dir()
            .join("lock_posters")
            .join(format!("{stem}.png")); // 变量 out
                                          // 截帧要启动 mpv，最坏 20 秒：必须放后台，否则 UI 直接「未响应」。
        self.status = "正在从视频截取一帧用于锁屏…".to_string(); // 语句
        let _ = self.wall_tx.send(WallJob::Poster {
            // 变量 _
            video: video.to_path_buf(), // 字段 video
            out,                        // 字段 out
            to_lock: true,              // 字段 to_lock
        }); // 语句
    } // 块结束

    /// Set the lock-screen image, transparently requesting administrator rights
    /// when needed. On Windows the write goes to `HKLM`, so a non-elevated
    /// attempt is denied (code 5): rather than telling the user to "run as
    /// administrator", we relaunch ourselves through the UAC prompt, perform the
    /// write in that elevated copy, then report the outcome and carry on.
    fn apply_lock_screen(&mut self, path: &Path) {
        // 函数 apply_lock_screen
        match wallpaper::set_lock_screen(path) {
            // 分支匹配
            Ok(_) => self.status = "已设置静态锁屏壁纸".to_string(), // 匹配分支
            Err(e) if e.needs_admin && !crate::infrastructure::platform::elevate::is_elevated() => {
                // 匹配分支
                // 提权会弹 UAC 并 `WaitForSingleObject(INFINITE)` 等子进程完成，可能阻塞
                // 很久——绝不能放在 UI 线程（否则就是「未响应」）。丢到后台线程，结果
                // 在 `update` 里消费。
                self.status = "正在请求管理员权限以设置锁屏…".to_string(); // 语句
                let arg = path.to_string_lossy().to_string(); // 变量 arg
                let (tx, rx) = std::sync::mpsc::channel(); // 调用 let
                self.lock_elev_rx = Some(rx); // 语句
                std::thread::spawn(move || {
                    // 调用 spawn
                    let r = crate::infrastructure::platform::elevate::run_elevated(
                        crate::infrastructure::platform::elevate::ACTION_LOCK_SCREEN,
                        &[arg],
                    ); // 变量 r
                    let _ = tx.send(r); // 变量 _
                }); // 语句
            } // 块结束
            Err(e) => {
                // 匹配分支
                self.status = format!("锁屏设置失败：{e}"); // 语句
                crate::application::service::report::report_error("锁屏", &e.to_string());
                // 调用 report_error
            } // 块结束
        } // 块结束
    } // 块结束

    fn ui_online(&mut self, ui: &mut egui::Ui) {
        // 函数 ui_online
        ui.horizontal_wrapped(|ui| {
            // 语句
            ui.label(
                // 语句
                RichText::new("每日壁纸 · 在线") // 调用 new
                    .size(20.0) // 语句
                    .strong() // 语句
                    .color(theme::text()), // 语句
            ); // 块结束
            ui.add_space(8.0); // 语句
            chip(
                ui,
                "Bing · cn.bing.com",
                theme::accent_soft(),
                theme::accent(),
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

        if !self.wallpaper_managers.is_empty() {
            // 条件分支
            egui::Frame::none() // 调用 none
                .fill(theme::accent_soft()) // 语句
                .rounding(Rounding::same(10.0)) // 语句
                .inner_margin(egui::Margin::symmetric(12.0, 8.0)) // 语句
                .show(ui, |ui| {
                    // 语句
                    ui.label(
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

        // Toolbar ----------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 12.0)) // 语句
            .show(ui, |ui| {
                // 语句
                if self.compact {
                    // 条件分支
                    // 紧凑布局：动作按钮与复选框各占一行并自动换行，避免按钮被挤出屏幕。
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        if primary_button(ui, "获取今日壁纸").clicked() {
                            // 条件分支
                            self.start_online_fetch(0); // 语句
                        } // 块结束
                        if ghost_button(ui, "‹ 上一张").clicked() {
                            // 条件分支
                            let i = self.online_idx.saturating_sub(1); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if ghost_button(ui, "下一张 ›").clicked() {
                            // 条件分支
                            let i = (self.online_idx + 1).min(7); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if self.online_loading {
                            // 条件分支
                            chip(ui, "获取中…", theme::accent_soft(), theme::accent());
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        let mut d = self.cfg.daily_online; // 变量 d
                        if ui.checkbox(&mut d, "自动每日换壁纸").changed() {
                            // 条件分支
                            self.cfg.daily_online = d; // 语句
                            if d {
                                // 条件分支
                                self.online_boot_checked = true; // 语句
                                if self.online_img.is_none() {
                                    // 条件分支
                                    self.start_online_fetch(0); // 语句
                                } // 块结束
                            } // 块结束
                        } // 块结束
                        let mut a = self.cfg.online_auto_set; // 变量 a
                        if ui.checkbox(&mut a, "获取后自动设为静态桌面").changed() {
                            // 条件分支
                            self.cfg.online_auto_set = a; // 语句
                        } // 块结束
                    }); // 语句
                } else {
                    // 语句
                    ui.horizontal(|ui| {
                        // 语句
                        if primary_button(ui, "获取今日壁纸").clicked() {
                            // 条件分支
                            self.start_online_fetch(0); // 语句
                        } // 块结束
                        if ghost_button(ui, "‹ 上一张").clicked() {
                            // 条件分支
                            let i = self.online_idx.saturating_sub(1); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if ghost_button(ui, "下一张 ›").clicked() {
                            // 条件分支
                            let i = (self.online_idx + 1).min(7); // 变量 i
                            self.start_online_fetch(i); // 语句
                        } // 块结束
                        if self.online_loading {
                            // 条件分支
                            chip(ui, "获取中…", theme::accent_soft(), theme::accent());
                            // 调用 chip
                        } // 块结束
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // 语句
                            let mut d = self.cfg.daily_online; // 变量 d
                            if ui.checkbox(&mut d, "自动每日换壁纸").changed() {
                                // 条件分支
                                self.cfg.daily_online = d; // 语句
                                if d {
                                    // 条件分支
                                    self.online_boot_checked = true; // 语句
                                    if self.online_img.is_none() {
                                        // 条件分支
                                        self.start_online_fetch(0); // 语句
                                    } // 块结束
                                } // 块结束
                            } // 块结束
                            let mut a = self.cfg.online_auto_set; // 变量 a
                            if ui.checkbox(&mut a, "获取后自动设为静态桌面").changed() {
                                // 条件分支
                                self.cfg.online_auto_set = a; // 语句
                            } // 块结束
                        }); // 语句
                    }); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Preview + info card ---------------------------------------------
        let tex_id = self.online_tex.as_ref().map(|t| t.id()); // 变量 tex_id
        let tex_size = self.online_tex.as_ref().map(|t| t.size()); // 变量 tex_size
        let info = self.online_img.as_ref().map(|i| {
            // 变量 info
            (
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
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 4.0), // 字段 offset
                blur: 16.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                let w = ui.available_width(); // 变量 w
                let h = preview_img_height(ui.ctx(), 0.5); // 变量 h
                let (rect, _) = // 调用 let
                    ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover()); // 语句
                {
                    // 语句
                    let p = ui.painter(); // 变量 p
                    p.rect_filled(rect, Rounding::same(10.0), theme::extreme()); // 语句
                    match (tex_id, tex_size) {
                        // 分支匹配
                        (Some(id), Some(ts)) => {
                            // 匹配分支
                            let tw = ts[0] as f32; // 变量 tw
                            let th = ts[1] as f32; // 变量 th
                            if tw > 0.0 && th > 0.0 {
                                // 条件分支
                                let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                let size = Vec2::new(tw * s, th * s); // 变量 size
                                let ir = egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                p.image(
                                    // 语句
                                    id, // 语句
                                    ir, // 语句
                                    egui::Rect::from_min_max(
                                        // 调用 from_min_max
                                        egui::pos2(0.0, 0.0), // 字段 egui
                                        egui::pos2(1.0, 1.0), // 字段 egui
                                    ), // 语句
                                    Color32::WHITE, // 字段 Color32
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        _ => {
                            // 匹配分支
                            let txt = if self.online_loading {
                                // 变量 txt
                                "正在联网获取…" // 语句
                            } else {
                                // 语句
                                "点击「获取今日壁纸」开始" // 语句
                            }; // 块结束
                            p.text(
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
                    .show(ui, |ui| {
                        // 语句
                        ui.horizontal_wrapped(|ui| {
                            // 语句
                            chip(
                                // 调用 chip
                                ui,                      // 语句
                                "🔎 了解有关此图片信息", // 语句
                                theme::accent_soft(),    // 字段 theme
                                theme::accent(),         // 字段 theme
                            ); // 块结束
                            if let Some((title, _c, date, _u)) = &info {
                                // 条件分支
                                ui.label(
                                    // 语句
                                    RichText::new(title)
                                        .size(13.5)
                                        .strong()
                                        .color(theme::text()), // 字段 RichText
                                ); // 块结束
                                if !date.is_empty() {
                                    // 条件分支
                                    ui.label(
                                        // 语句
                                        RichText::new(date).size(11.0).color(theme::subtext()), // 字段 RichText
                                    ); // 块结束
                                } // 块结束
                            } else {
                                // 语句
                                ui.label( // 语句
                                    RichText::new("暂无图片信息") // 调用 new
                                        .size(12.0) // 语句
                                        .color(theme::subtext()), // 语句
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                        if let Some((_t, copyright, _d, _u)) = &info {
                            // 条件分支
                            if !copyright.is_empty() {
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
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if primary_button(ui, "设为静态桌面壁纸").clicked() {
                        // 条件分支
                        self.apply_online_wallpaper(); // 语句
                    } // 块结束
                    if ghost_button(ui, "设为静态锁屏").clicked() {
                        // 条件分支
                        self.set_lock_from_online(); // 语句
                    } // 块结束
                      // Add / remove the fetched daily wallpaper from the slideshow.
                    if let Some(opath) = self.online_img.as_ref().map(|i| i.path.clone()) {
                        // 条件分支
                        let in_pl = self.in_playlist(&opath); // 变量 in_pl
                        let lbl = if in_pl {
                            "移出静态轮播"
                        } else {
                            "+ 加入静态轮播"
                        }; // 变量 lbl
                        if ghost_button(ui, lbl) // 条件分支
                            .on_hover_text(if in_pl {
                                // 语句
                                "从轮播清单移除这张静态每日壁纸" // 语句
                            } else {
                                // 语句
                                "把这张静态每日壁纸加入轮播清单" // 语句
                            }) // 语句
                            .clicked()
                        // 语句
                        {
                            // 语句
                            if in_pl {
                                // 条件分支
                                self.remove_from_playlist(&opath); // 语句
                            } else {
                                // 语句
                                self.add_to_playlist(&opath); // 语句
                            } // 块结束
                        } // 块结束
                    } // 块结束
                    if let Some((_t, _c, _d, url)) = &info {
                        // 条件分支
                        if ghost_button(ui, "打开图片页面").clicked() {
                            // 条件分支
                            open_url(url); // 调用 open_url
                        } // 块结束
                    } // 块结束
                      // 点赞 / 踩：紧凑布局随按钮自动换行；桌面布局贴右显示。
                    if self.compact {
                        // 条件分支
                        if ghost_button(ui, &format!("👎 {}", self.cfg.online_dislikes)).clicked()
                        {
                            // 条件分支
                            self.cfg.online_dislikes += 1; // 语句
                            self.status = "已记录：不喜欢这张".to_string(); // 语句
                        } // 块结束
                        if ghost_button(ui, &format!("👍 {}", self.cfg.online_likes)).clicked() {
                            // 条件分支
                            self.cfg.online_likes += 1; // 语句
                            self.status = "已记录：喜欢这张".to_string(); // 语句
                        } // 块结束
                    } else {
                        // 语句
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // 语句
                            if ghost_button(ui, &format!("👎 {}", self.cfg.online_dislikes))
                                .clicked()
                            {
                                // 条件分支
                                self.cfg.online_dislikes += 1; // 语句
                                self.status = "已记录：不喜欢这张".to_string(); // 语句
                            } // 块结束
                            if ghost_button(ui, &format!("👍 {}", self.cfg.online_likes)).clicked()
                            {
                                // 条件分支
                                self.cfg.online_likes += 1; // 语句
                                self.status = "已记录：喜欢这张".to_string(); // 语句
                            } // 块结束
                        }); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
    } // 块结束

    // ---- UI sections ------------------------------------------------------
    // ---- 网上壁纸库（多站点） --------------------------------------------
    /// 汇总载入所有站点分类 / 搜索结果的第 `page` 页（1 基）。后台线程取数据，
    /// 结果在 `update()` 里轮询。
    fn web_load(&mut self, page: u32) {
        // 允许新请求顶替进行中的请求：新接收端会替换旧的，旧结果自动作废。
        self.web_loading = true;
        if self.web_only_fav {
            // 收藏视图不联网，只展示本地收藏。
            self.web_loading = false;
            self.web_persist();
            return;
        }
        let page = page.max(1);
        let keyword = if self.web_search_active {
            self.web_query.trim().to_string()
        } else {
            String::new()
        };
        let cats = crate::infrastructure::provider::websrc::merged_categories_for(
            self.web_dynamic,
            self.web_resolution,
        );
        let category = cats
            .get(self.web_category.min(cats.len().saturating_sub(1)))
            .copied()
            .unwrap_or("全部")
            .to_string();
        let sids = self.web_search_ids.clone();
        let dynamic = self.web_dynamic;
        let res = self.web_resolution;
        let kind = if dynamic {
            "动态壁纸"
        } else {
            "静态壁纸"
        };
        let res_note = if res == crate::infrastructure::config::WebResFilter::All {
            String::new()
        } else {
            format!(" · {}", res.label())
        };
        self.status = format!("正在汇总查询{kind}{res_note}（第 {page} 页）…");
        let (tx, rx) = std::sync::mpsc::channel();
        self.web_list_rx = Some(rx);
        std::thread::spawn(move || {
            let r = crate::infrastructure::provider::websrc::fetch_all(
                page, &keyword, &category, &sids, dynamic, res,
            );
            let _ = tx.send(r);
        });
        self.web_persist();
    }

    /// 切换「静态壁纸 / 动态壁纸」大类：重置分类并重新汇总第一页。
    fn web_switch_kind(&mut self, dynamic: bool) {
        if self.web_dynamic == dynamic {
            return;
        }
        self.web_dynamic = dynamic;
        self.web_category = 0;
        self.web_search_ids = vec![None; crate::infrastructure::provider::websrc::SOURCES.len()];
        self.web_error = None;
        self.web_preview_id = None;
        self.web_preview_tex = None;
        self.web_preview_want = None;
        self.web_load(1);
        self.web_persist();
    }

    /// 切换「全部 / 4K / 1080P」清晰度筛选：清空已解析缓存以便按新清晰度重新获取。
    fn web_switch_resolution(&mut self, res: crate::infrastructure::config::WebResFilter) {
        if self.web_resolution == res {
            return;
        }
        self.web_resolution = res;
        self.web_category = 0;
        self.web_search_ids = vec![None; crate::infrastructure::provider::websrc::SOURCES.len()];
        self.web_error = None;
        self.web_preview_id = None;
        self.web_preview_tex = None;
        self.web_preview_want = None;
        self.web_full.clear();
        self.web_load(1);
        self.web_persist();
    }

    /// 后台取某张壁纸的原图（详情页 → 原图直链 → 下载到缓存）。
    fn web_prepare(&mut self, uid: u64) {
        if self.web_busy || matches!(self.web_full.get(&uid), Some(Some(_))) {
            return;
        }
        let Some(item) = self.web_view_items().into_iter().find(|i| i.uid() == uid) else {
            return;
        };
        self.web_busy = true;
        self.web_pending_item = Some(item.clone());
        let res = self.web_resolution;
        self.status = format!("正在解析原图（#{}）…", item.id);
        let cache = self.web_thumb.cache_dir().to_path_buf();
        let (tx, rx) = std::sync::mpsc::channel();
        self.web_full_rx = Some(rx);
        std::thread::spawn(move || {
            crate::application::service::report::thread_state("web-full", "解析 / 下载原图", true);
            let r = crate::infrastructure::provider::websrc::full(&item, &cache, res);
            let _ = tx.send((uid, r));
            crate::application::service::report::thread_state("web-full", "解析 / 下载原图", false);
        });
    }

    /// 原图就绪后执行选定的动作。
    fn apply_web_full(
        &mut self,
        kind: WebApply,
        full: &crate::infrastructure::provider::websrc::Full,
    ) {
        let path = full.path.clone();
        self.add_to_playlist(&path);
        match kind {
            WebApply::Wallpaper => {
                self.submit_set_static(&path); // 后台设置，避免 SPI 广播阻塞 UI
                self.status = format!("正在设置静态壁纸：{}", full.title);
            }
            WebApply::Lock => self.apply_lock_screen(&path),
            WebApply::Save => self.web_save(full),
        }
    }

    /// 把已下载的 mp4 设为动态壁纸（自建桌面宿主 + mpv，Windows/macOS/Linux）。
    fn apply_live_wallpaper(&mut self, path: &Path) {
        self.pending_live = None; // 覆盖上一次尚未启动的动态壁纸
                                  // 有已缓存的首帧海报：先把海报铺到底层（后台异步设壁纸，不阻塞 UI），铺好
                                  // 之后的工作线程回调里再启动宿主——避免「先停旧宿主、后铺海报」的空档闪出
                                  // 旧壁纸；mpv 初始化期间桌面显示的就是这一帧。
        if let Some(poster) = self.live_poster(path) {
            self.pending_live = Some((path.to_path_buf(), poster.clone())); // 语句
            self.submit_set_static(&poster); // 调用 submit_set_static
        } else {
            // 还没有海报：后台生成（供下次/清单用），本次直接启动宿主。
            self.queue_poster(path); // 语句
            self.start_live_wallpaper(path); // 调用 start_live_wallpaper
        }
    }

    /// 启动动态壁纸宿主（停止旧宿主 + 建宿主窗口 + 用 mpv 播放）。
    ///
    /// Windows 把整个过程交给后台宿主线程 [`LiveSlot`]：建窗口要与 Explorer 通信、
    /// 还要 kill/wait 旧 mpv，跑在 UI 线程上就是「切到动态壁纸瞬间未响应」的主因。
    /// macOS 的 NSWindow 必须在主线程创建，故保持同步。
    fn start_live_wallpaper(&mut self, path: &Path) {
        // 函数 start_live_wallpaper
        let name = path // 变量 name
            .file_name() // 语句
            .map(|s| s.to_string_lossy().to_string()) // 语句
            .unwrap_or_default(); // 语句
        crate::application::service::report::set_scene("轮播/切换 → 动态壁纸"); // 语句
        self.status = format!("正在切换到动态壁纸：{name}"); // 语句
        self.live_video_active = Some(path.to_path_buf());
        self.dispatch_live(LiveCmd::Set(path.to_path_buf())); // 调用 dispatch_live
    } // 块结束

    /// 把一条动态壁纸命令交给后台宿主线程（非 Windows 平台同步执行）。
    fn dispatch_live(&mut self, cmd: LiveCmd) {
        // 函数 dispatch_live
        if matches!(&cmd, LiveCmd::Stop) {
            self.live_video_active = None;
        }
        if LIVE_ASYNC {
            // 条件分支
            self.live_slot.submit(cmd); // 语句
        } else {
            // 语句
            match cmd {
                // 分支匹配
                LiveCmd::Set(p) => {
                    // 匹配分支
                    let r =
                        crate::application::service::wallpaper::livewall::set_live_wallpaper(&p); // 变量 r
                    self.on_live_done(Some(p), r); // 语句
                } // 块结束
                LiveCmd::Stop => {
                    // 匹配分支
                    let _ = crate::application::service::wallpaper::livewall::stop();
                    // 变量 _
                } // 块结束
            } // 块结束
        } // 块结束
    } // 块结束

    /// 处理动态壁纸宿主操作的结果（宿主线程回传或同步返回）。
    fn on_live_done(&mut self, what: Option<PathBuf>, res: Result<(), String>) {
        // 函数 on_live_done
        match res {
            // 分支匹配
            Ok(_) => {
                // 匹配分支
                if let Some(p) = what {
                    // 条件分支
                    self.status = format!("已设为动态壁纸：{}", p.display()); // 语句
                } // 块结束
            } // 块结束
            Err(e) => {
                // 匹配分支
                self.status = format!("动态壁纸设置失败：{e}"); // 语句
                                                                // 异步宿主线程可能已开始处理更新的壁纸；只清掉本次失败的目标，
                                                                // 不要误伤刚切换的新视频。
                if what.as_deref() == self.live_video_active.as_deref() {
                    self.live_video_active = None;
                }
                crate::application::service::report::note(&format!("动态壁纸失败：{e}")); // 语句
                crate::application::service::report::report_error("动态壁纸", &e);
                // 调用 report_error
            } // 块结束
        } // 块结束
    } // 块结束

    /// 动态壁纸「首帧海报」缓存路径：`<配置目录>/live_posters/<文件名>-<路径哈希>.png`。
    /// 加入路径哈希，避免不同目录下的同名视频共用缓存。
    fn live_poster_path(&self, video: &Path) -> PathBuf {
        let stem = video
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "poster".to_string());
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in video.to_string_lossy().as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        config_dir()
            .join("live_posters")
            .join(format!("{stem}-{:08x}.png", h as u32))
    }

    /// 已缓存的视频首帧海报路径；未缓存则返回 `None`。
    ///
    /// **不在这里截取**（mpv 截帧需几百毫秒到一秒，放 UI 线程会卡住轮播）；
    /// 截取统一交给后台预热 [`Self::precache_live_posters`]。
    fn live_poster(&self, video: &Path) -> Option<PathBuf> {
        let out = self.live_poster_path(video);
        out.is_file().then_some(out)
    }

    /// 后台为轮播清单里的视频预截首帧海报（单线程队列、尽力而为），
    /// 这样轮播轮到动态壁纸时可以「秒切」，也能在清单 / 卡片里显示缩略图。
    fn precache_live_posters(&mut self) {
        let vids: Vec<PathBuf> = self
            .slide_paths()
            .into_iter()
            .filter(|p| crate::application::service::wallpaper::thumbs::is_video_file(p))
            .collect();
        for v in vids {
            self.queue_poster(&v);
        }
    }

    /// 需要 mpv 的动态壁纸 / 锁屏动作：mpv 已就绪则直接执行；缺失时（Windows）先在
    /// 后台按需下载 mpv，下载完成后再执行 `after`。mpv 不随安装包分发。
    fn with_mpv_or_download(&mut self, after: AfterMpv) {
        // 从网上壁纸库直接「设为动态壁纸」时不会经过 `apply_path`，
        // 这里统一记录目标视频，保证休眠唤醒 / 重启后仍能恢复正确的壁纸。
        if let AfterMpv::LiveWallpaper(path) = &after {
            self.cfg.last_path = Some(path.clone());
            self.current = self.images.iter().position(|item| item == path);
        }
        #[cfg(target_os = "android")]
        if let AfterMpv::LiveWallpaper(path) = after {
            self.status = format!("正在设置动态壁纸：{}", path.display());
            let _ = self.wall_tx.send(WallJob::SetDynamic(path));
            return;
        }
        #[cfg(windows)]
        if let AfterMpv::LiveWallpaper(path) = &after {
            if self.cfg.live_backend == crate::infrastructure::config::LiveBackend::MediaFoundation
            {
                let p = path.clone();
                self.apply_live_wallpaper(&p);
                return;
            }
        }
        if crate::application::service::wallpaper::livewall::mpv_available()
            || !crate::application::service::wallpaper::livewall::supported()
        {
            self.run_after_mpv(after);
            return;
        }
        self.mpv_after = Some(after);
        self.start_mpv_download();
    }

    /// 后台按需下载 mpv 到用户缓存目录（仅本机缺失时，第一次需要）。
    fn start_mpv_download(&mut self) {
        if self.mpv_dl_busy {
            return;
        }
        self.mpv_dl_busy = true;
        crate::application::service::report::note("开始按需下载 mpv（动态壁纸/锁屏所需）"); // 语句
        self.status = "正在准备动态壁纸所需的 mpv 播放器…（Windows 缺失时会按需下载）".to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        self.mpv_dl_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(crate::application::service::wallpaper::livewall::ensure_mpv());
        });
    }

    /// 执行「下载 mpv 完成后」的待办动作。
    fn run_after_mpv(&mut self, after: AfterMpv) {
        match after {
            AfterMpv::LiveWallpaper(p) => self.apply_live_wallpaper(&p),
            AfterMpv::LockVideo(p) => self.set_lock_from_video(&p),
        }
    }

    /// 某个站点的保存目录：`图片/网上壁纸库/<站点>`。
    fn web_save_dir_for(&self, src: usize) -> PathBuf {
        let src = src.min(crate::infrastructure::provider::websrc::SOURCES.len() - 1);
        crate::infrastructure::config::home()
            .join("Pictures")
            .join("网上壁纸库")
            .join(crate::infrastructure::provider::websrc::SOURCES[src].key)
    }

    /// 把原图另存到「图片/网上壁纸库/<站点>」目录。
    fn web_save(&mut self, full: &crate::infrastructure::provider::websrc::Full) {
        let dir = self.web_save_dir_for(full.src);
        let _ = std::fs::create_dir_all(&dir);
        let name = full
            .path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("web_{}.jpg", full.id));
        let dest = dir.join(name);
        match std::fs::copy(&full.path, &dest) {
            Ok(_) => self.status = format!("已下载原图到 {}", dest.display()),
            Err(e) => self.status = format!("保存失败：{e}"),
        }
    }

    /// 下载动态壁纸（mp4）到「图片/网上壁纸库/<站点>」目录。
    /// `after` 决定下载完成后执行的动作：保存 / 设为动态壁纸 / 加入轮播。
    fn web_video_download(&mut self, src: usize, url: String, name: String, after: WebVideoAfter) {
        // 允许多个下载并发进行（不同条目 / 保存 + 设为壁纸），各自完成后执行动作。
        if self.web_video_jobs.len() >= 4 {
            self.status = "动态壁纸下载队列已满，请稍候…".to_string();
            return;
        }
        let src = src.min(crate::infrastructure::provider::websrc::SOURCES.len() - 1);
        let referer = crate::infrastructure::provider::websrc::SOURCES[src].referer;
        let dir = self.web_save_dir_for(src);
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join(name);
        self.status = format!("正在下载动态壁纸…（{}）", dest.display());
        let (tx, rx) = std::sync::mpsc::channel();
        self.web_video_jobs.push((rx, after));
        std::thread::spawn(move || {
            crate::application::service::report::thread_state("web-video", "下载动态壁纸", true);
            let r = crate::infrastructure::provider::websrc::download_to(&url, &dest, referer)
                .map(|_| dest.clone());
            let _ = tx.send(r);
            crate::application::service::report::thread_state("web-video", "下载动态壁纸", false);
        });
    }

    /// 是否有动态壁纸（mp4）正在下载。
    fn web_video_active(&self) -> bool {
        !self.web_video_jobs.is_empty()
    }

    /// 当前要展示的条目：收藏视图（可按关键词过滤）或当前站点列表。
    fn web_view_items(&self) -> Vec<crate::infrastructure::provider::websrc::Item> {
        if self.web_only_fav {
            let kw = if self.web_search_active {
                self.web_query.trim().to_lowercase()
            } else {
                String::new()
            };
            let dynamic = self.web_dynamic;
            let res = self.web_resolution;
            self.cfg
                .web_favorites
                .iter()
                .filter(|f| kw.is_empty() || f.title.to_lowercase().contains(&kw))
                .map(|f| {
                    let src = crate::infrastructure::provider::websrc::source_index_by_key(&f.key);
                    let is_video = f.is_video
                        || crate::infrastructure::provider::websrc::SOURCES
                            [src.min(crate::infrastructure::provider::websrc::SOURCES.len() - 1)]
                        .video;
                    crate::infrastructure::provider::websrc::Item {
                        id: f.id,
                        title: f.title.clone(),
                        thumb: f.thumb.clone(),
                        page: f.page.clone(),
                        src,
                        full_url: f.full_url.clone(),
                        full_url_1080: f.full_url_1080.clone(),
                        video_url: f.video_url.clone(),
                        video_url_4k: f.video_url_4k.clone(),
                        is_video,
                        resolution: f.resolution,
                    }
                })
                .filter(|it| it.is_video == dynamic && it.resolution.matches(res))
                .collect()
        } else {
            self.web_items.clone()
        }
    }

    /// 该条目是否已收藏。
    fn web_is_fav(&self, it: &crate::infrastructure::provider::websrc::Item) -> bool {
        let key = crate::infrastructure::provider::websrc::SOURCES[it
            .src
            .min(crate::infrastructure::provider::websrc::SOURCES.len() - 1)]
        .key;
        self.cfg
            .web_favorites
            .iter()
            .any(|f| f.key == key && f.id == it.id)
    }

    /// 切换收藏并持久化。
    fn web_toggle_fav(&mut self, it: &crate::infrastructure::provider::websrc::Item) {
        let key = crate::infrastructure::provider::websrc::SOURCES[it
            .src
            .min(crate::infrastructure::provider::websrc::SOURCES.len() - 1)]
        .key;
        if let Some(pos) = self
            .cfg
            .web_favorites
            .iter()
            .position(|f| f.key == key && f.id == it.id)
        {
            self.cfg.web_favorites.remove(pos);
            self.status = format!("已取消收藏：{}", ellipsis(&it.title, 24));
        } else {
            self.cfg
                .web_favorites
                .push(crate::infrastructure::config::FavItem {
                    key: key.to_string(),
                    id: it.id,
                    title: it.title.clone(),
                    thumb: it.thumb.clone(),
                    page: it.page.clone(),
                    full_url: it.full_url.clone(),
                    full_url_1080: it.full_url_1080.clone(),
                    video_url: it.video_url.clone(),
                    video_url_4k: it.video_url_4k.clone(),
                    is_video: it.is_video,
                    resolution: it.resolution,
                });
            self.status = format!(
                "已收藏（共 {} 条）：{}",
                self.cfg.web_favorites.len(),
                ellipsis(&it.title, 24)
            );
        }
        self.cfg.save();
    }

    /// 打开预览：优先用已下载原图的纹理，否则请求原图。
    fn web_open_preview(&mut self, _ctx: &egui::Context, uid: u64) {
        self.web_preview_id = Some(uid);
        self.web_preview_tex = None;
        self.web_preview_want = None;
        if let Some(Some(f)) = self.web_full.get(&uid).cloned() {
            // 大图解码放后台，UI 只负责在结果就绪后上传纹理。
            self.web_preview_want = Some(f.path.clone());
            self.previewer.request(&f.path, 1600);
        } else {
            self.web_prepare(uid);
        }
    }

    /// 在当前列表 / 收藏内切换上一张 / 下一张预览。
    fn web_step(&mut self, ctx: &egui::Context, delta: i32) {
        let items = self.web_view_items();
        let Some(uid) = self.web_preview_id else {
            return;
        };
        let Some(pos) = items.iter().position(|i| i.uid() == uid) else {
            return;
        };
        let np = pos as i32 + delta;
        if np < 0 || np >= items.len() as i32 {
            return;
        }
        let next = items[np as usize].uid();
        self.web_open_preview(ctx, next);
    }

    /// 清空缩略图磁盘缓存。
    fn web_clear_cache(&mut self) {
        let dir = self.web_thumb.cache_dir().to_path_buf();
        let mut n = 0usize;
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                if std::fs::remove_file(e.path()).is_ok() {
                    n += 1;
                }
            }
        }
        self.web_thumb.reset();
        self.web_thumbs.clear();
        self.web_thumb_order.clear();
        self.status = format!("已清理缩略图缓存（{n} 个文件）");
    }

    /// 持久化网上壁纸库的浏览状态。
    fn web_persist(&mut self) {
        self.cfg.web_dynamic = self.web_dynamic;
        self.cfg.web_resolution = self.web_resolution;
        self.cfg.web_category = self.web_category;
        self.cfg.web_query = self.web_query.clone();
        self.cfg.web_search_active = self.web_search_active;
        self.cfg.web_only_fav = self.web_only_fav;
        self.cfg.save();
    }

    /// 网上壁纸库缩略图纹理上限（滚动出屏的会被逐出并允许重新拉取）。
    fn enforce_web_tex_cap(&mut self) {
        // 函数 enforce_web_tex_cap
        const WEB_CAP: usize = 100; // 常量 WEB_CAP
        if self.web_thumb_order.len() <= WEB_CAP {
            // 条件分支
            return; // 返回
        } // 块结束
        let extra = self.web_thumb_order.len() - WEB_CAP; // 变量 extra
        let evicted: Vec<String> = self.web_thumb_order.drain(0..extra).collect(); // 变量 evicted
        for k in evicted {
            // 循环
            self.web_thumbs.remove(&k); // 语句
            self.web_thumb.forget(&k); // 语句
        } // 块结束
    } // 块结束

    fn start_sense_camera(&mut self) {
        self.sense_cam = None;
        self.sense_cam_live = false;
        self.sense_latest = None;
        self.sense_preview_tex = None;
        self.sense_cam_error = None;
        self.sense_cam_key = self.cfg.sense.camera_id.clone();
        self.sense_cam_status = "正在加载人脸模型并打开摄像头…".to_string();
        match crate::application::service::sense::camera::CameraWorker::start(
            &self.cfg.sense,
            self.sense_gallery.clone(),
        ) {
            Ok(cam) => {
                self.push_sense_event("摄像头后台线程已启动".to_string());
                self.sense_cam = Some(cam);
                self.sense_cam_retry_at = Instant::now();
            }
            Err(e) => {
                self.sense_cam_error = Some(e.clone());
                self.sense_cam_status = e.clone();
                self.sense_cam_retry_at = Instant::now() + Duration::from_secs(8);
                self.push_sense_event(format!("摄像头不可用：{e}"));
            }
        }
    }

    /// 智能感知总开关：打开时恢复摄像头与依赖准备；关闭时停止全部后台任务。
    fn set_sense_enabled(&mut self, ctx: &egui::Context, enabled: bool) {
        if self.cfg.sense.enable == enabled {
            return;
        }
        self.cfg.sense.enable = enabled;
        self.cfg.save();
        if enabled {
            self.sense_cam_error = None;
            self.sense_cam_status = "正在加载人脸模型并打开摄像头…".to_string();
            self.sense_cam_retry_at = Instant::now();
            self.sense_next_verify = Instant::now() + self.sense_verify_interval();
            self.sense_last_verify = None;
            self.sense_verify_failures = 0;
            self.push_sense_event("智能感知总开关已开启".to_string());
            self.status = "智能感知已开启：摄像头与人脸识别开始工作".to_string();
            self.bootstrap_sense_dependencies();
            self.ensure_sense_camera();
        } else {
            if self.sense_lock_ui {
                self.leave_sense_lock_ui(ctx);
            }
            self.stop_sense_background();
            self.push_sense_event("智能感知总开关已关闭，后台任务已清理".to_string());
            self.status = "智能感知已关闭：摄像头、模型下载与壁纸虚化均已停止".to_string();
        }
        ctx.request_repaint();
    }

    /// 停止智能感知相关的全部后台工作：摄像头线程、模型 / 运行库下载、
    /// 待录入状态、状态机与壁纸虚化任务。
    fn stop_sense_background(&mut self) {
        self.stop_sense_camera();
        self.sense_enroll = None;
        self.sense_pending_enroll = None;
        self.sense_model_queue.clear();
        self.sense_model_retry_at.clear();
        self.sense_model_downloaded = 0;
        self.sense_model_total = 0;
        if let Some((_, _, cancel)) = self.sense_model_rx.take() {
            cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        if let Some(cancel) = self.sense_runtime_cancel.take() {
            cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        self.sense_runtime_rx = None;
        self.sense_runtime_retry_at = None;
        self.sense_runtime_error = None;
        self.sense = crate::application::service::sense::SenseEngine::default();
        self.sense_last_verify = None;
        self.sense_verify_failures = 0;
        self.sense_next_verify = Instant::now();
        self.sense_pending_tray_hide = false;
        self.sense_pending_minimize = false;
        if self.sense_blur_rx.is_none() && self.sense_blurred {
            self.set_sense_blur(false);
        }
    }

    fn stop_sense_camera(&mut self) {
        self.sense_cam = None;
        self.sense_cam_live = false;
        self.sense_latest = None;
        self.sense_preview_tex = None;
        self.sense_cam_status = "摄像头已停止".to_string();
    }

    /// 退出前彻底关闭智能感知：停止摄像头线程、取消锁屏 UI、还原被虚化的壁纸。
    ///
    /// `std::process::exit` 不会执行字段析构，所以必须在这里显式收尾；
    /// 否则摄像头可能一直占用到进程真正结束，壁纸也可能停在虚化版本。
    fn shutdown_sense(&mut self) {
        self.quit_prompt = false;
        self.sense_pending_tray_hide = false;
        self.sense_pending_minimize = false;
        self.sense_lock_ui = false;
        self.stop_sense_background();
        // 先等在途的虚化 / 还原任务落地，再做最终还原，避免后台线程
        // 在退出瞬间又把壁纸改成模糊版。
        if let Some(rx) = self.sense_blur_rx.take() {
            let _ = rx.recv_timeout(Duration::from_secs(3));
        }
        if self.sense_blurred {
            if let Some(orig) = self.sense_blur_restore.take() {
                let rx = crate::application::service::sense::blur::restore_async(orig);
                let _ = rx.recv_timeout(Duration::from_secs(2));
            }
            self.sense_blurred = false;
        }
    }

    /// 两套模型都就绪后重启采集线程，一次性预加载 128 / 512，
    /// 避免下一次定时验证或录入才加载导致短暂停帧。
    fn restart_sense_camera_after_model(&mut self) {
        if self.cfg.sense.enable
            && self.sense_cam.is_some()
            && self.sense_enroll.is_none()
            && crate::domain::sense::model::ready_all()
        {
            self.start_sense_camera();
        }
    }

    /// 当前是否真的需要 128 / 512 维特征模型：已录入过人脸，或正在首次录入。
    /// 只做在场检测（没有档案）时用内嵌的 YuNet 即可。
    fn sense_needs_models(&self) -> bool {
        if self.sense_enroll.is_some() || self.sense_pending_enroll.is_some() {
            return true;
        }
        self.sense_gallery
            .read()
            .map(|gallery| !gallery.faces.is_empty())
            .unwrap_or(false)
    }

    /// 启动后自动补齐双模型与 GPU 运行库；已经缓存的依赖不会重复下载。
    fn bootstrap_sense_dependencies(&mut self) {
        if !self.cfg.sense.enable || !self.sense_needs_models() {
            return;
        }
        for kind in FaceModelKind::ALL.into_iter().rev() {
            if !crate::domain::sense::model::ready(kind) {
                self.sense_model_queue.push_back(kind);
            }
        }
        self.pump_sense_model_downloads();
        self.start_sense_runtime_prefetch(false);
    }

    /// 手动下载入口：绕过 10 分钟等待并排到队首。
    fn request_sense_model_download(&mut self, kind: FaceModelKind) {
        if crate::domain::sense::model::ready(kind) {
            self.sense_model_errors.remove(&kind);
            self.sense_model_retry_at.remove(&kind);
            self.status = format!("{} 已就绪", kind.label());
            return;
        }
        self.sense_model_retry_at.remove(&kind);
        self.sense_model_errors.remove(&kind);
        if self
            .sense_model_rx
            .as_ref()
            .map(|(active, _, _)| *active == kind)
            .unwrap_or(false)
        {
            return;
        }
        self.sense_model_queue.retain(|queued| *queued != kind);
        self.sense_model_queue.push_front(kind);
        self.pump_sense_model_downloads();
    }

    fn request_all_sense_dependencies(&mut self) {
        for kind in FaceModelKind::ALL {
            if !crate::domain::sense::model::ready(kind) {
                self.sense_model_retry_at.remove(&kind);
                self.sense_model_errors.remove(&kind);
                self.sense_model_queue.retain(|queued| *queued != kind);
                self.sense_model_queue.push_front(kind);
            }
        }
        self.pump_sense_model_downloads();
        self.sense_runtime_retry_at = None;
        self.sense_runtime_error = None;
        self.start_sense_runtime_prefetch(true);
    }

    fn pump_sense_model_downloads(&mut self) {
        if self.sense_model_rx.is_some() {
            return;
        }
        while let Some(kind) = self.sense_model_queue.pop_front() {
            if crate::domain::sense::model::ready(kind) {
                continue;
            }
            self.sense_model_error = None;
            self.sense_model_downloaded = 0;
            self.sense_model_total = kind.size();
            let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
            self.sense_model_rx = Some((
                kind,
                crate::domain::sense::model::start_download(kind, cancel.clone()),
                cancel,
            ));
            self.push_sense_event(format!(
                "开始下载 {}（约 {:.0} MB）：自动测速并选择最快渠道",
                kind.label(),
                kind.approx_mb()
            ));
            self.status = format!("正在测速并下载 {}…", kind.label());
            break;
        }
    }

    fn retry_sense_dependencies(&mut self, now: Instant) {
        // 关闭智能感知或还没有任何人脸档案时，不自动下载近 300 MB 的模型；
        // 首次录入会在 begin_face_enroll 里按需触发。
        if !self.cfg.sense.enable || !self.sense_needs_models() {
            return;
        }
        if self.sense_model_rx.is_none() {
            for kind in FaceModelKind::ALL.into_iter().rev() {
                if crate::domain::sense::model::ready(kind)
                    || self.sense_model_queue.contains(&kind)
                    || self
                        .sense_model_retry_at
                        .get(&kind)
                        .is_some_and(|at| *at > now)
                {
                    continue;
                }
                self.sense_model_queue.push_back(kind);
            }
            self.pump_sense_model_downloads();
        }
        if !self.sense_runtime_ready
            && self.sense_runtime_rx.is_none()
            && self
                .sense_runtime_retry_at
                .map(|at| now >= at)
                .unwrap_or(true)
        {
            self.start_sense_runtime_prefetch(false);
        }
    }

    fn start_sense_runtime_prefetch(&mut self, manual: bool) {
        if self.sense_runtime_ready || self.sense_runtime_rx.is_some() {
            return;
        }
        if !manual
            && self
                .sense_runtime_retry_at
                .is_some_and(|at| Instant::now() < at)
        {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.sense_runtime_rx = Some(rx);
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.sense_runtime_cancel = Some(cancel.clone());
        self.sense_runtime_error = None;
        self.push_sense_event(
            "正在后台准备人脸推理运行库（Windows 优先 DirectML GPU，缺失时自动回退 CPU）"
                .to_string(),
        );
        std::thread::spawn(move || {
            let _ = tx.send(if manual {
                crate::application::service::sense::prefetch_runtime_manual(cancel)
            } else {
                crate::application::service::sense::prefetch_runtime(cancel)
            });
        });
    }

    fn poll_sense_runtime(&mut self, now: Instant) {
        let result = self
            .sense_runtime_rx
            .as_ref()
            .and_then(|rx| match rx.try_recv() {
                Ok(result) => Some(result),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    Some(Err("运行库下载线程意外结束".to_string()))
                }
            });
        let Some(result) = result else {
            return;
        };
        self.sense_runtime_rx = None;
        self.sense_runtime_cancel = None;
        match result {
            Ok(path) => {
                self.sense_runtime_ready = true;
                self.sense_runtime_error = None;
                self.sense_runtime_retry_at = None;
                self.push_sense_event(format!("人脸推理运行库已就绪：{path}"));
            }
            Err(error) => {
                self.sense_runtime_error = Some(error.clone());
                self.sense_runtime_retry_at = Some(now + SENSE_DEP_RETRY);
                self.push_sense_event(format!("推理运行库下载失败：{error}；10 分钟后自动重试"));
            }
        }
    }

    /// 选择界面展示与阈值调节的主模型。识别本身始终同时使用 128 / 512，
    /// 因此切换不再需要重新录入，也不重启摄像头。
    fn switch_sense_model(&mut self, kind: FaceModelKind) {
        if self.cfg.sense.face_model == kind {
            return;
        }
        self.cfg.sense.face_model = kind;
        self.cfg.save();
        self.sense_model_total = kind.size();
        self.sync_face_config();
        let message = format!(
            "已选择 {} 作为阈值调节主模型；128 / 512 仍同时参与识别，无需重新录入",
            kind.label()
        );
        self.push_sense_event(message.clone());
        self.status = message;
    }

    fn poll_sense_model(&mut self, now: Instant) {
        let mut msgs = Vec::new();
        let active = self.sense_model_rx.as_ref().map(|(kind, _, _)| *kind);
        if let Some((_, rx, _)) = self.sense_model_rx.as_ref() {
            loop {
                match rx.try_recv() {
                    Ok(msg) => msgs.push(msg),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        msgs.push(crate::domain::sense::model::DownloadMsg::Failed(
                            "下载线程意外结束".to_string(),
                        ));
                        break;
                    }
                }
            }
        }
        for msg in msgs {
            match msg {
                crate::domain::sense::model::DownloadMsg::Progress { done, total } => {
                    self.sense_model_downloaded = done;
                    self.sense_model_total = total.max(1);
                    let label = active.map(|kind| kind.label()).unwrap_or("人脸识别模型");
                    self.status = format!(
                        "正在下载{label}：{:.1}/{:.1} MB",
                        done as f64 / 1_048_576.0,
                        total as f64 / 1_048_576.0
                    );
                }
                crate::domain::sense::model::DownloadMsg::Done(path) => {
                    let Some(kind) = active.or_else(|| {
                        FaceModelKind::ALL
                            .into_iter()
                            .find(|kind| crate::domain::sense::model::ready(*kind))
                    }) else {
                        self.sense_model_rx = None;
                        continue;
                    };
                    self.sense_model_rx = None;
                    self.sense_model_error = None;
                    self.sense_model_errors.remove(&kind);
                    self.sense_model_retry_at.remove(&kind);
                    self.sense_model_downloaded = kind.size();
                    self.push_sense_event(format!("{} 已就绪：{}", kind.label(), path.display()));
                    self.status = if crate::domain::sense::model::ready_all() {
                        "128 维与 512 维模型均已就绪".to_string()
                    } else {
                        format!("{} 已就绪，继续准备另一套模型", kind.label())
                    };
                    self.pump_sense_model_downloads();
                    self.restart_sense_camera_after_model();
                    self.resume_pending_face_enroll();
                    if !self
                        .sense_gallery
                        .read()
                        .map(|g| !g.has_model(kind))
                        .unwrap_or(true)
                    {
                        self.sense_next_verify = now + Duration::from_secs(2);
                    }
                }
                crate::domain::sense::model::DownloadMsg::Failed(error) => {
                    let kind = active.unwrap_or(self.cfg.sense.face_model);
                    self.sense_model_rx = None;
                    self.sense_model_error = Some(error.clone());
                    self.sense_model_errors.insert(kind, error.clone());
                    self.sense_model_retry_at
                        .insert(kind, now + SENSE_DEP_RETRY);
                    self.push_sense_event(format!(
                        "{} 下载失败：{error}；10 分钟后自动重试",
                        kind.label()
                    ));
                    self.status = format!(
                        "{} 下载失败，10 分钟后自动重试；也可手动重新下载",
                        kind.label()
                    );
                    if self.sense_pending_enroll.is_some() {
                        if let Some(enroll) = self.sense_enroll.as_mut() {
                            enroll.hint = format!("模型下载失败：{error}；可取消后稍后重试");
                        }
                    }
                    self.pump_sense_model_downloads();
                }
            }
        }
    }

    fn begin_face_enroll(&mut self, name: String) {
        let name = name.trim().to_string();
        if name.is_empty() {
            self.status = "请先填写姓名".to_string();
            return;
        }
        if self.sense_enroll.is_some() {
            self.status = "已有录入任务，请等待完成或先取消".to_string();
            return;
        }
        let missing = crate::domain::sense::model::missing();
        if !missing.is_empty() {
            if self.sense_cam.is_none() {
                self.start_sense_camera();
            }
            self.sense_pending_enroll = Some(name.clone());
            self.sense_enroll = Some(SenseEnrollUi {
                name: name.clone(),
                samples: 0,
                needed: crate::application::service::sense::camera::ENROLL_POSES.len(),
                pose: crate::application::service::sense::face::FacePose::Front,
                hint: "正在准备 128 维与 512 维模型；画面可用于提前对准，完成后自动开始"
                    .to_string(),
            });
            for kind in missing {
                self.request_sense_model_download(kind);
            }
            self.status = format!(
                "首次录入需先准备 128 维与 512 维模型（共约 {:.0} MB）；下载完成后会自动开始",
                FaceModelKind::ALL
                    .iter()
                    .map(|kind| kind.approx_mb())
                    .sum::<f64>()
            );
            return;
        }
        if self.sense_cam.is_none() {
            self.start_sense_camera();
        }
        let sent = self
            .sense_cam
            .as_ref()
            .map(|cam| cam.begin_enroll(name.clone()))
            .unwrap_or(false);
        if sent {
            self.sense_enroll = Some(SenseEnrollUi {
                name: name.clone(),
                samples: 0,
                needed: crate::application::service::sense::camera::ENROLL_POSES.len(),
                pose: crate::application::service::sense::face::FacePose::Front,
                hint: crate::application::service::sense::face::FacePose::Front
                    .instruction()
                    .to_string(),
            });
            self.status = format!("正在录入「{name}」：请按提示依次完成正面、左右侧脸、抬头和低头");
        } else {
            self.status = "摄像头尚未就绪，请等待模型加载完成后再点「开始录入」".to_string();
        }
    }

    fn resume_pending_face_enroll(&mut self) {
        if !crate::domain::sense::model::ready_all() {
            return;
        }
        let Some(name) = self.sense_pending_enroll.take() else {
            return;
        };
        self.sense_enroll = None;
        self.begin_face_enroll(name);
    }

    fn import_sense_model(&mut self, kind: FaceModelKind) {
        #[cfg(target_os = "android")]
        {
            let _ = kind;
            self.status = "Android 端请将模型放入应用私有目录后重试".to_string();
            return;
        }
        #[cfg(not(target_os = "android"))]
        {
            let Some(path) = rfd::FileDialog::new()
                .add_filter(format!("{} ONNX 模型", kind.label()), &["onnx"])
                .set_title(format!("选择 {}", kind.file_name()))
                .pick_file()
            else {
                return;
            };
            match crate::domain::sense::model::install_from(kind, &path) {
                Ok(dst) => {
                    self.sense_model_error = None;
                    self.sense_model_errors.remove(&kind);
                    self.sense_model_retry_at.remove(&kind);
                    self.sense_model_downloaded = kind.size();
                    self.push_sense_event(format!("已导入离线人脸模型：{}", dst.display()));
                    self.status = "离线人脸模型已安装".to_string();
                    self.restart_sense_camera_after_model();
                    self.resume_pending_face_enroll();
                    if !self
                        .sense_gallery
                        .read()
                        .map(|g| !g.has_model(kind))
                        .unwrap_or(true)
                    {
                        self.sense_next_verify = Instant::now() + Duration::from_secs(2);
                    }
                }
                Err(error) => {
                    self.sense_model_error = Some(error.clone());
                    self.push_sense_event(format!("导入离线模型失败：{error}"));
                    self.status = format!("导入离线模型失败：{error}");
                }
            }
        }
    }

    fn sync_face_config(&mut self) {
        let mut names = Vec::new();
        if let Ok(gallery) = self.sense_gallery.read() {
            for face in &gallery.faces {
                if !names.contains(&face.name) {
                    names.push(face.name.clone());
                }
            }
        }
        self.cfg.sense.authorized_faces = names;
    }

    /// 组装感知页所需的只读快照。
    fn sense_view(&self) -> SenseView {
        let now = Instant::now();
        let status = self.sense.status(now);
        let camera_live = self.sense_cam_live;
        let camera = self
            .sense_cam
            .as_ref()
            .map(|c| c.device.clone())
            .or_else(|| (!self.sense_cam_status.is_empty()).then(|| self.sense_cam_status.clone()));
        let camera_error = self.sense_cam_error.clone();
        let camera_status = if !self.cfg.sense.enable {
            "智能感知总开关已关闭".to_string()
        } else if !self.sense_cam_status.is_empty() {
            self.sense_cam_status.clone()
        } else if let Some(err) = camera_error.as_ref() {
            err.clone()
        } else {
            "等待摄像头".to_string()
        };

        let latest = self.sense_latest.as_ref();
        let preview_size = latest.map(|f| (f.width, f.height)).unwrap_or_default();
        let preview_bbox = latest.and_then(|f| f.detection.as_ref().map(|d| d.bbox));
        let face_count = latest
            .and_then(|f| f.detection.as_ref().map(|d| d.face_count))
            .unwrap_or(0);
        let known_faces = latest
            .and_then(|f| f.detection.as_ref().map(|d| d.known_faces))
            .unwrap_or(0);
        let unknown_faces = latest
            .and_then(|f| f.detection.as_ref().map(|d| d.unknown_faces))
            .unwrap_or(0);
        let identity_scanned = latest
            .and_then(|f| f.detection.as_ref().map(|d| d.scanned))
            .unwrap_or(false);
        let latency_ms = latest.map(|f| f.latency_ms).unwrap_or(0);
        let fps = latest.map(|f| f.fps).unwrap_or(0.0);
        let model_kind = self.cfg.sense.face_model;
        let mut faces: Vec<crate::interfaces::ui::pages::FaceCardView> = Vec::new();
        let mut face_index: HashMap<String, usize> = HashMap::new();
        if let Ok(gallery) = self.sense_gallery.read() {
            for profile in &gallery.faces {
                let thumbnail = profile.thumbnail.as_ref().map(|p| {
                    crate::application::service::sense::face::FaceStore::face_dir().join(p)
                });
                let idx = *face_index.entry(profile.name.clone()).or_insert_with(|| {
                    faces.push(crate::interfaces::ui::pages::FaceCardView {
                        name: profile.name.clone(),
                        samples: 0,
                        thumbnail: None,
                        models: Vec::new(),
                        current: false,
                    });
                    faces.len() - 1
                });
                let face = &mut faces[idx];
                face.samples += profile.embeddings.len();
                if !face.models.contains(&profile.model) {
                    face.models.push(profile.model);
                }
                if face.thumbnail.is_none() {
                    face.thumbnail = thumbnail;
                }
            }
        }
        for face in &mut faces {
            face.current = face
                .models
                .iter()
                .any(|kind| crate::domain::sense::model::ready(*kind));
        }
        let enrolling =
            self.sense_enroll
                .as_ref()
                .map(|e| crate::interfaces::ui::pages::EnrollView {
                    name: e.name.clone(),
                    samples: e.samples,
                    needed: e.needed,
                    pose: e.pose,
                    hint: e.hint.clone(),
                });
        let model_ready = FaceModelKind::ALL
            .iter()
            .all(|kind| crate::domain::sense::model::ready(*kind));
        let compute_backend = latest
            .map(|f| f.compute_backend.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if cfg!(windows) {
                    "打开摄像头后自动选择 DirectML GPU / CPU".to_string()
                } else {
                    "CPU".to_string()
                }
            });
        let has_current_faces = faces.iter().any(|f| f.current);
        let active_model = self.sense_model_rx.as_ref().map(|(kind, _, _)| *kind);
        let model_statuses = FaceModelKind::ALL
            .into_iter()
            .map(|kind| crate::interfaces::ui::pages::FaceModelStatusView {
                kind,
                ready: crate::domain::sense::model::ready(kind),
                downloading: active_model == Some(kind),
                downloaded: if active_model == Some(kind) {
                    self.sense_model_downloaded
                } else {
                    0
                },
                total: if active_model == Some(kind) {
                    self.sense_model_total.max(1)
                } else {
                    kind.size()
                },
                error: self.sense_model_errors.get(&kind).cloned(),
                retry_in: self
                    .sense_model_retry_at
                    .get(&kind)
                    .map(|at| at.saturating_duration_since(now))
                    .filter(|_| !crate::domain::sense::model::ready(kind)),
            })
            .collect();
        let runtime_ready =
            self.sense_runtime_ready || crate::application::service::sense::runtime_present();
        let next_verify_in = if camera_live && has_current_faces && model_ready {
            Some(self.sense_next_verify.saturating_duration_since(now))
        } else {
            None
        };
        SenseView {
            status,
            camera,
            camera_live,
            camera_status,
            camera_error,
            events: self.sense_events.clone(),
            locked_today: self.sense_stats.locked,
            unlock_hints_today: self.sense_stats.unlock_hints,
            strangers_today: self.sense_stats.strangers,
            away_today: self.sense_stats.away_events,
            can_lock: cfg!(windows),
            preview_tex: self.sense_preview_tex.clone(),
            preview_size,
            preview_bbox,
            face_count,
            known_faces,
            unknown_faces,
            identity_scanned,
            latency_ms,
            fps,
            faces,
            enrolling,
            face_store_path: crate::application::service::sense::face::FaceStore::gallery_path(),
            next_verify_in,
            last_verify_ago: self
                .sense_last_verify
                .map(|t| now.saturating_duration_since(t)),
            verify_failures: self.sense_verify_failures,
            model_ready,
            compute_backend,
            model_downloading: self.sense_model_rx.is_some(),
            model_downloaded: self.sense_model_downloaded,
            model_total: self.sense_model_total,
            model_error: self.sense_model_error.clone(),
            model_kind,
            model_size_mb: model_kind.approx_mb(),
            model_statuses,
            runtime_ready,
            runtime_downloading: self.sense_runtime_rx.is_some(),
            runtime_error: self.sense_runtime_error.clone(),
            runtime_retry_in: self
                .sense_runtime_retry_at
                .map(|at| at.saturating_duration_since(now))
                .filter(|_| !runtime_ready),
            dependency_retry_secs: SENSE_DEP_RETRY.as_secs(),
        }
    }

    /// 组装硬件页所需的只读快照。
    fn hardware_view(&self) -> HardwareView {
        match self.armoury.as_ref() {
            Some(w) => HardwareView {
                aura: w.snap_aura.clone(),
                fans: w.snap_fans.clone(),
                keyboard: w.snap_keyboard.clone(),
                mouse: w.snap_mouse.clone(),
                system: w.snap_system.clone(),
                adu_guard: self.adu_guard.snapshot(),
                elevated: crate::infrastructure::platform::elevate::is_elevated(),
            },
            None => HardwareView {
                adu_guard: self.adu_guard.snapshot(),
                elevated: crate::infrastructure::platform::elevate::is_elevated(),
                ..HardwareView::default()
            },
        }
    }

    /// 只有检测到对应的官方硬件时才在侧栏放出键盘 / 鼠标页；
    /// 采样尚未完成（health 为 None）或接口被官方驱动占用（Error）时仍保留入口，
    /// 避免首帧闪没或把「硬件在但读不到」误判成「没有硬件」。
    fn hardware_tab_visible(&self, tab: Tab) -> bool {
        let Some(worker) = self.armoury.as_ref() else {
            return true;
        };
        match tab {
            Tab::Keyboard => !matches!(
                worker.snap_keyboard.health.as_ref(),
                Some(crate::application::service::hardware::keyboard::KeyboardHealth::Missing(_))
                    | Some(crate::application::service::hardware::keyboard::KeyboardHealth::Unsupported(_))
                    | Some(crate::application::service::hardware::keyboard::KeyboardHealth::Disabled)
            ),
            Tab::Mouse => !matches!(
                worker.snap_mouse.health.as_ref(),
                Some(crate::application::service::hardware::mouse::MouseHealth::Missing(_))
                    | Some(crate::application::service::hardware::mouse::MouseHealth::Unsupported(_))
                    | Some(crate::application::service::hardware::mouse::MouseHealth::Disabled)
            ),
            _ => true,
        }
    }

    fn ui_sense(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let view = self.sense_view();
        let mut page_actions = Vec::new();
        {
            let mut ctx = crate::interfaces::ui::pages::sense::SenseCtx {
                view: &view,
                cfg: &mut self.cfg.sense,
                actions: &mut page_actions,
                compact: self.compact,
            };
            match self.tab {
                Tab::Policy => crate::interfaces::ui::pages::sense::policy::ui(&mut ctx, ui),
                _ => crate::interfaces::ui::pages::sense::monitor::ui(&mut ctx, ui),
            }
        }
        self.run_page_actions(page_actions, actions);
    }

    fn ui_hardware(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let view = self.hardware_view();
        let mut page_actions = Vec::new();
        let applying = self.aura_apply_rx.is_some();
        let keyboard_applying = self.keyboard_apply_rx.is_some();
        let mouse_applying = self.mouse_apply_rx.is_some();
        {
            let mut ctx = crate::interfaces::ui::pages::hardware::HwCtx {
                view: &view,
                cfg: &mut self.cfg.armoury,
                actions: &mut page_actions,
                compact: self.compact,
                applying,
                apply_msg: self.aura_apply_msg.clone(),
                keyboard_applying,
                keyboard_apply_msg: self.keyboard_apply_msg.clone(),
                mouse_applying,
                mouse_apply_msg: self.mouse_apply_msg.clone(),
            };
            match self.tab {
                Tab::Dashboard => {
                    crate::interfaces::ui::pages::hardware::dashboard::ui(&mut ctx, ui)
                }
                Tab::Devices => crate::interfaces::ui::pages::hardware::devices::ui(&mut ctx, ui),
                Tab::Keyboard => crate::interfaces::ui::pages::hardware::keyboard::ui(&mut ctx, ui),
                Tab::Mouse => crate::interfaces::ui::pages::hardware::mouse::ui(&mut ctx, ui),
                Tab::Lighting => crate::interfaces::ui::pages::hardware::lighting::ui(&mut ctx, ui),
                Tab::Fan => crate::interfaces::ui::pages::hardware::fan::ui(&mut ctx, ui),
                Tab::AduGuard => {
                    crate::interfaces::ui::pages::hardware::adu_guard::ui(&mut ctx, ui)
                }
                _ => {}
            }
        }
        self.run_page_actions(page_actions, actions);
    }

    fn ui_media(
        &mut self,
        ui: &mut egui::Ui,
        actions: &mut Vec<Action>,
        kind: crate::application::service::media::Kind,
    ) {
        let lib = self.media_lib.clone().unwrap_or_default();
        let mut page_actions = Vec::new();
        {
            let mut ctx = crate::interfaces::ui::pages::media::MediaCtx {
                kind,
                cfg: &mut self.cfg.media,
                lib: &lib,
                state: &self.media_state,
                selected: self.media_selected.get(kind),
                playing_id: if self.media_kind == kind {
                    self.media_playing
                } else {
                    None
                },
                actions: &mut page_actions,
                compact: self.compact,
                scanning: self.media_scan_rx.is_some(),
                mpv_ready: crate::application::service::media::available(),
                error: self.media_error.clone(),
                source: match kind {
                    crate::application::service::media::Kind::Audio => {
                        if self.media_state.source.is_empty() {
                            "本地音乐"
                        } else {
                            self.media_state.source.as_str()
                        }
                    }
                    crate::application::service::media::Kind::Video => "本地视频",
                },
            };
            match kind {
                crate::application::service::media::Kind::Audio => {
                    crate::interfaces::ui::pages::media::music::ui(&mut ctx, ui)
                }
                crate::application::service::media::Kind::Video => {
                    crate::interfaces::ui::pages::media::video::ui(&mut ctx, ui)
                }
            }
        }
        for a in page_actions {
            actions.push(Action::Media(a));
        }
    }

    fn ui_music_library(&mut self, ui: &mut egui::Ui) {
        use crate::interfaces::ui::pages::media::library::LibraryCtx;
        self.music_library.ensure_loaded();
        let mut page_actions = Vec::new();
        let mut cover_requests = Vec::new();
        {
            let mut ctx = LibraryCtx {
                lib: &self.music_library,
                state: &self.library_state,
                covers: &self.music_covers,
                compact: self.compact,
                mpv_ready: crate::application::service::media::available(),
                actions: &mut page_actions,
                cover_requests: &mut cover_requests,
            };
            crate::interfaces::ui::pages::media::library::ui(&mut ctx, ui);
        }
        for (url, referer) in cover_requests {
            if !self.music_covers.contains_key(&url) && !self.music_cover_worker.is_requested(&url)
            {
                self.music_cover_worker.request(&url, &referer);
            }
        }
        for action in page_actions {
            self.run_music_library_action(ui.ctx(), action);
        }
    }

    fn run_music_library_action(
        &mut self,
        ctx: &egui::Context,
        action: crate::interfaces::ui::pages::media::library::MusicLibraryAction,
    ) {
        use crate::interfaces::ui::pages::media::library::MusicLibraryAction;
        match action {
            MusicLibraryAction::SelectGroup(index) => {
                self.music_library.select_group(index);
                self.status = "正在加载分类歌曲…".to_string();
                ctx.request_repaint();
            }
            MusicLibraryAction::SelectTag(tag) => {
                self.music_library.select_tag(&tag);
                self.status = "正在加载分类歌曲…".to_string();
                ctx.request_repaint();
            }
            MusicLibraryAction::SetView(view) => {
                self.music_library.view = view;
                ctx.request_repaint();
            }
            MusicLibraryAction::Refresh => {
                self.music_library.refresh();
                self.status = "正在刷新音乐库…".to_string();
                ctx.request_repaint();
            }
            MusicLibraryAction::SearchInput(text) => {
                self.music_library.search.keyword = text;
            }
            MusicLibraryAction::SubmitSearch => {
                let keyword = self.music_library.search.keyword.clone();
                if keyword.trim().is_empty() {
                    self.status = "请输入歌名或歌手再搜歌".to_string();
                } else {
                    self.music_library.search_keyword(&keyword);
                    self.status = "正在全渠道搜歌…".to_string();
                    ctx.request_repaint();
                }
            }
            MusicLibraryAction::Play(index) => {
                if let Some(song) = self.music_library.song_at(index) {
                    self.music_library.start_play(song);
                    self.status = "正在获取免费播放地址…".to_string();
                    ctx.request_repaint();
                }
            }
            MusicLibraryAction::SearchSong(index) => {
                if let Some(song) = self.music_library.song_at(index) {
                    self.music_library.search_song(&song);
                    self.status = format!("正在全渠道搜歌：{}", song.title);
                    ctx.request_repaint();
                }
            }
            MusicLibraryAction::PlaySearch(index) => {
                if self.music_library.start_search_play(index).is_some() {
                    self.status = "正在获取免费播放地址…".to_string();
                    ctx.request_repaint();
                }
            }
            MusicLibraryAction::CloseSearch => {
                self.music_library.close_search();
            }
            MusicLibraryAction::Toggle => {
                self.stop_live_for_local_media();
                if let Some(m) = self.library_mpv.as_mut() {
                    if let Err(error) = m.toggle_pause() {
                        self.music_library.play_error = Some(error);
                    }
                } else if let Some(song) = self.music_library.current.clone() {
                    self.music_library.start_play(song);
                    ctx.request_repaint();
                }
                self.sync_library_state();
            }
            MusicLibraryAction::Prev => self.musiclib_step(ctx, -1),
            MusicLibraryAction::Next => self.musiclib_step(ctx, 1),
            MusicLibraryAction::Stop => self.stop_library_playback(),
            MusicLibraryAction::Seek(time) => {
                if let Some(m) = self.library_mpv.as_mut() {
                    if let Err(error) = m.seek(time) {
                        self.music_library.play_error = Some(error);
                    }
                }
                self.sync_library_state();
            }
            MusicLibraryAction::Volume(volume) => {
                self.cfg.media.set_library_volume(volume);
                if let Some(m) = self.library_mpv.as_mut() {
                    let _ = m.set_volume(volume);
                }
                self.sync_library_state();
            }
            MusicLibraryAction::Mute => {
                if let Some(m) = self.library_mpv.as_mut() {
                    let _ = m.toggle_mute();
                }
                self.sync_library_state();
            }
        }
    }

    /// 每帧消费音乐库后台任务结果。
    fn tick_music_library(&mut self, ctx: &egui::Context) {
        for event in self.music_library.poll() {
            match event {
                crate::application::service::media::musiclib::Event::CategoriesLoaded => {
                    self.status = "音乐库分类已更新".to_string();
                    ctx.request_repaint();
                }
                crate::application::service::media::musiclib::Event::SongsLoaded => {
                    self.status = format!(
                        "音乐库：{} · {} 首免费歌曲",
                        self.music_library.active_tag_name(),
                        self.music_library.songs.len()
                    );
                    ctx.request_repaint();
                }
                crate::application::service::media::musiclib::Event::SearchLoaded { count } => {
                    self.status = format!("全渠道搜歌：找到 {count} 个可播放版本");
                    ctx.request_repaint();
                }
                crate::application::service::media::musiclib::Event::SearchFailed { error } => {
                    self.status = format!("全渠道搜歌失败：{error}");
                    ctx.request_repaint();
                }
                crate::application::service::media::musiclib::Event::PlayReady { song, url } => {
                    self.begin_library_play(ctx, song, url);
                }
                crate::application::service::media::musiclib::Event::PlayFailed {
                    error, ..
                } => {
                    self.status = format!("音乐库：{error}");
                    ctx.request_repaint();
                }
            }
        }
        self.poll_music_covers(ctx);

        if let Some(result) = self
            .library_start_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.library_start_rx = None;
            match result {
                Ok(mut player) => {
                    if let Some((song, url)) = self.library_pending.take() {
                        let title = song.display_title();
                        match player.play_url(
                            &url,
                            &title,
                            crate::application::service::media::musiclib::MUSIC_LIBRARY_SOURCE,
                        ) {
                            Ok(()) => {
                                self.music_library.mark_playing(song.clone());
                                self.status = format!("正在播放：{}", song.title);
                            }
                            Err(error) => {
                                self.music_library.play_error = Some(error.clone());
                                self.status = format!("音乐库：{error}");
                            }
                        }
                    }
                    self.library_mpv = Some(player);
                    self.sync_library_state();
                    ctx.request_repaint();
                }
                Err(error) => {
                    self.library_pending = None;
                    self.music_library.play_error = Some(error.clone());
                    self.status = format!("音乐库播放器不可用：{error}");
                }
            }
        }

        self.sync_library_state();
        let ended = self
            .library_mpv
            .as_mut()
            .map(|player| player.take_ended())
            .unwrap_or(false);
        if ended {
            self.musiclib_step(ctx, 1);
        }
        let running = self
            .library_mpv
            .as_mut()
            .map(|player| player.is_running())
            .unwrap_or(false);
        if library_player_may_reset(
            running,
            self.library_start_rx.is_some(),
            self.library_pending.is_some(),
            self.music_library.pending_play.is_some(),
            self.music_library.play_error.is_some(),
        ) {
            self.library_mpv = None;
            self.library_state = crate::application::service::media::State::default();
            self.music_library.clear_playback();
        }
        if self.music_library.loading_categories
            || self.music_library.loading_songs
            || self.music_library.refining
            || self.music_library.pending_play.is_some()
            || self.library_start_rx.is_some()
            || self.library_pending.is_some()
            || self.music_library.search.loading
        {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn poll_music_covers(&mut self, ctx: &egui::Context) {
        for (url, thumb) in self.music_cover_worker.poll() {
            match thumb {
                Some(thumb) => {
                    let image = ColorImage::from_rgba_unmultiplied([thumb.w, thumb.h], &thumb.rgba);
                    let texture = ctx.load_texture(
                        format!("music-cover:{url}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    if !self.music_covers.contains_key(&url) {
                        self.music_cover_order.push(url.clone());
                    }
                    self.music_covers.insert(url, Some(texture));
                }
                None => {
                    if !self.music_covers.contains_key(&url) {
                        self.music_cover_order.push(url.clone());
                    }
                    self.music_covers.insert(url, None);
                }
            }
        }
        self.enforce_music_cover_cap();
    }

    fn enforce_music_cover_cap(&mut self) {
        const MUSIC_COVER_CAP: usize = 150;
        if self.music_cover_order.len() <= MUSIC_COVER_CAP {
            return;
        }
        let extra = self.music_cover_order.len() - MUSIC_COVER_CAP;
        let evicted: Vec<String> = self.music_cover_order.drain(0..extra).collect();
        for key in evicted {
            self.music_covers.remove(&key);
            self.music_cover_worker.forget(&key);
        }
    }

    fn begin_library_play(
        &mut self,
        ctx: &egui::Context,
        song: crate::application::service::media::musiclib::Song,
        url: String,
    ) {
        self.stop_live_for_local_media();
        self.stop_media();
        self.music_library.play_error = None;
        if self.library_mpv.is_none() {
            if let Some(old) = self.library_mpv.take() {
                drop(old);
            }
            self.library_start_rx = None;
            let (tx, rx) = std::sync::mpsc::channel();
            let volume = self.cfg.media.library_volume();
            std::thread::spawn(move || {
                let mut result = crate::application::service::media::Mpv::start(false);
                if let Ok(player) = result.as_mut() {
                    let _ = player.set_volume(volume);
                }
                let _ = tx.send(result);
            });
            self.library_start_rx = Some(rx);
            self.library_pending = Some((song, url));
            self.status = "正在准备音乐库播放器…".to_string();
            ctx.request_repaint();
            return;
        }
        self.play_library_now(song, url);
    }

    fn play_library_now(
        &mut self,
        song: crate::application::service::media::musiclib::Song,
        url: String,
    ) {
        let title = song.display_title();
        let Some(player) = self.library_mpv.as_mut() else {
            self.music_library.play_error = Some("播放器尚未就绪".to_string());
            return;
        };
        if let Err(error) = player.play_url(
            &url,
            &title,
            crate::application::service::media::musiclib::MUSIC_LIBRARY_SOURCE,
        ) {
            self.music_library.play_error = Some(error.clone());
            return;
        }
        self.music_library.mark_playing(song.clone());
        self.status = format!("正在播放：{}", song.title);
        self.sync_library_state();
    }

    fn musiclib_step(&mut self, ctx: &egui::Context, step: isize) {
        let repeat = self.cfg.media.library_repeat();
        if let Some(song) = self.music_library.step_target(step, repeat) {
            self.music_library.start_play(song);
            self.status = "正在获取免费播放地址…".to_string();
            ctx.request_repaint();
        } else if self.music_library.current.is_none() && !self.music_library.songs.is_empty() {
            let song = if step < 0 {
                self.music_library.songs.last().cloned()
            } else {
                self.music_library.songs.first().cloned()
            };
            if let Some(song) = song {
                self.music_library.start_play(song);
                self.status = "正在获取免费播放地址…".to_string();
                ctx.request_repaint();
            }
        } else if step > 0 {
            self.status = "音乐库已播放到列表末尾".to_string();
        }
    }

    fn sync_library_state(&mut self) {
        if let Some(player) = self.library_mpv.as_mut() {
            player.poll();
            self.library_state = player.state.clone();
        }
    }

    fn stop_library_playback(&mut self) {
        if let Some(player) = self.library_mpv.as_mut() {
            let _ = player.stop();
        }
        self.library_mpv = None;
        self.library_start_rx = None;
        self.library_pending = None;
        self.library_state = crate::application::service::media::State::default();
        self.music_library.clear_playback();
        self.status = "音乐库：已停止".to_string();
    }

    fn stop_media(&mut self) {
        if let Some(m) = self.media_mpv.as_mut() {
            let _ = m.stop();
        }
        self.media_mpv = None;
        self.media_start_rx = None;
        self.media_pending = None;
        self.media_start_fullscreen = false;
        self.media_playing = None;
        self.media_state = crate::application::service::media::State::default();
        self.sync_media_state();
    }

    fn ui_live(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let snapshot = self.live.snapshot();
        let mut page_actions = Vec::new();
        crate::interfaces::ui::pages::live::ui(
            ui,
            &snapshot,
            self.live.channels(),
            &mut self.live_ui,
            &mut page_actions,
            self.compact,
        );
        actions.extend(page_actions.into_iter().map(Action::Live));
    }

    fn run_live_action(&mut self, action: crate::interfaces::ui::pages::live::LiveAction) {
        use crate::interfaces::ui::pages::live::LiveAction;
        match action {
            LiveAction::Play(pid) => {
                // 电视直播与本地媒体都使用独立 mpv 窗口；开始新的直播前
                // 收掉本地媒体，避免两路声音同时播放。
                self.stop_media();
                self.stop_library_playback();
                self.live_ui.selected_pid = Some(pid.clone());
                self.live.play(&pid);
                let name = self
                    .live
                    .channel(&pid)
                    .map(|channel| channel.name.as_str())
                    .unwrap_or("频道");
                self.status = format!("正在连接「{name}」官方直播…");
            }
            LiveAction::Switch(pid) => {
                self.live_ui.selected_pid = Some(pid.clone());
                self.live.switch_channel(&pid);
                let name = self
                    .live
                    .channel(&pid)
                    .map(|channel| channel.name.as_str())
                    .unwrap_or("频道");
                self.status = format!("正在切换到「{name}」…");
            }
            LiveAction::Quality(definition) => {
                self.live.set_quality(&definition);
                self.status = format!("正在切换清晰度（{definition}）…");
            }
            LiveAction::Stop => {
                self.live.stop();
                self.status = "电视直播已停止".to_string();
            }
            LiveAction::Fullscreen => self.live.set_fullscreen(true),
            LiveAction::Windowed => self.live.set_fullscreen(false),
            LiveAction::Volume(volume) => self.live.set_volume(volume as f64),
            LiveAction::ToggleMute => self.live.toggle_mute(),
        }
    }

    /// 本地媒体开始播放 / 恢复时结束直播，避免两路声音重叠。
    fn stop_live_for_local_media(&mut self) {
        if self.live.snapshot().active() {
            self.live.stop();
            self.status = "已停止电视直播，切换为本地媒体".to_string();
        }
    }

    fn run_media_action(
        &mut self,
        ctx: &egui::Context,
        action: crate::interfaces::ui::pages::media::MediaAction,
    ) {
        use crate::interfaces::ui::pages::media::MediaAction;
        match action {
            MediaAction::PickFolder(kind) => {
                #[cfg(not(target_os = "android"))]
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    let list = media_dirs_mut(&mut self.cfg.media, kind);
                    if !list.contains(&dir) {
                        list.push(dir);
                    }
                    self.media_scanned = false;
                    self.scan_media(kind);
                    self.cfg.save();
                }
                if cfg!(target_os = "android") {
                    self.media_error = Some("移动端请使用系统文件选择器打开媒体".to_string());
                }
            }
            MediaAction::RemoveFolder(kind, idx) => {
                let list = media_dirs_mut(&mut self.cfg.media, kind);
                if idx < list.len() {
                    list.remove(idx);
                }
                self.media_scanned = false;
                self.scan_media(kind);
                self.cfg.save();
            }
            MediaAction::Rescan(kind) => {
                self.media_scanned = true;
                self.scan_media(kind);
            }
            MediaAction::Play(kind, id) => {
                self.stop_live_for_local_media();
                self.media_play(ctx, kind, id);
            }
            MediaAction::Toggle => {
                self.stop_live_for_local_media();
                if let Some(m) = self.media_mpv.as_mut() {
                    if let Err(e) = m.toggle_pause() {
                        self.media_error = Some(e);
                    }
                } else if let Some(id) = self.media_selected.get(self.media_kind) {
                    self.media_play(ctx, self.media_kind, id);
                }
                self.sync_media_state();
            }
            MediaAction::Next => self.media_step(ctx, 1),
            MediaAction::Prev => self.media_step(ctx, -1),
            MediaAction::Seek(t) => {
                if let Some(m) = self.media_mpv.as_mut() {
                    if let Err(e) = m.seek(t) {
                        self.media_error = Some(e);
                    }
                }
                self.sync_media_state();
            }
            MediaAction::Volume(kind, v) => {
                self.cfg.media.set_volume_for(kind, v);
                // 只把音量发给正在播放、且属于同一分区的播放器实例。
                if self.media_kind == kind {
                    if let Some(m) = self.media_mpv.as_mut() {
                        let _ = m.set_volume(v);
                    }
                }
                self.sync_media_state();
            }
            MediaAction::Mute(kind) => {
                if self.media_kind == kind {
                    if let Some(m) = self.media_mpv.as_mut() {
                        let _ = m.toggle_mute();
                    }
                }
                self.sync_media_state();
            }
            MediaAction::Stop => {
                // 停止即回收 mpv，避免空闲进程驻留、下次视频窗口延迟弹出。
                self.stop_media();
            }
            MediaAction::Save => self.cfg.save(),
            MediaAction::OpenMedia(kind, id) => {
                if let Some(t) = self.media_track(kind, id) {
                    open_path(&t.path);
                }
            }
            MediaAction::Reveal(kind, id) => {
                if let Some(t) = self.media_track(kind, id) {
                    #[cfg(windows)]
                    {
                        let _ = std::process::Command::new("explorer")
                            .arg(format!("/select,{}", t.path.display()))
                            .spawn();
                    }
                    #[cfg(target_os = "macos")]
                    {
                        let _ = std::process::Command::new("open")
                            .arg("-R")
                            .arg(&t.path)
                            .spawn();
                    }
                    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
                    {
                        if let Some(parent) = t.path.parent() {
                            open_path(parent);
                        }
                    }
                }
            }
            MediaAction::Fullscreen => {
                self.stop_live_for_local_media();
                if self.media_kind == crate::application::service::media::Kind::Video {
                    if let Some(m) = self.media_mpv.as_mut() {
                        let _ = m.toggle_fullscreen();
                        return;
                    }
                }
                let id = self
                    .media_selected
                    .get(crate::application::service::media::Kind::Video)
                    .or_else(|| {
                        self.media_lib
                            .as_ref()
                            .and_then(|lib| lib.video.first().map(|t| t.id))
                    });
                if let Some(id) = id {
                    // 没有视频播放器（或当前是音乐实例）：新建视频实例，就绪后全屏。
                    if let Some(m) = self.media_mpv.take() {
                        drop(m);
                    }
                    self.media_start_rx = None;
                    self.media_pending = None;
                    self.media_start_fullscreen = true;
                    self.media_play(ctx, crate::application::service::media::Kind::Video, id);
                } else {
                    self.media_error = Some("请先添加视频文件夹并选择要播放的视频".to_string());
                }
            }
        }
    }

    fn scan_media(&mut self, _kind: crate::application::service::media::Kind) {
        self.media_scanned = true;
        let audio = self.cfg.media.music_dirs.clone();
        let video = self.cfg.media.video_dirs.clone();
        if audio.is_empty() && video.is_empty() {
            self.media_lib = Some(crate::application::service::media::Library::default());
            self.media_scan_rx = None;
            self.media_error = None;
            return;
        }
        self.media_scan_rx = Some(crate::application::service::media::scan_libraries_async(
            audio, video,
        ));
        self.media_error = None;
    }

    fn media_track(
        &self,
        kind: crate::application::service::media::Kind,
        id: u64,
    ) -> Option<crate::application::service::media::Track> {
        self.media_lib
            .as_ref()?
            .tracks(kind)
            .iter()
            .find(|t| t.id == id)
            .cloned()
    }

    fn media_play(
        &mut self,
        ctx: &egui::Context,
        kind: crate::application::service::media::Kind,
        id: u64,
    ) {
        let Some(track) = self.media_track(kind, id) else {
            self.media_error = Some("媒体文件已不在列表中，请重新扫描".to_string());
            return;
        };
        self.stop_library_playback();
        self.media_selected.set(kind, Some(id));
        if self.media_mpv.is_none() || self.media_kind != kind {
            if self.media_start_rx.is_none() {
                let (tx, rx) = std::sync::mpsc::channel();
                let volume = self.cfg.media.volume_for(kind);
                let video = kind == crate::application::service::media::Kind::Video;
                std::thread::spawn(move || {
                    let mut result = crate::application::service::media::Mpv::start(video);
                    if let Ok(m) = result.as_mut() {
                        let _ = m.set_volume(volume);
                    }
                    let _ = tx.send(result);
                });
                self.media_start_rx = Some(rx);
                self.media_pending = Some((kind, id));
                self.media_kind = kind;
                self.media_error = None;
                self.status = "正在准备播放器…".to_string();
                ctx.request_repaint();
            }
            return;
        }
        if let Some(m) = self.media_mpv.as_mut() {
            if let Err(e) = m.play(&track.path) {
                self.media_error = Some(e);
                return;
            }
            m.set_source(match kind {
                crate::application::service::media::Kind::Audio => "本地音乐",
                crate::application::service::media::Kind::Video => "本地视频",
            });
        }
        self.media_playing = Some(id);
        self.media_error = None;
        self.status = format!("正在播放：{}", track.title);
        self.sync_media_state();
        ctx.request_repaint();
    }

    fn media_step(&mut self, ctx: &egui::Context, step: isize) {
        let kind = self.media_kind;
        let list = self
            .media_lib
            .as_ref()
            .map(|l| l.tracks(kind).to_vec())
            .unwrap_or_default();
        let cur = self
            .media_playing
            .and_then(|id| list.iter().position(|t| t.id == id));
        if let Some(i) = crate::application::service::media::next_index(
            list.len(),
            cur,
            step,
            self.cfg.media.repeat_for(kind),
        ) {
            self.media_play(ctx, kind, list[i].id);
        }
    }

    /// 媒体页首次打开时自动扫描；之后的扫描由按钮触发。
    fn ensure_media_scanned(&mut self, kind: crate::application::service::media::Kind) {
        if self.media_scanned || self.media_scan_rx.is_some() {
            return;
        }
        self.media_scanned = true;
        self.scan_media(kind);
    }

    fn sync_media_state(&mut self) {
        if let Some(m) = self.media_mpv.as_mut() {
            m.poll();
            self.media_state = m.state.clone();
        }
    }

    /// 每帧消费后台扫描 / mpv 启动结果；播放器结束后自动切下一项。
    fn tick_media(&mut self, ctx: &egui::Context) {
        if let Some(lib) = self
            .media_scan_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.media_scan_rx = None;
            self.media_selected.audio = self
                .media_selected
                .audio
                .filter(|id| lib.audio.iter().any(|t| t.id == *id))
                .or_else(|| lib.audio.first().map(|t| t.id));
            self.media_selected.video = self
                .media_selected
                .video
                .filter(|id| lib.video.iter().any(|t| t.id == *id))
                .or_else(|| lib.video.first().map(|t| t.id));
            self.status = format!(
                "媒体库已更新：音乐 {} · 视频 {}",
                lib.audio.len(),
                lib.video.len()
            );
            self.media_lib = Some(lib);
        }

        if let Some(res) = self
            .media_start_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.media_start_rx = None;
            match res {
                Ok(m) => {
                    self.media_mpv = Some(m);
                    self.sync_media_state();
                    if let Some((kind, id)) = self.media_pending.take() {
                        self.media_play(ctx, kind, id);
                        if self.media_start_fullscreen
                            && kind == crate::application::service::media::Kind::Video
                        {
                            self.media_start_fullscreen = false;
                            if let Some(m) = self.media_mpv.as_mut() {
                                let _ = m.toggle_fullscreen();
                            }
                        } else {
                            self.media_start_fullscreen = false;
                        }
                    }
                    // 让隐藏到托盘时也能继续播放 / 更新进度。
                    ctx.request_repaint();
                }
                Err(e) => {
                    self.media_pending = None;
                    self.media_start_fullscreen = false;
                    self.media_error = Some(e.clone());
                    self.status = format!("播放器不可用：{e}");
                }
            }
        }

        self.sync_media_state();
        let ended = self
            .media_mpv
            .as_mut()
            .map(|m| m.take_ended())
            .unwrap_or(false);
        let running = self
            .media_mpv
            .as_mut()
            .map(|m| m.is_running())
            .unwrap_or(false);
        if ended {
            self.media_step(ctx, 1);
        } else if !running && self.media_start_rx.is_none() {
            self.media_mpv = None;
            self.media_playing = None;
            self.media_state = crate::application::service::media::State::default();
        }
    }

    fn tick_live(&mut self, ctx: &egui::Context) {
        let before = self.live.snapshot();
        self.live.tick();
        let after = self.live.snapshot();
        let channel_changed = before.channel.as_ref().map(|channel| &channel.pid)
            != after.channel.as_ref().map(|channel| &channel.pid);
        if channel_changed && after.active() {
            let name = after
                .channel
                .as_ref()
                .map(|channel| channel.name.as_str())
                .unwrap_or("频道");
            if let Some(channel) = after.channel.as_ref() {
                self.live_ui.selected_pid = Some(channel.pid.clone());
            }
            self.status = format!("正在切换到「{name}」…");
        }
        if after.busy && !before.busy {
            self.status = "正在切换清晰度，当前画面会保持到新流就绪…".to_string();
        }
        if before.phase != after.phase {
            let name = after
                .channel
                .as_ref()
                .map(|channel| channel.name.as_str())
                .unwrap_or("频道");
            match after.phase {
                crate::application::service::live::LivePhase::StartingPlayer => {
                    self.status = format!("「{name}」鉴权完成，正在启动 mpv…");
                }
                crate::application::service::live::LivePhase::Playing => {
                    self.status = format!("正在播放「{name}」（独立 mpv 窗口）");
                }
                crate::application::service::live::LivePhase::Official => {
                    self.status = format!("「{name}」正在官方播放器中播放");
                }
                crate::application::service::live::LivePhase::Stopped => {
                    self.status = "电视直播已结束".to_string();
                }
                crate::application::service::live::LivePhase::Failed => {
                    self.status = format!(
                        "电视直播失败：{}",
                        after.error.as_deref().unwrap_or("未知错误")
                    );
                }
                _ => {}
            }
        }
        if after.active() {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
    }

    /// 页面只发「意图」，真正涉及硬件 / 线程 / 系统调用的动作在这里做。
    fn run_page_actions(&mut self, page: Vec<PageAction>, actions: &mut Vec<Action>) {
        for a in page {
            match a {
                PageAction::SetDark(dark) => {
                    self.cfg.theme = if dark { 1 } else { 0 };
                }
                PageAction::Save => {
                    self.cfg.save();
                    self.adu_guard
                        .update_cfg(self.cfg.armoury.adu_guard.clone());
                    self.status = "配置已保存".to_string();
                }
                PageAction::ApplyAura => {
                    if self.aura_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        self.aura_apply_rx = Some(
                            crate::application::service::hardware::aura::apply_async(cfg),
                        );
                        self.aura_apply_pending = false;
                        self.aura_apply_msg = None;
                        self.status = "正在下发灯效（Aura 提交约 10 秒）".to_string();
                    } else {
                        self.aura_apply_pending = true;
                        self.status = "已有下发任务，完成后再按最新配置重发".to_string();
                    }
                }
                PageAction::RefreshHardware => {
                    if let Some(w) = self.armoury.as_ref() {
                        w.request_refresh();
                    }
                    self.adu_guard.request_check();
                }
                PageAction::ApplyKeyboardLighting => {
                    if self.keyboard_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::keyboard::apply_lighting(
                                    &cfg,
                                ),
                            );
                        });
                        self.keyboard_apply_rx = Some(rx);
                        self.keyboard_apply_msg = None;
                        self.status = "正在下发键盘灯效…".to_string();
                    } else {
                        self.status = "键盘下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyKeyboardPerformance => {
                    if self.keyboard_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::keyboard::apply_performance(
                                    &cfg,
                                ),
                            );
                        });
                        self.keyboard_apply_rx = Some(rx);
                        self.keyboard_apply_msg = None;
                        self.status = "正在下发键盘按键功能…".to_string();
                    } else {
                        self.status = "键盘下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyKeyboardDotLight => {
                    if self.keyboard_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::keyboard::apply_dot_light(
                                    &cfg,
                                ),
                            );
                        });
                        self.keyboard_apply_rx = Some(rx);
                        self.keyboard_apply_msg = None;
                        self.status = "正在下发键盘点阵屏…".to_string();
                    } else {
                        self.status = "键盘下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyKeyboardMacros => {
                    if self.keyboard_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::keyboard::apply_macros(&cfg),
                            );
                        });
                        self.keyboard_apply_rx = Some(rx);
                        self.keyboard_apply_msg = None;
                        self.status = "正在写入键盘宏（写入前已备份本地宏定义）…".to_string();
                    } else {
                        self.status = "键盘下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyKeyboardKeymap {
                    layer,
                    index,
                    binding,
                } => {
                    if self.keyboard_apply_rx.is_none() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::keyboard::apply_keymap(
                                    layer, index, &binding,
                                ),
                            );
                        });
                        self.keyboard_apply_rx = Some(rx);
                        self.keyboard_apply_msg = None;
                        self.status = "正在写入键盘键位（写入前已备份原矩阵）…".to_string();
                    } else {
                        self.status = "键盘下发任务尚未完成".to_string();
                    }
                }
                PageAction::ResetKeyboardFactory => {
                    if self.keyboard_apply_rx.is_none() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(crate::application::service::hardware::keyboard::apply_factory_reset());
                        });
                        self.keyboard_apply_rx = Some(rx);
                        self.keyboard_apply_msg = None;
                        self.keyboard_reset_pending = true;
                        self.status =
                            "正在恢复键盘出厂设置（0x31 复位，键盘可能短暂离线）…".to_string();
                    } else {
                        self.status = "键盘下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyMouseDpi => {
                    if self.mouse_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::mouse::apply_dpi(&cfg),
                            );
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.status = "正在下发鼠标 DPI 与档位颜色…".to_string();
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyMouseLighting => {
                    if self.mouse_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::mouse::apply_lighting(&cfg),
                            );
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.status = "正在下发鼠标灯效…".to_string();
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyMousePerformance => {
                    if self.mouse_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::mouse::apply_performance(
                                    &cfg,
                                ),
                            );
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.status = "正在下发鼠标回报率与 X/Y 灵敏度…".to_string();
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyMouseMatrix => {
                    if self.mouse_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::mouse::apply_matrix(&cfg),
                            );
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.status = "正在写入鼠标按键矩阵…".to_string();
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyMouseProfile(profile) => {
                    if self.mouse_apply_rx.is_none() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::mouse::apply_profile(
                                    profile,
                                ),
                            );
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.status = format!("正在切换鼠标设备配置 {profile}…");
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::ApplyMouseOs => {
                    if self.mouse_apply_rx.is_none() {
                        let cfg = self.cfg.armoury.clone();
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx
                                .send(crate::application::service::hardware::mouse::apply_os(&cfg));
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.status = "正在写入 Windows 鼠标设置…".to_string();
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::ResetMouseFactory => {
                    if self.mouse_apply_rx.is_none() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(
                                crate::application::service::hardware::mouse::apply_factory_reset(),
                            );
                        });
                        self.mouse_apply_rx = Some(rx);
                        self.mouse_apply_msg = None;
                        self.mouse_reset_pending = true;
                        self.status = "正在恢复鼠标出厂设置（官方默认配置）…".to_string();
                    } else {
                        self.status = "鼠标下发任务尚未完成".to_string();
                    }
                }
                PageAction::LockNow => {
                    let now = Instant::now();
                    let effects = self.sense.step(
                        now,
                        &crate::application::service::sense::SenseEvent::ManualLock,
                        &self.cfg.sense,
                    );
                    self.handle_sense_effects(effects);
                    self.sense_next_verify = now + Duration::from_secs(1);
                }
                PageAction::StillHere => {
                    let now = Instant::now();
                    let effects = self.sense.step(
                        now,
                        &crate::application::service::sense::SenseEvent::ManualPresent,
                        &self.cfg.sense,
                    );
                    self.handle_sense_effects(effects);
                    self.sense_next_verify = now + self.sense_verify_interval();
                    self.sense_verify_failures = 0;
                }
                PageAction::WakeScreen => match crate::application::service::sense::wake_screen() {
                    Ok(()) => self.status = "已唤醒屏幕".to_string(),
                    Err(e) => self.status = e,
                },
                PageAction::ManageFaces => {
                    self.tab = Tab::Policy;
                    self.nav_from_mobile = true;
                    self.status = "在「授权人脸」卡片中录入或删除本地人脸".to_string();
                }
                PageAction::StartFaceEnroll(name) => {
                    self.begin_face_enroll(name);
                }
                PageAction::CancelFaceEnroll => {
                    if let Some(cam) = self.sense_cam.as_ref() {
                        cam.cancel_enroll();
                    }
                    self.sense_enroll = None;
                    self.sense_pending_enroll = None;
                    self.status = "已取消人脸录入".to_string();
                }
                PageAction::DeleteFace(name) => {
                    let result = self
                        .sense_gallery
                        .write()
                        .map_err(|_| "人脸库锁失效".to_string())
                        .and_then(|mut g| {
                            let removed = g.remove_name(&name);
                            if removed > 0 {
                                g.save()?;
                                Ok(removed)
                            } else {
                                Ok(0)
                            }
                        });
                    match result {
                        Ok(removed) if removed > 0 => {
                            self.sync_face_config();
                            self.push_sense_event(format!("已删除本地人脸：{name}（双模型）"));
                            self.status = format!("已删除「{name}」的 128 / 512 双模型档案");
                        }
                        Ok(_) => self.status = format!("没有找到「{name}」的人脸档案"),
                        Err(e) => self.status = format!("删除人脸失败：{e}"),
                    }
                }
                PageAction::OpenLockSettings => {
                    #[cfg(windows)]
                    open_url("ms-settings:signinoptions");
                    self.status = "已打开「登录选项」设置".to_string();
                }
                PageAction::RequestCameraPermission => {
                    if crate::infrastructure::platform::permissions::open_camera_privacy() {
                        self.status =
                            "已打开系统摄像头隐私设置；授权后回到本页即可重试".to_string();
                    } else {
                        self.status =
                            "当前系统没有可自动打开的摄像头授权页，请到系统隐私设置中授权"
                                .to_string();
                    }
                }
                PageAction::DownloadFaceModel(kind) => {
                    self.request_sense_model_download(kind);
                }
                PageAction::ImportFaceModel(kind) => {
                    self.import_sense_model(kind);
                }
                PageAction::DownloadSenseDependencies => {
                    self.request_all_sense_dependencies();
                }
                PageAction::SetSenseEnabled(on) => {
                    actions.push(Action::SetSenseEnabled(on));
                }
                PageAction::SetFaceModel(kind) => {
                    self.switch_sense_model(kind);
                }
                PageAction::RestartElevated => {
                    match crate::infrastructure::platform::elevate::relaunch_elevated() {
                        Ok(true) => {
                            self.exit_for_elevated_restart();
                        }
                        Ok(false) => {
                            self.status = "当前已经是管理员权限".to_string();
                        }
                        Err(error) => self.status = error,
                    }
                }
                PageAction::AduGuardCheckNow => {
                    self.adu_guard.request_check();
                    self.status = "正在检测 ADU.exe 句柄状态…".to_string();
                }
                PageAction::AduGuardKillNow(pid) => {
                    self.adu_guard.request_kill(pid);
                    self.status = match pid {
                        Some(p) => format!("正在强制结束 ADU.exe (PID {p})…"),
                        None => "正在强制结束 ADU.exe…".to_string(),
                    };
                }
                PageAction::AduGuardClearHistory => {
                    self.adu_guard.clear_history();
                    self.status = "已清空 ADU 强制结束记录".to_string();
                }
            }
        }
        let _ = actions;
    }

    /// 消化状态机副作用：锁屏 / 提示 / 日志 / 虚化。
    fn handle_sense_effects(
        &mut self,
        effects: Vec<crate::application::service::sense::SenseEffect>,
    ) {
        for e in effects {
            match e {
                crate::application::service::sense::SenseEffect::Lock => {
                    // 截图模式绝不能真的锁屏：`--shots` 是在用户桌面上跑的。
                    let app_lock =
                        self.cfg.sense.lock_mode == crate::infrastructure::config::LockMode::App;
                    let mut skipped_actions = Vec::new();
                    let actions: Vec<crate::infrastructure::config::LockAction> = if app_lock {
                        self.cfg
                            .sense
                            .lock_actions
                            .iter()
                            .copied()
                            .filter(|a| {
                                let skip = matches!(
                                    a,
                                    crate::infrastructure::config::LockAction::Lock
                                        | crate::infrastructure::config::LockAction::MonitorOff
                                        | crate::infrastructure::config::LockAction::Blur
                                );
                                if skip {
                                    skipped_actions.push(*a);
                                }
                                !skip
                            })
                            .collect()
                    } else {
                        self.cfg.sense.lock_actions.clone()
                    };
                    let results: Vec<_> = if self.shot.is_some() {
                        self.cfg
                            .sense
                            .lock_actions
                            .iter()
                            .map(|a| (*a, Ok(())))
                            .collect()
                    } else {
                        crate::application::service::sense::run_lock_actions(&actions)
                    };
                    let mut ok = Vec::new();
                    let mut err = Vec::new();
                    for (act, res) in results {
                        match res {
                            Ok(()) => ok.push(act.label()),
                            Err(m) => err.push(format!("{}：{m}", act.label())),
                        }
                    }
                    self.sense_stats.bump_lock();
                    let mode = if app_lock {
                        "应用锁屏"
                    } else {
                        "系统锁屏"
                    };
                    self.push_sense_event(if err.is_empty() {
                        if app_lock {
                            format!("{mode}已启用；已授权人脸返回可自动解锁")
                        } else {
                            format!("{mode}已启用（{}）", ok.join(" → "))
                        }
                    } else {
                        format!("锁定部分失败：{}", err.join("；"))
                    });
                    if skipped_actions
                        .contains(&crate::infrastructure::config::LockAction::MonitorOff)
                    {
                        self.push_sense_event(format!(
                            "应用锁屏已跳过「{}」：息屏会遮住识别画面；Win+L 会进入需 Windows 验证的安全桌面",
                            skipped_actions
                                .iter()
                                .map(|a| a.label())
                                .collect::<Vec<_>>()
                                .join("、")
                        ));
                    }
                    self.sense_lock_result = Some(if self.shot.is_some() {
                        "截图模式：已跳过实际锁屏".to_string()
                    } else if app_lock {
                        "应用锁屏已启用（非 Windows 安全桌面）".to_string()
                    } else if err.is_empty() {
                        format!("已执行：{}", ok.join(" → "))
                    } else {
                        err.join("；")
                    });
                    if app_lock && self.shot.is_none() {
                        self.sense_lock_apply = true;
                        if let Some(cam) = self.sense_cam.as_ref() {
                            cam.reset_tracking();
                        }
                    }
                    if !app_lock
                        && self
                            .cfg
                            .sense
                            .lock_actions
                            .contains(&crate::infrastructure::config::LockAction::Blur)
                    {
                        self.set_sense_blur(true);
                    }
                    // 锁定后为了能“人回来自动解锁”，按 1 秒重试；这不是解锁状态下的实时验证。
                    self.sense_next_verify = Instant::now() + Duration::from_secs(1);
                    self.sense_verify_failures = 0;
                }
                crate::application::service::sense::SenseEffect::EnterCountdown(secs) => {
                    self.sense_stats.bump_away();
                    self.push_sense_event(format!("离开判定，{secs} 秒后锁定"));
                }
                crate::application::service::sense::SenseEffect::CancelCountdown => {
                    self.push_sense_event("取消离开倒计时".to_string());
                    self.set_sense_blur(false);
                }
                crate::application::service::sense::SenseEffect::Unlock => {
                    let has_enrolled_faces = self
                        .sense_gallery
                        .read()
                        .map(|g| {
                            FaceModelKind::ALL.iter().any(|kind| {
                                crate::domain::sense::model::ready(*kind) && g.has_model(*kind)
                            })
                        })
                        .unwrap_or(false);
                    if !has_enrolled_faces {
                        self.push_sense_event(
                            "本地人脸库为空，已拒绝自动解锁；请先录入授权人脸".to_string(),
                        );
                        continue;
                    }
                    if let Some(cam) = self.sense_cam.as_ref() {
                        cam.reset_tracking();
                    }
                    self.sense_last_verify = Some(Instant::now());
                    self.sense_next_verify = Instant::now() + self.sense_verify_interval();
                    self.sense_verify_failures = 0;
                    match self.cfg.sense.lock_mode {
                        crate::infrastructure::config::LockMode::App => {
                            self.sense_stats.bump_unlock_hint();
                            // 先置位解锁，再做系统调用：即使点亮屏幕失败，下一帧
                            // 也必须退出应用锁屏，不能把人关在黑屏里。
                            self.sense_unlock_apply = true;
                            self.set_sense_blur(false);
                            let _ = crate::application::service::sense::wake_screen();
                            self.push_sense_event("识别到已授权本人：解除应用锁屏".to_string());
                        }
                        crate::infrastructure::config::LockMode::System => {
                            // 只点屏，不注入鼠标 / 键盘：否则 Windows 登录界面会被
                            // 顶到前台，看起来像“解锁时突然要求验证”。
                            let _ = crate::application::service::sense::wake_screen();
                            self.sense_next_verify = Instant::now() + Duration::from_secs(30);
                            self.push_sense_event(
                                "检测到授权人脸：已点亮屏幕；系统安全桌面仍需 Windows 认证，未模拟输入"
                                    .to_string(),
                            );
                        }
                    }
                }
                crate::application::service::sense::SenseEffect::BlurWallpaper(on) => {
                    self.set_sense_blur(on);
                }
                crate::application::service::sense::SenseEffect::Log(text) => {
                    if text.contains("陌生人") {
                        self.sense_stats.bump_stranger();
                    }
                    self.push_sense_event(text);
                }
            }
        }
    }

    fn push_sense_event(&mut self, text: String) {
        self.sense_events
            .insert(0, (crate::domain::sense::stats::clock(), text));
        self.sense_events.truncate(40);
    }

    /// 虚化 / 还原壁纸。图片处理在后台线程，UI 线程不阻塞。
    fn set_sense_blur(&mut self, on: bool) {
        if on == self.sense_blurred || self.sense_blur_rx.is_some() {
            return;
        }
        if on {
            let Some(cur) = wallpaper::current_wallpaper().filter(|p| p.is_file()) else {
                self.push_sense_event("找不到当前壁纸文件，跳过虚化".to_string());
                return;
            };
            self.sense_blur_restore = Some(cur.clone());
            self.sense_blur_rx = Some(crate::application::service::sense::blur::apply_async(cur));
            self.sense_blurred = true;
        } else {
            let Some(orig) = self.sense_blur_restore.take() else {
                self.sense_blurred = false;
                return;
            };
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let r = crate::application::service::sense::blur::restore_async(orig);
                if let Ok(res) = r.recv() {
                    let _ = tx.send(res.map(|()| PathBuf::new()));
                }
            });
            self.sense_blur_rx = Some(rx);
            self.sense_blurred = false;
        }
    }

    fn poll_sense_blur(&mut self) {
        let Some(rx) = self.sense_blur_rx.as_ref() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(_)) => {
                self.sense_blur_rx = None;
                if !self.cfg.sense.enable && self.sense_blurred {
                    // 总开关在虚化任务执行期间被关闭：任务完成后立即还原，
                    // 不能让壁纸停在模糊状态。
                    self.set_sense_blur(false);
                    return;
                }
                self.push_sense_event(if self.sense_blurred {
                    "壁纸已虚化".to_string()
                } else {
                    "壁纸已还原".to_string()
                });
            }
            Ok(Err(e)) => {
                self.sense_blur_rx = None;
                self.push_sense_event(format!("壁纸虚化失败：{e}"));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.sense_blur_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    fn ensure_sense_camera(&mut self) {
        if !self.cfg.sense.enable {
            if self.sense_cam.is_some() {
                self.stop_sense_camera();
            }
            return;
        }
        let desired_key = self.cfg.sense.camera_id.clone();
        if self.sense_cam_key != desired_key {
            self.start_sense_camera();
            return;
        }
        if self.sense_cam.is_none() && Instant::now() >= self.sense_cam_retry_at {
            self.start_sense_camera();
            return;
        }
        if let Some(cam) = self.sense_cam.as_ref() {
            cam.set_thresholds(
                self.cfg.sense.face_threshold_for(FaceModelKind::Sface128),
                self.cfg.sense.face_threshold_for(FaceModelKind::ArcFace512),
            );
        }
    }

    fn sense_verify_interval(&self) -> Duration {
        Duration::from_secs(self.cfg.sense.verify_interval_secs.clamp(60, 3600) as u64)
    }

    /// 到点才请求一次身份验证；平时的摄像头帧只做在场检测。
    fn maybe_request_sense_verify(&mut self, now: Instant, fullscreen: bool) {
        let retry_locked = matches!(
            self.sense.presence(),
            crate::application::service::sense::Presence::Locked
                | crate::application::service::sense::Presence::Stranger
        );
        if !self.cfg.sense.enable
            || !self.sense_cam_live
            || (fullscreen && !retry_locked && !self.sense_lock_ui)
        {
            return;
        }
        let has_faces = self
            .sense_gallery
            .read()
            .map(|g| {
                g.faces.iter().any(|face| {
                    crate::domain::sense::model::ready(face.model) && !face.embeddings.is_empty()
                })
            })
            .unwrap_or(false);
        if !has_faces {
            return;
        }
        if retry_locked && (!self.cfg.sense.auto_unlock || self.cfg.sense.require_pin) {
            self.sense_next_verify = now + self.sense_verify_interval();
            return;
        }
        let interval = self.sense_verify_interval();
        // 用户把间隔调短后立即按新间隔收敛，不沿用旧的更远截止时间。
        if self.sense_next_verify > now + interval {
            self.sense_next_verify = now + interval;
        }
        if FaceModelKind::ALL
            .iter()
            .all(|kind| !crate::domain::sense::model::ready(*kind))
        {
            if self.sense_model_rx.is_none() && self.sense_model_error.is_none() {
                for kind in crate::domain::sense::model::missing() {
                    self.request_sense_model_download(kind);
                }
            }
            self.sense_next_verify = now + Duration::from_secs(30);
            return;
        }
        if now < self.sense_next_verify {
            return;
        }
        if let Some(cam) = self.sense_cam.as_ref() {
            cam.verify_once();
        }
        let next = if retry_locked {
            Duration::from_secs(1)
        } else {
            interval
        };
        self.sense_next_verify = now + next;
    }

    fn poll_sense_camera(
        &mut self,
        ctx: &egui::Context,
    ) -> Vec<crate::application::service::sense::SenseEvent> {
        let mut events = Vec::new();
        let mut failed = false;
        loop {
            let msg = self.sense_cam.as_ref().and_then(|c| c.poll());
            let Some(msg) = msg else {
                break;
            };
            match msg {
                crate::application::service::sense::camera::CamMsg::Frame(frame) => {
                    let mut frame = *frame;
                    self.sense_cam_live = true;
                    self.sense_last_frame_at = Instant::now();
                    self.sense_cam_error = None;
                    self.sense_cam_status = format!(
                        "摄像头出帧中 · {}×{} · {:.1} FPS · 身份按间隔验证",
                        frame.width, frame.height, frame.fps
                    );
                    // 只有感知页、录入页或应用锁屏真正显示画面时才做 RGB→RGBA 转换
                    // 和纹理上传；在壁纸 / 音乐等页面及托盘隐藏时不做无用的显存传输。
                    let preview_visible = self.sense_lock_ui
                        || self.sense_enroll.is_some()
                        || (!self.window_hidden
                            && !self.window_minimized(ctx)
                            && self.tab == Tab::Sense);
                    if preview_visible {
                        let image = ColorImage::from_rgb(
                            [frame.width as usize, frame.height as usize],
                            frame.rgb.as_slice(),
                        );
                        match self.sense_preview_tex.as_mut() {
                            Some(tex) => tex.set(image, egui::TextureOptions::LINEAR),
                            None => {
                                self.sense_preview_tex = Some(ctx.load_texture(
                                    "sense_camera_preview",
                                    image,
                                    egui::TextureOptions::LINEAR,
                                ));
                            }
                        }
                    } else if self.sense_preview_tex.is_some() {
                        // 离开预览页 / 隐藏到托盘后释放这块显存，回来时按需重建。
                        self.sense_preview_tex = None;
                    }
                    let locked = matches!(
                        self.sense.presence(),
                        crate::application::service::sense::Presence::Locked
                            | crate::application::service::sense::Presence::Stranger
                    );
                    // 解锁状态：逐帧只在场检测；锁定状态只理会真正的验证结果，
                    // 避免普通的在场占位事件误触发解锁。
                    if !locked {
                        events.push(match frame.detection.as_ref() {
                            Some(d) => crate::application::service::sense::SenseEvent::Face(
                                crate::application::service::sense::FaceHit {
                                    name: d.name.clone(),
                                    similarity: d.similarity,
                                    authorized: d.authorized,
                                    enrolled: d.enrolled,
                                    verified: d.verified,
                                    intruder: d.intruder,
                                },
                            ),
                            None => crate::application::service::sense::SenseEvent::NoFace,
                        });
                    }
                    if frame.verify_attempt {
                        self.sense_last_verify = Some(Instant::now());
                        let verified_ok = frame
                            .verification
                            .as_ref()
                            .is_some_and(|d| d.verified && d.authorized && d.enrolled);
                        let compared = frame.verification.as_ref().is_some_and(|d| d.verified);
                        if verified_ok {
                            self.sense_verify_failures = 0;
                        } else if compared
                            && !locked
                            && crate::domain::sense::model::ready(self.cfg.sense.face_model)
                        {
                            self.sense_verify_failures =
                                self.sense_verify_failures.saturating_add(1);
                            let limit = self.cfg.sense.verify_fail_limit.clamp(1, 20);
                            if self.sense_verify_failures >= limit {
                                self.push_sense_event(format!(
                                    "连续 {} 次身份验证未通过，立即锁定",
                                    self.sense_verify_failures
                                ));
                                events.push(crate::application::service::sense::SenseEvent::VerificationFailed(
                                    self.sense_verify_failures,
                                ));
                            } else {
                                self.push_sense_event(format!(
                                    "身份验证未通过（{}/{}），达到上限将立即锁屏",
                                    self.sense_verify_failures, limit
                                ));
                            }
                        }
                        if let Some(d) = frame.verification.as_ref().filter(|d| d.verified) {
                            events.push(crate::application::service::sense::SenseEvent::Face(
                                crate::application::service::sense::FaceHit {
                                    name: d.name.clone(),
                                    similarity: d.similarity,
                                    authorized: d.authorized,
                                    enrolled: d.enrolled,
                                    verified: d.verified,
                                    intruder: d.intruder,
                                },
                            ));
                        } else if locked {
                            // 锁定态本轮没拿到可用结论：清掉过期的姓名提示。
                            events.push(crate::application::service::sense::SenseEvent::NoFace);
                        }
                    }
                    // 预览纹理已经上传，检测结果之外的整帧像素无需继续保留。
                    frame.rgb = Arc::new(Vec::new());
                    self.sense_latest = Some(frame);
                }
                crate::application::service::sense::camera::CamMsg::Status(text) => {
                    self.sense_cam_status = text.clone();
                    self.sense_cam_error = None;
                    self.push_sense_event(text);
                }
                crate::application::service::sense::camera::CamMsg::EnrollProgress {
                    name,
                    samples,
                    needed,
                    pose,
                    hint,
                } => {
                    match self.sense_enroll.as_mut() {
                        Some(e) if e.name == name => {
                            e.samples = samples;
                            e.needed = needed;
                            e.pose = pose;
                            e.hint = hint.clone();
                        }
                        _ => {
                            self.sense_enroll = Some(SenseEnrollUi {
                                name: name.clone(),
                                samples,
                                needed,
                                pose,
                                hint: hint.clone(),
                            });
                        }
                    }
                    self.status = format!(
                        "正在录入「{name}」：{samples}/{needed} · {} · {hint}",
                        pose.label()
                    );
                }
                crate::application::service::sense::camera::CamMsg::Enrolled {
                    name,
                    embeddings,
                    thumbnail,
                } => {
                    let result = self
                        .sense_gallery
                        .write()
                        .map_err(|_| "人脸库锁失效".to_string())
                        .and_then(|mut gallery| {
                            for (model, samples) in embeddings {
                                gallery.upsert(&name, model, samples, Some(&thumbnail))?;
                            }
                            Ok(())
                        });
                    match result {
                        Ok(()) => {
                            self.sync_face_config();
                            self.sense_enroll = None;
                            self.push_sense_event(format!(
                                "已录入本地人脸：{name}（128 / 512 双模型）"
                            ));
                            self.status = format!("「{name}」已录入，128 / 512 双模型特征库已更新");
                        }
                        Err(e) => {
                            self.sense_enroll = None;
                            self.push_sense_event(format!("保存人脸失败：{e}"));
                            self.status = format!("保存人脸失败：{e}");
                        }
                    }
                }
                crate::application::service::sense::camera::CamMsg::EnrollFailed {
                    name,
                    error,
                } => {
                    if self
                        .sense_enroll
                        .as_ref()
                        .map(|e| e.name == name)
                        .unwrap_or(true)
                    {
                        self.sense_enroll = None;
                    }
                    self.push_sense_event(format!("人脸录入失败：{error}"));
                    self.status = format!("「{name}」录入失败：{error}");
                }
                crate::application::service::sense::camera::CamMsg::ModelMissing(error) => {
                    self.sense_model_error = Some(error.clone());
                    self.push_sense_event(format!("人脸识别模型尚未就绪：{error}"));
                    let has_faces = self
                        .sense_gallery
                        .read()
                        .map(|g| {
                            g.faces.iter().any(|face| {
                                crate::domain::sense::model::ready(face.model)
                                    && !face.embeddings.is_empty()
                            })
                        })
                        .unwrap_or(false);
                    if has_faces && crate::domain::sense::model::ready_all() {
                        // 模型刚出现（离线导入/下载完成），下一轮验证会自动加载。
                        self.sense_next_verify = Instant::now() + Duration::from_secs(2);
                    } else if has_faces {
                        for kind in crate::domain::sense::model::missing() {
                            self.request_sense_model_download(kind);
                        }
                    }
                }
                crate::application::service::sense::camera::CamMsg::Failed(error) => {
                    self.sense_cam_live = false;
                    self.sense_enroll = None;
                    self.sense_cam_error = Some(error.clone());
                    self.sense_cam_status = error.clone();
                    self.sense_cam_retry_at = Instant::now() + Duration::from_secs(8);
                    self.push_sense_event(format!("摄像头不可用：{error}"));
                    failed = true;
                    break;
                }
            }
        }
        if failed {
            self.sense_cam = None;
        }
        events
    }

    /// 每帧推进感知：轮询采集线程、喂状态机、按现实情况补充「输入活动」。
    fn tick_sense(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.poll_sense_blur();
        if !self.cfg.sense.enable && self.sense_blur_rx.is_none() && self.sense_blurred {
            self.set_sense_blur(false);
        }
        self.poll_sense_model(now);
        self.poll_sense_runtime(now);
        self.retry_sense_dependencies(now);
        if self.sense_pending_tray_hide && !self.sense_lock_ui {
            self.sense_pending_tray_hide = false;
            self.sense_pending_minimize = false;
            self.hide_to_tray(ctx);
        }
        if self.sense_pending_minimize && !self.sense_lock_ui {
            self.sense_pending_minimize = false;
            #[cfg(windows)]
            unsafe {
                crate::infrastructure::platform::winhide::minimize(self.window_hwnd);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if !self.cfg.sense.enable {
            self.stop_sense_camera();
            return;
        }
        let was_live = self.sense_cam_live;
        if was_live && self.sense_last_frame_at.elapsed() > Duration::from_secs(3) {
            self.sense_cam_live = false;
            self.sense_cam_status = "摄像头超过 3 秒没有新画面；智能感知已暂停".to_string();
            self.push_sense_event(
                "摄像头画面停滞，已暂停智能感知（不会改用键鼠空闲锁屏）".to_string(),
            );
            let effects = self.sense.step(
                now,
                &crate::application::service::sense::SenseEvent::CameraLost,
                &self.cfg.sense,
            );
            self.handle_sense_effects(effects);
            self.sense_next_verify = now + self.sense_verify_interval();
        }
        self.ensure_sense_camera();
        let camera_events = self.poll_sense_camera(ctx);
        let camera_live = self.sense_cam_live;
        // 应用锁屏自身也是全屏窗口。若把它当成“视频 / 游戏全屏”，锁屏后会
        // 停止请求身份验证，并丢弃验证结果，表现为人一直正对镜头也不自动解锁。
        let locked = matches!(
            self.sense.presence(),
            crate::application::service::sense::Presence::Locked
                | crate::application::service::sense::Presence::Stranger
        );
        let fullscreen = self.cfg.sense.exempt_fullscreen
            && !self.sense_lock_ui
            && !locked
            && crate::application::service::sense::foreground_fullscreen();

        if camera_live && !was_live {
            // 摄像头刚连上：从这一刻重新计算第一个验证间隔，不做即时比对。
            self.sense_next_verify = now + self.sense_verify_interval();
            self.sense_last_verify = None;
            self.sense_verify_failures = 0;
        }

        if !camera_live {
            // 没有摄像头就不感知：取消可能存在的离开倒计时，绝不自动锁屏。
            let effects = self.sense.step(
                now,
                &crate::application::service::sense::SenseEvent::CameraLost,
                &self.cfg.sense,
            );
            self.handle_sense_effects(effects);
            self.sense_next_verify = now + self.sense_verify_interval();
            self.sense_verify_failures = 0;
        } else {
            // 键鼠活动只用于在摄像头仍出帧时打断误判倒计时，
            // 绝不会在没有摄像头时充当锁屏依据。
            let interacting = ctx.input(|i| {
                i.pointer.any_down()
                    || i.pointer.is_moving()
                    || !i.events.is_empty()
                    || i.key_down(egui::Key::Space)
            });
            if interacting {
                let effects = self.sense.step(
                    now,
                    &crate::application::service::sense::SenseEvent::InputActivity,
                    &self.cfg.sense,
                );
                self.handle_sense_effects(effects);
            }
            for ev in camera_events {
                // 全屏视频 / 游戏 / 演示：不因离开或本轮人脸结果触发锁屏。
                if fullscreen {
                    match &ev {
                        crate::application::service::sense::SenseEvent::NoFace => continue,
                        crate::application::service::sense::SenseEvent::Face(hit)
                            if hit.verified =>
                        {
                            continue
                        }
                        _ => {}
                    }
                }
                let effects = self.sense.step(now, &ev, &self.cfg.sense);
                self.handle_sense_effects(effects);
            }
            self.maybe_request_sense_verify(now, fullscreen);
            let effects = self.sense.step(
                now,
                &crate::application::service::sense::SenseEvent::Tick,
                &self.cfg.sense,
            );
            self.handle_sense_effects(effects);
        }

        if self.sense_lock_apply {
            self.sense_lock_apply = false;
            self.enter_sense_lock_ui(ctx);
        }
        if self.sense_unlock_apply {
            self.sense_unlock_apply = false;
            self.leave_sense_lock_ui(ctx);
        }
        if self.sense_lock_ui {
            // 锁屏界面需要快速响应人脸解锁。
            ctx.request_repaint_after(Duration::from_millis(100));
        } else if camera_live {
            // 500ms 一次即可覆盖 220–450ms 的分析节奏；不必以 10fps 空转。
            ctx.request_repaint_after(Duration::from_millis(250));
        } else if self.cfg.sense.enable {
            // 摄像头未就绪时只需在重试时间点醒来，避免无摄像头也每 500ms 重绘。
            let wait = self
                .sense_cam_retry_at
                .saturating_duration_since(Instant::now())
                .clamp(Duration::from_secs(1), Duration::from_secs(8));
            ctx.request_repaint_after(wait);
        }
    }

    fn enter_sense_lock_ui(&mut self, ctx: &egui::Context) {
        if self.sense_lock_ui {
            return;
        }
        self.sense_pending_tray_hide = false;
        self.sense_pending_minimize = false;
        self.sense_lock_ui = true;
        let (prev_fullscreen, prev_minimized) = ctx.input(|i| {
            let v = i.viewport();
            (v.fullscreen.unwrap_or(false), v.minimized.unwrap_or(false))
        });
        self.sense_lock_prev_fullscreen = prev_fullscreen;
        self.sense_lock_prev_hidden = self.window_hidden;
        #[cfg(windows)]
        let os_minimized =
            unsafe { crate::infrastructure::platform::winhide::is_minimized(self.window_hwnd) };
        #[cfg(not(windows))]
        let os_minimized = false;
        self.sense_lock_prev_minimized = prev_minimized || os_minimized;
        if self.window_hidden {
            self.show_window(ctx);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn leave_sense_lock_ui(&mut self, ctx: &egui::Context) {
        if !self.sense_lock_ui {
            return;
        }
        self.sense_lock_ui = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
            self.sense_lock_prev_fullscreen,
        ));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::Normal,
        ));
        if self.sense_lock_prev_hidden {
            // 锁屏前主窗口在托盘里：解锁后回到托盘，不能把主界面留在桌面上
            // 变成一块“看起来像黑屏”的深色全屏窗口。
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.sense_pending_tray_hide = true;
        } else if self.sense_lock_prev_minimized {
            self.sense_pending_minimize = true;
            self.status = "应用锁屏已解除（窗口已最小化）".to_string();
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.status = "应用锁屏已解除".to_string();
        }
        self.sense_lock_prev_hidden = false;
        self.sense_lock_prev_minimized = false;
    }

    fn manual_unlock_sense(&mut self, ctx: &egui::Context) {
        let effects = self.sense.step(
            Instant::now(),
            &crate::application::service::sense::SenseEvent::ManualPresent,
            &self.cfg.sense,
        );
        self.handle_sense_effects(effects);
        if let Some(cam) = self.sense_cam.as_ref() {
            cam.reset_tracking();
        }
        self.set_sense_blur(false);
        self.leave_sense_lock_ui(ctx);
        self.sense_last_verify = None;
        self.sense_next_verify = Instant::now() + self.sense_verify_interval();
        self.sense_verify_failures = 0;
        self.push_sense_event("手动解除应用锁屏".to_string());
    }

    fn draw_sense_lock_overlay(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let st = self.sense.status(now);
        let presence = st.presence;
        let enrolled_count = self
            .sense_gallery
            .read()
            .map(|g| g.faces_for(self.cfg.sense.face_model).len())
            .unwrap_or(0);
        let (title, subtitle, color) = match presence {
            crate::application::service::sense::Presence::Stranger => (
                "检测到未授权人脸",
                "已录入本人出现时会自动解除；也可让未授权人员离开后手动解除",
                theme::danger(),
            ),
            crate::application::service::sense::Presence::Locked => (
                "屏幕已锁定",
                if enrolled_count == 0 {
                    "本地人脸库为空，自动解锁已禁用；请手动解除后先录入人脸"
                } else if !crate::domain::sense::model::ready(self.cfg.sense.face_model) {
                    "人脸识别模型未下载，自动解锁不可用；请手动解除后下载或导入模型"
                } else if self.cfg.sense.auto_unlock && !self.cfg.sense.require_pin {
                    "识别到已录入本人即自动解锁，无需保持；画面中的其他人脸不会阻止本人解锁"
                } else {
                    "自动解锁已关闭或要求 PIN；请手动解除"
                },
                theme::mint(),
            ),
            crate::application::service::sense::Presence::Present if enrolled_count == 0 => (
                "屏幕已锁定",
                "本地人脸库为空，自动解锁已禁用；请手动解除后先录入人脸",
                theme::amber(),
            ),
            _ => ("屏幕已锁定", "等待人脸识别…", theme::mint()),
        };
        let mut unlock_clicked = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(8, 10, 16))
                    .inner_margin(egui::Margin::symmetric(24.0, 28.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() * 0.12).min(110.0));
                    let (r, _) =
                        ui.allocate_exact_size(Vec2::splat(54.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(r.center(), 27.0, theme::accent_soft());
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        "锁",
                        egui::FontId::proportional(24.0),
                        color,
                    );
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(title)
                            .size(28.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new(subtitle).size(12.0).color(theme::subtext()));
                    ui.add_space(8.0);
                    ui_kit::status_pill(
                        ui,
                        if self.sense_cam_live {
                            "摄像头已连接"
                        } else {
                            "摄像头未连接"
                        },
                        if self.sense_cam_live {
                            theme::mint()
                        } else {
                            theme::amber()
                        },
                    );
                    ui.add_space(18.0);

                    let w = ui.available_width().min(440.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(w, 260.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            ui.set_width(w);
                            ui_kit::camera_frame(
                                ui,
                                250.0,
                                &ui_kit::CamFrame {
                                    label: if self.sense_cam_live {
                                        "本地识别 · 画面不上传".to_string()
                                    } else {
                                        "等待摄像头".to_string()
                                    },
                                    present: matches!(
                                        presence,
                                        crate::application::service::sense::Presence::Present
                                    ),
                                    authorized: st
                                        .face
                                        .as_ref()
                                        .map(|f| f.enrolled)
                                        .unwrap_or(false),
                                    masked: self.cfg.sense.privacy_mask,
                                    live: self.sense_cam_live,
                                    texture: self.sense_preview_tex.clone(),
                                    bbox: self
                                        .sense_latest
                                        .as_ref()
                                        .and_then(|f| f.detection.as_ref().map(|d| d.bbox)),
                                    face_count: self
                                        .sense_latest
                                        .as_ref()
                                        .and_then(|f| {
                                            f.detection.as_ref().map(|d| d.face_count)
                                        })
                                        .unwrap_or(0),
                                    overlay: None,
                                },
                            );
                        },
                    );
                    ui.add_space(12.0);
                    if let Some(face) = st.face.as_ref() {
                        if face.enrolled {
                            ui.label(
                                RichText::new(format!(
                                    "已识别：{} · 相似度 {:.1}%",
                                    face.name,
                                    face.similarity * 100.0
                                ))
                                .size(12.0)
                                .strong()
                                .color(theme::mint()),
                            );
                        } else if face.authorized {
                            ui.label(
                                RichText::new("画面中有人脸，但本地人脸库为空，不会自动解锁")
                                    .size(12.0)
                                    .color(theme::amber()),
                            );
                        } else {
                            ui.label(
                                RichText::new("未授权人脸不会被用于自动解锁")
                                    .size(12.0)
                                    .color(theme::danger()),
                            );
                        }
                    } else {
                        ui.label(
                            RichText::new("未检测到人脸")
                                .size(12.0)
                                .color(theme::faint()),
                        );
                    }
                    let unknown_faces = self
                        .sense_latest
                        .as_ref()
                        .and_then(|f| f.detection.as_ref().map(|d| d.unknown_faces))
                        .unwrap_or(0);
                    if unknown_faces > 0 {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "画面中还有 {unknown_faces} 张未授权人脸；本人出现时仍会解锁"
                            ))
                            .size(11.0)
                            .strong()
                            .color(theme::danger()),
                        );
                    }
                    ui.add_space(14.0);
                    if ui_kit::small_button(ui, "手动解除应用锁屏").clicked() {
                        unlock_clicked = true;
                    }
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(
                            "这是应用级锁屏，不是 Windows 安全桌面；如需系统级防护，请在锁屏策略中切换为 Win+L。",
                        )
                        .size(9.5)
                        .color(theme::faint()),
                    );
                });
            });
        if unlock_clicked {
            self.manual_unlock_sense(ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(100));
    }

    /// 录入人脸时的居中取景层。
    ///
    /// 录入入口在「锁屏策略」页的卡片里，但用户真正需要盯的是镜头画面。
    /// 因此开始录入后，把实时画面和当前应完成的动作提到窗口正中，并用
    /// 半透明遮罩压暗其余界面，避免在设置页里找小预览、错过采样时机。
    fn draw_face_enroll_overlay(&mut self, ctx: &egui::Context) {
        let Some(enroll) = self.sense_enroll.as_ref() else {
            return;
        };
        let name = enroll.name.clone();
        let samples = enroll.samples;
        let needed = enroll.needed.max(1);
        let pose = enroll.pose;
        let hint = enroll.hint.clone();
        let live = self.sense_cam_live;
        let camera_status = self.sense_cam_status.clone();
        let texture = self.sense_preview_tex.clone();
        let bbox = self
            .sense_latest
            .as_ref()
            .and_then(|f| f.detection.as_ref().map(|d| d.bbox));
        let face_count = self
            .sense_latest
            .as_ref()
            .and_then(|f| f.detection.as_ref().map(|d| d.face_count))
            .unwrap_or(0);

        let screen = ctx.screen_rect();
        let compact = screen.width() < COMPACT_BREAK;
        let width = (screen.width() * if compact { 0.92 } else { 0.58 })
            .clamp(300.0_f32, 700.0_f32)
            .min((screen.width() - 28.0).max(280.0));
        let max_height = (screen.height() - 48.0).max(360.0);
        let preview_height = (width * 0.56)
            .clamp(190.0_f32, 380.0_f32)
            .min((max_height - 178.0).max(170.0));
        let height = (preview_height + 178.0).min(max_height);

        egui::Area::new(egui::Id::new("face_enroll_dim"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(150));
            });

        let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new("face_enroll_modal")
            .id(egui::Id::new("face_enroll_modal"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(width, height))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .movable(false)
            .frame(
                egui::Frame::none()
                    .fill(theme::card())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .rounding(Rounding::same(18.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 10.0),
                        blur: 36.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(100),
                    })
                    .inner_margin(egui::Margin::symmetric(18.0, 16.0)),
            )
            .show(ctx, |ui| {
                ui.set_width((width - 36.0).max(240.0));
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 5.0, theme::accent());
                    ui.label(
                        RichText::new("人脸录入")
                            .size(15.0)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(format!("· {}", ellipsis(&name, 18)))
                            .size(13.0)
                            .color(theme::subtext()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui_kit::small_button(ui, "取消").clicked() {
                            cancel = true;
                        }
                    });
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    for (i, step) in crate::application::service::sense::camera::ENROLL_POSES
                        .iter()
                        .enumerate()
                    {
                        let done = i < samples.min(needed);
                        let current = !done && i == samples.min(needed.saturating_sub(1));
                        let fill = if current {
                            theme::accent()
                        } else if done {
                            ui_kit::with_alpha(theme::mint(), 28)
                        } else {
                            theme::extreme()
                        };
                        let color = if current {
                            Color32::WHITE
                        } else if done {
                            theme::mint()
                        } else {
                            theme::faint()
                        };
                        egui::Frame::none()
                            .fill(fill)
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(step.label()).size(9.5).strong().color(color),
                                );
                            });
                    }
                });
                ui.add_space(8.0);

                let current = (samples + 1).min(needed);
                let frame_rect = ui_kit::camera_frame(
                    ui,
                    preview_height,
                    &ui_kit::CamFrame {
                        label: if live {
                            "实时取景 · 本地推理".to_string()
                        } else {
                            "等待摄像头画面".to_string()
                        },
                        present: false,
                        authorized: false,
                        masked: false,
                        live,
                        texture,
                        bbox,
                        face_count,
                        overlay: Some(ui_kit::CamOverlay {
                            title: format!("第 {current}/{needed} 步 · {}", pose.label()),
                            detail: hint.clone(),
                            progress: Some((samples, needed)),
                        }),
                    },
                );

                // 动作提示直接叠在实时画面顶部，镜头里一眼可见。
                let action = pose.action();
                let galley = ui.painter().layout_no_wrap(
                    action.to_string(),
                    egui::FontId::proportional(18.0),
                    Color32::WHITE,
                );
                let pill = egui::Rect::from_center_size(
                    egui::pos2(frame_rect.center().x, frame_rect.top() + 34.0),
                    Vec2::new(galley.size().x + 34.0, 40.0),
                );
                ui.painter().rect_filled(
                    pill,
                    Rounding::same(20.0),
                    Color32::from_black_alpha(185),
                );
                ui.painter().rect_stroke(
                    pill,
                    Rounding::same(20.0),
                    Stroke::new(1.2_f32, ui_kit::with_alpha(theme::accent(), 220)),
                );
                ui.painter().galley(
                    egui::pos2(
                        pill.center().x - galley.size().x * 0.5,
                        pill.center().y - galley.size().y * 0.5,
                    ),
                    galley,
                    Color32::WHITE,
                );

                ui.add_space(8.0);
                ui.label(
                    RichText::new(if live {
                        "按提示完成动作；采样成功后会自动进入下一步。".to_string()
                    } else if camera_status.is_empty() {
                        "正在等待摄像头出帧，请检查设备连接与系统隐私授权。".to_string()
                    } else {
                        format!("正在等待摄像头出帧：{camera_status}")
                    })
                    .size(9.8)
                    .color(if live { theme::faint() } else { theme::amber() }),
                );
                ui.add_space(6.0);
                let frac = samples as f32 / needed as f32;
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_width(ui.available_width())
                        .fill(theme::accent())
                        .text(format!("{samples} / {needed} 个角度")),
                );
            });

        if cancel {
            if let Some(cam) = self.sense_cam.as_ref() {
                cam.cancel_enroll();
            }
            self.sense_enroll = None;
            self.sense_pending_enroll = None;
            self.status = "已取消人脸录入".to_string();
        }
        // 摄像头线程大约 5–6 fps 出分析帧；录入时按 30 fps 重绘，
        // 画面和提示都不会因为设置页的 500ms 空闲刷新而卡顿。
        ctx.request_repaint_after(Duration::from_millis(33));
    }

    /// 硬件后台采样：只有硬件页可见且功能开启时才创建线程；离开硬件页立即
    /// 释放线程，避免在后台持续唤醒、读取注册表并跨进程调用 Aura COM。
    fn tick_hardware(&mut self, ctx: &egui::Context) {
        // 托盘隐藏或最小化时硬件页不可见，同样不启动采样线程。
        self.adu_guard
            .update_cfg(self.cfg.armoury.adu_guard.clone());
        let minimized = self.window_minimized(ctx);
        if self.tab == Tab::AduGuard && !self.window_hidden && !minimized {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        let want =
            self.cfg.armoury.enabled && self.tab.is_hardware() && !self.window_hidden && !minimized;
        if want {
            if self.armoury.is_none() {
                let w = crate::application::service::hardware::ArmouryWorker::start(
                    self.cfg.armoury.clone(),
                );
                w.set_active(true);
                w.request_refresh();
                self.armoury = Some(w);
                self.armoury_active = true;
            }
            if let Some(w) = self.armoury.as_mut() {
                w.poll();
                w.update_cfg(self.cfg.armoury.clone());
            }
        } else if self.armoury.take().is_some() {
            self.armoury_active = false;
        }
        if let Some(rx) = self.aura_apply_rx.as_ref() {
            match rx.try_recv() {
                Ok(Ok(())) => {
                    self.aura_apply_rx = None;
                    if self.aura_apply_pending {
                        self.aura_apply_pending = false;
                        let cfg = self.cfg.armoury.clone();
                        self.aura_apply_rx = Some(
                            crate::application::service::hardware::aura::apply_async(cfg),
                        );
                        self.aura_apply_msg = None;
                        self.status = "灯效配置已更新，正在按最新开关重新下发".to_string();
                    } else {
                        self.aura_apply_msg = Some((true, "灯效已按设备开关下发完成".to_string()));
                        self.status = "灯效已下发".to_string();
                    }
                }
                Ok(Err(e)) => {
                    self.aura_apply_rx = None;
                    self.aura_apply_pending = false;
                    self.aura_apply_msg = Some((false, e.clone()));
                    self.status = format!("灯效下发失败：{e}");
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.aura_apply_rx = None;
                    self.aura_apply_pending = false;
                    self.aura_apply_msg = Some((false, "下发线程异常退出".to_string()));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = self.keyboard_apply_rx.as_ref() {
            match rx.try_recv() {
                Ok(Ok(msg)) => {
                    self.keyboard_apply_rx = None;
                    if self.keyboard_reset_pending {
                        self.keyboard_reset_pending = false;
                        let mut sync_cfg = crate::infrastructure::config::KeyboardCfg::default();
                        sync_cfg.enabled = self.cfg.armoury.keyboard.enabled;
                        sync_cfg.macros = std::mem::take(&mut self.cfg.armoury.keyboard.macros);
                        sync_cfg.remaps = std::mem::take(&mut self.cfg.armoury.keyboard.remaps);
                        sync_cfg.advanced = std::mem::take(&mut self.cfg.armoury.keyboard.advanced);
                        sync_cfg.profiles = std::mem::take(&mut self.cfg.armoury.keyboard.profiles);
                        sync_cfg.active_profile =
                            std::mem::take(&mut self.cfg.armoury.keyboard.active_profile);
                        self.cfg.armoury.keyboard = sync_cfg;
                        self.cfg.save();
                    }
                    self.keyboard_apply_msg = Some((true, msg.clone()));
                    self.status = msg;
                    if let Some(w) = self.armoury.as_ref() {
                        w.request_refresh();
                    }
                }
                Ok(Err(e)) => {
                    self.keyboard_apply_rx = None;
                    self.keyboard_reset_pending = false;
                    self.keyboard_apply_msg = Some((false, e.clone()));
                    self.status = format!("键盘下发失败：{e}");
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.keyboard_apply_rx = None;
                    self.keyboard_reset_pending = false;
                    self.keyboard_apply_msg = Some((false, "键盘下发线程异常退出".to_string()));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = self.mouse_apply_rx.as_ref() {
            match rx.try_recv() {
                Ok(Ok(msg)) => {
                    self.mouse_apply_rx = None;
                    if self.mouse_reset_pending {
                        self.mouse_reset_pending = false;
                        let mut sync_cfg = crate::infrastructure::config::MouseCfg::default();
                        sync_cfg.enabled = self.cfg.armoury.mouse.enabled;
                        // 出厂灯效为呼吸 5 秒（设备读数 2,4,2），与本地滑杆档位对齐。
                        sync_cfg.lighting_mode = 2;
                        sync_cfg.lighting_slider = 1;
                        sync_cfg.profiles = std::mem::take(&mut self.cfg.armoury.mouse.profiles);
                        sync_cfg.active_profile =
                            std::mem::take(&mut self.cfg.armoury.mouse.active_profile);
                        self.cfg.armoury.mouse = sync_cfg;
                        self.cfg.save();
                    }
                    self.mouse_apply_msg = Some((true, msg.clone()));
                    self.status = msg;
                    if let Some(w) = self.armoury.as_ref() {
                        w.request_refresh();
                    }
                }
                Ok(Err(e)) => {
                    self.mouse_apply_rx = None;
                    self.mouse_reset_pending = false;
                    self.mouse_apply_msg = Some((false, e.clone()));
                    self.status = format!("鼠标下发失败：{e}");
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.mouse_apply_rx = None;
                    self.mouse_reset_pending = false;
                    self.mouse_apply_msg = Some((false, "鼠标下发线程异常退出".to_string()));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn ui_web4k(&mut self, ui: &mut egui::Ui) {
        // 函数 ui_web4k
        // 「预览 + 操作」常驻：点开大图后固定成独立区域（宽屏在右侧、窄屏在底部），
        // 主列的来源选择 / 工具条 / 网格各自滚动——上下滑动列表时预览与操作按钮始终存在，
        // 不会像以前那样随整页滚出屏幕、变成「一滑动就没了」。
        if let Some(id) = self.web_preview_id {
            // 条件分支
            if self.compact {
                // 条件分支
                // 手机 / 窄屏：预览固定在底部。这里必须给面板一个明确高度——没有尺寸
                // 提示的底部面板会塌缩到默认行高（约 30pt），预览被裁成一条细缝，
                // 看起来就像「预览被壁纸遮挡」。按可用高度的 55% 取高，内部各自滚动。
                let sheet_h = (ui.available_height() * 0.55).clamp(200.0, 560.0); // 变量 sheet_h
                egui::TopBottomPanel::bottom("web_preview") // 调用 bottom
                    .resizable(false) // 语句
                    .exact_height(sheet_h) // 语句
                    .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(0.0, 6.0))) // 语句
                    .show_inside(ui, |ui| {
                        // 语句
                        egui::ScrollArea::vertical() // 调用 vertical
                            .auto_shrink([false, false]) // 语句
                            .scroll_bar_visibility(
                                egui::containers::scroll_area::ScrollBarVisibility::AlwaysVisible,
                            ) // 语句
                            .show(ui, |ui| self.ui_web_preview(ui, id)); // 语句
                    }); // 语句
            } else {
                // 语句
                // 笔记本窄屏时预览栏收窄，给左侧列表留出更多列。
                let narrow = is_narrow(ui.ctx()); // 变量 narrow
                let frac = if narrow { 0.30 } else { 0.34 }; // 变量 frac
                let max_w = if narrow { 380.0 } else { 460.0 }; // 变量 max_w
                let w = (ui.available_width() * frac).clamp(280.0, max_w); // 变量 w
                egui::SidePanel::right("web_preview") // 调用 right
                    .resizable(false) // 语句
                    .exact_width(w) // 语句
                    .frame(egui::Frame::none().inner_margin(egui::Margin {
                        left: 12.0,
                        right: 0.0,
                        top: 0.0,
                        bottom: 0.0,
                    })) // 语句
                    .show_inside(ui, |ui| {
                        // 语句
                        vscroll() // 调用 vscroll
                            .show(ui, |ui| self.ui_web_preview(ui, id)); // 语句
                    }); // 语句
            } // 块结束
        } // 块结束

        // 主列单独滚动：来源选择 / 工具条 / 网格自上而下一起滚动（不再嵌套独立滚动区）。
        // 滚动条常驻可见：点开预览 / 操作后主列依然能上下滑动，不会「一操作就没有了」。
        vscroll() // 调用 vscroll
            .show(ui, |ui| {
                // 语句
                self.ui_web4k_body(ui); // 语句
                ui.add_space(24.0); // 底部留白，最后一行不被状态栏贴边
            }); // 语句
    } // 块结束

    fn ui_web4k_body(&mut self, ui: &mut egui::Ui) {
        // 函数 ui_web4k_body
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(
                RichText::new("CURATED WALLPAPER FEED")
                    .font(egui::FontId::monospace(8.5))
                    .color(theme::glow()),
            );
            ui.label(
                RichText::new("// MULTI-SOURCE · STATIC + LIVE")
                    .font(egui::FontId::monospace(8.5))
                    .color(theme::faint()),
            );
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            // 语句
            ui.label(
                RichText::new("网上壁纸库")
                    .size(22.0)
                    .strong()
                    .color(theme::text()),
            ); // 语句
            ui.add_space(8.0); // 语句
            chip(ui, "多站点汇总", theme::accent_soft(), theme::accent()); // 调用 chip
        }); // 语句
        ui.add_space(2.0); // 语句
        let note = "自动汇总多个壁纸站点的静态 / 动态壁纸：先选大类，关键词只搜索当前大类，分类 / 翻页统一浏览；封面可设为静态桌面 / 静态锁屏，也可下载静态原图；动态壁纸还支持下载 MP4 或直接「设为动态壁纸（MP4）」。";
        ui.label(
            // 语句
            RichText::new(note) // 调用 new
                .size(11.5) // 语句
                .color(theme::subtext()), // 语句
        ); // 块结束
        ui.add_space(8.0); // 语句

        // 静态 / 动态两大类 + 清晰度筛选 -------------------------------
        ui.horizontal_wrapped(|ui| {
            if segment(ui, !self.web_dynamic, "🖼 静态壁纸") {
                self.web_switch_kind(false);
            }
            if segment(ui, self.web_dynamic, "🎬 动态壁纸") {
                self.web_switch_kind(true);
            }
            ui.add_space(10.0);
            ui.label(RichText::new("清晰度").size(10.5).color(theme::subtext()));
            for (rf, label) in [
                (crate::infrastructure::config::WebResFilter::All, "全部"),
                (crate::infrastructure::config::WebResFilter::Uhd4k, "4K"),
                (crate::infrastructure::config::WebResFilter::P1080, "1080P"),
            ] {
                if segment(ui, self.web_resolution == rf, label) {
                    self.web_switch_resolution(rf);
                }
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("静态与动态壁纸均支持按 1080P / 4K 区分筛选与下载")
                    .size(10.0)
                    .color(theme::faint()),
            );
        });
        ui.add_space(10.0); // 语句

        // 收藏 & 缓存工具 ------------------------------------------------
        ui.horizontal_wrapped(|ui| {
            // 语句
            let fav_n = self.cfg.web_favorites.len(); // 变量 fav_n
            let fav_label = if self.web_only_fav {
                // 变量 fav_label
                format!("★ 收藏中（{fav_n}）") // 语句
            } else {
                // 语句
                format!("☆ 仅看收藏（{fav_n}）") // 语句
            }; // 块结束
            if segment(ui, self.web_only_fav, &fav_label) {
                // 条件分支
                self.web_only_fav = !self.web_only_fav; // 语句
                self.web_preview_id = None; // 语句
                self.web_preview_tex = None; // 语句
                self.web_preview_want = None; // 语句
                self.web_error = None; // 语句
                self.web_load(1); // 语句
                self.web_persist(); // 语句
            } // 块结束
            if ghost_button(ui, "清理缩略图缓存").clicked() {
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
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    ui.label(RichText::new("🔍").size(13.0).color(theme::subtext())); // 语句
                    let w = if self.compact {
                        ui.available_width() - 160.0
                    } else {
                        260.0
                    }; // 变量 w
                    egui::Frame::none() // 调用 none
                        .fill(theme::extreme()) // 语句
                        .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
                        .rounding(Rounding::same(8.0)) // 语句
                        .inner_margin(egui::Margin::symmetric(9.0, 4.0)) // 语句
                        .show(ui, |ui| {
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
                    if primary_button(ui, "搜索").clicked() && !self.web_query.trim().is_empty() {
                        // 条件分支
                        self.web_search_active = true; // 语句
                        self.web_search_ids =
                            vec![None; crate::infrastructure::provider::websrc::SOURCES.len()]; // 语句
                        if self.web_only_fav {
                            // 条件分支
                            self.web_persist(); // 语句
                        } // 块结束
                        self.web_load(1); // 语句
                    } // 块结束
                    if ghost_button(ui, "返回分类").clicked() {
                        // 条件分支
                        self.web_search_active = false; // 语句
                        self.web_search_ids =
                            vec![None; crate::infrastructure::provider::websrc::SOURCES.len()]; // 语句
                        self.web_query.clear(); // 语句
                        self.web_load(1); // 语句
                    } // 块结束
                    if self.web_loading {
                        // 条件分支
                        chip(ui, "加载中…", theme::accent_soft(), theme::accent());
                        // 调用 chip
                    } // 块结束
                    if let Some(e) = self.web_error.clone() {
                        // 条件分支
                        chip(
                            ui,
                            &format!("失败：{}", ellipsis(&e, 22)),
                            theme::accent_soft(),
                            theme::accent(),
                        ); // 调用 chip
                        if ghost_button(ui, "重试").clicked() {
                            // 条件分支
                            self.web_load(self.web_page.max(1)); // 语句
                        } // 块结束
                    } // 块结束
                }); // 语句
                ui.add_space(8.0); // 语句
                if !self.web_only_fav {
                    // 条件分支
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        let cats = crate::infrastructure::provider::websrc::merged_categories_for(
                            self.web_dynamic,
                            self.web_resolution,
                        ); // 变量 cats
                        let cur = cats
                            .get(self.web_category.min(cats.len().saturating_sub(1)))
                            .copied()
                            .unwrap_or("全部"); // 变量 cur
                        ui.label(RichText::new("分类").size(10.5).color(theme::subtext()));
                        egui::ComboBox::from_id_salt("web_cat_combo")
                            .selected_text(RichText::new(cur).size(11.5))
                            .width(132.0)
                            .show_ui(ui, |ui| {
                                for (i, c) in cats.iter().enumerate() {
                                    if ui
                                        .selectable_label(
                                            self.web_category == i && !self.web_search_active,
                                            *c,
                                        )
                                        .clicked()
                                    {
                                        self.web_category = i;
                                        self.web_search_active = false;
                                        self.web_search_ids = vec![
                                                None;
                                                crate::infrastructure::provider::websrc::SOURCES
                                                    .len()
                                            ];
                                        self.web_preview_id = None;
                                        self.web_preview_tex = None;
                                        self.web_preview_want = None;
                                        self.web_load(1);
                                        ui.close_menu();
                                    }
                                }
                            });
                        if self.web_search_active {
                            chip(
                                ui,
                                &format!("汇总搜索：{}", ellipsis(&self.web_query, 14)),
                                theme::accent_soft(),
                                theme::accent(),
                            );
                        } else {
                            ui.label(
                                RichText::new("切换分类会重新汇总全部站点")
                                    .size(10.0)
                                    .color(theme::faint()),
                            );
                        }
                    }); // 语句
                } // 块结束
                ui.add_space(8.0); // 语句
                if self.web_only_fav {
                    // 条件分支
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        chip(
                            ui,
                            &format!("收藏 {} 条", self.cfg.web_favorites.len()),
                            theme::accent_soft(),
                            theme::accent(),
                        ); // 调用 chip
                        if self.web_search_active {
                            // 条件分支
                            chip(
                                ui,
                                &format!("筛选：{}", ellipsis(&self.web_query, 16)),
                                theme::extreme(),
                                theme::text(),
                            ); // 调用 chip
                        } // 块结束
                    }); // 语句
                } else {
                    // 语句
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        if ghost_button(ui, "‹ 上一页").clicked() && self.web_page > 1 {
                            // 条件分支
                            self.web_load(self.web_page - 1); // 语句
                        } // 块结束
                        let page_label = format!("第 {} 页", self.web_page); // 变量 page_label
                        chip(
                            // 调用 chip
                            ui,                   // 语句
                            &page_label,          // 语句
                            theme::accent_soft(), // 字段 theme
                            theme::accent(),      // 字段 theme
                        ); // 块结束
                        if ghost_button(ui, "下一页 ›").clicked() && self.web_has_more {
                            // 条件分支
                            self.web_load(self.web_page + 1); // 语句
                        } // 块结束
                        chip(
                            // 调用 chip
                            ui,                                           // 语句
                            &format!("本页 {} 张", self.web_items.len()), // 语句
                            theme::extreme(),                             // 字段 theme
                            theme::text(),                                // 字段 theme
                        ); // 块结束
                        if self.web_search_active {
                            // 条件分支
                            chip(
                                // 调用 chip
                                ui,                                                  // 语句
                                &format!("搜索：{}", ellipsis(&self.web_query, 16)), // 语句
                                theme::accent_soft(),                                // 字段 theme
                                theme::accent(),                                     // 字段 theme
                            ); // 块结束
                        } // 块结束
                        if ghost_button(ui, "刷新").clicked() {
                            // 条件分支
                            self.web_load(self.web_page.max(1)); // 语句
                        } // 块结束
                    }); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // 预览 + 操作已移到主列之外常驻渲染（见 ui_web4k），这里只渲染网格。
        let items = self.web_view_items(); // 变量 items
        if items.is_empty() {
            // 条件分支
            ui.add_space(20.0); // 语句
            let msg = if self.web_loading {
                // 变量 msg
                "正在加载…" // 语句
            } else if self.web_only_fav {
                // 语句
                if self.web_search_active {
                    // 条件分支
                    "收藏里没有匹配的条目" // 语句
                } else {
                    // 语句
                    "还没有收藏，点卡片上的 ☆ 即可添加" // 语句
                } // 块结束
            } else if self.web_resolution != crate::infrastructure::config::WebResFilter::All {
                "当前清晰度筛选下本页暂无匹配壁纸"
            } else {
                // 语句
                "没有结果，换个关键词或分类试试" // 语句
            }; // 块结束
            ui.label(RichText::new(msg).size(13.0).color(theme::subtext())); // 语句
            if !self.web_loading
                && self.web_resolution != crate::infrastructure::config::WebResFilter::All
            {
                ui.add_space(6.0);
                if ghost_button(ui, "切到「全部」清晰度").clicked() {
                    self.web_switch_resolution(crate::infrastructure::config::WebResFilter::All);
                }
            }
            return; // 返回
        } // 块结束

        // 网格：直接跟随整页滚动（不再嵌套独立滚动区，避免出现「滑动即消失」）。
        let avail = ui.available_width(); // 变量 avail
        let cols = grid_cols(avail, self.compact); // 变量 cols
        let cell_w = grid_cell_w(avail, self.compact); // 变量 cell_w
        let mut idx = 0usize; // 变量 idx
        while idx < items.len() {
            // 循环
            ui.horizontal(|ui| {
                // 语句
                for _ in 0..cols {
                    // 循环
                    if idx >= items.len() {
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

    fn ui_web_preview(&mut self, ui: &mut egui::Ui, id: u64) {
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
            .show(ui, |ui| {
                // 语句
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.label(
                        RichText::new("PREVIEW // LIVE SURFACE")
                            .font(egui::FontId::monospace(8.0))
                            .color(theme::glow()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("ID {id}"))
                                .font(egui::FontId::monospace(8.0))
                                .color(theme::faint()),
                        );
                    });
                });
                ui.add_space(6.0);
                let w = ui.available_width(); // 变量 w
                                              // 侧栏 / 底部常驻面板里给更紧凑的预览高度（窄屏尤其要省空间）。
                let frac = if self.compact { 0.24 } else { 0.42 }; // 变量 frac
                let h = preview_img_height(ui.ctx(), frac); // 变量 h
                let (rect, _) = // 调用 let
                    ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover()); // 语句
                {
                    // 语句
                    let p = ui.painter(); // 变量 p
                    p.rect_filled(rect, Rounding::same(10.0), theme::extreme()); // 语句
                    match tex {
                        // 分支匹配
                        Some((tid, ts)) => {
                            // 匹配分支
                            let tw = ts[0] as f32; // 变量 tw
                            let th = ts[1] as f32; // 变量 th
                            if tw > 0.0 && th > 0.0 {
                                // 条件分支
                                let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                let size = Vec2::new(tw * s, th * s); // 变量 size
                                let ir = egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                p.image(
                                    // 语句
                                    tid, // 语句
                                    ir,  // 语句
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ), // 字段 egui
                                    Color32::WHITE, // 字段 Color32
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        None => {
                            // 匹配分支
                            p.text(
                                // 语句
                                rect.center(),               // 语句
                                egui::Align2::CENTER_CENTER, // 字段 egui
                                if busy {
                                    "正在下载原图…"
                                } else {
                                    "正在准备…"
                                }, // 语句
                                egui::FontId::proportional(14.0), // 字段 egui
                                theme::subtext(),            // 字段 theme
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                } // 块结束
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    let title = item.as_ref().map(|i| i.title.clone()).unwrap_or_default(); // 变量 title
                    ui.label(
                        // 语句
                        RichText::new(ellipsis(&title, 46))
                            .size(13.5)
                            .strong()
                            .color(theme::text()), // 字段 RichText
                    ); // 块结束
                    if let Some(f) = &full {
                        // 条件分支
                        ui.label(
                            // 语句
                            RichText::new(format!(
                                // 调用 new
                                "#{} · {} KB", // 语句
                                f.id,          // 语句
                                std::fs::metadata(&f.path)
                                    .map(|m| m.len() / 1024)
                                    .unwrap_or(0)  // 语句
                            )) // 语句
                            .size(10.5) // 语句
                            .color(theme::subtext()), // 语句
                        ); // 块结束
                    } // 块结束
                    if item.as_ref().map(|i| i.is_video).unwrap_or(false) {
                        chip(ui, "🎬 动态壁纸", theme::accent(), Color32::WHITE);
                    } else {
                        chip(ui, "🖼 静态壁纸", theme::extreme(), theme::text());
                    }
                    let res_tag = full
                        .as_ref()
                        .map(|f| f.resolution)
                        .or_else(|| item.as_ref().map(|i| i.resolution))
                        .unwrap_or(crate::infrastructure::config::ResolutionTag::Unknown);
                    if let Some(badge) = res_tag.badge(self.web_resolution) {
                        let is_4k = matches!(
                            res_tag,
                            crate::infrastructure::config::ResolutionTag::Uhd4k
                                | crate::infrastructure::config::ResolutionTag::Both1080And4k
                        ) && self.web_resolution
                            != crate::infrastructure::config::WebResFilter::P1080;
                        let (bg, fg) = if is_4k {
                            (theme::accent_soft(), theme::accent())
                        } else {
                            (theme::extreme(), theme::text())
                        };
                        chip(ui, badge, bg, fg);
                    }
                    if let Some(f) = &full {
                        if let Some((dw, dh)) =
                            crate::application::service::wallpaper::thumbs::image_dimensions(
                                &f.path,
                            )
                        {
                            ui.label(
                                RichText::new(format!("{dw}×{dh}"))
                                    .size(10.5)
                                    .color(theme::subtext()),
                            );
                        }
                    }
                }); // 语句
                ui.add_space(8.0); // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if primary_button(ui, "设为静态桌面壁纸").clicked() {
                        // 条件分支
                        if full.is_some() {
                            // 条件分支
                            pending_apply = Some(WebApply::Wallpaper); // 语句
                        } else {
                            // 语句
                            self.web_pending = Some((id, WebApply::Wallpaper)); // 语句
                            self.web_prepare(id); // 语句
                        } // 块结束
                    } // 块结束
                    if ghost_button(ui, "设为静态锁屏").clicked() {
                        // 条件分支
                        if full.is_some() {
                            // 条件分支
                            pending_apply = Some(WebApply::Lock); // 语句
                        } else {
                            // 语句
                            self.web_pending = Some((id, WebApply::Lock)); // 语句
                            self.web_prepare(id); // 语句
                        } // 块结束
                    } // 块结束
                    let static_save_lbl = match full
                        .as_ref()
                        .map(|f| (f.url_4k.is_some(), f.url_1080.is_some()))
                    {
                        Some((true, true)) => {
                            if self.web_resolution
                                == crate::infrastructure::config::WebResFilter::P1080
                            {
                                "下载静态原图 (1080P)"
                            } else {
                                "下载静态原图 (4K)"
                            }
                        }
                        Some((true, false)) => "下载静态原图 (4K)",
                        Some((false, true)) => "下载静态原图 (1080P)",
                        _ => "下载静态原图",
                    };
                    if ghost_button(ui, static_save_lbl).clicked() {
                        // 条件分支
                        if full.is_some() {
                            // 条件分支
                            pending_apply = Some(WebApply::Save); // 语句
                        } else {
                            // 语句
                            self.web_pending = Some((id, WebApply::Save)); // 语句
                            self.web_prepare(id); // 语句
                        } // 块结束
                    } // 块结束
                    if let Some(f) = &full {
                        if f.url_4k.is_some() && f.url_1080.is_some() {
                            let (alt_res, alt_lbl) = if self.web_resolution
                                == crate::infrastructure::config::WebResFilter::P1080
                            {
                                (
                                    crate::infrastructure::config::WebResFilter::Uhd4k,
                                    "切换 4K 原图",
                                )
                            } else {
                                (
                                    crate::infrastructure::config::WebResFilter::P1080,
                                    "切换 1080P 原图",
                                )
                            };
                            if ghost_button(ui, alt_lbl).clicked() {
                                self.web_resolution = alt_res;
                                self.web_full.remove(&id);
                                self.web_preview_tex = None;
                                self.web_preview_want = None;
                                self.web_pending = Some((id, WebApply::Save));
                                self.web_prepare(id);
                                self.web_persist();
                            }
                        }
                    }
                    if let Some(f) = &full {
                        // 条件分支
                        if let (Some(url), Some(name)) = (f.video.clone(), f.video_name.clone()) {
                            let active_is_4k = f.video_4k.as_deref() == Some(url.as_str());
                            let active_tag = if active_is_4k {
                                "4K"
                            } else if f.video_1080.as_deref() == Some(url.as_str()) {
                                "1080P"
                            } else {
                                ""
                            };
                            let dl_lbl = if active_tag.is_empty() {
                                "下载动态壁纸 MP4".to_string()
                            } else {
                                format!("下载 {active_tag} MP4")
                            };
                            let live_lbl = if active_tag.is_empty() {
                                "设为动态壁纸（MP4）".to_string()
                            } else {
                                format!("设为 {active_tag} 动态壁纸")
                            };
                            // 条件分支
                            if primary_button(ui, &dl_lbl).clicked() {
                                // 条件分支
                                self.web_video_download(
                                    src_idx,
                                    url.clone(),
                                    name.clone(),
                                    WebVideoAfter::Save,
                                ); // 语句
                            } // 块结束
                              // 设为动态壁纸：已下载过就直接设置，否则先下载再自动设置。
                            if ghost_button(ui, &live_lbl).clicked() {
                                // 条件分支
                                let dest = self.web_save_dir_for(src_idx).join(&name); // 变量 dest
                                if dest.is_file() {
                                    // 条件分支
                                    self.with_mpv_or_download(AfterMpv::LiveWallpaper(dest));
                                // 语句
                                } else {
                                    // 语句
                                    self.web_video_download(
                                        src_idx,
                                        url.clone(),
                                        name.clone(),
                                        WebVideoAfter::Live,
                                    ); // 语句
                                } // 块结束
                            } // 块结束
                              // 双分辨率动态壁纸（如 MotionBGs 4K）：直接给出另一档 MP4 的下载与设置按钮。
                            let alt_pair = if active_is_4k {
                                f.video_1080
                                    .clone()
                                    .map(|u| (u, format!("{}_1080p.mp4", f.id), "1080P"))
                            } else {
                                f.video_4k
                                    .clone()
                                    .map(|u| (u, format!("{}_4k.mp4", f.id), "4K"))
                            };
                            if let Some((alt_url, alt_name, alt_tag)) = alt_pair {
                                if ghost_button(ui, &format!("下载 {alt_tag} MP4")).clicked() {
                                    self.web_video_download(
                                        src_idx,
                                        alt_url.clone(),
                                        alt_name.clone(),
                                        WebVideoAfter::Save,
                                    );
                                }
                                if ghost_button(ui, &format!("设为 {alt_tag} 动态壁纸")).clicked()
                                {
                                    let dest = self.web_save_dir_for(src_idx).join(&alt_name);
                                    if dest.is_file() {
                                        self.with_mpv_or_download(AfterMpv::LiveWallpaper(dest));
                                    } else {
                                        self.web_video_download(
                                            src_idx,
                                            alt_url,
                                            alt_name,
                                            WebVideoAfter::Live,
                                        );
                                    }
                                }
                            }
                            // 设为锁屏：Windows 锁屏只能设置静态图片，这里从视频截取一帧作为锁屏海报。
                            if ghost_button(ui, "设为静态锁屏帧").clicked() {
                                // 条件分支
                                let dest = self.web_save_dir_for(src_idx).join(&name); // 变量 dest
                                if dest.is_file() {
                                    // 条件分支
                                    self.with_mpv_or_download(AfterMpv::LockVideo(dest));
                                // 语句
                                } else {
                                    // 语句
                                    self.web_video_download(
                                        src_idx,
                                        url.clone(),
                                        name.clone(),
                                        WebVideoAfter::Lock,
                                    ); // 语句
                                } // 块结束
                            } // 块结束
                              // 用「原视频」加入轮播：轮播轮到该条目时以 mpv 播放动态壁纸（Windows）。
                            let dest = self.web_save_dir_for(src_idx).join(&name); // 变量 dest
                            let in_pl = self.in_playlist(&dest); // 变量 in_pl
                            let lbl = if in_pl {
                                "移出轮播(原视频)"
                            } else {
                                "＋ 轮播(原视频)"
                            }; // 变量 lbl
                            if ghost_button(ui, lbl).clicked() {
                                // 条件分支
                                if in_pl {
                                    // 条件分支
                                    self.remove_from_playlist(&dest); // 语句
                                } else if dest.is_file() {
                                    // 条件分支
                                    self.add_to_playlist(&dest); // 语句
                                    self.status = "原视频已加入轮播清单".to_string();
                                // 语句
                                } else {
                                    // 语句
                                    self.web_video_download(
                                        src_idx,
                                        url.clone(),
                                        name.clone(),
                                        WebVideoAfter::Playlist,
                                    ); // 语句
                                } // 块结束
                            } // 块结束
                        } // 块结束
                    } // 块结束
                    if crate::application::service::wallpaper::livewall::active_video().is_some() {
                        // 条件分支
                        if ghost_button(ui, "停止动态壁纸").clicked() {
                            // 条件分支
                            self.dispatch_live(LiveCmd::Stop); // 语句
                            self.status = "已停止动态壁纸".to_string(); // 语句
                        } // 块结束
                    } // 块结束
                    if self.web_video_active() {
                        // 条件分支
                        chip(ui, "动态壁纸下载中…", theme::accent_soft(), theme::accent());
                        // 调用 chip
                    } // 块结束
                    if self.mpv_dl_busy {
                        // 条件分支
                        chip(ui, "正在下载 mpv…", theme::accent_soft(), theme::accent());
                        // 调用 chip
                    } // 块结束
                    if let Some(it) = &item {
                        // 条件分支
                        if ghost_button(ui, "打开图片页面").clicked() {
                            // 条件分支
                            open_url(&it.page); // 调用 open_url
                        } // 块结束
                    } // 块结束
                    if star_button(ui, fav) {
                        // 条件分支
                        toggle_fav = true; // 语句
                    } // 块结束
                    if let Some(f) = &full {
                        // 条件分支
                        let in_pl = self.in_playlist(&f.path); // 变量 in_pl
                                                               // 封面原图加入轮播；动态条目另有「＋ 轮播(原视频)」按钮。
                        let lbl = if in_pl {
                            "移出静态轮播(原图)"
                        } else {
                            "＋ 静态轮播(原图)"
                        }; // 变量 lbl
                        if ghost_button(ui, lbl).clicked() {
                            // 条件分支
                            toggle_playlist = true; // 语句
                        } // 块结束
                    } // 块结束
                    if ghost_button(ui, "‹ 上一张").clicked() && has_prev {
                        // 条件分支
                        self.web_step(&ui.ctx().clone(), -1); // 语句
                    } // 块结束
                    if ghost_button(ui, "下一张 ›").clicked() && has_next {
                        // 条件分支
                        self.web_step(&ui.ctx().clone(), 1); // 语句
                    } // 块结束
                    if ghost_button(ui, "关闭预览").clicked() {
                        // 条件分支
                        close = true; // 语句
                    } // 块结束
                    if full.is_none() {
                        // 条件分支
                        ui.label(
                            // 语句
                            RichText::new("原图下载中，完成后自动执行所选操作") // 调用 new
                                .size(10.5) // 语句
                                .color(theme::subtext()), // 语句
                        ); // 块结束
                    } // 块结束
                }); // 语句
            }); // 语句

        if toggle_fav {
            // 条件分支
            if let Some(it) = &item {
                // 条件分支
                self.web_toggle_fav(it); // 语句
            } // 块结束
        } // 块结束
        if toggle_playlist {
            // 条件分支
            if let Some(f) = self.web_full.get(&id).cloned().flatten() {
                // 条件分支
                if self.in_playlist(&f.path) {
                    // 条件分支
                    self.remove_from_playlist(&f.path); // 语句
                } else {
                    // 语句
                    self.add_to_playlist(&f.path); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        if close {
            // 条件分支
            self.web_preview_id = None; // 语句
            self.web_preview_tex = None; // 语句
            self.web_preview_want = None; // 语句
        } // 块结束
        if let Some(kind) = pending_apply {
            // 条件分支
            if let Some(Some(f)) = self.web_full.get(&id).cloned() {
                // 条件分支
                self.apply_web_full(kind, &f); // 语句
            } // 块结束
        } // 块结束
    } // 块结束

    fn web_card(
        &mut self,
        ui: &mut egui::Ui,
        it: &crate::infrastructure::provider::websrc::Item,
        cell_w: f32,
    ) {
        // 函数 web_card
        let referer = crate::infrastructure::provider::websrc::SOURCES[it
            .src
            .min(crate::infrastructure::provider::websrc::SOURCES.len() - 1)]
        .referer; // 变量 referer
        let img_h = (cell_w * 0.6).round().max(72.0); // 变量 img_h
        let selected = self.web_preview_id == Some(it.uid()); // 变量 selected
        let stroke = if selected {
            // 变量 stroke
            Stroke::new(2.0_f32, theme::accent()) // 调用 new
        } else {
            // 语句
            Stroke::new(1.0_f32, theme::border()) // 调用 new
        }; // 块结束
        let inner = egui::Frame::none() // 变量 inner
            .fill(theme::card()) // 语句
            .stroke(stroke) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .inner_margin(egui::Margin::same(CARD_PAD + 2.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.vertical(|ui| {
                    // 语句
                    ui.set_min_width(cell_w); // 语句
                    ui.set_max_width(cell_w); // 语句
                    let (rect, resp) = // 调用 let
                        ui.allocate_exact_size(Vec2::new(cell_w, img_h), egui::Sense::click()); // 语句
                    if ui.is_rect_visible(rect) // 条件分支
                        && !self.web_thumbs.contains_key(&it.thumb) // 语句
                        && !self.web_thumb.is_requested(&it.thumb)
                    // 语句
                    {
                        // 语句
                        self.web_thumb.request(&it.thumb, referer); // 语句
                    } // 块结束
                    {
                        // 语句
                        let painter = ui.painter(); // 变量 painter
                        painter.rect_filled(rect, Rounding::same(9.0), theme::extreme()); // 语句
                        match self.web_thumbs.get(&it.thumb) {
                            // 分支匹配
                            Some(Some(tex)) => {
                                // 匹配分支
                                let ts = tex.size(); // 变量 ts
                                let tw = ts[0] as f32; // 变量 tw
                                let th = ts[1] as f32; // 变量 th
                                if tw > 0.0 && th > 0.0 {
                                    // 条件分支
                                    let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                    let size = Vec2::new(tw * s, th * s); // 变量 size
                                    let ir = egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                    painter.image(
                                        // 语句
                                        tex.id(), // 语句
                                        ir,       // 语句
                                        egui::Rect::from_min_max(
                                            egui::pos2(0.0, 0.0),
                                            egui::pos2(1.0, 1.0),
                                        ), // 字段 egui
                                        Color32::WHITE, // 字段 Color32
                                    ); // 块结束
                                } // 块结束
                            } // 块结束
                            Some(None) => {
                                // 匹配分支
                                painter.text(
                                    // 语句
                                    rect.center(),                    // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "无法加载",                       // 语句
                                    egui::FontId::proportional(12.0), // 字段 egui
                                    theme::subtext(),                 // 字段 theme
                                ); // 块结束
                            } // 块结束
                            None => {
                                // 匹配分支
                                painter.text(
                                    // 语句
                                    rect.center(),                    // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "载入中…",                        // 语句
                                    egui::FontId::proportional(12.0), // 字段 egui
                                    theme::subtext(),                 // 字段 theme
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        if it.is_video {
                            // 条件分支
                            let badge = egui::Rect::from_min_size(
                                rect.left_top() + Vec2::new(6.0, 6.0),
                                Vec2::new(92.0, 20.0),
                            ); // 变量 badge
                            painter.rect_filled(badge, Rounding::same(9.0), theme::accent()); // 语句
                            painter.text(
                                badge.center(),
                                egui::Align2::CENTER_CENTER,
                                "▶ 动态壁纸",
                                egui::FontId::proportional(10.0),
                                Color32::WHITE,
                            ); // 语句
                        } // 块结束
                        if let Some(res_label) = it.resolution.badge(self.web_resolution) {
                            let badge_w = if res_label.len() > 6 { 64.0 } else { 48.0 };
                            let rbadge = egui::Rect::from_min_size(
                                egui::pos2(rect.right() - badge_w - 6.0, rect.top() + 6.0),
                                Vec2::new(badge_w, 20.0),
                            );
                            let is_4k = matches!(
                                it.resolution,
                                crate::infrastructure::config::ResolutionTag::Uhd4k
                                    | crate::infrastructure::config::ResolutionTag::Both1080And4k
                            ) && self.web_resolution
                                != crate::infrastructure::config::WebResFilter::P1080;
                            let bg = if is_4k {
                                theme::accent()
                            } else {
                                Color32::from_rgba_unmultiplied(24, 30, 44, 210)
                            };
                            painter.rect_filled(rbadge, Rounding::same(9.0), bg);
                            painter.text(
                                rbadge.center(),
                                egui::Align2::CENTER_CENTER,
                                res_label,
                                egui::FontId::proportional(10.0),
                                Color32::WHITE,
                            );
                        }
                        if resp.hovered() {
                            // 条件分支
                            painter.rect_filled(
                                rect,
                                Rounding::same(9.0),
                                Color32::from_black_alpha(70),
                            ); // 语句
                            let pill =
                                egui::Rect::from_center_size(rect.center(), Vec2::new(104.0, 30.0)); // 变量 pill
                            painter.rect_filled(pill, Rounding::same(15.0), theme::accent()); // 语句
                            painter.text(
                                // 语句
                                pill.center(),                    // 语句
                                egui::Align2::CENTER_CENTER,      // 字段 egui
                                "查看 / 操作",                    // 语句
                                egui::FontId::proportional(12.5), // 字段 egui
                                Color32::WHITE,                   // 字段 Color32
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                    if resp.hovered() {
                        // 条件分支
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        // 语句
                    } // 块结束
                    if resp.clicked() {
                        // 条件分支
                        let ctx = ui.ctx().clone(); // 变量 ctx
                        self.web_open_preview(&ctx, it.uid()); // 语句
                    } // 块结束
                    ui.add_space(8.0); // 语句
                    ui.add(egui::Label::new(
                        // 语句
                        RichText::new(ellipsis(&it.title, 18)) // 调用 new
                            .size(12.0) // 语句
                            .strong() // 语句
                            .color(theme::text()), // 语句
                    )); // 语句
                    ui.add_space(3.0); // 语句
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        egui::Frame::none() // 调用 none
                            .fill(theme::extreme()) // 语句
                            .rounding(Rounding::same(6.0)) // 语句
                            .inner_margin(egui::Margin::symmetric(7.0, 2.0)) // 语句
                            .show(ui, |ui| {
                                // 语句
                                ui.label(
                                    RichText::new(format!("#{}", it.id))
                                        .size(9.5)
                                        .color(theme::subtext()),
                                ); // 语句
                            }); // 语句
                        let fav = self.web_is_fav(it); // 变量 fav
                        if star_button(ui, fav) {
                            // 条件分支
                            self.web_toggle_fav(it); // 语句
                        } // 块结束
                        if selected {
                            // 条件分支
                            ui.label(RichText::new("● 预览中").size(11.0).color(theme::accent()));
                            // 语句
                        } // 块结束
                    }); // 语句
                }); // 语句
            }); // 语句
        if inner.response.hovered() && !selected {
            // 条件分支
            ui.painter().rect_stroke(
                // 语句
                inner.response.rect,                   // 语句
                Rounding::same(14.0),                  // 字段 Rounding
                Stroke::new(1.5_f32, theme::accent()), // 字段 Stroke
            ); // 块结束
        } // 块结束
        if selected {
            theme::paint_rect_glow(
                ui.painter(),
                inner.response.rect,
                Rounding::same(14.0),
                theme::glow(),
                34,
            );
        }
    } // 块结束

    fn draw_header(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        // 函数 draw_header
        if self.compact && self.nav_from_mobile {
            return;
        }
        let (mx, my) = if self.compact {
            // 调用 let
            (12.0, 9.0) // 语句
        } else if is_narrow(ctx) {
            // 条件分支
            (14.0, 10.0) // 语句
        } else {
            // 语句
            (20.0, 13.0) // 语句
        }; // 块结束
        let glass = theme::material(theme::GlassLevel::Modal);
        let edge = if self.compact { 6.0 } else { 10.0 };
        egui::TopBottomPanel::top("hdr") // 调用 top
            .frame(
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(glass.fill_bottom)
                    .stroke(Stroke::new(1.0_f32, glass.stroke))
                    .rounding(Rounding::same(16.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 8.0),
                        blur: 30.0,
                        spread: 0.0,
                        color: glass.shadow,
                    })
                    .outer_margin(egui::Margin {
                        left: edge,
                        right: edge,
                        top: if self.compact { 4.0 } else { 8.0 },
                        bottom: 3.0,
                    })
                    // 顶部再叠加 Android 状态栏安全区，标题不再被状态栏遮挡。
                    .inner_margin(egui::Margin::symmetric(mx, my + self.safe_top)), // 语句
            ) // 块结束
            .show(ctx, |ui| {
                // 语句
                let full = ui.max_rect(); // 变量 full
                theme::paint_noise(ui, full, glass.noise_alpha);
                ui.horizontal(|ui| {
                    // 语句
                    if !self.compact {
                        // 条件分支
                        if ghost_button(ui, "☰")
                            .on_hover_text("显示 / 隐藏侧栏")
                            .clicked()
                        {
                            // 条件分支
                            actions.push(Action::ToggleSidebar); // 语句
                        } // 块结束
                        ui.add_space(2.0); // 语句
                    } // 块结束
                      // Brand mark
                    let logo_size = if self.compact { 34.0 } else { 40.0 }; // 变量 logo_size
                    let (logo, _) = // 调用 let
                        ui.allocate_exact_size(egui::vec2(logo_size, logo_size), egui::Sense::hover()); // 语句
                    theme::paint_brand_plate(ui.painter(), logo, 12.0);
                    paint_brand(ui.painter(), logo);
                    if self.compact {
                        // 手机 / 窄窗：品牌文字会把页面名和主题按钮挤出屏幕，
                        // 这里只保留品牌图标，后面直接接当前页名。
                        ui.add_space(8.0);
                    } else {
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Wallpaper Studio")
                                    .size(18.0)
                                    .strong()
                                    .color(theme::text()),
                            );
                            ui.label(
                                RichText::new("桌面壁纸 · 固定与轮播")
                                    .size(11.0)
                                    .color(theme::subtext()),
                            );
                        });
                        ui.add_space(10.0);
                    }
                    // v3：顶栏主体是「一级分区 › 当前页」面包屑 + 本页说明。
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            // 窄窗顶部空间紧张，只留页名；面包屑只在桌面上出现。
                            if !self.compact {
                                let code = if self.tab.is_global() {
                                    "SYSTEM"
                                } else {
                                    section_code(self.tab.section())
                                };
                                ui.label(
                                    RichText::new(format!("{code} //"))
                                        .font(egui::FontId::monospace(8.5))
                                        .color(theme::accent()),
                                );
                            }
                            ui.label(
                                RichText::new(self.tab.mobile_title())
                                    .size(if self.compact { 14.5 } else { 16.0 })
                                    .strong()
                                    .color(theme::text()),
                            );
                        });
                        if !self.compact {
                            ui.label(
                                RichText::new(tab_subtitle(self.tab))
                                    .size(10.5)
                                    .color(theme::faint()),
                            );
                        }
                    });
                    if !self.compact {
                        ui.add_space(8.0);
                        // 按一级分区给对应的状态胶囊（下面是二级页的细分状态）。
                        match self.tab.section() {
                            Section::Sense => {
                                let st = self.sense.status(Instant::now());
                                let (text, color) = match st.presence {
                                    crate::application::service::sense::Presence::Present => {
                                        ("保护中 · 在场", theme::mint())
                                    }
                                    crate::application::service::sense::Presence::Countdown => {
                                        ("倒计时中", theme::amber())
                                    }
                                    crate::application::service::sense::Presence::Locked => {
                                        ("已锁定", theme::subtext())
                                    }
                                    crate::application::service::sense::Presence::Stranger => {
                                        ("陌生人锁定", theme::danger())
                                    }
                                    crate::application::service::sense::Presence::Unknown => {
                                        if self.sense_cam_live {
                                            ("等待首帧", theme::faint())
                                        } else if self.sense_cam_error.is_some() {
                                            ("无摄像头 · 感知暂停", theme::faint())
                                        } else {
                                            ("摄像头连接中", theme::faint())
                                        }
                                    }
                                };
                                ui_kit::status_pill(ui, text, color);
                                if self.sense_cam_live {
                                    ui_kit::badge(
                                        ui,
                                        &format!(
                                            "验证失败 {}/{}",
                                            self.sense_verify_failures,
                                            self.cfg.sense.verify_fail_limit
                                        ),
                                        theme::extreme(),
                                        theme::subtext(),
                                    );
                                } else {
                                    ui_kit::badge(
                                        ui,
                                        if self.sense_cam_error.is_some() {
                                            "摄像头未连接"
                                        } else {
                                            "摄像头连接中"
                                        },
                                        theme::extreme(),
                                        theme::subtext(),
                                    );
                                }
                                ui_kit::badge(
                                    ui,
                                    &format!("今日已锁 {}", self.sense_stats.locked),
                                    theme::extreme(),
                                    theme::subtext(),
                                );
                            }
                            Section::Hardware => {
                                if self.tab == Tab::Keyboard {
                                    let ready = self
                                        .armoury
                                        .as_ref()
                                        .map(|w| w.snap_keyboard.health_ok())
                                        .unwrap_or(false);
                                    ui_kit::status_pill(
                                        ui,
                                        if ready {
                                            "键盘在线"
                                        } else {
                                            "键盘未连接"
                                        },
                                        if ready { theme::mint() } else { theme::amber() },
                                    );
                                    if let Some(kb) = self
                                        .armoury
                                        .as_ref()
                                        .map(|w| &w.snap_keyboard)
                                        .filter(|k| k.health_ok())
                                    {
                                        ui_kit::badge(
                                            ui,
                                            &format!("固件 {}", kb.firmware),
                                            theme::extreme(),
                                            theme::subtext(),
                                        );
                                    }
                                } else if self.tab == Tab::Mouse {
                                    let ready = self
                                        .armoury
                                        .as_ref()
                                        .map(|w| w.snap_mouse.health_ok())
                                        .unwrap_or(false);
                                    ui_kit::status_pill(
                                        ui,
                                        if ready {
                                            "鼠标在线"
                                        } else {
                                            "鼠标未连接"
                                        },
                                        if ready { theme::mint() } else { theme::amber() },
                                    );
                                    if let Some(ms) = self
                                        .armoury
                                        .as_ref()
                                        .map(|w| &w.snap_mouse)
                                        .filter(|m| m.health_ok())
                                    {
                                        ui_kit::badge(
                                            ui,
                                            &format!("HID {}", ms.hid_version),
                                            theme::extreme(),
                                            theme::subtext(),
                                        );
                                    }
                                } else {
                                    let ready = self
                                        .armoury
                                        .as_ref()
                                        .map(|w| {
                                            w.snap_aura
                                                .health
                                                .as_ref()
                                                .map(|h| h.ok())
                                                .unwrap_or(false)
                                        })
                                        .unwrap_or(false);
                                    ui_kit::status_pill(
                                        ui,
                                        if ready {
                                            "Aura 在线"
                                        } else {
                                            "Aura 不可用"
                                        },
                                        if ready { theme::mint() } else { theme::amber() },
                                    );
                                }
                            }
                            Section::Wallpaper => {
                                let mode = if self.cfg.mode == Mode::Slideshow {
                                    "轮播"
                                } else {
                                    "固定"
                                };
                                let mode_chip = ui.add(
                                    egui::Button::new(
                                        RichText::new(mode)
                                            .size(11.5)
                                            .strong()
                                            .color(theme::accent()),
                                    )
                                    .fill(theme::accent_soft())
                                    .rounding(Rounding::same(20.0))
                                    .min_size(egui::vec2(0.0, 22.0)),
                                );
                                if mode_chip.clicked() {
                                    actions.push(Action::ToggleMode);
                                }
                                mode_chip.on_hover_text(if self.cfg.mode == Mode::Slideshow {
                                    "点击切换为固定壁纸"
                                } else {
                                    "点击切换为轮播"
                                });
                                if self.cfg.mode == Mode::Slideshow {
                                    if self.cfg.running {
                                        chip(ui, "● 运行中", theme::accent_soft(), theme::ok());
                                    } else {
                                        chip(ui, "已暂停", theme::extreme(), theme::subtext());
                                    }
                                }
                            }
                            Section::Music | Section::Video => {
                                if self.media_state.active {
                                    let label = if self.media_state.paused {
                                        "已暂停"
                                    } else {
                                        "正在播放"
                                    };
                                    ui_kit::status_pill(
                                        ui,
                                        label,
                                        if self.media_state.paused {
                                            theme::amber()
                                        } else {
                                            theme::mint()
                                        },
                                    );
                                    ui_kit::badge(
                                        ui,
                                        &format!(
                                            "{} / {}",
                                            crate::application::service::media::format_time(
                                                self.media_state.time
                                            ),
                                            crate::application::service::media::format_time(
                                                self.media_state.duration
                                            )
                                        ),
                                        theme::extreme(),
                                        theme::subtext(),
                                    );
                                } else {
                                    ui_kit::status_pill(ui, "待播放", theme::faint());
                                }
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // 语句
                        if self.compact {
                            // 条件分支
                            // Theme toggle lives in the header on mobile (the
                            // sidebar, where it normally sits, is hidden).
                            let dark = self.cfg.theme == 1;
                            let (br, resp) = ui
                                .allocate_exact_size(egui::vec2(38.0, 34.0), egui::Sense::click());
                            paint_theme_icon(ui.painter(), br, dark, theme::subtext());
                            if resp.on_hover_text("切换浅色 / 深色主题").clicked() {
                                actions.push(Action::ToggleTheme);
                            }
                        } // 块结束
                    }); // 语句
                }); // 语句
                    // 顶部内高光：悬浮玻璃舱的边界。
                ui.painter().line_segment(
                    [
                        egui::pos2(full.left() + 18.0, full.top() + 1.0),
                        egui::pos2(full.right() - 18.0, full.top() + 1.0),
                    ],
                    Stroke::new(1.0_f32, glass.highlight),
                );
            }); // 语句
    } // 块结束

    /// 移动端详情页标题栏：返回按钮 + 页面标题，保持独立页面的方向感。
    fn draw_detail_header(&self, ui: &mut egui::Ui, title: &str) -> bool {
        let mut close = false;
        egui::Frame::none()
            .fill(theme::card())
            .stroke(Stroke::new(1.0_f32, theme::border()))
            .rounding(Rounding::same(14.0))
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ghost_button(ui, "‹ 返回").clicked() {
                        close = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(title)
                                .size(16.0)
                                .strong()
                                .color(theme::text()),
                        );
                    });
                });
            });
        ui.add_space(10.0);
        close
    }

    /// 本地壁纸详情页：大图、文件信息、壁纸 / 锁屏 / 轮播操作集中在一页。
    fn ui_local_detail(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) -> bool {
        let Some(path) = self.detail_path.clone() else {
            return true;
        };
        if self.draw_detail_header(ui, "壁纸详情") {
            return true;
        }

        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let is_video = crate::application::service::wallpaper::thumbs::is_video_file(&path);
        let is_current = self.current_path().as_deref() == Some(path.as_path());
        let tex = self
            .preview
            .as_ref()
            .filter(|(p, _)| *p == path)
            .map(|(_, t)| t.clone());
        let meta = std::fs::metadata(&path).ok();

        egui::Frame::none()
            .fill(theme::card())
            .stroke(Stroke::new(1.0_f32, theme::border()))
            .rounding(Rounding::same(16.0))
            .shadow(egui::epaint::Shadow {
                offset: egui::vec2(0.0, 3.0),
                blur: 14.0,
                spread: 0.0,
                color: theme::shadow(),
            })
            .inner_margin(egui::Margin::same(14.0))
            .show(ui, |ui| {
                let width = ui.available_width();
                let height = preview_img_height(ui.ctx(), 0.46);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, Rounding::same(12.0), theme::extreme());
                match &tex {
                    Some(tex) => {
                        let ts = tex.size();
                        let tw = ts[0] as f32;
                        let th = ts[1] as f32;
                        if tw > 0.0 && th > 0.0 {
                            let scale = (rect.width() / tw).min(rect.height() / th);
                            let ir = egui::Rect::from_center_size(
                                rect.center(),
                                Vec2::new(tw * scale, th * scale),
                            );
                            painter.image(
                                tex.id(),
                                ir,
                                egui::Rect::from_min_max(
                                    egui::pos2(0.0, 0.0),
                                    egui::pos2(1.0, 1.0),
                                ),
                                Color32::WHITE,
                            );
                        }
                    }
                    None => {
                        painter.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            if is_video {
                                "▶ 正在准备预览…"
                            } else {
                                "正在加载预览…"
                            },
                            egui::FontId::proportional(14.0),
                            theme::subtext(),
                        );
                    }
                }
                ui.add_space(12.0);
                ui.label(
                    RichText::new(ellipsis(&name, 44))
                        .size(16.0)
                        .strong()
                        .color(theme::text()),
                );
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    if is_video {
                        chip(ui, "🎬 动态壁纸", theme::accent(), Color32::WHITE);
                    } else {
                        chip(ui, "🖼 静态壁纸", theme::extreme(), theme::text());
                    }
                    if is_current {
                        chip(ui, "当前壁纸", theme::ok(), Color32::WHITE);
                    }
                    if let Some(m) = &meta {
                        chip(
                            ui,
                            &format!("{:.1} MB", m.len() as f32 / 1024.0 / 1024.0),
                            theme::extreme(),
                            theme::subtext(),
                        );
                    }
                });
                if let Some(folder) = path.parent() {
                    ui.add_space(7.0);
                    ui.label(
                        RichText::new(ellipsis(&folder.display().to_string(), 58))
                            .size(11.5)
                            .color(theme::subtext()),
                    );
                }
                ui.add_space(14.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, "设为壁纸").clicked() {
                        actions.push(Action::SetPath(path.clone()));
                    }
                    if is_video && ghost_button(ui, "设为静态锁屏帧").clicked() {
                        actions.push(Action::LockVideo(path.clone()));
                    }
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let in_pl = self.in_playlist(&path);
                    let label = if in_pl {
                        "移出轮播"
                    } else {
                        "+ 加入轮播"
                    };
                    if ghost_button(ui, label).clicked() {
                        if in_pl {
                            self.remove_from_playlist(&path);
                        } else {
                            self.add_to_playlist(&path);
                            self.precache_live_posters();
                        }
                    }
                    if ghost_button(ui, "打开目录").clicked() {
                        actions.push(Action::OpenFolder);
                    }
                });
            });
        ui.add_space(14.0);
        false
    }

    /// 左侧两级导航：72px 一级分区栏 + 152px 二级子页栏。
    ///
    /// 一级只放「壁纸 / 硬件 / 智能感知」这类大块，二级放该块下的具体页面。
    /// 一级栏底部固定「设置 / 关于 / 主题」，它们不属于任何业务分区。
    fn draw_sidebar(&mut self, ctx: &egui::Context) {
        if self.cfg.sidebar_hidden {
            return;
        }
        let section = self.tab.section();
        // 设置 / 关于不属于任何业务分区，打开时一级栏不高亮任何分区。
        let on_global = self.tab.is_global();
        let mut goto: Option<Tab> = None;
        let mut new_section: Option<Section> = None;

        // ---- 一级：分区栏 -------------------------------------------------
        let rail_glass = theme::material(theme::GlassLevel::Modal);
        egui::SidePanel::left("nav_sections")
            .resizable(false)
            .exact_width(86.0)
            .frame(
                egui::Frame::none()
                    .fill(rail_glass.fill_bottom)
                    .stroke(Stroke::new(1.0_f32, rail_glass.stroke))
                    .rounding(Rounding::same(16.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 10.0),
                        blur: 32.0,
                        spread: 0.0,
                        color: rail_glass.shadow,
                    })
                    .outer_margin(egui::Margin {
                        left: 10.0,
                        right: 6.0,
                        top: 2.0,
                        bottom: 10.0,
                    })
                    .inner_margin(egui::Margin::symmetric(0.0, 12.0)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                theme::paint_noise(ui, r, rail_glass.noise_alpha);
                ui.vertical_centered(|ui| {
                    let (logo, _) = ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(logo, Rounding::same(11.0), theme::accent());
                    paint_brand(ui.painter(), logo);
                });
                ui.add_space(12.0);
                for s in Section::ALL {
                    if section_button(ui, s, !on_global && section == s) {
                        new_section = Some(s);
                    }
                    ui.add_space(3.0);
                }
                // 底部：全局工具页 + 主题 + 版本。
                egui::TopBottomPanel::bottom("nav_rail_foot")
                    .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
                    .show_inside(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            let dark = self.cfg.theme == 1;
                            if theme_rail_button(ui, dark) {
                                self.cfg.theme = if dark { 0 } else { 1 };
                            }
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                    .size(8.0)
                                    .color(theme::faint()),
                            );
                        });
                    });
            });

        // ---- 二级：子页栏 -------------------------------------------------
        let page_glass = theme::material(theme::GlassLevel::Modal);
        egui::SidePanel::left("nav_pages")
            .resizable(false)
            .exact_width(168.0)
            .frame(
                egui::Frame::none()
                    .fill(page_glass.fill_bottom)
                    .stroke(Stroke::new(1.0_f32, page_glass.stroke))
                    .rounding(Rounding::same(16.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 10.0),
                        blur: 32.0,
                        spread: 0.0,
                        color: page_glass.shadow,
                    })
                    .outer_margin(egui::Margin {
                        left: 0.0,
                        right: 10.0,
                        top: 2.0,
                        bottom: 10.0,
                    })
                    .inner_margin(egui::Margin::symmetric(10.0, 12.0)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                theme::paint_noise(ui, r, page_glass.noise_alpha);
                if on_global {
                    ui.label(
                        RichText::new("工具")
                            .size(13.0)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new("全局设置 · 关于本程序")
                            .size(9.5)
                            .color(theme::faint()),
                    );
                    ui.add_space(10.0);
                } else {
                    ui.label(
                        RichText::new(section.label())
                            .size(13.0)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(section_hint(section))
                            .size(9.5)
                            .color(theme::faint()),
                    );
                    ui.add_space(10.0);
                    for t in section.children() {
                        if matches!(*t, Tab::Keyboard | Tab::Mouse)
                            && self.tab != *t
                            && !self.hardware_tab_visible(*t)
                        {
                            continue;
                        }
                        if subpage_button(ui, *t, self.tab == *t) {
                            goto = Some(*t);
                        }
                        ui.add_space(2.0);
                    }
                }
                // 全局工具页常驻在二级栏底部，任何分区都能一键到。
                egui::TopBottomPanel::bottom("nav_pages_foot")
                    .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
                    .show_inside(ui, |ui| {
                        // 工具页已经在正文里时不重复列一遍。
                        if !on_global {
                            ui.add_space(4.0);
                            let (sep, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(sep, Rounding::ZERO, theme::border());
                            ui.add_space(6.0);
                        }
                        for t in [Tab::Settings, Tab::About] {
                            if subpage_button(ui, t, self.tab == t) {
                                goto = Some(t);
                            }
                            ui.add_space(2.0);
                        }
                    });
            });

        if let Some(s) = new_section {
            if s != section || self.tab.is_global() {
                goto = Some(s.default_tab());
            }
        }
        if let Some(t) = goto {
            self.tab = t;
            self.detail_path = None;
            self.web_preview_id = None;
            self.web_preview_tex = None;
            self.web_preview_want = None;
        }
    }

    /// Compact bottom navigation bar (phones/tablets, narrow windows).
    fn draw_bottom_nav(&mut self, ctx: &egui::Context) {
        // 函数 draw_bottom_nav
        if self.nav_from_mobile {
            return;
        }
        egui::TopBottomPanel::bottom("mobilenav") // 调用 bottom
            // 底部叠加 Android 虚拟导航 / 手势条安全区，避免被系统栏遮挡。
            .exact_height(74.0 + self.safe_bottom) // 语句
            .frame(
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(theme::surface())
                    .stroke(Stroke::new(
                        1.0_f32,
                        theme::material(theme::GlassLevel::Modal).stroke,
                    ))
                    .rounding(Rounding::same(18.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 8.0),
                        blur: 26.0,
                        spread: 0.0,
                        color: theme::material(theme::GlassLevel::Modal).shadow,
                    })
                    .outer_margin(egui::Margin {
                        left: 8.0,
                        right: 8.0,
                        top: 2.0,
                        bottom: 8.0 + self.safe_bottom,
                    })
                    .inner_margin(egui::Margin {
                        // 语句
                        left: 6.0,   // 字段 left
                        right: 6.0,  // 字段 right
                        top: 6.0,    // 字段 top
                        bottom: 6.0, // 字段 bottom
                    }), // 语句
            ) // 块结束
            .show(ctx, |ui| {
                // 语句
                theme::paint_noise(ui, ui.max_rect(), 4);
                // 移动端底部是一级菜单：与桌面侧栏共用 Section::ALL，
                // 这样以后加音乐 / 视频等分区时，手机端不会漏项。
                // 「设置」是全局工具页，在底栏最右侧保留一个紧凑入口，
                // 不占一级菜单的位数，也不把音乐 / 视频挤出去。
                let items = Section::ALL;
                let slots = items.len() as f32; // 变量 slots
                                                // 最右侧留一个紧凑工具位给「设置」，5 个一级菜单平分其余宽度。
                let tool_w = (ui.available_width() * 0.15).clamp(42.0, 54.0);
                let w = (ui.available_width() - tool_w) / slots; // 变量 w
                ui.horizontal(|ui| {
                    // 语句
                    ui.spacing_mut().item_spacing.x = 0.0; // 语句
                                                           // 全局工具页打开时，一级菜单一个都不高亮。
                    let cur_section = if self.tab.is_global() {
                        None
                    } else {
                        Some(self.tab.section())
                    };
                    for sec in items {
                        // 循环
                        let selected = cur_section == Some(sec);
                        if bottom_nav_section_button(ui, sec, selected, w) {
                            // 条件分支
                            self.tab = sec.default_tab(); // 语句
                            self.nav_from_mobile = true;
                            self.detail_path = None;
                            self.web_preview_id = None;
                            self.web_preview_tex = None;
                            self.web_preview_want = None;
                        } // 块结束
                    } // 块结束
                    if bottom_nav_button(
                        ui,
                        Tab::Settings,
                        "通用设置",
                        self.tab == Tab::Settings,
                        tool_w,
                    ) {
                        self.tab = Tab::Settings;
                        self.nav_from_mobile = true;
                        self.detail_path = None;
                        self.web_preview_id = None;
                        self.web_preview_tex = None;
                        self.web_preview_want = None;
                    }
                }); // 语句
            }); // 语句
    } // 块结束

    fn draw_status_bar(&self, ctx: &egui::Context) {
        // 函数 draw_status_bar
        let glass = theme::material(theme::GlassLevel::Soft);
        egui::TopBottomPanel::bottom("status") // 调用 bottom
            .frame(
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0_f32, glass.stroke))
                    .rounding(Rounding::same(12.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 4.0),
                        blur: 18.0,
                        spread: 0.0,
                        color: glass.shadow,
                    })
                    .outer_margin(egui::Margin {
                        left: 10.0,
                        right: 10.0,
                        top: 2.0,
                        bottom: 8.0,
                    })
                    .inner_margin(egui::Margin::symmetric(18.0, 6.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| {
                // 语句
                let r = ui.max_rect();
                theme::paint_noise(ui, r, glass.noise_alpha);
                ui.horizontal(|ui| {
                    // 语句
                    let healthy = !self.status.contains("失败")
                        && !self.status.contains("错误")
                        && !self.status.contains("不可用");
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), egui::Sense::hover());
                    let color = if healthy {
                        theme::mint()
                    } else {
                        theme::amber()
                    };
                    ui.painter()
                        .circle_filled(dot.center(), 6.0, ui_kit::with_alpha(color, 34));
                    ui.painter().circle_filled(dot.center(), 2.6, color);
                    ui.label(
                        RichText::new("SYS //")
                            .font(egui::FontId::monospace(8.5))
                            .color(theme::faint()),
                    );
                    ui.label(
                        RichText::new(&self.status)
                            .size(12.0)
                            .color(theme::subtext()),
                    ); // 语句
                    if !self.compact {
                        // 条件分支
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // 语句
                            let hint = if self.hotkey.is_registered() {
                                // 变量 hint
                                format!("{} 后台 / 唤回", self.hotkey.label()) // 语句
                            } else {
                                // 语句
                                "全局快捷键不可用".to_string() // 语句
                            }; // 块结束
                            ui.label(RichText::new(hint).size(11.0).color(theme::subtext()));
                            // 语句
                        }); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
    } // 块结束

    /// 手机端功能页顶部：返回上一级 + 页面标题 + 主题切换，固定在屏幕顶部。
    fn draw_mobile_page_header(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
        let mut back = false;
        let glass = theme::material(theme::GlassLevel::Modal);
        egui::TopBottomPanel::top("mobile_page_header")
            .frame(
                egui::Frame::none()
                    .fill(glass.fill_bottom)
                    .stroke(Stroke::new(1.0_f32, glass.stroke))
                    .rounding(Rounding::same(16.0))
                    .shadow(egui::epaint::Shadow {
                        offset: egui::vec2(0.0, 8.0),
                        blur: 28.0,
                        spread: 0.0,
                        color: glass.shadow,
                    })
                    .outer_margin(egui::Margin {
                        left: 6.0,
                        right: 6.0,
                        top: 4.0,
                        bottom: 2.0,
                    })
                    .inner_margin(egui::Margin {
                        left: 12.0,
                        right: 12.0,
                        top: 9.0 + self.safe_top,
                        bottom: 9.0,
                    }),
            )
            .show(ctx, |ui| {
                theme::paint_noise(ui, ui.max_rect(), glass.noise_alpha);
                ui.horizontal(|ui| {
                    if ghost_button(ui, "‹ 返回").clicked() {
                        back = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let dark = self.cfg.theme == 1;
                        let (br, resp) =
                            ui.allocate_exact_size(egui::vec2(34.0, 32.0), egui::Sense::click());
                        paint_theme_icon(ui.painter(), br, dark, theme::subtext());
                        if resp.on_hover_text("切换浅色 / 深色主题").clicked() {
                            actions.push(Action::ToggleTheme);
                        }
                        ui.label(
                            RichText::new(self.tab.mobile_title())
                                .size(17.0)
                                .strong()
                                .color(theme::text()),
                        );
                    });
                });
            });
        back
    }

    fn draw_center(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        // 函数 draw_center
        let cx = if is_narrow(ctx) { 12.0 } else { 18.0 }; // 变量 cx
        egui::CentralPanel::default() // 调用 default
            .frame(
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(Color32::TRANSPARENT) // 极光背景由窗口后台层统一绘制
                    .inner_margin(egui::Margin::symmetric(cx, 14.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| {
                // 语句
                theme::paint_hud_corners(
                    ui.painter(),
                    ui.max_rect().shrink(7.0),
                    theme::glow(),
                    16.0,
                );
                // 桌面端给整页内容一张统一的底板。滚动区、媒体卡片和设置卡片
                // 都缩进到这块底板内部，不再直接铺满中央背景。
                let mut page_ui = page_body(ui, self.compact);
                let ui = &mut page_ui;
                if self.compact && self.nav_from_mobile {
                    // 手机端功能页：底部已有留白，让最后一项不被贴边。
                    ui.add_space(4.0);
                }
                // 移动端：进入一级菜单后的功能页（非首页）在内容区顶部给一条
                // 二级页签，否则侧栏收起后无法再切换分区内的其它页。
                // 桌面端由左侧二级栏承担，这里不重复。
                if self.compact && self.nav_from_mobile && !self.tab.is_global() {
                    let sec = self.tab.section();
                    let kids = sec.children();
                    if kids.len() > 1 && kids.contains(&self.tab) {
                        if let Some(t) = mobile_subtabs(ui, kids, self.tab) {
                            self.tab = t;
                            self.detail_path = None;
                            self.web_preview_id = None;
                            self.web_preview_tex = None;
                            self.web_preview_want = None;
                        }
                        ui.add_space(10.0);
                    }
                }
                match self.tab {
                    Tab::Music => {
                        self.ensure_media_scanned(crate::application::service::media::Kind::Audio)
                    }
                    Tab::Video => {
                        self.ensure_media_scanned(crate::application::service::media::Kind::Video);
                    }
                    _ => {}
                }
                match self.tab {
                    // 分支匹配
                    // 「网上壁纸库」页面自带滚动区域，单独渲染，避免嵌套滚动。
                    Tab::Web4k => {
                        if self.compact && self.web_preview_id.is_some() {
                            let Some(id) = self.web_preview_id else {
                                return;
                            };
                            if self.draw_detail_header(ui, "壁纸详情") {
                                self.web_preview_id = None;
                                self.web_preview_tex = None;
                                self.web_preview_want = None;
                            } else {
                                vscroll().show(ui, |ui| {
                                    self.ui_web_preview(ui, id);
                                    ui.add_space(24.0);
                                });
                            }
                        } else {
                            self.ui_web4k(ui);
                        }
                    }
                    Tab::Music => {
                        vscroll().show(ui, |ui| {
                            self.ui_media(
                                ui,
                                actions,
                                crate::application::service::media::Kind::Audio,
                            );
                            ui.add_space(24.0);
                        });
                    }
                    Tab::Video => {
                        vscroll().show(ui, |ui| {
                            self.ui_media(
                                ui,
                                actions,
                                crate::application::service::media::Kind::Video,
                            );
                            ui.add_space(24.0);
                        });
                    }
                    Tab::MusicLibrary => {
                        vscroll().show(ui, |ui| {
                            self.ui_music_library(ui);
                            ui.add_space(24.0);
                        });
                    }
                    Tab::Live => {
                        vscroll().show(ui, |ui| {
                            self.ui_live(ui, actions);
                            ui.add_space(24.0);
                        });
                    }
                    // 移动端 / 窄窗：硬件四页不在移动端实现（没有 Aura COM 与设备
                    // 通道）。这里给一张说明卡，而不是灰掉假装存在。
                    Tab::Dashboard
                    | Tab::Devices
                    | Tab::Keyboard
                    | Tab::Mouse
                    | Tab::Lighting
                    | Tab::Fan
                    | Tab::AduGuard
                        if crate::infrastructure::platform::is_mobile() =>
                    {
                        vscroll().show(ui, |ui| {
                            ui.add_space(8.0);
                            crate::interfaces::ui::pages::hardware::mobile_notice(ui, self.tab);
                            ui.add_space(24.0);
                        });
                    }
                    // 其余页面统一包一层可垂直滚动区域，并在底部补留白。
                    _ => {
                        // 语句
                        vscroll() // 调用 vscroll
                            .show(ui, |ui| {
                                // 语句
                                if self.compact
                                    && self.tab == Tab::Library
                                    && self.detail_path.is_some()
                                {
                                    if self.ui_local_detail(ui, actions) {
                                        self.detail_path = None;
                                    }
                                } else {
                                    match self.tab {
                                        // 分支匹配
                                        Tab::Sense => self.ui_sense(ui, actions), // 智能感知
                                        Tab::Policy => self.ui_sense(ui, actions), // 锁屏策略
                                        Tab::Dashboard => self.ui_hardware(ui, actions), // 控制面板
                                        Tab::Devices => self.ui_hardware(ui, actions), // 设备
                                        Tab::Keyboard => self.ui_hardware(ui, actions), // ATK 键盘
                                        Tab::Mouse => self.ui_hardware(ui, actions), // 鼠标
                                        Tab::Lighting => self.ui_hardware(ui, actions), // 灯效
                                        Tab::Fan => self.ui_hardware(ui, actions), // Fan Xpert
                                        Tab::AduGuard => self.ui_hardware(ui, actions), // ADU 句柄守护
                                        Tab::Library => self.ui_library(ui, actions),   // 匹配分支
                                        Tab::Slideshow => self.ui_slideshow(ui, actions), // 匹配分支
                                        Tab::Online => self.ui_online(ui), // 匹配分支
                                        Tab::Music | Tab::MusicLibrary | Tab::Video | Tab::Live => {
                                        } // 已在上方单独渲染
                                        Tab::Settings => self.ui_settings(ui, actions), // 匹配分支
                                        Tab::WallpaperSettings => {
                                            self.ui_wallpaper_settings(ui, actions)
                                        }
                                        Tab::MusicSettings => self.ui_music_settings(ui, actions),
                                        Tab::VideoSettings => self.ui_video_settings(ui, actions),
                                        Tab::HardwareSettings => {
                                            self.ui_hardware_settings(ui, actions)
                                        }
                                        Tab::SenseSettings => self.ui_sense_settings(ui, actions),
                                        Tab::About => self.ui_about(ui), // 匹配分支
                                        Tab::Web4k => {}                 // 已在上面单独渲染
                                    } // 块结束
                                }
                                ui.add_space(24.0); // 底部留白，最后一项不被状态栏贴边
                            }); // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
    } // 块结束

    fn ui_library(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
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
        let tight = self.compact || is_narrow(ui.ctx());
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 2.0), // 字段 offset
                blur: 10.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 13.0)) // 语句
            .show(ui, |ui| {
                // 语句
                let folder_hint = if tight { 30 } else { 54 }; // 变量 folder_hint
                                                               // Folder path chip (own row on compact, inline on desktop).
                if tight {
                    // 条件分支
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        ui.label(RichText::new("📁").size(15.0).color(theme::accent())); // 语句
                        folder_chip(ui, &ellipsis(&folder, folder_hint)); // 调用 folder_chip
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        if primary_button(ui, "选择文件夹…").clicked() {
                            // 条件分支
                            actions.push(Action::PickFolder); // 语句
                        } // 块结束
                        if ghost_button(ui, "全盘扫描").clicked() {
                            // 条件分支
                            actions.push(Action::ScanAllDisks); // 语句
                        } // 块结束
                        if ghost_button(ui, "重新扫描").clicked() {
                            // 条件分支
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        if ghost_button(ui, "打开目录").clicked() {
                            // 条件分支
                            actions.push(Action::OpenFolder); // 语句
                        } // 块结束
                    }); // 语句
                } else {
                    // 语句
                    ui.horizontal(|ui| {
                        // 语句
                        ui.label(RichText::new("📁").size(15.0).color(theme::accent())); // 语句
                        folder_chip(ui, &ellipsis(&folder, folder_hint)); // 调用 folder_chip
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // 语句
                            if primary_button(ui, "选择文件夹…").clicked() {
                                // 条件分支
                                actions.push(Action::PickFolder); // 语句
                            } // 块结束
                            if ghost_button(ui, "全盘扫描").clicked() {
                                // 条件分支
                                actions.push(Action::ScanAllDisks); // 语句
                            } // 块结束
                            if ghost_button(ui, "重新扫描").clicked() {
                                // 条件分支
                                actions.push(Action::Rescan); // 语句
                            } // 块结束
                            if ghost_button(ui, "打开目录").clicked() {
                                // 条件分支
                                actions.push(Action::OpenFolder); // 语句
                            } // 块结束
                        }); // 语句
                    }); // 语句
                } // 块结束
                ui.add_space(11.0); // 语句
                                    // Filters + search. On compact screens the checkboxes, the
                                    // search field and the count chip each get their own row so
                                    // nothing overflows the narrow viewport.
                let only_label = if tight {
                    "仅壁纸尺寸"
                } else {
                    "仅壁纸尺寸(≥1280×720)"
                }; // 变量 only_label
                let search_w = if tight {
                    ui.available_width() - 24.0
                } else {
                    210.0
                }; // 变量 search_w
                if tight {
                    // 条件分支
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        let mut rc = self.cfg.recursive; // 变量 rc
                        if ui.checkbox(&mut rc, "包含子文件夹").changed() {
                            // 条件分支
                            self.cfg.recursive = rc; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        ui.add_space(8.0); // 语句
                        let mut wo = self.cfg.wallpaper_only; // 变量 wo
                        if ui.checkbox(&mut wo, only_label).changed() {
                            // 条件分支
                            self.cfg.wallpaper_only = wo; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(6.0); // 语句
                    ui.horizontal(|ui| {
                        // 语句
                        ui.label(RichText::new("🔍").size(13.0).color(theme::subtext())); // 语句
                        search_field(ui, &mut self.cfg.search, search_w.max(120.0));
                        // 调用 search_field
                    }); // 语句
                    ui.add_space(6.0); // 语句
                    ui.horizontal(|ui| {
                        // 语句
                        chip(
                            // 调用 chip
                            ui,                        // 语句
                            &format!("共 {total} 张"), // 语句
                            theme::accent_soft(),      // 字段 theme
                            theme::accent(),           // 字段 theme
                        ); // 块结束
                        if self.scanning {
                            // 条件分支
                            chip(ui, "扫描中…", theme::accent_soft(), theme::accent());
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                } else {
                    // 语句
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        let mut rc = self.cfg.recursive; // 变量 rc
                        if ui.checkbox(&mut rc, "包含子文件夹").changed() {
                            // 条件分支
                            self.cfg.recursive = rc; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        ui.add_space(8.0); // 语句
                        let mut wo = self.cfg.wallpaper_only; // 变量 wo
                        if ui // 条件分支
                            .checkbox(&mut wo, only_label) // 语句
                            .on_hover_text("过滤掉图标、小图、竖图等不适合做壁纸的图片") // 语句
                            .changed()
                        // 语句
                        {
                            // 语句
                            self.cfg.wallpaper_only = wo; // 语句
                            actions.push(Action::Rescan); // 语句
                        } // 块结束
                        ui.add_space(8.0); // 语句
                        ui.label(RichText::new("🔍").size(13.0).color(theme::subtext())); // 语句
                        search_field(ui, &mut self.cfg.search, search_w); // 调用 search_field
                        ui.add_space(8.0); // 语句
                        chip(
                            // 调用 chip
                            ui,                        // 语句
                            &format!("共 {total} 张"), // 语句
                            theme::accent_soft(),      // 字段 theme
                            theme::accent(),           // 字段 theme
                        ); // 块结束
                        if self.scanning {
                            // 条件分支
                            chip(ui, "扫描中…", theme::accent_soft(), theme::accent());
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Permission banner: folders the last scan couldn't read.
        if !self.permission_issues.is_empty() {
            // 条件分支
            self.ui_permission_banner(ui, actions); // 语句
            ui.add_space(12.0); // 语句
        } // 块结束

        if self.images.is_empty() {
            // 条件分支
            self.empty_state(ui, actions); // 语句
            return; // 返回
        } // 块结束

        let q = self.cfg.search.trim().to_lowercase(); // 变量 q
        let matches = |p: &PathBuf| {
            // 变量 matches
            q.is_empty() // 语句
                || p.file_name() // 语句
                    .map(|n| n.to_string_lossy().to_lowercase().contains(&q)) // 语句
                    .unwrap_or(false) // 语句
        }; // 块结束

        // Toolbar: album count + expand/collapse all.
        let album_label = // 变量 album_label
            format!("{} 个相册 · 按文件夹分类", self.albums.len()); // 语句
        if self.compact {
            // 条件分支
            ui.horizontal_wrapped(|ui| {
                // 语句
                ui.label(
                    RichText::new(album_label)
                        .size(12.0)
                        .color(theme::subtext()),
                ); // 语句
                if ghost_button(ui, "全部折叠").clicked() {
                    // 条件分支
                    actions.push(Action::CollapseAllAlbums); // 语句
                } // 块结束
                if ghost_button(ui, "全部展开").clicked() {
                    // 条件分支
                    actions.push(Action::ExpandAllAlbums); // 语句
                } // 块结束
            }); // 语句
        } else {
            // 语句
            ui.horizontal(|ui| {
                // 语句
                ui.label(
                    RichText::new(album_label)
                        .size(12.0)
                        .color(theme::subtext()),
                ); // 语句
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // 语句
                    if ghost_button(ui, "全部折叠").clicked() {
                        // 条件分支
                        actions.push(Action::CollapseAllAlbums); // 语句
                    } // 块结束
                    if ghost_button(ui, "全部展开").clicked() {
                        // 条件分支
                        actions.push(Action::ExpandAllAlbums); // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        } // 块结束
        ui.add_space(8.0); // 语句

        // Snapshot the albums to a local list so we can call `draw_card(&mut self)`
        // while iterating without holding a borrow on `self.albums`.
        // Each entry: (key, name, images, collapsed, display_limit).
        let mut sections: Vec<(String, String, Vec<PathBuf>, bool, usize)> = Vec::new(); // 变量 sections
        for a in &self.albums {
            // 循环
            let imgs: Vec<PathBuf> = a.images.iter().filter(|p| matches(p)).cloned().collect(); // 变量 imgs
            if imgs.is_empty() && !q.is_empty() {
                // 条件分支
                continue; // 语句
            } // 块结束
            let collapsed = self.cfg.collapsed_folders.contains(&a.key); // 变量 collapsed
            let limit = *self.album_limits.get(&a.key).unwrap_or(&PAGE_IMAGES); // 变量 limit
            sections.push((a.key.clone(), a.name.clone(), imgs, collapsed, limit));
            // 语句
        } // 块结束

        let current_path = self.current_path(); // 变量 current_path
        let avail = ui.available_width(); // 变量 avail
                                          // Fluid grid: 2–3 columns on compact screens, fixed cells on desktop.
        let (cols, cell_w) = if self.compact {
            // 调用 let
            let n = if avail < 470.0 { 2 } else { 3 }; // 变量 n
            let cw = ((avail - GAP * (n as f32 - 1.0)) / n as f32 - CARD_PAD * 2.0).max(120.0); // 变量 cw
            (n, cw) // 语句
        } else {
            // 语句
            let item_w = CELL_W + CARD_PAD * 2.0; // 变量 item_w
            let n = (((avail + GAP) / (item_w + GAP)).floor() as usize).max(1); // 变量 n
            (n, CELL_W) // 语句
        }; // 块结束
        let mut toggles: Vec<String> = Vec::new(); // 变量 toggles
        let mut load_more: Vec<String> = Vec::new(); // 变量 load_more

        ui.scope(|ui| {
            // 相册列表统一交由外层滚动区域处理
            if sections.is_empty() {
                // 条件分支
                ui.add_space(24.0); // 语句
                ui.label(
                    // 语句
                    RichText::new(if q.is_empty() {
                        // 调用 new
                        "暂无相册" // 语句
                    } else {
                        // 语句
                        "没有匹配的图片" // 语句
                    }) // 语句
                    .size(13.0) // 语句
                    .color(theme::subtext()), // 语句
                ); // 块结束
                return; // 返回
            } // 块结束
            for (key, name, imgs, collapsed, limit) in &sections {
                // 循环
                let arrow = if *collapsed { "▶" } else { "▼" }; // 变量 arrow
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    let label = RichText::new(format!("{arrow}  📁  {name}")) // 变量 label
                        .size(13.5) // 语句
                        .color(theme::text()); // 语句
                    let resp = ui.add(
                        // 变量 resp
                        egui::Button::new(label) // 调用 new
                            .frame(false) // 语句
                            .min_size(egui::vec2(0.0, 26.0)), // 语句
                    ); // 块结束
                    if resp.clicked() {
                        // 条件分支
                        toggles.push(key.clone()); // 语句
                    } // 块结束
                    chip(
                        // 调用 chip
                        ui,                            // 语句
                        &format!("{} 张", imgs.len()), // 语句
                        theme::accent_soft(),          // 字段 theme
                        theme::accent(),               // 字段 theme
                    ); // 块结束
                }); // 语句
                if !*collapsed {
                    // 条件分支
                    ui.add_space(4.0); // 语句
                                       // Only build up to `limit` cards; large folders page in.
                    let shown = (*limit).min(imgs.len()); // 变量 shown
                    let mut idx = 0usize; // 变量 idx
                    while idx < shown {
                        // 循环
                        ui.horizontal(|ui| {
                            // 语句
                            for _ in 0..cols {
                                // 循环
                                if idx >= shown {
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
                    if imgs.len() > shown {
                        // 条件分支
                        let remain = imgs.len() - shown; // 变量 remain
                        ui.add_space(2.0); // 语句
                        if ghost_button(ui, &format!("加载更多（还有 {remain} 张）")).clicked()
                        {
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

        // Apply collapse toggles requested while iterating.
        for k in toggles {
            // 循环
            if !self.cfg.collapsed_folders.remove(&k) {
                // 条件分支
                self.cfg.collapsed_folders.insert(k); // 语句
            } // 块结束
        } // 块结束
          // Grow the page for albums whose "load more" button was clicked.
        for k in load_more {
            // 循环
            let e = self.album_limits.entry(k).or_insert(PAGE_IMAGES); // 变量 e
            *e += PAGE_IMAGES; // 语句
        } // 块结束
    } // 块结束

    /// Banner shown when a scan hits folders it cannot read. Offers to retry
    /// (triggers the OS prompt where applicable) or jump to the authorization
    /// page / reveal the folder (platform-specific).
    fn ui_permission_banner(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        // 函数 ui_permission_banner
        let g = crate::infrastructure::platform::permissions::guidance(); // 变量 g
        let count = self.permission_issues.len(); // 变量 count
        egui::Frame::none() // 调用 none
            .fill(theme::accent_soft()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::accent())) // 语句
            .rounding(Rounding::same(12.0)) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 12.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    ui.label(RichText::new("🔒").size(16.0)); // 语句
                    ui.label(
                        // 语句
                        RichText::new(format!("{count} 个目录无访问权限 · {}", g.title)) // 调用 new
                            .size(13.5) // 语句
                            .strong() // 语句
                            .color(theme::text()), // 语句
                    ); // 块结束
                }); // 语句
                ui.add_space(4.0); // 语句
                for p in self.permission_issues.iter().take(3) {
                    // 循环
                    ui.label(
                        // 语句
                        RichText::new(format!("• {}", ellipsis(&p.display().to_string(), 80))) // 调用 new
                            .size(11.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                } // 块结束
                if count > 3 {
                    // 条件分支
                    ui.label(
                        // 语句
                        RichText::new(format!("… 其余 {} 个目录", count - 3)) // 调用 new
                            .size(11.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                } // 块结束
                ui.add_space(4.0); // 语句
                ui.label(
                    // 语句
                    RichText::new(g.detail) // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(8.0); // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if primary_button(ui, "请求权限 / 重试").clicked() {
                        // 条件分支
                        actions.push(Action::RetryPermissions); // 语句
                    } // 块结束
                    if ghost_button(ui, g.action).clicked() {
                        // 条件分支
                        actions.push(Action::OpenPermissionPage); // 语句
                    } // 块结束
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // 语句
                        if ghost_button(ui, "忽略").clicked() {
                            // 条件分支
                            actions.push(Action::DismissPermissions); // 语句
                        } // 块结束
                    }); // 语句
                }); // 语句
            }); // 语句
    } // 块结束

    fn empty_state(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        // 函数 empty_state
        ui.vertical_centered(|ui| {
            // 语句
            // 手机 / 窄窗上状态栏会占掉一截高度，空状态顶部留白收紧，
            // 保证标题与按钮完整可见、不被滚到边界外。
            ui.add_space(if self.compact { 10.0 } else { 70.0 });
            let icon = if self.compact { 72.0 } else { 104.0 };
            let (r, _) = ui.allocate_exact_size(Vec2::splat(icon), egui::Sense::hover());
            ui.painter()
                .circle_filled(r.center(), icon * 0.5, theme::accent_soft());
            ui.painter().circle_stroke(
                r.center(),
                icon * 0.5 - 1.0,
                Stroke::new(1.0_f32, theme::accent()),
            );
            ui.painter().text(
                // 语句
                r.center(),                  // 语句
                egui::Align2::CENTER_CENTER, // 字段 egui
                "🖼",                         // 语句
                egui::FontId::proportional(icon * 0.4),
                theme::accent(), // 字段 theme
            ); // 块结束
            ui.add_space(if self.compact { 8.0 } else { 16.0 });
            ui.label(
                // 语句
                RichText::new("还没有壁纸") // 调用 new
                    .size(if self.compact { 18.0 } else { 20.0 })
                    .strong() // 语句
                    .color(theme::text()), // 语句
            ); // 块结束
            ui.add_space(6.0); // 语句
            ui.label(
                // 语句
                RichText::new(
                    "选择一个包含图片（或动态壁纸视频）的文件夹，即可开始使用固定壁纸或轮播",
                ) // 调用 new
                .size(if self.compact { 12.0 } else { 13.0 })
                .color(theme::subtext()), // 语句
            ); // 块结束
            ui.add_space(if self.compact { 8.0 } else { 18.0 });
            if primary_button(ui, "选择壁纸文件夹…").clicked() {
                // 条件分支
                actions.push(Action::PickFolder); // 语句
            } // 块结束
        }); // 语句
    } // 块结束

    fn draw_card(
        // 函数 draw_card
        &mut self,                 // 语句
        ui: &mut egui::Ui,         // 字段 ui
        path: &Path,               // 字段 path
        current: Option<&Path>,    // 字段 current
        actions: &mut Vec<Action>, // 字段 actions
        cell_w: f32,               // 字段 cell_w
    ) {
        // 语句
        let img_h = (cell_w * 0.58).round().max(70.0); // 变量 img_h
        let is_current = current == Some(path); // 变量 is_current
        let is_video = crate::application::service::wallpaper::thumbs::is_video_file(path); // 变量 is_video
        let base_stroke = if is_current {
            // 变量 base_stroke
            Stroke::new(2.0_f32, theme::accent()) // 调用 new
        } else {
            // 语句
            Stroke::new(1.0_f32, theme::border()) // 调用 new
        }; // 块结束
        let inner =
            egui::Frame::none() // 变量 inner
                .fill(theme::card()) // 语句
                .stroke(base_stroke) // 语句
                .rounding(Rounding::same(14.0)) // 语句
                .inner_margin(egui::Margin::same(CARD_PAD + 2.0)) // 语句
                .shadow(egui::epaint::Shadow {
                    // 语句
                    offset: egui::vec2(0.0, 3.0), // 字段 offset
                    blur: 12.0,                   // 字段 blur
                    spread: 0.0,                  // 字段 spread
                    color: theme::shadow(),       // 字段 color
                }) // 语句
                .show(ui, |ui| {
                    // 语句
                    ui.vertical(|ui| {
                        // 语句
                        ui.set_min_width(cell_w); // 语句
                        ui.set_max_width(cell_w); // 语句
                        let (rect, resp) = // 调用 let
                        ui.allocate_exact_size(Vec2::new(cell_w, img_h), egui::Sense::click()); // 语句
                                                                                                // Lazy-load: only decode thumbnails for cards actually on
                                                                                                // screen (or about to be), not all 3000 scanned files.
                                                                                                // 视频（动态壁纸）没有图片缩略图：若已缓存首帧海报，就用海报当缩略图。
                        let tex_key = self.thumb_source(path); // 变量 tex_key
                        if let Some(k) = tex_key.as_deref() {
                            // 条件分支
                            if ui.is_rect_visible(rect) // 语句
                            && !self.tex_cache.contains_key(k) // 语句
                            && !self.thumb.is_requested(k)
                            // 语句
                            {
                                // 语句
                                self.thumb.request(k); // 语句
                            } // 块结束
                        } // 块结束
                        {
                            // 语句
                            let painter = ui.painter(); // 变量 painter
                            painter.rect_filled(rect, Rounding::same(9.0), theme::extreme()); // 语句
                            let mut drew = false; // 变量 drew
                            if let Some(k) = tex_key.as_deref() {
                                // 条件分支
                                match self.tex_cache.get(k) {
                                    // 分支匹配
                                    Some(Some(tex)) => {
                                        // 匹配分支
                                        let ts = tex.size(); // 变量 ts
                                        let tw = ts[0] as f32; // 变量 tw
                                        let th = ts[1] as f32; // 变量 th
                                        if tw > 0.0 && th > 0.0 {
                                            // 条件分支
                                            let s = (rect.width() / tw).min(rect.height() / th); // 变量 s
                                            let size = Vec2::new(tw * s, th * s); // 变量 size
                                            let ir =
                                                egui::Rect::from_center_size(rect.center(), size); // 变量 ir
                                            painter.image(
                                                // 语句
                                                tex.id(), // 语句
                                                ir,       // 语句
                                                egui::Rect::from_min_max(
                                                    egui::pos2(0.0, 0.0),
                                                    egui::pos2(1.0, 1.0),
                                                ), // 字段 egui
                                                Color32::WHITE, // 字段 Color32
                                            ); // 块结束
                                        } // 块结束
                                        drew = true; // 语句
                                    } // 块结束
                                    Some(None) => {
                                        // 匹配分支
                                        painter.text(
                                            // 语句
                                            rect.center(),                    // 语句
                                            egui::Align2::CENTER_CENTER,      // 字段 egui
                                            "无法预览",                       // 语句
                                            egui::FontId::proportional(12.0), // 字段 egui
                                            theme::subtext(),                 // 字段 theme
                                        ); // 块结束
                                        drew = true; // 语句
                                    } // 块结束
                                    None => {
                                        // 匹配分支
                                        painter.text(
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
                            if !drew {
                                // 条件分支
                                // 动态壁纸且尚无首帧海报：占位符 + 播放图标。
                                painter.text(
                                    // 语句
                                    egui::pos2(rect.center().x, rect.center().y - 8.0), // 字段 egui
                                    egui::Align2::CENTER_CENTER,                        // 字段 egui
                                    "▶",                                                // 语句
                                    egui::FontId::proportional(30.0),                   // 字段 egui
                                    theme::accent(), // 字段 theme
                                ); // 块结束
                                painter.text(
                                    // 语句
                                    egui::pos2(rect.center().x, rect.center().y + 18.0), // 字段 egui
                                    egui::Align2::CENTER_CENTER, // 字段 egui
                                    "动态壁纸",                  // 语句
                                    egui::FontId::proportional(11.0), // 字段 egui
                                    theme::subtext(),            // 字段 theme
                                ); // 块结束
                            } // 块结束
                              // Hover overlay with a call-to-action pill.
                            if resp.hovered() {
                                // 条件分支
                                painter.rect_filled(
                                    // 语句
                                    rect,                          // 语句
                                    Rounding::same(9.0),           // 字段 Rounding
                                    Color32::from_black_alpha(70), // 字段 Color32
                                ); // 块结束
                                let pill_w = if is_video { 118.0 } else { 96.0 }; // 变量 pill_w
                                let pill = // 变量 pill
                                egui::Rect::from_center_size(rect.center(), Vec2::new(pill_w, 30.0)); // 调用 from_center_size
                                painter.rect_filled(pill, Rounding::same(15.0), theme::accent()); // 语句
                                painter.text(
                                    // 语句
                                    pill.center(),               // 语句
                                    egui::Align2::CENTER_CENTER, // 字段 egui
                                    if is_video {
                                        "设为动态壁纸（MP4）"
                                    } else {
                                        "设为静态壁纸"
                                    }, // 语句
                                    egui::FontId::proportional(12.5), // 字段 egui
                                    Color32::WHITE,              // 字段 Color32
                                ); // 块结束
                            } // 块结束
                              // Current badge, top-right of the thumbnail.
                            if is_current {
                                // 条件分支
                                let badge = egui::Rect::from_min_size(
                                    // 变量 badge
                                    egui::pos2(rect.right() - 52.0, rect.top() + 8.0), // 字段 egui
                                    Vec2::new(44.0, 20.0),                             // 字段 Vec2
                                ); // 块结束
                                painter.rect_filled(badge, Rounding::same(10.0), theme::ok()); // 语句
                                painter.text(
                                    // 语句
                                    badge.center(),                   // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "当前",                           // 语句
                                    egui::FontId::proportional(11.0), // 字段 egui
                                    Color32::WHITE,                   // 字段 Color32
                                ); // 块结束
                            } // 块结束
                              // Playlist badge, top-left (only when a custom playlist
                              // exists, so the default "all library" stays uncluttered).
                            if !self.cfg.slideshow.is_empty() && self.in_playlist(path) {
                                // 条件分支
                                let badge = egui::Rect::from_min_size(
                                    // 变量 badge
                                    egui::pos2(rect.left() + 8.0, rect.top() + 8.0), // 字段 egui
                                    Vec2::new(50.0, 20.0),                           // 字段 Vec2
                                ); // 块结束
                                painter.rect_filled(badge, Rounding::same(10.0), theme::accent()); // 语句
                                painter.text(
                                    // 语句
                                    badge.center(),                   // 语句
                                    egui::Align2::CENTER_CENTER,      // 字段 egui
                                    "🎞 轮播",                         // 语句
                                    egui::FontId::proportional(10.5), // 字段 egui
                                    Color32::WHITE,                   // 字段 Color32
                                ); // 块结束
                            } // 块结束
                        } // 块结束
                        if resp.hovered() {
                            // 条件分支
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            // 语句
                        } // 块结束
                        if resp.clicked() {
                            // 条件分支
                            if self.compact {
                                actions.push(Action::OpenDetail(path.to_path_buf()));
                            } else {
                                actions.push(Action::SetPath(path.to_path_buf()));
                                // 语句
                            }
                        } // 块结束
                        ui.add_space(9.0); // 语句
                        let name = path // 变量 name
                            .file_name() // 语句
                            .map(|s| s.to_string_lossy().to_string()) // 语句
                            .unwrap_or_default(); // 语句
                        ui.add(egui::Label::new(
                            // 语句
                            RichText::new(ellipsis(&name, 20)) // 调用 new
                                .size(12.5) // 语句
                                .strong() // 语句
                                .color(theme::text()), // 语句
                        )); // 语句
                        ui.add_space(4.0); // 语句
                        ui.horizontal_wrapped(|ui| {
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
                                .show(ui, |ui| {
                                    // 语句
                                    ui.label(RichText::new(ext).size(9.5).color(theme::subtext()));
                                    // 语句
                                }); // 语句
                            if is_video {
                                chip(ui, "🎬 动态壁纸", theme::accent(), Color32::WHITE);
                            } else {
                                chip(ui, "🖼 静态壁纸", theme::extreme(), theme::text());
                            }
                            if is_current {
                                // 条件分支
                                ui.label(RichText::new("● 当前").size(11.0).color(theme::ok()));
                            // 语句
                            } else if ui // 条件分支
                                .add(
                                    // 语句
                                    egui::Button::new(
                                        // 调用 new
                                        RichText::new(if is_video {
                                            "设为动态壁纸（MP4）"
                                        } else {
                                            "设为静态壁纸"
                                        }) // 调用 new
                                        .size(11.0) // 语句
                                        .color(theme::accent()), // 字段 RichText
                                    ) // 块结束
                                    .fill(theme::accent_soft()) // 语句
                                    .rounding(Rounding::same(7.0)), // 语句
                                ) // 块结束
                                .clicked()
                            // 语句
                            {
                                // 语句
                                actions.push(Action::SetPath(path.to_path_buf()));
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
                                .clicked()
                            // 语句
                            {
                                // 语句
                                actions.push(Action::LockVideo(path.to_path_buf()));
                                // 语句
                            } // 块结束
                              // Add / remove this picture from the slideshow playlist.
                            let in_pl = self.in_playlist(path); // 变量 in_pl
                            let (lbl, fill, col) = if in_pl {
                                // 调用 let
                                ("移出轮播", theme::extreme(), theme::subtext())
                            // 语句
                            } else {
                                // 语句
                                ("+ 轮播", theme::accent_soft(), theme::accent())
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
                    // Accent outline on hover, drawn over the card.
        if inner.response.hovered() && !is_current {
            // 条件分支
            ui.painter().rect_stroke(
                // 语句
                inner.response.rect,                   // 语句
                Rounding::same(14.0),                  // 字段 Rounding
                Stroke::new(1.5_f32, theme::accent()), // 字段 Stroke
            ); // 块结束
        } // 块结束
    } // 块结束

    fn ui_slideshow(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        // 函数 ui_slideshow
        // Prefer the previewed picture so an online/daily wallpaper (not in the
        // library index) still shows here as the "current" slideshow image.
        let cur = self // 变量 cur
            .preview // 语句
            .as_ref() // 语句
            .map(|(p, _)| p.clone()) // 语句
            .or_else(|| self.current_path()); // 语句
        let w = ui.available_width(); // 变量 w
        let h = preview_img_height(ui.ctx(), 0.56); // 变量 h

        // Preview card ------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(16.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 4.0), // 字段 offset
                blur: 16.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .show(ui, |ui| {
                // 语句
                let (rect, _resp) = // 调用 let
                    ui.allocate_exact_size(Vec2::new(w - 2.0, h), egui::Sense::hover()); // 语句
                {
                    // 语句
                    let painter = ui.painter(); // 变量 painter
                    painter.rect_filled(rect, Rounding::same(16.0), theme::extreme()); // 语句
                    let inner = rect.shrink(12.0); // 变量 inner
                    let mut painted = false; // 变量 painted
                    if let (Some((p, tex)), Some(c)) = (&self.preview, &cur) {
                        // 条件分支
                        if p == c {
                            // 条件分支
                            let ts = tex.size(); // 变量 ts
                            let tw = ts[0] as f32; // 变量 tw
                            let th = ts[1] as f32; // 变量 th
                            if tw > 0.0 && th > 0.0 {
                                // 条件分支
                                let s = (inner.width() / tw).min(inner.height() / th); // 变量 s
                                let size = Vec2::new(tw * s, th * s); // 变量 size
                                let ir = egui::Rect::from_center_size(inner.center(), size); // 变量 ir
                                painter.image(
                                    // 语句
                                    tex.id(), // 语句
                                    ir,       // 语句
                                    egui::Rect::from_min_max(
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
                    if !painted {
                        // 条件分支
                        // 视频（动态壁纸）没有静态预览，显示播放占位符。
                        let is_video = cur
                            .as_deref()
                            .map(crate::application::service::wallpaper::thumbs::is_video_file)
                            .unwrap_or(false); // 变量 is_video
                        painter.text(
                            // 语句
                            egui::pos2(rect.center().x, rect.center().y - 12.0), // 字段 egui
                            egui::Align2::CENTER_CENTER,                         // 字段 egui
                            if is_video { "▶" } else { "🖼" },                    // 语句
                            egui::FontId::proportional(46.0),                    // 字段 egui
                            theme::subtext(),                                    // 字段 theme
                        ); // 块结束
                        if is_video {
                            // 条件分支
                            painter.text(
                                // 语句
                                egui::pos2(rect.center().x, rect.center().y + 30.0), // 字段 egui
                                egui::Align2::CENTER_CENTER,                         // 字段 egui
                                "动态壁纸（视频）",                                  // 语句
                                egui::FontId::proportional(12.0),                    // 字段 egui
                                theme::subtext(),                                    // 字段 theme
                            ); // 块结束
                        } // 块结束
                    } // 块结束
                      // status chip (top-left)
                    let (chip_txt, chip_fill, chip_col) = if self.cfg.mode == Mode::Slideshow {
                        // 调用 let
                        if self.cfg.running {
                            // 条件分支
                            ("● 正在轮播", theme::accent2(), Color32::WHITE) // 语句
                        } else {
                            // 语句
                            ("已暂停", theme::extreme(), theme::subtext()) // 语句
                        } // 块结束
                    } else {
                        // 语句
                        ("● 固定壁纸", theme::accent_soft(), theme::accent()) // 语句
                    }; // 块结束
                    let g = painter.layout_no_wrap(
                        // 变量 g
                        chip_txt.to_string(),             // 语句
                        egui::FontId::proportional(11.5), // 字段 egui
                        chip_col,                         // 语句
                    ); // 块结束
                    let is_current_video = cur
                        .as_deref()
                        .map(crate::application::service::wallpaper::thumbs::is_video_file)
                        .unwrap_or(false);
                    let type_txt = if is_current_video {
                        "🎬 动态壁纸"
                    } else {
                        "🖼 静态壁纸"
                    };
                    let (type_fill, type_col) = if is_current_video {
                        (theme::accent(), Color32::WHITE)
                    } else {
                        (theme::extreme(), theme::text())
                    };
                    let tg = painter.layout_no_wrap(
                        type_txt.to_string(),
                        egui::FontId::proportional(11.5),
                        type_col,
                    );
                    let cw = g.size().x + 22.0; // 变量 cw
                    let pill = egui::Rect::from_min_size(
                        // 变量 pill
                        egui::pos2(rect.left() + 14.0, rect.top() + 14.0), // 字段 egui
                        egui::vec2(cw, 26.0),                              // 字段 egui
                    ); // 块结束
                    painter.rect_filled(pill, Rounding::same(13.0), chip_fill); // 语句
                    painter.galley(
                        // 语句
                        egui::pos2(pill.left() + 11.0, pill.center().y - g.size().y * 0.5), // 字段 egui
                        g,                                                                  // 语句
                        chip_col,                                                           // 语句
                    ); // 块结束
                    let tg_size = tg.size();
                    let tpill = egui::Rect::from_min_size(
                        egui::pos2(pill.right() + 8.0, pill.top()),
                        egui::vec2(tg_size.x + 22.0, pill.height()),
                    );
                    painter.rect_filled(tpill, Rounding::same(13.0), type_fill);
                    painter.galley(
                        egui::pos2(tpill.left() + 11.0, tpill.center().y - tg_size.y * 0.5),
                        tg,
                        type_col,
                    );
                    // filename pill (bottom-left)
                    if let Some(pth) = &cur {
                        // 条件分支
                        let name = pth // 变量 name
                            .file_name() // 语句
                            .map(|s| s.to_string_lossy().to_string()) // 语句
                            .unwrap_or_default(); // 语句
                        let g2 = painter.layout_no_wrap(
                            // 变量 g2
                            ellipsis(&name, 46),              // 调用 ellipsis
                            egui::FontId::proportional(12.0), // 字段 egui
                            Color32::WHITE,                   // 字段 Color32
                        ); // 块结束
                        let pw = g2.size().x + 22.0; // 变量 pw
                        let p2 = egui::Rect::from_min_size(
                            // 变量 p2
                            egui::pos2(rect.left() + 14.0, rect.bottom() - 40.0), // 字段 egui
                            egui::vec2(pw, 26.0),                                 // 字段 egui
                        ); // 块结束
                        painter.rect_filled(
                            p2,
                            Rounding::same(13.0),
                            Color32::from_black_alpha(120),
                        ); // 语句
                        painter.galley(
                            // 语句
                            egui::pos2(p2.left() + 11.0, p2.center().y - g2.size().y * 0.5), // 字段 egui
                            g2,                                                              // 语句
                            Color32::WHITE, // 字段 Color32
                        ); // 块结束
                    } // 块结束
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // Controls card -----------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 14.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    ui.label(RichText::new("播放模式").size(12.0).color(theme::subtext())); // 语句
                    ui.add_space(4.0); // 语句
                    if segment(ui, self.cfg.mode == Mode::Fixed, "固定壁纸") {
                        // 条件分支
                        self.cfg.mode = Mode::Fixed; // 语句
                    } // 块结束
                    if segment(ui, self.cfg.mode == Mode::Slideshow, "轮播") {
                        // 条件分支
                        self.cfg.mode = Mode::Slideshow; // 语句
                                                         // 选择「轮播」即视为要自动轮播：直接开始，避免停在「已暂停」
                                                         // 状态、只有点「下一张」才换（用户反馈的「轮播不生效」）。
                        self.cfg.running = true; // 语句
                        self.last_switch = Instant::now(); // 语句
                    } // 块结束
                    if self.cfg.mode == Mode::Slideshow {
                        // 条件分支
                        // 随机顺序：紧凑布局跟随模式选择自动换行，桌面布局贴右显示。
                        let mut sh = self.cfg.shuffle; // 变量 sh
                        let changed = if self.compact {
                            // 变量 changed
                            ui.checkbox(&mut sh, "随机顺序").changed() // 语句
                        } else {
                            // 语句
                            let mut c = false; // 变量 c
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // 语句
                                    c = ui.checkbox(&mut sh, "随机顺序").changed();
                                    // 语句
                                },
                            ); // 语句
                            c // 语句
                        }; // 块结束
                        if changed {
                            // 条件分支
                            self.cfg.shuffle = sh; // 语句
                        } // 块结束
                    } // 块结束
                }); // 语句
                ui.add_space(10.0); // 语句
                if self.cfg.mode == Mode::Slideshow {
                    // 条件分支
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        let start = if self.cfg.running {
                            "暂停轮播"
                        } else {
                            "▶  开始轮播"
                        }; // 变量 start
                        if ui // 条件分支
                            .add(
                                // 语句
                                egui::Button::new(
                                    // 调用 new
                                    RichText::new(start)
                                        .size(13.0)
                                        .color(Color32::WHITE)
                                        .strong(), // 字段 RichText
                                ) // 块结束
                                .fill(theme::accent()) // 语句
                                .rounding(Rounding::same(10.0)) // 语句
                                .min_size(Vec2::new(124.0, 38.0)), // 语句
                            ) // 块结束
                            .clicked()
                        // 语句
                        {
                            // 语句
                            self.cfg.running = !self.cfg.running; // 语句
                            if self.cfg.running {
                                // 条件分支
                                self.last_switch = Instant::now(); // 语句
                            } // 块结束
                        } // 块结束
                        ui.add_space(4.0); // 语句
                        if ghost_button(ui, "⏮ 上一张").clicked() {
                            // 条件分支
                            actions.push(Action::Prev); // 语句
                        } // 块结束
                        if ghost_button(ui, "⏭ 下一张").clicked() {
                            // 条件分支
                            actions.push(Action::Next); // 语句
                        } // 块结束
                        if ghost_button(ui, "🎲 随机").clicked() {
                            // 条件分支
                            actions.push(Action::Random); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(12.0); // 语句
                    if self.compact {
                        // 条件分支
                        // 紧凑布局：时长标签与数值同行，滑杆占满下一行，便于手指拖动。
                        ui.horizontal(|ui| {
                            // 语句
                            ui.label(RichText::new("间隔").size(12.5).color(theme::subtext())); // 语句
                            chip(
                                // 调用 chip
                                ui,                                    // 语句
                                &fmt_duration(self.cfg.interval_secs), // 语句
                                theme::accent_soft(),                  // 字段 theme
                                theme::accent(),                       // 字段 theme
                            ); // 块结束
                        }); // 语句
                        ui.add_space(2.0); // 语句
                        ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(160.0); // 语句
                        ui.add(
                            // 语句
                            egui::Slider::new(&mut self.cfg.interval_secs, 5..=86400) // 调用 new
                                .logarithmic(true) // 语句
                                .show_value(false) // 语句
                                .text(""), // 语句
                        ); // 块结束
                    } else {
                        // 语句
                        ui.horizontal(|ui| {
                            // 语句
                            ui.label(RichText::new("间隔").size(12.5).color(theme::subtext())); // 语句
                            ui.add(
                                // 语句
                                egui::Slider::new(&mut self.cfg.interval_secs, 5..=86400) // 调用 new
                                    .logarithmic(true) // 语句
                                    .show_value(false) // 语句
                                    .text(""), // 语句
                            ); // 块结束
                            chip(
                                // 调用 chip
                                ui,                                    // 语句
                                &fmt_duration(self.cfg.interval_secs), // 语句
                                theme::accent_soft(),                  // 字段 theme
                                theme::accent(),                       // 字段 theme
                            ); // 块结束
                        }); // 语句
                    } // 块结束
                    ui.add_space(8.0); // 语句
                    ui.horizontal_wrapped(|ui| {
                        // 语句
                        for (label, secs) in PRESETS {
                            // 循环
                            let selected = self.cfg.interval_secs == *secs; // 变量 selected
                            let fill = if selected {
                                theme::accent()
                            } else {
                                theme::extreme()
                            }; // 变量 fill
                            let color = if selected {
                                Color32::WHITE
                            } else {
                                theme::text()
                            }; // 变量 color
                            if ui // 条件分支
                                .add(
                                    // 语句
                                    egui::Button::new(
                                        RichText::new(*label).size(12.0).color(color),
                                    ) // 调用 new
                                    .fill(fill) // 语句
                                    .rounding(Rounding::same(16.0)) // 语句
                                    .min_size(Vec2::new(0.0, 28.0)), // 语句
                                ) // 块结束
                                .clicked()
                            // 语句
                            {
                                // 语句
                                self.cfg.interval_secs = *secs; // 语句
                            } // 块结束
                        } // 块结束
                    }); // 语句
                    if self.cfg.running {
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
                } else {
                    // 语句
                    ui.horizontal(|ui| {
                        // 语句
                        if ghost_button(ui, "换下一张").clicked() {
                            // 条件分支
                            actions.push(Action::Next); // 语句
                        } // 块结束
                        if ghost_button(ui, "🎲 随机一张").clicked() {
                            // 条件分支
                            actions.push(Action::Random); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(6.0); // 语句
                    ui.label(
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
    /// operator remove them or reset to the whole library.
    fn draw_slideshow_playlist(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        // 函数 draw_slideshow_playlist
        let using_all = self.cfg.slideshow.is_empty(); // 变量 using_all
        let stored = if using_all {
            // 变量 stored
            self.images.clone() // 语句
        } else {
            // 语句
            self.cfg.slideshow.clone() // 语句
        }; // 块结束
        let n = stored.len(); // 变量 n
        let mut to_remove: Option<PathBuf> = None; // 变量 to_remove
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(16.0, 14.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    ui.label(
                        // 语句
                        RichText::new("轮播清单") // 调用 new
                            .size(14.0) // 语句
                            .strong() // 语句
                            .color(theme::text()), // 语句
                    ); // 块结束
                    chip(
                        ui,
                        &format!("{n} 张"),
                        theme::accent_soft(),
                        theme::accent(),
                    ); // 调用 chip
                    if using_all {
                        // 条件分支
                        chip(
                            ui,
                            "默认 · 全部本地壁纸库",
                            theme::extreme(),
                            theme::subtext(),
                        ); // 调用 chip
                    } // 块结束
                    if !self.compact {
                        // 条件分支
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // 语句
                            if !using_all && ghost_button(ui, "恢复为全部本地壁纸库").clicked()
                            {
                                // 条件分支
                                self.cfg.slideshow.clear(); // 语句
                                self.status = "轮播已恢复为全部本地壁纸库".to_string();
                                // 语句
                            } // 块结束
                        }); // 语句
                    } else if !using_all && ghost_button(ui, "恢复为全部本地壁纸库").clicked()
                    {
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
                if stored.is_empty() {
                    // 条件分支
                    ui.label(
                        // 语句
                        RichText::new(
                            "清单为空，请到「本地壁纸库」或「每日壁纸」添加静态壁纸或动态壁纸。",
                        ) // 调用 new
                        .size(12.0) // 语句
                        .color(theme::subtext()), // 语句
                    ); // 块结束
                    return; // 返回
                } // 块结束
                  // Cap rows rendered for very large lists; the rest stay in the
                  // rotation but are managed via the library cards.
                let cap = stored.len().min(400); // 变量 cap
                let current = self.current_path(); // 变量 current
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .show(ui, |ui| {
                        // 调用 vertical
                        for path in stored.iter().take(cap) {
                            // 循环
                            let is_current = current.as_deref() == Some(path.as_path());
                            let row_fill = if is_current {
                                theme::accent_soft()
                            } else {
                                Color32::TRANSPARENT
                            };
                            let row_stroke = if is_current {
                                Stroke::new(1.5_f32, theme::accent())
                            } else {
                                Stroke::NONE
                            };
                            egui::Frame::none()
                                .fill(row_fill)
                                .stroke(row_stroke)
                                .rounding(Rounding::same(10.0))
                                .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        // 语句
                                        let (rect, resp) = ui.allocate_exact_size(
                                            // 调用 let
                                            Vec2::new(64.0, 40.0), // 字段 Vec2
                                            egui::Sense::click(),  // 字段 egui
                                        ); // 块结束
                                           // 视频（动态壁纸）：有首帧海报就用海报当缩略图，没有则显示 ▶。
                                        let tex_key = self.thumb_source(path); // 变量 tex_key
                                        if let Some(k) = tex_key.as_deref() {
                                            // 条件分支
                                            if ui.is_rect_visible(rect) // 语句
                                    && !self.tex_cache.contains_key(k) // 语句
                                    && !self.thumb.is_requested(k)
                                            // 语句
                                            {
                                                // 语句
                                                self.thumb.request(k); // 语句
                                            } // 块结束
                                        } // 块结束
                                        {
                                            // 语句
                                            let painter = ui.painter(); // 变量 painter
                                            painter.rect_filled(
                                                rect,
                                                Rounding::same(6.0),
                                                if is_current {
                                                    theme::accent2()
                                                } else {
                                                    theme::extreme()
                                                },
                                            ); // 语句
                                            let mut drew = false; // 变量 drew
                                            if let Some(k) = tex_key.as_deref() {
                                                // 条件分支
                                                if let Some(Some(tex)) = self.tex_cache.get(k) {
                                                    // 条件分支
                                                    let ts = tex.size(); // 变量 ts
                                                    let (tw, th) = (ts[0] as f32, ts[1] as f32); // 调用 let
                                                    if tw > 0.0 && th > 0.0 {
                                                        // 条件分支
                                                        let s = (rect.width() / tw)
                                                            .min(rect.height() / th); // 变量 s
                                                        let ir = egui::Rect::from_center_size(
                                                            // 变量 ir
                                                            rect.center(), // 语句
                                                            Vec2::new(tw * s, th * s), // 字段 Vec2
                                                        ); // 块结束
                                                        painter.image(
                                                            // 语句
                                                            tex.id(), // 语句
                                                            ir,       // 语句
                                                            egui::Rect::from_min_max(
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
                                            if !drew {
                                                // 条件分支
                                                // 无海报的视频 / 载入失败的图片：占位符。
                                                painter.text(
                                                    // 语句
                                                    rect.center(),               // 语句
                                                    egui::Align2::CENTER_CENTER, // 字段 egui
                                                    if crate::application::service::wallpaper::thumbs::is_video_file(path) {
                                                        "▶"
                                                    } else {
                                                        "🖼"
                                                    }, // 语句
                                                    egui::FontId::proportional(16.0), // 字段 egui
                                                    theme::accent(),             // 字段 theme
                                                ); // 块结束
                                            } // 块结束
                                        } // 块结束
                                        if resp.clicked() {
                                            // 条件分支
                                            actions.push(Action::SetPath(path.clone()));
                                            // 语句
                                        } // 块结束
                                        let name = path // 变量 name
                                    .file_name() // 语句
                                    .map(|s| s.to_string_lossy().to_string()) // 语句
                                    .unwrap_or_default(); // 语句
                                        ui.add_space(8.0); // 语句
                                        ui.add(egui::Label::new(
                                            // 语句
                                            RichText::new(if is_current {
                                                format!("● {}", ellipsis(&name, 28))
                                            } else {
                                                ellipsis(&name, 30)
                                            })
                                            .size(12.0)
                                            .color(if is_current {
                                                Color32::WHITE
                                            } else {
                                                theme::text()
                                            })
                                            .strong(),
                                        )); // 语句
                                        ui.label(
                                            RichText::new(if crate::application::service::wallpaper::thumbs::is_video_file(path) {
                                                "🎬 动态壁纸"
                                            } else {
                                                "🖼 静态壁纸"
                                            })
                                            .size(10.5)
                                            .color(if crate::application::service::wallpaper::thumbs::is_video_file(path) {
                                                theme::accent()
                                            } else {
                                                theme::subtext()
                                            })
                                            .strong(),
                                        );
                                        if !self.compact {
                                            // 条件分支
                                            ui.with_layout(
                                                // 语句
                                                egui::Layout::right_to_left(egui::Align::Center), // 字段 egui
                                                |ui| {
                                                    // 语句
                                                    if ghost_button(ui, "移除").clicked() {
                                                        // 条件分支
                                                        to_remove = Some(path.clone());
                                                        // 语句
                                                    } // 块结束
                                                    if ghost_button(ui, "设为当前").clicked() {
                                                        // 条件分支
                                                        actions.push(Action::SetPath(path.clone()));
                                                        // 语句
                                                    } // 块结束
                                                }, // 块结束
                                            ); // 块结束
                                        } // 块结束
                                    }); // 语句
                                    if self.compact {
                                        // 条件分支
                                        // 紧凑布局：操作按钮换到文件名下方一行，避免横向溢出。
                                        ui.horizontal_wrapped(|ui| {
                                            // 语句
                                            if ghost_button(ui, "设为当前").clicked() {
                                                // 条件分支
                                                actions.push(Action::SetPath(path.clone()));
                                                // 语句
                                            } // 块结束
                                            if ghost_button(ui, "移除").clicked() {
                                                // 条件分支
                                                to_remove = Some(path.clone()); // 语句
                                            } // 块结束
                                        }); // 语句
                                    } // 块结束
                                }); // 行高亮框结束
                            ui.add_space(4.0); // 语句
                        } // 块结束
                        if stored.len() > cap {
                            // 条件分支
                            ui.label(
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
        if let Some(p) = to_remove {
            // 条件分支
            self.remove_from_playlist(&p); // 语句
        } // 块结束
    } // 块结束

    fn ui_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        // 函数 ui_settings
        page_title(ui, "通用设置", "外观 · 行为 · 托盘 · 上报");
        ui.add_space(14.0); // 语句

        // Appearance & display ---------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.set_min_width(ui.available_width());
                section_header(ui, "外观"); // 调用 section_header
                ui.add_space(12.0); // 语句
                let compact = self.compact; // 变量 compact
                let _ = setting_row(
                    ui,
                    compact,
                    "主题",
                    "浅色 / 深色，即时生效",
                    |ui| {
                        // 调用 setting_row
                        if segment(ui, self.cfg.theme == 1, "深色") {
                            // 条件分支
                            self.cfg.theme = 1; // 语句
                        } // 块结束
                        if segment(ui, self.cfg.theme == 0, "浅色") {
                            // 条件分支
                            self.cfg.theme = 0; // 语句
                        } // 块结束
                    },
                ); // 语句
                ui.add_space(2.0);
                let _ = setting_row(
                    ui,
                    compact,
                    "界面皮肤",
                    "星雾玻璃为本版默认；经典皮肤保留完整回退",
                    |ui| {
                        if segment(ui, self.cfg.ui_style != "classic", "星雾玻璃") {
                            self.cfg.ui_style = "aurora".to_string();
                            theme::set_ui_style("aurora");
                            theme::apply(ui.ctx(), self.cfg.theme == 1);
                            ui.ctx().request_repaint();
                        }
                        if segment(ui, self.cfg.ui_style == "classic", "经典") {
                            self.cfg.ui_style = "classic".to_string();
                            theme::set_ui_style("classic");
                            theme::apply(ui.ctx(), self.cfg.theme == 1);
                            ui.ctx().request_repaint();
                        }
                    },
                );
                ui.add_space(2.0);
                let _ = setting_row(
                    ui,
                    compact,
                    "玻璃质感",
                    "高 = 噪点 + 高光；标准 = 轻量；关闭 = 纯色",
                    |ui| {
                        if segment(ui, self.cfg.glass_quality == "high", "高") {
                            self.cfg.glass_quality = "high".to_string();
                            theme::set_glass_quality("high");
                            theme::apply(ui.ctx(), self.cfg.theme == 1);
                            ui.ctx().request_repaint();
                        }
                        if segment(ui, self.cfg.glass_quality == "standard", "标准") {
                            self.cfg.glass_quality = "standard".to_string();
                            theme::set_glass_quality("standard");
                            theme::apply(ui.ctx(), self.cfg.theme == 1);
                            ui.ctx().request_repaint();
                        }
                        if segment(ui, self.cfg.glass_quality == "off", "关闭") {
                            self.cfg.glass_quality = "off".to_string();
                            theme::set_glass_quality("off");
                            theme::apply(ui.ctx(), self.cfg.theme == 1);
                            ui.ctx().request_repaint();
                        }
                    },
                );
                ui.add_space(2.0);
                let _ = setting_row(
                    ui,
                    compact,
                    "减少动效",
                    "关闭悬停光效与多余动画，适合远程桌面 / 晕动敏感",
                    |ui| {
                        let mut value = self.cfg.reduce_motion;
                        if ui_kit::switch(ui, &mut value).changed() {
                            self.cfg.reduce_motion = value;
                            theme::set_reduce_motion(value);
                            ui.ctx().request_repaint();
                        }
                    },
                );
                if cfg!(windows) {
                    ui.add_space(2.0);
                    let _ = setting_row(
                        ui,
                        compact,
                        "Windows 系统材质",
                        "Win11 22H2+ 可尝试 Mica；失败自动回退，重启生效",
                        |ui| {
                            let mut value = self.cfg.window_material;
                            if ui_kit::switch(ui, &mut value).changed() {
                                self.cfg.window_material = value;
                            }
                        },
                    );
                    ui.add_space(2.0);
                    let _ = setting_row(
                        ui,
                        compact,
                        "动态壁纸引擎",
                        "Media Foundation 原生低占用（失败自动回退 mpv）",
                        |ui| {
                            let mut changed = false;
                            if segment(
                                ui,
                                self.cfg.live_backend == crate::infrastructure::config::LiveBackend::MediaFoundation,
                                "Media Foundation",
                            ) {
                                self.cfg.live_backend = crate::infrastructure::config::LiveBackend::MediaFoundation;
                                changed = true;
                            }
                            if segment(
                                ui,
                                self.cfg.live_backend == crate::infrastructure::config::LiveBackend::Mpv,
                                "mpv",
                            ) {
                                self.cfg.live_backend = crate::infrastructure::config::LiveBackend::Mpv;
                                changed = true;
                            }
                            if changed {
                                crate::application::service::wallpaper::livewall::set_windows_options(
                                    self.cfg.live_backend,
                                    self.cfg.live_gpu,
                                    self.cfg.live_pause_on_occluded,
                                );
                                self.cfg.save();
                                if let Some(active) = self.live_video_active.clone() {
                                    self.dispatch_live(LiveCmd::Set(active));
                                }
                            }
                        },
                    );
                    ui.add_space(2.0);
                    let _ = setting_row(
                        ui,
                        compact,
                        "动态壁纸显卡",
                        "仅 Media Foundation 生效；换卡后立即重建播放器",
                        |ui| {
                            let mut changed = false;
                            for (mode, label) in [
                                (crate::infrastructure::config::LiveGpuMode::HighPerformance, "独显"),
                                (crate::infrastructure::config::LiveGpuMode::PowerSaving, "核显"),
                                (crate::infrastructure::config::LiveGpuMode::Auto, "自动"),
                            ] {
                                if segment(ui, self.cfg.live_gpu == mode, label) {
                                    self.cfg.live_gpu = mode;
                                    changed = true;
                                }
                            }
                            if changed {
                                crate::application::service::wallpaper::livewall::set_windows_options(
                                    self.cfg.live_backend,
                                    self.cfg.live_gpu,
                                    self.cfg.live_pause_on_occluded,
                                );
                                self.cfg.save();
                                if self.cfg.live_backend == crate::infrastructure::config::LiveBackend::MediaFoundation {
                                    if let Some(active) = self.live_video_active.clone() {
                                        self.dispatch_live(LiveCmd::Set(active));
                                    }
                                }
                            }
                        },
                    );
                    ui.add_space(2.0);
                    let _ = setting_row(
                        ui,
                        compact,
                        "窗口遮挡自动暂停",
                        "桌面被最大化/全屏窗口覆盖时自动暂停动态壁纸以省显卡",
                        |ui| {
                            let mut value = self.cfg.live_pause_on_occluded;
                            if ui_kit::switch(ui, &mut value).changed() {
                                self.cfg.live_pause_on_occluded = value;
                                crate::application::service::wallpaper::livewall::set_windows_options(
                                    self.cfg.live_backend,
                                    self.cfg.live_gpu,
                                    self.cfg.live_pause_on_occluded,
                                );
                                self.cfg.save();
                            }
                        },
                    );
                }
            }); // 语句
        ui.add_space(12.0); // 语句

        // Behaviour ---------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.set_min_width(ui.available_width());
                section_header(ui, "启动与通用行为"); // 调用 section_header
                ui.add_space(12.0); // 语句
                let compact = self.compact; // 变量 compact
                                            // Windows/macOS/Linux use login items; Android uses a boot
                                            // receiver. iOS deliberately has no equivalent.
                if crate::infrastructure::platform::autostart::supported() {
                    // 条件分支
                    let _ = setting_row(
                        ui,
                        compact,
                        "开机自动启动",
                        "登录系统后自动运行本程序",
                        |ui| {
                            // 调用 setting_row
                            let mut auto = self.cfg.autostart; // 变量 auto
                            let changed = ui_kit::switch(ui, &mut auto).changed();
                            if changed {
                                // 条件分支
                                match crate::infrastructure::platform::autostart::set_enabled(auto)
                                {
                                    // 分支匹配
                                    Ok(_) => {
                                        // 匹配分支
                                        self.cfg.autostart = auto; // 语句
                                                                   // The toggle must survive closing to the
                                                                   // tray, not only a full process exit.
                                        self.cfg.save();
                                        self.status = if auto {
                                            // 语句
                                            "已开启开机自启".to_string() // 语句
                                        } else {
                                            // 语句
                                            "已关闭开机自启".to_string() // 语句
                                        }; // 块结束
                                    } // 块结束
                                    Err(e) => {
                                        // 匹配分支
                                        self.cfg.autostart = !auto; // 语句
                                        self.status = format!("开机自启设置失败：{e}");
                                        // 语句
                                    } // 块结束
                                } // 块结束
                            } // 块结束
                        },
                    ); // 语句
                } // 块结束
            }); // 语句
        ui.add_space(12.0); // 语句

        // 问题上报 -----------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.set_min_width(ui.available_width());
                section_header(ui, "问题上报"); // 调用 section_header
                let compact = self.compact; // 变量 compact
                ui.add_space(4.0); // 语句
                ui.label( // 语句
                    RichText::new("内置监控线程：界面卡死 / 崩溃 / 功能异常会先写入本地日志，并自动上报到 GitHub Issues（不含网络错误）。上报内容包含运行环境、最近操作与本地日志尾部，便于定位。未填 Token 时改为打开「预填好内容的」提交页面，点一下即可。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                let _ = setting_row(
                    ui,
                    compact,
                    "自动上报",
                    "出错时自动收集现场并上报，帮助快速定位修复",
                    |ui| {
                        // 调用 setting_row
                        let mut en = self.cfg.report_enabled; // 变量 en
                        let changed = ui_kit::switch(ui, &mut en).changed();
                        if changed {
                            // 条件分支
                            self.cfg.report_enabled = en; // 语句
                            crate::application::service::report::set_enabled(en); // 调用 set_enabled
                        } // 块结束
                    },
                ); // 语句
                ui.add_space(8.0); // 语句
                ui.separator(); // 语句
                ui.add_space(8.0); // 语句
                let _ = setting_row(
                    ui,
                    compact,
                    "GitHub Token",
                    "默认不内置令牌；通过环境变量 WALLPAPER_REPORT_TOKEN 配置后才静默提交，否则打开预填页面",
                    |ui| {
                        if crate::application::service::report::has_token() {
                            chip(ui, "已配置", theme::accent_soft(), theme::ok());
                        } else {
                            chip(
                                ui,
                                "未配置 · 使用网页提交",
                                theme::accent_soft(),
                                theme::subtext(),
                            );
                        } // 块结束
                    },
                ); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if ghost_button(ui, "立即上报当前状态").clicked() {
                        // 条件分支
                        crate::application::service::report::report_manual(); // 调用 report_manual
                        self.status = "已生成问题上报（本地日志 + GitHub）".to_string();
                        // 语句
                    } // 块结束
                    if ghost_button(ui, "打开 Issues 页面").clicked() {
                        // 条件分支
                        open_url(crate::application::service::report::ISSUES_URL); // 调用 open_url
                    } // 块结束
                    ui.label(
                        // 语句
                        RichText::new(format!("本地日志：{}", crate::application::service::report::log_path().display())) // 调用 new
                            .size(10.5) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                }); // 语句
            }); // 语句
        ui.add_space(12.0); // 语句

        // Resident & hotkey -------------------------------------------------
        if !crate::infrastructure::platform::is_mobile() {
            // 条件分支
            egui::Frame::none() // 调用 none
                .fill(theme::card()) // 语句
                .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
                .rounding(Rounding::same(14.0)) // 语句
                .shadow(egui::epaint::Shadow {
                    // 语句
                    offset: egui::vec2(0.0, 3.0), // 字段 offset
                    blur: 12.0,                   // 字段 blur
                    spread: 0.0,                  // 字段 spread
                    color: theme::shadow(),       // 字段 color
                }) // 语句
                .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
                .show(ui, |ui| {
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
                    {
                        // 语句
                        if ghost_button(ui, "打开托盘设置（把图标设为始终显示）").clicked()
                        {
                            // 条件分支
                            // Use rundll32 (GUI subsystem) so no console window flashes.
                            let _ = std::process::Command::new("rundll32.exe") // 变量 _
                                .args(["url.dll,FileProtocolHandler", "ms-settings:taskbar"]) // 语句
                                .spawn(); // 语句
                        } // 块结束
                    } // 块结束
                    ui.add_space(12.0); // 语句
                    let tray_desc = if self.tray.is_some() {
                        // 变量 tray_desc
                        "托盘图标已就绪" // 语句
                    } else {
                        // 语句
                        "当前环境无系统托盘，将改用全局快捷键隐藏 / 唤回" // 语句
                    }; // 块结束
                    let _ = setting_row(ui, compact, "系统托盘", tray_desc, |ui| {
                        // 调用 setting_row
                        if self.tray.is_some() {
                            // 条件分支
                            chip(ui, "可用", theme::accent_soft(), theme::ok());
                        // 调用 chip
                        } else {
                            // 语句
                            chip(ui, "不可用", theme::extreme(), theme::subtext());
                            // 调用 chip
                        } // 块结束
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(8.0); // 语句
                    let _ = setting_row(
                        ui,
                        compact,
                        "关闭时隐藏到托盘",
                        "关闭窗口后隐藏到通知区域，轮播 / 每日壁纸继续运行",
                        |ui| {
                            // 调用 setting_row
                            let mut cb = self.cfg.close_to_background; // 变量 cb
                            let changed = ui_kit::switch(ui, &mut cb).changed();
                            if changed {
                                // 条件分支
                                self.cfg.close_to_background = cb; // 语句
                            } // 块结束
                        },
                    ); // 语句
                    ui.add_space(8.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(8.0); // 语句
                    let reg = self.hotkey.is_registered(); // 变量 reg
                    let hotkey_desc = if reg {
                        // 变量 hotkey_desc
                        format!("{}：显示 / 隐藏窗口", self.hotkey.label()) // 语句
                    } else {
                        // 语句
                        "注册失败：快捷键可能被其它软件占用".to_string() // 语句
                    }; // 块结束
                    let _ = setting_row(ui, compact, "全局快捷键", &hotkey_desc, |ui| {
                        // 调用 setting_row
                        if reg {
                            // 条件分支
                            let txt = format!("已注册 · {}", self.hotkey.label()); // 变量 txt
                            chip(ui, &txt, theme::accent_soft(), theme::ok()); // 调用 chip
                        } else {
                            // 语句
                            let txt = format!("注册失败 (code {})", self.hotkey.error_code()); // 变量 txt
                            chip(ui, &txt, theme::extreme(), theme::subtext()); // 调用 chip
                        } // 块结束
                    }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(8.0); // 语句
                    let _ = setting_row(
                        ui,
                        compact,
                        "隐藏 / 退出",
                        "隐藏到托盘继续运行（含智能感知），或彻底退出并停止摄像头",
                        |ui| {
                            // 调用 setting_row
                            if ghost_button(ui, "退出应用").clicked() {
                                // 条件分支
                                actions.push(Action::Quit); // 语句
                            } // 块结束
                            if ghost_button(ui, "隐藏到托盘").clicked() {
                                // 条件分支
                                actions.push(Action::HideToTray); // 语句
                            } // 块结束
                        },
                    ); // 语句
                }); // 语句
            ui.add_space(12.0); // 语句
        } // 块结束

        // Display & compatibility -------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                section_header(ui, "显示与兼容"); // 调用 section_header
                ui.add_space(10.0); // 语句
                let (pw, ph) = self.primary_res; // 调用 let
                let res_txt = if pw > 0 && ph > 0 {
                    // 变量 res_txt
                    format!("主屏 {}×{}", pw, ph) // 语句
                } else {
                    // 语句
                    "主屏分辨率未知".to_string() // 语句
                }; // 块结束
                ui.label(
                    // 语句
                    RichText::new(format!(
                        // 调用 new
                        "检测到 {} 台显示器 · {} · 当前主题 {}", // 语句
                        self.monitors,                           // 语句
                        res_txt,                                 // 语句
                        if self.cfg.theme == 1 {
                            "深色"
                        } else {
                            "浅色"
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

        // Lock screen -------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                section_header(ui, "锁屏壁纸"); // 调用 section_header
                ui.add_space(4.0); // 语句
                ui.label( // 语句
                        RichText::new("把当前静态壁纸设为系统锁屏；动态壁纸会先截取一帧再设为静态锁屏。Windows 通过 PersonalizationCSP 写入 HKLM，首次点击会弹出系统管理员授权（UAC），点「是」后自动完成，无需手动以管理员身份运行；Ubuntu / GNOME 通过 gsettings 设置锁屏 picture-uri；macOS 锁屏跟随系统壁纸。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(12.0); // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if primary_button(ui, "将当前静态壁纸设为静态锁屏").clicked() {
                        // 条件分支
                        self.set_lock_from_current(); // 语句
                    } // 块结束
                    ui.label(
                        // 语句
                        RichText::new("当前壁纸会同步应用到锁屏") // 调用 new
                            .size(11.0) // 语句
                            .color(theme::subtext()), // 语句
                    ); // 块结束
                }); // 语句
            }); // 语句
        ui.add_space(12.0); // 语句

        // Config file -------------------------------------------------------
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(18.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                ui.set_min_width(ui.available_width());
                section_header(ui, "配置文件"); // 调用 section_header
                ui.add_space(10.0); // 语句
                egui::Frame::none() // 调用 none
                    .fill(theme::extreme()) // 语句
                    .rounding(Rounding::same(8.0)) // 语句
                    .inner_margin(egui::Margin::symmetric(11.0, 7.0)) // 语句
                    .show(ui, |ui| {
                        // 语句
                        ui.label(
                            // 语句
                            RichText::new(
                                crate::infrastructure::config::config_path()
                                    .display()
                                    .to_string(),
                            ) // 调用 new
                            .size(12.0) // 语句
                            .color(theme::subtext()), // 语句
                        ); // 块结束
                    }); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if ghost_button(ui, "打开配置目录").clicked() {
                        // 条件分支
                        actions.push(Action::OpenConfig); // 语句
                    } // 块结束
                    if primary_button(ui, "立即保存").clicked() {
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

    fn ui_wallpaper_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        page_title(ui, "壁纸设置", "显示方式 · 扫描 · 每日壁纸");
        ui.add_space(14.0);

        settings_card(ui, "显示方式", |ui| {
            let compact = self.compact;
            let _ = setting_row(
                ui,
                compact,
                "显示方式",
                "填充 / 适应 / 拉伸 / 居中 / 平铺",
                |ui| {
                    let before_fit = self.cfg.fit;
                    let fit_text = if compact {
                        self.cfg.fit.short()
                    } else {
                        self.cfg.fit.label()
                    };
                    egui::ComboBox::from_id_salt("fit_combo_wallpaper_settings")
                        .selected_text(fit_text)
                        .width(if compact { 116.0 } else { 200.0 })
                        .show_ui(ui, |ui| {
                            for f in Fit::all() {
                                let t = if compact { f.short() } else { f.label() };
                                ui.selectable_value(&mut self.cfg.fit, f, t);
                            }
                        });
                    if self.cfg.fit != before_fit {
                        actions.push(Action::ReapplyCurrent);
                    }
                },
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "检测到 {} 台显示器 · 主屏 {}×{}；壁纸会应用到所有显示器。",
                    self.monitors, self.primary_res.0, self.primary_res.1
                ))
                .size(10.5)
                .color(theme::faint()),
            );
        });
        ui.add_space(12.0);

        settings_card(ui, "扫描", |ui| {
            let compact = self.compact;
            let _ = setting_row(
                ui,
                compact,
                "扫描包含子文件夹",
                "载入本地壁纸库时递归子目录",
                |ui| {
                    let mut rc = self.cfg.recursive;
                    let changed = ui_kit::switch(ui, &mut rc).changed();
                    if changed {
                        self.cfg.recursive = rc;
                        actions.push(Action::Rescan);
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "仅壁纸尺寸",
                "过滤掉图标、小图、竖图（≥1280×720）",
                |ui| {
                    let mut wo = self.cfg.wallpaper_only;
                    let changed = ui_kit::switch(ui, &mut wo).changed();
                    if changed {
                        self.cfg.wallpaper_only = wo;
                        actions.push(Action::Rescan);
                    }
                },
            );
            ui.add_space(6.0);
            ui.label(RichText::new("当前目录").size(10.0).color(theme::faint()));
            ui.label(
                RichText::new(
                    self.cfg
                        .folder
                        .as_ref()
                        .map(|p| ellipsis(&p.display().to_string(), if compact { 44 } else { 92 }))
                        .unwrap_or_else(|| "（未选择文件夹）".to_string()),
                )
                .size(10.5)
                .color(theme::subtext()),
            );
        });
        ui.add_space(12.0);

        settings_card(ui, "每日壁纸与锁屏", |ui| {
            let compact = self.compact;
            let _ = setting_row(
                ui,
                compact,
                "自动每日换壁纸",
                "每天获取必应每日图；首次开启会立即获取",
                |ui| {
                    let mut d = self.cfg.daily_online;
                    let changed = ui_kit::switch(ui, &mut d).changed();
                    if changed {
                        self.cfg.daily_online = d;
                        if d {
                            self.online_boot_checked = true;
                            if self.online_img.is_none() {
                                self.start_online_fetch(0);
                            }
                        }
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "获取后自动设为桌面",
                "每日图下载完成后直接应用到桌面",
                |ui| {
                    let mut a = self.cfg.online_auto_set;
                    let changed = ui_kit::switch(ui, &mut a).changed();
                    if changed {
                        self.cfg.online_auto_set = a;
                    }
                },
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "把当前静态壁纸设为系统锁屏；Windows 首次会弹出管理员授权（UAC），\
                     动态壁纸会先截取一帧再设为静态锁屏。",
                )
                .size(10.5)
                .color(theme::subtext()),
            );
            ui.add_space(8.0);
            if primary_button(ui, "将当前静态壁纸设为静态锁屏").clicked() {
                self.set_lock_from_current();
            }
        });
        ui.add_space(12.0);

        settings_card(ui, "轮播", |ui| {
            let compact = self.compact;
            let _ = setting_row(
                ui,
                compact,
                "随机顺序",
                "自动轮播时按随机顺序切换",
                |ui| {
                    let mut sh = self.cfg.shuffle;
                    let changed = ui_kit::switch(ui, &mut sh).changed();
                    if changed {
                        self.cfg.shuffle = sh;
                    }
                },
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "轮播间隔 {} 秒 · 清单 {} 项；详细控制见「轮播」页。",
                    self.cfg.interval_secs,
                    self.cfg.slideshow.len()
                ))
                .size(10.5)
                .color(theme::faint()),
            );
        });
    }

    fn ui_music_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        page_title(ui, "音乐设置", "音乐目录 · 音乐音量 · 音乐循环");
        ui.add_space(14.0);
        self.ui_media_settings(ui, actions, crate::application::service::media::Kind::Audio);
    }

    fn ui_video_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        page_title(ui, "视频设置", "视频目录 · 视频音量 · 视频循环");
        ui.add_space(14.0);
        self.ui_media_settings(ui, actions, crate::application::service::media::Kind::Video);
    }

    fn ui_media_settings(
        &mut self,
        ui: &mut egui::Ui,
        actions: &mut Vec<Action>,
        kind: crate::application::service::media::Kind,
    ) {
        let compact = self.compact;
        let dirs = media_dirs_mut(&mut self.cfg.media, kind).clone();
        settings_card(ui, "媒体文件夹", |ui| {
            ui.label(
                RichText::new(match kind {
                    crate::application::service::media::Kind::Audio => {
                        "音乐库会递归扫描这些目录中的常见音频格式。"
                    }
                    crate::application::service::media::Kind::Video => {
                        "视频库会递归扫描这些目录中的常见视频格式。"
                    }
                })
                .size(10.5)
                .color(theme::subtext()),
            );
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ghost_button(ui, "＋ 添加文件夹").clicked() {
                    actions.push(Action::Media(
                        crate::interfaces::ui::pages::media::MediaAction::PickFolder(kind),
                    ));
                }
                if ghost_button(ui, "重新扫描").clicked() {
                    actions.push(Action::Media(
                        crate::interfaces::ui::pages::media::MediaAction::Rescan(kind),
                    ));
                }
            });
            ui.add_space(8.0);
            if dirs.is_empty() {
                ui.label(
                    RichText::new("还没有选择目录。")
                        .size(10.5)
                        .color(theme::faint()),
                );
            } else {
                let mut remove = None;
                for (i, d) in dirs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let full = d.display().to_string();
                        let path_w = (ui.available_width() - 64.0).max(48.0);
                        let resp = ui
                            .scope(|ui| {
                                ui.set_max_width(path_w);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(full.as_str())
                                            .size(10.5)
                                            .color(theme::subtext()),
                                    )
                                    .truncate()
                                    .selectable(false),
                                )
                            })
                            .inner;
                        let _ = resp.on_hover_text(&full);
                        if ghost_button(ui, "移除").clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    actions.push(Action::Media(
                        crate::interfaces::ui::pages::media::MediaAction::RemoveFolder(kind, i),
                    ));
                }
            }
        });
        ui.add_space(12.0);

        settings_card(ui, "播放", |ui| {
            let _ = setting_row(
                ui,
                compact,
                match kind {
                    crate::application::service::media::Kind::Audio => "音乐音量",
                    crate::application::service::media::Kind::Video => "视频音量",
                },
                "0–130%，只影响本分区；播放中调整立即生效",
                |ui| {
                    let mut vol = self.cfg.media.volume_for(kind) as f32;
                    if ui
                        .add_sized(
                            egui::vec2(if compact { 160.0 } else { 220.0 }, 18.0),
                            egui::Slider::new(&mut vol, 0.0..=130.0).show_value(false),
                        )
                        .changed()
                    {
                        actions.push(Action::Media(
                            crate::interfaces::ui::pages::media::MediaAction::Volume(
                                kind, vol as f64,
                            ),
                        ));
                    }
                    ui.label(
                        RichText::new(format!("{:.0}%", self.cfg.media.volume_for(kind)))
                            .size(10.5)
                            .color(theme::subtext()),
                    );
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                match kind {
                    crate::application::service::media::Kind::Audio => "音乐列表循环",
                    crate::application::service::media::Kind::Video => "视频列表循环",
                },
                "播完最后一项后回到第一项（仅本分区）",
                |ui| {
                    let mut repeat = self.cfg.media.repeat_for(kind);
                    let changed = ui_kit::switch(ui, &mut repeat).changed();
                    if changed {
                        self.cfg.media.set_repeat_for(kind, repeat);
                        actions.push(Action::Media(
                            crate::interfaces::ui::pages::media::MediaAction::Save,
                        ));
                    }
                },
            );
        });
    }

    fn ui_hardware_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        page_title(ui, "硬件设置", "Aura 灯效 · 采样 · 风扇");
        ui.add_space(14.0);
        let compact = self.compact;

        settings_card(ui, "服务", |ui| {
            let _ = setting_row(
                ui,
                compact,
                "华硕硬件控制",
                "Aura 灯效 / 设备 / 控制面板 / Fan Xpert（仅 Windows）",
                |ui| {
                    let mut on = self.cfg.armoury.enabled;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.armoury.enabled = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "ATK 键盘控制",
                "ATK YOGO75 PRO 键盘页的 HID 采样与下发（Evision V2）",
                |ui| {
                    let mut on = self.cfg.armoury.keyboard.enabled;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.armoury.keyboard.enabled = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "达尔优 EM915 鼠标控制",
                "EM915 鼠标页的 HID 只读采样与显式下发（私有协议 FF00）",
                |ui| {
                    let mut on = self.cfg.armoury.mouse.enabled;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.armoury.mouse.enabled = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "采样间隔",
                "后台读取 Aura / 风扇状态的频率（毫秒）",
                |ui| {
                    let mut ms = self.cfg.armoury.poll_ms as f32;
                    if ui
                        .add_sized(
                            egui::vec2(if compact { 150.0 } else { 200.0 }, 18.0),
                            egui::Slider::new(&mut ms, 300.0..=5000.0)
                                .show_value(false)
                                .step_by(100.0),
                        )
                        .changed()
                    {
                        self.cfg.armoury.poll_ms = ms.round() as u64;
                    }
                    ui.label(
                        RichText::new(format!("{} ms", self.cfg.armoury.poll_ms))
                            .size(10.5)
                            .color(theme::subtext()),
                    );
                },
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Fan Xpert 首版只读（曲线编辑仅写入本地配置）；Aura 下发约需 10 秒，\
                     期间界面会显示「下发中」。",
                )
                .size(10.5)
                .color(theme::faint()),
            );
        });
        ui.add_space(12.0);

        settings_card(ui, "系统授权", |ui| {
            let elevated = crate::infrastructure::platform::elevate::is_elevated();
            ui.label(
                RichText::new(if elevated {
                    "当前以管理员权限运行，可访问仅限 Administrators 的硬件通道。"
                } else {
                    "风扇实时读数等受限硬件通道需要管理员权限；可在这里直接弹出系统 UAC 授权并重启。"
                })
                .size(10.5)
                .color(if elevated {
                    theme::subtext()
                } else {
                    theme::amber()
                }),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui_kit::badge(
                    ui,
                    if elevated {
                        "管理员模式"
                    } else {
                        "普通权限"
                    },
                    if elevated {
                        theme::mint_soft()
                    } else {
                        theme::amber_soft()
                    },
                    if elevated {
                        theme::mint()
                    } else {
                        theme::amber()
                    },
                );
                if !elevated && ui_kit::primary_button(ui, "请求管理员授权并重启", false).clicked()
                {
                    actions.push(Action::RestartElevated);
                }
            });
        });
        ui.add_space(12.0);

        settings_card(ui, "灯效", |ui| {
            let _ = setting_row(
                ui,
                compact,
                "写入前解除独占",
                "关闭时直接覆盖，可能让 Armoury Crate 失联",
                |ui| {
                    let mut ex = self.cfg.armoury.lighting.exclusive_on_write;
                    if ui_kit::switch(ui, &mut ex).changed() {
                        self.cfg.armoury.lighting.exclusive_on_write = ex;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "跟随壁纸取色",
                "从当前壁纸提取强调色（后续里程碑）",
                |ui| {
                    let mut sync = self.cfg.armoury.lighting.sync_with_wallpaper;
                    if ui_kit::switch(ui, &mut sync).changed() {
                        self.cfg.armoury.lighting.sync_with_wallpaper = sync;
                    }
                },
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "当前模式 key {} · 颜色 {} · 亮度 {}% · 速度 {}%",
                    self.cfg.armoury.lighting.mode,
                    self.cfg.armoury.lighting.color,
                    self.cfg.armoury.lighting.brightness,
                    self.cfg.armoury.lighting.speed
                ))
                .size(10.5)
                .color(theme::faint()),
            );
        });
        ui.add_space(12.0);

        settings_card(ui, "风扇", |ui| {
            let _ = setting_row(
                ui,
                compact,
                "接管控制",
                "需要管理员权限；普通会话只保存配置",
                |ui| {
                    let mut on = self.cfg.armoury.fans.takeover;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.armoury.fans.takeover = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "滞回温度",
                "曲线拐点之间的温度缓冲，避免转速频繁抖动",
                |ui| {
                    let mut h = self.cfg.armoury.fans.hysteresis_c as f32;
                    if ui
                        .add_sized(
                            egui::vec2(if compact { 140.0 } else { 180.0 }, 18.0),
                            egui::Slider::new(&mut h, 0.0..=10.0).show_value(false),
                        )
                        .changed()
                    {
                        self.cfg.armoury.fans.hysteresis_c = h.round() as u8;
                    }
                    ui.label(
                        RichText::new(format!("{} °C", self.cfg.armoury.fans.hysteresis_c))
                            .size(10.5)
                            .color(theme::subtext()),
                    );
                },
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "当前预设 {} · 曲线 {} 个点；逐点编辑见「散热 Fan Xpert」。",
                    self.cfg.armoury.fans.preset,
                    self.cfg.armoury.fans.curve.len()
                ))
                .size(10.5)
                .color(theme::faint()),
            );
        });
    }

    fn ui_sense_settings(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        page_title(ui, "识别设置", "定时验证 · 无摄像头不感知 · 人走锁屏");
        ui.add_space(14.0);
        let compact = self.compact;

        settings_card(ui, "总开关", |ui| {
            let _ = setting_row(
                ui,
                compact,
                "智能感知",
                "有摄像头才启用：在场检测 · 人走锁屏 · 按间隔验证身份",
                |ui| {
                    let mut on = self.cfg.sense.enable;
                    if ui_kit::switch(ui, &mut on).changed() {
                        actions.push(Action::SetSenseEnabled(on));
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "摄像头",
                &format!(
                    "{} · 设备 {}（填 auto 自动选择）",
                    if self.sense_cam_live {
                        "正在出帧"
                    } else {
                        "未连接"
                    },
                    self.cfg.sense.camera_id
                ),
                |ui| {
                    egui::Frame::none()
                        .fill(theme::extreme())
                        .stroke(Stroke::new(1.0_f32, theme::border()))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(9.0, 4.0))
                        .show(ui, |ui| {
                            ui.add_sized(
                                egui::vec2(if compact { 180.0 } else { 240.0 }, 20.0),
                                egui::TextEdit::singleline(&mut self.cfg.sense.camera_id)
                                    .frame(false),
                            );
                        });
                    if ui_kit::small_button(ui, "自动选择").clicked() {
                        self.cfg.sense.camera_id = "auto".to_string();
                    }
                    if ui_kit::small_button(ui, "请求系统摄像头权限").clicked() {
                        actions.push(Action::RequestCameraPermission);
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let model_kind = self.cfg.sense.face_model;
            let sface_ready = crate::domain::sense::model::ready(FaceModelKind::Sface128);
            let arcface_ready = crate::domain::sense::model::ready(FaceModelKind::ArcFace512);
            let model_ready = sface_ready && arcface_ready;
            let downloading = self.sense_model_rx.as_ref().map(|(kind, _, _)| *kind);
            let desc = if model_ready {
                "SFace 128 维 + ArcFace 512 维均已就绪，两套模型同时参与识别".to_string()
            } else {
                format!(
                    "128 维{} · 512 维{}；缺失项会在后台自动下载，失败后 10 分钟重试",
                    if sface_ready {
                        "已就绪"
                    } else {
                        "未就绪"
                    },
                    if arcface_ready {
                        "已就绪"
                    } else {
                        "未就绪"
                    }
                )
            };
            let _ = setting_row(ui, compact, "双模型识别", &desc, |ui| {
                if model_ready {
                    ui.label(RichText::new("已就绪").size(10.0).color(theme::mint()));
                } else if let Some(kind) = downloading {
                    ui.label(
                        RichText::new(format!("{} 下载中", kind.label()))
                            .size(10.0)
                            .color(theme::amber()),
                    );
                } else {
                    if ui_kit::small_button(ui, "下载缺失依赖").clicked() {
                        actions.push(Action::DownloadSenseDependencies);
                    }
                }
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let runtime_ready =
                self.sense_runtime_ready || crate::application::service::sense::runtime_present();
            let runtime_busy = self.sense_runtime_rx.is_some();
            let runtime_retry_in = self
                .sense_runtime_retry_at
                .map(|at| at.saturating_duration_since(Instant::now()))
                .filter(|_| !runtime_ready);
            let runtime_desc = if runtime_ready {
                if cfg!(windows) {
                    "ONNX Runtime + DirectML 已就绪；推理优先使用 GPU，不可用时回退 CPU"
                } else {
                    "当前平台使用 CPU 推理，无需额外运行库"
                }
            } else if runtime_busy {
                "正在后台下载 ONNX Runtime + DirectML；下载期间仍可回退 CPU"
            } else {
                "Windows GPU 加速依赖未就绪；失败后每 10 分钟自动重试，也可手动下载"
            };
            let _ = setting_row(ui, compact, "推理运行库", runtime_desc, |ui| {
                if runtime_ready {
                    ui.label(RichText::new("已就绪").size(10.0).color(theme::mint()));
                } else if runtime_busy {
                    ui.label(RichText::new("下载中").size(10.0).color(theme::amber()));
                } else if ui_kit::small_button(ui, "手动下载运行库").clicked() {
                    actions.push(Action::DownloadSenseDependencies);
                }
            });
            if let Some(error) = self.sense_runtime_error.as_ref() {
                ui.label(
                    RichText::new(format!("最近一次运行库下载失败：{error}"))
                        .size(9.0)
                        .color(theme::danger()),
                );
            }
            if let Some(retry) = runtime_retry_in {
                ui.label(
                    RichText::new(format!(
                        "{} 分 {} 秒后自动重试",
                        retry.as_secs() / 60,
                        retry.as_secs() % 60
                    ))
                    .size(9.0)
                    .color(theme::faint()),
                );
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("阈值主模型").size(9.5).color(theme::faint()));
                for kind in FaceModelKind::ALL {
                    if ui
                        .selectable_label(kind == model_kind, kind.label())
                        .clicked()
                        && kind != model_kind
                    {
                        actions.push(Action::SetFaceModel(kind));
                    }
                }
            });
            ui.label(
                RichText::new(
                    "录入一次同时生成两套特征；512 维对侧脸、远距离和暗光更稳，128 维作为低开销补充，无需切换或重新录入。",
                )
                .size(9.0)
                .color(theme::faint()),
            );
            if !self.sense_cam_status.is_empty() {
                ui.label(RichText::new(&self.sense_cam_status).size(9.5).color(
                    if self.sense_cam_live {
                        theme::mint()
                    } else {
                        theme::faint()
                    },
                ));
            }
        });
        ui.add_space(12.0);

        settings_card(ui, "隐私与稳定性", |ui| {
            let auto = self.cfg.sense.auto_unlock;
            let _ = setting_row(
                ui,
                compact,
                "人回自动唤醒",
                if auto {
                    "应用锁屏可直接解除；系统锁屏只能唤醒，仍需 Windows 认证"
                } else {
                    "关闭后回到座位不会自动唤醒"
                },
                |ui| {
                    let mut on = self.cfg.sense.auto_unlock;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.sense.auto_unlock = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "预览打码",
                "在摄像头画面上遮挡人脸，避免旁观者看到细节",
                |ui| {
                    let mut on = self.cfg.sense.privacy_mask;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.sense.privacy_mask = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "全屏时豁免",
                "视频 / 游戏 / 演示期间不判定离开",
                |ui| {
                    let mut on = self.cfg.sense.exempt_fullscreen;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.sense.exempt_fullscreen = on;
                    }
                },
            );
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);
            let _ = setting_row(
                ui,
                compact,
                "陌生人快照",
                "检测到未授权人脸时保存一帧（隐私敏感，默认关）",
                |ui| {
                    let mut on = self.cfg.sense.stranger_snapshot;
                    if ui_kit::switch(ui, &mut on).changed() {
                        self.cfg.sense.stranger_snapshot = on;
                    }
                },
            );
        });
        ui.add_space(12.0);

        settings_card(ui, "判定", |ui| {
            ui.label(
                RichText::new(format!(
                    "离开判定 {}s · 身份每 {} 分钟验证一次 · 连续失败 {} 次锁定 · SFace 128 阈值 {:.0}% · ArcFace 512 阈值 {:.0}% · 二次确认 {} · 陌生人锁定 {} · 授权人脸 {} 位",
                    self.cfg.sense.away_secs,
                    self.cfg.sense.verify_interval_secs / 60,
                    self.cfg.sense.verify_fail_limit,
                    self.cfg.sense.face_threshold_for(FaceModelKind::Sface128) * 100.0,
                    self.cfg.sense.face_threshold_for(FaceModelKind::ArcFace512) * 100.0,
                    if self.cfg.sense.confirm_second_pass {
                        "开"
                    } else {
                        "关"
                    },
                    if self.cfg.sense.stranger_lock {
                        "开"
                    } else {
                        "关"
                    },
                    self.cfg.sense.authorized_faces.len()
                ))
                .size(10.5)
                .color(theme::subtext()),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new("两套模型分别判定，任一稳定命中已录入本人即可解锁")
                    .size(10.0)
                    .strong()
                    .color(theme::text()),
            );
            for kind in FaceModelKind::ALL {
                let (lo, hi) = kind.threshold_range();
                let mut threshold = self.cfg.sense.face_threshold_for(kind).clamp(lo, hi);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(kind.label())
                            .size(10.0)
                            .strong()
                            .color(theme::text()),
                    );
                    if ui
                        .add_sized(
                            egui::vec2(180.0, 18.0),
                            egui::Slider::new(&mut threshold, lo..=hi)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                        )
                        .changed()
                    {
                        self.cfg.sense.set_face_threshold_for(kind, threshold);
                    }
                    ui.label(
                        RichText::new(if self.sense_cam_live {
                            "即时生效"
                        } else {
                            "摄像头出帧后生效"
                        })
                        .size(9.0)
                        .color(theme::faint()),
                    );
                });
            }
            ui.label(
                RichText::new(
                    "判定使用最近约 3–4 秒的多帧综合相似度，至少两帧一致才用于解锁；单帧高分只作显示。",
                )
                .size(9.0)
                .color(theme::faint()),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "锁屏方式：{}；特征库：{}",
                    self.cfg.sense.lock_mode.label(),
                    crate::application::service::sense::face::FaceStore::gallery_path().display()
                ))
                .size(10.5)
                .color(theme::faint()),
            );
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if ghost_button(ui, "打开锁屏策略").clicked() {
                    self.tab = Tab::Policy;
                    self.nav_from_mobile = true;
                }
                if ghost_button(ui, "打开实时感知").clicked() {
                    self.tab = Tab::Sense;
                    self.nav_from_mobile = true;
                }
            });
        });
    }

    fn ui_about(&mut self, ui: &mut egui::Ui) {
        // 函数 ui_about
        ui.vertical_centered(|ui| {
            // 语句
            ui.add_space(12.0); // 语句
            let (r, _) = ui.allocate_exact_size(Vec2::new(84.0, 84.0), egui::Sense::hover()); // 调用 let
            ui.painter()
                .rect_filled(r, Rounding::same(22.0), theme::accent()); // 语句
            paint_brand(ui.painter(), r);
            ui.add_space(12.0); // 语句
            ui.label(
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
            ui.painter()
                .rect_filled(vr, Rounding::same(12.0), theme::accent_soft()); // 语句
            ui.painter().galley(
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
            let cap = crate::infrastructure::platform::wallpaper_support(); // 变量 cap
            ui.horizontal_wrapped(|ui| {
                // 语句
                ui.label(
                    // 语句
                    RichText::new(format!(
                        "当前平台：{}",
                        crate::infrastructure::platform::name()
                    )) // 调用 new
                    .size(11.5) // 语句
                    .color(theme::subtext()), // 语句
                ); // 块结束
                let (fill, col, txt) = if cap.can_set {
                    // 调用 let
                    (
                        theme::accent_soft(),
                        theme::ok(),
                        format!("{} · 可设置", cap.label),
                    ) // 语句
                } else {
                    // 语句
                    (
                        theme::extreme(),
                        theme::subtext(),
                        format!("{} · 仅浏览", cap.label),
                    ) // 语句
                }; // 块结束
                chip(ui, &txt, fill, col); // 调用 chip
            }); // 语句
            ui.label(RichText::new(cap.note).size(11.0).color(theme::subtext()));
            // 语句
        }); // 语句
        ui.add_space(18.0); // 语句
        egui::Frame::none() // 调用 none
            .fill(theme::card()) // 语句
            .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
            .rounding(Rounding::same(14.0)) // 语句
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(20.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                section_header(ui, "功能一览"); // 调用 section_header
                ui.add_space(10.0); // 语句
                let features = [
                    // 变量 features
                    ("📁", "批量载入", "从本地文件夹载入图片，可递归子目录"), // 语句
                    ("📌", "固定壁纸", "静态图片设为静态壁纸；视频设为动态壁纸"), // 语句
                    (
                        "🎞",
                        "自动轮播",
                        "按间隔更换，支持顺序 / 随机，动态壁纸视频亦可加入",
                    ), // 语句
                    ("🖥", "显示方式", "填充 / 适应 / 拉伸 / 居中 / 平铺"),    // 语句
                    ("🎨", "主题切换", "浅色 / 深色主题，即时生效"),          // 语句
                    ("💾", "配置保存", "设置自动持久化，开机自启可选"),       // 语句
                ]; // 语句
                   // 紧凑布局下功能卡片改为单列，避免双列在窄屏里被压得过窄。
                let ncols = if self.compact { 1 } else { 2 }; // 变量 ncols
                ui.columns(ncols, |cols| {
                    // 语句
                    for (i, (icon, title, desc)) in features.iter().enumerate() {
                        // 循环
                        let col = &mut cols[i % ncols]; // 变量 col
                        col.horizontal(|ui| {
                            // 语句
                            let (ir, _) =
                                ui // 调用 let
                                    .allocate_exact_size(
                                        Vec2::new(30.0, 30.0),
                                        egui::Sense::hover(),
                                    ); // 语句
                            ui.painter() // 语句
                                .rect_filled(ir, Rounding::same(9.0), theme::accent_soft()); // 语句
                            ui.painter().text(
                                // 语句
                                ir.center(),                      // 语句
                                egui::Align2::CENTER_CENTER,      // 字段 egui
                                *icon,                            // 语句
                                egui::FontId::proportional(15.0), // 字段 egui
                                theme::accent(),                  // 字段 theme
                            ); // 块结束
                            ui.vertical(|ui| {
                                // 语句
                                ui.label(
                                    // 语句
                                    RichText::new(*title) // 调用 new
                                        .size(12.5) // 语句
                                        .strong() // 语句
                                        .color(theme::text()), // 语句
                                ); // 块结束
                                ui.label(RichText::new(*desc).size(11.0).color(theme::subtext()));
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
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(20.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                section_header(ui, "下载（各平台）"); // 调用 section_header
                ui.add_space(10.0); // 语句
                ui.label(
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
                for (label, url) in links {
                    // 循环
                    if self.compact {
                        // 条件分支
                        // 紧凑布局：下载按钮与名称一行，URL 另起一行完整显示，避免横向溢出。
                        ui.horizontal(|ui| {
                            // 语句
                            if ghost_button(ui, "⬇ 下载").clicked() {
                                // 条件分支
                                open_url(url); // 调用 open_url
                            } // 块结束
                            ui.label(RichText::new(label).size(12.0).color(theme::accent()));
                            // 语句
                        }); // 语句
                        ui.label(RichText::new(url).size(10.0).color(theme::subtext()));
                    // 语句
                    } else {
                        // 语句
                        ui.horizontal(|ui| {
                            // 语句
                            if ghost_button(ui, "⬇ 下载").clicked() {
                                // 条件分支
                                open_url(url); // 调用 open_url
                            } // 块结束
                            ui.label(RichText::new(label).size(12.0).color(theme::accent())); // 语句
                            ui.label(RichText::new(url).size(10.0).color(theme::subtext()));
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
            .shadow(egui::epaint::Shadow {
                // 语句
                offset: egui::vec2(0.0, 3.0), // 字段 offset
                blur: 12.0,                   // 字段 blur
                spread: 0.0,                  // 字段 spread
                color: theme::shadow(),       // 字段 color
            }) // 语句
            .inner_margin(egui::Margin::symmetric(20.0, 16.0)) // 语句
            .show(ui, |ui| {
                // 语句
                section_header(ui, "遇到问题？"); // 调用 section_header
                ui.add_space(8.0); // 语句
                ui.label( // 语句
                    RichText::new("请先描述遇到的问题（操作步骤、现象、期望结果），再点击「上传到 Issues」。反馈会连同版本、平台、最近操作和日志一起提交；没有自动创建成功时会打开预填好的 GitHub 新建 Issue 页面。") // 调用 new
                        .size(11.5) // 语句
                        .color(theme::subtext()), // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                egui::Frame::none()
                    .fill(theme::extreme())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.feedback_text)
                                .hint_text(
                                    "例如：在「网上壁纸库 → MotionBGs → 全部」点「下一页」没有反应……",
                                )
                                .desired_rows(4)
                                .desired_width(f32::INFINITY)
                                .char_limit(4000)
                                .frame(false),
                        );
                        if resp.changed() {
                            self.feedback_note = None;
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let n = self.feedback_text.chars().count();
                    ui.label(
                        RichText::new(format!("{n} / 4000 字"))
                            .size(10.5)
                            .color(theme::faint()),
                    );
                    if self.feedback_text.chars().count() > 4000 {
                        ui.label(
                            RichText::new("描述过长，提交时会截断")
                                .size(10.5)
                                .color(theme::accent()),
                        );
                    }
                });
                if let Some(note) = self.feedback_note.as_ref() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(note)
                            .size(11.0)
                            .color(theme::accent()),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    // 语句
                    if primary_button(ui, "上传到 Issues").clicked() {
                        // 条件分支
                        let text: String = self
                            .feedback_text
                            .chars()
                            .take(4000)
                            .collect::<String>()
                            .trim()
                            .to_string();
                        if text.is_empty() {
                            self.feedback_note = Some(
                                "请先填写问题描述，再点击「上传到 Issues」。".to_string(),
                            );
                        } else {
                            crate::application::service::report::report_manual_with_text(&text);
                            self.feedback_text.clear();
                            self.feedback_note = Some(
                                "正在提交到 GitHub Issues…若自动创建不可用，会打开预填好的 Issue 页面，请确认后提交。"
                                    .to_string(),
                            );
                        }
                    } // 块结束
                    if ghost_button(ui, "查看 Issues").clicked() {
                        // 条件分支
                        open_url(crate::application::service::report::ISSUES_URL); // 调用 open_url
                    } // 块结束
                }); // 语句
            }); // 语句
    } // 块结束
} // 块结束

impl eframe::App for App {
    // 实现
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 函数 update
        // 看门狗心跳：每帧打点，监控线程据此判断 UI 是否卡死。
        crate::application::service::report::heartbeat(); // 调用 heartbeat
                                                          // 先处理电源 / 显示事件：后续轮播计时、壁纸恢复都以唤醒后的时间为准。
        self.handle_power_events(ctx);
        if crate::application::instances::take_show_request() {
            self.autostart_launch = false;
            crate::application::service::report::note("单实例：唤回主界面");
            self.show_window(ctx);
            crate::application::instances::acknowledge_show_request();
        }
        // 本帧开始时的配置基线：必须在处理任何后台任务结果（下载完成 → 加入轮播 /
        // 在线壁纸日期等）之前取，否则这些异步改动会被算进基线，末尾的自动保存
        // 认为「没有变化」而不落盘——表现为「＋ 轮播(原视频)」提示已加入、重启后却丢失。
        let snap = Snapshot::of(&self.cfg); // 变量 snap
        if self.autostart_launch {
            self.autostart_launch = false;
            self.hide_to_tray(ctx);
        }
        if self.applied_theme != self.cfg.theme {
            // 条件分支
            theme::apply(ctx, self.cfg.theme == 1); // 调用 apply
            self.applied_theme = self.cfg.theme; // 语句
        } // 块结束

        // 适配笔记本等不同屏幕尺寸：首帧把窗口收进当前显示器的可用范围
        // （预留任务栏 / 标题栏），只缩小不放大，也不打扰已最大化的窗口。
        if !self.window_fitted && self.shot.is_none() {
            // 条件分支
            self.window_fitted = true; // 语句
            let (mon, maximized, cur) = ctx.input(|i| {
                // 调用 let
                let v = i.viewport(); // 变量 v
                (v.monitor_size, v.maximized, v.inner_rect.map(|r| r.size())) // 语句
            }); // 块结束
            if let (Some(mon), Some(cur)) = (mon, cur) {
                // 条件分支
                if !maximized.unwrap_or(false) && mon.x > 1.0 && mon.y > 1.0 {
                    // 条件分支
                    let max = egui::vec2((mon.x - 48.0).max(360.0), (mon.y - 96.0).max(560.0)); // 变量 max
                    let want = egui::vec2(cur.x.min(max.x), cur.y.min(max.y)); // 变量 want
                    if (want.x - cur.x).abs() > 1.0 || (want.y - cur.y).abs() > 1.0 {
                        // 条件分支
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(want));
                        // 语句
                    } // 块结束
                } // 块结束
            } // 块结束
        } // 块结束

        // Screen-size adaptation screenshot mode (`--shots <dir>`): drive the
        // resize / capture state machine every frame and keep repainting.
        if self.shot.is_some() {
            // 条件分支
            ctx.request_repaint(); // 语句
            if self.shot_pre(ctx) {
                // 条件分支
                return; // 返回
            } // 块结束
        } // 块结束

        // System tray: react to menu / click actions queued by the tray handlers.
        let tray_actions = self.tray.as_ref().map(|t| t.drain()).unwrap_or_default(); // 变量 tray_actions
        for action in tray_actions {
            // 循环
            match action {
                // 分支匹配
                crate::infrastructure::platform::tray::TrayAction::Show => {
                    // 匹配分支
                    crate::application::service::report::note("托盘：显示主界面"); // 语句
                    self.show_window(ctx) // 语句
                } // 块结束
                crate::infrastructure::platform::tray::TrayAction::Hide => {
                    // 匹配分支
                    crate::application::service::report::note("托盘：隐藏到托盘"); // 语句
                    self.hide_to_tray(ctx) // 语句
                } // 块结束
                crate::infrastructure::platform::tray::TrayAction::Quit => {
                    // 匹配分支
                    // Tray "Quit" must really terminate the background process
                    // and remove the notification-area icon, not just hide.
                    crate::application::service::report::note("托盘：退出应用"); // 语句
                    self.hard_exit(); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // Keep `window_hidden` in sync with the OS-level hidden state (tray menu
        // actions are applied directly on the native thread).
        #[cfg(windows)] // 语句
        {
            // 语句
            let was_hidden = self.window_hidden;
            self.window_hidden = crate::infrastructure::platform::winhide::is_hidden(); // 语句
            if was_hidden && !self.window_hidden && self.status.contains("已隐藏到系统托盘")
            {
                self.status = "已唤回窗口".to_string();
            }
        } // 块结束
          // 隐藏或最小化时都视为「前台不可见」：不再为页面动效 / 缩略图轮询重绘。
        let ui_inactive = self.window_hidden || self.window_minimized(ctx);

        // Global hotkey: show / hide the window (bonus shortcut, tray optional).
        if self.hotkey.take_toggle() {
            // 条件分支
            if self.window_hidden {
                // 条件分支
                self.show_window(ctx); // 语句
                self.status = "已唤回窗口".to_string(); // 语句
            } else {
                // 语句
                self.hide_to_tray(ctx); // 语句
            } // 块结束
        } // 块结束

        // "X" close -> hide to tray instead of quitting (unless the user chose
        // Quit). We can swallow the close as long as there is a way to bring the
        // window back: the system tray, or the global hotkey as a fallback.
        let can_restore = self.tray.is_some() || self.hotkey.is_registered(); // 变量 can_restore
        if should_background_on_close(
            // 条件分支
            ctx.input(|i| i.viewport().close_requested()), // 语句
            self.cfg.close_to_background,                  // 语句
            can_restore,                                   // 语句
            self.force_quit,                               // 语句
        ) {
            // 关闭窗口时若智能感知仍在采集摄像头，不能悄悄躲进托盘——那正是
            // 「退出后智能感知还在跑」的来源。先询问：彻底退出 / 后台隐藏。
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose); // 语句
            if self.cfg.sense.enable {
                self.quit_prompt = true;
            } else {
                self.hide_to_tray(ctx); // 语句
            }
        } // 块结束

        // Poll background full-disk scan.
        let scan_result = self.scan_rx.as_ref().and_then(|rx| rx.try_recv().ok()); // 变量 scan_result
        if let Some(found) = scan_result {
            // 条件分支
            self.scan_rx = None; // 语句
            self.scanning = false; // 语句
            self.thumb.reset(); // 语句
            self.tex_cache.clear(); // 语句
            self.tex_order.clear(); // 语句
            self.preview = None; // 语句
            self.images = found; // 语句
            self.albums = crate::domain::wallpaper::albums::build_albums(&self.images, None); // 语句
            self.permission_issues.clear(); // 语句
            self.current = if self.images.is_empty() {
                None
            } else {
                Some(0)
            }; // 语句
            self.status = if self.images.is_empty() {
                // 语句
                "全盘扫描完成，但未找到符合条件的壁纸".to_string() // 语句
            } else {
                // 语句
                format!(
                    // 语句
                    "全盘扫描完成：符合壁纸要求 {} 张{}", // 语句
                    self.images.len(),                    // 语句
                    if self.cfg.wallpaper_only {
                        // 条件分支
                        "（已过滤图标/小图/竖图等）" // 语句
                    } else {
                        // 语句
                        "" // 语句
                    }  // 块结束
                ) // 块结束
            }; // 块结束
            self.last_switch = Instant::now(); // 语句
        } // 块结束

        // Poll background online-wallpaper fetch.
        let online_result = self.online_rx.as_ref().and_then(|rx| rx.try_recv().ok()); // 变量 online_result
        if let Some(res) = online_result {
            // 条件分支
            self.online_rx = None; // 语句
            self.online_loading = false; // 语句
            match res {
                // 分支匹配
                Ok(img) => {
                    // 匹配分支
                    if let Some(t) =
                        crate::application::service::wallpaper::thumbs::load_image(&img.path, 1400)
                    {
                        // 条件分支
                        let ci = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 ci
                        let tex = ctx.load_texture(
                            // 变量 tex
                            format!("online:{}", img.path.display()), // 语句
                            ci,                                       // 语句
                            egui::TextureOptions::LINEAR,             // 字段 egui
                        ); // 块结束
                        self.online_tex = Some(tex); // 语句
                    } else {
                        // 语句
                        self.online_tex = None; // 语句
                    } // 块结束
                    self.cfg.last_online_date = img.date.clone(); // 语句
                    self.status = format!("已获取在线壁纸：{}", img.title); // 语句
                    self.online_img = Some(img); // 语句
                    if self.cfg.online_auto_set {
                        // 条件分支
                        self.apply_online_wallpaper(); // 语句
                    } // 块结束
                } // 块结束
                Err(e) => {
                    // 匹配分支
                    self.status = format!("在线壁纸获取失败：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // Daily online wallpaper: bootstrap on launch, then refresh every 24h.
        if self.cfg.daily_online && !self.online_loading {
            // 条件分支
            if !self.online_boot_checked {
                // 条件分支
                self.online_boot_checked = true; // 语句
                self.start_online_fetch(0); // 语句
            } else if self.last_online_auto.elapsed() >= Duration::from_secs(86_400) {
                // 条件分支
                self.last_online_auto = Instant::now(); // 语句
                self.start_online_fetch(0); // 语句
            } // 块结束
        } // 块结束

        // 网上壁纸库：列表请求结果 → 换页 / 更新网格。
        if let Some(res) = self.web_list_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            // 条件分支
            self.web_list_rx = None; // 语句
            self.web_loading = false; // 语句
            match res {
                // 分支匹配
                Ok(p) => {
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
                    let suffix = if failed > 0 {
                        format!("（{failed} 个站点暂不可用）")
                    } else {
                        String::new()
                    };
                    let kind = if self.web_dynamic {
                        "动态壁纸"
                    } else {
                        "静态壁纸"
                    };
                    self.status = format!(
                        "汇总查询（{kind}）：第 {} 页，本页 {} 张{}",
                        self.web_page,
                        self.web_items.len(),
                        suffix
                    ); // 语句
                } // 块结束
                Err(e) => {
                    // 匹配分支
                    self.web_error = Some(e.clone()); // 语句
                    self.web_pending_item = None; // 语句
                    self.status = format!("网上壁纸库汇总查询失败：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // 网上壁纸库：缩略图下载结果 → 纹理。
        for (url, t) in self.web_thumb.poll() {
            // 循环
            match t {
                // 分支匹配
                Some(t) => {
                    // 匹配分支
                    let img = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 img
                    let tex = ctx.load_texture(
                        // 变量 tex
                        format!("webt:{url}"),        // 语句
                        img,                          // 语句
                        egui::TextureOptions::LINEAR, // 字段 egui
                    ); // 块结束
                    if !self.web_thumbs.contains_key(&url) {
                        // 条件分支
                        self.web_thumb_order.push(url.clone()); // 语句
                    } // 块结束
                    self.web_thumbs.insert(url, Some(tex)); // 语句
                } // 块结束
                None => {
                    // 匹配分支
                    if !self.web_thumbs.contains_key(&url) {
                        // 条件分支
                        self.web_thumb_order.push(url.clone()); // 语句
                    } // 块结束
                    self.web_thumbs.insert(url, None); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        self.enforce_web_tex_cap(); // 语句

        // 网上壁纸库：原图下载结果 → 预览纹理 + 待办动作。
        if let Some((id, res)) = self.web_full_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            // 条件分支
            self.web_full_rx = None; // 语句
            self.web_busy = false; // 语句
            match res {
                // 分支匹配
                Ok(full) => {
                    // 匹配分支
                    if self.web_preview_id == Some(id) {
                        // 条件分支
                        // 大图解码交给后台（见 previewer 轮询），这里只登记目标。
                        self.web_preview_want = Some(full.path.clone()); // 语句
                        self.previewer.request(&full.path, 1600); // 调用 request
                    } // 块结束
                    self.status = format!("原图已就绪：{}", full.title); // 语句
                    self.web_full.insert(id, Some(full.clone())); // 语句
                    if let Some((pid, kind)) = self.web_pending {
                        // 条件分支
                        if pid == id {
                            // 条件分支
                            self.web_pending = None; // 语句
                            self.apply_web_full(kind, &full); // 语句
                        } // 块结束
                    } // 块结束
                } // 块结束
                Err(e) => {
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
        self.web_video_jobs
            .retain(|(rx, after)| match rx.try_recv() {
                // 调用 retain
                Ok(res) => {
                    // 匹配分支
                    video_done.push((res, *after)); // 语句
                    false // 语句
                } // 块结束
                Err(std::sync::mpsc::TryRecvError::Empty) => true, // 匹配分支
                Err(std::sync::mpsc::TryRecvError::Disconnected) => false, // 匹配分支
            }); // 语句
        for (res, after) in video_done {
            // 循环
            match res {
                // 分支匹配
                Ok(path) => {
                    // 匹配分支
                    match after {
                        // 分支匹配
                        WebVideoAfter::Live => {
                            self.with_mpv_or_download(AfterMpv::LiveWallpaper(path))
                        } // 匹配分支
                        WebVideoAfter::Playlist => {
                            // 匹配分支
                            self.add_to_playlist(&path); // 语句
                            self.precache_live_posters(); // 让新加入的视频也生成缩略图/首帧海报
                            self.status = format!("原视频已加入轮播：{}", path.display());
                            // 语句
                        } // 块结束
                        WebVideoAfter::Lock => self.with_mpv_or_download(AfterMpv::LockVideo(path)), // 匹配分支
                        WebVideoAfter::Save => {
                            // 匹配分支
                            self.status = format!("动态壁纸已下载到 {}", path.display());
                            // 语句
                        } // 块结束
                    } // 块结束
                } // 块结束
                Err(e) => self.status = format!("动态壁纸下载失败：{e}"), // 匹配分支
            } // 块结束
        } // 块结束

        // mpv 按需下载结果：完成后若有待办动作（设为动态壁纸 / 锁屏）就执行。
        if let Some(res) = self.mpv_dl_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            // 条件分支
            self.mpv_dl_rx = None; // 语句
            self.mpv_dl_busy = false; // 语句
            match res {
                // 分支匹配
                Ok(path) => {
                    // 匹配分支
                    if let Some(after) = self.mpv_after.take() {
                        // 条件分支
                        self.run_after_mpv(after); // 语句
                    } else {
                        // 语句
                        self.status = format!("mpv 已就绪：{}", path.display());
                        // 语句
                    } // 块结束
                      // mpv 就绪后补生成动态壁纸首帧海报（供缩略图 / 秒切）。
                    self.precache_live_posters(); // 语句
                } // 块结束
                Err(e) => {
                    // 匹配分支
                    self.mpv_after = None; // 语句
                    self.status = format!("mpv 不可用：{e}"); // 语句
                } // 块结束
            } // 块结束
        } // 块结束

        // 首次进入「网上壁纸库」时自动载入第一页。
        if self.tab == Tab::Web4k && !self.web_loaded_once && !self.web_loading {
            // 条件分支
            self.web_loaded_once = true; // 语句
            self.web_load(1); // 语句
        } // 块结束

        // 后台大图预览解码结果 → 上传纹理（库/轮播「当前壁纸」大图、网上壁纸库详情大图）。
        for (src, _max, t) in self.previewer.poll() {
            // 循环
            let Some(t) = t else {
                continue;
            }; // 变量 Some
            let img = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 img
            let tex = ctx.load_texture(
                // 变量 tex
                format!("preview:{}", src.display()), // 语句
                img,                                  // 语句
                egui::TextureOptions::LINEAR,         // 字段 egui
            ); // 块结束
            if let Some((logical, want)) = self.preview_src.clone() {
                // 条件分支
                if want == src {
                    // 条件分支
                    self.preview = Some((logical, tex.clone())); // 语句
                } // 块结束
            } // 块结束
            if self.web_preview_want.as_deref() == Some(src.as_path()) {
                // 条件分支
                self.web_preview_tex = Some(tex); // 语句
            } // 块结束
        } // 块结束

        // 后台「设置壁纸 / 视频截帧」结果。
        loop {
            // 循环
            let done = match self.wall_rx.try_recv() {
                // 变量 done
                Ok(d) => d,      // 匹配分支
                Err(_) => break, // 匹配分支
            }; // 块结束
            match done {
                // 分支匹配
                WallDone::Static {
                    path,
                    name,
                    result,
                    dynamic,
                } => {
                    // 匹配分支
                    match result {
                        // 分支匹配
                        // Android 动态壁纸要等用户在系统预览页点「设为壁纸」才真正生效，
                        // 这里只报告「已打开预览」。
                        Ok(_) if dynamic => {
                            self.status =
                                format!("已打开系统壁纸预览：{name}（点「设为壁纸」生效）")
                        }
                        Ok(_) => self.status = format!("已设置静态壁纸：{name}"), // 匹配分支
                        Err(e) => {
                            // 匹配分支
                            self.status = if dynamic {
                                format!("设置动态壁纸失败：{e}")
                            } else {
                                format!("设置静态壁纸失败：{e}")
                            }; // 语句
                            crate::application::service::report::report_error("设置壁纸", &e);
                            // 调用 report_error
                        } // 块结束
                    } // 块结束
                      // 若这次设置的是「待启动动态壁纸」的首帧海报，且仍是当前目标，
                      // 就在此刻启动宿主（底层已铺好海报，不会闪旧壁纸）。
                    if self // 条件分支
                        .pending_live // 语句
                        .as_ref() // 语句
                        .map(|(v, p)| {
                            // 调用 map
                            p.as_path() == path.as_path() // 语句
                                && self.cfg.last_path.as_deref() == Some(v.as_path())
                            // 语句
                        }) // 语句
                        .unwrap_or(false)
                    // 语句
                    {
                        // 语句
                        if let Some((video, _)) = self.pending_live.take() {
                            // 条件分支
                            self.start_live_wallpaper(&video); // 语句
                        } // 块结束
                    } // 块结束
                      // 只有在「仍是这张静态图」时才收掉动态壁纸宿主，避免误停新开的动态壁纸。
                    if self.stop_live_after_set.as_deref() == Some(path.as_path()) // 条件分支
                        && self.cfg.last_path.as_deref() == Some(path.as_path())
                    // 语句
                    {
                        // 语句
                        self.stop_live_after_set = None; // 语句
                        self.dispatch_live(LiveCmd::Stop); // 语句
                    } // 块结束
                } // 块结束
                WallDone::Poster {
                    out,
                    to_lock,
                    result,
                } => {
                    // 匹配分支
                    if to_lock {
                        // 条件分支
                        match result {
                            // 分支匹配
                            Ok(_) => self.apply_lock_screen(&out), // 匹配分支
                            Err(e) => {
                                // 匹配分支
                                self.status = format!("动态壁纸锁屏失败：{e}"); // 语句
                                crate::application::service::report::report_error(
                                    "动态壁纸锁屏",
                                    &e,
                                );
                                // 调用 report_error
                            } // 块结束
                        } // 块结束
                    } // 块结束
                } // 块结束
            } // 块结束
        } // 块结束

        // 动态壁纸宿主线程（Windows）的结果回传。
        while let Ok((what, res)) = self.live_rx.try_recv() {
            // 循环
            self.on_live_done(what, res); // 语句
        } // 块结束

        // 后台「提权设置锁屏」的结果回传。
        if let Some(res) = self.lock_elev_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            // 条件分支
            self.lock_elev_rx = None; // 语句
            match res {
                // 分支匹配
                crate::infrastructure::platform::elevate::ElevationResult::Ok => {
                    // 匹配分支
                    self.status = "已设置锁屏壁纸（已通过管理员授权）".to_string();
                    // 语句
                } // 块结束
                crate::infrastructure::platform::elevate::ElevationResult::Cancelled => {
                    // 匹配分支
                    self.status = "已取消管理员授权，未设置锁屏壁纸".to_string();
                    // 语句
                } // 块结束
                crate::infrastructure::platform::elevate::ElevationResult::Failed(msg) => {
                    // 匹配分支
                    self.status = format!("锁屏设置失败：{msg}"); // 语句
                    crate::application::service::report::report_error("锁屏", &msg);
                    // 调用 report_error
                } // 块结束
            } // 块结束
        } // 块结束

        // 后台动态壁纸首帧海报生成结果（释放去重标记，缩略图下一帧自然拉取）。
        while let Ok((out, _ok)) = self.poster_rx.try_recv() {
            // 循环
            self.posters_pending.remove(&out); // 语句
        } // 块结束

        // drain finished thumbnails
        for (p, t) in self.thumb.poll() {
            // 循环
            match t {
                // 分支匹配
                Some(t) => {
                    // 匹配分支
                    let img = ColorImage::from_rgba_unmultiplied([t.w, t.h], &t.rgba); // 变量 img
                    let tex = ctx.load_texture(
                        // 变量 tex
                        format!("thumb:{}", p.display()), // 语句
                        img,                              // 语句
                        egui::TextureOptions::LINEAR,     // 字段 egui
                    ); // 块结束
                    if !self.tex_cache.contains_key(&p) {
                        // 条件分支
                        self.tex_order.push(p.clone()); // 语句
                    } // 块结束
                    self.tex_cache.insert(p, Some(tex)); // 语句
                } // 块结束
                None => {
                    // 匹配分支
                    if !self.tex_cache.contains_key(&p) {
                        // 条件分支
                        self.tex_order.push(p.clone()); // 语句
                    } // 块结束
                    self.tex_cache.insert(p, None); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        self.enforce_tex_cap(); // 语句

        // keyboard shortcuts
        if self.slide_count() > 1 {
            // 条件分支
            let (right, left) = ctx.input(|i| {
                // 调用 let
                (
                    // 语句
                    i.key_pressed(egui::Key::ArrowRight), // 语句
                    i.key_pressed(egui::Key::ArrowLeft),  // 语句
                ) // 块结束
            }); // 语句
            if right {
                // 条件分支
                self.advance(ctx); // 语句
            } else if left {
                // 条件分支
                self.step_back(ctx); // 语句
            } // 块结束
        } // 块结束

        // ensure preview for current
        if let Some(p) = self.current_path() {
            // 条件分支
            // 视频（动态壁纸）也用其首帧海报当预览，所以这里不再排除视频。
            if self.preview.as_ref().map(|(q, _)| q != &p).unwrap_or(true) {
                // 条件分支
                self.load_preview(ctx, &p); // 语句
            } // 块结束
        } // 块结束

        // 轮播首次开始时，后台预热动态壁纸的首帧海报（供进入动态壁纸时秒切）。
        if self.cfg.mode == Mode::Slideshow && self.cfg.running && !self.posters_warmed {
            // 条件分支
            self.posters_warmed = true; // 语句
            self.precache_live_posters(); // 语句
        } // 块结束

        // slideshow ticking
        if self.cfg.mode == Mode::Slideshow && self.cfg.running && self.slide_count() > 0 {
            // 条件分支
            let iv = Duration::from_secs(self.cfg.interval_secs.max(1)); // 变量 iv
            if self.last_switch.elapsed() >= iv {
                // 条件分支
                self.advance(ctx); // 语句
            } // 块结束
            let remain = iv.saturating_sub(self.last_switch.elapsed()); // 变量 remain
                                                                        // 隐藏时只按轮播到点时间唤醒；可见时保留 400ms 以刷新倒计时。
            let cap = if ui_inactive {
                iv
            } else {
                Duration::from_millis(400)
            };
            ctx.request_repaint_after(remain.min(cap)); // 语句
        } else if !ui_inactive
            && matches!(self.tab, Tab::Library | Tab::Slideshow)
            && !self.images.is_empty()
        {
            // 条件分支
            ctx.request_repaint_after(Duration::from_millis(350)); // 语句
        } else if !ui_inactive && matches!(self.tab, Tab::Web4k | Tab::Online) {
            // 网上壁纸 / 每日壁纸的缩略图与预览在后台解码，定期刷新让结果及时上屏。
            ctx.request_repaint_after(Duration::from_millis(350));
        } // 块结束

        if !ui_inactive && self.media_mpv.is_some() && matches!(self.tab, Tab::Music | Tab::Video) {
            // 播放进度与音量状态需要低频刷新。
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        // Responsive: use the compact, touch-friendly layout on phones/tablets
        // (or a narrow desktop window), and the sidebar layout otherwise.
        self.compact = // 语句
            crate::infrastructure::platform::is_mobile() || ctx.screen_rect().width() < COMPACT_BREAK; // 调用 is_mobile
                                                                                                       // Android：读取系统栏安全区，避免标题被状态栏遮挡、底部导航被虚拟
                                                                                                       // 导航栏 / 手势条遮挡。限流到每 300ms 一次，兼顾旋转 / 键盘变化的实时性。
        #[cfg(target_os = "android")] // 语句
        {
            // 语句
            if self.safe_poll.elapsed() >= Duration::from_millis(300) {
                // 条件分支
                self.safe_poll = Instant::now(); // 语句
                if let Some((top, bottom)) = crate::interfaces::android_jni::system_insets() {
                    // 条件分支
                    let ppp = ctx.pixels_per_point().max(0.5); // 变量 ppp
                    self.safe_top = (top / ppp).clamp(0.0, 96.0); // 语句
                    self.safe_bottom = (bottom / ppp).clamp(0.0, 120.0); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        let (touch_h, pad) = if self.compact {
            // 调用 let
            (46.0, egui::vec2(16.0, 10.0)) // 语句
        } else {
            // 语句
            (34.0, egui::vec2(15.0, 8.0)) // 语句
        }; // 块结束
        ctx.style_mut(|s| {
            // 语句
            s.spacing.interact_size.y = touch_h; // 语句
            s.spacing.button_padding = pad; // 语句
        }); // 语句

        let mut actions: Vec<Action> = Vec::new(); // 变量 actions
                                                   // 极光背景是整窗的底层：顶栏 / 侧栏 / 状态栏都是悬浮玻璃，从同一张环境图上透出。
        theme::paint_window_bg_alpha(
            ctx,
            if self.window_material_active && self.shot.is_none() {
                128
            } else {
                255
            },
        );
        self.tick_sense(ctx);
        if self.sense_lock_ui {
            self.draw_sense_lock_overlay(ctx);
            self.draw_quit_prompt(ctx);
            return;
        }
        self.tick_hardware(ctx);
        self.tick_media(ctx);
        self.tick_music_library(ctx);
        self.tick_live(ctx);
        self.draw_header(ctx, &mut actions); // 语句
        if self.compact {
            // 条件分支
            if self.nav_from_mobile {
                if self.draw_mobile_page_header(ctx, &mut actions) {
                    self.nav_from_mobile = false;
                }
            } else {
                self.draw_bottom_nav(ctx); // 语句
            }
        } else {
            // 语句
            self.draw_sidebar(ctx); // 语句
        } // 块结束
        self.draw_status_bar(ctx); // 语句
        self.draw_center(ctx, &mut actions); // 语句
        self.draw_face_enroll_overlay(ctx);
        self.apply(ctx, actions); // 语句
        self.draw_quit_prompt(ctx); // 智能感知开启时，关窗先确认是否彻底退出
        if self.live.snapshot().active() {
            // 页面动作在绘制后执行；补一次定时重绘，确保刚启动的宿主 /
            // mpv 状态在下一帧继续推进。
            ctx.request_repaint_after(Duration::from_millis(150));
        }

        self.sync_playlist();
        let snap2 = Snapshot::of(&self.cfg); // 变量 snap2
        if snap != snap2 {
            // 条件分支
            self.cfg.save(); // 语句
        } // 块结束

        self.shot_post(ctx); // 语句
        if self.cfg.daily_online {
            // 每日壁纸只需每 24 小时检查一次；隐藏时每分钟醒一次足够。
            ctx.request_repaint_after(Duration::from_secs(60));
        }
        // 前台页面上的异步任务（扫描 / 下载 / 虚化等）需要低频收结果；感知与
        // 直播在各自 tick 里已有更精确的调度，不再为它们额外空转。
        if !ui_inactive
            && (self.scanning
                || self.online_rx.is_some()
                || self.web_list_rx.is_some()
                || self.web_full_rx.is_some()
                || !self.web_video_jobs.is_empty()
                || self.mpv_dl_rx.is_some()
                || self.sense_blur_rx.is_some()
                || self.aura_apply_rx.is_some()
                || self.keyboard_apply_rx.is_some()
                || self.mouse_apply_rx.is_some()
                || (self.tab.is_hardware() && self.cfg.armoury.enabled))
        {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        // 每次更新都同步隐藏态：托盘线程可能直接改了 OS 窗口状态。
        self.sync_background_mode(ctx);
    } // 块结束

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Mica 生效时必须让 GL 清屏保持全透明；普通模式用主题底色，
        // 避免透明视口在极端情况下闪出桌面。
        if self.window_material_active && self.shot.is_none() {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            theme::bg().to_normalized_gamma_f32()
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // 函数 on_exit
        self.shutdown_sense();
        self.cfg.save(); // 语句
        self.live.stop();
        self.media_mpv = None;
        self.library_mpv = None;
    } // 块结束
} // 块结束

const PRESETS: &[(&str, u64)] = &[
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

fn chip(ui: &mut egui::Ui, text: &str, fill: Color32, color: Color32) {
    // 函数 chip
    let compact = ui.ctx().screen_rect().width() < COMPACT_BREAK;
    // 标签始终保持单行：窄屏上的「动态壁纸 MP4」一旦逐字换行，
    // 会把右侧工具栏撑成竖排。宽度不够时应整体换到下一行。
    let font = egui::FontId::proportional(if compact { 10.5 } else { 11.5 });
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let pad_x = if compact { 7.0 } else { 10.0 };
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(galley.size().x + pad_x * 2.0, galley.size().y + 6.0),
        egui::Sense::hover(),
    );
    ui.painter().rect_filled(rect, Rounding::same(20.0), fill);
    ui.painter().galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
} // 块结束

/// Rounded chip used for the selected folder path.
fn folder_chip(ui: &mut egui::Ui, text: &str) {
    // 函数 folder_chip
    egui::Frame::none() // 调用 none
        .fill(theme::extreme()) // 语句
        .rounding(Rounding::same(8.0)) // 语句
        .inner_margin(egui::Margin::symmetric(11.0, 5.0)) // 语句
        .show(ui, |ui| {
            // 语句
            ui.label(RichText::new(text).size(12.5).color(theme::text())); // 语句
        }); // 语句
} // 块结束

/// Rounded search box used on the library toolbar.
fn search_field(ui: &mut egui::Ui, text: &mut String, width: f32) {
    // 函数 search_field
    egui::Frame::none() // 调用 none
        .fill(theme::extreme()) // 语句
        .stroke(Stroke::new(1.0_f32, theme::border())) // 语句
        .rounding(Rounding::same(8.0)) // 语句
        .inner_margin(egui::Margin::symmetric(9.0, 4.0)) // 语句
        .show(ui, |ui| {
            // 语句
            ui.add(
                // 语句
                egui::TextEdit::singleline(text) // 调用 singleline
                    .hint_text("按文件名过滤…") // 语句
                    .desired_width(width) // 语句
                    .frame(false), // 语句
            ); // 块结束
        }); // 语句
} // 块结束

fn tab_from_index(i: usize) -> Tab {
    // 函数 tab_from_index
    match i {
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
        15 => Tab::WallpaperSettings,
        16 => Tab::MusicSettings,
        17 => Tab::VideoSettings,
        18 => Tab::HardwareSettings,
        19 => Tab::SenseSettings,
        20 => Tab::Live,
        21 => Tab::MusicLibrary,
        22 => Tab::Keyboard,
        23 => Tab::Mouse,
        24 => Tab::AduGuard,
        _ => Tab::Web4k, // 匹配分支
    } // 块结束
} // 块结束

/// 中央内容区底板。
///
/// 桌面端把页面限制在一条居中的内容带里，并在四周留出安全间距；手机 /
/// 平板保持原来的全宽布局，避免白白吃掉本就紧张的可视宽度。
fn page_body(ui: &mut egui::Ui, compact: bool) -> egui::Ui {
    let outer = ui.available_rect_before_wrap();
    if compact {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(outer)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_width(outer.width());
        return child;
    }

    let width = outer.width().min(PAGE_MAX_W).max(280.0);
    let surface = egui::Rect::from_min_size(
        egui::pos2(outer.center().x - width * 0.5, outer.top()),
        Vec2::new(width, outer.height()),
    );
    let m = theme::material(theme::GlassLevel::Soft);
    let rounding = Rounding::same(22.0);
    let painter = ui.painter();
    painter.rect_filled(surface, rounding, m.fill_bottom);
    painter.rect_stroke(surface, rounding, Stroke::new(1.0_f32, m.stroke));
    painter.line_segment(
        [
            egui::pos2(surface.left() + 24.0, surface.top() + 1.0),
            egui::pos2(surface.right() - 24.0, surface.top() + 1.0),
        ],
        Stroke::new(1.0_f32, m.highlight),
    );
    theme::paint_noise(ui, surface, m.noise_alpha);

    let inner = surface.shrink2(Vec2::splat(PAGE_PAD));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_width(inner.width());
    child.set_clip_rect(inner);
    child
}

fn page_title(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    // 函数 page_title
    ui.horizontal(|ui| {
        // 语句
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 38.0), egui::Sense::hover()); // 调用 let
        ui.painter().rect_filled(
            bar.expand2(Vec2::new(3.0, 1.0)),
            Rounding::same(2.5),
            ui_kit::with_alpha(theme::glow(), 28),
        );
        ui.painter()
            .rect_filled(bar, Rounding::same(1.5), theme::glow()); // 语句
        ui.add_space(6.0); // 语句
        ui.vertical(|ui| {
            // 语句
            ui.label(
                RichText::new(title)
                    .size(21.0)
                    .strong()
                    .color(theme::text()),
            ); // 语句
            ui.label(RichText::new(subtitle).size(11.5).color(theme::subtext()));
            // 语句
        }); // 语句
    }); // 语句
} // 块结束

fn section_header(ui: &mut egui::Ui, text: &str) {
    // 函数 section_header
    ui.horizontal(|ui| {
        // 语句
        let (bar, _) = ui.allocate_exact_size(Vec2::new(3.0, 16.0), egui::Sense::hover()); // 调用 let
        ui.painter()
            .rect_filled(bar, Rounding::same(1.5), theme::accent()); // 语句
        ui.add_space(4.0); // 语句
        ui.label(RichText::new(text).size(14.0).strong().color(theme::text())); // 语句
    }); // 语句
} // 块结束

/// 设置页统一卡片：圆角 + 细描边 + 轻阴影。
fn settings_card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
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
            section_header(ui, title);
            ui.add_space(12.0);
            body(ui);
        });
}

fn setting_label(ui: &mut egui::Ui, title: &str, desc: &str) {
    // 函数 setting_label
    ui.vertical(|ui| {
        // 语句
        ui.label(
            RichText::new(title)
                .size(13.0)
                .strong()
                .color(theme::text()),
        ); // 语句
        ui.label(RichText::new(desc).size(11.0).color(theme::subtext())); // 语句
    }); // 语句
} // 块结束

/// 单个设置项的一行：桌面端为「左侧标题 + 说明、右侧控件」同一行；紧凑端（手机 /
/// 窄屏）改为纵向堆叠（标题在上、控件在下），避免较长的说明文字把右侧控件挤出屏幕。
fn setting_row<R>(
    ui: &mut egui::Ui,
    compact: bool,
    title: &str,
    desc: &str,
    control: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    let mut out = None;
    if compact {
        ui.vertical(|ui| {
            setting_label(ui, title, desc);
            ui.add_space(8.0);
            out = Some(ui.horizontal(control).inner);
        });
    } else {
        ui.horizontal(|ui| {
            setting_label(ui, title, desc);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                out = Some(control(ui));
            });
        });
    }
    out
}

/// 顶栏副标题：每个页面回答一句「这页干什么」。
fn tab_subtitle(tab: Tab) -> &'static str {
    match tab {
        Tab::Sense => "在场检测 · 人走自动锁屏 / 人回唤醒提示",
        Tab::Policy => "离开多久锁 · 谁能解锁 · 安全兜底",
        Tab::Dashboard => "整机状态 · 一键切换场景",
        Tab::Devices => "本机灯效设备 · 风扇通道 · 接口",
        Tab::Keyboard => "ATK 键盘 · 灯效 · 改键 · 高级键 · 点阵屏 · 性能 · 宏 · 配置 · 测试",
        Tab::Mouse => "达尔优 EM915 · DPI · 灯效 · 按键 · 性能",
        Tab::Lighting => "官方 Aura COM · 分区开关与实时预览",
        Tab::Fan => "曲线编辑 · 实时转速需管理员",
        Tab::AduGuard => "监控 ADU.exe 句柄泄漏 · 超阈值自动强制结束",
        Tab::Web4k => "多站点在线壁纸库",
        Tab::Library => "本地图库 · 一键设为壁纸",
        Tab::Slideshow => "定时轮播 · 播放清单",
        Tab::Online => "每日一图 · 自动更换",
        Tab::Music => "本地音乐库 · 后台播放",
        Tab::MusicLibrary => "全渠道在线乐库 · 分类歌曲 · 仅免费曲目",
        Tab::Video => "本地视频库 · 独立播放窗口",
        Tab::Live => "央视 / 卫视 · 官方鉴权 · 独立播放窗口",
        Tab::WallpaperSettings => "显示方式 · 扫描 · 每日壁纸",
        Tab::MusicSettings => "音乐目录 · 音乐音量 · 音乐循环",
        Tab::VideoSettings => "视频目录 · 视频音量 · 视频循环",
        Tab::HardwareSettings => "服务 · 灯效 · 风扇",
        Tab::SenseSettings => "感知开关 · 摄像头 · 隐私",
        Tab::Settings => "外观 · 行为 · 托盘 · 上报",
        Tab::About => "版本 · 平台能力 · 反馈",
    }
}

/// 矢量图标：不依赖字体里的几何字形（本机 msyh 缺 `◱ ⬒ ▦` 等，会渲染成豆腐块）。
fn paint_brand(p: &egui::Painter, rect: egui::Rect) {
    // 品牌标记：框 + 山（与「本地图库」图标同源，放大版）。
    let c = rect.center();
    let r = rect.width() * 0.5;
    let inner = egui::Rect::from_center_size(c, Vec2::splat(r * 1.1));
    p.rect_stroke(
        inner,
        Rounding::same(r * 0.14),
        Stroke::new(1.9_f32, Color32::WHITE),
    );
    p.add(egui::Shape::line(
        vec![
            egui::pos2(inner.left() + r * 0.06, inner.bottom() - r * 0.16),
            egui::pos2(c.x - r * 0.1, inner.top() + r * 0.28),
            egui::pos2(c.x + r * 0.06, inner.top() + r * 0.52),
            egui::pos2(inner.right() - r * 0.06, inner.top() + r * 0.28),
        ],
        Stroke::new(1.8_f32, Color32::WHITE),
    ));
}

fn paint_tab_icon(p: &egui::Painter, rect: egui::Rect, tab: Tab, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let s = Stroke::new(1.55_f32, color);
    let line = |a: egui::Pos2, b: egui::Pos2| p.line_segment([a, b], s);
    // `k` 是半径系数（0–1），保留参数让调用处读起来直观。
    let polar = |deg: f32, k: f32| {
        let rad = deg.to_radians();
        egui::pos2(c.x + rad.cos() * r * k, c.y + rad.sin() * r * k)
    };
    match tab {
        // 眼睛：在场检测。
        Tab::Sense => {
            p.circle_stroke(c, r * 0.62, s);
            p.circle_filled(c, r * 0.22, color);
            line(polar(200.0, 0.78), polar(200.0, 1.05));
            line(polar(340.0, 0.78), polar(340.0, 1.05));
        }
        // 盾牌：锁屏策略。
        Tab::Policy => {
            let pts = vec![
                egui::pos2(c.x - r * 0.6, c.y - r * 0.75),
                egui::pos2(c.x + r * 0.6, c.y - r * 0.75),
                egui::pos2(c.x + r * 0.55, c.y + r * 0.15),
                egui::pos2(c.x, c.y + r * 0.9),
                egui::pos2(c.x - r * 0.55, c.y + r * 0.15),
            ];
            p.add(egui::Shape::closed_line(pts, s));
        }
        // 三条横杠 + 指针：控制面板。
        Tab::Dashboard => {
            for (i, w) in [0.75_f32, 1.0, 0.55].iter().enumerate() {
                let y = c.y - r * 0.5 + i as f32 * r * 0.5;
                line(
                    egui::pos2(c.x - r * 0.8, y),
                    egui::pos2(c.x - r * 0.8 + r * 1.6 * w, y),
                );
            }
            p.circle_filled(egui::pos2(c.x + r * 0.55, c.y - r * 0.5), 1.9, color);
        }
        // 四宫格：设备。
        Tab::Devices => {
            let k = r * 0.44;
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let rr = egui::Rect::from_center_size(
                    egui::pos2(c.x + dx * k * 1.15, c.y + dy * k * 1.15),
                    Vec2::splat(k * 1.5),
                );
                p.rect_stroke(rr, Rounding::same(1.5), Stroke::new(1.4_f32, color));
            }
        }
        // 键盘：外框 + 两排键帽。
        Tab::Keyboard => {
            let frame = egui::Rect::from_center_size(c, Vec2::new(r * 1.8, r * 1.15));
            p.rect_stroke(frame, Rounding::same(2.5), s);
            let kw = r * 0.16;
            let kh = r * 0.14;
            for row in 0..2 {
                let y = frame.top() + r * (0.28 + row as f32 * 0.34);
                for i in 0..5 {
                    let x = frame.left() + r * (0.28 + i as f32 * 0.27);
                    p.rect_filled(
                        egui::Rect::from_center_size(egui::pos2(x, y), Vec2::new(kw, kh)),
                        Rounding::same(1.0),
                        color,
                    );
                }
            }
        }
        // 鼠标：圆角机身 + 滚轮。
        Tab::Mouse => {
            let body = egui::Rect::from_center_size(c, Vec2::new(r * 1.0, r * 1.55));
            let radius = r * 0.46;
            p.rect_stroke(body, Rounding::same(radius), s);
            p.line_segment(
                [
                    egui::pos2(c.x, body.top() + body.height() * 0.06),
                    egui::pos2(c.x, body.top() + body.height() * 0.38),
                ],
                Stroke::new(1.2_f32, color),
            );
            p.rect_filled(
                egui::Rect::from_center_size(
                    egui::pos2(c.x, body.top() + body.height() * 0.20),
                    Vec2::new(r * 0.13, r * 0.22),
                ),
                Rounding::same(1.5),
                color,
            );
        }
        // 灯泡：灯效。
        Tab::Lighting => {
            p.circle_stroke(c + Vec2::new(0.0, -r * 0.2), r * 0.5, s);
            for i in 0..6 {
                let a = i as f32 * 60.0 - 90.0;
                line(polar(a, 0.72), polar(a, 1.0));
            }
            line(
                egui::pos2(c.x - r * 0.3, c.y + r * 0.45),
                egui::pos2(c.x + r * 0.3, c.y + r * 0.45),
            );
        }
        // 三叶风扇：散热。
        Tab::Fan => {
            p.circle_stroke(c, r * 0.16, Stroke::new(1.4_f32, color));
            for i in 0..3 {
                let a0 = i as f32 * 120.0 - 90.0;
                let a1 = a0 + 62.0;
                let mut pts = Vec::new();
                for k in 0..7 {
                    let t = k as f32 / 6.0;
                    let a = a0 + (a1 - a0) * t;
                    let rad = r * (0.42 + 0.5 * t);
                    let ang = a.to_radians();
                    pts.push(egui::pos2(c.x + ang.cos() * rad, c.y + ang.sin() * rad));
                }
                p.add(egui::Shape::line(pts, Stroke::new(1.4_f32, color)));
            }
        }
        // 盾牌 + 脉冲线：ADU 句柄守护。
        Tab::AduGuard => {
            let pts = vec![
                egui::pos2(c.x - r * 0.6, c.y - r * 0.72),
                egui::pos2(c.x + r * 0.6, c.y - r * 0.72),
                egui::pos2(c.x + r * 0.54, c.y + r * 0.14),
                egui::pos2(c.x, c.y + r * 0.88),
                egui::pos2(c.x - r * 0.54, c.y + r * 0.14),
            ];
            p.add(egui::Shape::closed_line(pts, s));
            let pulse = vec![
                egui::pos2(c.x - r * 0.36, c.y + r * 0.04),
                egui::pos2(c.x - r * 0.16, c.y + r * 0.04),
                egui::pos2(c.x - r * 0.04, c.y - r * 0.24),
                egui::pos2(c.x + r * 0.10, c.y + r * 0.28),
                egui::pos2(c.x + r * 0.20, c.y + r * 0.04),
                egui::pos2(c.x + r * 0.36, c.y + r * 0.04),
            ];
            p.add(egui::Shape::line(pulse, Stroke::new(1.3_f32, color)));
        }
        // 地球：网上壁纸库。
        Tab::Web4k => {
            p.circle_stroke(c, r * 0.72, s);
            line(
                egui::pos2(c.x - r * 0.72, c.y),
                egui::pos2(c.x + r * 0.72, c.y),
            );
            line(
                egui::pos2(c.x, c.y - r * 0.72),
                egui::pos2(c.x, c.y + r * 0.72),
            );
        }
        // 相框 + 山：本地图库。
        Tab::Library => {
            p.rect_stroke(
                egui::Rect::from_center_size(c, Vec2::splat(r * 1.6)),
                Rounding::same(2.0),
                s,
            );
            p.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x - r * 0.72, c.y + r * 0.62),
                    egui::pos2(c.x - r * 0.16, c.y - r * 0.2),
                    egui::pos2(c.x + r * 0.12, c.y + r * 0.18),
                    egui::pos2(c.x + r * 0.42, c.y - r * 0.32),
                    egui::pos2(c.x + r * 0.72, c.y + r * 0.62),
                ],
                Stroke::new(1.35_f32, color),
            ));
        }
        // 播放三角：轮播。
        Tab::Slideshow => {
            p.rect_stroke(
                egui::Rect::from_center_size(c, Vec2::new(r * 1.7, r * 1.4)),
                Rounding::same(3.0),
                s,
            );
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - r * 0.22, c.y - r * 0.38),
                    egui::pos2(c.x + r * 0.38, c.y),
                    egui::pos2(c.x - r * 0.22, c.y + r * 0.38),
                ],
                color,
                Stroke::NONE,
            ));
        }
        // 音符：音乐播放器。
        Tab::Music => {
            p.circle_stroke(
                egui::pos2(c.x - r * 0.38, c.y + r * 0.38),
                r * 0.26,
                Stroke::new(1.5_f32, color),
            );
            line(
                egui::pos2(c.x - r * 0.14, c.y + r * 0.38),
                egui::pos2(c.x - r * 0.14, c.y - r * 0.62),
            );
            line(
                egui::pos2(c.x - r * 0.14, c.y - r * 0.62),
                egui::pos2(c.x + r * 0.48, c.y - r * 0.48),
            );
            line(
                egui::pos2(c.x + r * 0.48, c.y - r * 0.48),
                egui::pos2(c.x + r * 0.48, c.y + r * 0.28),
            );
            p.circle_stroke(
                egui::pos2(c.x + r * 0.26, c.y + r * 0.48),
                r * 0.22,
                Stroke::new(1.5_f32, color),
            );
        }
        // 唱片架 + 音符：在线音乐库。
        Tab::MusicLibrary => {
            let frame = egui::Rect::from_center_size(c, Vec2::new(r * 1.65, r * 1.45));
            p.rect_stroke(frame, Rounding::same(2.0), s);
            for i in 0..2 {
                let y = frame.center().y - r * 0.12 + i as f32 * r * 0.44;
                line(
                    egui::pos2(frame.left() + r * 0.2, y),
                    egui::pos2(frame.right() - r * 0.3, y),
                );
            }
            p.circle_filled(
                egui::pos2(frame.right() - r * 0.34, frame.bottom() - r * 0.2),
                r * 0.12,
                color,
            );
            line(
                egui::pos2(frame.right() - r * 0.22, frame.bottom() - r * 0.2),
                egui::pos2(frame.right() - r * 0.22, frame.top() + r * 0.2),
            );
        }
        // 胶片 + 播放三角：视频播放器。
        Tab::Video | Tab::Live => {
            let frame = egui::Rect::from_center_size(c, Vec2::new(r * 1.75, r * 1.3));
            p.rect_stroke(frame, Rounding::same(2.5), s);
            for i in 0..3 {
                let x = frame.left() + r * 0.22 + i as f32 * r * 0.56;
                p.rect_filled(
                    egui::Rect::from_center_size(
                        egui::pos2(x, frame.top() + r * 0.12),
                        Vec2::new(r * 0.16, r * 0.12),
                    ),
                    Rounding::ZERO,
                    color,
                );
                p.rect_filled(
                    egui::Rect::from_center_size(
                        egui::pos2(x, frame.bottom() - r * 0.12),
                        Vec2::new(r * 0.16, r * 0.12),
                    ),
                    Rounding::ZERO,
                    color,
                );
            }
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(c.x - r * 0.22, c.y - r * 0.3),
                    egui::pos2(c.x + r * 0.3, c.y),
                    egui::pos2(c.x - r * 0.22, c.y + r * 0.3),
                ],
                color,
                Stroke::NONE,
            ));
        }
        // 日历：每日壁纸。
        Tab::Online => {
            let rr = egui::Rect::from_center_size(c, Vec2::new(r * 1.6, r * 1.5));
            p.rect_stroke(rr, Rounding::same(2.0), s);
            line(
                egui::pos2(rr.left(), rr.top() + r * 0.42),
                egui::pos2(rr.right(), rr.top() + r * 0.42),
            );
            for i in 0..2 {
                for j in 0..2 {
                    p.circle_filled(
                        egui::pos2(
                            c.x - r * 0.32 + j as f32 * r * 0.64,
                            c.y + r * 0.02 + i as f32 * r * 0.4,
                        ),
                        1.5,
                        color,
                    );
                }
            }
        }
        // 齿轮：设置。
        Tab::Settings
        | Tab::WallpaperSettings
        | Tab::MusicSettings
        | Tab::VideoSettings
        | Tab::HardwareSettings
        | Tab::SenseSettings => {
            p.circle_stroke(c, r * 0.42, s);
            p.circle_stroke(c, r * 0.78, Stroke::new(1.3_f32, color));
            for i in 0..8 {
                let a = i as f32 * 45.0;
                line(polar(a, 0.78), polar(a, 0.98));
            }
        }
        // 信息：关于。
        Tab::About => {
            p.circle_stroke(c, r * 0.8, s);
            p.circle_filled(egui::pos2(c.x, c.y - r * 0.36), 1.9, color);
            line(
                egui::pos2(c.x, c.y - r * 0.06),
                egui::pos2(c.x, c.y + r * 0.42),
            );
        }
    }
}

/// 一级分区图标：壁纸 / 硬件 / 人脸。全部矢量绘制，不依赖图标字体。
fn paint_section_icon(p: &egui::Painter, rect: egui::Rect, s: Section, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new(1.55_f32, color);
    match s {
        // 相框 + 山与太阳：壁纸。
        Section::Wallpaper => {
            let frame = egui::Rect::from_center_size(c, Vec2::splat(r * 1.7));
            p.rect_stroke(frame, Rounding::same(2.0), stroke);
            p.circle_stroke(
                egui::pos2(frame.left() + r * 0.45, frame.top() + r * 0.42),
                r * 0.16,
                Stroke::new(1.3_f32, color),
            );
            p.add(egui::Shape::line(
                vec![
                    egui::pos2(frame.left() + r * 0.12, frame.bottom() - r * 0.16),
                    egui::pos2(frame.left() + r * 0.52, frame.center().y + r * 0.1),
                    egui::pos2(frame.left() + r * 0.78, frame.bottom() - r * 0.34),
                    egui::pos2(frame.right() - r * 0.12, frame.bottom() - r * 0.16),
                ],
                stroke,
            ));
        }
        // 芯片 + 引脚：硬件。
        Section::Hardware => {
            let chip = egui::Rect::from_center_size(c, Vec2::splat(r * 1.15));
            p.rect_stroke(chip, Rounding::same(2.0), stroke);
            p.rect_stroke(
                egui::Rect::from_center_size(c, Vec2::splat(r * 0.5)),
                Rounding::same(1.0),
                Stroke::new(1.2_f32, color),
            );
            for k in [-0.5_f32, 0.0, 0.5] {
                let d = r * 0.575 * k;
                p.line_segment(
                    [
                        egui::pos2(chip.left(), c.y + d),
                        egui::pos2(chip.left() - r * 0.28, c.y + d),
                    ],
                    Stroke::new(1.2_f32, color),
                );
                p.line_segment(
                    [
                        egui::pos2(chip.right(), c.y + d),
                        egui::pos2(chip.right() + r * 0.28, c.y + d),
                    ],
                    Stroke::new(1.2_f32, color),
                );
                p.line_segment(
                    [
                        egui::pos2(c.x + d, chip.top()),
                        egui::pos2(c.x + d, chip.top() - r * 0.28),
                    ],
                    Stroke::new(1.2_f32, color),
                );
            }
        }
        // 取景框 + 人像：人脸识别。
        Section::Sense => {
            let f = egui::Rect::from_center_size(c, Vec2::splat(r * 1.7));
            let k = r * 0.42;
            for (pt, dx, dy) in [
                (f.left_top(), 1.0, 1.0),
                (f.right_top(), -1.0, 1.0),
                (f.left_bottom(), 1.0, -1.0),
                (f.right_bottom(), -1.0, -1.0),
            ] {
                p.line_segment(
                    [pt, pt + Vec2::new(dx * k, 0.0)],
                    Stroke::new(1.6_f32, color),
                );
                p.line_segment(
                    [pt, pt + Vec2::new(0.0, dy * k)],
                    Stroke::new(1.6_f32, color),
                );
            }
            p.circle_stroke(egui::pos2(c.x, c.y - r * 0.3), r * 0.26, stroke);
            p.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x - r * 0.42, c.y + r * 0.62),
                    egui::pos2(c.x - r * 0.26, c.y + r * 0.18),
                    egui::pos2(c.x + r * 0.26, c.y + r * 0.18),
                    egui::pos2(c.x + r * 0.42, c.y + r * 0.62),
                ],
                stroke,
            ));
        }
        // 黑胶唱片：音乐。
        Section::Music => {
            let disc = egui::Rect::from_center_size(c, Vec2::splat(r * 1.6));
            p.circle_stroke(disc.center(), r * 0.78, stroke);
            p.circle_stroke(disc.center(), r * 0.5, Stroke::new(1.2_f32, color));
            p.circle_filled(disc.center(), r * 0.12, color);
            p.line_segment(
                [
                    egui::pos2(c.x + r * 0.18, c.y - r * 0.16),
                    egui::pos2(c.x + r * 0.62, c.y - r * 0.62),
                ],
                Stroke::new(1.4_f32, color),
            );
        }
        // 显示器 + 播放三角：视频。
        Section::Video => {
            let screen = egui::Rect::from_center_size(
                egui::pos2(c.x, c.y - r * 0.12),
                Vec2::new(r * 1.65, r * 1.15),
            );
            p.rect_stroke(screen, Rounding::same(2.5), stroke);
            p.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(screen.center().x - r * 0.2, screen.center().y - r * 0.3),
                    egui::pos2(screen.center().x + r * 0.34, screen.center().y),
                    egui::pos2(screen.center().x - r * 0.2, screen.center().y + r * 0.3),
                ],
                color,
                Stroke::NONE,
            ));
            p.line_segment(
                [
                    egui::pos2(c.x - r * 0.55, c.y + r * 0.64),
                    egui::pos2(c.x + r * 0.55, c.y + r * 0.64),
                ],
                Stroke::new(1.4_f32, color),
            );
            p.line_segment(
                [
                    egui::pos2(c.x, screen.bottom()),
                    egui::pos2(c.x, c.y + r * 0.64),
                ],
                Stroke::new(1.3_f32, color),
            );
        }
    }
}

/// 一级分区按钮：56px 图标 + 10px 名称。选中时整块强调底 + 左侧竖条。
fn section_button(ui: &mut egui::Ui, section: Section, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(60.0, 58.0), egui::Sense::click());
    let hovered = resp.hovered();
    let t = if theme::reduce_motion() {
        if hovered {
            1.0
        } else {
            0.0
        }
    } else {
        ui.ctx().animate_bool(resp.id, hovered)
    };
    if selected {
        theme::paint_rect_glow(
            ui.painter(),
            rect.shrink2(Vec2::new(2.0, 2.0)),
            Rounding::same(12.0),
            theme::glow(),
            28,
        );
        ui.painter().rect_filled(
            rect.shrink2(Vec2::new(2.0, 2.0)),
            Rounding::same(12.0),
            theme::accent_soft(),
        );
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 1.0, rect.center().y - 11.0),
                egui::vec2(3.0, 22.0),
            ),
            Rounding::same(2.0),
            theme::accent(),
        );
    } else if t > 0.01 {
        let base = theme::accent_soft();
        let c = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (70.0 * t) as u8);
        ui.painter()
            .rect_filled(rect.shrink2(Vec2::new(2.0, 2.0)), Rounding::same(12.0), c);
    }
    let color = if selected {
        theme::accent()
    } else if hovered {
        theme::text()
    } else {
        theme::subtext()
    };
    let icon_y = rect.center().y - 9.0;
    paint_section_icon(
        ui.painter(),
        egui::Rect::from_center_size(egui::pos2(rect.center().x, icon_y), Vec2::splat(18.0)),
        section,
        color,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, icon_y + 19.0),
        egui::Align2::CENTER_CENTER,
        section.label(),
        egui::FontId::proportional(9.0),
        color,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// 二级子页按钮：整行 32px，图标 + 名称，选中时浅底 + 左侧色条。
fn subpage_button(ui: &mut egui::Ui, tab: Tab, selected: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    if selected {
        theme::paint_rect_glow(ui.painter(), rect, Rounding::same(8.0), theme::glow(), 18);
        ui.painter()
            .rect_filled(rect, Rounding::same(8.0), theme::accent_soft());
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 1.0, rect.center().y - 7.0),
                egui::vec2(3.0, 14.0),
            ),
            Rounding::same(2.0),
            theme::accent(),
        );
    } else if hovered {
        ui.painter()
            .rect_filled(rect, Rounding::same(8.0), theme::extreme());
    }
    let color = if selected {
        theme::accent()
    } else if hovered {
        theme::text()
    } else {
        theme::subtext()
    };
    let icon_center = egui::pos2(rect.left() + 20.0, rect.center().y);
    paint_tab_icon(
        ui.painter(),
        egui::Rect::from_center_size(icon_center, Vec2::splat(14.0)),
        tab,
        color,
    );
    ui.painter().text(
        egui::pos2(icon_center.x + 15.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        tab.short_page(),
        egui::FontId::proportional(11.5),
        color,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// 二级栏顶部的一句话说明（一级菜单的定位）。
fn section_hint(s: Section) -> &'static str {
    match s {
        Section::Wallpaper => "图库 · 轮播 · 每日一图",
        Section::Music => "本地音乐 · 在线乐库 · 后台播放",
        Section::Video => "本地视频 · 电视直播",
        Section::Hardware => "Aura 灯效 · 键盘 · 鼠标 · 风扇",
        Section::Sense => "人走锁屏 · 人回提示",
    }
}

/// 顶栏 HUD 用的英文分区代号。
fn section_code(s: Section) -> &'static str {
    match s {
        Section::Wallpaper => "WALLPAPER",
        Section::Music => "AUDIO",
        Section::Video => "VIDEO",
        Section::Hardware => "HARDWARE",
        Section::Sense => "SENTINEL",
    }
}

/// 移动端内容区顶部的二级页签：自动换行的胶囊。
///
/// 壁纸分区有 5 个页签，390px 宽放不下一行。之前用隐藏滚动条的横向
/// `ScrollArea`，第 5 个只露出半个圆角、也没有任何可横滑的提示，等于
/// 入口不可点。这里改用 `horizontal_wrapped`：一行放不下就换行，
/// 保证每个页签都完整可见、可点，不依赖手势。
fn mobile_subtabs(ui: &mut egui::Ui, kids: &'static [Tab], current: Tab) -> Option<Tab> {
    let mut hit = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
        for t in kids {
            let selected = *t == current;
            let text = t.short_page();
            let galley = ui.painter().layout_no_wrap(
                text.to_string(),
                egui::FontId::proportional(11.5),
                if selected {
                    theme::accent()
                } else {
                    theme::subtext()
                },
            );
            let w = galley.size().x + 26.0;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), egui::Sense::click());
            if selected {
                ui.painter()
                    .rect_filled(rect, Rounding::same(14.0), theme::accent_soft());
            } else if resp.hovered() {
                ui.painter()
                    .rect_filled(rect, Rounding::same(14.0), theme::extreme());
            }
            ui.painter().galley(
                egui::pos2(
                    rect.center().x - galley.size().x * 0.5,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                if selected {
                    theme::accent()
                } else {
                    theme::subtext()
                },
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                hit = Some(*t);
            }
        }
    });
    hit
}

/// 太阳 / 月亮：主题切换（同样是矢量，避免字形缺失）。
fn paint_theme_icon(p: &egui::Painter, rect: egui::Rect, dark: bool, color: Color32) {
    let c = rect.center();
    let s = Stroke::new(1.5_f32, color);
    if dark {
        // 当前是深色 → 显示太阳（点了会变浅色）。
        p.circle_stroke(c, rect.width() * 0.24, s);
        for i in 0..8 {
            let a = (i as f32 * 45.0).to_radians();
            let (x, y) = (a.cos(), a.sin());
            let r = rect.width() * 0.5;
            p.line_segment(
                [
                    egui::pos2(c.x + x * r * 0.6, c.y + y * r * 0.6),
                    egui::pos2(c.x + x * r * 0.9, c.y + y * r * 0.9),
                ],
                Stroke::new(1.3_f32, color),
            );
        }
    } else {
        // 当前是浅色 → 显示月亮（点了会变深色）。
        p.circle_stroke(c, rect.width() * 0.36, s);
        p.circle_filled(
            c + Vec2::new(rect.width() * 0.16, -rect.width() * 0.14),
            rect.width() * 0.34,
            theme::surface(),
        );
    }
}

fn theme_rail_button(ui: &mut egui::Ui, dark: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(56.0, 34.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect.shrink2(Vec2::new(2.0, 2.0)),
            Rounding::same(11.0),
            theme::accent_soft(),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    paint_theme_icon(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
        dark,
        if resp.hovered() {
            theme::text()
        } else {
            theme::subtext()
        },
    );
    resp.clicked()
}

/// A single bottom-nav item: stacked section icon + label with a soft selected pill.
fn bottom_nav_section_button(
    ui: &mut egui::Ui,
    section: Section,
    selected: bool,
    width: f32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click());
    let hovered = resp.hovered();
    if selected {
        ui.painter().rect_filled(
            rect.shrink2(egui::vec2(6.0, 4.0)),
            Rounding::same(12.0),
            theme::accent_soft(),
        );
    } else if hovered {
        ui.painter().rect_filled(
            rect.shrink2(egui::vec2(6.0, 4.0)),
            Rounding::same(12.0),
            theme::extreme(),
        );
    }
    let color = if selected {
        theme::accent()
    } else {
        theme::subtext()
    };
    let center = rect.center();
    paint_section_icon(
        ui.painter(),
        egui::Rect::from_center_size(egui::pos2(center.x, center.y - 11.0), Vec2::splat(17.0)),
        section,
        color,
    );
    ui.painter().text(
        egui::pos2(center.x, center.y + 12.0),
        egui::Align2::CENTER_CENTER,
        section.label(),
        egui::FontId::proportional(11.0),
        color,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// A single bottom-nav item for a concrete page (kept for global tools).
#[allow(dead_code)]
fn bottom_nav_button(ui: &mut egui::Ui, tab: Tab, label: &str, selected: bool, width: f32) -> bool {
    // 函数 bottom_nav_button
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click()); // 调用 let
    let hovered = resp.hovered(); // 变量 hovered
    if selected {
        // 条件分支
        ui.painter() // 语句
            .rect_filled(
                rect.shrink2(egui::vec2(6.0, 4.0)),
                Rounding::same(12.0),
                theme::accent_soft(),
            ); // 语句
    } else if hovered {
        // 条件分支
        ui.painter() // 语句
            .rect_filled(
                rect.shrink2(egui::vec2(6.0, 4.0)),
                Rounding::same(12.0),
                theme::extreme(),
            ); // 语句
    } // 块结束
    let color = if selected {
        theme::accent()
    } else {
        theme::subtext()
    }; // 变量 color
    let center = rect.center(); // 变量 center
    paint_tab_icon(
        ui.painter(),
        egui::Rect::from_center_size(egui::pos2(center.x, center.y - 11.0), Vec2::splat(17.0)),
        tab,
        color,
    );
    ui.painter().text(
        // 语句
        egui::pos2(center.x, center.y + 12.0), // 字段 egui
        egui::Align2::CENTER_CENTER,           // 字段 egui
        label,                                 // 语句
        egui::FontId::proportional(11.0),      // 字段 egui
        color,                                 // 语句
    ); // 块结束
    if hovered {
        // 条件分支
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 语句
    } // 块结束
    resp.clicked() // 语句
} // 块结束

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    // 函数 primary_button
    ui.add(
        // 语句
        egui::Button::new(
            RichText::new(text)
                .size(12.5)
                .color(Color32::WHITE)
                .strong(),
        ) // 调用 new
        .fill(theme::accent()) // 语句
        .rounding(Rounding::same(9.0)) // 语句
        .min_size(Vec2::new(0.0, 30.0)), // 语句
    ) // 块结束
} // 块结束

fn ghost_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    // 函数 ghost_button
    ui.add(
        // 语句
        egui::Button::new(RichText::new(text).size(12.5).color(theme::text())) // 调用 new
            .fill(theme::extreme()) // 语句
            .rounding(Rounding::same(9.0)) // 语句
            .min_size(Vec2::new(0.0, 30.0)), // 语句
    ) // 块结束
} // 块结束

/// A small pill-style segmented option (e.g. 浅色 / 深色), themed to the palette.
fn segment(ui: &mut egui::Ui, selected: bool, text: &str) -> bool {
    // 函数 segment
    let galley = ui // 变量 galley
        .painter() // 语句
        .layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(12.5),
            theme::text(),
        ); // 语句
    let textw = (galley.size().x + 26.0).max(40.0); // 变量 textw
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(textw, 28.0), egui::Sense::click()); // 调用 let
    let fill = if selected {
        // 变量 fill
        theme::accent_soft() // 调用 accent_soft
    } else if resp.hovered() {
        // 条件分支
        theme::extreme() // 调用 extreme
    } else {
        // 语句
        Color32::TRANSPARENT // 语句
    }; // 块结束
    if fill != Color32::TRANSPARENT {
        // 条件分支
        ui.painter().rect_filled(rect, Rounding::same(9.0), fill); // 语句
    } // 块结束
    let color = if selected {
        theme::accent()
    } else {
        theme::subtext()
    }; // 变量 color
    ui.painter().text(
        // 语句
        rect.center(),                    // 语句
        egui::Align2::CENTER_CENTER,      // 字段 egui
        text,                             // 语句
        egui::FontId::proportional(12.5), // 字段 egui
        color,                            // 语句
    ); // 块结束
    if resp.hovered() {
        // 条件分支
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 语句
    } // 块结束
    resp.clicked() // 语句
} // 块结束

/// 卡片角落的收藏星标：已收藏为实心 ★（强调色），未收藏为空心 ☆。
fn star_button(ui: &mut egui::Ui, fav: bool) -> bool {
    // 函数 star_button
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 20.0), egui::Sense::click()); // 调用 let
    let color = if fav {
        // 变量 color
        theme::accent() // 调用 accent
    } else if resp.hovered() {
        // 条件分支
        theme::text() // 调用 text
    } else {
        // 语句
        theme::subtext() // 调用 subtext
    }; // 块结束
    ui.painter().text(
        // 语句
        rect.center(),                    // 语句
        egui::Align2::CENTER_CENTER,      // 字段 egui
        if fav { "★" } else { "☆" },      // 语句
        egui::FontId::proportional(15.0), // 字段 egui
        color,                            // 语句
    ); // 块结束
    if resp.hovered() {
        // 条件分支
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 语句
    } // 块结束
    resp.on_hover_text(if fav { "取消收藏" } else { "收藏" })
        .clicked() // 语句
} // 块结束

fn collect_images(
    // 函数 collect_images
    dir: &Path,                // 字段 dir
    recursive: bool,           // 字段 recursive
    out: &mut Vec<PathBuf>,    // 字段 out
    denied: &mut Vec<PathBuf>, // 字段 denied
) {
    collect_images_inner(dir, recursive, out, denied, 0);
}

fn collect_images_inner(
    dir: &Path,
    recursive: bool,
    out: &mut Vec<PathBuf>,
    denied: &mut Vec<PathBuf>,
    depth: usize,
) {
    if out.len() >= MAX_LIBRARY_IMAGES || depth > MAX_SCAN_DEPTH {
        return;
    }
    // 语句
    let rd = match std::fs::read_dir(dir) {
        // 变量 rd
        Ok(r) => r, // 匹配分支
        Err(e) => {
            // 匹配分支
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                // 条件分支
                denied.push(dir.to_path_buf()); // 语句
            } // 块结束
            return; // 返回
        } // 块结束
    }; // 块结束
    for e in rd.flatten() {
        if out.len() >= MAX_LIBRARY_IMAGES {
            return;
        }
        // 循环
        let p = e.path(); // 变量 p
        let Ok(ft) = e.file_type() else {
            continue;
        };
        // 不跟随符号链接 / 目录联接，防止循环目录把扫描卡死。
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            // 条件分支
            if recursive {
                // 条件分支
                collect_images_inner(&p, recursive, out, denied, depth + 1);
            } // 块结束
        } else if ft.is_file() && is_media(&p) {
            // 条件分支
            out.push(p); // 语句
        } // 块结束
    } // 块结束
} // 块结束

/// 图片或视频（动态壁纸）。视频扩展名见 [`crate::application::service::wallpaper::thumbs::is_video_file`]。
fn is_media(p: &Path) -> bool {
    // 函数 is_media
    if crate::application::service::wallpaper::thumbs::is_video_file(p) {
        // 条件分支
        return true; // 返回
    } // 块结束
    match p
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
    {
        // 分支匹配
        Some(ext) => matches!(
            // 匹配分支
            ext.as_str(),                                                     // 语句
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "tif" | "tiff"  // 语句
        ), // 语句
        None => false, // 匹配分支
    } // 块结束
} // 块结束

fn fmt_duration(secs: u64) -> String {
    // 函数 fmt_duration
    if secs >= 86400 {
        // 条件分支
        format!("{}天{}时", secs / 86400, (secs % 86400) / 3600) // 语句
    } else if secs >= 3600 {
        // 条件分支
        format!("{}时{}分", secs / 3600, (secs % 3600) / 60) // 语句
    } else if secs >= 60 {
        // 条件分支
        format!("{}分{}秒", secs / 60, secs % 60) // 语句
    } else {
        // 语句
        format!("{}秒", secs) // 语句
    } // 块结束
} // 块结束

fn ellipsis(s: &str, max: usize) -> String {
    // 函数 ellipsis
    let cs: Vec<char> = s.chars().collect(); // 变量 cs
    if cs.len() <= max {
        // 条件分支
        s.to_string() // 语句
    } else {
        // 语句
        let mut t: String = cs[..max].iter().collect(); // 变量 t
        t.push('…'); // 语句
        t // 语句
    } // 块结束
} // 块结束

fn open_path(path: &Path) {
    // 函数 open_path
    #[cfg(windows)] // 语句
    {
        // 语句
        let _ = std::process::Command::new("explorer").arg(path).spawn(); // 变量 _
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    {
        // 语句
        let _ = std::process::Command::new("open").arg(path).spawn(); // 变量 _
    } // 块结束
    #[cfg(all(unix, not(target_os = "macos")))] // 语句
    {
        // 语句
        let _ = std::process::Command::new("xdg-open").arg(path).spawn(); // 变量 _
    } // 块结束
} // 块结束

/// Open a URL in the system default browser.
fn open_url(url: &str) {
    let _ = crate::infrastructure::util::url_open::open(url);
} // 块结束

/// Decide whether a window-close should be swallowed into the tray.
/// `can_restore` means there is some way to bring the window back (system tray
/// or global hotkey); if not, and the user explicitly quit, we fall through to a
/// real exit so the app can never get stuck un-closable and unrecoverable.
fn should_background_on_close(
    // 函数 should_background_on_close
    close_requested: bool,     // 字段 close_requested
    close_to_background: bool, // 字段 close_to_background
    can_restore: bool,         // 字段 can_restore
    force_quit: bool,          // 字段 force_quit
) -> bool {
    // 语句
    close_requested && close_to_background && can_restore && !force_quit // 语句
} // 块结束

/// Return the oldest keys that must be dropped so `order` fits within `cap`.
fn evict_plan(order: &[PathBuf], cap: usize) -> Vec<PathBuf> {
    // 函数 evict_plan
    if order.len() <= cap {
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
fn is_generated_poster(path: &Path) -> bool {
    // 函数 is_generated_poster
    path.parent()
        .and_then(|dir| dir.file_name())
        .and_then(|name| name.to_str())
        .map(|name| {
            // 语句
            name.eq_ignore_ascii_case("live_posters") || name.eq_ignore_ascii_case("lock_posters")
        })
        .unwrap_or(false)
} // 块结束

/// 网格列数：紧凑布局固定 2–3 列，桌面布局按可用宽度自适应（宽屏笔记本一屏放更多张）。
fn grid_cols(avail: f32, compact: bool) -> usize {
    if compact {
        if avail < 470.0 {
            2
        } else {
            3
        }
    } else {
        let item_w = CELL_W + CARD_PAD * 2.0;
        (((avail + GAP) / (item_w + GAP)).floor() as usize).max(1)
    }
}

fn media_dirs_mut(
    cfg: &mut crate::infrastructure::config::MediaCfg,
    kind: crate::application::service::media::Kind,
) -> &mut Vec<PathBuf> {
    match kind {
        crate::application::service::media::Kind::Audio => &mut cfg.music_dirs,
        crate::application::service::media::Kind::Video => &mut cfg.video_dirs,
    }
}

/// 网格单元宽度：紧凑布局把可用宽度按列数均分，桌面布局用固定宽度。
fn grid_cell_w(avail: f32, compact: bool) -> f32 {
    if compact {
        let n = grid_cols(avail, compact) as f32;
        ((avail - GAP * (n - 1.0)) / n - CARD_PAD * 2.0).max(120.0)
    } else {
        CELL_W
    }
}

/// 预览大图区高度：按窗口高度自适应。矮屏笔记本给更矮的预览，避免把下方列表挤出
/// 可视区（这样在大图预览打开时列表依然能正常上下滑动查看）。
fn preview_img_height(ctx: &egui::Context, frac: f32) -> f32 {
    let vh = ctx.screen_rect().height();
    (vh * frac).clamp(150.0, 420.0)
}

/// 常驻可见的垂直滚动区：滚动条始终显示（内容不足一屏也保留轨道），
/// 并占满可用高度。这样右侧「可上下滑动」一目了然，点击预览 / 操作后也不会消失。
fn vscroll() -> egui::ScrollArea {
    let area = egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysVisible);
    // 截图回归时可固定滚动位置，便于检查首屏以下的卡片 / 列表内容。
    if let Some(offset) = std::env::var("WP_SHOT_SCROLL_Y")
        .ok()
        .and_then(|value| value.trim().parse::<f32>().ok())
    {
        return area.vertical_scroll_offset(offset);
    }
    area
}

/// 「窄桌面」布局判定：窗口宽度介于紧凑阈值与笔记本阈值之间（1366×768 / 1280×720
/// 等小尺寸笔记本，或高 DPI 缩放后的较小逻辑宽度）。用于收紧侧栏与页面留白。
fn is_narrow(ctx: &egui::Context) -> bool {
    let w = ctx.screen_rect().width();
    w >= COMPACT_BREAK && w < NARROW_BREAK
}

/// 音乐库播放器空闲清理条件：解析播放地址、启动 mpv 或等待错误提示期间
/// 都不能清空状态，否则点击歌曲后会一直停在「正在获取免费播放地址」。
fn library_player_may_reset(
    running: bool,
    starting: bool,
    pending_start: bool,
    resolving_song: bool,
    has_error: bool,
) -> bool {
    !running && !starting && !pending_start && !resolving_song && !has_error
}

/// 轻量随机索引：随机轮播只需要避免连续重复，不需要密码学随机数，
/// 因此用时间种子做一次整数混洗，省掉通用随机数库及其传递依赖。
fn random_index(len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let mut x = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x as usize) % len
}

#[cfg(test)] // 语句
mod tests {
    // 模块 tests
    use super::{
        evict_plan, is_generated_poster, library_player_may_reset, should_background_on_close,
    }; // 引入依赖
    use std::path::{Path, PathBuf}; // 引入依赖

    #[test] // 语句
    fn close_logic_matrix() {
        // 函数 close_logic_matrix
        // Normal close with everything enabled -> background.
        assert!(should_background_on_close(true, true, true, false)); // 语句
                                                                      // Explicit quit always exits.
        assert!(!should_background_on_close(true, true, true, true)); // 语句
                                                                      // No way to restore the window -> must exit.
        assert!(!should_background_on_close(true, true, false, false)); // 语句
                                                                        // Setting off -> exit.
        assert!(!should_background_on_close(true, false, true, false)); // 语句
                                                                        // No close request -> nothing to do.
        assert!(!should_background_on_close(false, true, true, false)); // 语句
    } // 块结束

    #[test] // 语句
    fn eviction_is_bounded_and_oldest_first() {
        // 函数 eviction_is_bounded_and_oldest_first
        let order: Vec<PathBuf> = (0..10).map(|i| PathBuf::from(format!("{i}.png"))).collect(); // 变量 order
                                                                                                // Under cap -> nothing evicted.
        assert!(evict_plan(&order, 10).is_empty()); // 语句
        assert!(evict_plan(&order, 20).is_empty()); // 语句
                                                    // Over cap -> drop the oldest (len - cap) entries.
        let plan = evict_plan(&order, 7); // 变量 plan
        assert_eq!(plan.len(), 3); // 语句
        assert_eq!(plan[0], PathBuf::from("0.png")); // 语句
        assert_eq!(plan[2], PathBuf::from("2.png")); // 语句
    } // 块结束

    #[test] // 语句
    fn posters_of_live_wallpapers_are_detected() {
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

    #[test]
    fn library_player_is_not_reset_while_resolving_or_showing_error() {
        assert!(!library_player_may_reset(false, false, false, true, false));
        assert!(!library_player_may_reset(false, false, false, false, true));
        assert!(!library_player_may_reset(true, false, false, false, false));
        assert!(!library_player_may_reset(false, true, false, false, false));
        assert!(library_player_may_reset(false, false, false, false, false));
    }
} // 块结束
