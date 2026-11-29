//! 页面层：把「数据」画成 UI，并返回需要 `App` 代劳的动作。
//!
//! 页面只读快照、只改配置，不碰硬件、不起线程——这样即使用 `--shots`
//! 截图模式在没有 Aura 服务的机器上跑，也只会显示说明卡而不会阻塞。

pub mod hardware;
pub mod live;
pub mod media;
pub mod sense;

use crate::armoury::{AuraDevice, AuraHealth, AuraSnapshot, FanSnapshot, LightMode};
use crate::sense::SenseStatus;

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
    /// 删除一位本地授权人脸。
    DeleteFace(String),
    /// 打开 Windows 锁屏设置页。
    OpenLockSettings,
    /// 打开系统摄像头隐私授权页（Windows / macOS）。
    RequestCameraPermission,
    /// 下载 SFace 人脸识别模型。
    DownloadFaceModel,
    /// 导入官方离线模型包中的 .onnx 文件。
    ImportFaceModel,
    /// 通过 UAC 以管理员权限重启应用，用于受限硬件通道。
    RestartElevated,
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
    /// SFace 模型是否已就绪。
    pub model_ready: bool,
    /// 是否正在下载模型。
    pub model_downloading: bool,
    pub model_downloaded: u64,
    pub model_total: u64,
    pub model_error: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct FaceCardView {
    pub name: String,
    pub samples: usize,
    pub thumbnail: Option<std::path::PathBuf>,
}

#[derive(Clone, Debug, Default)]
pub struct EnrollView {
    pub name: String,
    pub samples: usize,
    pub needed: usize,
}

/// 硬件页需要的只读数据。
#[derive(Clone, Debug, Default)]
pub struct HardwareView {
    pub aura: AuraSnapshot,
    pub fans: FanSnapshot,
    pub system: crate::armoury::SystemSnapshot,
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
}

/// 统一的页面留白（内容区左右）。
pub fn gutter(narrow: bool) -> f32 {
    if narrow {
        12.0
    } else {
        18.0
    }
}
