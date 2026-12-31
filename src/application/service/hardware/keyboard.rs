//! ATK 键盘（EVISION V2）：HID 只读采样 + 用户显式点击后的下发。
//!
//! 实测设备：ATK YOGO75 PRO（VID `0x373B` / PID `0x119B`，固件 1.25）。
//! 控制接口为 HID `UsagePage 0xFF60 / Usage 0x61`，输入输出报告均为 65 字节
//!（Report ID 0 + 64 字节负载）。这是 ATK HUB v3 自身使用的 Evision V2 私有协议，
//! 不是 VIA；本机固件对 VIA 只回显请求，不能依赖。
//!
//! 设计原则：
//! - 所有 HID IO 只在后台采样线程 / 下发线程里执行，绝不占用 UI 线程；
//! - 读取失败如实返回错误，不缓存旧的“已连接”状态；
//! - 只实现已验证的只读命令与照明 / 按键功能 / 点阵 / 键位 / 宏写入；
//! - 恢复出厂设置使用 ATK HUB v3 同款 0x31 复位命令（用户显式二次确认后才下发）；
//!   不调用 Bootloader / 刷机等无法恢复的命令。

use crate::infrastructure::config::{ArmouryCfg, KeyBindingCfg};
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

/// 串行化所有 HID 访问：后台采样线程与下发线程不会同时打开控制接口。
static HID_IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn hid_io_guard() -> std::sync::MutexGuard<'static, ()> {
    HID_IO_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

// Evision V2 命令表（与 ATK HUB v3 的旧版 Evision V2 实现一致）。
const CMD_START: u8 = 0x10;
const CMD_END: u8 = 0x11;
const CMD_INFO: u8 = 0x12;
const CMD_GET_KEYFUNC: u8 = 0x14;
const CMD_SET_KEYFUNC: u8 = 0x15;
const CMD_GET_DEFAULT_BASE: u8 = 0x16;
const CMD_GET_DEFAULT_FN: u8 = 0x17;
const CMD_GET_CURRENT_BASE: u8 = 0x1A;
const CMD_SET_CURRENT_BASE: u8 = 0x1B;
const CMD_GET_CURRENT_FN: u8 = 0x1C;
const CMD_SET_CURRENT_FN: u8 = 0x1D;
const CMD_SET_MACRO: u8 = 0x2D;
/// ATK HUB v3「恢复出厂设置」同款设备复位命令。
const CMD_RESET_DEVICE: u8 = 0x31;

/// 键盘健康状态，直接驱动 UI 的空状态文案。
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

