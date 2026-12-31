//! 硬件域纯快照、协议常量与格式化工具。

use serde::{Deserialize, Serialize};

/// Aura 服务探测结果，直接驱动 UI 的空状态文案。
#[derive(Clone, Debug, PartialEq)]
pub enum AuraHealth {
    /// 服务可用，已读到设备清单。
    Ready,
    /// 非 Windows。
    Unsupported(&'static str),
    /// 服务未安装 / 未运行。
    Missing(String),
}

impl AuraHealth {
    pub fn ok(&self) -> bool {
        matches!(self, AuraHealth::Ready)
    }
    pub fn summary(&self) -> String {
        match self {
            AuraHealth::Ready => "Aura 服务在线".to_string(),
            AuraHealth::Unsupported(why) => format!("当前平台不支持：{why}"),
            AuraHealth::Missing(why) => format!("Aura 服务不可用：{why}"),
        }
    }
}

/// 一台灯效设备。
#[derive(Clone, Debug, PartialEq)]
pub struct AuraDevice {
    pub kind: String,
    pub model: String,
    pub manufacture: String,
    pub leds: u32,
    pub width: u32,
    pub height: u32,
    pub index: u32,
}

impl AuraDevice {
    /// 稳定的逐设备配置键：类型 + 设备序号。
    pub fn key(&self) -> String {
        Self::key_for(&self.kind, self.index)
    }

    pub fn key_for(kind: &str, index: u32) -> String {
        format!("{kind}#{index}")
    }

    pub fn display_name(&self) -> String {
        if self.model.is_empty() || self.model == "Unkown" {
            format!("{} #{}", self.kind, self.index + 1)
        } else if self.kind == "AddressableStrip" {
            format!("{} #{}", self.model, self.index + 1)
        } else {
            self.model.clone()
        }
    }
    pub fn icon(&self) -> &'static str {
        match self.kind.as_str() {
            "Mainboard_Master" => "▦",
            "AddressableStrip" => "✳",
            "WallPaper" => "◱",
            _ => "◈",
        }
    }
}

/// 一种灯效模式（来自 `get_QueryAllDeviceCap`）。
#[derive(Clone, Debug, PartialEq)]
pub struct LightMode {
    pub key: u32,
    pub name: String,
    pub can_color: bool,
    pub can_speed: bool,
    pub can_direction: bool,
}

/// Aura 实时状态快照。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuraSnapshot {
    pub health: Option<AuraHealth>,
    pub devices: Vec<AuraDevice>,
    pub modes: Vec<LightMode>,
    pub led_count: u32,
    /// 当前是否是独占态（独占时 Armoury Crate 自己会失联）。
    pub exclusive: bool,
    /// 当前模式名（解析自状态 XML）。
    pub active_mode: Option<String>,
    /// 当前颜色（`#RRGGBB`），状态 XML 里是 HSL。
    pub active_color: Option<String>,
    pub brightness: u8,
    pub speed: u8,
    /// 状态 XML 的 Group S0 中出现过 LED 节点的设备键。
    ///
    /// 只有这些设备能在同步组里被单独熄灭；例如本机 WallPaper 不在 Group 中，
    /// UI 会禁用它的开关并明说 Aura 没有提供独立通道。
    pub switchable_devices: std::collections::BTreeSet<String>,
    /// 采样时间（用于 UI 显示「x 秒前更新」）。
    pub sampled: Option<std::time::Instant>,
}

/// 风扇通道（只读标定数据）。
#[derive(Clone, Debug, PartialEq)]
pub struct FanChannel {
    pub index: u32,
    pub name: String,
    pub max_rpm: u32,
    pub min_duty: u32,
    pub curve: Vec<(u8, u8)>,
}

/// Fan Xpert 只读快照。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FanSnapshot {
    /// 读取失败时的原因（普通会话没有 ASUS 目录 / 文件）。
    pub error: Option<String>,
    pub channels: Vec<FanChannel>,
    pub profiles: Vec<String>,
    /// 当前生效预设（从配置读，不是设备读）。
    pub active_profile: String,
    /// 是否有权限真正下发曲线（本机：false）。
    pub can_write: bool,
    pub sampled: Option<std::time::Instant>,
}

