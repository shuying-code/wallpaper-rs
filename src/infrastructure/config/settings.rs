//! Persistent settings and cross-platform config directory.

use crate::application::service::wallpaper::Fit; // 引入依赖
use crate::domain::sense::model::FaceModelKind;
use serde::{Deserialize, Serialize}; // 引入依赖
use std::collections::BTreeMap;
use std::collections::BTreeSet; // 引入依赖
use std::env; // 引入依赖
use std::path::PathBuf; // 引入依赖

/// 网上壁纸库清晰度筛选（静态 / 动态壁纸共用）。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WebResFilter {
    #[default]
    All,
    Uhd4k,
    P1080,
}

impl WebResFilter {
    pub fn label(self) -> &'static str {
        match self {
            WebResFilter::All => "全部",
            WebResFilter::Uhd4k => "4K",
            WebResFilter::P1080 => "1080P",
        }
    }

    pub fn short(self) -> &'static str {
        self.label()
    }
}

/// 单条网上壁纸的清晰度标记。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ResolutionTag {
    #[default]
    Unknown,
    P1080,
    Qhd2k,
    Uhd4k,
    /// 原生同时提供 1080P 与 4K 两个版本（如必应每日壁纸、MotionBGs 4K 条目）。
    Both1080And4k,
}

impl ResolutionTag {
    pub fn matches(self, filter: WebResFilter) -> bool {
        match filter {
            WebResFilter::All => true,
            WebResFilter::Uhd4k => matches!(self, Self::Uhd4k | Self::Both1080And4k),
            WebResFilter::P1080 => matches!(self, Self::P1080 | Self::Both1080And4k),
        }
    }

    pub fn badge(self, active_filter: WebResFilter) -> Option<&'static str> {
        match self {
            Self::Uhd4k => Some("4K"),
            Self::P1080 => Some("1080P"),
            Self::Qhd2k => Some("2K"),
            Self::Both1080And4k => match active_filter {
                WebResFilter::P1080 => Some("1080P"),
                WebResFilter::Uhd4k => Some("4K"),
                WebResFilter::All => Some("4K·1080P"),
            },
            Self::Unknown => None,
        }
    }

    pub fn from_dimensions(w: u32, h: u32) -> Self {
        if w >= 3200 || h >= 2000 {
            Self::Uhd4k
        } else if w >= 2400 || h >= 1350 {
            Self::Qhd2k
        } else if w >= 1800 || h >= 1000 {
            Self::P1080
        } else {
            Self::Unknown
        }
    }
}

/// 网上壁纸库的一条收藏（可跨站点，持久化保存）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)] // 语句
pub struct FavItem {
    // 结构体 FavItem
    /// 所属站点 key（见 `crate::infrastructure::provider::websrc::SOURCES`）。
    pub key: String, // 字段 key
    /// 站点内稳定的数字 id。
    pub id: u32, // 字段 id
    pub title: String, // 字段 title
    /// 缩略图直链。
    pub thumb: String, // 字段 thumb
    /// 详情页地址。
    pub page: String, // 字段 page
    /// 已知原图（封面 / 4K）直链。
    #[serde(default)] // 语句
    pub full_url: Option<String>, // 字段 full_url
    /// 已知 1080P 静态原图直链。
    #[serde(default)]
    pub full_url_1080: Option<String>,
    /// 已知动态壁纸（mp4 / 1080P）直链。
    #[serde(default)] // 语句
    pub video_url: Option<String>, // 字段 video_url
    /// 已知 4K 动态壁纸（mp4）直链。
    #[serde(default)]
    pub video_url_4k: Option<String>,
    /// 是否为动态壁纸（旧收藏没有该字段时按来源推断）。
    #[serde(default)] // 语句
    pub is_video: bool, // 字段 is_video
    /// 清晰度标记（旧收藏默认 `Unknown`）。
    #[serde(default)]
    pub resolution: ResolutionTag,
} // 块结束

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)] // 语句
pub enum Mode {
    // 枚举 Mode
    Fixed,     // 语句
    Slideshow, // 语句
} // 块结束
impl Default for Mode {
    // 实现
    fn default() -> Self {
        // 函数 default
        Mode::Fixed // 语句
    } // 块结束
} // 块结束

/// 离开时依次执行的动作。顺序即执行顺序（先软动作再硬动作，避免直接黑屏看不到提示）。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LockAction {
    /// 壁纸模糊 / 暂停动态壁纸。
    Blur,
    /// 息屏（显示器休眠）。
    MonitorOff,
    /// 静音。
    Mute,
    /// `LockWorkStation()`。
    #[default]
    Lock,
}

impl LockAction {
    pub fn label(self) -> &'static str {
        match self {
            LockAction::Blur => "虚化壁纸",
            LockAction::MonitorOff => "息屏",
            LockAction::Mute => "静音",
            LockAction::Lock => "锁定屏幕",
        }
    }
}

/// 锁屏方式。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LockMode {
    /// 应用内全屏锁屏：能被人脸识别自动解除，但不是 Windows 安全桌面。
    #[default]
    App,
    /// 调用 `LockWorkStation()`；必须由 Windows 登录界面验证，无法自动解锁。
    System,
}

impl LockMode {
    pub fn label(self) -> &'static str {
        match self {
            LockMode::App => "应用锁屏（可自动解锁）",
            LockMode::System => "系统锁屏（Win+L）",
        }
    }
}

/// 人脸感知配置。默认值与设计稿一致，老配置缺这一节时自动补齐。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SenseCfg {
    /// 总开关：关闭后不启动采集线程，感知页显示说明卡。
    pub enable: bool,
    /// 首选摄像头（`"auto"` = 第一个可用设备）。
    pub camera_id: String,
    /// 离开判定阈值（秒）：连续这么久检测不到人脸才进入倒计时。
    pub away_secs: u32,
    /// 单帧丢失宽限（秒），避免 30fps 下抖动即触发。
    pub grace_secs: u32,
    /// 倒计时结束前的二次宽松确认，防止转头误判。
    pub confirm_second_pass: bool,
    /// 全屏（视频 / 游戏 / 演示）时不判定离开。
    pub exempt_fullscreen: bool,
    /// 键鼠活动续期（秒）：有输入就把离开计时清零。
    pub input_reset_secs: u32,
    /// 离开后按序执行的动作。
    pub lock_actions: Vec<LockAction>,
    /// 锁屏方式。应用锁屏可自动解除；系统锁屏受安全桌面限制，只能唤醒提示。
    #[serde(default)]
    pub lock_mode: LockMode,
    /// 回到座位自动解锁：默认解锁应用级全屏锁；系统锁屏只唤醒屏幕。
    pub auto_unlock: bool,
    /// 身份验证间隔（秒）：解锁状态下每隔这么久完整核对一次主身份；
    /// 期间采集线程仍会约每秒巡检多张人脸用于陌生人锁定。手动解锁后重新计时。
    #[serde(default = "default_verify_interval")]
    pub verify_interval_secs: u32,
    /// 连续多少次定时身份验证未通过后立即锁屏。
    #[serde(default = "default_verify_fail_limit")]
    pub verify_fail_limit: u32,
    /// 人脸之外是否还要求 PIN / 密码。
    pub require_pin: bool,
    /// 画面中没有已录入本人时，检测到未授权人脸会锁定；本人出现仍可解锁。
    pub stranger_lock: bool,
    /// 陌生人脸是否存一帧快照（隐私敏感，默认关）。
    pub stranger_snapshot: bool,
    /// 人脸相似度阈值（余弦相似度，0–1；UI 可调范围 0.30–0.80）。
    pub threshold: f32,
    /// 界面阈值调节的主特征模型。识别始终同时使用 128 / 512。
    #[serde(default)]
    pub face_model: FaceModelKind,
    /// ArcFace 512 维的独立阈值；与 SFace 的分数分布不同，不能共用。
    #[serde(default = "default_threshold_arcface")]
    pub threshold_arcface: f32,
    /// 活体检测：`auto` | `ir` | `motion` | `off`。
    pub liveness: String,
    /// 预览画面是否给人脸打码。
    pub privacy_mask: bool,
    /// 授权人脸姓名镜像。真实特征以 `faces/gallery.json` 为唯一来源，
    /// 启动与增删时从本地人脸库同步。
    pub authorized_faces: Vec<String>,
    /// 人脸配置版本，仅用于一次性迁移旧默认值。
    #[serde(default)]
    pub sense_rev: u32,
}

impl Default for SenseCfg {
    fn default() -> Self {
        Self {
            // 摄像头与人脸推理是持续占用 CPU / GPU 的功能，默认关闭，避免
            // 只想换壁纸的用户无意中常驻摄像头和几百 MB 的模型推理。
            enable: false,
            camera_id: "auto".to_string(),
            away_secs: 30,
            grace_secs: 3,
            confirm_second_pass: true,
            exempt_fullscreen: true,
            input_reset_secs: 180,
            lock_actions: vec![LockAction::Lock],
            lock_mode: LockMode::App,
            auto_unlock: true,
            verify_interval_secs: 180,
            verify_fail_limit: 5,
            require_pin: false,
            stranger_lock: true,
            stranger_snapshot: false,
            threshold: 0.45,
            face_model: FaceModelKind::Sface128,
            threshold_arcface: 0.36,
            liveness: "auto".to_string(),
            privacy_mask: true,
            authorized_faces: Vec::new(),
            sense_rev: 2,
        }
    }
}

fn default_verify_interval() -> u32 {
    180
}

fn default_verify_fail_limit() -> u32 {
    5
}

fn default_threshold_arcface() -> f32 {
    FaceModelKind::ArcFace512.default_threshold()
}

impl SenseCfg {
    /// 当前阈值主模型对应的相似度阈值。
    pub fn face_threshold(&self) -> f32 {
        self.face_threshold_for(self.face_model)
    }

