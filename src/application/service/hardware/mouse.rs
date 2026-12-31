//! 达尔优 EM915（VID `0x260D` / PID `0x1010`）鼠标：HID 只读采样 + 用户显式点击后的下发。
//!
//! 控制接口为 HID `UsagePage 0xFF00 / Usage 0xFF00`（Interface `MI_02`）：
//! - Feature 报告 9 字节：`[0]=0x00, [1]=命令, [2..7]=载荷, [8]=校验和`；
//! - 输入 / 输出报告 33 字节：`[0]=0x00`，数据从 `[1]` 开始；
//! - 校验和 = `(0xFF - sum(前 8 字节)) & 0xFF`。
//!
//! 官方驱动是 32 位 Qt4 程序，自带的 `hidapi.dll` 也是 32 位，不能加载进本进程；
//! 这里直接调用 Windows HID API。所有设备 IO 只在后台采样线程 / 下发线程里执行。
//!
//! 只实现本机实测确认的命令；恢复出厂设置按官方驱动同款逻辑写回默认配置，
//! 不调用刷机 / 宏写入 / 固件复位等破坏性命令：
//! - 读：0x81 回报率、0x82 当前配置、0x8B 当前 DPI 档位、0x8D 灯效、
//!   0x8E X/Y 灵敏度、0x90 档位颜色、0x91 DPI、0x92 按键矩阵；
//! - 写：0x01 回报率、0x02 当前配置、0x0D 灯效、0x0E X/Y 灵敏度、
//!   0x10 档位颜色、0x11 DPI、0x12 按键矩阵；
//! - 恢复出厂设置 = 官方默认回报率 / X-Y / DPI / 颜色 / 灯效 / 按键矩阵
//!   + Windows 指针 / 双击 / 滚轮默认值（与官方 QML 的 resetProfile + init(true) 一致）。

use crate::infrastructure::config::ArmouryCfg;
use std::time::Instant;

/// 达尔优 EM915 的 USB VID。
pub const EM915_VID: u16 = 0x260D;
/// 达尔优 EM915 的 USB PID。
pub const EM915_PID: u16 = 0x1010;
/// 控制接口 UsagePage / Usage。
pub const TARGET_USAGE_PAGE: u16 = 0xFF00;
pub const TARGET_USAGE: u16 = 0xFF00;
/// 输入 / 输出报告长度。
pub const REPORT_LEN: usize = 33;
/// Feature 报告长度。
pub const FEATURE_LEN: usize = 9;

// 只读命令
const CMD_GET_REPORT_RATE: u8 = 0x81;
const CMD_GET_PROFILE: u8 = 0x82;
const CMD_GET_DPI_STAGE: u8 = 0x8B;
const CMD_GET_LIGHTING: u8 = 0x8D;
const CMD_GET_XY: u8 = 0x8E;
const CMD_GET_COLORS: u8 = 0x90;
const CMD_GET_DPI: u8 = 0x91;
const CMD_GET_MATRIX: u8 = 0x92;

// 写入命令
const CMD_SET_REPORT_RATE: u8 = 0x01;
const CMD_SET_PROFILE: u8 = 0x02;
const CMD_SET_LIGHTING: u8 = 0x0D;
const CMD_SET_XY: u8 = 0x0E;
const CMD_SET_COLORS: u8 = 0x10;
const CMD_SET_DPI: u8 = 0x11;
const CMD_SET_MATRIX: u8 = 0x12;

/// 串行化所有 EM915 HID 访问：采样线程与下发线程不会同时打开控制接口。
static HID_IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn hid_io_guard() -> std::sync::MutexGuard<'static, ()> {
    HID_IO_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 鼠标健康状态，直接驱动 UI 的空状态文案。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MouseHealth {
    Ready,
    Unsupported(String),
    Missing(String),
    Error(String),
    Disabled,
}

impl MouseHealth {
    pub fn ok(&self) -> bool {
        matches!(self, MouseHealth::Ready)
    }

    pub fn summary(&self) -> String {
        match self {
            MouseHealth::Ready => "鼠标已连接".to_string(),
            MouseHealth::Unsupported(why) => format!("当前平台不支持：{why}"),
            MouseHealth::Missing(why) => format!("未检测到鼠标：{why}"),
            MouseHealth::Error(why) => format!("鼠标通信失败：{why}"),
            MouseHealth::Disabled => "鼠标页已关闭（可在硬件设置中开启）".to_string(),
        }
    }
}

/// 灯效三元组（`0x8D` / `0x0D`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseLighting {
    pub effect: u8,
    pub option1: u8,
    pub option2: u8,
}

impl MouseLighting {
    pub fn label(&self) -> &'static str {
        lighting_mode_label(self.effect)
    }
}

/// Windows 指针设置读数（官方驱动的「鼠标速度 / 双击速度 / 滚动速度」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseOsInfo {
    /// `SPI_GETMOUSESPEED` 原生值（1..20）。
    pub speed: u8,
    /// `SPI_GETDOUBLECLICKTIME` 毫秒。
    pub double_click_ms: u16,
    /// `SPI_GETWHEELSCROLLLINES`；`0` 表示「一次滚动一屏」。
    pub scroll_lines: u16,
}

impl Default for MouseOsInfo {
    fn default() -> Self {
        Self {
            speed: 10,
            double_click_ms: 500,
            scroll_lines: 3,
        }
    }
}

/// 鼠标只读快照。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MouseSnapshot {
    pub health: Option<MouseHealth>,
    pub connected: bool,
    pub name: String,
    pub vid: u16,
    pub pid: u16,
    /// HID 版本号（如 `0130`）。
    pub hid_version: String,
    /// 当前设备配置（1..6）。
    pub profile: u8,
    /// 回报率代码：1=1000Hz、2=500Hz、4=250Hz、8=125Hz。
    pub report_rate: u8,
    /// 设备当前 DPI 档位（`0x8B`，1 基）。
    pub current_dpi_stage: u8,
    /// 8 个 DPI 档位的实际值；关闭的档位为 0。
    pub dpi: [u16; 8],
    pub dpi_enabled: [bool; 8],
    /// 6 个档位颜色。
    pub colors: [[u8; 3]; 6],
    pub lighting: MouseLighting,
    /// X/Y 原始灵敏度（20..200）。
    pub xy: (u8, u8),
    /// 16 个按键矩阵项。
    pub matrix: Vec<[u8; 4]>,
    pub os: MouseOsInfo,
    pub error: Option<String>,
    pub sampled: Option<Instant>,
}

impl MouseSnapshot {
    pub fn health_ok(&self) -> bool {
        self.health.as_ref().map(MouseHealth::ok).unwrap_or(false)
    }

    /// 前 7 个可编辑按键的矩阵项。
    pub fn keys7(&self) -> Vec<[u8; 4]> {
        (0..7)
            .map(|i| self.matrix.get(i).copied().unwrap_or_default())
            .collect()
    }
}

/// 官方 DPI 默认值（该设备走 `is4090` 分支，前 6 档 + 2 个保留 250）。
pub fn default_dpi_values() -> [u16; 8] {
    [500, 1000, 2000, 3000, 4000, 6000, 250, 250]
}

pub fn default_dpi_enabled() -> [bool; 8] {
    [true, true, true, true, true, true, false, false]
}