/// 系统概览：控制面板的 4 个指标。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SystemSnapshot {
    pub cpu_name: String,
    pub cpu_load: f32,
    pub mem_used_gb: f32,
    pub mem_total_gb: f32,
    pub gpu_name: String,
    /// 温度读数；没有可信来源时保持 `None`，UI 显示 `n/a` 而不是 0。
    pub cpu_temp_c: Option<f32>,
    pub gpu_temp_c: Option<f32>,
}

/// 后台采样线程回传的一条消息。

pub const MIN_THRESHOLD: u32 = 500;

/// 单个正在运行的 `ADU.exe` 进程快照。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AduProcessInfo {
    pub pid: u32,
    pub handles: u32,
    pub working_set_mb: u32,
    pub over_threshold: bool,
}

/// 一条已执行（自动或手动）的 `ADU.exe` 强制结束记录。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct AduKillEvent {
    pub timestamp: String,
    pub pid: u32,
    pub handles: u32,
    pub threshold: u32,
    pub working_set_mb: u32,
    pub auto: bool,
    pub success: bool,
    pub message: String,
}

/// 提供给 UI 页面的只读状态快照。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AduGuardSnapshot {
    pub supported: bool,
    pub monitoring: bool,
    pub processes: Vec<AduProcessInfo>,
    pub current_handles: u32,
    pub peak_handles: u32,
    pub handle_history: Vec<f32>,
    pub total_kills: u64,
    pub kill_history: Vec<AduKillEvent>,
    pub last_check_time: Option<String>,
    pub needs_admin: bool,
    pub last_note: Option<String>,
}


pub fn effective_threshold(threshold: u32) -> u32 {
    threshold.max(MIN_THRESHOLD)
}

pub fn format_handles(n: u32) -> String {
    let digits = n.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub mod keyboard {
    use std::time::Instant;
/// ATK 键盘的 HID 厂商 ID。
pub const ATK_VID: u16 = 0x373B;
/// YOGO75 PRO 的产品 ID（用于 UI 展示；枚举时按 UsagePage 匹配）。
pub const YOGO75_PRO_PID: u16 = 0x119B;
/// Evision V2 单包数据区长度。
pub const DATA_LEN: usize = 56;
/// 一个矩阵 bank 的字节数。
pub const BANK_BYTES: usize = 56;
/// 键盘矩阵 bank 数（7 × 56 = 392 字节）。
pub const MATRIX_BANKS: usize = 7;
/// 完整矩阵字节数。
pub const MATRIX_BYTES: usize = MATRIX_BANKS * BANK_BYTES;
/// 物理键位表中的最大索引数（131 个三元组）。
pub const MATRIX_KEYS: usize = 131;


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyboardHealth {
    Ready,
    Unsupported(String),
    Missing(String),
    Error(String),
    Disabled,
}

impl KeyboardHealth {
    pub fn ok(&self) -> bool {
        matches!(self, KeyboardHealth::Ready)
    }

    pub fn summary(&self) -> String {
        match self {
            KeyboardHealth::Ready => "键盘已连接".to_string(),
            KeyboardHealth::Unsupported(why) => format!("当前平台不支持：{why}"),
            KeyboardHealth::Missing(why) => format!("未检测到键盘：{why}"),
            KeyboardHealth::Error(why) => format!("键盘通信失败：{why}"),
            KeyboardHealth::Disabled => "键盘页已关闭（可在硬件设置中开启）".to_string(),
        }
    }
}

/// 键位三元组：`[class, code, code1]`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyTriplet {
    pub class: u8,
    pub code: u8,
    pub code1: u8,
}

impl KeyTriplet {
    pub fn new(class: u8, code: u8, code1: u8) -> Self {
        Self { class, code, code1 }
    }

    pub fn is_zero(&self) -> bool {
        self.class == 0 && self.code == 0 && self.code1 == 0
    }

    pub fn bytes(&self) -> [u8; 3] {
        [self.class, self.code, self.code1]
    }
}

/// `0x14` 读到的键盘功能配置（照明 + 性能字段）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyboardKeyFunc {
    pub raw: Vec<u8>,
    pub profile: u8,
    pub led_on: bool,
    pub led_mode: u8,
    pub brightness: u8,
    pub speed: u8,
    pub colorful: bool,
    pub color: [u8; 3],
    pub six_key: bool,
    pub mac_win: bool,
    pub win_lock: bool,
    pub wasd_exchange: bool,
    pub scan_delay: u8,
    pub layer: u8,
    pub sleep_time: u32,
    /// 点阵屏开关（`LedTFTOnOff=0` 表示开启）。
    pub dot_on: bool,
    pub dot_mode: u8,
    pub dot_brightness: u8,
    /// 固件存储速度（0..=6，界面显示速度为 `6 - 该值`）。
    pub dot_speed: u8,
    pub dot_colorful: bool,
    pub dot_color_index: u8,
    pub dot_color: [u8; 3],
}