    /// 指定模型对应的相似度阈值。双模型同时识别时两个阈值分别生效。
    pub fn face_threshold_for(&self, kind: FaceModelKind) -> f32 {
        match kind {
            FaceModelKind::Sface128 => self.threshold,
            FaceModelKind::ArcFace512 => self.threshold_arcface,
        }
    }

    /// 写回当前阈值主模型的阈值，不影响另一个模型的设置。
    pub fn set_face_threshold(&mut self, value: f32) {
        self.set_face_threshold_for(self.face_model, value);
    }

    /// 写回指定模型的阈值，不影响另一个模型的设置。
    pub fn set_face_threshold_for(&mut self, kind: FaceModelKind, value: f32) {
        let (min, max) = kind.threshold_range();
        let value = if value.is_finite() {
            value.clamp(min, max)
        } else {
            kind.default_threshold()
        };
        match kind {
            FaceModelKind::Sface128 => self.threshold = value,
            FaceModelKind::ArcFace512 => self.threshold_arcface = value,
        }
    }
}

/// 灯效（Aura）配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LightingCfg {
    /// 效果模式 key（对应 `get_QueryAllDeviceCap` 的 `mode key`）。
    pub mode: u32,
    /// 颜色 `#RRGGBB`。
    pub color: String,
    /// 亮度 0–100。
    pub brightness: u8,
    /// 速度 0–100。
    pub speed: u8,
    /// 写入前是否先解除独占。
    pub exclusive_on_write: bool,
    /// 跟随壁纸取色（里程碑）。
    pub sync_with_wallpaper: bool,
    /// 逐设备灯光开关：key 为稳定设备键（`类型#序号`），缺省视为开启。
    #[serde(default)]
    pub devices: BTreeMap<String, bool>,
}

impl Default for LightingCfg {
    fn default() -> Self {
        Self {
            mode: 1,
            color: "#2F4BFF".to_string(),
            brightness: 82,
            speed: 46,
            exclusive_on_write: true,
            sync_with_wallpaper: false,
            devices: BTreeMap::new(),
        }
    }
}

impl LightingCfg {
    /// 缺省未写入的设备按「开启」处理，旧配置无需迁移。
    pub fn device_enabled(&self, key: &str) -> bool {
        self.devices.get(key).copied().unwrap_or(true)
    }

    pub fn set_device_enabled(&mut self, key: &str, on: bool) {
        if on {
            self.devices.remove(key);
        } else {
            self.devices.insert(key.to_string(), false);
        }
    }

    /// 至少有一台设备处于熄灭状态。
    pub fn any_device_off(&self) -> bool {
        self.devices.values().any(|on| !on)
    }
}

/// 风扇曲线上的一个点（温度 °C, 占空比 %）。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct CurvePoint {
    pub temp: u8,
    pub duty: u8,
}

/// Fan Xpert 配置。首版只读：读标定表 + 曲线，编辑只改本地配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FansCfg {
    /// 预设名：`silent` | `standard` | `turbo` | `custom`。
    pub preset: String,
    /// 曲线拐点温度滞回（°C）。
    pub hysteresis_c: u8,
    /// 是否接管控制（需要管理员，默认关）。
    pub takeover: bool,
    /// 自定义曲线（温度升序）。
    pub curve: Vec<CurvePoint>,
}

impl Default for FansCfg {
    fn default() -> Self {
        Self {
            preset: "standard".to_string(),
            hysteresis_c: 3,
            takeover: false,
            curve: vec![
                CurvePoint { temp: 20, duty: 22 },
                CurvePoint { temp: 40, duty: 30 },
                CurvePoint { temp: 52, duty: 44 },
                CurvePoint { temp: 64, duty: 62 },
                CurvePoint { temp: 74, duty: 82 },
                CurvePoint { temp: 84, duty: 95 },
                CurvePoint {
                    temp: 95,
                    duty: 100,
                },
            ],
        }
    }
}

/// 键盘改键的目标定义（Evision V2 三元组 + 展示名）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct KeyBindingCfg {
    /// 键值类别：0x10 键盘 HID、0x30 多媒体、0x50 特殊键。
    pub class: u8,
    /// 修饰键位或子类型。
    #[serde(default)]
    pub code: u8,
    /// HID Usage / 多媒体 Usage 低字节。
    #[serde(default)]
    pub code1: u8,
    /// 界面展示名（只用于显示，不影响写入）。
    #[serde(default)]
    pub label: String,
}

impl KeyBindingCfg {
    pub fn new(class: u8, code: u8, code1: u8, label: impl Into<String>) -> Self {
        Self {
            class,
            code,
            code1,
            label: label.into(),
        }
    }

    pub fn none() -> Self {
        Self {
            class: 0,
            code: 0,
            code1: 0,
            label: "恢复默认".to_string(),
        }
    }
}

/// 高级键配置：连发（Fire）或组合键（Combination）。
///
/// Evision V2 固件用三元组表达这两类高级键：
/// - 连发：`[0x70, interval_ms, count]`，`count = 255` 表示持续触发；
/// - 组合键：`[0x10, modifiers, key]`，`modifiers` 为 Ctrl/Shift/Alt/Win 位掩码。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct AdvancedKeyCfg {
    /// `fire` 或 `combo`。
    pub kind: String,
    /// 连发间隔（毫秒，1..=254）。
    #[serde(default = "default_fire_interval")]
    pub interval_ms: u8,
    /// 连发次数（1..=254），255 表示持续触发。
    #[serde(default = "default_fire_count")]
    pub count: u8,
    /// 组合键修饰位：1 Ctrl、2 Shift、4 Alt、8 Win。
    #[serde(default)]
    pub modifiers: u8,
    /// 连发目标键 / 组合键基础键。
    #[serde(default)]
    pub target: KeyBindingCfg,
}

/// 本地宏编辑；点击「下发宏到键盘」后按 0x2D 数据包写入固件。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct KeyboardMacroStepCfg {
    pub key: String,
    #[serde(default = "default_macro_delay")]
    pub delay_ms: u16,
    /// 按住时长（毫秒），固件写入时生成按下 / 抬起两条动作。
    #[serde(default = "default_macro_hold")]
    pub hold_ms: u16,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct KeyboardMacroCfg {
    pub name: String,
    #[serde(default)]
    pub steps: Vec<KeyboardMacroStepCfg>,
}

/// 本机键盘配置文件（灯效 + 按键功能 + 改键 + 高级键 + 点阵屏 + 宏）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct KeyboardProfileCfg {
    pub name: String,
    #[serde(default = "default_keyboard_mode")]
    pub lighting_mode: u8,
    #[serde(default = "default_keyboard_brightness")]
    pub brightness: u8,
    #[serde(default = "default_keyboard_speed")]
    pub speed: u8,
    #[serde(default = "default_keyboard_color")]
    pub color: String,
    #[serde(default)]
    pub colorful: bool,
    #[serde(default)]
    pub win_lock: bool,
    #[serde(default)]
    pub wasd_exchange: bool,
    #[serde(default)]
    pub mac_mode: bool,
    #[serde(default)]
    pub six_key: bool,
    #[serde(default)]
    pub low_latency: bool,
    #[serde(default = "default_keyboard_sleep")]
    pub sleep_time: u32,
    #[serde(default)]
    pub remaps: BTreeMap<String, KeyBindingCfg>,
    #[serde(default)]
    pub advanced: BTreeMap<String, AdvancedKeyCfg>,
    #[serde(default)]
    pub macros: Vec<KeyboardMacroCfg>,
    #[serde(default = "default_dot_mode")]
    pub dot_mode: u8,
    #[serde(default = "default_dot_brightness")]
    pub dot_brightness: u8,
    #[serde(default = "default_dot_speed")]
    pub dot_speed: u8,
    #[serde(default)]
    pub dot_color_index: u8,
    #[serde(default = "default_dot_color")]
    pub dot_color: String,
}

/// ATK 键盘配置。所有字段都带 `#[serde(default)]`，旧配置可直接加载。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct KeyboardCfg {
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 上次停留的内部页签（lighting / remap / advanced / dot / performance / macro / profile / test）。
    #[serde(default = "default_keyboard_page")]
    pub page: String,
    #[serde(default = "default_keyboard_mode")]
    pub lighting_mode: u8,
    #[serde(default = "default_keyboard_brightness")]
    pub brightness: u8,
    #[serde(default = "default_keyboard_speed")]
    pub speed: u8,
    #[serde(default = "default_keyboard_color")]
    pub color: String,
    #[serde(default)]
    pub colorful: bool,
    #[serde(default)]
    pub win_lock: bool,
    #[serde(default)]
    pub wasd_exchange: bool,
    #[serde(default)]
    pub mac_mode: bool,
    #[serde(default)]
    pub six_key: bool,
    #[serde(default)]
    pub low_latency: bool,
    /// 睡眠时间（秒，写入固件的 24 位字段）。
    #[serde(default = "default_keyboard_sleep")]
    pub sleep_time: u32,
    /// 改键：key 为 `base:<index>` / `fn:<index>`。
    #[serde(default)]
    pub remaps: BTreeMap<String, KeyBindingCfg>,
    /// 高级键：key 为 `base:<index>`。
    #[serde(default)]
    pub advanced: BTreeMap<String, AdvancedKeyCfg>,
    #[serde(default)]
    pub macros: Vec<KeyboardMacroCfg>,
    /// YOGO75 PRO 点阵屏模式。
    #[serde(default = "default_dot_mode")]
    pub dot_mode: u8,
    #[serde(default = "default_dot_brightness")]
    pub dot_brightness: u8,
    #[serde(default = "default_dot_speed")]
    pub dot_speed: u8,
    #[serde(default)]
    pub dot_color_index: u8,
    #[serde(default = "default_dot_color")]
    pub dot_color: String,
    #[serde(default)]
    pub profiles: Vec<KeyboardProfileCfg>,
    #[serde(default)]
    pub active_profile: String,
}

