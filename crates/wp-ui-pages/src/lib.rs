//! 页面层：把「数据」画成 UI，并返回需要 `App` 代劳的动作。
//!
//! 页面只读快照、只改配置，不碰硬件、不起线程——这样即使用 `--shots`
//! 截图模式在没有 Aura 服务的机器上跑，也只会显示说明卡而不会阻塞。

#[cfg(feature = "peripherals")] // 条件编译属性
pub mod hardware; // 声明子模块 hardware
#[cfg(feature = "live")] // 条件编译属性
pub mod live; // 声明子模块 live
#[cfg(feature = "remote")] // 条件编译属性
pub mod remote; // 声明子模块 remote
#[cfg(feature = "remote")] // 条件编译属性
mod remote_input; // 声明子模块 remote_input
#[cfg(feature = "peripherals")] // 条件编译属性
pub mod media; // 声明子模块 media
#[cfg(feature = "sense")] // 条件编译属性
pub mod sense; // 声明子模块 sense

use wp_domain::contracts::hardware::keyboard::KeyboardSnapshot; // 引入模块 wp_domain::contracts::hardware::keybo...
use wp_domain::contracts::hardware::mouse::MouseSnapshot; // 引入模块 wp_domain::contracts::hardware::mouse...
use wp_domain::contracts::hardware::{ // 引入模块 wp_domain::contracts::hardware::
    AuraDevice, AuraHealth, AuraSnapshot, FanSnapshot, LightMode, // 构造或分支 AuraDevice
}; // 结束代码块
use wp_domain::contracts::sense::SenseStatus; // 引入模块 wp_domain::contracts::sense::SenseStatus
use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...
use wp_domain::config::KeyBindingCfg; // 引入模块 wp_domain::config::KeyBindingCfg

/// 页面请求 `App` 执行的动作。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub enum PageAction { // 定义枚举 PageAction
    /// 切换主题（立即重绘）。
    SetDark(bool), // 调用 SetDark
    /// 立即落盘。
    Save, // 构造或分支 Save
    /// 异步下发灯效（约 10 秒，不能阻塞 UI）。
    ApplyAura, // 构造或分支 ApplyAura
    /// 后台重新采样硬件。
    RefreshHardware, // 构造或分支 RefreshHardware
    /// 下发键盘灯效（后台线程，约 1 秒）。
    ApplyKeyboardLighting, // 构造或分支 ApplyKeyboardLighting
    /// 下发键盘性能 / 按键功能字段。
    ApplyKeyboardPerformance, // 构造或分支 ApplyKeyboardPerformance
    /// 下发 YOGO75 PRO 点阵屏灯效。
    ApplyKeyboardDotLight, // 构造或分支 ApplyKeyboardDotLight
    /// 下发本地宏列表到键盘固件。
    ApplyKeyboardMacros, // 构造或分支 ApplyKeyboardMacros
    /// 写入一个键位（基础层 / Fn 层）。
    ApplyKeyboardKeymap { // 构造或分支 ApplyKeyboardKeymap
        layer: u8, // 字段/参数 layer
        index: u16, // 字段/参数 index
        binding: KeyBindingCfg, // 字段/参数 binding
    }, // 结束代码块
    /// 键盘恢复出厂设置（ATK HUB v3 同款 0x31 复位）。
    ResetKeyboardFactory, // 构造或分支 ResetKeyboardFactory
    /// 下发鼠标 DPI 档位与档位颜色。
    ApplyMouseDpi, // 构造或分支 ApplyMouseDpi
    /// 下发鼠标灯效。
    ApplyMouseLighting, // 构造或分支 ApplyMouseLighting
    /// 下发鼠标回报率与 X/Y 灵敏度。
    ApplyMousePerformance, // 构造或分支 ApplyMousePerformance
    /// 下发鼠标按键矩阵（前 7 项可编辑，后 9 项原样保留）。
    ApplyMouseMatrix, // 构造或分支 ApplyMouseMatrix
    /// 切换鼠标设备配置（1..6）。
    ApplyMouseProfile(u8), // 调用 ApplyMouseProfile
    /// 鼠标恢复出厂设置（官方驱动同款：写回出厂配置）。
    ResetMouseFactory, // 构造或分支 ResetMouseFactory
    /// 下发 Windows 指针速度 / 双击速度 / 滚轮行数。
    ApplyMouseOs, // 构造或分支 ApplyMouseOs
    /// 立即锁屏。
    LockNow, // 构造或分支 LockNow
    /// 「我还在」：重置离开计时。
    StillHere, // 构造或分支 StillHere
    /// 唤醒屏幕（务实路线的自动解锁）。
    WakeScreen, // 构造或分支 WakeScreen
    /// 打开授权人脸管理卡片。
    ManageFaces, // 构造或分支 ManageFaces
    /// 开始录入一位本地授权人脸。
    StartFaceEnroll(String), // 调用 StartFaceEnroll
    CancelFaceEnroll, // 构造或分支 CancelFaceEnroll
    /// 删除某位用户的全部双模型档案。
    DeleteFace(String), // 调用 DeleteFace
    /// 打开 Windows 锁屏设置页。
    OpenLockSettings, // 构造或分支 OpenLockSettings
    /// 打开系统摄像头隐私授权页（Windows / macOS）。
    RequestCameraPermission, // 构造或分支 RequestCameraPermission
    /// 手动下载指定人脸模型。
    DownloadFaceModel(FaceModelKind), // 调用 DownloadFaceModel
    /// 导入官方离线模型包中的 .onnx 文件。
    ImportFaceModel(FaceModelKind), // 调用 ImportFaceModel
    /// 下载人脸识别所需的全部缺失模型与 GPU 运行库。
    DownloadSenseDependencies, // 构造或分支 DownloadSenseDependencies
    /// 智能感知总开关：打开 / 关闭整个智能感知及其后台任务。
    SetSenseEnabled(bool), // 调用 SetSenseEnabled
    /// 选择阈值调节主模型；两套模型始终同时参与识别，无需重新录入。
    SetFaceModel(FaceModelKind), // 调用 SetFaceModel
    /// 通过 UAC 以管理员权限重启应用，用于受限硬件通道。
    RestartElevated, // 构造或分支 RestartElevated
    /// 立即检测一次 `ADU.exe` 句柄状态。
    AduGuardCheckNow, // 构造或分支 AduGuardCheckNow
    /// 立即强制结束指定 PID（或全部）的 `ADU.exe`。
    AduGuardKillNow(Option<u32>), // 调用 AduGuardKillNow
    /// 清空已强制结束的 `ADU.exe` 历史记录。
    AduGuardClearHistory, // 构造或分支 AduGuardClearHistory
} // 结束代码块

