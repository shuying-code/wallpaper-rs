//! Persistent settings and cross-platform config directory.（中文说明：配置、目录）

use crate::contracts::wallpaper::Fit; // 引入依赖
use crate::domain::sense::model::FaceModelKind; // 引入模块 crate::domain::sense::model::FaceMode...
use serde::{Deserialize, Serialize}; // 引入依赖
use std::collections::BTreeMap; // 引入模块 std::collections::BTreeMap
use std::collections::BTreeSet; // 引入依赖
use std::env; // 引入依赖
use std::path::PathBuf; // 引入依赖

/// 网上壁纸库清晰度筛选（静态 / 动态壁纸共用）。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)] // 派生常用特征实现
pub enum WebResFilter { // 定义枚举 WebResFilter
    #[default] // 标记默认枚举分支
    All, // 构造或分支 All
    Uhd4k, // 构造或分支 Uhd4k
    P1080, // 构造或分支 P1080
} // 结束代码块

impl WebResFilter { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            WebResFilter::All => "全部", // 匹配分支处理
            WebResFilter::Uhd4k => "4K", // 匹配分支处理
            WebResFilter::P1080 => "1080P", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn short(self) -> &'static str { // 定义公开函数 short
        self.label() // 调用 label
    } // 结束代码块
} // 结束代码块

/// 单条网上壁纸的清晰度标记。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)] // 派生常用特征实现
pub enum ResolutionTag { // 定义枚举 ResolutionTag
    #[default] // 标记默认枚举分支
    Unknown, // 构造或分支 Unknown
    P1080, // 构造或分支 P1080
    Qhd2k, // 构造或分支 Qhd2k
    Uhd4k, // 构造或分支 Uhd4k
    /// 原生同时提供 1080P 与 4K 两个版本（如必应每日壁纸、MotionBGs 4K 条目）。
    Both1080And4k, // 构造或分支 Both1080And4k
} // 结束代码块