impl Default for KeyboardCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            page: "lighting".to_string(),
            lighting_mode: 4,
            brightness: 90,
            speed: 3,
            color: "#C8645A".to_string(),
            colorful: false,
            win_lock: false,
            wasd_exchange: false,
            mac_mode: false,
            six_key: false,
            low_latency: false,
            sleep_time: 180,
            remaps: BTreeMap::new(),
            advanced: BTreeMap::new(),
            macros: Vec::new(),
            dot_mode: 0,
            dot_brightness: 75,
            dot_speed: 3,
            dot_color_index: 0,
            dot_color: "#FFFFFF".to_string(),
            profiles: Vec::new(),
            active_profile: String::new(),
        }
    }
}

impl KeyboardCfg {
    pub fn remap_key(layer: u8, index: usize) -> String {
        if layer == 0 {
            format!("base:{index}")
        } else {
            format!("fn:{index}")
        }
    }

    pub fn advanced_key(layer: u8, index: usize) -> String {
        if layer == 0 {
            format!("base:{index}")
        } else {
            format!("fn:{index}")
        }
    }

    /// 用当前设置覆盖一份配置文件。
    pub fn save_profile(&mut self, name: &str) {
        let profile = KeyboardProfileCfg {
            name: name.trim().to_string(),
            lighting_mode: self.lighting_mode,
            brightness: self.brightness,
            speed: self.speed,
            color: self.color.clone(),
            colorful: self.colorful,
            win_lock: self.win_lock,
            wasd_exchange: self.wasd_exchange,
            mac_mode: self.mac_mode,
            six_key: self.six_key,
            low_latency: self.low_latency,
            sleep_time: self.sleep_time,
            remaps: self.remaps.clone(),
            advanced: self.advanced.clone(),
            macros: self.macros.clone(),
            dot_mode: self.dot_mode,
            dot_brightness: self.dot_brightness,
            dot_speed: self.dot_speed,
            dot_color_index: self.dot_color_index,
            dot_color: self.dot_color.clone(),
        };
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name == profile.name) {
            *existing = profile;
        } else {
            self.profiles.push(profile);
        }
        self.active_profile = name.trim().to_string();
    }

    /// 读取一份配置文件到当前设置。
    pub fn load_profile(&mut self, name: &str) -> bool {
        let Some(p) = self.profiles.iter().find(|p| p.name == name).cloned() else {
            return false;
        };
        self.lighting_mode = p.lighting_mode;
        self.brightness = p.brightness;
        self.speed = p.speed;
        self.color = p.color;
        self.colorful = p.colorful;
        self.win_lock = p.win_lock;
        self.wasd_exchange = p.wasd_exchange;
        self.mac_mode = p.mac_mode;
        self.six_key = p.six_key;
        self.low_latency = p.low_latency;
        self.sleep_time = p.sleep_time;
        self.remaps = p.remaps;
        self.advanced = p.advanced;
        self.macros = p.macros;
        self.dot_mode = p.dot_mode;
        self.dot_brightness = p.dot_brightness;
        self.dot_speed = p.dot_speed;
        self.dot_color_index = p.dot_color_index;
        self.dot_color = p.dot_color;
        self.active_profile = p.name;
        true
    }
}

/// 本机鼠标配置快照（官方「配置」菜单的本地副本）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct MouseProfileCfg {
    pub name: String,
    #[serde(default = "default_mouse_dpi")]
    pub dpi: Vec<u16>,
    #[serde(default = "default_mouse_dpi_enabled")]
    pub dpi_enabled: Vec<bool>,
    #[serde(default = "default_mouse_colors")]
    pub colors: Vec<String>,
    #[serde(default = "default_mouse_lighting_mode")]
    pub lighting_mode: u8,
    #[serde(default = "default_mouse_lighting_slider")]
    pub lighting_slider: u8,
    #[serde(default = "default_mouse_report_rate")]
    pub report_rate: u8,
    #[serde(default = "default_mouse_xy")]
    pub xy: [u8; 2],
    #[serde(default = "default_mouse_matrix")]
    pub matrix: Vec<[u8; 4]>,
    #[serde(default = "default_mouse_cursor_speed")]
    pub cursor_speed: u8,
    #[serde(default = "default_mouse_double_click")]
    pub double_click_ms: u16,
    #[serde(default = "default_mouse_scroll_lines")]
    pub scroll_lines: u16,
}

/// 达尔优 EM915 鼠标配置。所有字段都带 `#[serde(default)]`，旧配置可直接加载。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MouseCfg {
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 上次停留的内部页签（dpi / lighting / performance / keys / profile）。
    #[serde(default = "default_mouse_page")]
    pub page: String,
    /// 8 个 DPI 档位；官方 UI 展示前 6 个，后 2 个保留为 250 / 关闭。
    #[serde(default = "default_mouse_dpi")]
    pub dpi: Vec<u16>,
    #[serde(default = "default_mouse_dpi_enabled")]
    pub dpi_enabled: Vec<bool>,
    /// 6 个档位颜色（`#RRGGBB`）。
    #[serde(default = "default_mouse_colors")]
    pub colors: Vec<String>,
    /// 1 常亮 / 2 呼吸 / 3 霓虹 / 4 指动。
    #[serde(default = "default_mouse_lighting_mode")]
    pub lighting_mode: u8,
    /// 五档滑杆下标 0..4。
    #[serde(default = "default_mouse_lighting_slider")]
    pub lighting_slider: u8,
    /// 回报率代码：1=1000Hz、2=500Hz、4=250Hz、8=125Hz。
    #[serde(default = "default_mouse_report_rate")]
    pub report_rate: u8,
    /// X/Y 原始灵敏度（20..200）。
    #[serde(default = "default_mouse_xy")]
    pub xy: [u8; 2],
    /// 16 项按键矩阵；前 7 项对应官方「按键 1..7」。
    #[serde(default = "default_mouse_matrix")]
    pub matrix: Vec<[u8; 4]>,
    /// Windows 指针速度（1..20）。
    #[serde(default = "default_mouse_cursor_speed")]
    pub cursor_speed: u8,
    /// Windows 双击速度（毫秒）。
    #[serde(default = "default_mouse_double_click")]
    pub double_click_ms: u16,
    /// Windows 滚轮行数；0 表示「一次滚动一屏」。
    #[serde(default = "default_mouse_scroll_lines")]
    pub scroll_lines: u16,
    #[serde(default)]
    pub profiles: Vec<MouseProfileCfg>,
    #[serde(default)]
    pub active_profile: String,
}

impl Default for MouseCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            page: default_mouse_page(),
            dpi: default_mouse_dpi(),
            dpi_enabled: default_mouse_dpi_enabled(),
            colors: default_mouse_colors(),
            lighting_mode: default_mouse_lighting_mode(),
            lighting_slider: default_mouse_lighting_slider(),
            report_rate: default_mouse_report_rate(),
            xy: default_mouse_xy(),
            matrix: default_mouse_matrix(),
            cursor_speed: default_mouse_cursor_speed(),
            double_click_ms: default_mouse_double_click(),
            scroll_lines: default_mouse_scroll_lines(),
            profiles: Vec::new(),
            active_profile: String::new(),
        }
    }
}

impl MouseCfg {
    /// 补齐到 8 个 DPI 值（旧配置或手改 JSON 缺项时使用）。
    pub fn dpi8(&self) -> [u16; 8] {
        let defaults = default_mouse_dpi();
        let mut out = [250u16; 8];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.dpi.get(i).copied().unwrap_or(defaults[i]);
        }
        out
    }

    pub fn dpi_enabled8(&self) -> [bool; 8] {
        let defaults = default_mouse_dpi_enabled();
        let mut out = [false; 8];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.dpi_enabled.get(i).copied().unwrap_or(defaults[i]);
        }
        out
    }

    pub fn color_rgb(&self, index: usize) -> [u8; 3] {
        let hex = self
            .colors
            .get(index)
            .map(String::as_str)
            .unwrap_or("#000000");
        let c = crate::interfaces::ui::kit::parse_hex(hex);
        [c.r(), c.g(), c.b()]
    }

    pub fn matrix16(&self) -> Vec<[u8; 4]> {
        let defaults = default_mouse_matrix();
        (0..16)
            .map(|i| self.matrix.get(i).copied().unwrap_or(defaults[i]))
            .collect()
    }

    /// 用当前设置覆盖一份本地配置。
    pub fn save_profile(&mut self, name: &str) {
        let profile = MouseProfileCfg {
            name: name.trim().to_string(),
            dpi: self.dpi.clone(),
            dpi_enabled: self.dpi_enabled.clone(),
            colors: self.colors.clone(),
            lighting_mode: self.lighting_mode,
            lighting_slider: self.lighting_slider,
            report_rate: self.report_rate,
            xy: self.xy,
            matrix: self.matrix.clone(),
            cursor_speed: self.cursor_speed,
            double_click_ms: self.double_click_ms,
            scroll_lines: self.scroll_lines,
        };
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name == profile.name) {
            *existing = profile;
        } else {
            self.profiles.push(profile);
        }
        self.active_profile = name.trim().to_string();
    }

    /// 读取一份本地配置到当前设置。
    pub fn load_profile(&mut self, name: &str) -> bool {
        let Some(p) = self.profiles.iter().find(|p| p.name == name).cloned() else {
            return false;
        };
        self.dpi = p.dpi;
        self.dpi_enabled = p.dpi_enabled;
        self.colors = p.colors;
        self.lighting_mode = p.lighting_mode;
        self.lighting_slider = p.lighting_slider;
        self.report_rate = p.report_rate;
        self.xy = p.xy;
        self.matrix = p.matrix;
        self.cursor_speed = p.cursor_speed;
        self.double_click_ms = p.double_click_ms;
        self.scroll_lines = p.scroll_lines;
        self.active_profile = p.name;
        true
    }
}

/// 华硕硬件域配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ArmouryCfg {
    /// 总开关：未检测到 Aura 服务时页面显示说明卡而不是报错。
    pub enabled: bool,
    /// 轮询间隔（毫秒）。硬件 IO 只在后台线程按此频率采样。
    pub poll_ms: u64,
    pub lighting: LightingCfg,
    pub fans: FansCfg,
    #[serde(default)]
    pub keyboard: KeyboardCfg,
    #[serde(default)]
    pub mouse: MouseCfg,
    #[serde(default)]
    pub adu_guard: AduGuardCfg,
}