/// 感知页需要的全部只读数据。
#[derive(Clone, Default)] // 派生常用特征实现
pub struct SenseView { // 定义结构体 SenseView
    pub status: SenseStatus, // 字段/参数 status
    /// 摄像头链路说明。
    pub camera: Option<String>, // 字段/参数 camera
    /// 采集后端是否真的在出帧；只有它为 `true` 才能展示识别指标。
    pub camera_live: bool, // 字段/参数 camera_live
    /// 摄像头链路的真实状态说明（加载中 / 启动失败 / 出帧中）。
    pub camera_status: String, // 字段/参数 camera_status
    /// 采集失败的原因（来自摄像头启动错误），成功时为 `None`。
    pub camera_error: Option<String>, // 字段/参数 camera_error
    /// 最近事件（倒序）。
    pub events: Vec<(String, String)>, // 字段/参数 events
    /// 今日统计。
    pub locked_today: u32, // 字段/参数 locked_today
    pub unlock_hints_today: u32, // 字段/参数 unlock_hints_today
    pub strangers_today: u32, // 字段/参数 strangers_today
    pub away_today: u32, // 字段/参数 away_today
    /// 本机是否能真正锁屏。
    pub can_lock: bool, // 字段/参数 can_lock
    /// 最新实时画面（真实摄像头帧）。
    pub preview_tex: Option<eframe::egui::TextureHandle>, // 字段/参数 preview_tex
    pub preview_size: (u32, u32), // 字段/参数 preview_size
    pub preview_bbox: Option<(f32, f32, f32, f32)>, // 字段/参数 preview_bbox
    pub face_count: usize, // 字段/参数 face_count
    /// 最近一次身份巡检命中的已录入人数 / 未授权人数。
    pub known_faces: usize, // 字段/参数 known_faces
    pub unknown_faces: usize, // 字段/参数 unknown_faces
    pub identity_scanned: bool, // 字段/参数 identity_scanned
    pub latency_ms: u32, // 字段/参数 latency_ms
    pub fps: f32, // 字段/参数 fps
    /// 本地特征库（只读快照）。
    pub faces: Vec<FaceCardView>, // 字段/参数 faces
    /// 正在录入的人脸进度。
    pub enrolling: Option<EnrollView>, // 字段/参数 enrolling
    /// 本地特征库文件位置（界面只展示，不直接读写）。
    pub face_store_path: std::path::PathBuf, // 字段/参数 face_store_path
    /// 距离下一次身份验证还有多久；没有摄像头或模型未就绪时为 `None`。
    pub next_verify_in: Option<std::time::Duration>, // 字段/参数 next_verify_in
    /// 距离上一次身份验证过去了多久。
    pub last_verify_ago: Option<std::time::Duration>, // 字段/参数 last_verify_ago
    /// 当前解锁轮次里连续失败的定时验证次数。
    pub verify_failures: u32, // 字段/参数 verify_failures
    /// 当前人脸模型是否已就绪。
    pub model_ready: bool, // 字段/参数 model_ready
    /// 当前人脸推理后端（DirectML GPU / CPU）。
    pub compute_backend: String, // 字段/参数 compute_backend
    /// 是否正在下载模型。
    pub model_downloading: bool, // 字段/参数 model_downloading
    pub model_downloaded: u64, // 字段/参数 model_downloaded
    pub model_total: u64, // 字段/参数 model_total
    pub model_error: Option<String>, // 字段/参数 model_error
    /// 当前选择的阈值调节主模型及其展示信息。
    pub model_kind: FaceModelKind, // 字段/参数 model_kind
    pub model_size_mb: f64, // 字段/参数 model_size_mb
    /// 128 / 512 两套模型的就绪、下载与重试状态。
    pub model_statuses: Vec<FaceModelStatusView>, // 字段/参数 model_statuses
    /// ONNX Runtime + DirectML（Windows GPU 可选依赖）状态。
    pub runtime_ready: bool, // 字段/参数 runtime_ready
    pub runtime_downloading: bool, // 字段/参数 runtime_downloading
    pub runtime_error: Option<String>, // 字段/参数 runtime_error
    pub runtime_retry_in: Option<std::time::Duration>, // 字段/参数 runtime_retry_in
    pub dependency_retry_secs: u64, // 字段/参数 dependency_retry_secs
} // 结束代码块