impl ResolutionTag { // 实现方法或特征
    pub fn matches(self, filter: WebResFilter) -> bool { // 定义公开函数 matches
        match filter { // 模式匹配分支
            WebResFilter::All => true, // 匹配分支处理
            WebResFilter::Uhd4k => matches!(self, Self::Uhd4k | Self::Both1080And4k), // 匹配分支处理
            WebResFilter::P1080 => matches!(self, Self::P1080 | Self::Both1080And4k), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn badge(self, active_filter: WebResFilter) -> Option<&'static str> { // 定义公开函数 badge
        match self { // 模式匹配分支
            Self::Uhd4k => Some("4K"), // 匹配分支处理
            Self::P1080 => Some("1080P"), // 匹配分支处理
            Self::Qhd2k => Some("2K"), // 匹配分支处理
            Self::Both1080And4k => match active_filter { // 匹配分支处理
                WebResFilter::P1080 => Some("1080P"), // 匹配分支处理
                WebResFilter::Uhd4k => Some("4K"), // 匹配分支处理
                WebResFilter::All => Some("4K·1080P"), // 匹配分支处理
            }, // 结束代码块
            Self::Unknown => None, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn from_dimensions(w: u32, h: u32) -> Self { // 定义公开函数 from_dimensions
        if w >= 3200 || h >= 2000 { // 条件判断
            Self::Uhd4k // 执行语句
        } else if w >= 2400 || h >= 1350 { // 否则若满足条件
            Self::Qhd2k // 执行语句
        } else if w >= 1800 || h >= 1000 { // 否则若满足条件
            Self::P1080 // 执行语句
        } else { // 否则分支
            Self::Unknown // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 网上壁纸库的一条收藏（可跨站点，持久化保存）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)] // 语句
pub struct FavItem { // 定义结构体 FavItem
    // 结构体 FavItem
    /// 所属站点 key（见 `wp_engine_wallpaper::provider::websrc::SOURCES`）。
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
    #[serde(default)] // 序列化/反序列化属性
    pub full_url_1080: Option<String>, // 字段/参数 full_url_1080
    /// 已知动态壁纸（mp4 / 1080P）直链。
    #[serde(default)] // 语句
    pub video_url: Option<String>, // 字段 video_url
    /// 已知 4K 动态壁纸（mp4）直链。
    #[serde(default)] // 序列化/反序列化属性
    pub video_url_4k: Option<String>, // 字段/参数 video_url_4k
    /// 是否为动态壁纸（旧收藏没有该字段时按来源推断）。
    #[serde(default)] // 语句
    pub is_video: bool, // 字段 is_video
    /// 清晰度标记（旧收藏默认 `Unknown`）。
    #[serde(default)] // 序列化/反序列化属性
    pub resolution: ResolutionTag, // 字段/参数 resolution
} // 块结束

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)] // 语句
pub enum Mode { // 定义枚举 Mode
    // 枚举 Mode
    Fixed,     // 语句
    Slideshow, // 语句
} // 块结束
impl Default for Mode { // 实现方法或特征
    // 实现
    fn default() -> Self { // 定义函数 default
        // 函数 default
        Mode::Fixed // 语句
    } // 块结束
} // 块结束

/// 离开时依次执行的动作。顺序即执行顺序（先软动作再硬动作，避免直接黑屏看不到提示）。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)] // 派生常用特征实现
pub enum LockAction { // 定义枚举 LockAction
    /// 壁纸模糊 / 暂停动态壁纸。
    Blur, // 构造或分支 Blur
    /// 息屏（显示器休眠）。
    MonitorOff, // 构造或分支 MonitorOff
    /// 静音。
    Mute, // 构造或分支 Mute
    /// `LockWorkStation()`。（中文说明）
    #[default] // 标记默认枚举分支
    Lock, // 构造或分支 Lock
} // 结束代码块

impl LockAction { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            LockAction::Blur => "虚化壁纸", // 匹配分支处理
            LockAction::MonitorOff => "息屏", // 匹配分支处理
            LockAction::Mute => "静音", // 匹配分支处理
            LockAction::Lock => "锁定屏幕", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 锁屏方式。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)] // 派生常用特征实现
pub enum LockMode { // 定义枚举 LockMode
    /// 应用内全屏锁屏：能被人脸识别自动解除，但不是 Windows 安全桌面。
    #[default] // 标记默认枚举分支
    App, // 构造或分支 App
    /// 调用 `LockWorkStation()`；必须由 Windows 登录界面验证，无法自动解锁。
    System, // 构造或分支 System
} // 结束代码块

impl LockMode { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            LockMode::App => "应用锁屏（可自动解锁）", // 匹配分支处理
            LockMode::System => "系统锁屏（Win+L）", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 人脸感知配置。默认值与设计稿一致，老配置缺这一节时自动补齐。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct SenseCfg { // 定义结构体 SenseCfg
    /// 总开关：关闭后不启动采集线程，感知页显示说明卡。
    pub enable: bool, // 字段/参数 enable
    /// 首选摄像头（`"auto"` = 第一个可用设备）。
    pub camera_id: String, // 字段/参数 camera_id
    /// 离开判定阈值（秒）：连续这么久检测不到人脸才进入倒计时。
    pub away_secs: u32, // 字段/参数 away_secs
    /// 单帧丢失宽限（秒），避免 30fps 下抖动即触发。
    pub grace_secs: u32, // 字段/参数 grace_secs
    /// 倒计时结束前的二次宽松确认，防止转头误判。
    pub confirm_second_pass: bool, // 字段/参数 confirm_second_pass
    /// 全屏（视频 / 游戏 / 演示）时不判定离开。
    pub exempt_fullscreen: bool, // 字段/参数 exempt_fullscreen
    /// 键鼠活动续期（秒）：有输入就把离开计时清零。
    pub input_reset_secs: u32, // 字段/参数 input_reset_secs
    /// 离开后按序执行的动作。
    pub lock_actions: Vec<LockAction>, // 字段/参数 lock_actions
    /// 锁屏方式。应用锁屏可自动解除；系统锁屏受安全桌面限制，只能唤醒提示。
    #[serde(default)] // 序列化/反序列化属性
    pub lock_mode: LockMode, // 字段/参数 lock_mode
    /// 回到座位自动解锁：默认解锁应用级全屏锁；系统锁屏只唤醒屏幕。
    pub auto_unlock: bool, // 字段/参数 auto_unlock
    /// 身份验证间隔（秒）：解锁状态下每隔这么久完整核对一次主身份；
    /// 期间采集线程仍会约每秒巡检多张人脸用于陌生人锁定。手动解锁后重新计时。
    #[serde(default = "default_verify_interval")] // 序列化/反序列化属性
    pub verify_interval_secs: u32, // 字段/参数 verify_interval_secs
    /// 连续多少次定时身份验证未通过后立即锁屏。
    #[serde(default = "default_verify_fail_limit")] // 序列化/反序列化属性
    pub verify_fail_limit: u32, // 字段/参数 verify_fail_limit
    /// 人脸之外是否还要求 PIN / 密码。
    pub require_pin: bool, // 字段/参数 require_pin
    /// 画面中没有已录入本人时，检测到未授权人脸会锁定；本人出现仍可解锁。
    pub stranger_lock: bool, // 字段/参数 stranger_lock
    /// 陌生人脸是否存一帧快照（隐私敏感，默认关）。
    pub stranger_snapshot: bool, // 字段/参数 stranger_snapshot
    /// 人脸相似度阈值（余弦相似度，0–1；UI 可调范围 0.30–0.80）。
    pub threshold: f32, // 字段/参数 threshold
    /// 界面阈值调节的主特征模型。识别始终同时使用 128 / 512。
    #[serde(default)] // 序列化/反序列化属性
    pub face_model: FaceModelKind, // 字段/参数 face_model
    /// ArcFace 512 维的独立阈值；与 SFace 的分数分布不同，不能共用。
    #[serde(default = "default_threshold_arcface")] // 序列化/反序列化属性
    pub threshold_arcface: f32, // 字段/参数 threshold_arcface
    /// 活体检测：`auto` | `ir` | `motion` | `off`。
    pub liveness: String, // 字段/参数 liveness
    /// 预览画面是否给人脸打码。
    pub privacy_mask: bool, // 字段/参数 privacy_mask
    /// 授权人脸姓名镜像。真实特征以 `faces/gallery.json` 为唯一来源，
    /// 启动与增删时从本地人脸库同步。
    pub authorized_faces: Vec<String>, // 字段/参数 authorized_faces
    /// 人脸配置版本，仅用于一次性迁移旧默认值。
    #[serde(default)] // 序列化/反序列化属性
    pub sense_rev: u32, // 字段/参数 sense_rev
} // 结束代码块

impl Default for SenseCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            // 摄像头与人脸推理是持续占用 CPU / GPU 的功能，默认关闭，避免
            // 只想换壁纸的用户无意中常驻摄像头和几百 MB 的模型推理。
            enable: false, // 字段/参数 enable
            camera_id: "auto".to_string(), // 字段/参数 camera_id
            away_secs: 30, // 字段/参数 away_secs
            grace_secs: 3, // 字段/参数 grace_secs
            confirm_second_pass: true, // 字段/参数 confirm_second_pass
            exempt_fullscreen: true, // 字段/参数 exempt_fullscreen
            input_reset_secs: 180, // 字段/参数 input_reset_secs
            lock_actions: vec![LockAction::Lock], // 字段/参数 lock_actions
            lock_mode: LockMode::App, // 字段/参数 lock_mode
            auto_unlock: true, // 字段/参数 auto_unlock
            verify_interval_secs: 180, // 字段/参数 verify_interval_secs
            verify_fail_limit: 5, // 字段/参数 verify_fail_limit
            require_pin: false, // 字段/参数 require_pin
            stranger_lock: true, // 字段/参数 stranger_lock
            stranger_snapshot: false, // 字段/参数 stranger_snapshot
            threshold: 0.45, // 字段/参数 threshold
            face_model: FaceModelKind::Sface128, // 字段/参数 face_model
            threshold_arcface: 0.36, // 字段/参数 threshold_arcface
            liveness: "auto".to_string(), // 字段/参数 liveness
            privacy_mask: true, // 字段/参数 privacy_mask
            authorized_faces: Vec::new(), // 字段/参数 authorized_faces
            sense_rev: 2, // 字段/参数 sense_rev
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn default_verify_interval() -> u32 { // 定义函数 default_verify_interval
    180 // 执行语句
} // 结束代码块

fn default_verify_fail_limit() -> u32 { // 定义函数 default_verify_fail_limit
    5 // 执行语句
} // 结束代码块

fn default_threshold_arcface() -> f32 { // 定义函数 default_threshold_arcface
    FaceModelKind::ArcFace512.default_threshold() // 执行语句
} // 结束代码块

impl SenseCfg { // 实现方法或特征
    /// 当前阈值主模型对应的相似度阈值。
    pub fn face_threshold(&self) -> f32 { // 定义公开函数 face_threshold
        self.face_threshold_for(self.face_model) // 调用 face_threshold_for
    } // 结束代码块

    /// 指定模型对应的相似度阈值。双模型同时识别时两个阈值分别生效。
    pub fn face_threshold_for(&self, kind: FaceModelKind) -> f32 { // 定义公开函数 face_threshold_for
        match kind { // 模式匹配分支
            FaceModelKind::Sface128 => self.threshold, // 匹配分支处理
            FaceModelKind::ArcFace512 => self.threshold_arcface, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 写回当前阈值主模型的阈值，不影响另一个模型的设置。
    pub fn set_face_threshold(&mut self, value: f32) { // 定义公开函数 set_face_threshold
        self.set_face_threshold_for(self.face_model, value); // 调用 set_face_threshold_for
    } // 结束代码块

    /// 写回指定模型的阈值，不影响另一个模型的设置。
    pub fn set_face_threshold_for(&mut self, kind: FaceModelKind, value: f32) { // 定义公开函数 set_face_threshold_for
        let (min, max) = kind.threshold_range(); // 解构绑定变量
        let value = if value.is_finite() { // 绑定变量 value
            value.clamp(min, max) // 执行语句
        } else { // 否则分支
            kind.default_threshold() // 执行语句
        }; // 结束代码块
        match kind { // 模式匹配分支
            FaceModelKind::Sface128 => self.threshold = value, // 匹配分支处理
            FaceModelKind::ArcFace512 => self.threshold_arcface = value, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 灯效（Aura）配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct LightingCfg { // 定义结构体 LightingCfg
    /// 效果模式 key（对应 `get_QueryAllDeviceCap` 的 `mode key`）。
    pub mode: u32, // 字段/参数 mode
    /// 颜色 `#RRGGBB`。
    pub color: String, // 字段/参数 color
    /// 亮度 0–100。
    pub brightness: u8, // 字段/参数 brightness
    /// 速度 0–100。
    pub speed: u8, // 字段/参数 speed
    /// 写入前是否先解除独占。
    pub exclusive_on_write: bool, // 字段/参数 exclusive_on_write
    /// 跟随壁纸取色（里程碑）。
    pub sync_with_wallpaper: bool, // 字段/参数 sync_with_wallpaper
    /// 逐设备灯光开关：key 为稳定设备键（`类型#序号`），缺省视为开启。
    #[serde(default)] // 序列化/反序列化属性
    pub devices: BTreeMap<String, bool>, // 字段/参数 devices
} // 结束代码块

impl Default for LightingCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            mode: 1, // 字段/参数 mode
            color: "#2F4BFF".to_string(), // 字段/参数 color
            brightness: 82, // 字段/参数 brightness
            speed: 46, // 字段/参数 speed
            exclusive_on_write: true, // 字段/参数 exclusive_on_write
            sync_with_wallpaper: false, // 字段/参数 sync_with_wallpaper
            devices: BTreeMap::new(), // 字段/参数 devices
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl LightingCfg { // 实现方法或特征
    /// 缺省未写入的设备按「开启」处理，旧配置无需迁移。
    pub fn device_enabled(&self, key: &str) -> bool { // 定义公开函数 device_enabled
        self.devices.get(key).copied().unwrap_or(true) // 执行语句
    } // 结束代码块

    pub fn set_device_enabled(&mut self, key: &str, on: bool) { // 定义公开函数 set_device_enabled
        if on { // 条件判断
            self.devices.remove(key); // 执行语句
        } else { // 否则分支
            self.devices.insert(key.to_string(), false); // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// 至少有一台设备处于熄灭状态。
    pub fn any_device_off(&self) -> bool { // 定义公开函数 any_device_off
        self.devices.values().any(|on| !on) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 风扇曲线上的一个点（温度 °C, 占空比 %）。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)] // 派生常用特征实现
pub struct CurvePoint { // 定义结构体 CurvePoint
    pub temp: u8, // 字段/参数 temp
    pub duty: u8, // 字段/参数 duty
} // 结束代码块

/// Fan Xpert 配置。首版只读：读标定表 + 曲线，编辑只改本地配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct FansCfg { // 定义结构体 FansCfg
    /// 预设名：`silent` | `standard` | `turbo` | `custom`。
    pub preset: String, // 字段/参数 preset
    /// 曲线拐点温度滞回（°C）。
    pub hysteresis_c: u8, // 字段/参数 hysteresis_c
    /// 是否接管控制（需要管理员，默认关）。
    pub takeover: bool, // 字段/参数 takeover
    /// 自定义曲线（温度升序）。
    pub curve: Vec<CurvePoint>, // 字段/参数 curve
} // 结束代码块

impl Default for FansCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            preset: "standard".to_string(), // 字段/参数 preset
            hysteresis_c: 3, // 字段/参数 hysteresis_c
            takeover: false, // 字段/参数 takeover
            curve: vec![ // 字段/参数 curve
                CurvePoint { temp: 20, duty: 22 }, // 构造或分支 CurvePoint
                CurvePoint { temp: 40, duty: 30 }, // 构造或分支 CurvePoint
                CurvePoint { temp: 52, duty: 44 }, // 构造或分支 CurvePoint
                CurvePoint { temp: 64, duty: 62 }, // 构造或分支 CurvePoint
                CurvePoint { temp: 74, duty: 82 }, // 构造或分支 CurvePoint
                CurvePoint { temp: 84, duty: 95 }, // 构造或分支 CurvePoint
                CurvePoint { // 构造或分支 CurvePoint
                    temp: 95, // 字段/参数 temp
                    duty: 100, // 字段/参数 duty
                }, // 结束代码块
            ], // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 键盘改键的目标定义（Evision V2 三元组 + 展示名）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)] // 派生常用特征实现
pub struct KeyBindingCfg { // 定义结构体 KeyBindingCfg
    /// 键值类别：0x10 键盘 HID、0x30 多媒体、0x50 特殊键。
    pub class: u8, // 字段/参数 class
    /// 修饰键位或子类型。
    #[serde(default)] // 序列化/反序列化属性
    pub code: u8, // 字段/参数 code
    /// HID Usage / 多媒体 Usage 低字节。
    #[serde(default)] // 序列化/反序列化属性
    pub code1: u8, // 字段/参数 code1
    /// 界面展示名（只用于显示，不影响写入）。
    #[serde(default)] // 序列化/反序列化属性
    pub label: String, // 字段/参数 label
} // 结束代码块

impl KeyBindingCfg { // 实现方法或特征
    pub fn new(class: u8, code: u8, code1: u8, label: impl Into<String>) -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            class, // 传入或列举 class
            code, // 传入或列举 code
            code1, // 传入或列举 code1
            label: label.into(), // 字段/参数 label
        } // 结束代码块
    } // 结束代码块

    pub fn none() -> Self { // 定义公开函数 none
        Self { // 构造或分支 Self
            class: 0, // 字段/参数 class
            code: 0, // 字段/参数 code
            code1: 0, // 字段/参数 code1
            label: "恢复默认".to_string(), // 字段/参数 label
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 高级键配置：连发（Fire）或组合键（Combination）。
///
/// Evision V2 固件用三元组表达这两类高级键：
/// - 连发：`[0x70, interval_ms, count]`，`count = 255` 表示持续触发；
/// - 组合键：`[0x10, modifiers, key]`，`modifiers` 为 Ctrl/Shift/Alt/Win 位掩码。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)] // 派生常用特征实现
pub struct AdvancedKeyCfg { // 定义结构体 AdvancedKeyCfg
    /// `fire` 或 `combo`。
    pub kind: String, // 字段/参数 kind
    /// 连发间隔（毫秒，1..=254）。
    #[serde(default = "default_fire_interval")] // 序列化/反序列化属性
    pub interval_ms: u8, // 字段/参数 interval_ms
    /// 连发次数（1..=254），255 表示持续触发。
    #[serde(default = "default_fire_count")] // 序列化/反序列化属性
    pub count: u8, // 字段/参数 count
    /// 组合键修饰位：1 Ctrl、2 Shift、4 Alt、8 Win。
    #[serde(default)] // 序列化/反序列化属性
    pub modifiers: u8, // 字段/参数 modifiers
    /// 连发目标键 / 组合键基础键。
    #[serde(default)] // 序列化/反序列化属性
    pub target: KeyBindingCfg, // 字段/参数 target
} // 结束代码块

/// 本地宏编辑；点击「下发宏到键盘」后按 0x2D 数据包写入固件。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)] // 派生常用特征实现
pub struct KeyboardMacroStepCfg { // 定义结构体 KeyboardMacroStepCfg
    pub key: String, // 字段/参数 key
    #[serde(default = "default_macro_delay")] // 序列化/反序列化属性
    pub delay_ms: u16, // 字段/参数 delay_ms
    /// 按住时长（毫秒），固件写入时生成按下 / 抬起两条动作。
    #[serde(default = "default_macro_hold")] // 序列化/反序列化属性
    pub hold_ms: u16, // 字段/参数 hold_ms
} // 结束代码块

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)] // 派生常用特征实现
pub struct KeyboardMacroCfg { // 定义结构体 KeyboardMacroCfg
    pub name: String, // 字段/参数 name
    #[serde(default)] // 序列化/反序列化属性
    pub steps: Vec<KeyboardMacroStepCfg>, // 字段/参数 steps
} // 结束代码块

/// 本机键盘配置文件（灯效 + 按键功能 + 改键 + 高级键 + 点阵屏 + 宏）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)] // 派生常用特征实现
pub struct KeyboardProfileCfg { // 定义结构体 KeyboardProfileCfg
    pub name: String, // 字段/参数 name
    #[serde(default = "default_keyboard_mode")] // 序列化/反序列化属性
    pub lighting_mode: u8, // 字段/参数 lighting_mode
    #[serde(default = "default_keyboard_brightness")] // 序列化/反序列化属性
    pub brightness: u8, // 字段/参数 brightness
    #[serde(default = "default_keyboard_speed")] // 序列化/反序列化属性
    pub speed: u8, // 字段/参数 speed
    #[serde(default = "default_keyboard_color")] // 序列化/反序列化属性
    pub color: String, // 字段/参数 color
    #[serde(default)] // 序列化/反序列化属性
    pub colorful: bool, // 字段/参数 colorful
    #[serde(default)] // 序列化/反序列化属性
    pub win_lock: bool, // 字段/参数 win_lock
    #[serde(default)] // 序列化/反序列化属性
    pub wasd_exchange: bool, // 字段/参数 wasd_exchange
    #[serde(default)] // 序列化/反序列化属性
    pub mac_mode: bool, // 字段/参数 mac_mode
    #[serde(default)] // 序列化/反序列化属性
    pub six_key: bool, // 字段/参数 six_key
    #[serde(default)] // 序列化/反序列化属性
    pub low_latency: bool, // 字段/参数 low_latency
    #[serde(default = "default_keyboard_sleep")] // 序列化/反序列化属性
    pub sleep_time: u32, // 字段/参数 sleep_time
    #[serde(default)] // 序列化/反序列化属性
    pub remaps: BTreeMap<String, KeyBindingCfg>, // 字段/参数 remaps
    #[serde(default)] // 序列化/反序列化属性
    pub advanced: BTreeMap<String, AdvancedKeyCfg>, // 字段/参数 advanced
    #[serde(default)] // 序列化/反序列化属性
    pub macros: Vec<KeyboardMacroCfg>, // 字段/参数 macros
    #[serde(default = "default_dot_mode")] // 序列化/反序列化属性
    pub dot_mode: u8, // 字段/参数 dot_mode
    #[serde(default = "default_dot_brightness")] // 序列化/反序列化属性
    pub dot_brightness: u8, // 字段/参数 dot_brightness
    #[serde(default = "default_dot_speed")] // 序列化/反序列化属性
    pub dot_speed: u8, // 字段/参数 dot_speed
    #[serde(default)] // 序列化/反序列化属性
    pub dot_color_index: u8, // 字段/参数 dot_color_index
    #[serde(default = "default_dot_color")] // 序列化/反序列化属性
    pub dot_color: String, // 字段/参数 dot_color
} // 结束代码块

/// ATK 键盘配置。所有字段都带 `#[serde(default)]`，旧配置可直接加载。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct KeyboardCfg { // 定义结构体 KeyboardCfg
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub enabled: bool, // 字段/参数 enabled
    /// 上次停留的内部页签（lighting / remap / advanced / dot / performance / macro / profile / test）。
    #[serde(default = "default_keyboard_page")] // 序列化/反序列化属性
    pub page: String, // 字段/参数 page
    #[serde(default = "default_keyboard_mode")] // 序列化/反序列化属性
    pub lighting_mode: u8, // 字段/参数 lighting_mode
    #[serde(default = "default_keyboard_brightness")] // 序列化/反序列化属性
    pub brightness: u8, // 字段/参数 brightness
    #[serde(default = "default_keyboard_speed")] // 序列化/反序列化属性
    pub speed: u8, // 字段/参数 speed
    #[serde(default = "default_keyboard_color")] // 序列化/反序列化属性
    pub color: String, // 字段/参数 color
    #[serde(default)] // 序列化/反序列化属性
    pub colorful: bool, // 字段/参数 colorful
    #[serde(default)] // 序列化/反序列化属性
    pub win_lock: bool, // 字段/参数 win_lock
    #[serde(default)] // 序列化/反序列化属性
    pub wasd_exchange: bool, // 字段/参数 wasd_exchange
    #[serde(default)] // 序列化/反序列化属性
    pub mac_mode: bool, // 字段/参数 mac_mode
    #[serde(default)] // 序列化/反序列化属性
    pub six_key: bool, // 字段/参数 six_key
    #[serde(default)] // 序列化/反序列化属性
    pub low_latency: bool, // 字段/参数 low_latency
    /// 睡眠时间（秒，写入固件的 24 位字段）。
    #[serde(default = "default_keyboard_sleep")] // 序列化/反序列化属性
    pub sleep_time: u32, // 字段/参数 sleep_time
    /// 改键：key 为 `base:<index>` / `fn:<index>`。
    #[serde(default)] // 序列化/反序列化属性
    pub remaps: BTreeMap<String, KeyBindingCfg>, // 字段/参数 remaps
    /// 高级键：key 为 `base:<index>`。
    #[serde(default)] // 序列化/反序列化属性
    pub advanced: BTreeMap<String, AdvancedKeyCfg>, // 字段/参数 advanced
    #[serde(default)] // 序列化/反序列化属性
    pub macros: Vec<KeyboardMacroCfg>, // 字段/参数 macros
    /// YOGO75 PRO 点阵屏模式。
    #[serde(default = "default_dot_mode")] // 序列化/反序列化属性
    pub dot_mode: u8, // 字段/参数 dot_mode
    #[serde(default = "default_dot_brightness")] // 序列化/反序列化属性
    pub dot_brightness: u8, // 字段/参数 dot_brightness
    #[serde(default = "default_dot_speed")] // 序列化/反序列化属性
    pub dot_speed: u8, // 字段/参数 dot_speed
    #[serde(default)] // 序列化/反序列化属性
    pub dot_color_index: u8, // 字段/参数 dot_color_index
    #[serde(default = "default_dot_color")] // 序列化/反序列化属性
    pub dot_color: String, // 字段/参数 dot_color
    #[serde(default)] // 序列化/反序列化属性
    pub profiles: Vec<KeyboardProfileCfg>, // 字段/参数 profiles
    #[serde(default)] // 序列化/反序列化属性
    pub active_profile: String, // 字段/参数 active_profile
} // 结束代码块

impl Default for KeyboardCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            enabled: true, // 字段/参数 enabled
            page: "lighting".to_string(), // 字段/参数 page
            lighting_mode: 4, // 字段/参数 lighting_mode
            brightness: 90, // 字段/参数 brightness
            speed: 3, // 字段/参数 speed
            color: "#C8645A".to_string(), // 字段/参数 color
            colorful: false, // 字段/参数 colorful
            win_lock: false, // 字段/参数 win_lock
            wasd_exchange: false, // 字段/参数 wasd_exchange
            mac_mode: false, // 字段/参数 mac_mode
            six_key: false, // 字段/参数 six_key
            low_latency: false, // 字段/参数 low_latency
            sleep_time: 180, // 字段/参数 sleep_time
            remaps: BTreeMap::new(), // 字段/参数 remaps
            advanced: BTreeMap::new(), // 字段/参数 advanced
            macros: Vec::new(), // 字段/参数 macros
            dot_mode: 0, // 字段/参数 dot_mode
            dot_brightness: 75, // 字段/参数 dot_brightness
            dot_speed: 3, // 字段/参数 dot_speed
            dot_color_index: 0, // 字段/参数 dot_color_index
            dot_color: "#FFFFFF".to_string(), // 字段/参数 dot_color
            profiles: Vec::new(), // 字段/参数 profiles
            active_profile: String::new(), // 字段/参数 active_profile
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl KeyboardCfg { // 实现方法或特征
    pub fn remap_key(layer: u8, index: usize) -> String { // 定义公开函数 remap_key
        if layer == 0 { // 条件判断
            format!("base:{index}") // 格式化字符串
        } else { // 否则分支
            format!("fn:{index}") // 格式化字符串
        } // 结束代码块
    } // 结束代码块

    pub fn advanced_key(layer: u8, index: usize) -> String { // 定义公开函数 advanced_key
        if layer == 0 { // 条件判断
            format!("base:{index}") // 格式化字符串
        } else { // 否则分支
            format!("fn:{index}") // 格式化字符串
        } // 结束代码块
    } // 结束代码块

    /// 用当前设置覆盖一份配置文件。
    pub fn save_profile(&mut self, name: &str) { // 定义公开函数 save_profile
        let profile = KeyboardProfileCfg { // 绑定变量 profile
            name: name.trim().to_string(), // 字段/参数 name
            lighting_mode: self.lighting_mode, // 字段/参数 lighting_mode
            brightness: self.brightness, // 字段/参数 brightness
            speed: self.speed, // 字段/参数 speed
            color: self.color.clone(), // 字段/参数 color
            colorful: self.colorful, // 字段/参数 colorful
            win_lock: self.win_lock, // 字段/参数 win_lock
            wasd_exchange: self.wasd_exchange, // 字段/参数 wasd_exchange
            mac_mode: self.mac_mode, // 字段/参数 mac_mode
            six_key: self.six_key, // 字段/参数 six_key
            low_latency: self.low_latency, // 字段/参数 low_latency
            sleep_time: self.sleep_time, // 字段/参数 sleep_time
            remaps: self.remaps.clone(), // 字段/参数 remaps
            advanced: self.advanced.clone(), // 字段/参数 advanced
            macros: self.macros.clone(), // 字段/参数 macros
            dot_mode: self.dot_mode, // 字段/参数 dot_mode
            dot_brightness: self.dot_brightness, // 字段/参数 dot_brightness
            dot_speed: self.dot_speed, // 字段/参数 dot_speed
            dot_color_index: self.dot_color_index, // 字段/参数 dot_color_index
            dot_color: self.dot_color.clone(), // 字段/参数 dot_color
        }; // 结束代码块
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name == profile.name) { // 模式匹配条件分支
            *existing = profile; // 赋值 *existing
        } else { // 否则分支
            self.profiles.push(profile); // 执行语句
        } // 结束代码块
        self.active_profile = name.trim().to_string(); // 赋值 self.active_profile
    } // 结束代码块

    /// 读取一份配置文件到当前设置。
    pub fn load_profile(&mut self, name: &str) -> bool { // 定义公开函数 load_profile
        let Some(p) = self.profiles.iter().find(|p| p.name == name).cloned() else { // 绑定变量 Some
            return false; // 返回结果
        }; // 结束代码块
        self.lighting_mode = p.lighting_mode; // 赋值 self.lighting_mode
        self.brightness = p.brightness; // 赋值 self.brightness
        self.speed = p.speed; // 赋值 self.speed
        self.color = p.color; // 赋值 self.color
        self.colorful = p.colorful; // 赋值 self.colorful
        self.win_lock = p.win_lock; // 赋值 self.win_lock
        self.wasd_exchange = p.wasd_exchange; // 赋值 self.wasd_exchange
        self.mac_mode = p.mac_mode; // 赋值 self.mac_mode
        self.six_key = p.six_key; // 赋值 self.six_key
        self.low_latency = p.low_latency; // 赋值 self.low_latency
        self.sleep_time = p.sleep_time; // 赋值 self.sleep_time
        self.remaps = p.remaps; // 赋值 self.remaps
        self.advanced = p.advanced; // 赋值 self.advanced
        self.macros = p.macros; // 赋值 self.macros
        self.dot_mode = p.dot_mode; // 赋值 self.dot_mode
        self.dot_brightness = p.dot_brightness; // 赋值 self.dot_brightness
        self.dot_speed = p.dot_speed; // 赋值 self.dot_speed
        self.dot_color_index = p.dot_color_index; // 赋值 self.dot_color_index
        self.dot_color = p.dot_color; // 赋值 self.dot_color
        self.active_profile = p.name; // 赋值 self.active_profile
        true // 布尔常量值
    } // 结束代码块
} // 结束代码块

/// 本机鼠标配置快照（官方「配置」菜单的本地副本）。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)] // 派生常用特征实现
pub struct MouseProfileCfg { // 定义结构体 MouseProfileCfg
    pub name: String, // 字段/参数 name
    #[serde(default = "default_mouse_dpi")] // 序列化/反序列化属性
    pub dpi: Vec<u16>, // 字段/参数 dpi
    #[serde(default = "default_mouse_dpi_enabled")] // 序列化/反序列化属性
    pub dpi_enabled: Vec<bool>, // 字段/参数 dpi_enabled
    #[serde(default = "default_mouse_colors")] // 序列化/反序列化属性
    pub colors: Vec<String>, // 字段/参数 colors
    #[serde(default = "default_mouse_lighting_mode")] // 序列化/反序列化属性
    pub lighting_mode: u8, // 字段/参数 lighting_mode
    #[serde(default = "default_mouse_lighting_slider")] // 序列化/反序列化属性
    pub lighting_slider: u8, // 字段/参数 lighting_slider
    #[serde(default = "default_mouse_report_rate")] // 序列化/反序列化属性
    pub report_rate: u8, // 字段/参数 report_rate
    #[serde(default = "default_mouse_xy")] // 序列化/反序列化属性
    pub xy: [u8; 2], // 字段/参数 xy
    #[serde(default = "default_mouse_matrix")] // 序列化/反序列化属性
    pub matrix: Vec<[u8; 4]>, // 字段/参数 matrix
    #[serde(default = "default_mouse_cursor_speed")] // 序列化/反序列化属性
    pub cursor_speed: u8, // 字段/参数 cursor_speed
    #[serde(default = "default_mouse_double_click")] // 序列化/反序列化属性
    pub double_click_ms: u16, // 字段/参数 double_click_ms
    #[serde(default = "default_mouse_scroll_lines")] // 序列化/反序列化属性
    pub scroll_lines: u16, // 字段/参数 scroll_lines
} // 结束代码块

/// 达尔优 EM915 鼠标配置。所有字段都带 `#[serde(default)]`，旧配置可直接加载。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct MouseCfg { // 定义结构体 MouseCfg
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub enabled: bool, // 字段/参数 enabled
    /// 上次停留的内部页签（dpi / lighting / performance / keys / profile）。
    #[serde(default = "default_mouse_page")] // 序列化/反序列化属性
    pub page: String, // 字段/参数 page
    /// 8 个 DPI 档位；官方 UI 展示前 6 个，后 2 个保留为 250 / 关闭。
    #[serde(default = "default_mouse_dpi")] // 序列化/反序列化属性
    pub dpi: Vec<u16>, // 字段/参数 dpi
    #[serde(default = "default_mouse_dpi_enabled")] // 序列化/反序列化属性
    pub dpi_enabled: Vec<bool>, // 字段/参数 dpi_enabled
    /// 6 个档位颜色（`#RRGGBB`）。
    #[serde(default = "default_mouse_colors")] // 序列化/反序列化属性
    pub colors: Vec<String>, // 字段/参数 colors
    /// 1 常亮 / 2 呼吸 / 3 霓虹 / 4 指动。
    #[serde(default = "default_mouse_lighting_mode")] // 序列化/反序列化属性
    pub lighting_mode: u8, // 字段/参数 lighting_mode
    /// 五档滑杆下标 0..4。
    #[serde(default = "default_mouse_lighting_slider")] // 序列化/反序列化属性
    pub lighting_slider: u8, // 字段/参数 lighting_slider
    /// 回报率代码：1=1000Hz、2=500Hz、4=250Hz、8=125Hz。
    #[serde(default = "default_mouse_report_rate")] // 序列化/反序列化属性
    pub report_rate: u8, // 字段/参数 report_rate
    /// X/Y 原始灵敏度（20..200）。
    #[serde(default = "default_mouse_xy")] // 序列化/反序列化属性
    pub xy: [u8; 2], // 字段/参数 xy
    /// 16 项按键矩阵；前 7 项对应官方「按键 1..7」。
    #[serde(default = "default_mouse_matrix")] // 序列化/反序列化属性
    pub matrix: Vec<[u8; 4]>, // 字段/参数 matrix
    /// Windows 指针速度（1..20）。
    #[serde(default = "default_mouse_cursor_speed")] // 序列化/反序列化属性
    pub cursor_speed: u8, // 字段/参数 cursor_speed
    /// Windows 双击速度（毫秒）。
    #[serde(default = "default_mouse_double_click")] // 序列化/反序列化属性
    pub double_click_ms: u16, // 字段/参数 double_click_ms
    /// Windows 滚轮行数；0 表示「一次滚动一屏」。
    #[serde(default = "default_mouse_scroll_lines")] // 序列化/反序列化属性
    pub scroll_lines: u16, // 字段/参数 scroll_lines
    #[serde(default)] // 序列化/反序列化属性
    pub profiles: Vec<MouseProfileCfg>, // 字段/参数 profiles
    #[serde(default)] // 序列化/反序列化属性
    pub active_profile: String, // 字段/参数 active_profile
} // 结束代码块

impl Default for MouseCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            enabled: true, // 字段/参数 enabled
            page: default_mouse_page(), // 字段/参数 page
            dpi: default_mouse_dpi(), // 字段/参数 dpi
            dpi_enabled: default_mouse_dpi_enabled(), // 字段/参数 dpi_enabled
            colors: default_mouse_colors(), // 字段/参数 colors
            lighting_mode: default_mouse_lighting_mode(), // 字段/参数 lighting_mode
            lighting_slider: default_mouse_lighting_slider(), // 字段/参数 lighting_slider
            report_rate: default_mouse_report_rate(), // 字段/参数 report_rate
            xy: default_mouse_xy(), // 字段/参数 xy
            matrix: default_mouse_matrix(), // 字段/参数 matrix
            cursor_speed: default_mouse_cursor_speed(), // 字段/参数 cursor_speed
            double_click_ms: default_mouse_double_click(), // 字段/参数 double_click_ms
            scroll_lines: default_mouse_scroll_lines(), // 字段/参数 scroll_lines
            profiles: Vec::new(), // 字段/参数 profiles
            active_profile: String::new(), // 字段/参数 active_profile
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl MouseCfg { // 实现方法或特征
    /// 补齐到 8 个 DPI 值（旧配置或手改 JSON 缺项时使用）。
    pub fn dpi8(&self) -> [u16; 8] { // 定义公开函数 dpi8
        let defaults = default_mouse_dpi(); // 绑定变量 defaults
        let mut out = [250u16; 8]; // 声明可变变量 out
        for (i, slot) in out.iter_mut().enumerate() { // 遍历循环
            *slot = self.dpi.get(i).copied().unwrap_or(defaults[i]); // 赋值 *slot
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn dpi_enabled8(&self) -> [bool; 8] { // 定义公开函数 dpi_enabled8
        let defaults = default_mouse_dpi_enabled(); // 绑定变量 defaults
        let mut out = [false; 8]; // 声明可变变量 out
        for (i, slot) in out.iter_mut().enumerate() { // 遍历循环
            *slot = self.dpi_enabled.get(i).copied().unwrap_or(defaults[i]); // 赋值 *slot
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    pub fn color_rgb(&self, index: usize) -> [u8; 3] { // 定义公开函数 color_rgb
        let hex = self // 绑定变量 hex
            .colors // 调用方法 colors
            .get(index) // 调用方法 get
            .map(String::as_str) // 映射转换值
            .unwrap_or("#000000"); // 调用方法 unwrap_or
        crate::util::parse_hex_rgb(hex) // 字段/参数 crate
    } // 结束代码块

    pub fn matrix16(&self) -> Vec<[u8; 4]> { // 定义公开函数 matrix16
        let defaults = default_mouse_matrix(); // 绑定变量 defaults
        (0..16) // 执行语句
            .map(|i| self.matrix.get(i).copied().unwrap_or(defaults[i])) // 映射转换值
            .collect() // 收集为集合
    } // 结束代码块

    /// 用当前设置覆盖一份本地配置。
    pub fn save_profile(&mut self, name: &str) { // 定义公开函数 save_profile
        let profile = MouseProfileCfg { // 绑定变量 profile
            name: name.trim().to_string(), // 字段/参数 name
            dpi: self.dpi.clone(), // 字段/参数 dpi
            dpi_enabled: self.dpi_enabled.clone(), // 字段/参数 dpi_enabled
            colors: self.colors.clone(), // 字段/参数 colors
            lighting_mode: self.lighting_mode, // 字段/参数 lighting_mode
            lighting_slider: self.lighting_slider, // 字段/参数 lighting_slider
            report_rate: self.report_rate, // 字段/参数 report_rate
            xy: self.xy, // 字段/参数 xy
            matrix: self.matrix.clone(), // 字段/参数 matrix
            cursor_speed: self.cursor_speed, // 字段/参数 cursor_speed
            double_click_ms: self.double_click_ms, // 字段/参数 double_click_ms
            scroll_lines: self.scroll_lines, // 字段/参数 scroll_lines
        }; // 结束代码块
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name == profile.name) { // 模式匹配条件分支
            *existing = profile; // 赋值 *existing
        } else { // 否则分支
            self.profiles.push(profile); // 执行语句
        } // 结束代码块
        self.active_profile = name.trim().to_string(); // 赋值 self.active_profile
    } // 结束代码块

    /// 读取一份本地配置到当前设置。
    pub fn load_profile(&mut self, name: &str) -> bool { // 定义公开函数 load_profile
        let Some(p) = self.profiles.iter().find(|p| p.name == name).cloned() else { // 绑定变量 Some
            return false; // 返回结果
        }; // 结束代码块
        self.dpi = p.dpi; // 赋值 self.dpi
        self.dpi_enabled = p.dpi_enabled; // 赋值 self.dpi_enabled
        self.colors = p.colors; // 赋值 self.colors
        self.lighting_mode = p.lighting_mode; // 赋值 self.lighting_mode
        self.lighting_slider = p.lighting_slider; // 赋值 self.lighting_slider
        self.report_rate = p.report_rate; // 赋值 self.report_rate
        self.xy = p.xy; // 赋值 self.xy
        self.matrix = p.matrix; // 赋值 self.matrix
        self.cursor_speed = p.cursor_speed; // 赋值 self.cursor_speed
        self.double_click_ms = p.double_click_ms; // 赋值 self.double_click_ms
        self.scroll_lines = p.scroll_lines; // 赋值 self.scroll_lines
        self.active_profile = p.name; // 赋值 self.active_profile
        true // 布尔常量值
    } // 结束代码块
} // 结束代码块

/// 华硕硬件域配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct ArmouryCfg { // 定义结构体 ArmouryCfg
    /// 总开关：未检测到 Aura 服务时页面显示说明卡而不是报错。
    pub enabled: bool, // 字段/参数 enabled
    /// 轮询间隔（毫秒）。硬件 IO 只在后台线程按此频率采样。
    pub poll_ms: u64, // 字段/参数 poll_ms
    pub lighting: LightingCfg, // 字段/参数 lighting
    pub fans: FansCfg, // 字段/参数 fans
    #[serde(default)] // 序列化/反序列化属性
    pub keyboard: KeyboardCfg, // 字段/参数 keyboard
    #[serde(default)] // 序列化/反序列化属性
    pub mouse: MouseCfg, // 字段/参数 mouse
    #[serde(default)] // 序列化/反序列化属性
    pub adu_guard: AduGuardCfg, // 字段/参数 adu_guard
} // 结束代码块

/// 华硕 `ADU.exe`（ASUS DriverHub）句柄泄漏监控与自动清理配置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct AduGuardCfg { // 定义结构体 AduGuardCfg
    /// 是否开启后台监控（托盘隐藏时仍低开销巡检）。
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub enabled: bool, // 字段/参数 enabled
    /// 触发自动强制结束的句柄阈值（默认 5000）。
    #[serde(default = "default_adu_handle_threshold")] // 序列化/反序列化属性
    pub handle_threshold: u32, // 字段/参数 handle_threshold
    /// 后台巡检间隔（秒，范围 3..=300，默认 10 秒）。
    #[serde(default = "default_adu_poll_secs")] // 序列化/反序列化属性
    pub poll_secs: u64, // 字段/参数 poll_secs
    /// 检测到句柄泄漏时是否自动强制结束 `ADU.exe`。
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub auto_kill: bool, // 字段/参数 auto_kill
} // 结束代码块

fn default_adu_handle_threshold() -> u32 { // 定义函数 default_adu_handle_threshold
    5000 // 执行语句
} // 结束代码块

fn default_adu_poll_secs() -> u64 { // 定义函数 default_adu_poll_secs
    10 // 执行语句
} // 结束代码块

impl Default for AduGuardCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            enabled: true, // 字段/参数 enabled
            handle_threshold: default_adu_handle_threshold(), // 字段/参数 handle_threshold
            poll_secs: default_adu_poll_secs(), // 字段/参数 poll_secs
            auto_kill: true, // 字段/参数 auto_kill
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl Default for ArmouryCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            enabled: true, // 字段/参数 enabled
            poll_ms: 1000, // 字段/参数 poll_ms
            lighting: LightingCfg::default(), // 字段/参数 lighting
            fans: FansCfg::default(), // 字段/参数 fans
            keyboard: KeyboardCfg::default(), // 字段/参数 keyboard
            mouse: MouseCfg::default(), // 字段/参数 mouse
            adu_guard: AduGuardCfg::default(), // 字段/参数 adu_guard
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 音乐 / 视频播放器的持久化设置。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct MediaCfg { // 定义结构体 MediaCfg
    /// 音乐库扫描目录（可多个，递归）。
    #[serde(default)] // 序列化/反序列化属性
    pub music_dirs: Vec<PathBuf>, // 字段/参数 music_dirs
    /// 视频库扫描目录（可多个，递归）。
    #[serde(default)] // 序列化/反序列化属性
    pub video_dirs: Vec<PathBuf>, // 字段/参数 video_dirs
    /// 旧版统一音量 0–130：仅用于迁移，新配置写入 `music_volume` / `video_volume`。
    #[serde(default)] // 序列化/反序列化属性
    pub volume: Option<f64>, // 字段/参数 volume
    /// 旧版统一列表循环：仅用于迁移，新配置写入 `music_repeat` / `video_repeat`。
    #[serde(default)] // 序列化/反序列化属性
    pub repeat: Option<bool>, // 字段/参数 repeat
    /// 音乐播放器音量 0–130，默认 80。
    #[serde(default = "default_volume")] // 序列化/反序列化属性
    pub music_volume: f64, // 字段/参数 music_volume
    /// 视频播放器音量 0–130，默认 80。
    #[serde(default = "default_volume")] // 序列化/反序列化属性
    pub video_volume: f64, // 字段/参数 video_volume
    /// 音乐库（在线音乐）播放器音量 0–130，默认 80；与本地音乐播放器分开。
    #[serde(default = "default_volume")] // 序列化/反序列化属性
    pub library_volume: f64, // 字段/参数 library_volume
    /// 音乐列表循环：播完最后一首回到第一首。
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub music_repeat: bool, // 字段/参数 music_repeat
    /// 视频列表循环：播完最后一段回到第一段。
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub video_repeat: bool, // 字段/参数 video_repeat
    /// 音乐库列表循环：播完最后一首回到第一首。
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub library_repeat: bool, // 字段/参数 library_repeat
} // 结束代码块

impl Default for MediaCfg { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            music_dirs: Vec::new(), // 字段/参数 music_dirs
            video_dirs: Vec::new(), // 字段/参数 video_dirs
            volume: None, // 字段/参数 volume
            repeat: None, // 字段/参数 repeat
            music_volume: 80.0, // 字段/参数 music_volume
            video_volume: 80.0, // 字段/参数 video_volume
            library_volume: 80.0, // 字段/参数 library_volume
            music_repeat: true, // 字段/参数 music_repeat
            video_repeat: true, // 字段/参数 video_repeat
            library_repeat: true, // 字段/参数 library_repeat
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl MediaCfg { // 实现方法或特征
    /// 旧配置只有统一的 `volume` / `repeat`：读取时迁移到音乐与视频两份设置，
    /// 避免升级后音量 / 循环状态凭空丢失。
    pub fn migrate_legacy(&mut self) { // 定义公开函数 migrate_legacy
        if let Some(v) = self.volume.take() { // 模式匹配条件分支
            if v.is_finite() { // 条件判断
                let v = v.clamp(0.0, 130.0); // 绑定变量 v
                self.music_volume = v; // 赋值 self.music_volume
                self.video_volume = v; // 赋值 self.video_volume
                self.library_volume = v; // 赋值 self.library_volume
            } // 结束代码块
        } // 结束代码块
        if let Some(r) = self.repeat.take() { // 模式匹配条件分支
            self.music_repeat = r; // 赋值 self.music_repeat
            self.video_repeat = r; // 赋值 self.video_repeat
        } // 结束代码块
    } // 结束代码块

    pub fn volume_for(&self, kind: crate::contracts::media::Kind) -> f64 { // 定义公开函数 volume_for
        match kind { // 模式匹配分支
            crate::contracts::media::Kind::Audio => self.music_volume, // 匹配分支处理
            crate::contracts::media::Kind::Video => self.video_volume, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn set_volume_for(&mut self, kind: crate::contracts::media::Kind, volume: f64) { // 定义公开函数 set_volume_for
        let volume = volume.clamp(0.0, 130.0); // 绑定变量 volume
        match kind { // 模式匹配分支
            crate::contracts::media::Kind::Audio => self.music_volume = volume, // 匹配分支处理
            crate::contracts::media::Kind::Video => self.video_volume = volume, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn repeat_for(&self, kind: crate::contracts::media::Kind) -> bool { // 定义公开函数 repeat_for
        match kind { // 模式匹配分支
            crate::contracts::media::Kind::Audio => self.music_repeat, // 匹配分支处理
            crate::contracts::media::Kind::Video => self.video_repeat, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn set_repeat_for(&mut self, kind: crate::contracts::media::Kind, repeat: bool) { // 定义公开函数 set_repeat_for
        match kind { // 模式匹配分支
            crate::contracts::media::Kind::Audio => self.music_repeat = repeat, // 匹配分支处理
            crate::contracts::media::Kind::Video => self.video_repeat = repeat, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn library_volume(&self) -> f64 { // 定义公开函数 library_volume
        self.library_volume // 执行语句
    } // 结束代码块

    pub fn set_library_volume(&mut self, volume: f64) { // 定义公开函数 set_library_volume
        self.library_volume = volume.clamp(0.0, 130.0); // 赋值 self.library_volume
    } // 结束代码块

    pub fn library_repeat(&self) -> bool { // 定义公开函数 library_repeat
        self.library_repeat // 执行语句
    } // 结束代码块
} // 结束代码块

fn default_volume() -> f64 { // 定义函数 default_volume
    80.0 // 执行语句
} // 结束代码块

#[derive(Serialize, Deserialize, Clone, Debug)] // 语句
pub struct Config { // 定义结构体 Config
    // 结构体 Config
    pub folder: Option<PathBuf>, // 字段 folder
    pub recursive: bool,         // 字段 recursive
    pub mode: Mode,              // 字段 mode
    pub interval_secs: u64,      // 字段 interval_secs
    pub shuffle: bool,           // 字段 shuffle
    pub fit: Fit,                // 字段 fit
    /// 0 = light, 1 = dark（中文说明）
    pub theme: usize, // 字段 theme
    pub last_path: Option<PathBuf>, // 字段 last_path
    pub running: bool,           // 字段 running
    pub search: String,          // 字段 search
    /// Launch the app automatically at login (Windows Run key / LaunchAgent / autostart .desktop).（中文说明：启动、运行）
    #[serde(default)] // 语句
    pub autostart: bool, // 字段 autostart
    /// Hide to the system tray on close (continues running) instead of exiting.（中文说明：关闭）
    #[serde(default = "default_true")] // 语句
    pub close_to_background: bool, // 字段 close_to_background
    /// Album keys the user has collapsed in the library view.（中文说明）
    #[serde(default)] // 语句
    pub collapsed_folders: BTreeSet<String>, // 字段 collapsed_folders
    /// Whether the left navigation sidebar is hidden.（中文说明）
    #[serde(default)] // 语句
    pub sidebar_hidden: bool, // 字段 sidebar_hidden
    /// Online daily wallpaper (Bing) auto-fetch + set on launch/day.（中文说明：设置、拉取）
    #[serde(default)] // 语句
    pub daily_online: bool, // 字段 daily_online
    /// When fetching an online wallpaper, also apply it to the desktop.（中文说明：应用）
    #[serde(default = "default_true")] // 语句
    pub online_auto_set: bool, // 字段 online_auto_set
    /// Local "了解有关此图片信息" feedback counters.
    #[serde(default)] // 语句
    pub online_likes: i64, // 字段 online_likes
    #[serde(default)] // 语句
    pub online_dislikes: i64, // 字段 online_dislikes
    /// Last date (YYYYMMDD) an online daily wallpaper was applied (for daily rotation).（中文说明）
    #[serde(default)] // 语句
    pub last_online_date: String, // 字段 last_online_date
    /// Only load wallpaper-grade images (≥1280×720, landscape) into the library.（中文说明：加载）
    #[serde(default = "default_true")] // 语句
    pub wallpaper_only: bool, // 字段 wallpaper_only
    /// Explicit slideshow playlist (absolute paths, from the library and/or the（中文说明：列出、路径）
    /// online daily wallpaper). Empty means "cycle through the whole library".（中文说明）
    #[serde(default)] // 语句
    pub slideshow: Vec<PathBuf>, // 字段 slideshow
    /// 网上壁纸库：旧版「上次使用的站点 key」；汇总查询后不再使用，仅保留兼容。
    #[serde(default)] // 语句
    pub web_source_key: String, // 字段 web_source_key
    /// 网上壁纸库：浏览大类（false = 静态壁纸，true = 动态壁纸）。
    #[serde(default)] // 语句
    pub web_dynamic: bool, // 字段 web_dynamic
    /// 网上壁纸库：清晰度筛选（全部 / 4K / 1080P）。
    #[serde(default)] // 序列化/反序列化属性
    pub web_resolution: WebResFilter, // 字段/参数 web_resolution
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
    #[serde(default)] // 序列化/反序列化属性
    pub sense: SenseCfg, // 字段/参数 sense
    /// 华硕硬件（Aura 灯效 / Fan Xpert / 设备与控制面板）。
    #[serde(default)] // 序列化/反序列化属性
    pub armoury: ArmouryCfg, // 字段/参数 armoury
    /// 音乐 / 视频播放器（媒体库目录、音量、循环）。
    #[serde(default)] // 序列化/反序列化属性
    pub media: MediaCfg, // 字段/参数 media
    /// 侧栏与底栏扩展功能分区显示开关（壁纸 / 音乐 / 视频始终显示）。
    #[serde(default)]
    pub sections: SectionVisibilityCfg,
    /// 界面皮肤：`aurora`（星雾玻璃，默认）/ `classic`（旧版平面皮肤）。
    #[serde(default = "default_ui_style")] // 序列化/反序列化属性
    pub ui_style: String, // 字段/参数 ui_style
    /// 玻璃质感：`high` / `standard` / `off`。低配机器可降到 standard 或 off。
    #[serde(default = "default_glass_quality")] // 序列化/反序列化属性
    pub glass_quality: String, // 字段/参数 glass_quality
    /// 减少界面动效（尊重晕动症 / 远程桌面场景）。
    #[serde(default)] // 序列化/反序列化属性
    pub reduce_motion: bool, // 字段/参数 reduce_motion
    /// Windows 11：尝试启用 DWM Mica / Acrylic 系统材质；失败自动回退。
    #[serde(default)] // 序列化/反序列化属性
    pub window_material: bool, // 字段/参数 window_material
    /// Windows 动态壁纸播放后端（默认 Media Foundation + DirectComposition，失败自动回退 mpv）。
    #[serde(default)] // 序列化/反序列化属性
    pub live_backend: LiveBackend, // 字段/参数 live_backend
    /// Windows 动态壁纸显卡偏好（仅 Media Foundation 后端生效）。
    #[serde(default)] // 序列化/反序列化属性
    pub live_gpu: LiveGpuMode, // 字段/参数 live_gpu
    /// Windows 动态壁纸在桌面被窗口完全遮挡时自动暂停播放。
    #[serde(default = "default_true")] // 序列化/反序列化属性
    pub live_pause_on_occluded: bool, // 字段/参数 live_pause_on_occluded
} // 块结束

/// 侧栏与底栏扩展功能分区显示开关（壁纸 / 音乐 / 视频始终显示）。
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionVisibilityCfg {
    #[serde(default = "default_true")]
    pub hardware: bool,
    #[serde(default = "default_true")]
    pub sense: bool,
    #[serde(default = "default_true")]
    pub remote: bool,
}

impl Default for SectionVisibilityCfg {
    fn default() -> Self {
        Self {
            hardware: true,
            sense: true,
            remote: true,
        }
    }
}

impl SectionVisibilityCfg {
    pub fn is_visible(self, section: crate::tab::Section) -> bool {
        match section {
            crate::tab::Section::Wallpaper
            | crate::tab::Section::Music
            | crate::tab::Section::Video => true,
            crate::tab::Section::Hardware => self.hardware,
            crate::tab::Section::Sense => self.sense,
            crate::tab::Section::Remote => self.remote,
        }
    }
}

/// Windows 动态壁纸播放后端。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)] // 派生常用特征实现
pub enum LiveBackend { // 定义枚举 LiveBackend
    /// Windows 原生 Media Foundation (`IMFMediaEngineEx`) + DirectComposition（低占用，推荐）。
    #[default] // 标记默认枚举分支
    MediaFoundation, // 构造或分支 MediaFoundation
    /// 外部 `mpv.exe --wid` 播放器（格式兼容性更广）。
    Mpv, // 构造或分支 Mpv
} // 结束代码块

impl LiveBackend { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            LiveBackend::MediaFoundation => "Media Foundation（推荐）", // 匹配分支处理
            LiveBackend::Mpv => "mpv", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// Windows 动态壁纸 GPU 选择模式（Media Foundation 后端）。
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)] // 派生常用特征实现
pub enum LiveGpuMode { // 定义枚举 LiveGpuMode
    /// 优先选择高性能独立显卡（`DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE`）。
    #[default] // 标记默认枚举分支
    HighPerformance, // 构造或分支 HighPerformance
    /// 优先选择节能核显（`DXGI_GPU_PREFERENCE_MINIMUM_POWER`）。
    PowerSaving, // 构造或分支 PowerSaving
    /// 交给系统默认选择（`DXGI_GPU_PREFERENCE_UNSPECIFIED`）。
    Auto, // 构造或分支 Auto
} // 结束代码块

impl LiveGpuMode { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            LiveGpuMode::HighPerformance => "独显 (高性能)", // 匹配分支处理
            LiveGpuMode::PowerSaving => "核显 (节能)", // 匹配分支处理
            LiveGpuMode::Auto => "系统自动", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn default_ui_style() -> String { // 定义函数 default_ui_style
    "aurora".to_string() // 执行语句
} // 结束代码块

fn default_glass_quality() -> String { // 定义函数 default_glass_quality
    "high".to_string() // 执行语句
} // 结束代码块

fn default_true() -> bool { // 定义函数 default_true
    // 函数 default_true
    true // 语句
} // 块结束

fn default_keyboard_page() -> String { // 定义函数 default_keyboard_page
    "lighting".to_string() // 执行语句
} // 结束代码块

fn default_keyboard_mode() -> u8 { // 定义函数 default_keyboard_mode
    4 // 执行语句
} // 结束代码块

fn default_keyboard_brightness() -> u8 { // 定义函数 default_keyboard_brightness
    90 // 执行语句
} // 结束代码块

fn default_keyboard_speed() -> u8 { // 定义函数 default_keyboard_speed
    3 // 执行语句
} // 结束代码块

fn default_keyboard_color() -> String { // 定义函数 default_keyboard_color
    "#C8645A".to_string() // 执行语句
} // 结束代码块

fn default_dot_color() -> String { // 定义函数 default_dot_color
    "#FFFFFF".to_string() // 执行语句
} // 结束代码块

fn default_keyboard_sleep() -> u32 { // 定义函数 default_keyboard_sleep
    180 // 执行语句
} // 结束代码块

fn default_mouse_page() -> String { // 定义函数 default_mouse_page
    "dpi".to_string() // 执行语句
} // 结束代码块

fn default_mouse_dpi() -> Vec<u16> { // 定义函数 default_mouse_dpi
    vec![500, 1000, 2000, 3000, 4000, 6000, 250, 250] // 执行语句
} // 结束代码块

fn default_mouse_dpi_enabled() -> Vec<bool> { // 定义函数 default_mouse_dpi_enabled
    vec![true, true, true, true, true, true, false, false] // 执行语句
} // 结束代码块

fn default_mouse_colors() -> Vec<String> { // 定义函数 default_mouse_colors
    vec![ // 执行语句
        "#FF0000".to_string(), // 执行语句
        "#0000FF".to_string(), // 执行语句
        "#00FF00".to_string(), // 执行语句
        "#FFFF00".to_string(), // 执行语句
        "#00FFFF".to_string(), // 执行语句
        "#FF00FF".to_string(), // 执行语句
    ] // 结束代码块
} // 结束代码块

fn default_mouse_lighting_mode() -> u8 { // 定义函数 default_mouse_lighting_mode
    2 // 执行语句
} // 结束代码块

fn default_mouse_lighting_slider() -> u8 { // 定义函数 default_mouse_lighting_slider
    4 // 执行语句
} // 结束代码块

fn default_mouse_report_rate() -> u8 { // 定义函数 default_mouse_report_rate
    2 // 执行语句
} // 结束代码块

fn default_mouse_xy() -> [u8; 2] { // 定义函数 default_mouse_xy
    [100, 100] // 执行语句
} // 结束代码块

fn default_mouse_matrix() -> Vec<[u8; 4]> { // 定义函数 default_mouse_matrix
    vec![ // 执行语句
        [0x01, 0x00, 0xF0, 0x00], // 执行语句
        [0x01, 0x00, 0xF1, 0x00], // 执行语句
        [0x01, 0x00, 0xF2, 0x00], // 执行语句
        [0x01, 0x00, 0xF4, 0x00], // 执行语句
        [0x01, 0x00, 0xF3, 0x00], // 执行语句
        [0x07, 0x00, 0x01, 0x00], // 执行语句
        [0x07, 0x00, 0x02, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x00, 0x00, 0x00, 0x00], // 执行语句
        [0x04, 0x00, 0x01, 0x00], // 执行语句
        [0x04, 0x00, 0x02, 0x00], // 执行语句
    ] // 结束代码块
} // 结束代码块

fn default_mouse_cursor_speed() -> u8 { // 定义函数 default_mouse_cursor_speed
    10 // 执行语句
} // 结束代码块

fn default_mouse_double_click() -> u16 { // 定义函数 default_mouse_double_click
    500 // 执行语句
} // 结束代码块

fn default_mouse_scroll_lines() -> u16 { // 定义函数 default_mouse_scroll_lines
    3 // 执行语句
} // 结束代码块

fn default_macro_delay() -> u16 { // 定义函数 default_macro_delay
    30 // 执行语句
} // 结束代码块

fn default_macro_hold() -> u16 { // 定义函数 default_macro_hold
    30 // 执行语句
} // 结束代码块

fn default_fire_interval() -> u8 { // 定义函数 default_fire_interval
    50 // 执行语句
} // 结束代码块

fn default_fire_count() -> u8 { // 定义函数 default_fire_count
    10 // 执行语句
} // 结束代码块

fn default_dot_mode() -> u8 { // 定义函数 default_dot_mode
    0 // 执行语句
} // 结束代码块

fn default_dot_brightness() -> u8 { // 定义函数 default_dot_brightness
    75 // 执行语句
} // 结束代码块

fn default_dot_speed() -> u8 { // 定义函数 default_dot_speed
    3 // 执行语句
} // 结束代码块

impl Default for Config { // 实现方法或特征
    // 实现
    fn default() -> Self { // 定义函数 default
        // 函数 default
        Self { // 构造或分支 Self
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
            web_resolution: WebResFilter::All, // 字段/参数 web_resolution
            web_category: 0,             // 字段 web_category
            web_query: String::new(),    // 字段 web_query
            web_search_active: false,    // 字段 web_search_active
            web_only_fav: false,         // 字段 web_only_fav
            web_favorites: Vec::new(),   // 字段 web_favorites
            report_enabled: true,        // 字段 report_enabled
            report_token: String::new(), // 字段 report_token
            sense: SenseCfg::default(), // 字段/参数 sense
            armoury: ArmouryCfg::default(), // 字段/参数 armoury
            media: MediaCfg::default(), // 字段/参数 media
            sections: SectionVisibilityCfg::default(),
            ui_style: default_ui_style(), // 字段/参数 ui_style
            glass_quality: default_glass_quality(), // 字段/参数 glass_quality
            reduce_motion: false, // 字段/参数 reduce_motion
            window_material: false, // 字段/参数 window_material
            live_backend: LiveBackend::default(), // 字段/参数 live_backend
            live_gpu: LiveGpuMode::default(), // 字段/参数 live_gpu
            live_pause_on_occluded: true, // 字段/参数 live_pause_on_occluded
        } // 块结束
    } // 块结束
} // 块结束

pub fn home() -> PathBuf { // 定义公开函数 home
    // 函数 home
    #[cfg(target_os = "android")] // 语句
    { // 开始代码块
        // 语句
        // Android 没有 HOME：以应用私有目录作为「主目录」，让「另存图片」等
        // 依赖 home() 的路径落到可写位置。
        if let Some(dir) = crate::paths::custom_data_dir() { // 模式匹配条件分支
            // 条件分支
            return dir; // 返回
        } // 块结束
    } // 块结束
    env::var_os("HOME") // 调用 var_os
        .or_else(|| env::var_os("USERPROFILE")) // 语句
        .map(PathBuf::from) // 语句
        .unwrap_or_else(|| PathBuf::from(".")) // 语句
} // 块结束

pub fn config_dir() -> PathBuf { // 定义公开函数 config_dir
    // 函数 config_dir
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        if let Some(a) = env::var_os("APPDATA") { // 模式匹配条件分支
            // 条件分支
            return PathBuf::from(a).join("wallpaper-rs"); // 返回
        } // 块结束
        home().join("wallpaper-rs") // 调用 home
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    { // 开始代码块
        // 语句
        home() // 调用 home
            .join("Library") // 调用方法 join
            .join("Application Support") // 调用方法 join
            .join("wallpaper-rs") // 调用 home
    } // 块结束
    #[cfg(target_os = "android")] // 语句
    { // 开始代码块
        // 语句
        // Android 无 HOME/XDG 惯例目录：改用应用私有目录
        // （`/data/user/0/<pkg>/files`），否则配置与缓存不可写。
        if let Some(dir) = crate::paths::custom_data_dir() { // 模式匹配条件分支
            // 条件分支
            return dir.join("wallpaper-rs"); // 返回
        } // 块结束
        home().join(".config").join("wallpaper-rs") // 调用 home
    } // 块结束
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 语句
    { // 开始代码块
        // 语句
        env::var_os("XDG_CONFIG_HOME") // 调用 var_os
            .map(PathBuf::from) // 语句
            .unwrap_or_else(|| home().join(".config")) // 语句
            .join("wallpaper-rs") // 语句
    } // 块结束
} // 块结束

pub fn config_path() -> PathBuf { // 定义公开函数 config_path
    // 函数 config_path
    config_dir().join("config.json") // 调用 config_dir
} // 块结束

/// 读取 `config.json` 后统一做旧字段迁移，保证 `load()` 与 `.bak` 回退都走同一条路径。
fn parse_and_migrate(p: &std::path::Path) -> Option<Config> { // 定义函数 parse_and_migrate
    let mut c: Config = std::fs::read_to_string(p) // 声明可变变量 c
        .ok() // 调用方法 ok
        .and_then(|s| serde_json::from_str(&s).ok())?; // 映射转换值
    c.media.migrate_legacy(); // 执行语句
    c.sense.threshold = if c.sense.threshold.is_finite() { // 赋值 c.sense.threshold
        c.sense.threshold.clamp(0.30, 0.80) // 执行语句
    } else { // 否则分支
        SenseCfg::default().threshold // 执行语句
    }; // 结束代码块
    c.sense.threshold_arcface = if c.sense.threshold_arcface.is_finite() { // 赋值 c.sense.threshold_arc...
        c.sense.threshold_arcface.clamp(0.20, 0.65) // 执行语句
    } else { // 否则分支
        default_threshold_arcface() // 调用 default_threshold_arcface
    }; // 结束代码块
    if c.sense.sense_rev < 2 { // 条件判断
        // 旧版默认 0.50 对侧脸 / 夜间偏严，首次升级时收敛到 0.45；
        // 用户之后主动调过的值会带上 sense_rev=2，不再被覆盖。
        if (c.sense.threshold - 0.50).abs() < 1e-4 { // 条件判断
            c.sense.threshold = 0.45; // 赋值 c.sense.threshold
        } // 结束代码块
        c.sense.sense_rev = 2; // 赋值 c.sense.sense_rev
    } // 结束代码块
    c.sense.verify_interval_secs = c.sense.verify_interval_secs.clamp(60, 3600); // 赋值 c.sense.verify_interv...
    c.sense.verify_fail_limit = c.sense.verify_fail_limit.clamp(1, 20); // 赋值 c.sense.verify_fail_l...
    Some(c) // 构造有值选项
} // 结束代码块

impl Config { // 实现方法或特征
    // 实现
    pub fn load() -> Self { // 定义公开函数 load
        // 函数 load
        // Prefer the live file; fall back to the last-known-good backup if the（中文说明：文件）
        // live file is missing or was left corrupt by an interrupted write.（中文说明：文件）
        parse_and_migrate(&config_path()) // 调用 parse_and_migrate
            .or_else(|| parse_and_migrate(&config_path().with_extension("json.bak"))) // 调用方法 or_else
            .unwrap_or_default() // 语句
    } // 块结束

    pub fn save(&self) { // 定义公开函数 save
        // 函数 save
        let _ = std::fs::create_dir_all(config_dir()); // 变量 _
        let Ok(s) = serde_json::to_string_pretty(self) else { // 绑定变量 Ok
            // 变量 Ok
            return; // 返回
        }; // 块结束
        let path = config_path(); // 变量 path
                                  // Roll the current good file to `.bak` before overwriting.（中文说明：文件）
        if path.exists() { // 条件判断
            // 条件分支
            let _ = std::fs::copy(&path, path.with_extension("json.bak")); // 变量 _
        } // 块结束
          // Atomic write: temp file in the same dir, then rename over the target.（中文说明：文件）
        let tmp = path.with_extension("json.tmp"); // 变量 tmp
        if std::fs::write(&tmp, s.as_bytes()).is_ok() { // 条件判断
            // 条件分支
            if std::fs::rename(&tmp, &path).is_err() { // 条件判断
                // 条件分支
                let _ = std::fs::remove_file(&tmp); // 变量 _
            } // 块结束
        } // 块结束
    } // 块结束
} // 块结束

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    /// A config written by an older version must still load, keeping the user's（中文说明：配置、版本）
    /// data and filling new fields with defaults. Legacy `oled_*` / `shift_*`（中文说明）
    /// keys from removed features are simply ignored (serde skips unknown keys).（中文说明）
    #[test] // 语句
    fn legacy_config_loads_with_defaults() { // 定义函数 legacy_config_loads_with_defaults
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
                                                                                 // Newer fields fall back to defaults.（中文说明）
        assert!(c.close_to_background); // 语句
        assert!(!c.autostart); // 语句
    } // 块结束

    #[test] // 语句
    fn unknown_fields_are_ignored() { // 定义函数 unknown_fields_are_ignored
        // 函数 unknown_fields_are_ignored
        let with_extra = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"","future_field":123}"#; // 语句
        let c: Config = serde_json::from_str(with_extra).expect("unknown fields tolerated"); // 变量 c
        assert_eq!(c.mode, Mode::Fixed); // 语句
    } // 块结束

    /// 老配置没有 `sense` / `armoury` 节：必须补默认值，且默认值与设计稿一致。
    #[test] // 单元测试用例标记
    fn sense_and_armoury_defaults_for_legacy_config() { // 定义函数 sense_and_armoury_defaults_for_legacy_config
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":""}"#; // 执行语句
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse"); // 绑定变量 c
        assert!(!c.sense.enable); // 断言校验结果
        assert_eq!(c.sense.away_secs, 30); // 断言校验结果
        assert_eq!(c.sense.verify_interval_secs, 180); // 断言校验结果
        assert_eq!(c.sense.verify_fail_limit, 5); // 断言校验结果
        assert!((c.sense.threshold - 0.45).abs() < f32::EPSILON); // 断言校验结果
        assert_eq!(c.sense.face_model, FaceModelKind::Sface128); // 断言校验结果
        assert!((c.sense.threshold_arcface - 0.36).abs() < f32::EPSILON); // 断言校验结果
        assert_eq!(c.sense.lock_actions, vec![LockAction::Lock]); // 断言校验结果
        assert!(!c.sense.require_pin); // 断言校验结果
        assert!(c.armoury.enabled); // 断言校验结果
        assert_eq!(c.armoury.poll_ms, 1000); // 断言校验结果
        assert_eq!(c.armoury.fans.curve.len(), 7); // 断言校验结果
        assert_eq!(c.armoury.lighting.mode, 1); // 断言校验结果
        assert!(c.armoury.lighting.exclusive_on_write); // 断言校验结果
    } // 结束代码块

    /// 新增的节必须能原样往返，避免 UI 改了却不落盘。
    #[test] // 单元测试用例标记
    fn sense_and_armoury_roundtrip() { // 定义函数 sense_and_armoury_roundtrip
        let mut c = Config::default(); // 声明可变变量 c
        c.sense.away_secs = 180; // 赋值 c.sense.away_secs
        c.sense.verify_interval_secs = 300; // 赋值 c.sense.verify_interv...
        c.sense.verify_fail_limit = 10; // 赋值 c.sense.verify_fail_l...
        c.sense.face_model = FaceModelKind::ArcFace512; // 赋值 c.sense.face_model
        c.sense.threshold_arcface = 0.40; // 赋值 c.sense.threshold_arc...
        c.sense.lock_actions = vec![LockAction::MonitorOff, LockAction::Lock]; // 赋值 c.sense.lock_actions
        c.armoury.lighting.color = "#F2557A".to_string(); // 赋值 c.armoury.lighting.color
        c.armoury // 执行语句
            .lighting // 调用方法 lighting
            .set_device_enabled("AddressableStrip#1", false); // 调用方法 set_device_enabled
        c.armoury.fans.preset = "turbo".to_string(); // 赋值 c.armoury.fans.preset
        let s = serde_json::to_string(&c).expect("serialize"); // 绑定变量 s
        let back: Config = serde_json::from_str(&s).expect("deserialize"); // 绑定变量 back
        assert_eq!(back.sense.away_secs, 180); // 断言校验结果
        assert_eq!(back.sense.verify_interval_secs, 300); // 断言校验结果
        assert_eq!(back.sense.verify_fail_limit, 10); // 断言校验结果
        assert_eq!(back.sense.face_model, FaceModelKind::ArcFace512); // 断言校验结果
        assert!((back.sense.threshold_arcface - 0.40).abs() < f32::EPSILON); // 断言校验结果
        assert!((back.sense.face_threshold() - 0.40).abs() < f32::EPSILON); // 断言校验结果
        assert_eq!(back.sense.lock_actions.len(), 2); // 断言校验结果
        assert_eq!(back.armoury.lighting.color, "#F2557A"); // 断言校验结果
        assert_eq!(back.armoury.fans.preset, "turbo"); // 断言校验结果
        assert!(!back.armoury.lighting.device_enabled("AddressableStrip#1")); // 断言校验结果
        assert!(back.armoury.lighting.device_enabled("Mainboard_Master#0")); // 断言校验结果
    } // 结束代码块

    /// 旧配置没有 `keyboard` 节：ArmouryCfg 必须补默认值而不是拒绝加载。
    #[test] // 单元测试用例标记
    fn legacy_config_without_keyboard_gets_keyboard_defaults() { // 定义函数 legacy_config_without_keyboard_gets_keyboard_defaults
        let legacy = r##"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "armoury":{"enabled":true,"poll_ms":1000,
                "lighting":{"mode":1,"color":"#2F4BFF","brightness":82,"speed":46,
                    "exclusive_on_write":true,"sync_with_wallpaper":false},
                "fans":{"preset":"standard","hysteresis_c":3,"takeover":false,"curve":[]}}}"##; // 执行语句
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse"); // 绑定变量 c
        let kb = &c.armoury.keyboard; // 绑定变量 kb
        assert!(kb.enabled); // 断言校验结果
        assert_eq!(kb.page, "lighting"); // 断言校验结果
        assert_eq!(kb.lighting_mode, 4); // 断言校验结果
        assert_eq!(kb.brightness, 90); // 断言校验结果
        assert_eq!(kb.speed, 3); // 断言校验结果
        assert_eq!(kb.color, "#C8645A"); // 断言校验结果
        assert_eq!(kb.sleep_time, 180); // 断言校验结果
        assert_eq!(kb.dot_mode, 0); // 断言校验结果
        assert_eq!(kb.dot_brightness, 75); // 断言校验结果
        assert_eq!(kb.dot_speed, 3); // 断言校验结果
        assert_eq!(kb.dot_color, "#FFFFFF"); // 断言校验结果
        assert!(kb.remaps.is_empty()); // 断言校验结果
        assert!(kb.advanced.is_empty()); // 断言校验结果
        assert!(kb.profiles.is_empty()); // 断言校验结果
    } // 结束代码块

    /// 键盘灯效 / 性能 / 改键 / 高级键 / 点阵屏 / 宏 / 本机配置必须完整往返。
    #[test] // 单元测试用例标记
    fn keyboard_settings_roundtrip() { // 定义函数 keyboard_settings_roundtrip
        let mut c = Config::default(); // 声明可变变量 c
        c.armoury.keyboard.lighting_mode = 9; // 赋值 c.armoury.keyboard.li...
        c.armoury.keyboard.brightness = 60; // 赋值 c.armoury.keyboard.br...
        c.armoury.keyboard.speed = 2; // 赋值 c.armoury.keyboard.speed
        c.armoury.keyboard.color = "#112233".to_string(); // 赋值 c.armoury.keyboard.color
        c.armoury.keyboard.colorful = true; // 赋值 c.armoury.keyboard.co...
        c.armoury.keyboard.win_lock = true; // 赋值 c.armoury.keyboard.wi...
        c.armoury.keyboard.wasd_exchange = true; // 赋值 c.armoury.keyboard.wa...
        c.armoury.keyboard.mac_mode = true; // 赋值 c.armoury.keyboard.ma...
        c.armoury.keyboard.six_key = true; // 赋值 c.armoury.keyboard.si...
        c.armoury.keyboard.low_latency = true; // 赋值 c.armoury.keyboard.lo...
        c.armoury.keyboard.sleep_time = 300; // 赋值 c.armoury.keyboard.sl...
        c.armoury.keyboard.remaps.insert( // 执行语句
            KeyboardCfg::remap_key(0, 10), // 执行语句
            KeyBindingCfg::new(0x10, 0, 0x1E, "A"), // 执行语句
        ); // 执行语句
        c.armoury.keyboard.remaps.insert( // 执行语句
            KeyboardCfg::remap_key(1, 12), // 执行语句
            KeyBindingCfg::new(0x30, 0xE2, 0x00, "静音"), // 执行语句
        ); // 执行语句
        c.armoury.keyboard.advanced.insert( // 执行语句
            KeyboardCfg::advanced_key(0, 10), // 执行语句
            AdvancedKeyCfg { // 构造或分支 AdvancedKeyCfg
                kind: "fire".to_string(), // 字段/参数 kind
                interval_ms: 40, // 字段/参数 interval_ms
                count: 255, // 字段/参数 count
                modifiers: 0, // 字段/参数 modifiers
                target: KeyBindingCfg::none(), // 字段/参数 target
            }, // 结束代码块
        ); // 执行语句
        c.armoury.keyboard.macros.push(KeyboardMacroCfg { // 执行语句
            name: "连招".to_string(), // 字段/参数 name
            steps: vec![ // 字段/参数 steps
                KeyboardMacroStepCfg { // 构造或分支 KeyboardMacroStepCfg
                    key: "A".to_string(), // 字段/参数 key
                    delay_ms: 30, // 字段/参数 delay_ms
                    hold_ms: 30, // 字段/参数 hold_ms
                }, // 结束代码块
                KeyboardMacroStepCfg { // 构造或分支 KeyboardMacroStepCfg
                    key: "Enter".to_string(), // 字段/参数 key
                    delay_ms: 120, // 字段/参数 delay_ms
                    hold_ms: 40, // 字段/参数 hold_ms
                }, // 结束代码块
            ], // 结束代码块
        }); // 结束代码块
        c.armoury.keyboard.dot_mode = 12; // 赋值 c.armoury.keyboard.do...
        c.armoury.keyboard.dot_brightness = 120; // 赋值 c.armoury.keyboard.do...
        c.armoury.keyboard.dot_speed = 5; // 赋值 c.armoury.keyboard.do...
        c.armoury.keyboard.dot_color_index = 3; // 赋值 c.armoury.keyboard.do...
        c.armoury.keyboard.dot_color = "#33CCFF".to_string(); // 赋值 c.armoury.keyboard.do...
        c.armoury.keyboard.save_profile("夜战"); // 执行语句

        let s = serde_json::to_string(&c).expect("serialize"); // 绑定变量 s
        let back: Config = serde_json::from_str(&s).expect("deserialize"); // 绑定变量 back
        let kb = &back.armoury.keyboard; // 绑定变量 kb
        assert_eq!(kb.lighting_mode, 9); // 断言校验结果
        assert_eq!(kb.brightness, 60); // 断言校验结果
        assert_eq!(kb.speed, 2); // 断言校验结果
        assert_eq!(kb.color, "#112233"); // 断言校验结果
        assert!(kb.colorful && kb.win_lock && kb.wasd_exchange && kb.mac_mode); // 断言校验结果
        assert!(kb.six_key && kb.low_latency); // 断言校验结果
        assert_eq!(kb.sleep_time, 300); // 断言校验结果
        let base = kb.remaps.get("base:10").expect("base remap"); // 绑定变量 base
        assert_eq!((base.class, base.code, base.code1), (0x10, 0, 0x1E)); // 断言校验结果
        assert_eq!(base.label, "A"); // 断言校验结果
        let fn_key = kb.remaps.get("fn:12").expect("fn remap"); // 绑定变量 fn_key
        assert_eq!( // 断言校验结果
            (fn_key.class, fn_key.code, fn_key.code1), // 执行语句
            (0x30, 0xE2, 0x00) // 执行语句
        ); // 执行语句
        let fire = kb.advanced.get("base:10").expect("advanced fire"); // 绑定变量 fire
        assert_eq!(fire.kind, "fire"); // 断言校验结果
        assert_eq!((fire.interval_ms, fire.count), (40, 255)); // 断言校验结果
        assert_eq!(kb.macros.len(), 1); // 断言校验结果
        assert_eq!(kb.macros[0].steps.len(), 2); // 断言校验结果
        assert_eq!(kb.macros[0].steps[1].hold_ms, 40); // 断言校验结果
        assert_eq!(kb.dot_mode, 12); // 断言校验结果
        assert_eq!(kb.dot_brightness, 120); // 断言校验结果
        assert_eq!(kb.dot_speed, 5); // 断言校验结果
        assert_eq!(kb.dot_color_index, 3); // 断言校验结果
        assert_eq!(kb.dot_color, "#33CCFF"); // 断言校验结果
        assert_eq!(kb.profiles.len(), 1); // 断言校验结果
        assert_eq!(kb.profiles[0].name, "夜战"); // 断言校验结果
        assert_eq!(kb.profiles[0].sleep_time, 300); // 断言校验结果
        assert_eq!(kb.active_profile, "夜战"); // 断言校验结果
    } // 结束代码块

    /// 本机配置的保存 / 读取必须覆盖灯效、性能、改键与宏。
    #[test] // 单元测试用例标记
    fn keyboard_profile_save_and_load() { // 定义函数 keyboard_profile_save_and_load
        let mut kb = KeyboardCfg::default(); // 声明可变变量 kb
        kb.lighting_mode = 12; // 赋值 kb.lighting_mode
        kb.brightness = 45; // 赋值 kb.brightness
        kb.speed = 1; // 赋值 kb.speed
        kb.color = "#AABBCC".to_string(); // 赋值 kb.color
        kb.sleep_time = 600; // 赋值 kb.sleep_time
        kb.win_lock = true; // 赋值 kb.win_lock
        kb.remaps.insert( // 执行语句
            KeyboardCfg::remap_key(0, 20), // 执行语句
            KeyBindingCfg::new(0x10, 0, 0x04, "A"), // 执行语句
        ); // 执行语句
        kb.advanced.insert( // 执行语句
            KeyboardCfg::advanced_key(0, 20), // 执行语句
            AdvancedKeyCfg { // 构造或分支 AdvancedKeyCfg
                kind: "combo".to_string(), // 字段/参数 kind
                interval_ms: 50, // 字段/参数 interval_ms
                count: 10, // 字段/参数 count
                modifiers: 0x03, // 字段/参数 modifiers
                target: KeyBindingCfg::new(0x10, 0, 0x04, "A"), // 字段/参数 target
            }, // 结束代码块
        ); // 执行语句
        kb.macros.push(KeyboardMacroCfg { // 执行语句
            name: "宏 A".to_string(), // 字段/参数 name
            steps: vec![KeyboardMacroStepCfg { // 字段/参数 steps
                key: "B".to_string(), // 字段/参数 key
                delay_ms: 10, // 字段/参数 delay_ms
                hold_ms: 30, // 字段/参数 hold_ms
            }], // 执行语句
        }); // 结束代码块
        kb.dot_mode = 8; // 赋值 kb.dot_mode
        kb.dot_brightness = 200; // 赋值 kb.dot_brightness
        kb.dot_speed = 2; // 赋值 kb.dot_speed
        kb.dot_color = "#FF8800".to_string(); // 赋值 kb.dot_color
        kb.save_profile("办公"); // 执行语句
        assert_eq!(kb.profiles.len(), 1); // 断言校验结果

        kb.lighting_mode = 0; // 赋值 kb.lighting_mode
        kb.brightness = 10; // 赋值 kb.brightness
        kb.color = "#000000".to_string(); // 赋值 kb.color
        kb.sleep_time = 60; // 赋值 kb.sleep_time
        kb.win_lock = false; // 赋值 kb.win_lock
        kb.remaps.clear(); // 执行语句
        kb.advanced.clear(); // 执行语句
        kb.macros.clear(); // 执行语句
        kb.dot_mode = 0; // 赋值 kb.dot_mode
        kb.dot_brightness = 0; // 赋值 kb.dot_brightness
        kb.dot_speed = 0; // 赋值 kb.dot_speed
        kb.dot_color = "#000000".to_string(); // 赋值 kb.dot_color
        assert!(kb.load_profile("办公")); // 断言校验结果
        assert_eq!(kb.lighting_mode, 12); // 断言校验结果
        assert_eq!(kb.brightness, 45); // 断言校验结果
        assert_eq!(kb.speed, 1); // 断言校验结果
        assert_eq!(kb.color, "#AABBCC"); // 断言校验结果
        assert_eq!(kb.sleep_time, 600); // 断言校验结果
        assert!(kb.win_lock); // 断言校验结果
        assert_eq!(kb.remaps.len(), 1); // 断言校验结果
        assert_eq!(kb.advanced.len(), 1); // 断言校验结果
        assert_eq!(kb.advanced.get("base:20").unwrap().modifiers, 0x03); // 断言校验结果
        assert_eq!(kb.macros.len(), 1); // 断言校验结果
        assert_eq!(kb.dot_mode, 8); // 断言校验结果
        assert_eq!(kb.dot_brightness, 200); // 断言校验结果
        assert_eq!(kb.dot_speed, 2); // 断言校验结果
        assert_eq!(kb.dot_color, "#FF8800"); // 断言校验结果
        assert_eq!(kb.active_profile, "办公"); // 断言校验结果
        assert!(!kb.load_profile("不存在")); // 断言校验结果
    } // 结束代码块

    /// 旧配置没有 `mouse` 节：ArmouryCfg 必须补默认值而不是拒绝加载。
    #[test] // 单元测试用例标记
    fn legacy_config_without_mouse_gets_mouse_defaults() { // 定义函数 legacy_config_without_mouse_gets_mouse_defaults
        let legacy = r##"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "armoury":{"enabled":true,"poll_ms":1000,
                "lighting":{"mode":1,"color":"#2F4BFF","brightness":82,"speed":46,
                    "exclusive_on_write":true,"sync_with_wallpaper":false},
                "fans":{"preset":"standard","hysteresis_c":3,"takeover":false,"curve":[]}}}"##; // 执行语句
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse"); // 绑定变量 c
        let mouse = &c.armoury.mouse; // 绑定变量 mouse
        assert!(mouse.enabled); // 断言校验结果
        assert_eq!(mouse.page, "dpi"); // 断言校验结果
        assert_eq!(mouse.dpi8(), [500, 1000, 2000, 3000, 4000, 6000, 250, 250]); // 断言校验结果
        assert_eq!( // 断言校验结果
            mouse.dpi_enabled8(), // 执行语句
            [true, true, true, true, true, true, false, false] // 执行语句
        ); // 执行语句
        assert_eq!(mouse.colors[0], "#FF0000"); // 断言校验结果
        assert_eq!(mouse.lighting_mode, 2); // 断言校验结果
        assert_eq!(mouse.lighting_slider, 4); // 断言校验结果
        assert_eq!(mouse.report_rate, 2); // 断言校验结果
        assert_eq!(mouse.xy, [100, 100]); // 断言校验结果
        assert_eq!(mouse.matrix.len(), 16); // 断言校验结果
        assert!(mouse.profiles.is_empty()); // 断言校验结果
    } // 结束代码块

    /// 鼠标设置必须完整往返。
    #[test] // 单元测试用例标记
    fn mouse_settings_roundtrip() { // 定义函数 mouse_settings_roundtrip
        let mut c = Config::default(); // 声明可变变量 c
        c.armoury.mouse.dpi = vec![400, 800, 1600, 3200, 6400, 9600, 250, 250]; // 赋值 c.armoury.mouse.dpi
        c.armoury.mouse.dpi_enabled = vec![true, true, true, true, true, false, false, false]; // 赋值 c.armoury.mouse.dpi_e...
        c.armoury.mouse.colors[0] = "#112233".to_string(); // 赋值 c.armoury.mouse.color...
        c.armoury.mouse.lighting_mode = 3; // 赋值 c.armoury.mouse.light...
        c.armoury.mouse.lighting_slider = 2; // 赋值 c.armoury.mouse.light...
        c.armoury.mouse.report_rate = 1; // 赋值 c.armoury.mouse.repor...
        c.armoury.mouse.xy = [140, 160]; // 赋值 c.armoury.mouse.xy
        c.armoury.mouse.matrix[6] = [0x00, 0x00, 0x04, 0x00]; // 赋值 c.armoury.mouse.matri...
        c.armoury.mouse.cursor_speed = 12; // 赋值 c.armoury.mouse.curso...
        c.armoury.mouse.double_click_ms = 350; // 赋值 c.armoury.mouse.doubl...
        c.armoury.mouse.scroll_lines = 0; // 赋值 c.armoury.mouse.scrol...
        c.armoury.mouse.save_profile("射击"); // 执行语句

        let s = serde_json::to_string(&c).expect("serialize"); // 绑定变量 s
        let back: Config = serde_json::from_str(&s).expect("deserialize"); // 绑定变量 back
        let m = &back.armoury.mouse; // 绑定变量 m
        assert_eq!(m.dpi, vec![400, 800, 1600, 3200, 6400, 9600, 250, 250]); // 断言校验结果
        assert_eq!(m.dpi_enabled[5], false); // 断言校验结果
        assert_eq!(m.colors[0], "#112233"); // 断言校验结果
        assert_eq!(m.lighting_mode, 3); // 断言校验结果
        assert_eq!(m.lighting_slider, 2); // 断言校验结果
        assert_eq!(m.report_rate, 1); // 断言校验结果
        assert_eq!(m.xy, [140, 160]); // 断言校验结果
        assert_eq!(m.matrix[6], [0x00, 0x00, 0x04, 0x00]); // 断言校验结果
        assert_eq!(m.cursor_speed, 12); // 断言校验结果
        assert_eq!(m.double_click_ms, 350); // 断言校验结果
        assert_eq!(m.scroll_lines, 0); // 断言校验结果
        assert_eq!(m.profiles.len(), 1); // 断言校验结果
        assert_eq!(m.profiles[0].name, "射击"); // 断言校验结果
        assert_eq!(m.active_profile, "射击"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn mouse_profile_save_and_load() { // 定义函数 mouse_profile_save_and_load
        let mut m = MouseCfg::default(); // 声明可变变量 m
        m.dpi[0] = 800; // 赋值 m.dpi[0]
        m.lighting_mode = 1; // 赋值 m.lighting_mode
        m.report_rate = 4; // 赋值 m.report_rate
        m.xy = [80, 120]; // 赋值 m.xy
        m.matrix[0] = [0x00, 0x00, 0x05, 0x00]; // 赋值 m.matrix[0]
        m.cursor_speed = 6; // 赋值 m.cursor_speed
        m.save_profile("办公"); // 执行语句
        assert_eq!(m.profiles.len(), 1); // 断言校验结果

        m.dpi[0] = 500; // 赋值 m.dpi[0]
        m.lighting_mode = 4; // 赋值 m.lighting_mode
        m.report_rate = 8; // 赋值 m.report_rate
        m.xy = [100, 100]; // 赋值 m.xy
        m.matrix[0] = [0x01, 0x00, 0xF0, 0x00]; // 赋值 m.matrix[0]
        assert!(m.load_profile("办公")); // 断言校验结果
        assert_eq!(m.dpi[0], 800); // 断言校验结果
        assert_eq!(m.lighting_mode, 1); // 断言校验结果
        assert_eq!(m.report_rate, 4); // 断言校验结果
        assert_eq!(m.xy, [80, 120]); // 断言校验结果
        assert_eq!(m.matrix[0], [0x00, 0x00, 0x05, 0x00]); // 断言校验结果
        assert_eq!(m.cursor_speed, 6); // 断言校验结果
        assert_eq!(m.active_profile, "办公"); // 断言校验结果
        assert!(!m.load_profile("不存在")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn legacy_face_threshold_migrates_once() { // 定义函数 legacy_face_threshold_migrates_once
        let dir = std::env::temp_dir().join(format!("wp_cfg_face_{}", std::process::id())); // 绑定变量 dir
        std::fs::create_dir_all(&dir).unwrap(); // 字段/参数 std
        let path = dir.join("config.json"); // 绑定变量 path
        let mut c = Config::default(); // 声明可变变量 c
        c.sense.threshold = 0.50; // 赋值 c.sense.threshold
        c.sense.sense_rev = 0; // 赋值 c.sense.sense_rev
        std::fs::write(&path, serde_json::to_string(&c).unwrap()).unwrap(); // 字段/参数 std
        let migrated = parse_and_migrate(&path).expect("migrate"); // 绑定变量 migrated
        assert!((migrated.sense.threshold - 0.45).abs() < 1e-6); // 断言校验结果
        assert_eq!(migrated.sense.sense_rev, 2); // 断言校验结果

        // 用户主动调过的 0.55 不能被“默认值迁移”覆盖。
        c.sense.threshold = 0.55; // 赋值 c.sense.threshold
        std::fs::write(&path, serde_json::to_string(&c).unwrap()).unwrap(); // 字段/参数 std
        let kept = parse_and_migrate(&path).expect("migrate"); // 绑定变量 kept
        assert!((kept.sense.threshold - 0.55).abs() < 1e-6); // 断言校验结果
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn switching_model_keeps_independent_thresholds() { // 定义函数 switching_model_keeps_independent_thresholds
        let mut c = SenseCfg::default(); // 声明可变变量 c
        c.threshold = 0.47; // 赋值 c.threshold
        c.threshold_arcface = 0.33; // 赋值 c.threshold_arcface
        assert!((c.face_threshold() - 0.47).abs() < f32::EPSILON); // 断言校验结果
        c.face_model = FaceModelKind::ArcFace512; // 赋值 c.face_model
        assert!((c.face_threshold() - 0.33).abs() < f32::EPSILON); // 断言校验结果
        c.set_face_threshold(0.90); // 执行语句
        assert!((c.threshold_arcface - 0.65).abs() < f32::EPSILON); // 断言校验结果
        c.face_model = FaceModelKind::Sface128; // 赋值 c.face_model
        assert!((c.face_threshold() - 0.47).abs() < f32::EPSILON); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn legacy_lighting_defaults_to_all_devices_on() { // 定义函数 legacy_lighting_defaults_to_all_devices_on
        let legacy = r##"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "armoury":{"enabled":true,"poll_ms":1000,
                "lighting":{"mode":1,"color":"#2F4BFF","brightness":82,"speed":46,
                    "exclusive_on_write":true,"sync_with_wallpaper":false},
                "fans":{"preset":"standard","hysteresis_c":3,"takeover":false,"curve":[]}}}"##; // 执行语句
        let c: Config = serde_json::from_str(legacy).expect("legacy lighting config should parse"); // 绑定变量 c
        assert!(c.armoury.lighting.device_enabled("Mainboard_Master#0")); // 断言校验结果
        assert!(c.armoury.lighting.device_enabled("AddressableStrip#2")); // 断言校验结果
    } // 结束代码块

    /// 旧配置只有统一的 `volume` / `repeat`：加载时必须迁移到音乐与视频两份设置。
    /// 这里直接验证迁移函数（`load()` 也走同一路径）。
    #[test] // 单元测试用例标记
    fn legacy_media_volume_and_repeat_migrate_to_both_sections() { // 定义函数 legacy_media_volume_and_repeat_migrate_to_both_sections
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "media":{"volume":37.0,"repeat":false}}"#; // 执行语句
        let mut c: Config = serde_json::from_str(legacy).expect("legacy media config should parse"); // 声明可变变量 c
        c.media.migrate_legacy(); // 执行语句
        assert_eq!(c.media.music_volume, 37.0); // 断言校验结果
        assert_eq!(c.media.video_volume, 37.0); // 断言校验结果
        assert!(!c.media.music_repeat); // 断言校验结果
        assert!(!c.media.video_repeat); // 断言校验结果
        // 迁移后旧字段被清空，再次保存不会继续携带它。
        assert!(c.media.volume.is_none()); // 断言校验结果
        assert!(c.media.repeat.is_none()); // 断言校验结果
    } // 结束代码块

    /// 新配置里音乐 / 视频音量互相独立，各自往返不串值。
    #[test] // 单元测试用例标记
    fn media_volumes_are_independent_per_section() { // 定义函数 media_volumes_are_independent_per_section
        let mut c = Config::default(); // 声明可变变量 c
        c.media // 执行语句
            .set_volume_for(crate::contracts::media::Kind::Audio, 25.0); // 调用方法 set_volume_for
        c.media // 执行语句
            .set_volume_for(crate::contracts::media::Kind::Video, 95.0); // 调用方法 set_volume_for
        c.media // 执行语句
            .set_repeat_for(crate::contracts::media::Kind::Audio, true); // 调用方法 set_repeat_for
        c.media // 执行语句
            .set_repeat_for(crate::contracts::media::Kind::Video, false); // 调用方法 set_repeat_for
        let s = serde_json::to_string(&c).expect("serialize"); // 绑定变量 s
        let back: Config = serde_json::from_str(&s).expect("deserialize"); // 绑定变量 back
        assert_eq!( // 断言校验结果
            back.media // 执行语句
                .volume_for(crate::contracts::media::Kind::Audio), // 调用方法 volume_for
            25.0 // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            back.media // 执行语句
                .volume_for(crate::contracts::media::Kind::Video), // 调用方法 volume_for
            95.0 // 执行语句
        ); // 执行语句
        assert!(back // 断言校验结果
            .media // 调用方法 media
            .repeat_for(crate::contracts::media::Kind::Audio)); // 调用方法 repeat_for
        assert!(!back // 断言校验结果
            .media // 调用方法 media
            .repeat_for(crate::contracts::media::Kind::Video)); // 调用方法 repeat_for
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn web_resolution_defaults_and_roundtrip() { // 定义函数 web_resolution_defaults_and_roundtrip
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":"",
            "web_favorites":[{"key":"bing","id":1,"title":"t","thumb":"u","page":"p"}]}"#; // 执行语句
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse"); // 绑定变量 c
        assert_eq!(c.web_resolution, WebResFilter::All); // 断言校验结果
        assert_eq!(c.web_favorites[0].resolution, ResolutionTag::Unknown); // 断言校验结果
        assert!(c.web_favorites[0].full_url_1080.is_none()); // 断言校验结果
        assert!(c.web_favorites[0].video_url_4k.is_none()); // 断言校验结果

        assert!(ResolutionTag::Both1080And4k.matches(WebResFilter::Uhd4k)); // 断言校验结果
        assert!(ResolutionTag::Both1080And4k.matches(WebResFilter::P1080)); // 断言校验结果
        assert!(!ResolutionTag::Uhd4k.matches(WebResFilter::P1080)); // 断言校验结果
        assert!(!ResolutionTag::P1080.matches(WebResFilter::Uhd4k)); // 断言校验结果
        assert_eq!( // 断言校验结果
            ResolutionTag::Both1080And4k.badge(WebResFilter::All), // 执行语句
            Some("4K·1080P") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            ResolutionTag::Both1080And4k.badge(WebResFilter::Uhd4k), // 执行语句
            Some("4K") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            ResolutionTag::Both1080And4k.badge(WebResFilter::P1080), // 执行语句
            Some("1080P") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            ResolutionTag::from_dimensions(3840, 2160), // 执行语句
            ResolutionTag::Uhd4k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            ResolutionTag::from_dimensions(2560, 1440), // 执行语句
            ResolutionTag::Qhd2k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            ResolutionTag::from_dimensions(1920, 1080), // 执行语句
            ResolutionTag::P1080 // 执行语句
        ); // 执行语句

        let mut c2 = Config::default(); // 声明可变变量 c2
        c2.web_resolution = WebResFilter::Uhd4k; // 赋值 c2.web_resolution
        c2.web_favorites.push(FavItem { // 执行语句
            key: "motionbgs".to_string(), // 字段/参数 key
            id: 10270, // 字段/参数 id
            title: "Galaxy".to_string(), // 字段/参数 title
            thumb: "https://motionbgs.com/t.jpg".to_string(), // 字段/参数 thumb
            page: "https://motionbgs.com/g".to_string(), // 字段/参数 page
            full_url: Some("https://motionbgs.com/f.jpg".to_string()), // 字段/参数 full_url
            full_url_1080: Some("https://motionbgs.com/f1080.jpg".to_string()), // 字段/参数 full_url_1080
            video_url: Some("https://motionbgs.com/dl/hd/10270/".to_string()), // 字段/参数 video_url
            video_url_4k: Some("https://motionbgs.com/dl/4k/10270/".to_string()), // 字段/参数 video_url_4k
            is_video: true, // 字段/参数 is_video
            resolution: ResolutionTag::Both1080And4k, // 字段/参数 resolution
        }); // 结束代码块
        let s = serde_json::to_string(&c2).expect("serialize"); // 绑定变量 s
        let back: Config = serde_json::from_str(&s).expect("deserialize"); // 绑定变量 back
        assert_eq!(back.web_resolution, WebResFilter::Uhd4k); // 断言校验结果
        assert_eq!( // 断言校验结果
            back.web_favorites[0].resolution, // 执行语句
            ResolutionTag::Both1080And4k // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            back.web_favorites[0].video_url_4k.as_deref(), // 执行语句
            Some("https://motionbgs.com/dl/4k/10270/") // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn legacy_config_gets_live_wallpaper_defaults() { // 定义函数 legacy_config_gets_live_wallpaper_defaults
        let legacy = r#"{"folder":null,"recursive":true,"mode":"Fixed",
            "interval_secs":60,"shuffle":false,"fit":"Fill","theme":0,
            "last_path":null,"running":false,"search":""}"#; // 执行语句
        let c: Config = serde_json::from_str(legacy).expect("legacy config should parse"); // 绑定变量 c
        assert_eq!(c.live_backend, LiveBackend::MediaFoundation); // 断言校验结果
        assert_eq!(c.live_gpu, LiveGpuMode::HighPerformance); // 断言校验结果
        assert!(c.live_pause_on_occluded); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn live_wallpaper_settings_roundtrip() { // 定义函数 live_wallpaper_settings_roundtrip
        let mut c = Config::default(); // 声明可变变量 c
        c.live_backend = LiveBackend::Mpv; // 赋值 c.live_backend
        c.live_gpu = LiveGpuMode::PowerSaving; // 赋值 c.live_gpu
        c.live_pause_on_occluded = false; // 赋值 c.live_pause_on_occluded
        let s = serde_json::to_string(&c).expect("serialize"); // 绑定变量 s
        let back: Config = serde_json::from_str(&s).expect("deserialize"); // 绑定变量 back
        assert_eq!(back.live_backend, LiveBackend::Mpv); // 断言校验结果
        assert_eq!(back.live_gpu, LiveGpuMode::PowerSaving); // 断言校验结果
        assert!(!back.live_pause_on_occluded); // 断言校验结果
    } // 结束代码块

    /// Atomic save writes config.json; reloading it preserves values; a second（中文说明：保存、写入）
    /// save rolls the previous file to `.bak`. Uses a temp APPDATA so the real（中文说明：保存、文件）
    /// user config is never touched.（中文说明：配置）
    #[test] // 语句
    fn save_writes_atomically_and_keeps_backup() { // 定义函数 save_writes_atomically_and_keeps_backup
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
        assert!( // 断言校验结果
            !p.with_extension("json.tmp").exists(), // 执行语句
            "temp file cleaned up" // 执行语句
        ); // 语句
        let loaded = Config::load(); // 变量 loaded
        assert_eq!(loaded.interval_secs, 123); // 语句
        assert!(!loaded.close_to_background); // 语句
        assert_eq!( // 断言校验结果
            loaded.folder.as_deref(), // 执行语句
            Some(std::path::Path::new("X:/pics")) // 构造有值选项
        ); // 语句

        // Second save rolls the first good file into .bak.（中文说明：保存、文件）
        c.interval_secs = 456; // 语句
        c.save(); // 语句
        assert!(p.with_extension("json.bak").exists(), "backup should exist"); // 语句
        assert_eq!(Config::load().interval_secs, 456); // 语句

        match old { // 模式匹配分支
            // 分支匹配
            Some(v) => std::env::set_var("APPDATA", v), // 匹配分支
            None => std::env::remove_var("APPDATA"),    // 匹配分支
        } // 块结束
        let _ = std::fs::remove_dir_all(&dir); // 变量 _
    } // 块结束

    #[test] // 单元测试用例标记
    fn legacy_armoury_config_gets_adu_guard_defaults() { // 定义函数 legacy_armoury_config_gets_adu_guard_defaults
        let mut value = serde_json::to_value(ArmouryCfg::default()).unwrap(); // 声明可变变量 value
        value.as_object_mut().unwrap().remove("adu_guard"); // 执行语句
        let parsed: ArmouryCfg = serde_json::from_value(value).unwrap(); // 绑定变量 parsed
        assert!(parsed.adu_guard.enabled); // 断言校验结果
        assert!(parsed.adu_guard.auto_kill); // 断言校验结果
        assert_eq!(parsed.adu_guard.handle_threshold, 5000); // 断言校验结果
        assert_eq!(parsed.adu_guard.poll_secs, 10); // 断言校验结果

        let mut updated = parsed; // 声明可变变量 updated
        updated.adu_guard.handle_threshold = 10000; // 赋值 updated.adu_guard.han...
        updated.adu_guard.poll_secs = 30; // 赋值 updated.adu_guard.pol...
        updated.adu_guard.auto_kill = false; // 赋值 updated.adu_guard.aut...
        let encoded = serde_json::to_string(&updated).unwrap(); // 绑定变量 encoded
        let reloaded: ArmouryCfg = serde_json::from_str(&encoded).unwrap(); // 绑定变量 reloaded
        assert_eq!(reloaded.adu_guard, updated.adu_guard); // 断言校验结果
    } // 结束代码块

    #[test]
    fn section_visibility_defaults_and_roundtrip() {
        let mut value = serde_json::to_value(Config::default()).unwrap();
        value.as_object_mut().unwrap().remove("sections");
        let legacy: Config = serde_json::from_value(value).unwrap();
        assert!(legacy.sections.hardware);
        assert!(legacy.sections.sense);
        assert!(legacy.sections.remote);
        for section in crate::tab::Section::ALL {
            assert!(legacy.sections.is_visible(section));
        }

        let mut updated = legacy;
        updated.sections.hardware = false;
        updated.sections.sense = false;
        updated.sections.remote = true;
        let encoded = serde_json::to_string(&updated).unwrap();
        let reloaded: Config = serde_json::from_str(&encoded).unwrap();
        assert_eq!(reloaded.sections, updated.sections);
        assert!(reloaded.sections.is_visible(crate::tab::Section::Wallpaper));
        assert!(reloaded.sections.is_visible(crate::tab::Section::Music));
        assert!(reloaded.sections.is_visible(crate::tab::Section::Video));
        assert!(!reloaded.sections.is_visible(crate::tab::Section::Hardware));
        assert!(!reloaded.sections.is_visible(crate::tab::Section::Sense));
        assert!(reloaded.sections.is_visible(crate::tab::Section::Remote));
    }
} // 块结束