/// 华硕 `ADU.exe`（ASUS DriverHub）句柄泄漏监控与自动清理配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct AduGuardCfg {
    /// 是否开启后台监控（托盘隐藏时仍低开销巡检）。
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 触发自动强制结束的句柄阈值（默认 5000）。
    #[serde(default = "default_adu_handle_threshold")]
    pub handle_threshold: u32,
    /// 后台巡检间隔（秒，范围 3..=300，默认 10 秒）。
    #[serde(default = "default_adu_poll_secs")]
    pub poll_secs: u64,
    /// 检测到句柄泄漏时是否自动强制结束 `ADU.exe`。
    #[serde(default = "default_true")]
    pub auto_kill: bool,
}

fn default_adu_handle_threshold() -> u32 {
    5000
}

fn default_adu_poll_secs() -> u64 {
    10
}

impl Default for AduGuardCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            handle_threshold: default_adu_handle_threshold(),
            poll_secs: default_adu_poll_secs(),
            auto_kill: true,
        }
    }
}

impl Default for ArmouryCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            poll_ms: 1000,
            lighting: LightingCfg::default(),
            fans: FansCfg::default(),
            keyboard: KeyboardCfg::default(),
            mouse: MouseCfg::default(),
            adu_guard: AduGuardCfg::default(),
        }
    }
}

/// 音乐 / 视频播放器的持久化设置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MediaCfg {
    /// 音乐库扫描目录（可多个，递归）。
    #[serde(default)]
    pub music_dirs: Vec<PathBuf>,
    /// 视频库扫描目录（可多个，递归）。
    #[serde(default)]
    pub video_dirs: Vec<PathBuf>,
    /// 旧版统一音量 0–130：仅用于迁移，新配置写入 `music_volume` / `video_volume`。
    #[serde(default)]
    pub volume: Option<f64>,
    /// 旧版统一列表循环：仅用于迁移，新配置写入 `music_repeat` / `video_repeat`。
    #[serde(default)]
    pub repeat: Option<bool>,
    /// 音乐播放器音量 0–130，默认 80。
    #[serde(default = "default_volume")]
    pub music_volume: f64,
    /// 视频播放器音量 0–130，默认 80。
    #[serde(default = "default_volume")]
    pub video_volume: f64,
    /// 音乐库（在线音乐）播放器音量 0–130，默认 80；与本地音乐播放器分开。
    #[serde(default = "default_volume")]
    pub library_volume: f64,
    /// 音乐列表循环：播完最后一首回到第一首。
    #[serde(default = "default_true")]
    pub music_repeat: bool,
    /// 视频列表循环：播完最后一段回到第一段。
    #[serde(default = "default_true")]
    pub video_repeat: bool,
    /// 音乐库列表循环：播完最后一首回到第一首。
    #[serde(default = "default_true")]
    pub library_repeat: bool,
}

impl Default for MediaCfg {
    fn default() -> Self {
        Self {
            music_dirs: Vec::new(),
            video_dirs: Vec::new(),
            volume: None,
            repeat: None,
            music_volume: 80.0,
            video_volume: 80.0,
            library_volume: 80.0,
            music_repeat: true,
            video_repeat: true,
            library_repeat: true,
        }
    }
}

impl MediaCfg {
    /// 旧配置只有统一的 `volume` / `repeat`：读取时迁移到音乐与视频两份设置，
    /// 避免升级后音量 / 循环状态凭空丢失。
    pub fn migrate_legacy(&mut self) {
        if let Some(v) = self.volume.take() {
            if v.is_finite() {
                let v = v.clamp(0.0, 130.0);
                self.music_volume = v;
                self.video_volume = v;
                self.library_volume = v;
            }
        }
        if let Some(r) = self.repeat.take() {
            self.music_repeat = r;
            self.video_repeat = r;
        }
    }

    pub fn volume_for(&self, kind: crate::application::service::media::Kind) -> f64 {
        match kind {
            crate::application::service::media::Kind::Audio => self.music_volume,
            crate::application::service::media::Kind::Video => self.video_volume,
        }
    }

    pub fn set_volume_for(&mut self, kind: crate::application::service::media::Kind, volume: f64) {
        let volume = volume.clamp(0.0, 130.0);
        match kind {
            crate::application::service::media::Kind::Audio => self.music_volume = volume,
            crate::application::service::media::Kind::Video => self.video_volume = volume,
        }
    }

    pub fn repeat_for(&self, kind: crate::application::service::media::Kind) -> bool {
        match kind {
            crate::application::service::media::Kind::Audio => self.music_repeat,
            crate::application::service::media::Kind::Video => self.video_repeat,
        }
    }

    pub fn set_repeat_for(&mut self, kind: crate::application::service::media::Kind, repeat: bool) {
        match kind {
            crate::application::service::media::Kind::Audio => self.music_repeat = repeat,
            crate::application::service::media::Kind::Video => self.video_repeat = repeat,
        }
    }

    pub fn library_volume(&self) -> f64 {
        self.library_volume
    }

    pub fn set_library_volume(&mut self, volume: f64) {
        self.library_volume = volume.clamp(0.0, 130.0);
    }

    pub fn library_repeat(&self) -> bool {
        self.library_repeat
    }
}

fn default_volume() -> f64 {
    80.0
}

#[derive(Serialize, Deserialize, Clone, Debug)] // 语句
pub struct Config {
    // 结构体 Config
    pub folder: Option<PathBuf>, // 字段 folder
    pub recursive: bool,         // 字段 recursive
    pub mode: Mode,              // 字段 mode
    pub interval_secs: u64,      // 字段 interval_secs
    pub shuffle: bool,           // 字段 shuffle
    pub fit: Fit,                // 字段 fit
    /// 0 = light, 1 = dark
    pub theme: usize, // 字段 theme
    pub last_path: Option<PathBuf>, // 字段 last_path
    pub running: bool,           // 字段 running
    pub search: String,          // 字段 search
    /// Launch the app automatically at login (Windows Run key / LaunchAgent / autostart .desktop).
    #[serde(default)] // 语句
    pub autostart: bool, // 字段 autostart
    /// Hide to the system tray on close (continues running) instead of exiting.
    #[serde(default = "default_true")] // 语句
    pub close_to_background: bool, // 字段 close_to_background
    /// Album keys the user has collapsed in the library view.
    #[serde(default)] // 语句
    pub collapsed_folders: BTreeSet<String>, // 字段 collapsed_folders
    /// Whether the left navigation sidebar is hidden.
    #[serde(default)] // 语句
    pub sidebar_hidden: bool, // 字段 sidebar_hidden
    /// Online daily wallpaper (Bing) auto-fetch + set on launch/day.
    #[serde(default)] // 语句
    pub daily_online: bool, // 字段 daily_online
    /// When fetching an online wallpaper, also apply it to the desktop.
    #[serde(default = "default_true")] // 语句
    pub online_auto_set: bool, // 字段 online_auto_set
    /// Local "了解有关此图片信息" feedback counters.
    #[serde(default)] // 语句
    pub online_likes: i64, // 字段 online_likes
    #[serde(default)] // 语句
    pub online_dislikes: i64, // 字段 online_dislikes
    /// Last date (YYYYMMDD) an online daily wallpaper was applied (for daily rotation).
    #[serde(default)] // 语句
    pub last_online_date: String, // 字段 last_online_date
    /// Only load wallpaper-grade images (≥1280×720, landscape) into the library.
    #[serde(default = "default_true")] // 语句
    pub wallpaper_only: bool, // 字段 wallpaper_only
    /// Explicit slideshow playlist (absolute paths, from the library and/or the
    /// online daily wallpaper). Empty means "cycle through the whole library".
    #[serde(default)] // 语句
    pub slideshow: Vec<PathBuf>, // 字段 slideshow
    /// 网上壁纸库：旧版「上次使用的站点 key」；汇总查询后不再使用，仅保留兼容。
    #[serde(default)] // 语句
    pub web_source_key: String, // 字段 web_source_key
    /// 网上壁纸库：浏览大类（false = 静态壁纸，true = 动态壁纸）。
    #[serde(default)] // 语句
    pub web_dynamic: bool, // 字段 web_dynamic
    /// 网上壁纸库：清晰度筛选（全部 / 4K / 1080P）。
    #[serde(default)]
    pub web_resolution: WebResFilter,
    /// 网上壁纸库：上次使用的分类下标。
    #[serde(default)] // 语句
    pub web_category: usize, // 字段 web_category
    /// 网上壁纸库：上次的搜索关键词。
    #[serde(default)] // 语句
    pub web_query: String, // 字段 web_query
    /// 网上壁纸库：上次是否处于搜索态。
    #[serde(default)] // 语句
    pub web_search_active: bool, // 字段 web_search_active
    /// 网上壁纸库：是否只看收藏。
    #[serde(default)] // 语句
    pub web_only_fav: bool, // 字段 web_only_fav
    /// 网上壁纸库：收藏列表。
    #[serde(default)] // 语句
    pub web_favorites: Vec<FavItem>, // 字段 web_favorites
    /// 自动上报：把「非网络」问题（卡死 / 崩溃 / 功能异常）上报到 GitHub Issues。
    #[serde(default = "default_true")] // 语句
    pub report_enabled: bool, // 字段 report_enabled
    /// 可选的 GitHub token：填了就直接调用 API 静默建 issue；留空则打开预填页面。
    #[serde(default)] // 语句
    pub report_token: String, // 字段 report_token
    /// 摄像头人脸感知（在场 / 离开 / 陌生人 → 自动锁屏）。
    #[serde(default)]
    pub sense: SenseCfg,
    /// 华硕硬件（Aura 灯效 / Fan Xpert / 设备与控制面板）。
    #[serde(default)]
    pub armoury: ArmouryCfg,
    /// 音乐 / 视频播放器（媒体库目录、音量、循环）。
    #[serde(default)]
    pub media: MediaCfg,
    /// 界面皮肤：`aurora`（星雾玻璃，默认）/ `classic`（旧版平面皮肤）。
    #[serde(default = "default_ui_style")]
    pub ui_style: String,
    /// 玻璃质感：`high` / `standard` / `off`。低配机器可降到 standard 或 off。
    #[serde(default = "default_glass_quality")]
    pub glass_quality: String,
    /// 减少界面动效（尊重晕动症 / 远程桌面场景）。
    #[serde(default)]
    pub reduce_motion: bool,
    /// Windows 11：尝试启用 DWM Mica / Acrylic 系统材质；失败自动回退。
    #[serde(default)]
    pub window_material: bool,
    /// Windows 动态壁纸播放后端（默认 Media Foundation + DirectComposition，失败自动回退 mpv）。
    #[serde(default)]
    pub live_backend: LiveBackend,
    /// Windows 动态壁纸显卡偏好（仅 Media Foundation 后端生效）。
    #[serde(default)]
    pub live_gpu: LiveGpuMode,
    /// Windows 动态壁纸在桌面被窗口完全遮挡时自动暂停播放。
    #[serde(default = "default_true")]
    pub live_pause_on_occluded: bool,
} // 块结束

