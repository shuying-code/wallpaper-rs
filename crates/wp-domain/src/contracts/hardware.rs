//! 硬件域纯快照、协议常量与格式化工具。

use serde::{Deserialize, Serialize}; // 引入模块 serde::

/// Aura 服务探测结果，直接驱动 UI 的空状态文案。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub enum AuraHealth { // 定义枚举 AuraHealth
    /// 服务可用，已读到设备清单。
    Ready, // 构造或分支 Ready
    /// 非 Windows。
    Unsupported(&'static str), // 调用 Unsupported
    /// 服务未安装 / 未运行。
    Missing(String), // 调用 Missing
} // 结束代码块

impl AuraHealth { // 实现方法或特征
    pub fn ok(&self) -> bool { // 定义公开函数 ok
        matches!(self, AuraHealth::Ready) // 执行语句
    } // 结束代码块
    pub fn summary(&self) -> String { // 定义公开函数 summary
        match self { // 模式匹配分支
            AuraHealth::Ready => "Aura 服务在线".to_string(), // 匹配分支处理
            AuraHealth::Unsupported(why) => format!("当前平台不支持：{why}"), // 匹配分支处理
            AuraHealth::Missing(why) => format!("Aura 服务不可用：{why}"), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一台灯效设备。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct AuraDevice { // 定义结构体 AuraDevice
    pub kind: String, // 字段/参数 kind
    pub model: String, // 字段/参数 model
    pub manufacture: String, // 字段/参数 manufacture
    pub leds: u32, // 字段/参数 leds
    pub width: u32, // 字段/参数 width
    pub height: u32, // 字段/参数 height
    pub index: u32, // 字段/参数 index
} // 结束代码块

impl AuraDevice { // 实现方法或特征
    /// 稳定的逐设备配置键：类型 + 设备序号。
    pub fn key(&self) -> String { // 定义公开函数 key
        Self::key_for(&self.kind, self.index) // 执行语句
    } // 结束代码块

    pub fn key_for(kind: &str, index: u32) -> String { // 定义公开函数 key_for
        format!("{kind}#{index}") // 格式化字符串
    } // 结束代码块

    pub fn display_name(&self) -> String { // 定义公开函数 display_name
        if self.model.is_empty() || self.model == "Unkown" { // 条件判断
            format!("{} #{}", self.kind, self.index + 1) // 格式化字符串
        } else if self.kind == "AddressableStrip" { // 否则若满足条件
            format!("{} #{}", self.model, self.index + 1) // 格式化字符串
        } else { // 否则分支
            self.model.clone() // 执行语句
        } // 结束代码块
    } // 结束代码块
    pub fn icon(&self) -> &'static str { // 定义公开函数 icon
        match self.kind.as_str() { // 模式匹配分支
            "Mainboard_Master" => "▦", // 匹配分支处理
            "AddressableStrip" => "✳", // 匹配分支处理
            "WallPaper" => "◱", // 匹配分支处理
            _ => "◈", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一种灯效模式（来自 `get_QueryAllDeviceCap`）。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct LightMode { // 定义结构体 LightMode
    pub key: u32, // 字段/参数 key
    pub name: String, // 字段/参数 name
    pub can_color: bool, // 字段/参数 can_color
    pub can_speed: bool, // 字段/参数 can_speed
    pub can_direction: bool, // 字段/参数 can_direction
} // 结束代码块

/// Aura 实时状态快照。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct AuraSnapshot { // 定义结构体 AuraSnapshot
    pub health: Option<AuraHealth>, // 字段/参数 health
    pub devices: Vec<AuraDevice>, // 字段/参数 devices
    pub modes: Vec<LightMode>, // 字段/参数 modes
    pub led_count: u32, // 字段/参数 led_count
    /// 当前是否是独占态（独占时 Armoury Crate 自己会失联）。
    pub exclusive: bool, // 字段/参数 exclusive
    /// 当前模式名（解析自状态 XML）。
    pub active_mode: Option<String>, // 字段/参数 active_mode
    /// 当前颜色（`#RRGGBB`），状态 XML 里是 HSL。
    pub active_color: Option<String>, // 字段/参数 active_color
    pub brightness: u8, // 字段/参数 brightness
    pub speed: u8, // 字段/参数 speed
    /// 状态 XML 的 Group S0 中出现过 LED 节点的设备键。
    ///
    /// 只有这些设备能在同步组里被单独熄灭；例如本机 WallPaper 不在 Group 中，
    /// UI 会禁用它的开关并明说 Aura 没有提供独立通道。
    pub switchable_devices: std::collections::BTreeSet<String>, // 字段/参数 switchable_devices
    /// 采样时间（用于 UI 显示「x 秒前更新」）。
    pub sampled: Option<std::time::Instant>, // 字段/参数 sampled
} // 结束代码块

/// 风扇通道（只读标定数据）。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct FanChannel { // 定义结构体 FanChannel
    pub index: u32, // 字段/参数 index
    pub name: String, // 字段/参数 name
    pub max_rpm: u32, // 字段/参数 max_rpm
    pub min_duty: u32, // 字段/参数 min_duty
    pub curve: Vec<(u8, u8)>, // 字段/参数 curve
} // 结束代码块

/// Fan Xpert 只读快照。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct FanSnapshot { // 定义结构体 FanSnapshot
    /// 读取失败时的原因（普通会话没有 ASUS 目录 / 文件）。
    pub error: Option<String>, // 字段/参数 error
    pub channels: Vec<FanChannel>, // 字段/参数 channels
    pub profiles: Vec<String>, // 字段/参数 profiles
    /// 当前生效预设（从配置读，不是设备读）。
    pub active_profile: String, // 字段/参数 active_profile
    /// 是否有权限真正下发曲线（本机：false）。
    pub can_write: bool, // 字段/参数 can_write
    pub sampled: Option<std::time::Instant>, // 字段/参数 sampled
} // 结束代码块

/// 系统概览：控制面板的 4 个指标。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct SystemSnapshot { // 定义结构体 SystemSnapshot
    pub cpu_name: String, // 字段/参数 cpu_name
    pub cpu_load: f32, // 字段/参数 cpu_load
    pub mem_used_gb: f32, // 字段/参数 mem_used_gb
    pub mem_total_gb: f32, // 字段/参数 mem_total_gb
    pub gpu_name: String, // 字段/参数 gpu_name
    /// 温度读数；没有可信来源时保持 `None`，UI 显示 `n/a` 而不是 0。
    pub cpu_temp_c: Option<f32>, // 字段/参数 cpu_temp_c
    pub gpu_temp_c: Option<f32>, // 字段/参数 gpu_temp_c
} // 结束代码块

/// 后台采样线程回传的一条消息。

pub const MIN_THRESHOLD: u32 = 500; // 定义常量 MIN_THRESHOLD

/// 单个正在运行的 `ADU.exe` 进程快照。
#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct AduProcessInfo { // 定义结构体 AduProcessInfo
    pub pid: u32, // 字段/参数 pid
    pub handles: u32, // 字段/参数 handles
    pub working_set_mb: u32, // 字段/参数 working_set_mb
    pub over_threshold: bool, // 字段/参数 over_threshold
} // 结束代码块

