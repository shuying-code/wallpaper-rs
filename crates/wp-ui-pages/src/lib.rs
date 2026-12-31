//! 页面层：把「数据」画成 UI，并返回需要 `App` 代劳的动作。
//!
//! 页面只读快照、只改配置，不碰硬件、不起线程——这样即使用 `--shots`
//! 截图模式在没有 Aura 服务的机器上跑，也只会显示说明卡而不会阻塞。

#[cfg(feature = "peripherals")]
pub mod hardware;
#[cfg(feature = "live")]
pub mod live;
#[cfg(feature = "peripherals")]
pub mod media;
#[cfg(feature = "sense")]
pub mod sense;

use wp_domain::contracts::hardware::keyboard::KeyboardSnapshot;
use wp_domain::contracts::hardware::mouse::MouseSnapshot;
use wp_domain::contracts::hardware::{
    AuraDevice, AuraHealth, AuraSnapshot, FanSnapshot, LightMode,
};
use wp_domain::contracts::sense::SenseStatus;
use wp_domain::domain::sense::model::FaceModelKind;
use wp_domain::config::KeyBindingCfg;

/// 页面请求 `App` 执行的动作。
#[derive(Clone, Debug, PartialEq)]
pub enum PageAction {
    /// 切换主题（立即重绘）。
    SetDark(bool),
    /// 立即落盘。
    Save,
    /// 异步下发灯效（约 10 秒，不能阻塞 UI）。
    ApplyAura,
    /// 后台重新采样硬件。
    RefreshHardware,
    /// 下发键盘灯效（后台线程，约 1 秒）。
    ApplyKeyboardLighting,
    /// 下发键盘性能 / 按键功能字段。
    ApplyKeyboardPerformance,
    /// 下发 YOGO75 PRO 点阵屏灯效。
    ApplyKeyboardDotLight,
    /// 下发本地宏列表到键盘固件。
    ApplyKeyboardMacros,
    /// 写入一个键位（基础层 / Fn 层）。
    ApplyKeyboardKeymap {
        layer: u8,
        index: u16,
        binding: KeyBindingCfg,
    },
    /// 键盘恢复出厂设置（ATK HUB v3 同款 0x31 复位）。
    ResetKeyboardFactory,
    /// 下发鼠标 DPI 档位与档位颜色。
    ApplyMouseDpi,
    /// 下发鼠标灯效。
    ApplyMouseLighting,
    /// 下发鼠标回报率与 X/Y 灵敏度。
    ApplyMousePerformance,
    /// 下发鼠标按键矩阵（前 7 项可编辑，后 9 项原样保留）。
    ApplyMouseMatrix,
    /// 切换鼠标设备配置（1..6）。
    ApplyMouseProfile(u8),
    /// 鼠标恢复出厂设置（官方驱动同款：写回出厂配置）。
    ResetMouseFactory,
    /// 下发 Windows 指针速度 / 双击速度 / 滚轮行数。
    ApplyMouseOs,
    /// 立即锁屏。
    LockNow,
    /// 「我还在」：重置离开计时。
    StillHere,
    /// 唤醒屏幕（务实路线的自动解锁）。
    WakeScreen,
    /// 打开授权人脸管理卡片。
    ManageFaces,
    /// 开始录入一位本地授权人脸。
    StartFaceEnroll(String),
    CancelFaceEnroll,
    /// 删除某位用户的全部双模型档案。
    DeleteFace(String),
    /// 打开 Windows 锁屏设置页。
    OpenLockSettings,
    /// 打开系统摄像头隐私授权页（Windows / macOS）。
    RequestCameraPermission,
    /// 手动下载指定人脸模型。
    DownloadFaceModel(FaceModelKind),
    /// 导入官方离线模型包中的 .onnx 文件。
    ImportFaceModel(FaceModelKind),
    /// 下载人脸识别所需的全部缺失模型与 GPU 运行库。
    DownloadSenseDependencies,
    /// 智能感知总开关：打开 / 关闭整个智能感知及其后台任务。
    SetSenseEnabled(bool),
    /// 选择阈值调节主模型；两套模型始终同时参与识别，无需重新录入。
    SetFaceModel(FaceModelKind),
    /// 通过 UAC 以管理员权限重启应用，用于受限硬件通道。
    RestartElevated,
    /// 立即检测一次 `ADU.exe` 句柄状态。
    AduGuardCheckNow,
    /// 立即强制结束指定 PID（或全部）的 `ADU.exe`。
    AduGuardKillNow(Option<u32>),
    /// 清空已强制结束的 `ADU.exe` 历史记录。
    AduGuardClearHistory,
}