/// Windows 动态壁纸播放后端。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LiveBackend {
    /// Windows 原生 Media Foundation (`IMFMediaEngineEx`) + DirectComposition（低占用，推荐）。
    #[default]
    MediaFoundation,
    /// 外部 `mpv.exe --wid` 播放器（格式兼容性更广）。
    Mpv,
}

impl LiveBackend {
    pub fn label(self) -> &'static str {
        match self {
            LiveBackend::MediaFoundation => "Media Foundation（推荐）",
            LiveBackend::Mpv => "mpv",
        }
    }
}

/// Windows 动态壁纸 GPU 选择模式（Media Foundation 后端）。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LiveGpuMode {
    /// 优先选择高性能独立显卡（`DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE`）。
    #[default]
    HighPerformance,
    /// 优先选择节能核显（`DXGI_GPU_PREFERENCE_MINIMUM_POWER`）。
    PowerSaving,
    /// 交给系统默认选择（`DXGI_GPU_PREFERENCE_UNSPECIFIED`）。
    Auto,
}

impl LiveGpuMode {
    pub fn label(self) -> &'static str {
        match self {
            LiveGpuMode::HighPerformance => "独显 (高性能)",
            LiveGpuMode::PowerSaving => "核显 (节能)",
            LiveGpuMode::Auto => "系统自动",
        }
    }
}

fn default_ui_style() -> String {
    "aurora".to_string()
}

fn default_glass_quality() -> String {
    "high".to_string()
}

fn default_true() -> bool {
    // 函数 default_true
    true // 语句
} // 块结束

fn default_keyboard_page() -> String {
    "lighting".to_string()
}

fn default_keyboard_mode() -> u8 {
    4
}

fn default_keyboard_brightness() -> u8 {
    90
}

fn default_keyboard_speed() -> u8 {
    3
}

fn default_keyboard_color() -> String {
    "#C8645A".to_string()
}

fn default_dot_color() -> String {
    "#FFFFFF".to_string()
}

fn default_keyboard_sleep() -> u32 {
    180
}

fn default_mouse_page() -> String {
    "dpi".to_string()
}

fn default_mouse_dpi() -> Vec<u16> {
    vec![500, 1000, 2000, 3000, 4000, 6000, 250, 250]
}

fn default_mouse_dpi_enabled() -> Vec<bool> {
    vec![true, true, true, true, true, true, false, false]
}

fn default_mouse_colors() -> Vec<String> {
    vec![
        "#FF0000".to_string(),
        "#0000FF".to_string(),
        "#00FF00".to_string(),
        "#FFFF00".to_string(),
        "#00FFFF".to_string(),
        "#FF00FF".to_string(),
    ]
}

fn default_mouse_lighting_mode() -> u8 {
    2
}

fn default_mouse_lighting_slider() -> u8 {
    4
}

fn default_mouse_report_rate() -> u8 {
    2
}

fn default_mouse_xy() -> [u8; 2] {
    [100, 100]
}

fn default_mouse_matrix() -> Vec<[u8; 4]> {
    vec![
        [0x01, 0x00, 0xF0, 0x00],
        [0x01, 0x00, 0xF1, 0x00],
        [0x01, 0x00, 0xF2, 0x00],
        [0x01, 0x00, 0xF4, 0x00],
        [0x01, 0x00, 0xF3, 0x00],
        [0x07, 0x00, 0x01, 0x00],
        [0x07, 0x00, 0x02, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x00, 0x00, 0x00, 0x00],
        [0x04, 0x00, 0x01, 0x00],
        [0x04, 0x00, 0x02, 0x00],
    ]
}

fn default_mouse_cursor_speed() -> u8 {
    10
}

fn default_mouse_double_click() -> u16 {
    500
}

fn default_mouse_scroll_lines() -> u16 {
    3
}

fn default_macro_delay() -> u16 {
    30
}

fn default_macro_hold() -> u16 {
    30
}

fn default_fire_interval() -> u8 {
    50
}

fn default_fire_count() -> u8 {
    10
}

fn default_dot_mode() -> u8 {
    0
}

fn default_dot_brightness() -> u8 {
    75
}

fn default_dot_speed() -> u8 {
    3
}

impl Default for Config {
    // 实现
    fn default() -> Self {
        // 函数 default
        Self {
            // 语句
            folder: None,                       // 字段 folder
            recursive: true,                    // 字段 recursive
            mode: Mode::Fixed,                  // 字段 mode
            interval_secs: 60,                  // 字段 interval_secs
            shuffle: false,                     // 字段 shuffle
            fit: Fit::Fill,                     // 字段 fit
            theme: 0,                           // 字段 theme
            last_path: None,                    // 字段 last_path
            running: false,                     // 字段 running
            search: String::new(),              // 字段 search
            autostart: false,                   // 字段 autostart
            close_to_background: true,          // 字段 close_to_background
            collapsed_folders: BTreeSet::new(), // 字段 collapsed_folders
            sidebar_hidden: false,              // 字段 sidebar_hidden
            daily_online: false,                // 字段 daily_online
            online_auto_set: true,              // 字段 online_auto_set
            online_likes: 0,                    // 字段 online_likes
            online_dislikes: 0,                 // 字段 online_dislikes
            last_online_date: String::new(),    // 字段 last_online_date
            wallpaper_only: true,               // 字段 wallpaper_only
            slideshow: Vec::new(),              // 字段 slideshow
            web_source_key: String::new(),      // 字段 web_source_key
            web_dynamic: false,                 // 字段 web_dynamic
            web_resolution: WebResFilter::All,
            web_category: 0,             // 字段 web_category
            web_query: String::new(),    // 字段 web_query
            web_search_active: false,    // 字段 web_search_active
            web_only_fav: false,         // 字段 web_only_fav
            web_favorites: Vec::new(),   // 字段 web_favorites
            report_enabled: true,        // 字段 report_enabled
            report_token: String::new(), // 字段 report_token
            sense: SenseCfg::default(),
            armoury: ArmouryCfg::default(),
            media: MediaCfg::default(),
            ui_style: default_ui_style(),
            glass_quality: default_glass_quality(),
            reduce_motion: false,
            window_material: false,
            live_backend: LiveBackend::default(),
            live_gpu: LiveGpuMode::default(),
            live_pause_on_occluded: true,
        } // 块结束
    } // 块结束
} // 块结束

pub fn home() -> PathBuf {
    // 函数 home
    #[cfg(target_os = "android")] // 语句
    {
        // 语句
        // Android 没有 HOME：以应用私有目录作为「主目录」，让「另存图片」等
        // 依赖 home() 的路径落到可写位置。
        if let Some(dir) = crate::interfaces::android_jni::internal_data_dir() {
            // 条件分支
            return dir; // 返回
        } // 块结束
    } // 块结束
    env::var_os("HOME") // 调用 var_os
        .or_else(|| env::var_os("USERPROFILE")) // 语句
        .map(PathBuf::from) // 语句
        .unwrap_or_else(|| PathBuf::from(".")) // 语句
} // 块结束

pub fn config_dir() -> PathBuf {
    // 函数 config_dir
    #[cfg(windows)] // 语句
    {
        // 语句
        if let Some(a) = env::var_os("APPDATA") {
            // 条件分支
            return PathBuf::from(a).join("wallpaper-rs"); // 返回
        } // 块结束
        home().join("wallpaper-rs") // 调用 home
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    {
        // 语句
        home()
            .join("Library")
            .join("Application Support")
            .join("wallpaper-rs") // 调用 home
    } // 块结束
    #[cfg(target_os = "android")] // 语句
    {
        // 语句
        // Android 无 HOME/XDG 惯例目录：改用应用私有目录
        // （`/data/user/0/<pkg>/files`），否则配置与缓存不可写。
        if let Some(dir) = crate::interfaces::android_jni::internal_data_dir() {
            // 条件分支
            return dir.join("wallpaper-rs"); // 返回
        } // 块结束
        home().join(".config").join("wallpaper-rs") // 调用 home
    } // 块结束
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 语句
    {
        // 语句
        env::var_os("XDG_CONFIG_HOME") // 调用 var_os
            .map(PathBuf::from) // 语句
            .unwrap_or_else(|| home().join(".config")) // 语句
            .join("wallpaper-rs") // 语句
    } // 块结束
} // 块结束

pub fn config_path() -> PathBuf {
    // 函数 config_path
    config_dir().join("config.json") // 调用 config_dir
} // 块结束

/// 读取 `config.json` 后统一做旧字段迁移，保证 `load()` 与 `.bak` 回退都走同一条路径。
fn parse_and_migrate(p: &std::path::Path) -> Option<Config> {
    let mut c: Config = std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())?;
    c.media.migrate_legacy();
    c.sense.threshold = if c.sense.threshold.is_finite() {
        c.sense.threshold.clamp(0.30, 0.80)
    } else {
        SenseCfg::default().threshold
    };
    c.sense.threshold_arcface = if c.sense.threshold_arcface.is_finite() {
        c.sense.threshold_arcface.clamp(0.20, 0.65)
    } else {
        default_threshold_arcface()
    };
    if c.sense.sense_rev < 2 {
        // 旧版默认 0.50 对侧脸 / 夜间偏严，首次升级时收敛到 0.45；
        // 用户之后主动调过的值会带上 sense_rev=2，不再被覆盖。
        if (c.sense.threshold - 0.50).abs() < 1e-4 {
            c.sense.threshold = 0.45;
        }
        c.sense.sense_rev = 2;
    }
    c.sense.verify_interval_secs = c.sense.verify_interval_secs.clamp(60, 3600);
    c.sense.verify_fail_limit = c.sense.verify_fail_limit.clamp(1, 20);
    Some(c)
}