impl KeyboardKeyFunc {
    /// 解析 `0x14` 返回的 56 字节数据。越界字段按 0 处理（设备固件可能截短）。
    pub fn parse(raw: &[u8]) -> Self {
        let byte = |i: usize| raw.get(i).copied().unwrap_or(0);
        let sleep = byte(46) as u32 | (byte(47) as u32) << 8 | (byte(48) as u32) << 16;
        Self {
            raw: raw.to_vec(),
            profile: byte(0),
            // 实测 `ledOnOff=0` 表示灯效开启，写入时也固定为 0；模式 0 负责熄灭。
            led_on: byte(1) == 0,
            led_mode: byte(2),
            brightness: byte(3),
            speed: byte(4),
            colorful: byte(5) != 0,
            color: [byte(7), byte(8), byte(9)],
            // `sixKeyNoPunch` 在固件里是反相存储：0 = 开启、1 = 关闭。
            six_key: byte(38) == 0,
            mac_win: byte(39) != 0,
            win_lock: byte(40) != 0,
            wasd_exchange: byte(41) != 0,
            scan_delay: byte(42),
            layer: byte(43),
            sleep_time: sleep,
            dot_on: byte(29) == 0,
            dot_mode: byte(30),
            dot_brightness: byte(31),
            dot_speed: byte(32),
            dot_colorful: byte(33) != 0,
            dot_color_index: byte(34),
            dot_color: [byte(35), byte(36), byte(37)],
        }
    }

    /// 把结构体字段写回原始数据（保留未识别字节，避免误伤固件私有字段）。
    pub fn to_raw(&self) -> Vec<u8> {
        let mut raw = if self.raw.len() >= DATA_LEN {
            self.raw[..DATA_LEN].to_vec()
        } else {
            let mut v = vec![0u8; DATA_LEN];
            v[..self.raw.len()].copy_from_slice(&self.raw);
            v
        };
        let mut put = |i: usize, v: u8| {
            if i < DATA_LEN {
                raw[i] = v;
            }
        };
        put(0, self.profile);
        put(1, if self.led_on { 0 } else { 1 });
        put(2, self.led_mode);
        put(3, self.brightness);
        put(4, self.speed);
        put(5, self.colorful as u8);
        put(7, self.color[0]);
        put(8, self.color[1]);
        put(9, self.color[2]);
        put(38, if self.six_key { 0 } else { 1 });
        put(39, self.mac_win as u8);
        put(40, self.win_lock as u8);
        put(41, self.wasd_exchange as u8);
        put(42, self.scan_delay);
        put(43, self.layer);
        put(46, (self.sleep_time & 0xFF) as u8);
        put(47, ((self.sleep_time >> 8) & 0xFF) as u8);
        put(48, ((self.sleep_time >> 16) & 0xFF) as u8);
        put(29, if self.dot_on { 0 } else { 1 });
        put(30, self.dot_mode);
        put(31, self.dot_brightness);
        put(32, self.dot_speed);
        put(33, self.dot_colorful as u8);
        put(34, self.dot_color_index);
        put(35, self.dot_color[0]);
        put(36, self.dot_color[1]);
        put(37, self.dot_color[2]);
        raw
    }
}

/// 键盘设备信息（`0x12`）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyboardInfo {
    pub vid: u16,
    pub pid: u16,
    pub firmware: String,
    pub protocol: u8,
    pub profile: u8,
    pub keyboard_type: u8,
    pub has_key_light: bool,
    pub light_mode_count: u8,
    pub max_brightness: u8,
    pub max_speed: u8,
}