/// 官方默认按键矩阵。
pub fn default_matrix() -> Vec<[u8; 4]> {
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

/// 官方默认 6 个档位颜色：红、蓝、绿、黄、青、品红。
pub const DEFAULT_COLORS: [[u8; 3]; 6] = [
    [0xFF, 0x00, 0x00],
    [0x00, 0x00, 0xFF],
    [0x00, 0xFF, 0x00],
    [0xFF, 0xFF, 0x00],
    [0x00, 0xFF, 0xFF],
    [0xFF, 0x00, 0xFF],
];

/// DPI 编码：<=5000 时 100 一档；>5000 时 200 一档并置 0x40；关闭为 0x80。
pub fn encode_dpi(dpi: u16, enabled: bool) -> u8 {
    if !enabled {
        return 0x80;
    }
    let dpi = dpi.clamp(100, 9900);
    if dpi <= 5000 {
        (dpi / 100).saturating_sub(1) as u8
    } else {
        // 官方 QML 使用整数除法（截断），不是四舍五入：9750 -> 0x40|47。
        let steps = dpi / 200;
        (((steps.saturating_sub(1)) as u8) & 0x3F) | 0x40
    }
}

/// DPI 解码；关闭的档位返回 `None`。
pub fn decode_dpi(code: u8) -> Option<u16> {
    if code & 0x80 != 0 {
        None
    } else if code & 0x40 != 0 {
        Some(((code & 0x3F) as u16 + 1) * 200)
    } else {
        Some((code as u16 + 1) * 100)
    }
}

/// 把任意 DPI 吸附到设备可表达的整数档位。
pub fn snap_dpi(dpi: u16) -> u16 {
    // 高段每个编码步进 200 DPI，上限 0x40|48 = 9800。
    let dpi = dpi.clamp(100, 9800);
    if dpi <= 5000 {
        ((dpi + 50) / 100 * 100).clamp(100, 5000)
    } else {
        ((dpi + 100) / 200 * 200).clamp(5200, 9800)
    }
}

pub fn report_rate_label(rate: u8) -> &'static str {
    match rate {
        1 => "1000Hz / 1ms",
        2 => "500Hz / 2ms",
        4 => "250Hz / 4ms",
        8 => "125Hz / 8ms",
        _ => "未知",
    }
}

pub fn lighting_mode_label(effect: u8) -> &'static str {
    match effect {
        0 => "关闭",
        1 => "常亮",
        2 => "呼吸",
        3 => "霓虹",
        4 => "指动",
        _ => "未知",
    }
}

/// 官方 UI 五档滑杆到 `0x0D` 三元组的完整映射。
///
/// 不能只按 `LightControl.qml` 的滑杆下标直发：官方 `main.qml` 的
/// `onSetLED` 还会做一次换算。尤其是常亮 0%，会先变成 `0xFF`，再下发
/// `0x0D [0, 0, 0]` 关闭灯光，而不是 `[1, 0, 2]`。
///
/// - 常亮：0% → 关闭；25 / 50 / 75 / 100% → option1 = 2 / 4 / 6 / 10；
/// - 呼吸：4 / 5 / 6 / 7 / 8 秒 → option1 = 5 / 4 / 3 / 2 / 1；
/// - 霓虹 / 指动：3 / 6 / 9 / 12 / 15 秒 → option1 = 6 / 12 / 18 / 24 / 30。
pub fn lighting_packet(effect: u8, slider: u8) -> (u8, u8, u8) {
    let slider = slider.min(4);
    match effect {
        1 => match slider {
            0 => (0, 0, 0),
            1 => (1, 2, 2),
            2 => (1, 4, 2),
            3 => (1, 6, 2),
            _ => (1, 10, 2),
        },
        2 => (2, 5 - slider, 2),
        3 | 4 => (effect, 6 * (slider + 1), 2),
        _ => (0, 0, 0),
    }
}

/// 把设备 `0x8D` 的原始读数还原为 UI 的模式与滑杆档位。
pub fn lighting_ui_state(effect: u8, option1: u8) -> (u8, u8) {
    match effect {
        0 => (1, 0),
        1 => {
            let slider = match option1 {
                0 | 0xFF => 0,
                1 | 2 => 1,
                3 | 4 => 2,
                5 | 6 => 3,
                _ => 4,
            };
            (1, slider)
        }
        2 => (2, 5u8.saturating_sub(option1).min(4)),
        3 | 4 => (effect, ((option1 / 6).saturating_sub(1)).min(4)),
        _ => (1, 4),
    }
}

/// 五档滑杆当前档位的显示文案。
pub fn lighting_slider_text(effect: u8, slider: u8) -> String {
    let slider = slider.min(4);
    match effect {
        2 => format!("{} 秒", 4 + slider),
        3 | 4 => format!("{} 秒", 3 + 3 * slider),
        _ => format!("{}%", slider * 25),
    }
}

/// 官方「按键分配」菜单可直接选择的动作，按菜单分组。
///
/// 所有值都来自官方 J2 `KeyMenu.qml` / `KeyMatrix.qml` 的 `btnValue`，
/// 仍然走已验证的 `0x12` 按键矩阵写入，不引入新的命令。
pub const MOUSE_ACTION_GROUPS: &[(&str, &[(&str, [u8; 4])])] = &[
    (
        "鼠标",
        &[
            ("鼠标左键", [0x01, 0x00, 0xF0, 0x00]),
            ("鼠标右键", [0x01, 0x00, 0xF1, 0x00]),
            ("鼠标中键", [0x01, 0x00, 0xF2, 0x00]),
            ("前进", [0x01, 0x00, 0xF4, 0x00]),
            ("后退", [0x01, 0x00, 0xF3, 0x00]),
        ],
    ),
    (
        "DPI",
        &[
            ("DPI +", [0x07, 0x00, 0x01, 0x00]),
            ("DPI -", [0x07, 0x00, 0x02, 0x00]),
            ("DPI 循环", [0x07, 0x00, 0x03, 0x00]),
        ],
    ),
    (
        "多媒体",
        &[
            ("多媒体播放器", [0x03, 0x00, 0x83, 0x01]),
            ("下一曲", [0x03, 0x00, 0xB5, 0x00]),
            ("上一曲", [0x03, 0x00, 0xB6, 0x00]),
            ("停止", [0x03, 0x00, 0xB7, 0x00]),
            ("播放 / 暂停", [0x03, 0x00, 0xCD, 0x00]),
            ("静音", [0x03, 0x00, 0xE2, 0x00]),
            ("音量 +", [0x03, 0x00, 0xE9, 0x00]),
            ("音量 -", [0x03, 0x00, 0xEA, 0x00]),
        ],
    ),
    (
        "快捷键",
        &[
            ("新建（Ctrl+N）", [0x00, 0x00, 0xE0, 0x11]),
            ("剪切（Ctrl+X）", [0x00, 0x00, 0xE0, 0x1B]),
            ("复制（Ctrl+C）", [0x00, 0x00, 0xE0, 0x06]),
            ("粘贴（Ctrl+V）", [0x00, 0x00, 0xE0, 0x19]),
            ("保存（Ctrl+S）", [0x00, 0x00, 0xE0, 0x16]),
            ("打印（Ctrl+P）", [0x00, 0x00, 0xE0, 0x13]),
            ("查找（Ctrl+F）", [0x00, 0x00, 0xE0, 0x09]),
            ("重做（Ctrl+Y）", [0x00, 0x00, 0xE0, 0x1D]),
            ("撤销（Ctrl+Z）", [0x00, 0x00, 0xE0, 0x1C]),
            ("全选（Ctrl+A）", [0x00, 0x00, 0xE0, 0x04]),
        ],
    ),
    (
        "Windows",
        &[
            ("我的电脑", [0x03, 0x00, 0x94, 0x01]),
            ("浏览器主页", [0x03, 0x00, 0x23, 0x02]),
            ("搜索计算机", [0x03, 0x00, 0x21, 0x02]),
            ("最大化（Alt+Space, X）", [0x00, 0x04, 0x2C, 0x1B]),
            ("最小化（Alt+Space, N）", [0x00, 0x04, 0x2C, 0x11]),
            ("显示桌面（Win+D）", [0x00, 0x00, 0xE3, 0x07]),
            ("运行（Win+R）", [0x00, 0x00, 0xE3, 0x15]),
        ],
    ),
    (
        "其他",
        &[
            ("火力键", [0x0A, 0xF0, 0x20, 0x03]),
            ("按键关闭", [0x00, 0x00, 0x00, 0x00]),
        ],
    ),
];