/// 一条已执行（自动或手动）的 `ADU.exe` 强制结束记录。
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct AduKillEvent { // 定义结构体 AduKillEvent
    pub timestamp: String, // 字段/参数 timestamp
    pub pid: u32, // 字段/参数 pid
    pub handles: u32, // 字段/参数 handles
    pub threshold: u32, // 字段/参数 threshold
    pub working_set_mb: u32, // 字段/参数 working_set_mb
    pub auto: bool, // 字段/参数 auto
    pub success: bool, // 字段/参数 success
    pub message: String, // 字段/参数 message
} // 结束代码块

/// 提供给 UI 页面的只读状态快照。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct AduGuardSnapshot { // 定义结构体 AduGuardSnapshot
    pub supported: bool, // 字段/参数 supported
    pub monitoring: bool, // 字段/参数 monitoring
    pub processes: Vec<AduProcessInfo>, // 字段/参数 processes
    pub current_handles: u32, // 字段/参数 current_handles
    pub peak_handles: u32, // 字段/参数 peak_handles
    pub handle_history: Vec<f32>, // 字段/参数 handle_history
    pub total_kills: u64, // 字段/参数 total_kills
    pub kill_history: Vec<AduKillEvent>, // 字段/参数 kill_history
    pub last_check_time: Option<String>, // 字段/参数 last_check_time
    pub needs_admin: bool, // 字段/参数 needs_admin
    pub last_note: Option<String>, // 字段/参数 last_note
} // 结束代码块


pub fn effective_threshold(threshold: u32) -> u32 { // 定义公开函数 effective_threshold
    threshold.max(MIN_THRESHOLD) // 执行语句
} // 结束代码块