#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct FaceCardView { // 定义结构体 FaceCardView
    pub name: String, // 字段/参数 name
    pub samples: usize, // 字段/参数 samples
    pub thumbnail: Option<std::path::PathBuf>, // 字段/参数 thumbnail
    /// 该用户已录入的模型（通常两套都有）。
    pub models: Vec<FaceModelKind>, // 字段/参数 models
    pub current: bool, // 字段/参数 current
} // 结束代码块

#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct FaceModelStatusView { // 定义结构体 FaceModelStatusView
    pub kind: FaceModelKind, // 字段/参数 kind
    pub ready: bool, // 字段/参数 ready
    pub downloading: bool, // 字段/参数 downloading
    pub downloaded: u64, // 字段/参数 downloaded
    pub total: u64, // 字段/参数 total
    pub error: Option<String>, // 字段/参数 error
    pub retry_in: Option<std::time::Duration>, // 字段/参数 retry_in
} // 结束代码块

#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct EnrollView { // 定义结构体 EnrollView
    pub name: String, // 字段/参数 name
    pub samples: usize, // 字段/参数 samples
    pub needed: usize, // 字段/参数 needed
    pub pose: wp_domain::contracts::sense::FacePose, // 字段/参数 pose
    pub hint: String, // 字段/参数 hint
} // 结束代码块

/// 硬件页需要的只读数据。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct HardwareView { // 定义结构体 HardwareView
    pub aura: AuraSnapshot, // 字段/参数 aura
    pub fans: FanSnapshot, // 字段/参数 fans
    pub keyboard: KeyboardSnapshot, // 字段/参数 keyboard
    pub mouse: MouseSnapshot, // 字段/参数 mouse
    pub system: wp_domain::contracts::hardware::SystemSnapshot, // 字段/参数 system
    pub adu_guard: wp_domain::contracts::hardware::AduGuardSnapshot, // 字段/参数 adu_guard
    /// 当前进程是否已获得管理员权限（非 Windows 恒为 true）。
    pub elevated: bool, // 字段/参数 elevated
} // 结束代码块

impl HardwareView { // 实现方法或特征
    pub fn aura_ready(&self) -> bool { // 定义公开函数 aura_ready
        self.aura // 执行语句
            .health // 调用方法 health
            .as_ref() // 调用方法 as_ref
            .map(AuraHealth::ok) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
    } // 结束代码块
    pub fn aura_note(&self) -> Option<String> { // 定义公开函数 aura_note
        self.aura.health.as_ref().map(|h| h.summary()) // 执行语句
    } // 结束代码块
    pub fn devices(&self) -> &[AuraDevice] { // 定义公开函数 devices
        &self.aura.devices // 执行语句
    } // 结束代码块
    pub fn modes(&self) -> &[LightMode] { // 定义公开函数 modes
        &self.aura.modes // 执行语句
    } // 结束代码块
    pub fn keyboard_ready(&self) -> bool { // 定义公开函数 keyboard_ready
        self.keyboard.health_ok() // 执行语句
    } // 结束代码块
    pub fn keyboard_note(&self) -> Option<String> { // 定义公开函数 keyboard_note
        self.keyboard.health.as_ref().map(|h| h.summary()) // 执行语句
    } // 结束代码块
    pub fn mouse_ready(&self) -> bool { // 定义公开函数 mouse_ready
        self.mouse.health_ok() // 执行语句
    } // 结束代码块
    pub fn mouse_note(&self) -> Option<String> { // 定义公开函数 mouse_note
        self.mouse.health.as_ref().map(|h| h.summary()) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 统一的页面留白（内容区左右）。
pub fn gutter(narrow: bool) -> f32 { // 定义公开函数 gutter
    if narrow { // 条件判断
        12.0 // 执行语句
    } else { // 否则分支
        18.0 // 执行语句
    } // 结束代码块
} // 结束代码块