impl KeyboardInfo {
    pub fn parse(raw: &[u8]) -> Self {
        let byte = |i: usize| raw.get(i).copied().unwrap_or(0);
        Self {
            vid: (byte(3) as u16) << 8 | byte(2) as u16,
            pid: (byte(5) as u16) << 8 | byte(4) as u16,
            // ATK 前端把高位字节当作小数点前的版本号、低位字节两位十六进制。
            firmware: format!("{:X}.{:02X}", byte(7), byte(6)),
            protocol: byte(8),
            profile: byte(9),
            keyboard_type: byte(11),
            has_key_light: byte(14) == 1,
            light_mode_count: byte(15),
            max_brightness: byte(16).max(1),
            max_speed: byte(17),
        }
    }
}

/// 键盘只读快照。矩阵为 131 个三元组，不足补零。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyboardSnapshot {
    pub health: Option<KeyboardHealth>,
    pub name: String,
    pub vid: u16,
    pub pid: u16,
    pub firmware: String,
    pub protocol: u8,
    pub keyboard_type: u8,
    pub max_brightness: u8,
    pub max_speed: u8,
    pub light_mode_count: u8,
    pub has_key_light: bool,
    pub connected: bool,
    pub keyfunc: Option<KeyboardKeyFunc>,
    pub default_base: Vec<KeyTriplet>,
    pub current_base: Vec<KeyTriplet>,
    pub default_fn: Vec<KeyTriplet>,
    pub current_fn: Vec<KeyTriplet>,
    pub error: Option<String>,
    pub sampled: Option<Instant>,
}

impl KeyboardSnapshot {
    /// 当前基础层有效键位：当前层非零优先，否则回退默认矩阵。
    pub fn effective_base(&self, index: usize) -> KeyTriplet {
        effective_triplet(&self.current_base, &self.default_base, index)
    }

    /// 当前 Fn 层有效键位。
    pub fn effective_fn(&self, index: usize) -> KeyTriplet {
        effective_triplet(&self.current_fn, &self.default_fn, index)
    }

    pub fn effective(&self, layer: u8, index: usize) -> KeyTriplet {
        if layer == 0 {
            self.effective_base(index)
        } else {
            self.effective_fn(index)
        }
    }

    /// 基础层是否有用户自定义（当前矩阵存在非零三元组）。
    pub fn base_customized(&self) -> bool {
        (0..MATRIX_KEYS).any(|i| {
            self.effective_base(i) != self.default_base.get(i).copied().unwrap_or_default()
        })
    }

    pub fn fn_customized(&self) -> bool {
        (0..MATRIX_KEYS)
            .any(|i| self.effective_fn(i) != self.default_fn.get(i).copied().unwrap_or_default())
    }

    pub fn health_ok(&self) -> bool {
        self.health
            .as_ref()
            .map(KeyboardHealth::ok)
            .unwrap_or(false)
    }
}

pub fn effective_triplet(current: &[KeyTriplet], default: &[KeyTriplet], index: usize) -> KeyTriplet {
    let cur = current.get(index).copied().unwrap_or_default();
    let def = default.get(index).copied().unwrap_or_default();
    // 固件把“当前矩阵”存成按字节的增量：某个字节为 0 表示该字节沿用默认值。
    // 因此必须按字节回退，不能把整个三元组当作“有改过 / 没改过”。
    KeyTriplet {
        class: if cur.class != 0 { cur.class } else { def.class },
        code: if cur.code != 0 { cur.code } else { def.code },
        code1: if cur.code1 != 0 { cur.code1 } else { def.code1 },
    }
}

/// 灯效模式表（与设备 `light_mode_count=21` 对应）。
pub const LIGHT_MODES: &[(u8, &str)] = &[
    (0, "关闭"),
    (1, "流光 1"),
    (2, "彩色呼吸"),
    (3, "呼吸"),
    (4, "彩虹"),
    (5, "点亮"),
    (6, "彩色旋涡 1"),
    (7, "流光 2"),
    (8, "流光 4"),
    (9, "频谱波动 1"),
    (10, "频谱波动 2"),
    (11, "频谱波动 3"),
    (12, "霓虹"),
    (13, "云爆"),
    (14, "彩色旋涡 2"),
    (15, "彩色飘带"),
    (16, "频谱扩散 1"),
    (17, "彩虹交汇"),
    (18, "频谱扩散 2"),
    (19, "流光 3"),
    (20, "动态彩虹"),
];

pub fn mode_label(mode: u8) -> &'static str {
    LIGHT_MODES
        .iter()
        .find(|(id, _)| *id == mode)
        .map(|(_, name)| *name)
        .unwrap_or("未知模式")
}


}

pub mod mouse {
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

}