pub fn format_handles(n: u32) -> String { // 定义公开函数 format_handles
    let digits = n.to_string(); // 绑定变量 digits
    let len = digits.len(); // 绑定变量 len
    let mut out = String::with_capacity(len + len / 3); // 声明可变变量 out
    for (i, ch) in digits.chars().enumerate() { // 遍历循环
        if i > 0 && (len - i) % 3 == 0 { // 条件判断
            out.push(','); // 执行语句
        } // 结束代码块
        out.push(ch); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

pub mod keyboard { // 声明子模块 keyboard
    use std::time::Instant; // 引入模块 std::time::Instant
/// ATK 键盘的 HID 厂商 ID。
pub const ATK_VID: u16 = 0x373B; // 定义常量 ATK_VID
/// YOGO75 PRO 的产品 ID（用于 UI 展示；枚举时按 UsagePage 匹配）。
pub const YOGO75_PRO_PID: u16 = 0x119B; // 定义常量 YOGO75_PRO_PID
/// Evision V2 单包数据区长度。
pub const DATA_LEN: usize = 56; // 定义常量 DATA_LEN
/// 一个矩阵 bank 的字节数。
pub const BANK_BYTES: usize = 56; // 定义常量 BANK_BYTES
/// 键盘矩阵 bank 数（7 × 56 = 392 字节）。
pub const MATRIX_BANKS: usize = 7; // 定义常量 MATRIX_BANKS
/// 完整矩阵字节数。
pub const MATRIX_BYTES: usize = MATRIX_BANKS * BANK_BYTES; // 定义常量 MATRIX_BYTES
/// 物理键位表中的最大索引数（131 个三元组）。
pub const MATRIX_KEYS: usize = 131; // 定义常量 MATRIX_KEYS


#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum KeyboardHealth { // 定义枚举 KeyboardHealth
    Ready, // 构造或分支 Ready
    Unsupported(String), // 调用 Unsupported
    Missing(String), // 调用 Missing
    Error(String), // 调用 Error
    Disabled, // 构造或分支 Disabled
} // 结束代码块

impl KeyboardHealth { // 实现方法或特征
    pub fn ok(&self) -> bool { // 定义公开函数 ok
        matches!(self, KeyboardHealth::Ready) // 执行语句
    } // 结束代码块

    pub fn summary(&self) -> String { // 定义公开函数 summary
        match self { // 模式匹配分支
            KeyboardHealth::Ready => "键盘已连接".to_string(), // 匹配分支处理
            KeyboardHealth::Unsupported(why) => format!("当前平台不支持：{why}"), // 匹配分支处理
            KeyboardHealth::Missing(why) => format!("未检测到键盘：{why}"), // 匹配分支处理
            KeyboardHealth::Error(why) => format!("键盘通信失败：{why}"), // 匹配分支处理
            KeyboardHealth::Disabled => "键盘页已关闭（可在硬件设置中开启）".to_string(), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 键位三元组：`[class, code, code1]`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] // 派生常用特征实现
pub struct KeyTriplet { // 定义结构体 KeyTriplet
    pub class: u8, // 字段/参数 class
    pub code: u8, // 字段/参数 code
    pub code1: u8, // 字段/参数 code1
} // 结束代码块

impl KeyTriplet { // 实现方法或特征
    pub fn new(class: u8, code: u8, code1: u8) -> Self { // 定义公开函数 new
        Self { class, code, code1 } // 构造或分支 Self
    } // 结束代码块

    pub fn is_zero(&self) -> bool { // 定义公开函数 is_zero
        self.class == 0 && self.code == 0 && self.code1 == 0 // 执行语句
    } // 结束代码块

    pub fn bytes(&self) -> [u8; 3] { // 定义公开函数 bytes
        [self.class, self.code, self.code1] // 执行语句
    } // 结束代码块
} // 结束代码块

/// `0x14` 读到的键盘功能配置（照明 + 性能字段）。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct KeyboardKeyFunc { // 定义结构体 KeyboardKeyFunc
    pub raw: Vec<u8>, // 字段/参数 raw
    pub profile: u8, // 字段/参数 profile
    pub led_on: bool, // 字段/参数 led_on
    pub led_mode: u8, // 字段/参数 led_mode
    pub brightness: u8, // 字段/参数 brightness
    pub speed: u8, // 字段/参数 speed
    pub colorful: bool, // 字段/参数 colorful
    pub color: [u8; 3], // 字段/参数 color
    pub six_key: bool, // 字段/参数 six_key
    pub mac_win: bool, // 字段/参数 mac_win
    pub win_lock: bool, // 字段/参数 win_lock
    pub wasd_exchange: bool, // 字段/参数 wasd_exchange
    pub scan_delay: u8, // 字段/参数 scan_delay
    pub layer: u8, // 字段/参数 layer
    pub sleep_time: u32, // 字段/参数 sleep_time
    /// 点阵屏开关（`LedTFTOnOff=0` 表示开启）。
    pub dot_on: bool, // 字段/参数 dot_on
    pub dot_mode: u8, // 字段/参数 dot_mode
    pub dot_brightness: u8, // 字段/参数 dot_brightness
    /// 固件存储速度（0..=6，界面显示速度为 `6 - 该值`）。
    pub dot_speed: u8, // 字段/参数 dot_speed
    pub dot_colorful: bool, // 字段/参数 dot_colorful
    pub dot_color_index: u8, // 字段/参数 dot_color_index
    pub dot_color: [u8; 3], // 字段/参数 dot_color
} // 结束代码块

impl KeyboardKeyFunc { // 实现方法或特征
    /// 解析 `0x14` 返回的 56 字节数据。越界字段按 0 处理（设备固件可能截短）。
    pub fn parse(raw: &[u8]) -> Self { // 定义公开函数 parse
        let byte = |i: usize| raw.get(i).copied().unwrap_or(0); // 绑定变量 byte
        let sleep = byte(46) as u32 | (byte(47) as u32) << 8 | (byte(48) as u32) << 16; // 绑定变量 sleep
        Self { // 构造或分支 Self
            raw: raw.to_vec(), // 字段/参数 raw
            profile: byte(0), // 字段/参数 profile
            // 实测 `ledOnOff=0` 表示灯效开启，写入时也固定为 0；模式 0 负责熄灭。
            led_on: byte(1) == 0, // 字段/参数 led_on
            led_mode: byte(2), // 字段/参数 led_mode
            brightness: byte(3), // 字段/参数 brightness
            speed: byte(4), // 字段/参数 speed
            colorful: byte(5) != 0, // 字段/参数 colorful
            color: [byte(7), byte(8), byte(9)], // 字段/参数 color
            // `sixKeyNoPunch` 在固件里是反相存储：0 = 开启、1 = 关闭。
            six_key: byte(38) == 0, // 字段/参数 six_key
            mac_win: byte(39) != 0, // 字段/参数 mac_win
            win_lock: byte(40) != 0, // 字段/参数 win_lock
            wasd_exchange: byte(41) != 0, // 字段/参数 wasd_exchange
            scan_delay: byte(42), // 字段/参数 scan_delay
            layer: byte(43), // 字段/参数 layer
            sleep_time: sleep, // 字段/参数 sleep_time
            dot_on: byte(29) == 0, // 字段/参数 dot_on
            dot_mode: byte(30), // 字段/参数 dot_mode
            dot_brightness: byte(31), // 字段/参数 dot_brightness
            dot_speed: byte(32), // 字段/参数 dot_speed
            dot_colorful: byte(33) != 0, // 字段/参数 dot_colorful
            dot_color_index: byte(34), // 字段/参数 dot_color_index
            dot_color: [byte(35), byte(36), byte(37)], // 字段/参数 dot_color
        } // 结束代码块
    } // 结束代码块

    /// 把结构体字段写回原始数据（保留未识别字节，避免误伤固件私有字段）。
    pub fn to_raw(&self) -> Vec<u8> { // 定义公开函数 to_raw
        let mut raw = if self.raw.len() >= DATA_LEN { // 声明可变变量 raw
            self.raw[..DATA_LEN].to_vec() // 执行语句
        } else { // 否则分支
            let mut v = vec![0u8; DATA_LEN]; // 声明可变变量 v
            v[..self.raw.len()].copy_from_slice(&self.raw); // 执行语句
            v // 执行语句
        }; // 结束代码块
        let mut put = |i: usize, v: u8| { // 声明可变变量 put
            if i < DATA_LEN { // 条件判断
                raw[i] = v; // 赋值 raw[i]
            } // 结束代码块
        }; // 结束代码块
        put(0, self.profile); // 调用 put
        put(1, if self.led_on { 0 } else { 1 }); // 调用 put
        put(2, self.led_mode); // 调用 put
        put(3, self.brightness); // 调用 put
        put(4, self.speed); // 调用 put
        put(5, self.colorful as u8); // 调用 put
        put(7, self.color[0]); // 调用 put
        put(8, self.color[1]); // 调用 put
        put(9, self.color[2]); // 调用 put
        put(38, if self.six_key { 0 } else { 1 }); // 调用 put
        put(39, self.mac_win as u8); // 调用 put
        put(40, self.win_lock as u8); // 调用 put
        put(41, self.wasd_exchange as u8); // 调用 put
        put(42, self.scan_delay); // 调用 put
        put(43, self.layer); // 调用 put
        put(46, (self.sleep_time & 0xFF) as u8); // 调用 put
        put(47, ((self.sleep_time >> 8) & 0xFF) as u8); // 调用 put
        put(48, ((self.sleep_time >> 16) & 0xFF) as u8); // 调用 put
        put(29, if self.dot_on { 0 } else { 1 }); // 调用 put
        put(30, self.dot_mode); // 调用 put
        put(31, self.dot_brightness); // 调用 put
        put(32, self.dot_speed); // 调用 put
        put(33, self.dot_colorful as u8); // 调用 put
        put(34, self.dot_color_index); // 调用 put
        put(35, self.dot_color[0]); // 调用 put
        put(36, self.dot_color[1]); // 调用 put
        put(37, self.dot_color[2]); // 调用 put
        raw // 执行语句
    } // 结束代码块
} // 结束代码块

/// 键盘设备信息（`0x12`）。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct KeyboardInfo { // 定义结构体 KeyboardInfo
    pub vid: u16, // 字段/参数 vid
    pub pid: u16, // 字段/参数 pid
    pub firmware: String, // 字段/参数 firmware
    pub protocol: u8, // 字段/参数 protocol
    pub profile: u8, // 字段/参数 profile
    pub keyboard_type: u8, // 字段/参数 keyboard_type
    pub has_key_light: bool, // 字段/参数 has_key_light
    pub light_mode_count: u8, // 字段/参数 light_mode_count
    pub max_brightness: u8, // 字段/参数 max_brightness
    pub max_speed: u8, // 字段/参数 max_speed
} // 结束代码块

impl KeyboardInfo { // 实现方法或特征
    pub fn parse(raw: &[u8]) -> Self { // 定义公开函数 parse
        let byte = |i: usize| raw.get(i).copied().unwrap_or(0); // 绑定变量 byte
        Self { // 构造或分支 Self
            vid: (byte(3) as u16) << 8 | byte(2) as u16, // 字段/参数 vid
            pid: (byte(5) as u16) << 8 | byte(4) as u16, // 字段/参数 pid
            // ATK 前端把高位字节当作小数点前的版本号、低位字节两位十六进制。
            firmware: format!("{:X}.{:02X}", byte(7), byte(6)), // 字段/参数 firmware
            protocol: byte(8), // 字段/参数 protocol
            profile: byte(9), // 字段/参数 profile
            keyboard_type: byte(11), // 字段/参数 keyboard_type
            has_key_light: byte(14) == 1, // 字段/参数 has_key_light
            light_mode_count: byte(15), // 字段/参数 light_mode_count
            max_brightness: byte(16).max(1), // 字段/参数 max_brightness
            max_speed: byte(17), // 字段/参数 max_speed
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 键盘只读快照。矩阵为 131 个三元组，不足补零。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct KeyboardSnapshot { // 定义结构体 KeyboardSnapshot
    pub health: Option<KeyboardHealth>, // 字段/参数 health
    pub name: String, // 字段/参数 name
    pub vid: u16, // 字段/参数 vid
    pub pid: u16, // 字段/参数 pid
    pub firmware: String, // 字段/参数 firmware
    pub protocol: u8, // 字段/参数 protocol
    pub keyboard_type: u8, // 字段/参数 keyboard_type
    pub max_brightness: u8, // 字段/参数 max_brightness
    pub max_speed: u8, // 字段/参数 max_speed
    pub light_mode_count: u8, // 字段/参数 light_mode_count
    pub has_key_light: bool, // 字段/参数 has_key_light
    pub connected: bool, // 字段/参数 connected
    pub keyfunc: Option<KeyboardKeyFunc>, // 字段/参数 keyfunc
    pub default_base: Vec<KeyTriplet>, // 字段/参数 default_base
    pub current_base: Vec<KeyTriplet>, // 字段/参数 current_base
    pub default_fn: Vec<KeyTriplet>, // 字段/参数 default_fn
    pub current_fn: Vec<KeyTriplet>, // 字段/参数 current_fn
    pub error: Option<String>, // 字段/参数 error
    pub sampled: Option<Instant>, // 字段/参数 sampled
} // 结束代码块

impl KeyboardSnapshot { // 实现方法或特征
    /// 当前基础层有效键位：当前层非零优先，否则回退默认矩阵。
    pub fn effective_base(&self, index: usize) -> KeyTriplet { // 定义公开函数 effective_base
        effective_triplet(&self.current_base, &self.default_base, index) // 调用 effective_triplet
    } // 结束代码块

    /// 当前 Fn 层有效键位。
    pub fn effective_fn(&self, index: usize) -> KeyTriplet { // 定义公开函数 effective_fn
        effective_triplet(&self.current_fn, &self.default_fn, index) // 调用 effective_triplet
    } // 结束代码块

    pub fn effective(&self, layer: u8, index: usize) -> KeyTriplet { // 定义公开函数 effective
        if layer == 0 { // 条件判断
            self.effective_base(index) // 调用 effective_base
        } else { // 否则分支
            self.effective_fn(index) // 调用 effective_fn
        } // 结束代码块
    } // 结束代码块

    /// 基础层是否有用户自定义（当前矩阵存在非零三元组）。
    pub fn base_customized(&self) -> bool { // 定义公开函数 base_customized
        (0..MATRIX_KEYS).any(|i| { // 执行语句
            self.effective_base(i) != self.default_base.get(i).copied().unwrap_or_default() // 调用 effective_base
        }) // 结束代码块
    } // 结束代码块

    pub fn fn_customized(&self) -> bool { // 定义公开函数 fn_customized
        (0..MATRIX_KEYS) // 执行语句
            .any(|i| self.effective_fn(i) != self.default_fn.get(i).copied().unwrap_or_default()) // 调用方法 any
    } // 结束代码块

    pub fn health_ok(&self) -> bool { // 定义公开函数 health_ok
        self.health // 执行语句
            .as_ref() // 调用方法 as_ref
            .map(KeyboardHealth::ok) // 映射转换值
            .unwrap_or(false) // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块

pub fn effective_triplet(current: &[KeyTriplet], default: &[KeyTriplet], index: usize) -> KeyTriplet { // 定义公开函数 effective_triplet
    let cur = current.get(index).copied().unwrap_or_default(); // 绑定变量 cur
    let def = default.get(index).copied().unwrap_or_default(); // 绑定变量 def
    // 固件把“当前矩阵”存成按字节的增量：某个字节为 0 表示该字节沿用默认值。
    // 因此必须按字节回退，不能把整个三元组当作“有改过 / 没改过”。
    KeyTriplet { // 构造或分支 KeyTriplet
        class: if cur.class != 0 { cur.class } else { def.class }, // 字段/参数 class
        code: if cur.code != 0 { cur.code } else { def.code }, // 字段/参数 code
        code1: if cur.code1 != 0 { cur.code1 } else { def.code1 }, // 字段/参数 code1
    } // 结束代码块
} // 结束代码块

/// 灯效模式表（与设备 `light_mode_count=21` 对应）。
pub const LIGHT_MODES: &[(u8, &str)] = &[ // 定义常量 LIGHT_MODES
    (0, "关闭"), // 执行语句
    (1, "流光 1"), // 执行语句
    (2, "彩色呼吸"), // 执行语句
    (3, "呼吸"), // 执行语句
    (4, "彩虹"), // 执行语句
    (5, "点亮"), // 执行语句
    (6, "彩色旋涡 1"), // 执行语句
    (7, "流光 2"), // 执行语句
    (8, "流光 4"), // 执行语句
    (9, "频谱波动 1"), // 执行语句
    (10, "频谱波动 2"), // 执行语句
    (11, "频谱波动 3"), // 执行语句
    (12, "霓虹"), // 执行语句
    (13, "云爆"), // 执行语句
    (14, "彩色旋涡 2"), // 执行语句
    (15, "彩色飘带"), // 执行语句
    (16, "频谱扩散 1"), // 执行语句
    (17, "彩虹交汇"), // 执行语句
    (18, "频谱扩散 2"), // 执行语句
    (19, "流光 3"), // 执行语句
    (20, "动态彩虹"), // 执行语句
]; // 执行语句

pub fn mode_label(mode: u8) -> &'static str { // 定义公开函数 mode_label
    LIGHT_MODES // 执行语句
        .iter() // 调用方法 iter
        .find(|(id, _)| *id == mode) // 调用方法 find
        .map(|(_, name)| *name) // 映射转换值
        .unwrap_or("未知模式") // 调用方法 unwrap_or
} // 结束代码块


} // 结束代码块

pub mod mouse { // 声明子模块 mouse
    use std::time::Instant; // 引入模块 std::time::Instant
/// 达尔优 EM915 的 USB VID。
pub const EM915_VID: u16 = 0x260D; // 定义常量 EM915_VID
/// 达尔优 EM915 的 USB PID。
pub const EM915_PID: u16 = 0x1010; // 定义常量 EM915_PID
/// 控制接口 UsagePage / Usage。
pub const TARGET_USAGE_PAGE: u16 = 0xFF00; // 定义常量 TARGET_USAGE_PAGE
pub const TARGET_USAGE: u16 = 0xFF00; // 定义常量 TARGET_USAGE
/// 输入 / 输出报告长度。
pub const REPORT_LEN: usize = 33; // 定义常量 REPORT_LEN
/// Feature 报告长度。
pub const FEATURE_LEN: usize = 9; // 定义常量 FEATURE_LEN


#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum MouseHealth { // 定义枚举 MouseHealth
    Ready, // 构造或分支 Ready
    Unsupported(String), // 调用 Unsupported
    Missing(String), // 调用 Missing
    Error(String), // 调用 Error
    Disabled, // 构造或分支 Disabled
} // 结束代码块

impl MouseHealth { // 实现方法或特征
    pub fn ok(&self) -> bool { // 定义公开函数 ok
        matches!(self, MouseHealth::Ready) // 执行语句
    } // 结束代码块

    pub fn summary(&self) -> String { // 定义公开函数 summary
        match self { // 模式匹配分支
            MouseHealth::Ready => "鼠标已连接".to_string(), // 匹配分支处理
            MouseHealth::Unsupported(why) => format!("当前平台不支持：{why}"), // 匹配分支处理
            MouseHealth::Missing(why) => format!("未检测到鼠标：{why}"), // 匹配分支处理
            MouseHealth::Error(why) => format!("鼠标通信失败：{why}"), // 匹配分支处理
            MouseHealth::Disabled => "鼠标页已关闭（可在硬件设置中开启）".to_string(), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 灯效三元组（`0x8D` / `0x0D`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] // 派生常用特征实现
pub struct MouseLighting { // 定义结构体 MouseLighting
    pub effect: u8, // 字段/参数 effect
    pub option1: u8, // 字段/参数 option1
    pub option2: u8, // 字段/参数 option2
} // 结束代码块

impl MouseLighting { // 实现方法或特征
    pub fn label(&self) -> &'static str { // 定义公开函数 label
        lighting_mode_label(self.effect) // 调用 lighting_mode_label
    } // 结束代码块
} // 结束代码块

/// Windows 指针设置读数（官方驱动的「鼠标速度 / 双击速度 / 滚动速度」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct MouseOsInfo { // 定义结构体 MouseOsInfo
    /// `SPI_GETMOUSESPEED` 原生值（1..20）。
    pub speed: u8, // 字段/参数 speed
    /// `SPI_GETDOUBLECLICKTIME` 毫秒。
    pub double_click_ms: u16, // 字段/参数 double_click_ms
    /// `SPI_GETWHEELSCROLLLINES`；`0` 表示「一次滚动一屏」。
    pub scroll_lines: u16, // 字段/参数 scroll_lines
} // 结束代码块

impl Default for MouseOsInfo { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            speed: 10, // 字段/参数 speed
            double_click_ms: 500, // 字段/参数 double_click_ms
            scroll_lines: 3, // 字段/参数 scroll_lines
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 鼠标只读快照。
#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct MouseSnapshot { // 定义结构体 MouseSnapshot
    pub health: Option<MouseHealth>, // 字段/参数 health
    pub connected: bool, // 字段/参数 connected
    pub name: String, // 字段/参数 name
    pub vid: u16, // 字段/参数 vid
    pub pid: u16, // 字段/参数 pid
    /// HID 版本号（如 `0130`）。
    pub hid_version: String, // 字段/参数 hid_version
    /// 当前设备配置（1..6）。
    pub profile: u8, // 字段/参数 profile
    /// 回报率代码：1=1000Hz、2=500Hz、4=250Hz、8=125Hz。
    pub report_rate: u8, // 字段/参数 report_rate
    /// 设备当前 DPI 档位（`0x8B`，1 基）。
    pub current_dpi_stage: u8, // 字段/参数 current_dpi_stage
    /// 8 个 DPI 档位的实际值；关闭的档位为 0。
    pub dpi: [u16; 8], // 字段/参数 dpi
    pub dpi_enabled: [bool; 8], // 字段/参数 dpi_enabled
    /// 6 个档位颜色。
    pub colors: [[u8; 3]; 6], // 字段/参数 colors
    pub lighting: MouseLighting, // 字段/参数 lighting
    /// X/Y 原始灵敏度（20..200）。
    pub xy: (u8, u8), // 字段/参数 xy
    /// 16 个按键矩阵项。
    pub matrix: Vec<[u8; 4]>, // 字段/参数 matrix
    pub os: MouseOsInfo, // 字段/参数 os
    pub error: Option<String>, // 字段/参数 error
    pub sampled: Option<Instant>, // 字段/参数 sampled
} // 结束代码块

impl MouseSnapshot { // 实现方法或特征
    pub fn health_ok(&self) -> bool { // 定义公开函数 health_ok
        self.health.as_ref().map(MouseHealth::ok).unwrap_or(false) // 执行语句
    } // 结束代码块

    /// 前 7 个可编辑按键的矩阵项。
    pub fn keys7(&self) -> Vec<[u8; 4]> { // 定义公开函数 keys7
        (0..7) // 执行语句
            .map(|i| self.matrix.get(i).copied().unwrap_or_default()) // 映射转换值
            .collect() // 收集为集合
    } // 结束代码块
} // 结束代码块

/// 官方 DPI 默认值（该设备走 `is4090` 分支，前 6 档 + 2 个保留 250）。
pub fn default_dpi_values() -> [u16; 8] { // 定义公开函数 default_dpi_values
    [500, 1000, 2000, 3000, 4000, 6000, 250, 250] // 执行语句
} // 结束代码块

pub fn default_dpi_enabled() -> [bool; 8] { // 定义公开函数 default_dpi_enabled
    [true, true, true, true, true, true, false, false] // 执行语句
} // 结束代码块

/// 官方默认按键矩阵。
pub fn default_matrix() -> Vec<[u8; 4]> { // 定义公开函数 default_matrix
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

/// 官方默认 6 个档位颜色：红、蓝、绿、黄、青、品红。
pub const DEFAULT_COLORS: [[u8; 3]; 6] = [ // 定义常量 DEFAULT_COLORS
    [0xFF, 0x00, 0x00], // 执行语句
    [0x00, 0x00, 0xFF], // 执行语句
    [0x00, 0xFF, 0x00], // 执行语句
    [0xFF, 0xFF, 0x00], // 执行语句
    [0x00, 0xFF, 0xFF], // 执行语句
    [0xFF, 0x00, 0xFF], // 执行语句
]; // 执行语句

/// DPI 编码：<=5000 时 100 一档；>5000 时 200 一档并置 0x40；关闭为 0x80。
pub fn encode_dpi(dpi: u16, enabled: bool) -> u8 { // 定义公开函数 encode_dpi
    if !enabled { // 条件判断
        return 0x80; // 返回结果
    } // 结束代码块
    let dpi = dpi.clamp(100, 9900); // 绑定变量 dpi
    if dpi <= 5000 { // 条件判断
        (dpi / 100).saturating_sub(1) as u8 // 执行语句
    } else { // 否则分支
        // 官方 QML 使用整数除法（截断），不是四舍五入：9750 -> 0x40|47。
        let steps = dpi / 200; // 绑定变量 steps
        (((steps.saturating_sub(1)) as u8) & 0x3F) | 0x40 // 执行语句
    } // 结束代码块
} // 结束代码块

/// DPI 解码；关闭的档位返回 `None`。
pub fn decode_dpi(code: u8) -> Option<u16> { // 定义公开函数 decode_dpi
    if code & 0x80 != 0 { // 条件判断
        None // 空选项值
    } else if code & 0x40 != 0 { // 否则若满足条件
        Some(((code & 0x3F) as u16 + 1) * 200) // 构造有值选项
    } else { // 否则分支
        Some((code as u16 + 1) * 100) // 构造有值选项
    } // 结束代码块
} // 结束代码块

/// 把任意 DPI 吸附到设备可表达的整数档位。
pub fn snap_dpi(dpi: u16) -> u16 { // 定义公开函数 snap_dpi
    // 高段每个编码步进 200 DPI，上限 0x40|48 = 9800。
    let dpi = dpi.clamp(100, 9800); // 绑定变量 dpi
    if dpi <= 5000 { // 条件判断
        ((dpi + 50) / 100 * 100).clamp(100, 5000) // 执行语句
    } else { // 否则分支
        ((dpi + 100) / 200 * 200).clamp(5200, 9800) // 执行语句
    } // 结束代码块
} // 结束代码块

pub fn report_rate_label(rate: u8) -> &'static str { // 定义公开函数 report_rate_label
    match rate { // 模式匹配分支
        1 => "1000Hz / 1ms", // 匹配分支处理
        2 => "500Hz / 2ms", // 匹配分支处理
        4 => "250Hz / 4ms", // 匹配分支处理
        8 => "125Hz / 8ms", // 匹配分支处理
        _ => "未知", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

pub fn lighting_mode_label(effect: u8) -> &'static str { // 定义公开函数 lighting_mode_label
    match effect { // 模式匹配分支
        0 => "关闭", // 匹配分支处理
        1 => "常亮", // 匹配分支处理
        2 => "呼吸", // 匹配分支处理
        3 => "霓虹", // 匹配分支处理
        4 => "指动", // 匹配分支处理
        _ => "未知", // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 官方 UI 五档滑杆到 `0x0D` 三元组的完整映射。
///
/// 不能只按 `LightControl.qml` 的滑杆下标直发：官方 `main.qml` 的
/// `onSetLED` 还会做一次换算。尤其是常亮 0%，会先变成 `0xFF`，再下发
/// `0x0D [0, 0, 0]` 关闭灯光，而不是 `[1, 0, 2]`。
///
/// - 常亮：0% → 关闭；25 / 50 / 75 / 100% → option1 = 2 / 4 / 6 / 10；
/// - 呼吸：4 / 5 / 6 / 7 / 8 秒 → option1 = 5 / 4 / 3 / 2 / 1；
/// - 霓虹 / 指动：3 / 6 / 9 / 12 / 15 秒 → option1 = 6 / 12 / 18 / 24 / 30。
pub fn lighting_packet(effect: u8, slider: u8) -> (u8, u8, u8) { // 定义公开函数 lighting_packet
    let slider = slider.min(4); // 绑定变量 slider
    match effect { // 模式匹配分支
        1 => match slider { // 匹配分支处理
            0 => (0, 0, 0), // 匹配分支处理
            1 => (1, 2, 2), // 匹配分支处理
            2 => (1, 4, 2), // 匹配分支处理
            3 => (1, 6, 2), // 匹配分支处理
            _ => (1, 10, 2), // 匹配分支处理
        }, // 结束代码块
        2 => (2, 5 - slider, 2), // 匹配分支处理
        3 | 4 => (effect, 6 * (slider + 1), 2), // 匹配分支处理
        _ => (0, 0, 0), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 把设备 `0x8D` 的原始读数还原为 UI 的模式与滑杆档位。
pub fn lighting_ui_state(effect: u8, option1: u8) -> (u8, u8) { // 定义公开函数 lighting_ui_state
    match effect { // 模式匹配分支
        0 => (1, 0), // 匹配分支处理
        1 => { // 匹配分支处理
            let slider = match option1 { // 绑定变量 slider
                0 | 0xFF => 0, // 匹配分支处理
                1 | 2 => 1, // 匹配分支处理
                3 | 4 => 2, // 匹配分支处理
                5 | 6 => 3, // 匹配分支处理
                _ => 4, // 匹配分支处理
            }; // 结束代码块
            (1, slider) // 执行语句
        } // 结束代码块
        2 => (2, 5u8.saturating_sub(option1).min(4)), // 匹配分支处理
        3 | 4 => (effect, ((option1 / 6).saturating_sub(1)).min(4)), // 匹配分支处理
        _ => (1, 4), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 五档滑杆当前档位的显示文案。
pub fn lighting_slider_text(effect: u8, slider: u8) -> String { // 定义公开函数 lighting_slider_text
    let slider = slider.min(4); // 绑定变量 slider
    match effect { // 模式匹配分支
        2 => format!("{} 秒", 4 + slider), // 匹配分支处理
        3 | 4 => format!("{} 秒", 3 + 3 * slider), // 匹配分支处理
        _ => format!("{}%", slider * 25), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 官方「按键分配」菜单可直接选择的动作，按菜单分组。
///
/// 所有值都来自官方 J2 `KeyMenu.qml` / `KeyMatrix.qml` 的 `btnValue`，
/// 仍然走已验证的 `0x12` 按键矩阵写入，不引入新的命令。
pub const MOUSE_ACTION_GROUPS: &[(&str, &[(&str, [u8; 4])])] = &[ // 定义常量 MOUSE_ACTION_GROUPS
    ( // 开始代码块
        "鼠标", // 执行语句
        &[ // 执行语句
            ("鼠标左键", [0x01, 0x00, 0xF0, 0x00]), // 执行语句
            ("鼠标右键", [0x01, 0x00, 0xF1, 0x00]), // 执行语句
            ("鼠标中键", [0x01, 0x00, 0xF2, 0x00]), // 执行语句
            ("前进", [0x01, 0x00, 0xF4, 0x00]), // 执行语句
            ("后退", [0x01, 0x00, 0xF3, 0x00]), // 执行语句
        ], // 结束代码块
    ), // 结束代码块
    ( // 开始代码块
        "DPI", // 执行语句
        &[ // 执行语句
            ("DPI +", [0x07, 0x00, 0x01, 0x00]), // 执行语句
            ("DPI -", [0x07, 0x00, 0x02, 0x00]), // 执行语句
            ("DPI 循环", [0x07, 0x00, 0x03, 0x00]), // 执行语句
        ], // 结束代码块
    ), // 结束代码块
    ( // 开始代码块
        "多媒体", // 执行语句
        &[ // 执行语句
            ("多媒体播放器", [0x03, 0x00, 0x83, 0x01]), // 执行语句
            ("下一曲", [0x03, 0x00, 0xB5, 0x00]), // 执行语句
            ("上一曲", [0x03, 0x00, 0xB6, 0x00]), // 执行语句
            ("停止", [0x03, 0x00, 0xB7, 0x00]), // 执行语句
            ("播放 / 暂停", [0x03, 0x00, 0xCD, 0x00]), // 执行语句
            ("静音", [0x03, 0x00, 0xE2, 0x00]), // 执行语句
            ("音量 +", [0x03, 0x00, 0xE9, 0x00]), // 执行语句
            ("音量 -", [0x03, 0x00, 0xEA, 0x00]), // 执行语句
        ], // 结束代码块
    ), // 结束代码块
    ( // 开始代码块
        "快捷键", // 执行语句
        &[ // 执行语句
            ("新建（Ctrl+N）", [0x00, 0x00, 0xE0, 0x11]), // 执行语句
            ("剪切（Ctrl+X）", [0x00, 0x00, 0xE0, 0x1B]), // 执行语句
            ("复制（Ctrl+C）", [0x00, 0x00, 0xE0, 0x06]), // 执行语句
            ("粘贴（Ctrl+V）", [0x00, 0x00, 0xE0, 0x19]), // 执行语句
            ("保存（Ctrl+S）", [0x00, 0x00, 0xE0, 0x16]), // 执行语句
            ("打印（Ctrl+P）", [0x00, 0x00, 0xE0, 0x13]), // 执行语句
            ("查找（Ctrl+F）", [0x00, 0x00, 0xE0, 0x09]), // 执行语句
            ("重做（Ctrl+Y）", [0x00, 0x00, 0xE0, 0x1D]), // 执行语句
            ("撤销（Ctrl+Z）", [0x00, 0x00, 0xE0, 0x1C]), // 执行语句
            ("全选（Ctrl+A）", [0x00, 0x00, 0xE0, 0x04]), // 执行语句
        ], // 结束代码块
    ), // 结束代码块
    ( // 开始代码块
        "Windows", // 执行语句
        &[ // 执行语句
            ("我的电脑", [0x03, 0x00, 0x94, 0x01]), // 执行语句
            ("浏览器主页", [0x03, 0x00, 0x23, 0x02]), // 执行语句
            ("搜索计算机", [0x03, 0x00, 0x21, 0x02]), // 执行语句
            ("最大化（Alt+Space, X）", [0x00, 0x04, 0x2C, 0x1B]), // 执行语句
            ("最小化（Alt+Space, N）", [0x00, 0x04, 0x2C, 0x11]), // 执行语句
            ("显示桌面（Win+D）", [0x00, 0x00, 0xE3, 0x07]), // 执行语句
            ("运行（Win+R）", [0x00, 0x00, 0xE3, 0x15]), // 执行语句
        ], // 结束代码块
    ), // 结束代码块
    ( // 开始代码块
        "其他", // 执行语句
        &[ // 执行语句
            ("火力键", [0x0A, 0xF0, 0x20, 0x03]), // 执行语句
            ("按键关闭", [0x00, 0x00, 0x00, 0x00]), // 执行语句
        ], // 结束代码块
    ), // 结束代码块
]; // 执行语句

/// 单键支持的常见 HID Usage。
pub const SINGLE_KEYS: &[(&str, u8)] = &[ // 定义常量 SINGLE_KEYS
    ("A", 0x04), // 执行语句
    ("B", 0x05), // 执行语句
    ("C", 0x06), // 执行语句
    ("D", 0x07), // 执行语句
    ("E", 0x08), // 执行语句
    ("F", 0x09), // 执行语句
    ("G", 0x0A), // 执行语句
    ("H", 0x0B), // 执行语句
    ("I", 0x0C), // 执行语句
    ("J", 0x0D), // 执行语句
    ("K", 0x0E), // 执行语句
    ("L", 0x0F), // 执行语句
    ("M", 0x10), // 执行语句
    ("N", 0x11), // 执行语句
    ("O", 0x12), // 执行语句
    ("P", 0x13), // 执行语句
    ("Q", 0x14), // 执行语句
    ("R", 0x15), // 执行语句
    ("S", 0x16), // 执行语句
    ("T", 0x17), // 执行语句
    ("U", 0x18), // 执行语句
    ("V", 0x19), // 执行语句
    ("W", 0x1A), // 执行语句
    ("X", 0x1B), // 执行语句
    ("Y", 0x1C), // 执行语句
    ("Z", 0x1D), // 执行语句
    ("1", 0x1E), // 执行语句
    ("2", 0x1F), // 执行语句
    ("3", 0x20), // 执行语句
    ("4", 0x21), // 执行语句
    ("5", 0x22), // 执行语句
    ("6", 0x23), // 执行语句
    ("7", 0x24), // 执行语句
    ("8", 0x25), // 执行语句
    ("9", 0x26), // 执行语句
    ("0", 0x27), // 执行语句
    ("回车", 0x28), // 执行语句
    ("Esc", 0x29), // 执行语句
    ("退格", 0x2A), // 执行语句
    ("Tab", 0x2B), // 执行语句
    ("空格", 0x2C), // 执行语句
    ("F1", 0x3A), // 执行语句
    ("F2", 0x3B), // 执行语句
    ("F3", 0x3C), // 执行语句
    ("F4", 0x3D), // 执行语句
    ("F5", 0x3E), // 执行语句
    ("F6", 0x3F), // 执行语句
    ("F7", 0x40), // 执行语句
    ("F8", 0x41), // 执行语句
    ("F9", 0x42), // 执行语句
    ("F10", 0x43), // 执行语句
    ("F11", 0x44), // 执行语句
    ("F12", 0x45), // 执行语句
    ("插入", 0x49), // 执行语句
    ("Home", 0x4A), // 执行语句
    ("PageUp", 0x4B), // 执行语句
    ("Delete", 0x4C), // 执行语句
    ("End", 0x4D), // 执行语句
    ("PageDown", 0x4E), // 执行语句
    ("→", 0x4F), // 执行语句
    ("←", 0x50), // 执行语句
    ("↓", 0x51), // 执行语句
    ("↑", 0x52), // 执行语句
]; // 执行语句

pub fn key_usage_label(usage: u8) -> String { // 定义公开函数 key_usage_label
    SINGLE_KEYS // 执行语句
        .iter() // 调用方法 iter
        .find(|(_, code)| *code == usage) // 调用方法 find
        .map(|(name, _)| (*name).to_string()) // 映射转换值
        .unwrap_or_else(|| format!("HID 0x{usage:02X}")) // 调用方法 unwrap_or_else
} // 结束代码块

/// 按键矩阵项 → 展示文案。
pub fn binding_label(bytes: &[u8; 4]) -> String { // 定义公开函数 binding_label
    let [class, code, code1, code2] = *bytes; // 解构绑定变量
    if class == 0 && code == 0 && code1 == 0 && code2 == 0 { // 条件判断
        return "按键关闭".to_string(); // 返回结果
    } // 结束代码块
    if class == 1 && code == 0 { // 条件判断
        return match code1 { // 返回结果
            0xF0 => "鼠标左键".to_string(), // 匹配分支处理
            0xF1 => "鼠标右键".to_string(), // 匹配分支处理
            0xF2 => "鼠标中键".to_string(), // 匹配分支处理
            0xF3 => "后退".to_string(), // 匹配分支处理
            0xF4 => "前进".to_string(), // 匹配分支处理
            _ => format!("鼠标功能 0x{code1:02X}"), // 匹配分支处理
        }; // 结束代码块
    } // 结束代码块
    if class == 7 && code == 0 { // 条件判断
        return match code1 { // 返回结果
            1 => "DPI +".to_string(), // 匹配分支处理
            2 => "DPI -".to_string(), // 匹配分支处理
            3 => "DPI 循环".to_string(), // 匹配分支处理
            _ => format!("DPI 功能 0x{code1:02X}"), // 匹配分支处理
        }; // 结束代码块
    } // 结束代码块
    if class == 4 && code == 0 { // 条件判断
        return match code1 { // 返回结果
            1 => "滚轮上".to_string(), // 匹配分支处理
            2 => "滚轮下".to_string(), // 匹配分支处理
            _ => format!("滚轮功能 0x{code1:02X}"), // 匹配分支处理
        }; // 结束代码块
    } // 结束代码块
    if class == 3 && code == 0 { // 条件判断
        let usage = (code1 as u16) | ((code2 as u16) << 8); // 绑定变量 usage
        return match usage { // 返回结果
            0x0183 => "多媒体播放器".to_string(), // 匹配分支处理
            0x00B5 => "下一曲".to_string(), // 匹配分支处理
            0x00B6 => "上一曲".to_string(), // 匹配分支处理
            0x00B7 => "停止".to_string(), // 匹配分支处理
            0x00CD => "播放 / 暂停".to_string(), // 匹配分支处理
            0x00E2 => "静音".to_string(), // 匹配分支处理
            0x00E9 => "音量 +".to_string(), // 匹配分支处理
            0x00EA => "音量 -".to_string(), // 匹配分支处理
            0x0194 => "我的电脑".to_string(), // 匹配分支处理
            0x0223 => "浏览器主页".to_string(), // 匹配分支处理
            0x0221 => "搜索计算机".to_string(), // 匹配分支处理
            _ => format!("多媒体 0x{usage:04X}"), // 匹配分支处理
        }; // 结束代码块
    } // 结束代码块
    if class == 0 && code == 4 && code1 == 0x2C { // 条件判断
        return match code2 { // 返回结果
            0x1B => "最大化（Alt+Space, X）".to_string(), // 匹配分支处理
            0x11 => "最小化（Alt+Space, N）".to_string(), // 匹配分支处理
            _ => format!("Alt+Space, {}", key_usage_label(code2)), // 匹配分支处理
        }; // 结束代码块
    } // 结束代码块
    if class == 0 && code == 0 && code1 >= 0xE0 && code2 != 0 { // 条件判断
        let modifier = match code1 { // 绑定变量 modifier
            0xE0 => "Ctrl", // 匹配分支处理
            0xE1 => "Shift", // 匹配分支处理
            0xE2 => "Alt", // 匹配分支处理
            0xE3 => "Win", // 匹配分支处理
            0xE4 => "右 Ctrl", // 匹配分支处理
            0xE5 => "右 Shift", // 匹配分支处理
            0xE6 => "右 Alt", // 匹配分支处理
            0xE7 => "右 Win", // 匹配分支处理
            _ => "修饰键", // 匹配分支处理
        }; // 结束代码块
        return format!("{modifier}+{}", key_usage_label(code2)); // 返回结果
    } // 结束代码块
    if class == 0 && code == 0 && code2 == 0 && code1 != 0 { // 条件判断
        return format!("键盘 {}", key_usage_label(code1)); // 返回结果
    } // 结束代码块
    if class == 8 && code == 0 { // 条件判断
        return match code1 { // 返回结果
            1 => "游戏功能（启动）".to_string(), // 匹配分支处理
            2 => "游戏功能（关闭）".to_string(), // 匹配分支处理
            _ => format!("游戏功能 0x{code1:02X}"), // 匹配分支处理
        }; // 结束代码块
    } // 结束代码块
    if class == 0x0A { // 条件判断
        return "火力键".to_string(); // 返回结果
    } // 结束代码块
    if class == 0x09 { // 条件判断
        return "宏".to_string(); // 返回结果
    } // 结束代码块
    format!("{class:02X} {code:02X} {code1:02X} {code2:02X}") // 格式化字符串
} // 结束代码块

} // 结束代码块