/// 感知页需要的全部只读数据。
#[derive(Clone, Default)]
pub struct SenseView {
    pub status: SenseStatus,
    /// 摄像头链路说明。
    pub camera: Option<String>,
    /// 采集后端是否真的在出帧；只有它为 `true` 才能展示识别指标。
    pub camera_live: bool,
    /// 摄像头链路的真实状态说明（加载中 / 启动失败 / 出帧中）。
    pub camera_status: String,
    /// 采集失败的原因（来自摄像头启动错误），成功时为 `None`。
    pub camera_error: Option<String>,
    /// 最近事件（倒序）。
    pub events: Vec<(String, String)>,
    /// 今日统计。
    pub locked_today: u32,
    pub unlock_hints_today: u32,
    pub strangers_today: u32,
    pub away_today: u32,
    /// 本机是否能真正锁屏。
    pub can_lock: bool,
    /// 最新实时画面（真实摄像头帧）。
    pub preview_tex: Option<eframe::egui::TextureHandle>,
    pub preview_size: (u32, u32),
    pub preview_bbox: Option<(f32, f32, f32, f32)>,
    pub face_count: usize,
    /// 最近一次身份巡检命中的已录入人数 / 未授权人数。
    pub known_faces: usize,
    pub unknown_faces: usize,
    pub identity_scanned: bool,
    pub latency_ms: u32,
    pub fps: f32,
    /// 本地特征库（只读快照）。
    pub faces: Vec<FaceCardView>,
    /// 正在录入的人脸进度。
    pub enrolling: Option<EnrollView>,
    /// 本地特征库文件位置（界面只展示，不直接读写）。
    pub face_store_path: std::path::PathBuf,
    /// 距离下一次身份验证还有多久；没有摄像头或模型未就绪时为 `None`。
    pub next_verify_in: Option<std::time::Duration>,
    /// 距离上一次身份验证过去了多久。
    pub last_verify_ago: Option<std::time::Duration>,
    /// 当前解锁轮次里连续失败的定时验证次数。
    pub verify_failures: u32,
    /// 当前人脸模型是否已就绪。
    pub model_ready: bool,
    /// 当前人脸推理后端（DirectML GPU / CPU）。
    pub compute_backend: String,
    /// 是否正在下载模型。
    pub model_downloading: bool,
    pub model_downloaded: u64,
    pub model_total: u64,
    pub model_error: Option<String>,
    /// 当前选择的阈值调节主模型及其展示信息。
    pub model_kind: FaceModelKind,
    pub model_size_mb: f64,
    /// 128 / 512 两套模型的就绪、下载与重试状态。
    pub model_statuses: Vec<FaceModelStatusView>,
    /// ONNX Runtime + DirectML（Windows GPU 可选依赖）状态。
    pub runtime_ready: bool,
    pub runtime_downloading: bool,
    pub runtime_error: Option<String>,
    pub runtime_retry_in: Option<std::time::Duration>,
    pub dependency_retry_secs: u64,
}

#[derive(Clone, Debug, Default)]
pub struct FaceCardView {
    pub name: String,
    pub samples: usize,
    pub thumbnail: Option<std::path::PathBuf>,
    /// 该用户已录入的模型（通常两套都有）。
    pub models: Vec<FaceModelKind>,
    pub current: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FaceModelStatusView {
    pub kind: FaceModelKind,
    pub ready: bool,
    pub downloading: bool,
    pub downloaded: u64,
    pub total: u64,
    pub error: Option<String>,
    pub retry_in: Option<std::time::Duration>,
}

#[derive(Clone, Debug, Default)]
pub struct EnrollView {
    pub name: String,
    pub samples: usize,
    pub needed: usize,
    pub pose: wp_domain::contracts::sense::FacePose,
    pub hint: String,
}

/// 硬件页需要的只读数据。
#[derive(Clone, Debug, Default)]
pub struct HardwareView {
    pub aura: AuraSnapshot,
    pub fans: FanSnapshot,
    pub keyboard: KeyboardSnapshot,
    pub mouse: MouseSnapshot,
    pub system: wp_domain::contracts::hardware::SystemSnapshot,
    pub adu_guard: wp_domain::contracts::hardware::AduGuardSnapshot,
    /// 当前进程是否已获得管理员权限（非 Windows 恒为 true）。
    pub elevated: bool,
}

impl HardwareView {
    pub fn aura_ready(&self) -> bool {
        self.aura
            .health
            .as_ref()
            .map(AuraHealth::ok)
            .unwrap_or(false)
    }
    pub fn aura_note(&self) -> Option<String> {
        self.aura.health.as_ref().map(|h| h.summary())
    }
    pub fn devices(&self) -> &[AuraDevice] {
        &self.aura.devices
    }
    pub fn modes(&self) -> &[LightMode] {
        &self.aura.modes
    }
    pub fn keyboard_ready(&self) -> bool {
        self.keyboard.health_ok()
    }
    pub fn keyboard_note(&self) -> Option<String> {
        self.keyboard.health.as_ref().map(|h| h.summary())
    }
    pub fn mouse_ready(&self) -> bool {
        self.mouse.health_ok()
    }
    pub fn mouse_note(&self) -> Option<String> {
        self.mouse.health.as_ref().map(|h| h.summary())
    }
}

/// 统一的页面留白（内容区左右）。
pub fn gutter(narrow: bool) -> f32 {
    if narrow {
        12.0
    } else {
        18.0
    }
}