impl Config {
    // 实现
    pub fn load() -> Self {
        // 函数 load
        // Prefer the live file; fall back to the last-known-good backup if the
        // live file is missing or was left corrupt by an interrupted write.
        parse_and_migrate(&config_path())
            .or_else(|| parse_and_migrate(&config_path().with_extension("json.bak")))
            .unwrap_or_default() // 语句
    } // 块结束

    pub fn save(&self) {
        // 函数 save
        let _ = std::fs::create_dir_all(config_dir()); // 变量 _
        let Ok(s) = serde_json::to_string_pretty(self) else {
            // 变量 Ok
            return; // 返回
        }; // 块结束
        let path = config_path(); // 变量 path
                                  // Roll the current good file to `.bak` before overwriting.
        if path.exists() {
            // 条件分支
            let _ = std::fs::copy(&path, path.with_extension("json.bak")); // 变量 _
        } // 块结束
          // Atomic write: temp file in the same dir, then rename over the target.
        let tmp = path.with_extension("json.tmp"); // 变量 tmp
        if std::fs::write(&tmp, s.as_bytes()).is_ok() {
            // 条件分支
            if std::fs::rename(&tmp, &path).is_err() {
                // 条件分支
                let _ = std::fs::remove_file(&tmp); // 变量 _
            } // 块结束
        } // 块结束
    } // 块结束
} // 块结束

#[cfg(test)] // 语句
mod tests {
    // 模块 tests
    use super::*; // 引入依赖