/// 单键支持的常见 HID Usage。
pub const SINGLE_KEYS: &[(&str, u8)] = &[
    ("A", 0x04),
    ("B", 0x05),
    ("C", 0x06),
    ("D", 0x07),
    ("E", 0x08),
    ("F", 0x09),
    ("G", 0x0A),
    ("H", 0x0B),
    ("I", 0x0C),
    ("J", 0x0D),
    ("K", 0x0E),
    ("L", 0x0F),
    ("M", 0x10),
    ("N", 0x11),
    ("O", 0x12),
    ("P", 0x13),
    ("Q", 0x14),
    ("R", 0x15),
    ("S", 0x16),
    ("T", 0x17),
    ("U", 0x18),
    ("V", 0x19),
    ("W", 0x1A),
    ("X", 0x1B),
    ("Y", 0x1C),
    ("Z", 0x1D),
    ("1", 0x1E),
    ("2", 0x1F),
    ("3", 0x20),
    ("4", 0x21),
    ("5", 0x22),
    ("6", 0x23),
    ("7", 0x24),
    ("8", 0x25),
    ("9", 0x26),
    ("0", 0x27),
    ("回车", 0x28),
    ("Esc", 0x29),
    ("退格", 0x2A),
    ("Tab", 0x2B),
    ("空格", 0x2C),
    ("F1", 0x3A),
    ("F2", 0x3B),
    ("F3", 0x3C),
    ("F4", 0x3D),
    ("F5", 0x3E),
    ("F6", 0x3F),
    ("F7", 0x40),
    ("F8", 0x41),
    ("F9", 0x42),
    ("F10", 0x43),
    ("F11", 0x44),
    ("F12", 0x45),
    ("插入", 0x49),
    ("Home", 0x4A),
    ("PageUp", 0x4B),
    ("Delete", 0x4C),
    ("End", 0x4D),
    ("PageDown", 0x4E),
    ("→", 0x4F),
    ("←", 0x50),
    ("↓", 0x51),
    ("↑", 0x52),
];

pub fn key_usage_label(usage: u8) -> String {
    SINGLE_KEYS
        .iter()
        .find(|(_, code)| *code == usage)
        .map(|(name, _)| (*name).to_string())
        .unwrap_or_else(|| format!("HID 0x{usage:02X}"))
}

/// 按键矩阵项 → 展示文案。
pub fn binding_label(bytes: &[u8; 4]) -> String {
    let [class, code, code1, code2] = *bytes;
    if class == 0 && code == 0 && code1 == 0 && code2 == 0 {
        return "按键关闭".to_string();
    }
    if class == 1 && code == 0 {
        return match code1 {
            0xF0 => "鼠标左键".to_string(),
            0xF1 => "鼠标右键".to_string(),
            0xF2 => "鼠标中键".to_string(),
            0xF3 => "后退".to_string(),
            0xF4 => "前进".to_string(),
            _ => format!("鼠标功能 0x{code1:02X}"),
        };
    }
    if class == 7 && code == 0 {
        return match code1 {
            1 => "DPI +".to_string(),
            2 => "DPI -".to_string(),
            3 => "DPI 循环".to_string(),
            _ => format!("DPI 功能 0x{code1:02X}"),
        };
    }
    if class == 4 && code == 0 {
        return match code1 {
            1 => "滚轮上".to_string(),
            2 => "滚轮下".to_string(),
            _ => format!("滚轮功能 0x{code1:02X}"),
        };
    }
    if class == 3 && code == 0 {
        let usage = (code1 as u16) | ((code2 as u16) << 8);
        return match usage {
            0x0183 => "多媒体播放器".to_string(),
            0x00B5 => "下一曲".to_string(),
            0x00B6 => "上一曲".to_string(),
            0x00B7 => "停止".to_string(),
            0x00CD => "播放 / 暂停".to_string(),
            0x00E2 => "静音".to_string(),
            0x00E9 => "音量 +".to_string(),
            0x00EA => "音量 -".to_string(),
            0x0194 => "我的电脑".to_string(),
            0x0223 => "浏览器主页".to_string(),
            0x0221 => "搜索计算机".to_string(),
            _ => format!("多媒体 0x{usage:04X}"),
        };
    }
    if class == 0 && code == 4 && code1 == 0x2C {
        return match code2 {
            0x1B => "最大化（Alt+Space, X）".to_string(),
            0x11 => "最小化（Alt+Space, N）".to_string(),
            _ => format!("Alt+Space, {}", key_usage_label(code2)),
        };
    }
    if class == 0 && code == 0 && code1 >= 0xE0 && code2 != 0 {
        let modifier = match code1 {
            0xE0 => "Ctrl",
            0xE1 => "Shift",
            0xE2 => "Alt",
            0xE3 => "Win",
            0xE4 => "右 Ctrl",
            0xE5 => "右 Shift",
            0xE6 => "右 Alt",
            0xE7 => "右 Win",
            _ => "修饰键",
        };
        return format!("{modifier}+{}", key_usage_label(code2));
    }
    if class == 0 && code == 0 && code2 == 0 && code1 != 0 {
        return format!("键盘 {}", key_usage_label(code1));
    }
    if class == 8 && code == 0 {
        return match code1 {
            1 => "游戏功能（启动）".to_string(),
            2 => "游戏功能（关闭）".to_string(),
            _ => format!("游戏功能 0x{code1:02X}"),
        };
    }
    if class == 0x0A {
        return "火力键".to_string();
    }
    if class == 0x09 {
        return "宏".to_string();
    }
    format!("{class:02X} {code:02X} {code1:02X} {code2:02X}")
}

/// 采样鼠标。只读，不会修改设备状态。
pub fn sample(cfg: &ArmouryCfg) -> MouseSnapshot {
    let sampled = Some(Instant::now());
    if !cfg.mouse.enabled {
        return MouseSnapshot {
            health: Some(MouseHealth::Disabled),
            sampled,
            ..Default::default()
        };
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        MouseSnapshot {
            health: Some(MouseHealth::Unsupported(
                "鼠标 HID 控制仅在 Windows 上提供".to_string(),
            )),
            sampled,
            ..Default::default()
        }
    }
    #[cfg(windows)]
    {
        win::sample(sampled)
    }
}