fn effective_triplet(current: &[KeyTriplet], default: &[KeyTriplet], index: usize) -> KeyTriplet {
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

fn triplets_from_bytes(data: &[u8]) -> Vec<KeyTriplet> {
    let mut out = Vec::with_capacity(MATRIX_KEYS);
    for i in 0..MATRIX_KEYS {
        let base = i * 3;
        if base + 2 < data.len() {
            out.push(KeyTriplet::new(data[base], data[base + 1], data[base + 2]));
        } else {
            out.push(KeyTriplet::default());
        }
    }
    out
}

/// 采样键盘。`full` 为 true 时额外读取四个完整矩阵（约 1 秒）；
/// 普通轮询只读设备信息与功能配置。
pub fn sample(cfg: &ArmouryCfg, full: bool) -> KeyboardSnapshot {
    let sampled = Some(Instant::now());
    if !cfg.keyboard.enabled {
        return KeyboardSnapshot {
            health: Some(KeyboardHealth::Disabled),
            sampled,
            ..Default::default()
        };
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = full;
        KeyboardSnapshot {
            health: Some(KeyboardHealth::Unsupported(
                "键盘 HID 控制仅在 Windows 上提供".to_string(),
            )),
            sampled,
            ..Default::default()
        }
    }
    #[cfg(windows)]
    {
        win::sample(full, sampled)
    }
}

/// 后台下发灯效：读取当前功能配置 → 修改照明字段 → 两包写回。
pub fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.keyboard.enabled {
        return Err("键盘页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("键盘控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_lighting(cfg)
    }
}

/// 后台下发性能 / 按键功能字段。
pub fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.keyboard.enabled {
        return Err("键盘页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("键盘控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_performance(cfg)
    }
}

/// 下发 YOGO75 PRO 点阵屏灯效（只改 `0x14` 的 LedTFT 字段）。
pub fn apply_dot_light(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.keyboard.enabled {
        return Err("键盘页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("键盘控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_dot_light(cfg)
    }
}

/// 把本地宏列表按 Evision V2 `0x2D` 协议写入键盘。
pub fn apply_macros(cfg: &ArmouryCfg) -> Result<String, String> {
    if !cfg.keyboard.enabled {
        return Err("键盘页已关闭".to_string());
    }
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = cfg;
        Err("键盘控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_macros(cfg)
    }
}

/// 后台写入一个键位。`layer` 0 = 基础层，1 = Fn 层；`index` 为矩阵索引。
pub fn apply_keymap(layer: u8, index: u16, binding: &KeyBindingCfg) -> Result<String, String> {
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        let _ = (layer, index, binding);
        Err("键盘控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_keymap(layer, index, binding)
    }
}

/// 恢复出厂设置：下发 ATK HUB v3 同款 `0x31` 复位命令。
///
/// Evision V2 固件收到 `0x31` 后自行恢复出厂数据；键盘可能立即重启并重新枚举，
/// 因此收不到回复也按成功处理，采样线程稍后会重新识别设备。
pub fn apply_factory_reset() -> Result<String, String> {
    let _guard = hid_io_guard();
    #[cfg(not(windows))]
    {
        Err("键盘控制仅在 Windows 上可用".to_string())
    }
    #[cfg(windows)]
    {
        win::apply_factory_reset()
    }
}

/// 备份目录：`<config>/armoury/keyboard`。
pub fn work_dir() -> std::path::PathBuf {
    crate::infrastructure::config::config_dir()
        .join("armoury")
        .join("keyboard")
}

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
        HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetHidGuid, HidD_GetPreparsedData,
        HidD_GetProductString, HidP_GetCaps, HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS,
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
    use windows_sys::Win32::System::IO::OVERLAPPED;

    const REPORT_LEN: usize = 65;
    const TARGET_USAGE_PAGE: u16 = 0xFF60;
    const TARGET_USAGE: u16 = 0x61;
    const IO_TIMEOUT_MS: u32 = 1500;

    struct Device {
        handle: HANDLE,
        event: HANDLE,
        input_len: u32,
        output_len: u32,
        can_write: bool,
        req: u16,
        product: String,
    }

    impl Device {
        fn next_req(&mut self) -> u16 {
            self.req = self.req.wrapping_add(1);
            if self.req == 0 {
                self.req = 1;
            }
            self.req
        }

        fn write_report(&mut self, bytes: &[u8]) -> Result<usize, String> {
            if !self.can_write {
                return Err("控制接口以只读方式打开，无法写入（可能被 ATK HUB 占用）".to_string());
            }
            let mut ov = zero_overlapped();
            ov.hEvent = self.event;
            unsafe { ResetEvent(self.event) };
            let written: u32;
            let ok = unsafe {
                WriteFile(
                    self.handle,
                    bytes.as_ptr(),
                    bytes.len() as u32,
                    std::ptr::null_mut(),
                    &mut ov,
                )
            };
            if ok == 0 {
                let err = unsafe { GetLastError() };
                if err != ERROR_IO_PENDING {
                    return Err(format!("HID 写入失败（错误码 {err}）"));
                }
                match unsafe { WaitForSingleObject(self.event, IO_TIMEOUT_MS) } {
                    WAIT_OBJECT_0 => {}
                    WAIT_TIMEOUT => {
                        unsafe {
                            windows_sys::Win32::System::IO::CancelIoEx(self.handle, &ov);
                        }
                        return Err("HID 写入超时（键盘可能被 ATK HUB 独占）".to_string());
                    }
                    other => return Err(format!("等待 HID 写入完成失败（等待码 {other}）")),
                }
                let mut transferred = 0u32;
                let got = unsafe {
                    windows_sys::Win32::System::IO::GetOverlappedResult(
                        self.handle,
                        &ov,
                        &mut transferred,
                        0,
                    )
                };
                if got == 0 {
                    let err = unsafe { GetLastError() };
                    return Err(format!("HID 写入未完成（错误码 {err}）"));
                }
                written = transferred;
            } else {
                let mut transferred = 0u32;
                unsafe {
                    windows_sys::Win32::System::IO::GetOverlappedResult(
                        self.handle,
                        &ov,
                        &mut transferred,
                        0,
                    );
                }
                written = transferred;
            }
            Ok(written as usize)
        }

        fn read_report(&mut self, buf: &mut [u8]) -> Result<usize, String> {
            let mut ov = zero_overlapped();
            ov.hEvent = self.event;
            unsafe { ResetEvent(self.event) };
            let read: u32;
            let ok = unsafe {
                ReadFile(
                    self.handle,
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    std::ptr::null_mut(),
                    &mut ov,
                )
            };
            if ok == 0 {
                let err = unsafe { GetLastError() };
                if err != ERROR_IO_PENDING {
                    return Err(format!("HID 读取失败（错误码 {err}）"));
                }
                match unsafe { WaitForSingleObject(self.event, IO_TIMEOUT_MS) } {
                    WAIT_OBJECT_0 => {}
                    WAIT_TIMEOUT => {
                        unsafe {
                            windows_sys::Win32::System::IO::CancelIoEx(self.handle, &ov);
                        }
                        return Err("HID 读取超时（键盘可能被 ATK HUB 独占）".to_string());
                    }
                    other => return Err(format!("等待 HID 读取完成失败（等待码 {other}）")),
                }
                let mut transferred = 0u32;
                let got = unsafe {
                    windows_sys::Win32::System::IO::GetOverlappedResult(
                        self.handle,
                        &ov,
                        &mut transferred,
                        0,
                    )
                };
                if got == 0 {
                    let err = unsafe { GetLastError() };
                    return Err(format!("HID 读取未完成（错误码 {err}）"));
                }
                read = transferred;
            } else {
                let mut transferred = 0u32;
                unsafe {
                    windows_sys::Win32::System::IO::GetOverlappedResult(
                        self.handle,
                        &ov,
                        &mut transferred,
                        0,
                    );
                }
                read = transferred;
            }
            Ok(read as usize)
        }

        fn transfer(&mut self, cmd: u8, offset: usize, data: &[u8]) -> Result<Vec<u8>, String> {
            let req = self.next_req();
            let mut packet = [0u8; 64];
            packet[0] = 0xAA;
            packet[1] = cmd;
            packet[2] = (offset & 0xFF) as u8;
            packet[3] = ((offset >> 8) & 0xFF) as u8;
            packet[4] = data.len().min(DATA_LEN) as u8;
            packet[5] = (req & 0xFF) as u8;
            packet[6] = ((req >> 8) & 0xFF) as u8;
            let len = data.len().min(DATA_LEN);
            packet[8..8 + len].copy_from_slice(&data[..len]);

            let mut out = [0u8; REPORT_LEN];
            out[1..1 + packet.len()].copy_from_slice(&packet);
            self.write_report(&out)?;

            for _ in 0..8 {
                let mut buf = [0u8; REPORT_LEN];
                let n = self.read_report(&mut buf)?;
                if n < 2 {
                    continue;
                }
                let body = &buf[1..n.min(REPORT_LEN)];
                if body.len() < 9 || body[0] != 0xAA || body[1] != cmd {
                    continue;
                }
                let resp_req = body[5] as u16 | (body[6] as u16) << 8;
                if resp_req != req {
                    continue;
                }
                if body[7] != 0x55 {
                    return Err(format!(
                        "键盘拒绝命令 0x{cmd:02X}（状态 0x{:02X}）",
                        body[7]
                    ));
                }
                let data_len = (body[4] as usize).min(body.len().saturating_sub(8));
                return Ok(body[8..8 + data_len].to_vec());
            }
            Err(format!("键盘命令 0x{cmd:02X} 无匹配响应"))
        }

        fn read_matrix(&mut self, cmd: u8) -> Result<Vec<u8>, String> {
            let mut out = Vec::with_capacity(MATRIX_BYTES);
            for bank in 0..MATRIX_BANKS {
                let chunk = self.transfer(cmd, bank * BANK_BYTES, &[0u8; BANK_BYTES])?;
                if chunk.len() < BANK_BYTES {
                    return Err(format!(
                        "矩阵命令 0x{cmd:02X} 第 {bank} 包只返回 {} 字节",
                        chunk.len()
                    ));
                }
                out.extend_from_slice(&chunk[..BANK_BYTES]);
            }
            Ok(out)
        }

        fn write_matrix(&mut self, cmd: u8, data: &[u8]) -> Result<(), String> {
            if data.len() < MATRIX_BYTES {
                return Err("矩阵数据不足 392 字节".to_string());
            }
            for bank in 0..MATRIX_BANKS {
                let start = bank * BANK_BYTES;
                self.transfer(cmd, start, &data[start..start + BANK_BYTES])?;
            }
            Ok(())
        }

        /// ATK HUB v3 同款 `0x31` 复位帧：先写入、再尽力收一帧回复。
        ///
        /// 写入失败（接口被占用等）如实返回错误；写完读不到回复时，视为设备已复位并
        /// 重新枚举，返回 `Ok(false)`（调用方文案区分「已确认」与「已下发」）。
        fn reset_device(&mut self) -> Result<bool, String> {
            let req = self.next_req();
            let mut packet = [0u8; 64];
            packet[0] = 0xAA;
            packet[1] = CMD_RESET_DEVICE;
            packet[5] = (req & 0xFF) as u8;
            packet[6] = ((req >> 8) & 0xFF) as u8;
            let mut out = [0u8; REPORT_LEN];
            out[1..1 + packet.len()].copy_from_slice(&packet);
            self.write_report(&out)?;

            for _ in 0..3 {
                let mut buf = [0u8; REPORT_LEN];
                match self.read_report(&mut buf) {
                    Ok(n) if n >= 2 => {
                        let body = &buf[1..n.min(REPORT_LEN)];
                        if body.len() < 9 || body[0] != 0xAA || body[1] != CMD_RESET_DEVICE {
                            continue;
                        }
                        let resp_req = body[5] as u16 | (body[6] as u16) << 8;
                        if resp_req != req {
                            continue;
                        }
                        if body[7] != 0x55 {
                            return Err(format!("键盘拒绝复位命令 0x31（状态 0x{:02X}）", body[7]));
                        }
                        return Ok(true);
                    }
                    _ => {
                        // 复位后设备摘下重新枚举，句柄读取失败是正常现象。
                        return Ok(false);
                    }
                }
            }
            Ok(false)
        }

        fn start(&mut self) -> Result<(), String> {
            self.transfer(CMD_START, 0, &[]).map(|_| ())
        }

        fn end(&mut self) {
            let _ = self.transfer(CMD_END, 0, &[]);
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            unsafe {
                if !self.event.is_null() && self.event != INVALID_HANDLE_VALUE {
                    CloseHandle(self.event);
                }
                if self.handle != INVALID_HANDLE_VALUE {
                    CloseHandle(self.handle);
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

    /// 枚举 ATK 控制接口。返回 `Ok(None)` 表示没有匹配设备。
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
                if let Some(dev) = probe_path(&path)? {
                    let _ = dev; // 只用于筛选，实际打开留给调用方。
                    paths.push(path);
                }
            }
            SetupDiDestroyDeviceInfoList(info);
        }
        Ok(paths)
    }

    /// 打开路径并确认 UsagePage / Usage / VID；不是目标设备则返回 `Ok(None)`。
    fn probe_path(path: &str) -> Result<Option<()>, String> {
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
            return Ok(None);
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
                    matched = attrs.VendorID == ATK_VID
                        && caps.UsagePage == TARGET_USAGE_PAGE
                        && caps.Usage == TARGET_USAGE;
                }
                HidD_FreePreparsedData(preparsed);
            }
            CloseHandle(handle);
        }
        Ok(if matched { Some(()) } else { None })
    }

    fn open_device() -> Result<Option<Device>, String> {
        let paths = find_interfaces()?;
        if paths.is_empty() {
            return Ok(None);
        }
        let mut last_err = String::new();
        for path in paths {
            match open_path(&path, true) {
                Ok((handle, event, input_len, output_len, product)) => {
                    return Ok(Some(Device {
                        handle,
                        event,
                        input_len,
                        output_len,
                        can_write: true,
                        req: 0,
                        product,
                    }))
                }
                Err(e) => last_err = e,
            }
            // 写权限被占用时退回只读，至少还能显示真实状态。
            if let Ok((handle, event, input_len, output_len, product)) = open_path(&path, false) {
                return Ok(Some(Device {
                    handle,
                    event,
                    input_len,
                    output_len,
                    can_write: false,
                    req: 0,
                    product,
                }));
            }
        }
        Err(if last_err.is_empty() {
            "无法打开键盘控制接口".to_string()
        } else {
            last_err
        })
    }

    fn open_path(path: &str, write: bool) -> Result<(HANDLE, HANDLE, u32, u32, String), String> {
        let wide_path = wide(path);
        let access = if write {
            GENERIC_READ | GENERIC_WRITE
        } else {
            GENERIC_READ
        };
        let handle = unsafe {
            CreateFileW(
                wide_path.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            let err = unsafe { GetLastError() };
            return Err(format!("无法打开键盘控制接口（错误码 {err}）"));
        }
        let mut caps = HIDP_CAPS::default();
        let mut preparsed: isize = 0;
        let mut ok = false;
        unsafe {
            if HidD_GetPreparsedData(handle, &mut preparsed) {
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS {
                    ok = caps.UsagePage == TARGET_USAGE_PAGE && caps.Usage == TARGET_USAGE;
                }
                HidD_FreePreparsedData(preparsed);
            }
        }
        if !ok {
            unsafe { CloseHandle(handle) };
            return Err("打开的 HID 接口不是键盘控制接口".to_string());
        }
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            unsafe { CloseHandle(handle) };
            return Err("无法创建 HID 等待事件".to_string());
        }
        let mut name_buf = [0u16; 128];
        let product = unsafe {
            if HidD_GetProductString(
                handle,
                name_buf.as_mut_ptr() as *mut c_void,
                (name_buf.len() * 2) as u32,
            ) {
                let len = name_buf.iter().position(|&c| c == 0).unwrap_or(0);
                String::from_utf16_lossy(&name_buf[..len])
            } else {
                String::new()
            }
        };
        Ok((
            handle,
            event,
            caps.InputReportByteLength as u32,
            caps.OutputReportByteLength as u32,
            product,
        ))
    }

    pub fn sample(full: bool, sampled: Option<Instant>) -> KeyboardSnapshot {
        let mut dev = match open_device() {
            Ok(Some(d)) => d,
            Ok(None) => {
                return KeyboardSnapshot {
                    health: Some(KeyboardHealth::Missing(format!(
                        "未找到 ATK YOGO75 PRO 控制接口（VID {:04X} / UsagePage FF60 / Usage 61）",
                        ATK_VID
                    ))),
                    sampled,
                    ..Default::default()
                }
            }
            Err(e) => {
                return KeyboardSnapshot {
                    health: Some(KeyboardHealth::Error(e.clone())),
                    error: Some(e),
                    sampled,
                    ..Default::default()
                }
            }
        };
        if dev.input_len == 0 || dev.output_len == 0 {
            return KeyboardSnapshot {
                health: Some(KeyboardHealth::Error("HID 报告长度异常".to_string())),
                error: Some("HID 报告长度异常".to_string()),
                sampled,
                ..Default::default()
            };
        }
        let display_name = if dev.product.to_ascii_lowercase().contains("yogo75") {
            "ATK YOGO75 PRO".to_string()
        } else if dev.product.is_empty() {
            "ATK YOGO75 PRO".to_string()
        } else {
            dev.product.clone()
        };
        let mut snap = KeyboardSnapshot {
            health: Some(KeyboardHealth::Error("尚未读取设备信息".to_string())),
            name: display_name,
            sampled,
            ..Default::default()
        };
        let run = (|| -> Result<(), String> {
            dev.start()?;
            let info_raw = dev.transfer(CMD_INFO, 0, &[0u8; DATA_LEN])?;
            if info_raw.len() < 18 {
                return Err("设备信息返回长度不足".to_string());
            }
            let info = KeyboardInfo::parse(&info_raw);
            snap.vid = info.vid;
            snap.pid = info.pid;
            snap.firmware = info.firmware.clone();
            snap.protocol = info.protocol;
            snap.keyboard_type = info.keyboard_type;
            snap.max_brightness = info.max_brightness;
            snap.max_speed = info.max_speed;
            snap.light_mode_count = info.light_mode_count;
            snap.has_key_light = info.has_key_light;

            let func_raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?;
            if func_raw.len() < 11 {
                return Err("键盘功能配置返回长度不足".to_string());
            }
            snap.keyfunc = Some(KeyboardKeyFunc::parse(&func_raw));

            if full {
                snap.default_base = triplets_from_bytes(&dev.read_matrix(CMD_GET_DEFAULT_BASE)?);
                snap.current_base = triplets_from_bytes(&dev.read_matrix(CMD_GET_CURRENT_BASE)?);
                snap.default_fn = triplets_from_bytes(&dev.read_matrix(CMD_GET_DEFAULT_FN)?);
                snap.current_fn = triplets_from_bytes(&dev.read_matrix(CMD_GET_CURRENT_FN)?);
            }
            Ok(())
        })();
        dev.end();
        match run {
            Ok(()) => {
                snap.health = Some(KeyboardHealth::Ready);
                snap.connected = true;
                snap.error = None;
            }
            Err(e) => {
                snap.health = Some(KeyboardHealth::Error(e.clone()));
                snap.error = Some(e);
                snap.connected = false;
            }
        }
        snap
    }

    fn with_device<T>(f: impl FnOnce(&mut Device) -> Result<T, String>) -> Result<T, String> {
        let mut dev = open_device()?.ok_or_else(|| {
            format!(
                "未找到 ATK YOGO75 PRO 控制接口（VID {:04X} / UsagePage FF60 / Usage 61）",
                ATK_VID
            )
        })?;
        if !dev.can_write {
            return Err("键盘控制接口被占用：只能读取，无法下发".to_string());
        }
        dev.start()?;
        let result = f(&mut dev);
        dev.end();
        result
    }

    pub fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            let raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?;
            if raw.len() < DATA_LEN {
                return Err("读取键盘功能配置失败".to_string());
            }
            let mut func = KeyboardKeyFunc::parse(&raw);
            let color = crate::interfaces::ui::kit::parse_hex(&cfg.keyboard.color);
            // 固件用 `ledOnOff=0` 表示灯效开启；模式 0 才负责熄灭。
            // 若不强制置为开启，用户从“关闭”状态选择灯效时不会亮起。
            func.led_on = true;
            func.led_mode = cfg.keyboard.lighting_mode;
            func.brightness = cfg.keyboard.brightness.min(90);
            func.speed = (6u8).saturating_sub(cfg.keyboard.speed.min(4));
            func.colorful = cfg.keyboard.colorful;
            func.color = [color.r(), color.g(), color.b()];
            let data = func.to_raw();
            dev.transfer(CMD_SET_KEYFUNC, 0, &data)?;
            dev.transfer(CMD_SET_KEYFUNC, 56, &[0u8; 8])?;
            Ok(format!(
                "灯效已下发：{} · 亮度 {} · 速度 {}",
                mode_name(cfg.keyboard.lighting_mode),
                cfg.keyboard.brightness,
                cfg.keyboard.speed
            ))
        })
    }

    pub fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            let raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?;
            if raw.len() < DATA_LEN {
                return Err("读取键盘功能配置失败".to_string());
            }
            let mut func = KeyboardKeyFunc::parse(&raw);
            func.win_lock = cfg.keyboard.win_lock;
            func.wasd_exchange = cfg.keyboard.wasd_exchange;
            func.mac_win = cfg.keyboard.mac_mode;
            func.six_key = cfg.keyboard.six_key;
            func.scan_delay = if cfg.keyboard.low_latency { 0 } else { 2 };
            func.sleep_time = cfg.keyboard.sleep_time;
            let data = func.to_raw();
            dev.transfer(CMD_SET_KEYFUNC, 0, &data)?;
            dev.transfer(CMD_SET_KEYFUNC, 56, &[0u8; 8])?;
            Ok("按键功能已下发到键盘".to_string())
        })
    }

    pub fn apply_dot_light(cfg: &ArmouryCfg) -> Result<String, String> {
        with_device(|dev| {
            let raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?;
            if raw.len() < DATA_LEN {
                return Err("读取键盘功能配置失败".to_string());
            }
            let mut func = KeyboardKeyFunc::parse(&raw);
            let color = crate::interfaces::ui::kit::parse_hex(&cfg.keyboard.dot_color);
            // Evision V2 的点阵屏没有独立开关字段：亮度 0 即全灭。
            func.dot_on = true;
            func.dot_mode = cfg.keyboard.dot_mode;
            func.dot_brightness = cfg.keyboard.dot_brightness;
            func.dot_speed = 6u8.saturating_sub(cfg.keyboard.dot_speed.min(6));
            func.dot_colorful = false;
            func.dot_color_index = cfg.keyboard.dot_color_index;
            func.dot_color = [color.r(), color.g(), color.b()];
            let data = func.to_raw();
            dev.transfer(CMD_SET_KEYFUNC, 0, &data)?;
            dev.transfer(CMD_SET_KEYFUNC, 56, &[0u8; 8])?;
            Ok(format!(
                "点阵屏已下发：{} · 亮度 {}",
                dot_mode_name(cfg.keyboard.dot_mode),
                cfg.keyboard.dot_brightness
            ))
        })
    }

    pub fn apply_macros(cfg: &ArmouryCfg) -> Result<String, String> {
        let macros = &cfg.keyboard.macros;
        if macros.is_empty() {
            return Err("没有可下发的宏；空表不会覆盖设备现有宏".to_string());
        }
        if macros.len() > 16 {
            return Err("宏数量超过固件上限 16 个".to_string());
        }
        let buffer = build_macro_buffer(macros)?;
        with_device(|dev| {
            save_macro_backup(macros, &buffer)?;
            let total = buffer.len();
            let mut offset = 0usize;
            while offset < total {
                let end = (offset + DATA_LEN).min(total);
                dev.transfer(CMD_SET_MACRO, offset, &buffer[offset..end])?;
                offset = end;
            }
            Ok(format!("宏已下发：{} 个（{} 字节）", macros.len(), total))
        })
    }

    fn dot_mode_name(mode: u8) -> &'static str {
        match mode {
            0 => "星空",
            1 => "幽灵",
            2 => "扫描",
            3 => "光芒",
            4 => "雨滴",
            5 => "终端",
            6 => "自定义",
            7 => "打字",
            8 => "夜间烟花",
            9 => "心跳音乐",
            10 => "今日心情",
            11 => "数据穿梭",
            12 => "YOGO",
            _ => "未知模式",
        }
    }

    /// 把本地宏转换为 Evision V2 的 `0x2D` 数据包。
    ///
    /// 包结构（来自 ATK HUB v3 `EvisionV2KeyboardApi.setMacro`）：
    /// `AA 55 size_lo size_hi count_lo count_hi 00 00`
    /// + `count × offset_u16`
    /// + 每个宏 `[action_count_u16, 0, 0, actions...]`
    /// + 每条动作 `[delay_u16, keycode_u8, flags_u8]`。
    pub(super) fn build_macro_buffer(
        macros: &[crate::infrastructure::config::KeyboardMacroCfg],
    ) -> Result<Vec<u8>, String> {
        const MACRO_SLOTS: usize = 16;
        let mut encoded: Vec<Vec<u8>> = Vec::with_capacity(MACRO_SLOTS);
        for (mi, m) in macros.iter().enumerate() {
            let mut actions = Vec::new();
            for (si, step) in m.steps.iter().enumerate() {
                let (keycode, is_modifier) = macro_keycode(&step.key).ok_or_else(|| {
                    format!(
                        "宏「{}」第 {} 步无法识别按键「{}」",
                        if m.name.trim().is_empty() {
                            format!("M{}", mi + 1)
                        } else {
                            m.name.clone()
                        },
                        si + 1,
                        step.key
                    )
                })?;
                push_macro_action(&mut actions, step.delay_ms, keycode, is_modifier, false);
                push_macro_action(
                    &mut actions,
                    step.hold_ms.max(1),
                    keycode,
                    is_modifier,
                    true,
                );
            }
            encoded.push(actions);
        }
        while encoded.len() < MACRO_SLOTS {
            encoded.push(Vec::new());
        }

        let count = encoded.len();
        let mut total = 8 + count * 2;
        for actions in &encoded {
            total += 4 + actions.len();
        }
        if total > u16::MAX as usize {
            return Err("宏数据超过 65535 字节".to_string());
        }
        let mut out = vec![0u8; total];
        out[0] = 0xAA;
        out[1] = 0x55;
        out[2..4].copy_from_slice(&(total as u16).to_le_bytes());
        out[4..6].copy_from_slice(&(count as u16).to_le_bytes());
        let mut offset = 8 + count * 2;
        let mut cursor = 8 + count * 2;
        for (i, actions) in encoded.iter().enumerate() {
            out[8 + i * 2..10 + i * 2].copy_from_slice(&(offset as u16).to_le_bytes());
            let action_count = actions.len() / 4;
            out[cursor..cursor + 2].copy_from_slice(&(action_count as u16).to_le_bytes());
            // cursor + 2..cursor + 4 保持 0
            out[cursor + 4..cursor + 4 + actions.len()].copy_from_slice(actions);
            cursor += 4 + actions.len();
            offset = cursor;
        }
        Ok(out)
    }

    pub(super) fn push_macro_action(
        out: &mut Vec<u8>,
        delay_ms: u16,
        keycode: u8,
        is_modifier: bool,
        key_up: bool,
    ) {
        out.extend_from_slice(&delay_ms.to_le_bytes());
        out.push(keycode);
        // ATK HUB v3 的 KeyStatus 枚举：KeyDown=0 / KeyUp=1；
        // setMacro 再把它换算成 bit7：按下 = 1，抬起 = 0。
        let mut flags = if key_up { 0u8 } else { 0x80u8 };
        if is_modifier {
            flags |= 0x02;
        } else {
            flags |= 0x01;
        }
        out.push(flags);
    }

    /// 宏键名 → HID Usage（修饰键返回固件使用的位标志，并标记 is_modifier）。
    pub(super) fn macro_keycode(name: &str) -> Option<(u8, bool)> {
        let key = name.trim();
        let lower = key.to_ascii_lowercase();
        let special = match lower.as_str() {
            "ctrl" | "lctrl" | "leftctrl" => Some((0x01, true)),
            "shift" | "lshift" | "leftshift" => Some((0x02, true)),
            "alt" | "lalt" | "leftalt" => Some((0x04, true)),
            "win" | "lwin" | "leftwin" | "gui" => Some((0x08, true)),
            "rctrl" | "rightctrl" => Some((0x10, true)),
            "rshift" | "rightshift" => Some((0x20, true)),
            "ralt" | "rightalt" => Some((0x40, true)),
            "rwin" | "rightwin" => Some((0x80, true)),
            "esc" | "escape" => Some((0x29, false)),
            "tab" => Some((0x2B, false)),
            "capslock" | "caps" => Some((0x39, false)),
            "enter" | "return" => Some((0x28, false)),
            "backspace" => Some((0x2A, false)),
            "space" => Some((0x2C, false)),
            "insert" => Some((0x49, false)),
            "delete" | "del" => Some((0x4C, false)),
            "home" => Some((0x4A, false)),
            "end" => Some((0x4D, false)),
            "pageup" | "pgup" => Some((0x4B, false)),
            "pagedown" | "pgdn" => Some((0x4E, false)),
            "up" | "↑" => Some((0x52, false)),
            "down" | "↓" => Some((0x51, false)),
            "left" | "←" => Some((0x50, false)),
            "right" | "→" => Some((0x4F, false)),
            "minus" | "-" => Some((0x2D, false)),
            "equal" | "=" => Some((0x2E, false)),
            "leftbracket" | "[" => Some((0x2F, false)),
            "rightbracket" | "]" => Some((0x30, false)),
            "backslash" | "\\" => Some((0x31, false)),
            "semicolon" | ";" => Some((0x33, false)),
            "quote" | "'" => Some((0x34, false)),
            "comma" | "," => Some((0x36, false)),
            "period" | "." => Some((0x37, false)),
            "slash" | "/" => Some((0x38, false)),
            "grave" | "`" => Some((0x35, false)),
            _ => None,
        };
        if special.is_some() {
            return special;
        }
        if lower.len() == 1 {
            let ch = lower.as_bytes()[0];
            if ch.is_ascii_lowercase() {
                return Some((0x04 + (ch - b'a'), false));
            }
            if ch.is_ascii_digit() {
                return Some((if ch == b'0' { 0x27 } else { 0x1E + (ch - b'1') }, false));
            }
        }
        if let Some(rest) = lower.strip_prefix('f') {
            if let Ok(n) = rest.parse::<u8>() {
                if (1..=12).contains(&n) {
                    return Some((0x3A + (n - 1), false));
                }
            }
        }
        None
    }

    fn save_macro_backup(
        macros: &[crate::infrastructure::config::KeyboardMacroCfg],
        buffer: &[u8],
    ) -> Result<(), String> {
        let dir = work_dir();
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("无法创建键盘备份目录 {}：{e}", dir.display()))?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let path = dir.join(format!("macro-{stamp}.json"));
        let body = serde_json::json!({
            "macros": macros,
            "packet_hex": hex_bytes(buffer),
            "note": "写入前自动备份本地宏定义与 0x2D 数据包。"
        });
        std::fs::write(
            &path,
            serde_json::to_vec_pretty(&body).map_err(|e| format!("备份序列化失败：{e}"))?,
        )
        .map_err(|e| format!("无法写入宏备份 {}：{e}", path.display()))?;
        Ok(())
    }

    pub fn apply_keymap(layer: u8, index: u16, binding: &KeyBindingCfg) -> Result<String, String> {
        let index = index as usize;
        if index >= MATRIX_KEYS {
            return Err(format!("键位索引 {index} 超出范围"));
        }
        if layer > 1 {
            return Err("当前固件只验证了基础层与 Fn 层".to_string());
        }
        with_device(|dev| {
            let default = dev.read_matrix(if layer == 0 {
                CMD_GET_DEFAULT_BASE
            } else {
                CMD_GET_DEFAULT_FN
            })?;
            let current = dev.read_matrix(if layer == 0 {
                CMD_GET_CURRENT_BASE
            } else {
                CMD_GET_CURRENT_FN
            })?;
            let mut data = current.clone();
            data[index * 3] = binding.class;
            data[index * 3 + 1] = binding.code;
            data[index * 3 + 2] = binding.code1;
            save_backup(layer, index, binding, &current, &default)?;
            dev.write_matrix(
                if layer == 0 {
                    CMD_SET_CURRENT_BASE
                } else {
                    CMD_SET_CURRENT_FN
                },
                &data,
            )?;
            Ok(format!(
                "键位已下发：{} · 第 {index} 键 → {}",
                if layer == 0 { "基础层" } else { "Fn 层" },
                binding.label
            ))
        })
    }

    pub(super) fn apply_factory_reset() -> Result<String, String> {
        with_device(|dev| {
            let ack = dev.reset_device()?;
            Ok(if ack {
                "键盘已恢复出厂设置：0x31 复位命令已确认，设备正在应用出厂数据".to_string()
            } else {
                "键盘已收到恢复出厂命令：设备可能正在重启，稍后会自动重新采样".to_string()
            })
        })
    }

    fn save_backup(
        layer: u8,
        index: usize,
        binding: &KeyBindingCfg,
        current: &[u8],
        default: &[u8],
    ) -> Result<(), String> {
        let dir = work_dir();
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("无法创建键盘备份目录 {}：{e}", dir.display()))?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let path = dir.join(format!("keymap-{stamp}-L{layer}-K{index}.json"));
        let body = serde_json::json!({
            "layer": layer,
            "index": index,
            "binding": binding,
            "current_hex": hex_bytes(current),
            "default_hex": hex_bytes(default),
            "note": "写入前自动备份。误改可用设置页「恢复出厂设置」复位。"
        });
        std::fs::write(
            &path,
            serde_json::to_vec_pretty(&body).map_err(|e| format!("备份序列化失败：{e}"))?,
        )
        .map_err(|e| format!("无法写入键盘备份 {}：{e}", path.display()))?;
        Ok(())
    }

    fn mode_name(mode: u8) -> &'static str {
        match mode {
            0 => "关闭",
            1 => "流光 1",
            2 => "彩色呼吸",
            3 => "呼吸",
            4 => "彩虹",
            5 => "点亮",
            6 => "彩色旋涡 1",
            7 => "流光 2",
            8 => "流光 4",
            9 => "频谱波动 1",
            10 => "频谱波动 2",
            11 => "频谱波动 3",
            12 => "霓虹",
            13 => "云爆",
            14 => "彩色旋涡 2",
            15 => "彩色飘带",
            16 => "频谱扩散 1",
            17 => "彩虹交汇",
            18 => "频谱扩散 2",
            19 => "流光 3",
            20 => "动态彩虹",
            253 => "自定义",
            254 => "音乐律动",
            _ => "未知模式",
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyfunc_parse_matches_probe() {
        let raw = [
            0x00, 0x00, 0x04, 0x5A, 0x03, 0x00, 0x00, 0xC8, 0x64, 0x5A, 0x00, 0x00, 0x01, 0x22,
            0x03, 0x01, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x01, 0x5A, 0x03, 0x01, 0x00, 0xFF, 0x00,
            0x00, 0x00, 0x00, 0x1E, 0x02, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
            0x02, 0x00, 0x00, 0x00, 0xB4, 0x00, 0x00, 0x08, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        let f = KeyboardKeyFunc::parse(&raw);
        assert_eq!(f.led_mode, 4);
        assert_eq!(f.brightness, 90);
        assert_eq!(f.speed, 3);
        assert_eq!(f.color, [200, 100, 90]);
        assert_eq!(f.scan_delay, 2);
        assert_eq!(f.sleep_time, 180);
        assert!(f.led_on);
        assert!(!f.six_key);
        let round = KeyboardKeyFunc::parse(&f.to_raw());
        assert_eq!(round.color, f.color);
        assert_eq!(round.brightness, f.brightness);
    }

    #[test]
    fn info_parse_matches_probe() {
        let raw = [
            0xAA, 0xBB, 0x3B, 0x37, 0x9B, 0x11, 0x25, 0x01, 0x03, 0x01, 0x00, 0x02, 0x80, 0x04,
            0x01, 0x15, 0x5A, 0x04, 0x01,
        ];
        let info = KeyboardInfo::parse(&raw);
        assert_eq!(info.vid, 0x373B);
        assert_eq!(info.pid, 0x119B);
        assert_eq!(info.firmware, "1.25");
        assert_eq!(info.protocol, 3);
        assert_eq!(info.light_mode_count, 21);
        assert_eq!(info.max_brightness, 90);
        assert_eq!(info.max_speed, 4);
        assert!(info.has_key_light);
    }

    #[test]
    fn effective_matrix_prefers_non_zero_current() {
        let default = vec![
            KeyTriplet::new(0x10, 0, 0x29),
            KeyTriplet::new(0x10, 0, 0x3A),
        ];
        let current = vec![KeyTriplet::new(0, 0, 0x1E), KeyTriplet::new(0x30, 0, 0)];
        assert_eq!(effective_triplet(&current, &default, 0).code1, 0x1E);
        assert_eq!(effective_triplet(&current, &default, 0).class, 0x10);
        assert_eq!(effective_triplet(&current, &default, 1).class, 0x30);
        assert_eq!(effective_triplet(&current, &default, 1).code1, 0x3A);
    }

    #[test]
    fn keyfunc_dot_fields_roundtrip() {
        let mut raw = vec![0u8; DATA_LEN];
        raw[29] = 0;
        raw[30] = 8;
        raw[31] = 200;
        raw[32] = 5;
        raw[33] = 1;
        raw[34] = 3;
        raw[35] = 0x12;
        raw[36] = 0x34;
        raw[37] = 0x56;
        let f = KeyboardKeyFunc::parse(&raw);
        assert!(f.dot_on);
        assert_eq!(f.dot_mode, 8);
        assert_eq!(f.dot_brightness, 200);
        assert_eq!(f.dot_speed, 5);
        assert!(f.dot_colorful);
        assert_eq!(f.dot_color_index, 3);
        assert_eq!(f.dot_color, [0x12, 0x34, 0x56]);
        let round = KeyboardKeyFunc::parse(&f.to_raw());
        assert_eq!(round.dot_mode, 8);
        assert_eq!(round.dot_brightness, 200);
        assert_eq!(round.dot_speed, 5);
        assert_eq!(round.dot_color, [0x12, 0x34, 0x56]);
    }

    #[test]
    #[cfg(windows)]
    fn macro_keycode_mapping() {
        assert_eq!(win::macro_keycode("A"), Some((0x04, false)));
        assert_eq!(win::macro_keycode("z"), Some((0x1D, false)));
        assert_eq!(win::macro_keycode("0"), Some((0x27, false)));
        assert_eq!(win::macro_keycode("1"), Some((0x1E, false)));
        assert_eq!(win::macro_keycode("F12"), Some((0x45, false)));
        assert_eq!(win::macro_keycode("Enter"), Some((0x28, false)));
        assert_eq!(win::macro_keycode("ctrl"), Some((0x01, true)));
        assert_eq!(win::macro_keycode("RShift"), Some((0x20, true)));
        assert_eq!(win::macro_keycode("不认识"), None);
    }

    #[test]
    #[cfg(windows)]
    fn macro_buffer_layout() {
        use crate::infrastructure::config::{KeyboardMacroCfg, KeyboardMacroStepCfg};
        let macros = vec![
            KeyboardMacroCfg {
                name: "测试".to_string(),
                steps: vec![KeyboardMacroStepCfg {
                    key: "A".to_string(),
                    delay_ms: 30,
                    hold_ms: 45,
                }],
            },
            KeyboardMacroCfg {
                name: "组合".to_string(),
                steps: vec![KeyboardMacroStepCfg {
                    key: "ctrl".to_string(),
                    delay_ms: 10,
                    hold_ms: 20,
                }],
            },
        ];
        let out = win::build_macro_buffer(&macros).expect("macro buffer");
        assert_eq!(&out[..2], &[0xAA, 0x55]);
        assert_eq!(u16::from_le_bytes([out[2], out[3]]) as usize, out.len());
        assert_eq!(u16::from_le_bytes([out[4], out[5]]), 16);
        let first_offset = u16::from_le_bytes([out[8], out[9]]) as usize;
        assert_eq!(first_offset, 8 + 16 * 2);
        assert_eq!(
            u16::from_le_bytes([out[first_offset], out[first_offset + 1]]),
            2
        );
        // 第一条动作：30ms 后按下 A（普通键 flags 0x81）；45ms 后抬起（0x01）。
        assert_eq!(
            &out[first_offset + 4..first_offset + 8],
            &[30, 0, 0x04, 0x81]
        );
        assert_eq!(
            &out[first_offset + 8..first_offset + 12],
            &[45, 0, 0x04, 0x01]
        );
        let second_offset = u16::from_le_bytes([out[10], out[11]]) as usize;
        assert_eq!(
            u16::from_le_bytes([out[second_offset], out[second_offset + 1]]),
            2
        );
        // Ctrl 为修饰键：按下 0x82、抬起 0x02。
        assert_eq!(
            &out[second_offset + 4..second_offset + 8],
            &[10, 0, 0x01, 0x82]
        );
        assert_eq!(
            &out[second_offset + 8..second_offset + 12],
            &[20, 0, 0x01, 0x02]
        );
        // 其余 14 个空槽位 offset 指向空动作区，动作数为 0。
        let empty_offset = u16::from_le_bytes([out[8 + 15 * 2], out[9 + 15 * 2]]) as usize;
        assert_eq!(
            u16::from_le_bytes([out[empty_offset], out[empty_offset + 1]]),
            0
        );
    }

    /// 只读硬件冒烟测试：需要本机接着 ATK YOGO75 PRO。
    /// 运行：`cargo test --lib windows_hid_probe_smoke -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn windows_hid_probe_smoke() {
        let snap = sample(&ArmouryCfg::default(), false);
        eprintln!(
            "health={:?} name={:?} vid={:04X} pid={:04X} fw={:?}",
            snap.health, snap.name, snap.vid, snap.pid, snap.firmware
        );
        assert!(snap.health_ok(), "keyboard probe failed: {:?}", snap.health);
    }
}