    /// A config written by an older version must still load, keeping the user's
    /// data and filling new fields with defaults. Legacy `oled_*` / `shift_*`
    /// keys from removed features are simply ignored (serde skips unknown keys).
    #[test] // 语句
    fn legacy_config_loads_with_defaults() {
        // 函数 legacy_config_loads_with_defaults
        let legacy = r#"{
            "folder": "C:\\pics",
            "recursive": true,
            "mode": "Slideshow",
            "interval_secs": 30,
            "shuffle": true,
            "fit": "Fill",
            "theme": 1,
            "last_path": "C:\\pics\\a.png",
            "running": false,
            "search": "cat"
        }"#; // 语句
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse"); // 变量 c
        assert_eq!(c.interval_secs, 30); // 语句
        assert!(c.shuffle); // 语句
        assert_eq!(c.theme, 1); // 语句
        assert_eq!(c.folder.as_deref(), Some(std::path::Path::new("C:\\pics"))); // 语句
                                                                                 // Newer fields fall back to defaults.
        assert!(c.close_to_background); // 语句
        assert!(!c.autostart); // 语句
    } // 块结束

    #[test] // 语句
    fn unknown_fields_are_ignored() {
        // 函数 unknown_fields_are_ignored
        let with_extra = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"","future_field":123}"#; // 语句
        let c: Config = serde_json::from_str(with_extra).expect("unknown fields tolerated"); // 变量 c
        assert_eq!(c.mode, Mode::Fixed); // 语句
    } // 块结束

    /// 老配置没有 `sense` / `armoury` 节：必须补默认值，且默认值与设计稿一致。
    #[test]
    fn sense_and_armoury_defaults_for_legacy_config() {
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":""}"#;
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse");
        assert!(!c.sense.enable);
        assert_eq!(c.sense.away_secs, 30);
        assert_eq!(c.sense.verify_interval_secs, 180);
        assert_eq!(c.sense.verify_fail_limit, 5);
        assert!((c.sense.threshold - 0.45).abs() < f32::EPSILON);
        assert_eq!(c.sense.face_model, FaceModelKind::Sface128);
        assert!((c.sense.threshold_arcface - 0.36).abs() < f32::EPSILON);
        assert_eq!(c.sense.lock_actions, vec![LockAction::Lock]);
        assert!(!c.sense.require_pin);
        assert!(c.armoury.enabled);
        assert_eq!(c.armoury.poll_ms, 1000);
        assert_eq!(c.armoury.fans.curve.len(), 7);
        assert_eq!(c.armoury.lighting.mode, 1);
        assert!(c.armoury.lighting.exclusive_on_write);
    }

    /// 新增的节必须能原样往返，避免 UI 改了却不落盘。
    #[test]
    fn sense_and_armoury_roundtrip() {
        let mut c = Config::default();
        c.sense.away_secs = 180;
        c.sense.verify_interval_secs = 300;
        c.sense.verify_fail_limit = 10;
        c.sense.face_model = FaceModelKind::ArcFace512;
        c.sense.threshold_arcface = 0.40;
        c.sense.lock_actions = vec![LockAction::MonitorOff, LockAction::Lock];
        c.armoury.lighting.color = "#F2557A".to_string();
        c.armoury
            .lighting
            .set_device_enabled("AddressableStrip#1", false);
        c.armoury.fans.preset = "turbo".to_string();
        let s = serde_json::to_string(&c).expect("serialize");
        let back: Config = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(back.sense.away_secs, 180);
        assert_eq!(back.sense.verify_interval_secs, 300);
        assert_eq!(back.sense.verify_fail_limit, 10);
        assert_eq!(back.sense.face_model, FaceModelKind::ArcFace512);
        assert!((back.sense.threshold_arcface - 0.40).abs() < f32::EPSILON);
        assert!((back.sense.face_threshold() - 0.40).abs() < f32::EPSILON);
        assert_eq!(back.sense.lock_actions.len(), 2);
        assert_eq!(back.armoury.lighting.color, "#F2557A");
        assert_eq!(back.armoury.fans.preset, "turbo");
        assert!(!back.armoury.lighting.device_enabled("AddressableStrip#1"));
        assert!(back.armoury.lighting.device_enabled("Mainboard_Master#0"));
    }

    /// 旧配置没有 `keyboard` 节：ArmouryCfg 必须补默认值而不是拒绝加载。
    #[test]
    fn legacy_config_without_keyboard_gets_keyboard_defaults() {
        let legacy = r##"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "armoury":{"enabled":true,"poll_ms":1000,
                "lighting":{"mode":1,"color":"#2F4BFF","brightness":82,"speed":46,
                    "exclusive_on_write":true,"sync_with_wallpaper":false},
                "fans":{"preset":"standard","hysteresis_c":3,"takeover":false,"curve":[]}}}"##;
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse");
        let kb = &c.armoury.keyboard;
        assert!(kb.enabled);
        assert_eq!(kb.page, "lighting");
        assert_eq!(kb.lighting_mode, 4);
        assert_eq!(kb.brightness, 90);
        assert_eq!(kb.speed, 3);
        assert_eq!(kb.color, "#C8645A");
        assert_eq!(kb.sleep_time, 180);
        assert_eq!(kb.dot_mode, 0);
        assert_eq!(kb.dot_brightness, 75);
        assert_eq!(kb.dot_speed, 3);
        assert_eq!(kb.dot_color, "#FFFFFF");
        assert!(kb.remaps.is_empty());
        assert!(kb.advanced.is_empty());
        assert!(kb.profiles.is_empty());
    }

    /// 键盘灯效 / 性能 / 改键 / 高级键 / 点阵屏 / 宏 / 本机配置必须完整往返。
    #[test]
    fn keyboard_settings_roundtrip() {
        let mut c = Config::default();
        c.armoury.keyboard.lighting_mode = 9;
        c.armoury.keyboard.brightness = 60;
        c.armoury.keyboard.speed = 2;
        c.armoury.keyboard.color = "#112233".to_string();
        c.armoury.keyboard.colorful = true;
        c.armoury.keyboard.win_lock = true;
        c.armoury.keyboard.wasd_exchange = true;
        c.armoury.keyboard.mac_mode = true;
        c.armoury.keyboard.six_key = true;
        c.armoury.keyboard.low_latency = true;
        c.armoury.keyboard.sleep_time = 300;
        c.armoury.keyboard.remaps.insert(
            KeyboardCfg::remap_key(0, 10),
            KeyBindingCfg::new(0x10, 0, 0x1E, "A"),
        );
        c.armoury.keyboard.remaps.insert(
            KeyboardCfg::remap_key(1, 12),
            KeyBindingCfg::new(0x30, 0xE2, 0x00, "静音"),
        );
        c.armoury.keyboard.advanced.insert(
            KeyboardCfg::advanced_key(0, 10),
            AdvancedKeyCfg {
                kind: "fire".to_string(),
                interval_ms: 40,
                count: 255,
                modifiers: 0,
                target: KeyBindingCfg::none(),
            },
        );
        c.armoury.keyboard.macros.push(KeyboardMacroCfg {
            name: "连招".to_string(),
            steps: vec![
                KeyboardMacroStepCfg {
                    key: "A".to_string(),
                    delay_ms: 30,
                    hold_ms: 30,
                },
                KeyboardMacroStepCfg {
                    key: "Enter".to_string(),
                    delay_ms: 120,
                    hold_ms: 40,
                },
            ],
        });
        c.armoury.keyboard.dot_mode = 12;
        c.armoury.keyboard.dot_brightness = 120;
        c.armoury.keyboard.dot_speed = 5;
        c.armoury.keyboard.dot_color_index = 3;
        c.armoury.keyboard.dot_color = "#33CCFF".to_string();
        c.armoury.keyboard.save_profile("夜战");

        let s = serde_json::to_string(&c).expect("serialize");
        let back: Config = serde_json::from_str(&s).expect("deserialize");
        let kb = &back.armoury.keyboard;
        assert_eq!(kb.lighting_mode, 9);
        assert_eq!(kb.brightness, 60);
        assert_eq!(kb.speed, 2);
        assert_eq!(kb.color, "#112233");
        assert!(kb.colorful && kb.win_lock && kb.wasd_exchange && kb.mac_mode);
        assert!(kb.six_key && kb.low_latency);
        assert_eq!(kb.sleep_time, 300);
        let base = kb.remaps.get("base:10").expect("base remap");
        assert_eq!((base.class, base.code, base.code1), (0x10, 0, 0x1E));
        assert_eq!(base.label, "A");
        let fn_key = kb.remaps.get("fn:12").expect("fn remap");
        assert_eq!(
            (fn_key.class, fn_key.code, fn_key.code1),
            (0x30, 0xE2, 0x00)
        );
        let fire = kb.advanced.get("base:10").expect("advanced fire");
        assert_eq!(fire.kind, "fire");
        assert_eq!((fire.interval_ms, fire.count), (40, 255));
        assert_eq!(kb.macros.len(), 1);
        assert_eq!(kb.macros[0].steps.len(), 2);
        assert_eq!(kb.macros[0].steps[1].hold_ms, 40);
        assert_eq!(kb.dot_mode, 12);
        assert_eq!(kb.dot_brightness, 120);
        assert_eq!(kb.dot_speed, 5);
        assert_eq!(kb.dot_color_index, 3);
        assert_eq!(kb.dot_color, "#33CCFF");
        assert_eq!(kb.profiles.len(), 1);
        assert_eq!(kb.profiles[0].name, "夜战");
        assert_eq!(kb.profiles[0].sleep_time, 300);
        assert_eq!(kb.active_profile, "夜战");
    }

    /// 本机配置的保存 / 读取必须覆盖灯效、性能、改键与宏。
    #[test]
    fn keyboard_profile_save_and_load() {
        let mut kb = KeyboardCfg::default();
        kb.lighting_mode = 12;
        kb.brightness = 45;
        kb.speed = 1;
        kb.color = "#AABBCC".to_string();
        kb.sleep_time = 600;
        kb.win_lock = true;
        kb.remaps.insert(
            KeyboardCfg::remap_key(0, 20),
            KeyBindingCfg::new(0x10, 0, 0x04, "A"),
        );
        kb.advanced.insert(
            KeyboardCfg::advanced_key(0, 20),
            AdvancedKeyCfg {
                kind: "combo".to_string(),
                interval_ms: 50,
                count: 10,
                modifiers: 0x03,
                target: KeyBindingCfg::new(0x10, 0, 0x04, "A"),
            },
        );
        kb.macros.push(KeyboardMacroCfg {
            name: "宏 A".to_string(),
            steps: vec![KeyboardMacroStepCfg {
                key: "B".to_string(),
                delay_ms: 10,
                hold_ms: 30,
            }],
        });
        kb.dot_mode = 8;
        kb.dot_brightness = 200;
        kb.dot_speed = 2;
        kb.dot_color = "#FF8800".to_string();
        kb.save_profile("办公");
        assert_eq!(kb.profiles.len(), 1);

        kb.lighting_mode = 0;
        kb.brightness = 10;
        kb.color = "#000000".to_string();
        kb.sleep_time = 60;
        kb.win_lock = false;
        kb.remaps.clear();
        kb.advanced.clear();
        kb.macros.clear();
        kb.dot_mode = 0;
        kb.dot_brightness = 0;
        kb.dot_speed = 0;
        kb.dot_color = "#000000".to_string();
        assert!(kb.load_profile("办公"));
        assert_eq!(kb.lighting_mode, 12);
        assert_eq!(kb.brightness, 45);
        assert_eq!(kb.speed, 1);
        assert_eq!(kb.color, "#AABBCC");
        assert_eq!(kb.sleep_time, 600);
        assert!(kb.win_lock);
        assert_eq!(kb.remaps.len(), 1);
        assert_eq!(kb.advanced.len(), 1);
        assert_eq!(kb.advanced.get("base:20").unwrap().modifiers, 0x03);
        assert_eq!(kb.macros.len(), 1);
        assert_eq!(kb.dot_mode, 8);
        assert_eq!(kb.dot_brightness, 200);
        assert_eq!(kb.dot_speed, 2);
        assert_eq!(kb.dot_color, "#FF8800");
        assert_eq!(kb.active_profile, "办公");
        assert!(!kb.load_profile("不存在"));
    }

    /// 旧配置没有 `mouse` 节：ArmouryCfg 必须补默认值而不是拒绝加载。
    #[test]
    fn legacy_config_without_mouse_gets_mouse_defaults() {
        let legacy = r##"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "armoury":{"enabled":true,"poll_ms":1000,
                "lighting":{"mode":1,"color":"#2F4BFF","brightness":82,"speed":46,
                    "exclusive_on_write":true,"sync_with_wallpaper":false},
                "fans":{"preset":"standard","hysteresis_c":3,"takeover":false,"curve":[]}}}"##;
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse");
        let mouse = &c.armoury.mouse;
        assert!(mouse.enabled);
        assert_eq!(mouse.page, "dpi");
        assert_eq!(mouse.dpi8(), [500, 1000, 2000, 3000, 4000, 6000, 250, 250]);
        assert_eq!(
            mouse.dpi_enabled8(),
            [true, true, true, true, true, true, false, false]
        );
        assert_eq!(mouse.colors[0], "#FF0000");
        assert_eq!(mouse.lighting_mode, 2);
        assert_eq!(mouse.lighting_slider, 4);
        assert_eq!(mouse.report_rate, 2);
        assert_eq!(mouse.xy, [100, 100]);
        assert_eq!(mouse.matrix.len(), 16);
        assert!(mouse.profiles.is_empty());
    }

    /// 鼠标设置必须完整往返。
    #[test]
    fn mouse_settings_roundtrip() {
        let mut c = Config::default();
        c.armoury.mouse.dpi = vec![400, 800, 1600, 3200, 6400, 9600, 250, 250];
        c.armoury.mouse.dpi_enabled = vec![true, true, true, true, true, false, false, false];
        c.armoury.mouse.colors[0] = "#112233".to_string();
        c.armoury.mouse.lighting_mode = 3;
        c.armoury.mouse.lighting_slider = 2;
        c.armoury.mouse.report_rate = 1;
        c.armoury.mouse.xy = [140, 160];
        c.armoury.mouse.matrix[6] = [0x00, 0x00, 0x04, 0x00];
        c.armoury.mouse.cursor_speed = 12;
        c.armoury.mouse.double_click_ms = 350;
        c.armoury.mouse.scroll_lines = 0;
        c.armoury.mouse.save_profile("射击");

        let s = serde_json::to_string(&c).expect("serialize");
        let back: Config = serde_json::from_str(&s).expect("deserialize");
        let m = &back.armoury.mouse;
        assert_eq!(m.dpi, vec![400, 800, 1600, 3200, 6400, 9600, 250, 250]);
        assert_eq!(m.dpi_enabled[5], false);
        assert_eq!(m.colors[0], "#112233");
        assert_eq!(m.lighting_mode, 3);
        assert_eq!(m.lighting_slider, 2);
        assert_eq!(m.report_rate, 1);
        assert_eq!(m.xy, [140, 160]);
        assert_eq!(m.matrix[6], [0x00, 0x00, 0x04, 0x00]);
        assert_eq!(m.cursor_speed, 12);
        assert_eq!(m.double_click_ms, 350);
        assert_eq!(m.scroll_lines, 0);
        assert_eq!(m.profiles.len(), 1);
        assert_eq!(m.profiles[0].name, "射击");
        assert_eq!(m.active_profile, "射击");
    }

    #[test]
    fn mouse_profile_save_and_load() {
        let mut m = MouseCfg::default();
        m.dpi[0] = 800;
        m.lighting_mode = 1;
        m.report_rate = 4;
        m.xy = [80, 120];
        m.matrix[0] = [0x00, 0x00, 0x05, 0x00];
        m.cursor_speed = 6;
        m.save_profile("办公");
        assert_eq!(m.profiles.len(), 1);

        m.dpi[0] = 500;
        m.lighting_mode = 4;
        m.report_rate = 8;
        m.xy = [100, 100];
        m.matrix[0] = [0x01, 0x00, 0xF0, 0x00];
        assert!(m.load_profile("办公"));
        assert_eq!(m.dpi[0], 800);
        assert_eq!(m.lighting_mode, 1);
        assert_eq!(m.report_rate, 4);
        assert_eq!(m.xy, [80, 120]);
        assert_eq!(m.matrix[0], [0x00, 0x00, 0x05, 0x00]);
        assert_eq!(m.cursor_speed, 6);
        assert_eq!(m.active_profile, "办公");
        assert!(!m.load_profile("不存在"));
    }

    #[test]
    fn legacy_face_threshold_migrates_once() {
        let dir = std::env::temp_dir().join(format!("wp_cfg_face_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let mut c = Config::default();
        c.sense.threshold = 0.50;
        c.sense.sense_rev = 0;
        std::fs::write(&path, serde_json::to_string(&c).unwrap()).unwrap();
        let migrated = parse_and_migrate(&path).expect("migrate");
        assert!((migrated.sense.threshold - 0.45).abs() < 1e-6);
        assert_eq!(migrated.sense.sense_rev, 2);

        // 用户主动调过的 0.55 不能被“默认值迁移”覆盖。
        c.sense.threshold = 0.55;
        std::fs::write(&path, serde_json::to_string(&c).unwrap()).unwrap();
        let kept = parse_and_migrate(&path).expect("migrate");
        assert!((kept.sense.threshold - 0.55).abs() < 1e-6);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn switching_model_keeps_independent_thresholds() {
        let mut c = SenseCfg::default();
        c.threshold = 0.47;
        c.threshold_arcface = 0.33;
        assert!((c.face_threshold() - 0.47).abs() < f32::EPSILON);
        c.face_model = FaceModelKind::ArcFace512;
        assert!((c.face_threshold() - 0.33).abs() < f32::EPSILON);
        c.set_face_threshold(0.90);
        assert!((c.threshold_arcface - 0.65).abs() < f32::EPSILON);
        c.face_model = FaceModelKind::Sface128;
        assert!((c.face_threshold() - 0.47).abs() < f32::EPSILON);
    }

    #[test]
    fn legacy_lighting_defaults_to_all_devices_on() {
        let legacy = r##"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "armoury":{"enabled":true,"poll_ms":1000,
                "lighting":{"mode":1,"color":"#2F4BFF","brightness":82,"speed":46,
                    "exclusive_on_write":true,"sync_with_wallpaper":false},
                "fans":{"preset":"standard","hysteresis_c":3,"takeover":false,"curve":[]}}}"##;
        let c: Config = serde_json::from_str(legacy).expect("legacy lighting config should parse");
        assert!(c.armoury.lighting.device_enabled("Mainboard_Master#0"));
        assert!(c.armoury.lighting.device_enabled("AddressableStrip#2"));
    }

    /// 旧配置只有统一的 `volume` / `repeat`：加载时必须迁移到音乐与视频两份设置。
    /// 这里直接验证迁移函数（`load()` 也走同一路径）。
    #[test]
    fn legacy_media_volume_and_repeat_migrate_to_both_sections() {
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "media":{"volume":37.0,"repeat":false}}"#;
        let mut c: Config = serde_json::from_str(legacy).expect("legacy media config should parse");
        c.media.migrate_legacy();
        assert_eq!(c.media.music_volume, 37.0);
        assert_eq!(c.media.video_volume, 37.0);
        assert!(!c.media.music_repeat);
        assert!(!c.media.video_repeat);
        // 迁移后旧字段被清空，再次保存不会继续携带它。
        assert!(c.media.volume.is_none());
        assert!(c.media.repeat.is_none());
    }

    /// 新配置里音乐 / 视频音量互相独立，各自往返不串值。
    #[test]
    fn media_volumes_are_independent_per_section() {
        let mut c = Config::default();
        c.media
            .set_volume_for(crate::application::service::media::Kind::Audio, 25.0);
        c.media
            .set_volume_for(crate::application::service::media::Kind::Video, 95.0);
        c.media
            .set_repeat_for(crate::application::service::media::Kind::Audio, true);
        c.media
            .set_repeat_for(crate::application::service::media::Kind::Video, false);
        let s = serde_json::to_string(&c).expect("serialize");
        let back: Config = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(
            back.media
                .volume_for(crate::application::service::media::Kind::Audio),
            25.0
        );
        assert_eq!(
            back.media
                .volume_for(crate::application::service::media::Kind::Video),
            95.0
        );
        assert!(back
            .media
            .repeat_for(crate::application::service::media::Kind::Audio));
        assert!(!back
            .media
            .repeat_for(crate::application::service::media::Kind::Video));
    }

    #[test]
    fn web_resolution_defaults_and_roundtrip() {
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "web_favorites":[{"key":"bing","id":1,"title":"t","thumb":"u","page":"p"}]}"#;
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse");
        assert_eq!(c.web_resolution, WebResFilter::All);
        assert_eq!(c.web_favorites[0].resolution, ResolutionTag::Unknown);
        assert!(c.web_favorites[0].full_url_1080.is_none());
        assert!(c.web_favorites[0].video_url_4k.is_none());

        assert!(ResolutionTag::Both1080And4k.matches(WebResFilter::Uhd4k));
        assert!(ResolutionTag::Both1080And4k.matches(WebResFilter::P1080));
        assert!(!ResolutionTag::Uhd4k.matches(WebResFilter::P1080));
        assert!(!ResolutionTag::P1080.matches(WebResFilter::Uhd4k));
        assert_eq!(
            ResolutionTag::Both1080And4k.badge(WebResFilter::All),
            Some("4K·1080P")
        );
        assert_eq!(
            ResolutionTag::Both1080And4k.badge(WebResFilter::Uhd4k),
            Some("4K")
        );
        assert_eq!(
            ResolutionTag::Both1080And4k.badge(WebResFilter::P1080),
            Some("1080P")
        );
        assert_eq!(
            ResolutionTag::from_dimensions(3840, 2160),
            ResolutionTag::Uhd4k
        );
        assert_eq!(
            ResolutionTag::from_dimensions(2560, 1440),
            ResolutionTag::Qhd2k
        );
        assert_eq!(
            ResolutionTag::from_dimensions(1920, 1080),
            ResolutionTag::P1080
        );

        let mut c2 = Config::default();
        c2.web_resolution = WebResFilter::Uhd4k;
        c2.web_favorites.push(FavItem {
            key: "motionbgs".to_string(),
            id: 10270,
            title: "Galaxy".to_string(),
            thumb: "https://motionbgs.com/t.jpg".to_string(),
            page: "https://motionbgs.com/g".to_string(),
            full_url: Some("https://motionbgs.com/f.jpg".to_string()),
            full_url_1080: Some("https://motionbgs.com/f1080.jpg".to_string()),
            video_url: Some("https://motionbgs.com/dl/hd/10270/".to_string()),
            video_url_4k: Some("https://motionbgs.com/dl/4k/10270/".to_string()),
            is_video: true,
            resolution: ResolutionTag::Both1080And4k,
        });
        let s = serde_json::to_string(&c2).expect("serialize");
        let back: Config = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(back.web_resolution, WebResFilter::Uhd4k);
        assert_eq!(
            back.web_favorites[0].resolution,
            ResolutionTag::Both1080And4k
        );
        assert_eq!(
            back.web_favorites[0].video_url_4k.as_deref(),
            Some("https://motionbgs.com/dl/4k/10270/")
        );
    }

    #[test]
    fn legacy_config_gets_live_wallpaper_defaults() {
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":""}"#;
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse");
        assert_eq!(c.live_backend, LiveBackend::MediaFoundation);
        assert_eq!(c.live_gpu, LiveGpuMode::HighPerformance);
        assert!(c.live_pause_on_occluded);
    }

    #[test]
    fn live_wallpaper_settings_roundtrip() {
        let mut c = Config::default();
        c.live_backend = LiveBackend::Mpv;
        c.live_gpu = LiveGpuMode::PowerSaving;
        c.live_pause_on_occluded = false;
        let s = serde_json::to_string(&c).expect("serialize");
        let back: Config = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(back.live_backend, LiveBackend::Mpv);
        assert_eq!(back.live_gpu, LiveGpuMode::PowerSaving);
        assert!(!back.live_pause_on_occluded);
    }

    /// Atomic save writes config.json; reloading it preserves values; a second
    /// save rolls the previous file to `.bak`. Uses a temp APPDATA so the real
    /// user config is never touched.
    #[test] // 语句
    fn save_writes_atomically_and_keeps_backup() {
        // 函数 save_writes_atomically_and_keeps_backup
        let dir = std::env::temp_dir().join(format!("wp_cfg_test_{}", std::process::id())); // 变量 dir
        std::fs::create_dir_all(&dir).unwrap(); // 调用 create_dir_all
        let old = std::env::var_os("APPDATA"); // 变量 old
        std::env::set_var("APPDATA", &dir); // 调用 set_var

        let mut c = Config::default(); // 变量 c
        c.interval_secs = 123; // 语句
        c.close_to_background = false; // 语句
        c.folder = Some(std::path::PathBuf::from("X:/pics")); // 语句
        c.save(); // 语句

        let p = config_path(); // 变量 p
        assert!(p.exists(), "config.json should be written"); // 语句
        assert!(
            !p.with_extension("json.tmp").exists(),
            "temp file cleaned up"
        ); // 语句
        let loaded = Config::load(); // 变量 loaded
        assert_eq!(loaded.interval_secs, 123); // 语句
        assert!(!loaded.close_to_background); // 语句
        assert_eq!(
            loaded.folder.as_deref(),
            Some(std::path::Path::new("X:/pics"))
        ); // 语句

        // Second save rolls the first good file into .bak.
        c.interval_secs = 456; // 语句
        c.save(); // 语句
        assert!(p.with_extension("json.bak").exists(), "backup should exist"); // 语句
        assert_eq!(Config::load().interval_secs, 456); // 语句

        match old {
            // 分支匹配
            Some(v) => std::env::set_var("APPDATA", v), // 匹配分支
            None => std::env::remove_var("APPDATA"),    // 匹配分支
        } // 块结束
        let _ = std::fs::remove_dir_all(&dir); // 变量 _
    } // 块结束

    #[test]
    fn legacy_armoury_config_gets_adu_guard_defaults() {
        let mut value = serde_json::to_value(ArmouryCfg::default()).unwrap();
        value.as_object_mut().unwrap().remove("adu_guard");
        let parsed: ArmouryCfg = serde_json::from_value(value).unwrap();
        assert!(parsed.adu_guard.enabled);
        assert!(parsed.adu_guard.auto_kill);
        assert_eq!(parsed.adu_guard.handle_threshold, 5000);
        assert_eq!(parsed.adu_guard.poll_secs, 10);

        let mut updated = parsed;
        updated.adu_guard.handle_threshold = 10000;
        updated.adu_guard.poll_secs = 30;
        updated.adu_guard.auto_kill = false;
        let encoded = serde_json::to_string(&updated).unwrap();
        let reloaded: ArmouryCfg = serde_json::from_str(&encoded).unwrap();
        assert_eq!(reloaded.adu_guard, updated.adu_guard);
    }
} // 块结束