/// 下发 DPI 档位与档位颜色（0x11 + 0x10）。
pub fn apply_dpi(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.mouse.enabled {
        return Err("鼠标页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("鼠标控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_dpi(cfg)
    }
}

/// 下发灯效模式（0x0D）。
pub fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.mouse.enabled {
        return Err("鼠标页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("鼠标控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_lighting(cfg)
    }
}

/// 下发回报率与 X/Y 灵敏度（0x01 + 0x0E）。
pub fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.mouse.enabled {
        return Err("鼠标页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("鼠标控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_performance(cfg)
    }
}

/// 下发完整 16 项按键矩阵（0x12 + 两个输出报告）。
pub fn apply_matrix(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.mouse.enabled {
        return Err("鼠标页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("鼠标控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_matrix(cfg)
    }
}

/// 切换设备当前配置（0x02）。
pub fn apply_profile(profile: u8) -> Result<String, String> {
    if !(1..=6).contains(&profile) {
        return Err(format!("配置编号 {profile} 超出 1..6"));
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = profile;
        Err("鼠标控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_profile(profile)
    }
}

/// 下发 Windows 指针速度 / 双击速度 / 滚轮行数。
pub fn apply_os(cfg: &ArmouryCfg) -> Result<String, String> {
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("Windows 鼠标系统设置仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_os(cfg)
    }
}

/// 恢复出厂设置：官方驱动「恢复出厂设置」同款，把官方默认配置写回鼠标。
///
/// 官方 UI 的确认按钮执行 `ui_View.resetProfile(profileNo)` 后重新下发每个页面的默认值：
/// 回报率（0x01）、X/Y 灵敏度（0x0E）、DPI 档位与颜色（0x11 + 0x10）、灯效（0x0D）、
/// 按键矩阵（0x12），以及 Windows 指针 / 双击 / 滚轮默认值（与官方
/// `mouseRateMain / doubleRateMain / scrollRateMain.init(true)` 一致）。
pub fn apply_factory_reset() -> Result<String, String> {
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        Err("鼠标控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_factory_reset()
    }
}

/// 供日志 / 测试使用的十六进制串。
pub fn hex_bytes(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len() * 2);
    for b in data {
        use std::fmt::Write;
        let _ = write!(s, "{b:02X}");
    }
    s
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::core::GUID;
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid,
        HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature, HidP_GetCaps,
        HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject};
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

    const IO_TIMEOUT_MS: u32 = 800;
    const DRAIN_TIMEOUT_MS: u32 = 20;

    struct Device {
        /// 读句柄：`FILE_FLAG_OVERLAPPED`，用于带超时的 33 字节输入报告。
        read_handle: HANDLE,
        /// 写句柄：普通同步句柄，用于 Feature / 33 字节输出报告。
        /// 以只读方式打开时为 `INVALID_HANDLE_VALUE`。
        write_handle: HANDLE,
        event: HANDLE,
        input_len: u32,
        output_len: u32,
        feature_len: u32,
        can_write: bool,
        version: u16,
        product: String,
    }

    impl Device {
        fn io_handle(&self) -> HANDLE {
            if self.write_handle != INVALID_HANDLE_VALUE {
                self.write_handle
            } else {
                self.read_handle
            }
        }

        fn set_feature(&mut self, cmd: u8, payload: &[u8]) -> Result<(), String> {
            if !self.can_write {
                return Err(
                    "鼠标控制接口以只读方式打开，无法发送命令。请关闭 EM915-4000dpi 官方驱动。"
                        .to_string(),
                );
            }
            let packet = feature_packet(cmd, payload)?;
            let ok = unsafe {
                HidD_SetFeature(
                    self.io_handle(),
                    packet.as_ptr() as *const c_void,
                    FEATURE_LEN as u32,
                )
            };
            if !ok {
                return Err(format!(
                    "鼠标特性报告写入失败（命令 0x{cmd:02X}，错误码 {}）",
                    unsafe { GetLastError() }
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
            Ok(())
        }

        fn get_feature(&mut self) -> Result<[u8; FEATURE_LEN], String> {
            let mut buf = [0u8; FEATURE_LEN];
            let ok = unsafe {
                HidD_GetFeature(
                    self.io_handle(),
                    buf.as_mut_ptr() as *mut c_void,
                    FEATURE_LEN as u32,
                )
            };
            if !ok {
                return Err(format!(
                    "鼠标特性报告读取失败（错误码 {}）",
                    unsafe { GetLastError() }
                ));
            }
            Ok(buf)
        }

        /// 简单只读命令：响应直接放在 Feature 报告里。
        fn simple_get(&mut self, cmd: u8) -> Result<[u8; FEATURE_LEN], String> {
            self.set_feature(cmd, &[])?;
            let mut last = [0u8; FEATURE_LEN];
            for _ in 0..5 {
                std::thread::sleep(std::time::Duration::from_millis(10));
                let resp = self.get_feature()?;
                last = resp;
                if resp[0] == 0 && resp[1] == cmd {
                    return Ok(resp);
                }
            }
            Err(format!(
                "鼠标命令 0x{cmd:02X} 无匹配响应（最后收到 {}）",
                hex_bytes(&last)
            ))
        }

        fn read_report_timeout(&mut self, timeout_ms: u32) -> Result<[u8; REPORT_LEN], String> {
            let mut ov = zero_overlapped();
            ov.hEvent = self.event;
            unsafe { ResetEvent(self.event) };
            let mut buf = [0u8; REPORT_LEN];
            let read: u32;
            let ok = unsafe {
                ReadFile(
                    self.read_handle,
                    buf.as_mut_ptr() as *mut u8,
                    REPORT_LEN as u32,
                    std::ptr::null_mut(),
                    &mut ov,
                )
            };
            if ok == 0 {
                let err = unsafe { GetLastError() };
                if err != ERROR_IO_PENDING {
                    return Err(format!("鼠标 HID 读取失败（错误码 {err}）"));
                }
                match unsafe { WaitForSingleObject(self.event, timeout_ms) } {
                    WAIT_OBJECT_0 => {}
                    WAIT_TIMEOUT => {
                        unsafe { CancelIoEx(self.read_handle, &ov) };
                        // 等取消完成后再释放栈上的读缓冲，避免内核仍在使用该地址。
                        unsafe { WaitForSingleObject(self.event, 100) };
                        return Err("鼠标 HID 读取超时".to_string());
                    }
                    other => return Err(format!("等待鼠标 HID 读取完成失败（等待码 {other}）")),
                }
                let mut transferred = 0u32;
                let got =
                    unsafe { GetOverlappedResult(self.read_handle, &ov, &mut transferred, 0) };
                if got == 0 {
                    let err = unsafe { GetLastError() };
                    return Err(format!("鼠标 HID 读取未完成（错误码 {err}）"));
                }
                read = transferred;
            } else {
                let mut transferred = 0u32;
                unsafe {
                    GetOverlappedResult(self.read_handle, &ov, &mut transferred, 0);
                }
                read = transferred;
            }
            if read < REPORT_LEN as u32 {
                return Err(format!("鼠标 HID 报告长度不足：{read}"));
            }
            Ok(buf)
        }

        fn read_report(&mut self) -> Result<[u8; REPORT_LEN], String> {
            self.read_report_timeout(IO_TIMEOUT_MS)
        }

        fn write_report(&mut self, report: &[u8; REPORT_LEN]) -> Result<(), String> {
            if !self.can_write {
                return Err("鼠标控制接口以只读方式打开，无法写入".to_string());
            }
            // EM915 的 33 字节输出报告无法通过 OVERLAPPED 句柄写入
            // （WriteFile 返回错误 87）；这里改用同步句柄 + NULL OVERLAPPED。
            let mut written = 0u32;
            let ok = unsafe {
                WriteFile(
                    self.write_handle,
                    report.as_ptr() as *const u8,
                    REPORT_LEN as u32,
                    &mut written,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                let err = unsafe { GetLastError() };
                return Err(format!("鼠标 HID 写入失败（错误码 {err}）"));
            }
            if written < REPORT_LEN as u32 {
                return Err(format!("鼠标 HID 写入长度不足：{written}"));
            }
            Ok(())
        }

        fn drain_input(&mut self) {
            for _ in 0..16 {
                if self.read_report_timeout(DRAIN_TIMEOUT_MS).is_err() {
                    break;
                }
            }
        }

        /// 批量只读命令：先发 Feature，再读取 1~2 个 33 字节输入报告。
        fn bulk_get(&mut self, cmd: u8, payload: &[u8], reports: usize) -> Result<Vec<u8>, String> {
            self.drain_input();
            self.set_feature(cmd, payload)?;
            let _ = self.get_feature(); // 消费命令 ack；数据走 ReadFile。
            let mut out = Vec::with_capacity(reports * (REPORT_LEN - 1));
            for _ in 0..reports {
                let rep = self.read_report()?;
                out.extend_from_slice(&rep[1..]);
            }
            Ok(out)
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            unsafe {
                if !self.event.is_null() && self.event != INVALID_HANDLE_VALUE {
                    CloseHandle(self.event);
                }
                if self.read_handle != INVALID_HANDLE_VALUE {
                    CloseHandle(self.read_handle);
                }
                if self.write_handle != INVALID_HANDLE_VALUE {
                    CloseHandle(self.write_handle);
                }
            }
        }
    }

    fn zero_overlapped() -> OVERLAPPED {
        unsafe { std::mem::zeroed() }
    }

    fn wide(path: &str) -> Vec<u16> {
        path.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub(super) fn feature_packet(cmd: u8, payload: &[u8]) -> Result<[u8; FEATURE_LEN], String> {
        if payload.len() > 6 {
            return Err(format!(
                "鼠标命令 0x{cmd:02X} 载荷过长（{} 字节，最多 6）",
                payload.len()
            ));
        }
        let mut packet = [0u8; FEATURE_LEN];
        packet[1] = cmd;
        packet[2..2 + payload.len()].copy_from_slice(payload);
        let sum = packet[..8].iter().map(|b| *b as u16).sum::<u16>();
        packet[8] = 0xFFu16.wrapping_sub(sum & 0xFF) as u8;
        Ok(packet)
    }

    fn find_interfaces() -> Result<Vec<String>, String> {
        let mut paths = Vec::new();
        unsafe {
            let mut guid = GUID::from_u128(0);
            HidD_GetHidGuid(&mut guid);
            let info = SetupDiGetClassDevsW(
                &guid,
                std::ptr::null(),
                std::ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if info == INVALID_HANDLE_VALUE as isize {
                return Err("无法枚举 HID 设备（SetupDiGetClassDevsW 失败）".to_string());
            }
            let mut index = 0u32;
            loop {
                let mut iface = SP_DEVICE_INTERFACE_DATA {
                    cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                    ..Default::default()
                };
                let ok =
                    SetupDiEnumDeviceInterfaces(info, std::ptr::null(), &guid, index, &mut iface);
                if ok == 0 {
                    break;
                }
                index += 1;
                let mut required = 0u32;
                SetupDiGetDeviceInterfaceDetailW(
                    info,
                    &iface,
                    std::ptr::null_mut(),
                    0,
                    &mut required,
                    std::ptr::null_mut(),
                );
                if required == 0 {
                    continue;
                }
                let words = (required as usize + 7) / 8;
                let mut storage = vec![0u64; words];
                let detail = storage.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                std::ptr::write_unaligned(
                    detail,
                    SP_DEVICE_INTERFACE_DETAIL_DATA_W {
                        cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32,
                        DevicePath: [0],
                    },
                );
                if SetupDiGetDeviceInterfaceDetailW(
                    info,
                    &iface,
                    detail,
                    required,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ) == 0
                {
                    continue;
                }
                let path_ptr = (storage.as_ptr() as *const u8).add(4) as *const u16;
                let max_units = required.saturating_sub(4) as usize / 2;
                let mut units = Vec::with_capacity(max_units);
                for i in 0..max_units {
                    let c = *path_ptr.add(i);
                    if c == 0 {
                        break;
                    }
                    units.push(c);
                }
                if units.is_empty() {
                    continue;
                }
                let path = std::ffi::OsString::from_wide(&units)
                    .to_string_lossy()
                    .to_string();
                if probe_path(&path)? {
                    paths.push(path);
                }
            }
            SetupDiDestroyDeviceInfoList(info);
        }
        Ok(paths)
    }

    fn probe_path(path: &str) -> Result<bool, String> {
        let wide_path = wide(path);
        let handle = unsafe {
            CreateFileW(
                wide_path.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Ok(false);
        }
        let mut attrs = HIDD_ATTRIBUTES {
            Size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32,
            ..Default::default()
        };
        let mut caps = HIDP_CAPS::default();
        let mut preparsed: isize = 0;
        let mut matched = false;
        unsafe {
            let attrs_ok = HidD_GetAttributes(handle, &mut attrs);
            let prep_ok = if attrs_ok {
                HidD_GetPreparsedData(handle, &mut preparsed)
            } else {
                false
            };
            if attrs_ok && prep_ok {
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS {
                    matched = attrs.VendorID == EM915_VID
                        && attrs.ProductID == EM915_PID
                        && caps.UsagePage == TARGET_USAGE_PAGE
                        && caps.Usage == TARGET_USAGE
                        && caps.FeatureReportByteLength >= FEATURE_LEN as u16;
                }
                HidD_FreePreparsedData(preparsed);
            }
            CloseHandle(handle);
        }
        Ok(matched)
    }

    fn open_device() -> Result<Option<Device>, String> {
        let paths = find_interfaces()?;
        if paths.is_empty() {
            return Ok(None);
        }
        let mut last_err = String::new();
        for path in paths {
            match open_path(&path, true) {
                Ok(dev) => return Ok(Some(dev)),
                Err(e) => last_err = e,
            }
            if let Ok(dev) = open_path(&path, false) {
                return Ok(Some(dev));
            }
        }
        Err(if last_err.is_empty() {
            "无法打开鼠标控制接口".to_string()
        } else {
            last_err
        })
    }

    fn open_path(path: &str, write: bool) -> Result<Device, String> {
        let wide_path = wide(path);
        // 读句柄必须 OVERLAPPED，才能在 ReadFile 上做超时等待。
        let read_handle = unsafe {
            CreateFileW(
                wide_path.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if read_handle == INVALID_HANDLE_VALUE {
            let err = unsafe { GetLastError() };
            return Err(format!(
                "无法打开鼠标控制接口（错误码 {err}）。请关闭 EM915-4000dpi 官方驱动后重试。"
            ));
        }
        let mut caps = HIDP_CAPS::default();
        let mut attrs = HIDD_ATTRIBUTES {
            Size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32,
            ..Default::default()
        };
        let mut preparsed: isize = 0;
        let mut ok = false;
        unsafe {
            if HidD_GetAttributes(read_handle, &mut attrs)
                && HidD_GetPreparsedData(read_handle, &mut preparsed)
            {
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS {
                    ok = caps.UsagePage == TARGET_USAGE_PAGE
                        && caps.Usage == TARGET_USAGE
                        && caps.FeatureReportByteLength >= FEATURE_LEN as u16
                        && caps.InputReportByteLength >= REPORT_LEN as u16
                        && caps.OutputReportByteLength >= REPORT_LEN as u16;
                }
                HidD_FreePreparsedData(preparsed);
            }
        }
        if !ok {
            unsafe { CloseHandle(read_handle) };
            return Err("打开的 HID 接口不是 EM915 控制接口".to_string());
        }
        // 写句柄使用普通同步句柄：EM915 的 33 字节输出报告在 OVERLAPPED
        // 句柄上会返回 ERROR_INVALID_PARAMETER（87）。
        let write_handle = if write {
            let handle = unsafe {
                CreateFileW(
                    wide_path.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            };
            if handle == INVALID_HANDLE_VALUE {
                let err = unsafe { GetLastError() };
                unsafe { CloseHandle(read_handle) };
                return Err(format!(
                    "鼠标控制接口可读但不可写（错误码 {err}）。请关闭 EM915-4000dpi 官方驱动后重试。"
                ));
            }
            handle
        } else {
            INVALID_HANDLE_VALUE
        };
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            unsafe {
                if write_handle != INVALID_HANDLE_VALUE {
                    CloseHandle(write_handle);
                }
                CloseHandle(read_handle);
            }
            return Err("无法创建鼠标 HID 等待事件".to_string());
        }
        let mut name_buf = [0u16; 128];
        let product = unsafe {
            if HidD_GetProductString(
                read_handle,
                name_buf.as_mut_ptr() as *mut c_void,
                (name_buf.len() * 2) as u32,
            ) {
                let len = name_buf.iter().position(|&c| c == 0).unwrap_or(0);
                String::from_utf16_lossy(&name_buf[..len])
            } else {
                String::new()
            }
        };
        Ok(Device {
            read_handle,
            write_handle,
            event,
            input_len: caps.InputReportByteLength as u32,
            output_len: caps.OutputReportByteLength as u32,
            feature_len: caps.FeatureReportByteLength as u32,
            can_write: write,
            version: attrs.VersionNumber,
            product,
        })
    }

    pub(super) fn sample(sampled: Option<Instant>) -> MouseSnapshot {
        let mut snap = MouseSnapshot {
            os: read_os(),
            sampled,
            ..Default::default()
        };
        let mut dev = match open_device() {
            Ok(Some(d)) => d,
            Ok(None) => {
                snap.health = Some(MouseHealth::Missing(format!(
                    "未找到 EM915 控制接口（VID {:04X} / PID {:04X} / UsagePage FF00）",
                    EM915_VID, EM915_PID
                )));
                return snap;
            }
            Err(e) => {
                snap.health = Some(MouseHealth::Error(e.clone()));
                snap.error = Some(e);
                return snap;
            }
        };
        if dev.input_len < REPORT_LEN as u32
            || dev.output_len < REPORT_LEN as u32
            || dev.feature_len < FEATURE_LEN as u32
        {
            let msg = format!(
                "HID 报告长度异常：in={} out={} feature={}",
                dev.input_len, dev.output_len, dev.feature_len
            );
            snap.health = Some(MouseHealth::Error(msg.clone()));
            snap.error = Some(msg);
            return snap;
        }
        snap.name = if dev.product.is_empty() {
            "USB Gaming Mouse".to_string()
        } else {
            dev.product.clone()
        };
        snap.vid = EM915_VID;
        snap.pid = EM915_PID;
        snap.hid_version = format!("{:04X}", dev.version);
        let run = (|| -> Result<(), String> {
            let rate = dev.simple_get(CMD_GET_REPORT_RATE)?;
            snap.report_rate = rate[2];
            let profile = dev.simple_get(CMD_GET_PROFILE)?;
            snap.profile = profile[2];
            let stage = dev.simple_get(CMD_GET_DPI_STAGE)?;
            snap.current_dpi_stage = stage[2];
            let led = dev.simple_get(CMD_GET_LIGHTING)?;
            snap.lighting = MouseLighting {
                effect: led[2],
                option1: led[3],
                option2: led[4],
            };
            let xy = dev.simple_get(CMD_GET_XY)?;
            snap.xy = (xy[2], xy[3]);

            let dpi = dev.bulk_get(CMD_GET_DPI, &[0x01], 1)?;
            if dpi.len() < 8 {
                return Err(format!("DPI 返回长度不足：{}", dpi.len()));
            }
            for i in 0..8 {
                match decode_dpi(dpi[i]) {
                    Some(v) => {
                        snap.dpi[i] = v;
                        snap.dpi_enabled[i] = true;
                    }
                    None => {
                        snap.dpi[i] = 0;
                        snap.dpi_enabled[i] = false;
                    }
                }
            }

            let colors = dev.bulk_get(CMD_GET_COLORS, &[0x01], 1)?;
            if colors.len() < 18 {
                return Err(format!("档位颜色返回长度不足：{}", colors.len()));
            }
            for i in 0..6 {
                snap.colors[i] = [colors[i * 3], colors[i * 3 + 1], colors[i * 3 + 2]];
            }

            snap.matrix = read_matrix(&mut dev)?.to_vec();
            Ok(())
        })();
        match run {
            Ok(()) => {
                snap.health = Some(MouseHealth::Ready);
                snap.connected = true;
                snap.error = None;
            }
            Err(e) => {
                snap.health = Some(MouseHealth::Error(e.clone()));
                snap.error = Some(e);
                snap.connected = false;
            }
        }
        snap
    }

    fn with_device<T>(f: impl FnOnce(&mut Device) -> Result<T, String>) -> Result<T, String> {
        let mut dev = open_device()?.ok_or_else(|| {
            format!(
                "未找到 EM915 控制接口（VID {:04X} / PID {:04X}）",
                EM915_VID, EM915_PID
            )
        })?;
        if !dev.can_write {
            return Err(
                "鼠标控制接口被占用：只能读取，无法下发。请关闭 EM915-4000dpi 官方驱动。"
                    .to_string(),
            );
        }
        f(&mut dev)
    }

    fn dpi_codes(cfg: &ArmouryCfg) -> [u8; 8] {
        let mut out = [0x80u8; 8];
        for i in 0..8 {
            let value = cfg.mouse.dpi.get(i).copied().unwrap_or(0);
            let enabled = cfg.mouse.dpi_enabled.get(i).copied().unwrap_or(false);
            out[i] = encode_dpi(value, enabled && value > 0);
        }
        out
    }

    fn color_bytes(cfg: &ArmouryCfg) -> [u8; 18] {
        let mut out = [0u8; 18];
        for i in 0..6 {
            let hex = cfg
                .mouse
                .colors
                .get(i)
                .map(String::as_str)
                .unwrap_or("#000000");
            let c = crate::interfaces::ui::kit::parse_hex(hex);
            out[i * 3] = c.r();
            out[i * 3 + 1] = c.g();
            out[i * 3 + 2] = c.b();
        }
        out
    }

    fn read_matrix(dev: &mut Device) -> Result<[[u8; 4]; 16], String> {
        let raw = dev.bulk_get(CMD_GET_MATRIX, &[0x00], 2)?;
        if raw.len() < 64 {
            return Err(format!("按键矩阵返回长度不足：{}", raw.len()));
        }
        let mut out = [[0u8; 4]; 16];
        for (i, item) in out.iter_mut().enumerate() {
            *item = [raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]];
        }
        Ok(out)
    }

    pub(super) fn apply_dpi(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            let codes = dpi_codes(cfg);
            dev.set_feature(CMD_SET_DPI, &[0x07, 0x08])?;
            let mut report = [0u8; REPORT_LEN];
            report[1..9].copy_from_slice(&codes);
            dev.write_report(&report)?;
            let colors = color_bytes(cfg);
            dev.set_feature(CMD_SET_COLORS, &[0x01, 0x18])?;
            let mut report = [0u8; REPORT_LEN];
            report[1..19].copy_from_slice(&colors);
            dev.write_report(&report)?;
            let list = (0..6)
                .map(|i| {
                    if cfg.mouse.dpi_enabled.get(i).copied().unwrap_or(false) {
                        cfg.mouse.dpi.get(i).copied().unwrap_or(0).to_string()
                    } else {
                        "关".to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(" / ");
            Ok(format!("鼠标 DPI 已下发：{list}"))
        })
    }

    pub(super) fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            let effect = cfg.mouse.lighting_mode.clamp(1, 4);
            let slider = cfg.mouse.lighting_slider.min(4);
            let (effect, option1, option2) = lighting_packet(effect, slider);
            dev.set_feature(CMD_SET_LIGHTING, &[effect, option1, option2])?;
            if effect == 0 {
                Ok("鼠标灯光已关闭（亮度 0%）".to_string())
            } else {
                Ok(format!(
                    "鼠标灯效已下发：{} · {}",
                    lighting_mode_label(effect),
                    lighting_slider_text(effect, slider)
                ))
            }
        })
    }

    pub(super) fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            let rate = match cfg.mouse.report_rate {
                1 | 2 | 4 | 8 => cfg.mouse.report_rate,
                _ => 2,
            };
            dev.set_feature(CMD_SET_REPORT_RATE, &[rate])?;
            let x = cfg.mouse.xy[0].clamp(20, 200);
            let y = cfg.mouse.xy[1].clamp(20, 200);
            dev.set_feature(CMD_SET_XY, &[x, y])?;
            Ok(format!(
                "鼠标性能已下发：{} · X/Y {} / {}",
                report_rate_label(rate),
                x,
                y
            ))
        })
    }

    pub(super) fn apply_matrix(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            // 先读回设备当前矩阵：只覆盖前 7 个可编辑键，滚轮、宏等其余项保持原样。
            let mut matrix = read_matrix(dev)?;
            for (i, item) in matrix.iter_mut().take(7).enumerate() {
                if let Some(cfg_item) = cfg.mouse.matrix.get(i) {
                    *item = *cfg_item;
                }
            }
            dev.set_feature(CMD_SET_MATRIX, &[0x01, 0x40, 0x08])?;
            let flat: Vec<u8> = matrix
                .iter()
                .flat_map(|item| item.iter().copied())
                .collect();
            let mut first = [0u8; REPORT_LEN];
            first[1..33].copy_from_slice(&flat[..32]);
            dev.write_report(&first)?;
            let mut second = [0u8; REPORT_LEN];
            second[1..33].copy_from_slice(&flat[32..64]);
            dev.write_report(&second)?;
            Ok("鼠标按键矩阵已下发（16 项完整写入，前 7 项可在本页编辑）".to_string())
        })
    }

    pub(super) fn apply_profile(profile: u8) -> Result<String, String> {
        with_device(|dev| {
            dev.set_feature(CMD_SET_PROFILE, &[profile])?;
            Ok(format!("已切换到设备配置 {profile}"))
        })
    }

    pub(super) fn apply_factory_reset() -> Result<String, String> {
        let defaults = crate::infrastructure::config::MouseCfg::default();
        with_device(|dev| {
            // 官方默认：500Hz 回报率 + X/Y 100 / 100。
            dev.set_feature(CMD_SET_REPORT_RATE, &[defaults.report_rate])?;
            dev.set_feature(CMD_SET_XY, &[defaults.xy[0], defaults.xy[1]])?;

            // 8 个 DPI 档位（官方默认前 6 档开启）。
            let dpi = defaults.dpi8();
            let enabled = defaults.dpi_enabled8();
            let mut codes = [0x80u8; 8];
            for i in 0..8 {
                codes[i] = encode_dpi(dpi[i], enabled[i]);
            }
            dev.set_feature(CMD_SET_DPI, &[0x07, 0x08])?;
            let mut report = [0u8; REPORT_LEN];
            report[1..9].copy_from_slice(&codes);
            dev.write_report(&report)?;

            // 6 个档位默认颜色。
            let mut color_data = [0u8; 18];
            for i in 0..6 {
                let hex = defaults
                    .colors
                    .get(i)
                    .map(String::as_str)
                    .unwrap_or("#000000");
                let c = crate::interfaces::ui::kit::parse_hex(hex);
                color_data[i * 3] = c.r();
                color_data[i * 3 + 1] = c.g();
                color_data[i * 3 + 2] = c.b();
            }
            dev.set_feature(CMD_SET_COLORS, &[0x01, 0x18])?;
            let mut report = [0u8; REPORT_LEN];
            report[1..19].copy_from_slice(&color_data);
            dev.write_report(&report)?;

            // 出厂灯效：呼吸 5 秒——与官方 `pD_standard.bin` 的 `ledEffect=2,4,2`
            // 及本机 EM915 实测出厂读数一致（官方 UI 滑杆第 1 档）。
            let (effect, option1, option2) = lighting_packet(2, 1);
            dev.set_feature(CMD_SET_LIGHTING, &[effect, option1, option2])?;

            // 官方默认 16 项按键矩阵。
            let matrix = default_matrix();
            if matrix.len() < 16 {
                return Err("本地默认按键矩阵不完整".to_string());
            }
            dev.set_feature(CMD_SET_MATRIX, &[0x01, 0x40, 0x08])?;
            let flat: Vec<u8> = matrix
                .iter()
                .take(16)
                .flat_map(|item| item.iter().copied())
                .collect();
            let mut first = [0u8; REPORT_LEN];
            first[1..33].copy_from_slice(&flat[..32]);
            dev.write_report(&first)?;
            let mut second = [0u8; REPORT_LEN];
            second[1..33].copy_from_slice(&flat[32..64]);
            dev.write_report(&second)?;
            Ok("鼠标默认配置已写入设备".to_string())
        })?;

        // 官方重置同样会把 Windows 指针 / 双击 / 滚轮恢复默认（SystemParametersInfo）。
        let os_cfg = crate::infrastructure::config::ArmouryCfg {
            mouse: defaults.clone(),
            ..crate::infrastructure::config::ArmouryCfg::default()
        };
        let os_msg = apply_os(&os_cfg)?;
        Ok(format!("鼠标已恢复出厂设置：{os_msg}"))
    }

    pub(super) fn read_os() -> MouseOsInfo {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES,
        };
        let mut info = MouseOsInfo::default();
        unsafe {
            let mut speed: i32 = 0;
            if SystemParametersInfoW(
                SPI_GETMOUSESPEED,
                0,
                &mut speed as *mut i32 as *mut c_void,
                0,
            ) != 0
            {
                info.speed = speed.clamp(1, 20) as u8;
            }
            let mut dbl: u32 = 0;
            const SPI_GETDOUBLECLICKTIME: u32 = 0x0020;
            if SystemParametersInfoW(
                SPI_GETDOUBLECLICKTIME,
                0,
                &mut dbl as *mut u32 as *mut c_void,
                0,
            ) != 0
            {
                info.double_click_ms = dbl.clamp(100, 2000) as u16;
            }
            let mut lines: u32 = 0;
            if SystemParametersInfoW(
                SPI_GETWHEELSCROLLLINES,
                0,
                &mut lines as *mut u32 as *mut c_void,
                0,
            ) != 0
            {
                info.scroll_lines = if lines == u32::MAX {
                    0
                } else {
                    lines.min(u16::MAX as u32) as u16
                };
            }
        }
        info
    }

    pub(super) fn apply_os(cfg: &ArmouryCfg) -> Result<String, String> {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDOUBLECLICKTIME,
            SPI_SETMOUSESPEED, SPI_SETWHEELSCROLLLINES,
        };
        let flags = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
        let speed = cfg.mouse.cursor_speed.clamp(1, 20) as u32;
        let dbl = cfg.mouse.double_click_ms.clamp(200, 900) as u32;
        let lines = if cfg.mouse.scroll_lines == 0 {
            u32::MAX
        } else {
            cfg.mouse.scroll_lines as u32
        };
        unsafe {
            let ok_speed =
                SystemParametersInfoW(SPI_SETMOUSESPEED, speed, std::ptr::null_mut(), flags);
            let ok_dbl =
                SystemParametersInfoW(SPI_SETDOUBLECLICKTIME, dbl, std::ptr::null_mut(), flags);
            let ok_lines =
                SystemParametersInfoW(SPI_SETWHEELSCROLLLINES, lines, std::ptr::null_mut(), flags);
            if ok_speed == 0 || ok_dbl == 0 || ok_lines == 0 {
                return Err("部分 Windows 鼠标设置写入失败".to_string());
            }
        }
        Ok(format!(
            "Windows 鼠标设置已更新：指针速度 {} · 双击 {} ms · 滚轮 {}",
            speed,
            dbl,
            if cfg.mouse.scroll_lines == 0 {
                "一屏".to_string()
            } else {
                format!("{} 行", cfg.mouse.scroll_lines)
            }
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_codec_matches_official_defaults() {
        let values = default_dpi_values();
        let enabled = default_dpi_enabled();
        let codes: Vec<u8> = (0..8).map(|i| encode_dpi(values[i], enabled[i])).collect();
        assert_eq!(codes, vec![0x04, 0x09, 0x13, 0x1D, 0x27, 0x5D, 0x80, 0x80]);
        for i in 0..6 {
            assert_eq!(decode_dpi(codes[i]), Some(values[i]));
        }
        assert_eq!(decode_dpi(0x80), None);
    }

    #[test]
    fn dpi_codec_handles_high_range() {
        assert_eq!(encode_dpi(5200, true), 0x40 | 25);
        assert_eq!(decode_dpi(0x40 | 25), Some(5200));
        assert_eq!(encode_dpi(9900, true), 0x40 | 48);
        assert_eq!(decode_dpi(0x40 | 48), Some(9800));
        assert_eq!(snap_dpi(5100), 5200);
        assert_eq!(snap_dpi(4949), 4900);
    }

    #[test]
    fn lighting_packet_matches_official_main_qml() {
        // 常亮：0% 关闭，其余 25/50/75/100% -> 2/4/6/10。
        assert_eq!(lighting_packet(1, 0), (0, 0, 0));
        assert_eq!(lighting_packet(1, 1), (1, 2, 2));
        assert_eq!(lighting_packet(1, 2), (1, 4, 2));
        assert_eq!(lighting_packet(1, 3), (1, 6, 2));
        assert_eq!(lighting_packet(1, 4), (1, 10, 2));
        // 呼吸：4..8 秒 -> 5..1。
        assert_eq!(lighting_packet(2, 0), (2, 5, 2));
        assert_eq!(lighting_packet(2, 4), (2, 1, 2));
        // 霓虹 / 指动：3..15 秒 -> 6..30。
        assert_eq!(lighting_packet(3, 0), (3, 6, 2));
        assert_eq!(lighting_packet(3, 4), (3, 30, 2));
        assert_eq!(lighting_packet(4, 2), (4, 18, 2));
    }

    #[test]
    fn lighting_ui_state_decodes_official_values() {
        assert_eq!(lighting_ui_state(0, 0), (1, 0));
        assert_eq!(lighting_ui_state(1, 0xFF), (1, 0));
        assert_eq!(lighting_ui_state(1, 2), (1, 1));
        assert_eq!(lighting_ui_state(1, 10), (1, 4));
        assert_eq!(lighting_ui_state(2, 5), (2, 0));
        assert_eq!(lighting_ui_state(2, 1), (2, 4));
        assert_eq!(lighting_ui_state(3, 30), (3, 4));
        assert_eq!(lighting_ui_state(4, 6), (4, 0));
    }

    #[test]
    fn binding_labels_cover_default_matrix() {
        let matrix = default_matrix();
        assert_eq!(binding_label(&matrix[0]), "鼠标左键");
        assert_eq!(binding_label(&matrix[3]), "前进");
        assert_eq!(binding_label(&matrix[4]), "后退");
        assert_eq!(binding_label(&matrix[5]), "DPI +");
        assert_eq!(binding_label(&matrix[14]), "滚轮上");
        assert_eq!(binding_label(&[0, 0, 0x04, 0]), "键盘 A");
        assert_eq!(binding_label(&[0, 0, 0, 0]), "按键关闭");
    }

    #[test]
    fn binding_labels_cover_official_key_menu() {
        assert_eq!(binding_label(&[0x0A, 0xF0, 0x20, 0x03]), "火力键");
        assert_eq!(binding_label(&[0x03, 0x00, 0xCD, 0x00]), "播放 / 暂停");
        assert_eq!(binding_label(&[0x03, 0x00, 0xE9, 0x00]), "音量 +");
        assert_eq!(binding_label(&[0x00, 0x00, 0xE0, 0x06]), "Ctrl+C");
        assert_eq!(binding_label(&[0x00, 0x00, 0xE3, 0x07]), "Win+D");
        assert_eq!(
            binding_label(&[0x00, 0x04, 0x2C, 0x1B]),
            "最大化（Alt+Space, X）"
        );
    }

    #[test]
    fn feature_packet_checksum() {
        let p = win::feature_packet(CMD_SET_LIGHTING, &[2, 1, 2]).expect("packet");
        assert_eq!(p, [0x00, 0x0D, 0x02, 0x01, 0x02, 0, 0, 0, 0xED]);
        let p = win::feature_packet(CMD_GET_DPI, &[0x01]).expect("packet");
        assert_eq!(p, [0x00, 0x91, 0x01, 0, 0, 0, 0, 0, 0x6D]);
    }

    /// 只读硬件冒烟测试：需要本机接着 EM915，且官方驱动已关闭。
    /// `cargo test --lib em915_probe_smoke -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn em915_probe_smoke() {
        let snap = sample(&ArmouryCfg::default());
        eprintln!(
            "health={:?} name={:?} hid={} rate={} dpi={:?} xy={:?} led={:?}",
            snap.health,
            snap.name,
            snap.hid_version,
            snap.report_rate,
            &snap.dpi[..6],
            snap.xy,
            snap.lighting
        );
        assert!(snap.health_ok(), "mouse probe failed: {:?}", snap.health);
    }

    /// 写入冒烟：把回报率切到官方的 500Hz，并把当前按键矩阵原样写回。
    /// 需要真实 EM915 且官方驱动已关闭；默认 ignored，避免 CI / 无设备环境误跑。
    #[test]
    #[ignore]
    fn em915_write_roundtrip_smoke() {
        let before = sample(&ArmouryCfg::default());
        assert!(
            before.health_ok(),
            "mouse probe failed: {:?}",
            before.health
        );
        assert!(
            before.matrix.iter().all(|item| item[0] != 0x09),
            "设备当前含宏项，跳过矩阵写回测试"
        );

        let mut cfg = ArmouryCfg::default();
        cfg.mouse.report_rate = 2;
        apply_performance(&cfg).expect("write report rate");
        let after_rate = sample(&ArmouryCfg::default());
        assert_eq!(after_rate.report_rate, 2, "report rate not persisted");

        cfg.mouse.dpi = before.dpi.to_vec();
        cfg.mouse.dpi_enabled = before.dpi_enabled.to_vec();
        cfg.mouse.colors = before
            .colors
            .iter()
            .map(|rgb| format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]))
            .collect();
        apply_dpi(&cfg).expect("write dpi");
        let after_dpi = sample(&ArmouryCfg::default());
        assert_eq!(after_dpi.dpi, before.dpi, "dpi roundtrip mismatch");
        assert_eq!(after_dpi.colors, before.colors, "colors roundtrip mismatch");

        cfg.mouse.matrix = before.matrix.clone();
        apply_matrix(&cfg).expect("write matrix");
        let after_matrix = sample(&ArmouryCfg::default());
        assert_eq!(
            after_matrix.matrix, before.matrix,
            "matrix roundtrip mismatch"
        );
    }
}
