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

use wp_domain::config::{ArmouryCfg, KeyBindingCfg}; // 引入模块 wp_domain::config::
use std::time::Instant; // 引入模块 std::time::Instant

/// ATK 键盘的 HID 厂商 ID。
pub use wp_domain::contracts::hardware::keyboard::{ // 引入模块 wp_domain::contracts::hardware::keybo...
    ATK_VID, BANK_BYTES, DATA_LEN, MATRIX_BANKS, MATRIX_BYTES, MATRIX_KEYS, YOGO75_PRO_PID, // 构造或分支 ATK_VID
}; // 结束代码块

/// 串行化所有 HID 访问：后台采样线程与下发线程不会同时打开控制接口。
static HID_IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(()); // 定义静态变量 HID_IO_LOCK

fn hid_io_guard() -> std::sync::MutexGuard<'static, ()> { // 定义函数 hid_io_guard
    HID_IO_LOCK // 执行语句
        .lock() // 调用方法 lock
        .unwrap_or_else(|poisoned| poisoned.into_inner()) // 调用方法 unwrap_or_else
} // 结束代码块

// Evision V2 命令表（与 ATK HUB v3 的旧版 Evision V2 实现一致）。
const CMD_START: u8 = 0x10; // 定义常量 CMD_START
const CMD_END: u8 = 0x11; // 定义常量 CMD_END
const CMD_INFO: u8 = 0x12; // 定义常量 CMD_INFO
const CMD_GET_KEYFUNC: u8 = 0x14; // 定义常量 CMD_GET_KEYFUNC
const CMD_SET_KEYFUNC: u8 = 0x15; // 定义常量 CMD_SET_KEYFUNC
const CMD_GET_DEFAULT_BASE: u8 = 0x16; // 定义常量 CMD_GET_DEFAULT_BASE
const CMD_GET_DEFAULT_FN: u8 = 0x17; // 定义常量 CMD_GET_DEFAULT_FN
const CMD_GET_CURRENT_BASE: u8 = 0x1A; // 定义常量 CMD_GET_CURRENT_BASE
const CMD_SET_CURRENT_BASE: u8 = 0x1B; // 定义常量 CMD_SET_CURRENT_BASE
const CMD_GET_CURRENT_FN: u8 = 0x1C; // 定义常量 CMD_GET_CURRENT_FN
const CMD_SET_CURRENT_FN: u8 = 0x1D; // 定义常量 CMD_SET_CURRENT_FN
const CMD_SET_MACRO: u8 = 0x2D; // 定义常量 CMD_SET_MACRO
/// ATK HUB v3「恢复出厂设置」同款设备复位命令。
const CMD_RESET_DEVICE: u8 = 0x31; // 定义常量 CMD_RESET_DEVICE

pub use wp_domain::contracts::hardware::keyboard::{ // 引入模块 wp_domain::contracts::hardware::keybo...
    effective_triplet, mode_label, KeyTriplet, KeyboardHealth, KeyboardInfo, KeyboardKeyFunc, // 执行语句
    KeyboardSnapshot, LIGHT_MODES, // 构造或分支 KeyboardSnapshot
}; // 结束代码块

fn triplets_from_bytes(data: &[u8]) -> Vec<KeyTriplet> { // 定义函数 triplets_from_bytes
    let mut out = Vec::with_capacity(MATRIX_KEYS); // 声明可变变量 out
    for i in 0..MATRIX_KEYS { // 遍历循环
        let base = i * 3; // 绑定变量 base
        if base + 2 < data.len() { // 条件判断
            out.push(KeyTriplet::new(data[base], data[base + 1], data[base + 2])); // 执行语句
        } else { // 否则分支
            out.push(KeyTriplet::default()); // 执行语句
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 采样键盘。`full` 为 true 时额外读取四个完整矩阵（约 1 秒）；
/// 普通轮询只读设备信息与功能配置。
pub fn sample(cfg: &ArmouryCfg, full: bool) -> KeyboardSnapshot { // 定义公开函数 sample
    let sampled = Some(Instant::now()); // 绑定变量 sampled
    if !cfg.keyboard.enabled { // 条件判断
        return KeyboardSnapshot { // 返回结果
            health: Some(KeyboardHealth::Disabled), // 字段/参数 health
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        }; // 结束代码块
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = full; // 绑定变量 _
        KeyboardSnapshot { // 构造或分支 KeyboardSnapshot
            health: Some(KeyboardHealth::Unsupported( // 字段/参数 health
                "键盘 HID 控制仅在 Windows 上提供".to_string(), // 执行语句
            )), // 执行语句
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        } // 结束代码块
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::sample(full, sampled) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 后台下发灯效：读取当前功能配置 → 修改照明字段 → 两包写回。
pub fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_lighting
    if !cfg.keyboard.enabled { // 条件判断
        return Err("键盘页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("键盘控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_lighting(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 后台下发性能 / 按键功能字段。
pub fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_performance
    if !cfg.keyboard.enabled { // 条件判断
        return Err("键盘页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("键盘控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_performance(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 下发 YOGO75 PRO 点阵屏灯效（只改 `0x14` 的 LedTFT 字段）。
pub fn apply_dot_light(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_dot_light
    if !cfg.keyboard.enabled { // 条件判断
        return Err("键盘页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("键盘控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_dot_light(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 把本地宏列表按 Evision V2 `0x2D` 协议写入键盘。
pub fn apply_macros(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_macros
    if !cfg.keyboard.enabled { // 条件判断
        return Err("键盘页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("键盘控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_macros(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 后台写入一个键位。`layer` 0 = 基础层，1 = Fn 层；`index` 为矩阵索引。
pub fn apply_keymap(layer: u8, index: u16, binding: &KeyBindingCfg) -> Result<String, String> { // 定义公开函数 apply_keymap
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = (layer, index, binding); // 绑定变量 _
        Err("键盘控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_keymap(layer, index, binding) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 恢复出厂设置：下发 ATK HUB v3 同款 `0x31` 复位命令。
///
/// Evision V2 固件收到 `0x31` 后自行恢复出厂数据；键盘可能立即重启并重新枚举，
/// 因此收不到回复也按成功处理，采样线程稍后会重新识别设备。
pub fn apply_factory_reset() -> Result<String, String> { // 定义公开函数 apply_factory_reset
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        Err("键盘控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_factory_reset() // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 备份目录：`<config>/armoury/keyboard`。
pub fn work_dir() -> std::path::PathBuf { // 定义公开函数 work_dir
    wp_domain::config::config_dir() // 字段/参数 wp_domain
        .join("armoury") // 调用方法 join
        .join("keyboard") // 调用方法 join
} // 结束代码块

pub fn hex_bytes(data: &[u8]) -> String { // 定义公开函数 hex_bytes
    let mut s = String::with_capacity(data.len() * 2); // 声明可变变量 s
    for b in data { // 遍历循环
        use std::fmt::Write; // 引入模块 std::fmt::Write
        let _ = write!(s, "{b:02X}"); // 绑定变量 _
    } // 结束代码块
    s // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
mod win { // 声明子模块 win
    use super::*; // 引入模块 super::*
    use std::ffi::c_void; // 引入模块 std::ffi::c_void
    use std::os::windows::ffi::OsStringExt; // 引入模块 std::os::windows::ffi::OsStringExt
    use windows_sys::core::GUID; // 引入模块 windows_sys::core::GUID
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{ // 引入模块 windows_sys::Win32::Devices::DeviceAn...
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, // 构造或分支 SetupDiDestroyDeviceInfoList
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, // 构造或分支 SetupDiGetDeviceInterfaceDetailW
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W, // 构造或分支 SP_DEVICE_INTERFACE_DATA
    }; // 结束代码块
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{ // 引入模块 windows_sys::Win32::Devices::HumanInt...
        HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetHidGuid, HidD_GetPreparsedData, // 构造或分支 HidD_FreePreparsedData
        HidD_GetProductString, HidP_GetCaps, HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS, // 构造或分支 HidD_GetProductString
    }; // 结束代码块
    use windows_sys::Win32::Foundation::{ // 引入模块 windows_sys::Win32::Foundation::
        CloseHandle, GetLastError, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE, // 构造或分支 CloseHandle
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT, // 构造或分支 INVALID_HANDLE_VALUE
    }; // 结束代码块
    use windows_sys::Win32::Storage::FileSystem::{ // 引入模块 windows_sys::Win32::Storage::FileSyst...
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, // 构造或分支 CreateFileW
        OPEN_EXISTING, // 构造或分支 OPEN_EXISTING
    }; // 结束代码块
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject}; // 引入模块 windows_sys::Win32::System::Threading::
    use windows_sys::Win32::System::IO::OVERLAPPED; // 引入模块 windows_sys::Win32::System::IO::OVERL...

    const REPORT_LEN: usize = 65; // 定义常量 REPORT_LEN
    const TARGET_USAGE_PAGE: u16 = 0xFF60; // 定义常量 TARGET_USAGE_PAGE
    const TARGET_USAGE: u16 = 0x61; // 定义常量 TARGET_USAGE
    const IO_TIMEOUT_MS: u32 = 1500; // 定义常量 IO_TIMEOUT_MS

    struct Device { // 定义结构体 Device
        handle: HANDLE, // 字段/参数 handle
        event: HANDLE, // 字段/参数 event
        input_len: u32, // 字段/参数 input_len
        output_len: u32, // 字段/参数 output_len
        can_write: bool, // 字段/参数 can_write
        req: u16, // 字段/参数 req
        product: String, // 字段/参数 product
    } // 结束代码块

    impl Device { // 实现方法或特征
        fn next_req(&mut self) -> u16 { // 定义函数 next_req
            self.req = self.req.wrapping_add(1); // 赋值 self.req
            if self.req == 0 { // 条件判断
                self.req = 1; // 赋值 self.req
            } // 结束代码块
            self.req // 执行语句
        } // 结束代码块

        fn write_report(&mut self, bytes: &[u8]) -> Result<usize, String> { // 定义函数 write_report
            if !self.can_write { // 条件判断
                return Err("控制接口以只读方式打开，无法写入（可能被 ATK HUB 占用）".to_string()); // 返回结果
            } // 结束代码块
            let mut ov = zero_overlapped(); // 声明可变变量 ov
            ov.hEvent = self.event; // 赋值 ov.hEvent
            unsafe { ResetEvent(self.event) }; // 不安全代码块
            let written: u32; // 绑定变量 written
            let ok = unsafe { // 绑定变量 ok
                WriteFile( // 调用 WriteFile
                    self.handle, // 执行语句
                    bytes.as_ptr(), // 执行语句
                    bytes.len() as u32, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                    &mut ov, // 执行语句
                ) // 结束代码块
            }; // 结束代码块
            if ok == 0 { // 条件判断
                let err = unsafe { GetLastError() }; // 绑定变量 err
                if err != ERROR_IO_PENDING { // 条件判断
                    return Err(format!("HID 写入失败（错误码 {err}）")); // 返回结果
                } // 结束代码块
                match unsafe { WaitForSingleObject(self.event, IO_TIMEOUT_MS) } { // 模式匹配分支
                    WAIT_OBJECT_0 => {} // 匹配分支处理
                    WAIT_TIMEOUT => { // 匹配分支处理
                        unsafe { // 不安全代码块
                            windows_sys::Win32::System::IO::CancelIoEx(self.handle, &ov); // 字段/参数 windows_sys
                        } // 结束代码块
                        return Err("HID 写入超时（键盘可能被 ATK HUB 独占）".to_string()); // 返回结果
                    } // 结束代码块
                    other => return Err(format!("等待 HID 写入完成失败（等待码 {other}）")), // 匹配分支处理
                } // 结束代码块
                let mut transferred = 0u32; // 声明可变变量 transferred
                let got = unsafe { // 绑定变量 got
                    windows_sys::Win32::System::IO::GetOverlappedResult( // 字段/参数 windows_sys
                        self.handle, // 执行语句
                        &ov, // 执行语句
                        &mut transferred, // 执行语句
                        0, // 执行语句
                    ) // 结束代码块
                }; // 结束代码块
                if got == 0 { // 条件判断
                    let err = unsafe { GetLastError() }; // 绑定变量 err
                    return Err(format!("HID 写入未完成（错误码 {err}）")); // 返回结果
                } // 结束代码块
                written = transferred; // 赋值 written
            } else { // 否则分支
                let mut transferred = 0u32; // 声明可变变量 transferred
                unsafe { // 不安全代码块
                    windows_sys::Win32::System::IO::GetOverlappedResult( // 字段/参数 windows_sys
                        self.handle, // 执行语句
                        &ov, // 执行语句
                        &mut transferred, // 执行语句
                        0, // 执行语句
                    ); // 执行语句
                } // 结束代码块
                written = transferred; // 赋值 written
            } // 结束代码块
            Ok(written as usize) // 返回成功结果
        } // 结束代码块

        fn read_report(&mut self, buf: &mut [u8]) -> Result<usize, String> { // 定义函数 read_report
            let mut ov = zero_overlapped(); // 声明可变变量 ov
            ov.hEvent = self.event; // 赋值 ov.hEvent
            unsafe { ResetEvent(self.event) }; // 不安全代码块
            let read: u32; // 绑定变量 read
            let ok = unsafe { // 绑定变量 ok
                ReadFile( // 调用 ReadFile
                    self.handle, // 执行语句
                    buf.as_mut_ptr(), // 执行语句
                    buf.len() as u32, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                    &mut ov, // 执行语句
                ) // 结束代码块
            }; // 结束代码块
            if ok == 0 { // 条件判断
                let err = unsafe { GetLastError() }; // 绑定变量 err
                if err != ERROR_IO_PENDING { // 条件判断
                    return Err(format!("HID 读取失败（错误码 {err}）")); // 返回结果
                } // 结束代码块
                match unsafe { WaitForSingleObject(self.event, IO_TIMEOUT_MS) } { // 模式匹配分支
                    WAIT_OBJECT_0 => {} // 匹配分支处理
                    WAIT_TIMEOUT => { // 匹配分支处理
                        unsafe { // 不安全代码块
                            windows_sys::Win32::System::IO::CancelIoEx(self.handle, &ov); // 字段/参数 windows_sys
                        } // 结束代码块
                        return Err("HID 读取超时（键盘可能被 ATK HUB 独占）".to_string()); // 返回结果
                    } // 结束代码块
                    other => return Err(format!("等待 HID 读取完成失败（等待码 {other}）")), // 匹配分支处理
                } // 结束代码块
                let mut transferred = 0u32; // 声明可变变量 transferred
                let got = unsafe { // 绑定变量 got
                    windows_sys::Win32::System::IO::GetOverlappedResult( // 字段/参数 windows_sys
                        self.handle, // 执行语句
                        &ov, // 执行语句
                        &mut transferred, // 执行语句
                        0, // 执行语句
                    ) // 结束代码块
                }; // 结束代码块
                if got == 0 { // 条件判断
                    let err = unsafe { GetLastError() }; // 绑定变量 err
                    return Err(format!("HID 读取未完成（错误码 {err}）")); // 返回结果
                } // 结束代码块
                read = transferred; // 赋值 read
            } else { // 否则分支
                let mut transferred = 0u32; // 声明可变变量 transferred
                unsafe { // 不安全代码块
                    windows_sys::Win32::System::IO::GetOverlappedResult( // 字段/参数 windows_sys
                        self.handle, // 执行语句
                        &ov, // 执行语句
                        &mut transferred, // 执行语句
                        0, // 执行语句
                    ); // 执行语句
                } // 结束代码块
                read = transferred; // 赋值 read
            } // 结束代码块
            Ok(read as usize) // 返回成功结果
        } // 结束代码块

        fn transfer(&mut self, cmd: u8, offset: usize, data: &[u8]) -> Result<Vec<u8>, String> { // 定义函数 transfer
            let req = self.next_req(); // 绑定变量 req
            let mut packet = [0u8; 64]; // 声明可变变量 packet
            packet[0] = 0xAA; // 赋值 packet[0]
            packet[1] = cmd; // 赋值 packet[1]
            packet[2] = (offset & 0xFF) as u8; // 赋值 packet[2]
            packet[3] = ((offset >> 8) & 0xFF) as u8; // 赋值 packet[3]
            packet[4] = data.len().min(DATA_LEN) as u8; // 赋值 packet[4]
            packet[5] = (req & 0xFF) as u8; // 赋值 packet[5]
            packet[6] = ((req >> 8) & 0xFF) as u8; // 赋值 packet[6]
            let len = data.len().min(DATA_LEN); // 绑定变量 len
            packet[8..8 + len].copy_from_slice(&data[..len]); // 执行语句

            let mut out = [0u8; REPORT_LEN]; // 声明可变变量 out
            out[1..1 + packet.len()].copy_from_slice(&packet); // 执行语句
            self.write_report(&out)?; // 调用 write_report

            for _ in 0..8 { // 遍历循环
                let mut buf = [0u8; REPORT_LEN]; // 声明可变变量 buf
                let n = self.read_report(&mut buf)?; // 绑定变量 n
                if n < 2 { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let body = &buf[1..n.min(REPORT_LEN)]; // 绑定变量 body
                if body.len() < 9 || body[0] != 0xAA || body[1] != cmd { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let resp_req = body[5] as u16 | (body[6] as u16) << 8; // 绑定变量 resp_req
                if resp_req != req { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                if body[7] != 0x55 { // 条件判断
                    return Err(format!( // 返回结果
                        "键盘拒绝命令 0x{cmd:02X}（状态 0x{:02X}）", // 执行语句
                        body[7] // 执行语句
                    )); // 执行语句
                } // 结束代码块
                let data_len = (body[4] as usize).min(body.len().saturating_sub(8)); // 绑定变量 data_len
                return Ok(body[8..8 + data_len].to_vec()); // 返回结果
            } // 结束代码块
            Err(format!("键盘命令 0x{cmd:02X} 无匹配响应")) // 返回错误结果
        } // 结束代码块

        fn read_matrix(&mut self, cmd: u8) -> Result<Vec<u8>, String> { // 定义函数 read_matrix
            let mut out = Vec::with_capacity(MATRIX_BYTES); // 声明可变变量 out
            for bank in 0..MATRIX_BANKS { // 遍历循环
                let chunk = self.transfer(cmd, bank * BANK_BYTES, &[0u8; BANK_BYTES])?; // 绑定变量 chunk
                if chunk.len() < BANK_BYTES { // 条件判断
                    return Err(format!( // 返回结果
                        "矩阵命令 0x{cmd:02X} 第 {bank} 包只返回 {} 字节", // 执行语句
                        chunk.len() // 执行语句
                    )); // 执行语句
                } // 结束代码块
                out.extend_from_slice(&chunk[..BANK_BYTES]); // 执行语句
            } // 结束代码块
            Ok(out) // 返回成功结果
        } // 结束代码块

        fn write_matrix(&mut self, cmd: u8, data: &[u8]) -> Result<(), String> { // 定义函数 write_matrix
            if data.len() < MATRIX_BYTES { // 条件判断
                return Err("矩阵数据不足 392 字节".to_string()); // 返回结果
            } // 结束代码块
            for bank in 0..MATRIX_BANKS { // 遍历循环
                let start = bank * BANK_BYTES; // 绑定变量 start
                self.transfer(cmd, start, &data[start..start + BANK_BYTES])?; // 调用 transfer
            } // 结束代码块
            Ok(()) // 返回成功结果
        } // 结束代码块

        /// ATK HUB v3 同款 `0x31` 复位帧：先写入、再尽力收一帧回复。
        ///
        /// 写入失败（接口被占用等）如实返回错误；写完读不到回复时，视为设备已复位并
        /// 重新枚举，返回 `Ok(false)`（调用方文案区分「已确认」与「已下发」）。
        fn reset_device(&mut self) -> Result<bool, String> { // 定义函数 reset_device
            let req = self.next_req(); // 绑定变量 req
            let mut packet = [0u8; 64]; // 声明可变变量 packet
            packet[0] = 0xAA; // 赋值 packet[0]
            packet[1] = CMD_RESET_DEVICE; // 赋值 packet[1]
            packet[5] = (req & 0xFF) as u8; // 赋值 packet[5]
            packet[6] = ((req >> 8) & 0xFF) as u8; // 赋值 packet[6]
            let mut out = [0u8; REPORT_LEN]; // 声明可变变量 out
            out[1..1 + packet.len()].copy_from_slice(&packet); // 执行语句
            self.write_report(&out)?; // 调用 write_report

            for _ in 0..3 { // 遍历循环
                let mut buf = [0u8; REPORT_LEN]; // 声明可变变量 buf
                match self.read_report(&mut buf) { // 模式匹配分支
                    Ok(n) if n >= 2 => { // 返回成功结果
                        let body = &buf[1..n.min(REPORT_LEN)]; // 绑定变量 body
                        if body.len() < 9 || body[0] != 0xAA || body[1] != CMD_RESET_DEVICE { // 条件判断
                            continue; // 跳过本轮继续循环
                        } // 结束代码块
                        let resp_req = body[5] as u16 | (body[6] as u16) << 8; // 绑定变量 resp_req
                        if resp_req != req { // 条件判断
                            continue; // 跳过本轮继续循环
                        } // 结束代码块
                        if body[7] != 0x55 { // 条件判断
                            return Err(format!("键盘拒绝复位命令 0x31（状态 0x{:02X}）", body[7])); // 返回结果
                        } // 结束代码块
                        return Ok(true); // 返回结果
                    } // 结束代码块
                    _ => { // 匹配分支处理
                        // 复位后设备摘下重新枚举，句柄读取失败是正常现象。
                        return Ok(false); // 返回结果
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            Ok(false) // 返回成功结果
        } // 结束代码块

        fn start(&mut self) -> Result<(), String> { // 定义函数 start
            self.transfer(CMD_START, 0, &[]).map(|_| ()) // 调用 transfer
        } // 结束代码块

        fn end(&mut self) { // 定义函数 end
            let _ = self.transfer(CMD_END, 0, &[]); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    impl Drop for Device { // 实现方法或特征
        fn drop(&mut self) { // 定义函数 drop
            unsafe { // 不安全代码块
                if !self.event.is_null() && self.event != INVALID_HANDLE_VALUE { // 条件判断
                    CloseHandle(self.event); // 调用 CloseHandle
                } // 结束代码块
                if self.handle != INVALID_HANDLE_VALUE { // 条件判断
                    CloseHandle(self.handle); // 调用 CloseHandle
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn zero_overlapped() -> OVERLAPPED { // 定义函数 zero_overlapped
        unsafe { std::mem::zeroed() } // 不安全代码块
    } // 结束代码块

    fn wide(path: &str) -> Vec<u16> { // 定义函数 wide
        path.encode_utf16().chain(std::iter::once(0)).collect() // 执行语句
    } // 结束代码块

    /// 枚举 ATK 控制接口。返回 `Ok(None)` 表示没有匹配设备。
    fn find_interfaces() -> Result<Vec<String>, String> { // 定义函数 find_interfaces
        let mut paths = Vec::new(); // 声明可变变量 paths
        unsafe { // 不安全代码块
            let mut guid = GUID::from_u128(0); // 声明可变变量 guid
            HidD_GetHidGuid(&mut guid); // 调用 HidD_GetHidGuid
            let info = SetupDiGetClassDevsW( // 绑定变量 info
                &guid, // 执行语句
                std::ptr::null(), // 字段/参数 std
                std::ptr::null_mut(), // 字段/参数 std
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE, // 执行语句
            ); // 执行语句
            if info == INVALID_HANDLE_VALUE as isize { // 条件判断
                return Err("无法枚举 HID 设备（SetupDiGetClassDevsW 失败）".to_string()); // 返回结果
            } // 结束代码块
            let mut index = 0u32; // 声明可变变量 index
            loop { // 持续循环
                let mut iface = SP_DEVICE_INTERFACE_DATA { // 声明可变变量 iface
                    cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32, // 执行语句
                    ..Default::default() // 链式调用
                }; // 结束代码块
                let ok = // 绑定变量 ok
                    SetupDiEnumDeviceInterfaces(info, std::ptr::null(), &guid, index, &mut iface); // 调用 SetupDiEnumDeviceInterfaces
                if ok == 0 { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
                index += 1; // 执行语句
                let mut required = 0u32; // 声明可变变量 required
                SetupDiGetDeviceInterfaceDetailW( // 调用 SetupDiGetDeviceInterfaceDetailW
                    info, // 传入或列举 info
                    &iface, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                    0, // 执行语句
                    &mut required, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                ); // 执行语句
                if required == 0 { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let words = (required as usize + 7) / 8; // 绑定变量 words
                let mut storage = vec![0u64; words]; // 声明可变变量 storage
                let detail = storage.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W; // 绑定变量 detail
                std::ptr::write_unaligned( // 字段/参数 std
                    detail, // 传入或列举 detail
                    SP_DEVICE_INTERFACE_DETAIL_DATA_W { // 构造或分支 SP_DEVICE_INTERFACE_DETAIL_DATA_W
                        cbSize: std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32, // 执行语句
                        DevicePath: [0], // 执行语句
                    }, // 结束代码块
                ); // 执行语句
                if SetupDiGetDeviceInterfaceDetailW( // 条件判断
                    info, // 传入或列举 info
                    &iface, // 执行语句
                    detail, // 传入或列举 detail
                    required, // 传入或列举 required
                    std::ptr::null_mut(), // 字段/参数 std
                    std::ptr::null_mut(), // 字段/参数 std
                ) == 0 // 执行语句
                { // 开始代码块
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let path_ptr = (storage.as_ptr() as *const u8).add(4) as *const u16; // 绑定变量 path_ptr
                let max_units = required.saturating_sub(4) as usize / 2; // 绑定变量 max_units
                let mut units = Vec::with_capacity(max_units); // 声明可变变量 units
                for i in 0..max_units { // 遍历循环
                    let c = *path_ptr.add(i); // 绑定变量 c
                    if c == 0 { // 条件判断
                        break; // 跳出循环
                    } // 结束代码块
                    units.push(c); // 执行语句
                } // 结束代码块
                if units.is_empty() { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let path = std::ffi::OsString::from_wide(&units) // 绑定变量 path
                    .to_string_lossy() // 调用方法 to_string_lossy
                    .to_string(); // 类型/字符串转换
                if let Some(dev) = probe_path(&path)? { // 模式匹配条件分支
                    let _ = dev; // 只用于筛选，实际打开留给调用方。
                    paths.push(path); // 执行语句
                } // 结束代码块
            } // 结束代码块
            SetupDiDestroyDeviceInfoList(info); // 调用 SetupDiDestroyDeviceInfoList
        } // 结束代码块
        Ok(paths) // 返回成功结果
    } // 结束代码块

    /// 打开路径并确认 UsagePage / Usage / VID；不是目标设备则返回 `Ok(None)`。
    fn probe_path(path: &str) -> Result<Option<()>, String> { // 定义函数 probe_path
        let wide_path = wide(path); // 绑定变量 wide_path
        let handle = unsafe { // 绑定变量 handle
            CreateFileW( // 调用 CreateFileW
                wide_path.as_ptr(), // 执行语句
                GENERIC_READ, // 构造或分支 GENERIC_READ
                FILE_SHARE_READ | FILE_SHARE_WRITE, // 执行语句
                std::ptr::null(), // 字段/参数 std
                OPEN_EXISTING, // 构造或分支 OPEN_EXISTING
                0, // 执行语句
                std::ptr::null_mut(), // 字段/参数 std
            ) // 结束代码块
        }; // 结束代码块
        if handle == INVALID_HANDLE_VALUE { // 条件判断
            return Ok(None); // 返回结果
        } // 结束代码块
        let mut attrs = HIDD_ATTRIBUTES { // 声明可变变量 attrs
            Size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32, // 执行语句
            ..Default::default() // 链式调用
        }; // 结束代码块
        let mut caps = HIDP_CAPS::default(); // 声明可变变量 caps
        let mut preparsed: isize = 0; // 声明可变变量 preparsed
        let mut matched = false; // 声明可变变量 matched
        unsafe { // 不安全代码块
            let attrs_ok = HidD_GetAttributes(handle, &mut attrs); // 绑定变量 attrs_ok
            let prep_ok = if attrs_ok { // 绑定变量 prep_ok
                HidD_GetPreparsedData(handle, &mut preparsed) // 调用 HidD_GetPreparsedData
            } else { // 否则分支
                false // 布尔常量值
            }; // 结束代码块
            if attrs_ok && prep_ok { // 条件判断
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS { // 条件判断
                    matched = attrs.VendorID == ATK_VID // 赋值 matched
                        && caps.UsagePage == TARGET_USAGE_PAGE // 执行语句
                        && caps.Usage == TARGET_USAGE; // 执行语句
                } // 结束代码块
                HidD_FreePreparsedData(preparsed); // 调用 HidD_FreePreparsedData
            } // 结束代码块
            CloseHandle(handle); // 调用 CloseHandle
        } // 结束代码块
        Ok(if matched { Some(()) } else { None }) // 返回成功结果
    } // 结束代码块

    fn open_device() -> Result<Option<Device>, String> { // 定义函数 open_device
        let paths = find_interfaces()?; // 绑定变量 paths
        if paths.is_empty() { // 条件判断
            return Ok(None); // 返回结果
        } // 结束代码块
        let mut last_err = String::new(); // 声明可变变量 last_err
        for path in paths { // 遍历循环
            match open_path(&path, true) { // 模式匹配分支
                Ok((handle, event, input_len, output_len, product)) => { // 返回成功结果
                    return Ok(Some(Device { // 返回结果
                        handle, // 传入或列举 handle
                        event, // 传入或列举 event
                        input_len, // 传入或列举 input_len
                        output_len, // 传入或列举 output_len
                        can_write: true, // 字段/参数 can_write
                        req: 0, // 字段/参数 req
                        product, // 传入或列举 product
                    })) // 执行语句
                } // 结束代码块
                Err(e) => last_err = e, // 返回错误结果
            } // 结束代码块
            // 写权限被占用时退回只读，至少还能显示真实状态。
            if let Ok((handle, event, input_len, output_len, product)) = open_path(&path, false) { // 模式匹配条件分支
                return Ok(Some(Device { // 返回结果
                    handle, // 传入或列举 handle
                    event, // 传入或列举 event
                    input_len, // 传入或列举 input_len
                    output_len, // 传入或列举 output_len
                    can_write: false, // 字段/参数 can_write
                    req: 0, // 字段/参数 req
                    product, // 传入或列举 product
                })); // 执行语句
            } // 结束代码块
        } // 结束代码块
        Err(if last_err.is_empty() { // 返回错误结果
            "无法打开键盘控制接口".to_string() // 执行语句
        } else { // 否则分支
            last_err // 执行语句
        }) // 结束代码块
    } // 结束代码块

    fn open_path(path: &str, write: bool) -> Result<(HANDLE, HANDLE, u32, u32, String), String> { // 定义函数 open_path
        let wide_path = wide(path); // 绑定变量 wide_path
        let access = if write { // 绑定变量 access
            GENERIC_READ | GENERIC_WRITE // 执行语句
        } else { // 否则分支
            GENERIC_READ // 执行语句
        }; // 结束代码块
        let handle = unsafe { // 绑定变量 handle
            CreateFileW( // 调用 CreateFileW
                wide_path.as_ptr(), // 执行语句
                access, // 传入或列举 access
                FILE_SHARE_READ | FILE_SHARE_WRITE, // 执行语句
                std::ptr::null(), // 字段/参数 std
                OPEN_EXISTING, // 构造或分支 OPEN_EXISTING
                FILE_FLAG_OVERLAPPED, // 构造或分支 FILE_FLAG_OVERLAPPED
                std::ptr::null_mut(), // 字段/参数 std
            ) // 结束代码块
        }; // 结束代码块
        if handle == INVALID_HANDLE_VALUE { // 条件判断
            let err = unsafe { GetLastError() }; // 绑定变量 err
            return Err(format!("无法打开键盘控制接口（错误码 {err}）")); // 返回结果
        } // 结束代码块
        let mut caps = HIDP_CAPS::default(); // 声明可变变量 caps
        let mut preparsed: isize = 0; // 声明可变变量 preparsed
        let mut ok = false; // 声明可变变量 ok
        unsafe { // 不安全代码块
            if HidD_GetPreparsedData(handle, &mut preparsed) { // 条件判断
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS { // 条件判断
                    ok = caps.UsagePage == TARGET_USAGE_PAGE && caps.Usage == TARGET_USAGE; // 赋值 ok
                } // 结束代码块
                HidD_FreePreparsedData(preparsed); // 调用 HidD_FreePreparsedData
            } // 结束代码块
        } // 结束代码块
        if !ok { // 条件判断
            unsafe { CloseHandle(handle) }; // 不安全代码块
            return Err("打开的 HID 接口不是键盘控制接口".to_string()); // 返回结果
        } // 结束代码块
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) }; // 绑定变量 event
        if event.is_null() { // 条件判断
            unsafe { CloseHandle(handle) }; // 不安全代码块
            return Err("无法创建 HID 等待事件".to_string()); // 返回结果
        } // 结束代码块
        let mut name_buf = [0u16; 128]; // 声明可变变量 name_buf
        let product = unsafe { // 绑定变量 product
            if HidD_GetProductString( // 条件判断
                handle, // 传入或列举 handle
                name_buf.as_mut_ptr() as *mut c_void, // 执行语句
                (name_buf.len() * 2) as u32, // 执行语句
            ) { // 执行语句
                let len = name_buf.iter().position(|&c| c == 0).unwrap_or(0); // 绑定变量 len
                String::from_utf16_lossy(&name_buf[..len]) // 执行语句
            } else { // 否则分支
                String::new() // 执行语句
            } // 结束代码块
        }; // 结束代码块
        Ok(( // 返回成功结果
            handle, // 传入或列举 handle
            event, // 传入或列举 event
            caps.InputReportByteLength as u32, // 执行语句
            caps.OutputReportByteLength as u32, // 执行语句
            product, // 传入或列举 product
        )) // 执行语句
    } // 结束代码块

    pub fn sample(full: bool, sampled: Option<Instant>) -> KeyboardSnapshot { // 定义公开函数 sample
        let mut dev = match open_device() { // 声明可变变量 dev
            Ok(Some(d)) => d, // 返回成功结果
            Ok(None) => { // 返回成功结果
                return KeyboardSnapshot { // 返回结果
                    health: Some(KeyboardHealth::Missing(format!( // 字段/参数 health
                        "未找到 ATK YOGO75 PRO 控制接口（VID {:04X} / UsagePage FF60 / Usage 61）", // 执行语句
                        ATK_VID // 执行语句
                    ))), // 执行语句
                    sampled, // 传入或列举 sampled
                    ..Default::default() // 链式调用
                } // 结束代码块
            } // 结束代码块
            Err(e) => { // 返回错误结果
                return KeyboardSnapshot { // 返回结果
                    health: Some(KeyboardHealth::Error(e.clone())), // 字段/参数 health
                    error: Some(e), // 字段/参数 error
                    sampled, // 传入或列举 sampled
                    ..Default::default() // 链式调用
                } // 结束代码块
            } // 结束代码块
        }; // 结束代码块
        if dev.input_len == 0 || dev.output_len == 0 { // 条件判断
            return KeyboardSnapshot { // 返回结果
                health: Some(KeyboardHealth::Error("HID 报告长度异常".to_string())), // 字段/参数 health
                error: Some("HID 报告长度异常".to_string()), // 字段/参数 error
                sampled, // 传入或列举 sampled
                ..Default::default() // 链式调用
            }; // 结束代码块
        } // 结束代码块
        let display_name = if dev.product.to_ascii_lowercase().contains("yogo75") { // 绑定变量 display_name
            "ATK YOGO75 PRO".to_string() // 执行语句
        } else if dev.product.is_empty() { // 否则若满足条件
            "ATK YOGO75 PRO".to_string() // 执行语句
        } else { // 否则分支
            dev.product.clone() // 执行语句
        }; // 结束代码块
        let mut snap = KeyboardSnapshot { // 声明可变变量 snap
            health: Some(KeyboardHealth::Error("尚未读取设备信息".to_string())), // 字段/参数 health
            name: display_name, // 字段/参数 name
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        }; // 结束代码块
        let run = (|| -> Result<(), String> { // 绑定变量 run
            dev.start()?; // 错误向上传播
            let info_raw = dev.transfer(CMD_INFO, 0, &[0u8; DATA_LEN])?; // 绑定变量 info_raw
            if info_raw.len() < 18 { // 条件判断
                return Err("设备信息返回长度不足".to_string()); // 返回结果
            } // 结束代码块
            let info = KeyboardInfo::parse(&info_raw); // 绑定变量 info
            snap.vid = info.vid; // 赋值 snap.vid
            snap.pid = info.pid; // 赋值 snap.pid
            snap.firmware = info.firmware.clone(); // 赋值 snap.firmware
            snap.protocol = info.protocol; // 赋值 snap.protocol
            snap.keyboard_type = info.keyboard_type; // 赋值 snap.keyboard_type
            snap.max_brightness = info.max_brightness; // 赋值 snap.max_brightness
            snap.max_speed = info.max_speed; // 赋值 snap.max_speed
            snap.light_mode_count = info.light_mode_count; // 赋值 snap.light_mode_count
            snap.has_key_light = info.has_key_light; // 赋值 snap.has_key_light

            let func_raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?; // 绑定变量 func_raw
            if func_raw.len() < 11 { // 条件判断
                return Err("键盘功能配置返回长度不足".to_string()); // 返回结果
            } // 结束代码块
            snap.keyfunc = Some(KeyboardKeyFunc::parse(&func_raw)); // 赋值 snap.keyfunc

            if full { // 条件判断
                snap.default_base = triplets_from_bytes(&dev.read_matrix(CMD_GET_DEFAULT_BASE)?); // 赋值 snap.default_base
                snap.current_base = triplets_from_bytes(&dev.read_matrix(CMD_GET_CURRENT_BASE)?); // 赋值 snap.current_base
                snap.default_fn = triplets_from_bytes(&dev.read_matrix(CMD_GET_DEFAULT_FN)?); // 赋值 snap.default_fn
                snap.current_fn = triplets_from_bytes(&dev.read_matrix(CMD_GET_CURRENT_FN)?); // 赋值 snap.current_fn
            } // 结束代码块
            Ok(()) // 返回成功结果
        })(); // 执行语句
        dev.end(); // 执行语句
        match run { // 模式匹配分支
            Ok(()) => { // 返回成功结果
                snap.health = Some(KeyboardHealth::Ready); // 赋值 snap.health
                snap.connected = true; // 赋值 snap.connected
                snap.error = None; // 赋值 snap.error
            } // 结束代码块
            Err(e) => { // 返回错误结果
                snap.health = Some(KeyboardHealth::Error(e.clone())); // 赋值 snap.health
                snap.error = Some(e); // 赋值 snap.error
                snap.connected = false; // 赋值 snap.connected
            } // 结束代码块
        } // 结束代码块
        snap // 执行语句
    } // 结束代码块

    fn with_device<T>(f: impl FnOnce(&mut Device) -> Result<T, String>) -> Result<T, String> { // 定义函数 with_device
        let mut dev = open_device()?.ok_or_else(|| { // 声明可变变量 dev
            format!( // 格式化字符串
                "未找到 ATK YOGO75 PRO 控制接口（VID {:04X} / UsagePage FF60 / Usage 61）", // 执行语句
                ATK_VID // 执行语句
            ) // 结束代码块
        })?; // 错误向上传播
        if !dev.can_write { // 条件判断
            return Err("键盘控制接口被占用：只能读取，无法下发".to_string()); // 返回结果
        } // 结束代码块
        dev.start()?; // 错误向上传播
        let result = f(&mut dev); // 绑定变量 result
        dev.end(); // 执行语句
        result // 执行语句
    } // 结束代码块

    pub fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_lighting
        with_device(|dev| { // 调用 with_device
            let raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?; // 绑定变量 raw
            if raw.len() < DATA_LEN { // 条件判断
                return Err("读取键盘功能配置失败".to_string()); // 返回结果
            } // 结束代码块
            let mut func = KeyboardKeyFunc::parse(&raw); // 声明可变变量 func
            let color = wp_domain::util::parse_hex_rgb(&cfg.keyboard.color); // 绑定变量 color
            // 固件用 `ledOnOff=0` 表示灯效开启；模式 0 才负责熄灭。
            // 若不强制置为开启，用户从“关闭”状态选择灯效时不会亮起。
            func.led_on = true; // 赋值 func.led_on
            func.led_mode = cfg.keyboard.lighting_mode; // 赋值 func.led_mode
            func.brightness = cfg.keyboard.brightness.min(90); // 赋值 func.brightness
            func.speed = (6u8).saturating_sub(cfg.keyboard.speed.min(4)); // 赋值 func.speed
            func.colorful = cfg.keyboard.colorful; // 赋值 func.colorful
            func.color = [color[0], color[1], color[2]]; // 赋值 func.color
            let data = func.to_raw(); // 绑定变量 data
            dev.transfer(CMD_SET_KEYFUNC, 0, &data)?; // 错误向上传播
            dev.transfer(CMD_SET_KEYFUNC, 56, &[0u8; 8])?; // 错误向上传播
            Ok(format!( // 返回成功结果
                "灯效已下发：{} · 亮度 {} · 速度 {}", // 执行语句
                mode_name(cfg.keyboard.lighting_mode), // 调用 mode_name
                cfg.keyboard.brightness, // 执行语句
                cfg.keyboard.speed // 执行语句
            )) // 执行语句
        }) // 结束代码块
    } // 结束代码块

    pub fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_performance
        with_device(|dev| { // 调用 with_device
            let raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?; // 绑定变量 raw
            if raw.len() < DATA_LEN { // 条件判断
                return Err("读取键盘功能配置失败".to_string()); // 返回结果
            } // 结束代码块
            let mut func = KeyboardKeyFunc::parse(&raw); // 声明可变变量 func
            func.win_lock = cfg.keyboard.win_lock; // 赋值 func.win_lock
            func.wasd_exchange = cfg.keyboard.wasd_exchange; // 赋值 func.wasd_exchange
            func.mac_win = cfg.keyboard.mac_mode; // 赋值 func.mac_win
            func.six_key = cfg.keyboard.six_key; // 赋值 func.six_key
            func.scan_delay = if cfg.keyboard.low_latency { 0 } else { 2 }; // 赋值 func.scan_delay
            func.sleep_time = cfg.keyboard.sleep_time; // 赋值 func.sleep_time
            let data = func.to_raw(); // 绑定变量 data
            dev.transfer(CMD_SET_KEYFUNC, 0, &data)?; // 错误向上传播
            dev.transfer(CMD_SET_KEYFUNC, 56, &[0u8; 8])?; // 错误向上传播
            Ok("按键功能已下发到键盘".to_string()) // 返回成功结果
        }) // 结束代码块
    } // 结束代码块

    pub fn apply_dot_light(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_dot_light
        with_device(|dev| { // 调用 with_device
            let raw = dev.transfer(CMD_GET_KEYFUNC, 0, &[0u8; DATA_LEN])?; // 绑定变量 raw
            if raw.len() < DATA_LEN { // 条件判断
                return Err("读取键盘功能配置失败".to_string()); // 返回结果
            } // 结束代码块
            let mut func = KeyboardKeyFunc::parse(&raw); // 声明可变变量 func
            let color = wp_domain::util::parse_hex_rgb(&cfg.keyboard.dot_color); // 绑定变量 color
            // Evision V2 的点阵屏没有独立开关字段：亮度 0 即全灭。
            func.dot_on = true; // 赋值 func.dot_on
            func.dot_mode = cfg.keyboard.dot_mode; // 赋值 func.dot_mode
            func.dot_brightness = cfg.keyboard.dot_brightness; // 赋值 func.dot_brightness
            func.dot_speed = 6u8.saturating_sub(cfg.keyboard.dot_speed.min(6)); // 赋值 func.dot_speed
            func.dot_colorful = false; // 赋值 func.dot_colorful
            func.dot_color_index = cfg.keyboard.dot_color_index; // 赋值 func.dot_color_index
            func.dot_color = [color[0], color[1], color[2]]; // 赋值 func.dot_color
            let data = func.to_raw(); // 绑定变量 data
            dev.transfer(CMD_SET_KEYFUNC, 0, &data)?; // 错误向上传播
            dev.transfer(CMD_SET_KEYFUNC, 56, &[0u8; 8])?; // 错误向上传播
            Ok(format!( // 返回成功结果
                "点阵屏已下发：{} · 亮度 {}", // 执行语句
                dot_mode_name(cfg.keyboard.dot_mode), // 调用 dot_mode_name
                cfg.keyboard.dot_brightness // 执行语句
            )) // 执行语句
        }) // 结束代码块
    } // 结束代码块

    pub fn apply_macros(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_macros
        let macros = &cfg.keyboard.macros; // 绑定变量 macros
        if macros.is_empty() { // 条件判断
            return Err("没有可下发的宏；空表不会覆盖设备现有宏".to_string()); // 返回结果
        } // 结束代码块
        if macros.len() > 16 { // 条件判断
            return Err("宏数量超过固件上限 16 个".to_string()); // 返回结果
        } // 结束代码块
        let buffer = build_macro_buffer(macros)?; // 绑定变量 buffer
        with_device(|dev| { // 调用 with_device
            save_macro_backup(macros, &buffer)?; // 调用 save_macro_backup
            let total = buffer.len(); // 绑定变量 total
            let mut offset = 0usize; // 声明可变变量 offset
            while offset < total { // 条件循环
                let end = (offset + DATA_LEN).min(total); // 绑定变量 end
                dev.transfer(CMD_SET_MACRO, offset, &buffer[offset..end])?; // 错误向上传播
                offset = end; // 赋值 offset
            } // 结束代码块
            Ok(format!("宏已下发：{} 个（{} 字节）", macros.len(), total)) // 返回成功结果
        }) // 结束代码块
    } // 结束代码块

    fn dot_mode_name(mode: u8) -> &'static str { // 定义函数 dot_mode_name
        match mode { // 模式匹配分支
            0 => "星空", // 匹配分支处理
            1 => "幽灵", // 匹配分支处理
            2 => "扫描", // 匹配分支处理
            3 => "光芒", // 匹配分支处理
            4 => "雨滴", // 匹配分支处理
            5 => "终端", // 匹配分支处理
            6 => "自定义", // 匹配分支处理
            7 => "打字", // 匹配分支处理
            8 => "夜间烟花", // 匹配分支处理
            9 => "心跳音乐", // 匹配分支处理
            10 => "今日心情", // 匹配分支处理
            11 => "数据穿梭", // 匹配分支处理
            12 => "YOGO", // 匹配分支处理
            _ => "未知模式", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 把本地宏转换为 Evision V2 的 `0x2D` 数据包。
    ///
    /// 包结构（来自 ATK HUB v3 `EvisionV2KeyboardApi.setMacro`）：
    /// `AA 55 size_lo size_hi count_lo count_hi 00 00`（中文说明）
    /// + `count × offset_u16`（中文说明）
    /// + 每个宏 `[action_count_u16, 0, 0, actions...]`
    /// + 每条动作 `[delay_u16, keycode_u8, flags_u8]`。
    pub(super) fn build_macro_buffer( // 定义公开函数 build_macro_buffer
        macros: &[wp_domain::config::KeyboardMacroCfg], // 字段/参数 macros
    ) -> Result<Vec<u8>, String> { // 执行语句
        const MACRO_SLOTS: usize = 16; // 定义常量 MACRO_SLOTS
        let mut encoded: Vec<Vec<u8>> = Vec::with_capacity(MACRO_SLOTS); // 声明可变变量 encoded
        for (mi, m) in macros.iter().enumerate() { // 遍历循环
            let mut actions = Vec::new(); // 声明可变变量 actions
            for (si, step) in m.steps.iter().enumerate() { // 遍历循环
                let (keycode, is_modifier) = macro_keycode(&step.key).ok_or_else(|| { // 解构绑定变量
                    format!( // 格式化字符串
                        "宏「{}」第 {} 步无法识别按键「{}」", // 执行语句
                        if m.name.trim().is_empty() { // 条件判断
                            format!("M{}", mi + 1) // 格式化字符串
                        } else { // 否则分支
                            m.name.clone() // 执行语句
                        }, // 结束代码块
                        si + 1, // 执行语句
                        step.key // 执行语句
                    ) // 结束代码块
                })?; // 错误向上传播
                push_macro_action(&mut actions, step.delay_ms, keycode, is_modifier, false); // 调用 push_macro_action
                push_macro_action( // 调用 push_macro_action
                    &mut actions, // 执行语句
                    step.hold_ms.max(1), // 执行语句
                    keycode, // 传入或列举 keycode
                    is_modifier, // 传入或列举 is_modifier
                    true, // 布尔常量值
                ); // 执行语句
            } // 结束代码块
            encoded.push(actions); // 执行语句
        } // 结束代码块
        while encoded.len() < MACRO_SLOTS { // 条件循环
            encoded.push(Vec::new()); // 执行语句
        } // 结束代码块

        let count = encoded.len(); // 绑定变量 count
        let mut total = 8 + count * 2; // 声明可变变量 total
        for actions in &encoded { // 遍历循环
            total += 4 + actions.len(); // 执行语句
        } // 结束代码块
        if total > u16::MAX as usize { // 条件判断
            return Err("宏数据超过 65535 字节".to_string()); // 返回结果
        } // 结束代码块
        let mut out = vec![0u8; total]; // 声明可变变量 out
        out[0] = 0xAA; // 赋值 out[0]
        out[1] = 0x55; // 赋值 out[1]
        out[2..4].copy_from_slice(&(total as u16).to_le_bytes()); // 执行语句
        out[4..6].copy_from_slice(&(count as u16).to_le_bytes()); // 执行语句
        let mut offset = 8 + count * 2; // 声明可变变量 offset
        let mut cursor = 8 + count * 2; // 声明可变变量 cursor
        for (i, actions) in encoded.iter().enumerate() { // 遍历循环
            out[8 + i * 2..10 + i * 2].copy_from_slice(&(offset as u16).to_le_bytes()); // 执行语句
            let action_count = actions.len() / 4; // 绑定变量 action_count
            out[cursor..cursor + 2].copy_from_slice(&(action_count as u16).to_le_bytes()); // 执行语句
            // cursor + 2..cursor + 4 保持 0
            out[cursor + 4..cursor + 4 + actions.len()].copy_from_slice(actions); // 执行语句
            cursor += 4 + actions.len(); // 执行语句
            offset = cursor; // 赋值 offset
        } // 结束代码块
        Ok(out) // 返回成功结果
    } // 结束代码块

    pub(super) fn push_macro_action( // 定义公开函数 push_macro_action
        out: &mut Vec<u8>, // 字段/参数 out
        delay_ms: u16, // 字段/参数 delay_ms
        keycode: u8, // 字段/参数 keycode
        is_modifier: bool, // 字段/参数 is_modifier
        key_up: bool, // 字段/参数 key_up
    ) { // 执行语句
        out.extend_from_slice(&delay_ms.to_le_bytes()); // 执行语句
        out.push(keycode); // 执行语句
        // ATK HUB v3 的 KeyStatus 枚举：KeyDown=0 / KeyUp=1；
        // setMacro 再把它换算成 bit7：按下 = 1，抬起 = 0。
        let mut flags = if key_up { 0u8 } else { 0x80u8 }; // 声明可变变量 flags
        if is_modifier { // 条件判断
            flags |= 0x02; // 执行语句
        } else { // 否则分支
            flags |= 0x01; // 执行语句
        } // 结束代码块
        out.push(flags); // 执行语句
    } // 结束代码块

    /// 宏键名 → HID Usage（修饰键返回固件使用的位标志，并标记 is_modifier）。
    pub(super) fn macro_keycode(name: &str) -> Option<(u8, bool)> { // 定义公开函数 macro_keycode
        let key = name.trim(); // 绑定变量 key
        let lower = key.to_ascii_lowercase(); // 绑定变量 lower
        let special = match lower.as_str() { // 绑定变量 special
            "ctrl" | "lctrl" | "leftctrl" => Some((0x01, true)), // 匹配分支处理
            "shift" | "lshift" | "leftshift" => Some((0x02, true)), // 匹配分支处理
            "alt" | "lalt" | "leftalt" => Some((0x04, true)), // 匹配分支处理
            "win" | "lwin" | "leftwin" | "gui" => Some((0x08, true)), // 匹配分支处理
            "rctrl" | "rightctrl" => Some((0x10, true)), // 匹配分支处理
            "rshift" | "rightshift" => Some((0x20, true)), // 匹配分支处理
            "ralt" | "rightalt" => Some((0x40, true)), // 匹配分支处理
            "rwin" | "rightwin" => Some((0x80, true)), // 匹配分支处理
            "esc" | "escape" => Some((0x29, false)), // 匹配分支处理
            "tab" => Some((0x2B, false)), // 匹配分支处理
            "capslock" | "caps" => Some((0x39, false)), // 匹配分支处理
            "enter" | "return" => Some((0x28, false)), // 匹配分支处理
            "backspace" => Some((0x2A, false)), // 匹配分支处理
            "space" => Some((0x2C, false)), // 匹配分支处理
            "insert" => Some((0x49, false)), // 匹配分支处理
            "delete" | "del" => Some((0x4C, false)), // 匹配分支处理
            "home" => Some((0x4A, false)), // 匹配分支处理
            "end" => Some((0x4D, false)), // 匹配分支处理
            "pageup" | "pgup" => Some((0x4B, false)), // 匹配分支处理
            "pagedown" | "pgdn" => Some((0x4E, false)), // 匹配分支处理
            "up" | "↑" => Some((0x52, false)), // 匹配分支处理
            "down" | "↓" => Some((0x51, false)), // 匹配分支处理
            "left" | "←" => Some((0x50, false)), // 匹配分支处理
            "right" | "→" => Some((0x4F, false)), // 匹配分支处理
            "minus" | "-" => Some((0x2D, false)), // 匹配分支处理
            "equal" | "=" => Some((0x2E, false)), // 匹配分支处理
            "leftbracket" | "[" => Some((0x2F, false)), // 匹配分支处理
            "rightbracket" | "]" => Some((0x30, false)), // 匹配分支处理
            "backslash" | "\\" => Some((0x31, false)), // 匹配分支处理
            "semicolon" | ";" => Some((0x33, false)), // 匹配分支处理
            "quote" | "'" => Some((0x34, false)), // 匹配分支处理
            "comma" | "," => Some((0x36, false)), // 匹配分支处理
            "period" | "." => Some((0x37, false)), // 匹配分支处理
            "slash" | "/" => Some((0x38, false)), // 匹配分支处理
            "grave" | "`" => Some((0x35, false)), // 匹配分支处理
            _ => None, // 匹配分支处理
        }; // 结束代码块
        if special.is_some() { // 条件判断
            return special; // 返回结果
        } // 结束代码块
        if lower.len() == 1 { // 条件判断
            let ch = lower.as_bytes()[0]; // 绑定变量 ch
            if ch.is_ascii_lowercase() { // 条件判断
                return Some((0x04 + (ch - b'a'), false)); // 返回结果
            } // 结束代码块
            if ch.is_ascii_digit() { // 条件判断
                return Some((if ch == b'0' { 0x27 } else { 0x1E + (ch - b'1') }, false)); // 返回结果
            } // 结束代码块
        } // 结束代码块
        if let Some(rest) = lower.strip_prefix('f') { // 模式匹配条件分支
            if let Ok(n) = rest.parse::<u8>() { // 模式匹配条件分支
                if (1..=12).contains(&n) { // 条件判断
                    return Some((0x3A + (n - 1), false)); // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        None // 空选项值
    } // 结束代码块

    fn save_macro_backup( // 定义函数 save_macro_backup
        macros: &[wp_domain::config::KeyboardMacroCfg], // 字段/参数 macros
        buffer: &[u8], // 字段/参数 buffer
    ) -> Result<(), String> { // 执行语句
        let dir = work_dir(); // 绑定变量 dir
        std::fs::create_dir_all(&dir) // 字段/参数 std
            .map_err(|e| format!("无法创建键盘备份目录 {}：{e}", dir.display()))?; // 错误处理与转换
        let stamp = std::time::SystemTime::now() // 绑定变量 stamp
            .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
            .map(|d| d.as_secs()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let path = dir.join(format!("macro-{stamp}.json")); // 绑定变量 path
        let body = serde_json::json!({ // 绑定变量 body
            "macros": macros, // 执行语句
            "packet_hex": hex_bytes(buffer), // 执行语句
            "note": "写入前自动备份本地宏定义与 0x2D 数据包。" // 执行语句
        }); // 结束代码块
        std::fs::write( // 字段/参数 std
            &path, // 执行语句
            serde_json::to_vec_pretty(&body).map_err(|e| format!("备份序列化失败：{e}"))?, // 字段/参数 serde_json
        ) // 结束代码块
        .map_err(|e| format!("无法写入宏备份 {}：{e}", path.display()))?; // 错误处理与转换
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn apply_keymap(layer: u8, index: u16, binding: &KeyBindingCfg) -> Result<String, String> { // 定义公开函数 apply_keymap
        let index = index as usize; // 绑定变量 index
        if index >= MATRIX_KEYS { // 条件判断
            return Err(format!("键位索引 {index} 超出范围")); // 返回结果
        } // 结束代码块
        if layer > 1 { // 条件判断
            return Err("当前固件只验证了基础层与 Fn 层".to_string()); // 返回结果
        } // 结束代码块
        with_device(|dev| { // 调用 with_device
            let default = dev.read_matrix(if layer == 0 { // 绑定变量 default
                CMD_GET_DEFAULT_BASE // 执行语句
            } else { // 否则分支
                CMD_GET_DEFAULT_FN // 执行语句
            })?; // 错误向上传播
            let current = dev.read_matrix(if layer == 0 { // 绑定变量 current
                CMD_GET_CURRENT_BASE // 执行语句
            } else { // 否则分支
                CMD_GET_CURRENT_FN // 执行语句
            })?; // 错误向上传播
            let mut data = current.clone(); // 声明可变变量 data
            data[index * 3] = binding.class; // 赋值 data[index * 3]
            data[index * 3 + 1] = binding.code; // 赋值 data[index * 3 + 1]
            data[index * 3 + 2] = binding.code1; // 赋值 data[index * 3 + 2]
            save_backup(layer, index, binding, &current, &default)?; // 调用 save_backup
            dev.write_matrix( // 执行语句
                if layer == 0 { // 条件判断
                    CMD_SET_CURRENT_BASE // 执行语句
                } else { // 否则分支
                    CMD_SET_CURRENT_FN // 执行语句
                }, // 结束代码块
                &data, // 执行语句
            )?; // 错误向上传播
            Ok(format!( // 返回成功结果
                "键位已下发：{} · 第 {index} 键 → {}", // 执行语句
                if layer == 0 { "基础层" } else { "Fn 层" }, // 条件判断
                binding.label // 执行语句
            )) // 执行语句
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn apply_factory_reset() -> Result<String, String> { // 定义公开函数 apply_factory_reset
        with_device(|dev| { // 调用 with_device
            let ack = dev.reset_device()?; // 绑定变量 ack
            Ok(if ack { // 返回成功结果
                "键盘已恢复出厂设置：0x31 复位命令已确认，设备正在应用出厂数据".to_string() // 执行语句
            } else { // 否则分支
                "键盘已收到恢复出厂命令：设备可能正在重启，稍后会自动重新采样".to_string() // 执行语句
            }) // 结束代码块
        }) // 结束代码块
    } // 结束代码块

    fn save_backup( // 定义函数 save_backup
        layer: u8, // 字段/参数 layer
        index: usize, // 字段/参数 index
        binding: &KeyBindingCfg, // 字段/参数 binding
        current: &[u8], // 字段/参数 current
        default: &[u8], // 字段/参数 default
    ) -> Result<(), String> { // 执行语句
        let dir = work_dir(); // 绑定变量 dir
        std::fs::create_dir_all(&dir) // 字段/参数 std
            .map_err(|e| format!("无法创建键盘备份目录 {}：{e}", dir.display()))?; // 错误处理与转换
        let stamp = std::time::SystemTime::now() // 绑定变量 stamp
            .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
            .map(|d| d.as_secs()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let path = dir.join(format!("keymap-{stamp}-L{layer}-K{index}.json")); // 绑定变量 path
        let body = serde_json::json!({ // 绑定变量 body
            "layer": layer, // 执行语句
            "index": index, // 执行语句
            "binding": binding, // 执行语句
            "current_hex": hex_bytes(current), // 执行语句
            "default_hex": hex_bytes(default), // 执行语句
            "note": "写入前自动备份。误改可用设置页「恢复出厂设置」复位。" // 执行语句
        }); // 结束代码块
        std::fs::write( // 字段/参数 std
            &path, // 执行语句
            serde_json::to_vec_pretty(&body).map_err(|e| format!("备份序列化失败：{e}"))?, // 字段/参数 serde_json
        ) // 结束代码块
        .map_err(|e| format!("无法写入键盘备份 {}：{e}", path.display()))?; // 错误处理与转换
        Ok(()) // 返回成功结果
    } // 结束代码块

    fn mode_name(mode: u8) -> &'static str { // 定义函数 mode_name
        match mode { // 模式匹配分支
            0 => "关闭", // 匹配分支处理
            1 => "流光 1", // 匹配分支处理
            2 => "彩色呼吸", // 匹配分支处理
            3 => "呼吸", // 匹配分支处理
            4 => "彩虹", // 匹配分支处理
            5 => "点亮", // 匹配分支处理
            6 => "彩色旋涡 1", // 匹配分支处理
            7 => "流光 2", // 匹配分支处理
            8 => "流光 4", // 匹配分支处理
            9 => "频谱波动 1", // 匹配分支处理
            10 => "频谱波动 2", // 匹配分支处理
            11 => "频谱波动 3", // 匹配分支处理
            12 => "霓虹", // 匹配分支处理
            13 => "云爆", // 匹配分支处理
            14 => "彩色旋涡 2", // 匹配分支处理
            15 => "彩色飘带", // 匹配分支处理
            16 => "频谱扩散 1", // 匹配分支处理
            17 => "彩虹交汇", // 匹配分支处理
            18 => "频谱扩散 2", // 匹配分支处理
            19 => "流光 3", // 匹配分支处理
            20 => "动态彩虹", // 匹配分支处理
            253 => "自定义", // 匹配分支处理
            254 => "音乐律动", // 匹配分支处理
            _ => "未知模式", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn keyfunc_parse_matches_probe() { // 定义函数 keyfunc_parse_matches_probe
        let raw = [ // 绑定变量 raw
            0x00, 0x00, 0x04, 0x5A, 0x03, 0x00, 0x00, 0xC8, 0x64, 0x5A, 0x00, 0x00, 0x01, 0x22, // 执行语句
            0x03, 0x01, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x01, 0x5A, 0x03, 0x01, 0x00, 0xFF, 0x00, // 执行语句
            0x00, 0x00, 0x00, 0x1E, 0x02, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, // 执行语句
            0x02, 0x00, 0x00, 0x00, 0xB4, 0x00, 0x00, 0x08, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, // 执行语句
        ]; // 执行语句
        let f = KeyboardKeyFunc::parse(&raw); // 绑定变量 f
        assert_eq!(f.led_mode, 4); // 断言校验结果
        assert_eq!(f.brightness, 90); // 断言校验结果
        assert_eq!(f.speed, 3); // 断言校验结果
        assert_eq!(f.color, [200, 100, 90]); // 断言校验结果
        assert_eq!(f.scan_delay, 2); // 断言校验结果
        assert_eq!(f.sleep_time, 180); // 断言校验结果
        assert!(f.led_on); // 断言校验结果
        assert!(!f.six_key); // 断言校验结果
        let round = KeyboardKeyFunc::parse(&f.to_raw()); // 绑定变量 round
        assert_eq!(round.color, f.color); // 断言校验结果
        assert_eq!(round.brightness, f.brightness); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn info_parse_matches_probe() { // 定义函数 info_parse_matches_probe
        let raw = [ // 绑定变量 raw
            0xAA, 0xBB, 0x3B, 0x37, 0x9B, 0x11, 0x25, 0x01, 0x03, 0x01, 0x00, 0x02, 0x80, 0x04, // 执行语句
            0x01, 0x15, 0x5A, 0x04, 0x01, // 执行语句
        ]; // 执行语句
        let info = KeyboardInfo::parse(&raw); // 绑定变量 info
        assert_eq!(info.vid, 0x373B); // 断言校验结果
        assert_eq!(info.pid, 0x119B); // 断言校验结果
        assert_eq!(info.firmware, "1.25"); // 断言校验结果
        assert_eq!(info.protocol, 3); // 断言校验结果
        assert_eq!(info.light_mode_count, 21); // 断言校验结果
        assert_eq!(info.max_brightness, 90); // 断言校验结果
        assert_eq!(info.max_speed, 4); // 断言校验结果
        assert!(info.has_key_light); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn effective_matrix_prefers_non_zero_current() { // 定义函数 effective_matrix_prefers_non_zero_current
        let default = vec![ // 绑定变量 default
            KeyTriplet::new(0x10, 0, 0x29), // 执行语句
            KeyTriplet::new(0x10, 0, 0x3A), // 执行语句
        ]; // 执行语句
        let current = vec![KeyTriplet::new(0, 0, 0x1E), KeyTriplet::new(0x30, 0, 0)]; // 绑定变量 current
        assert_eq!(effective_triplet(&current, &default, 0).code1, 0x1E); // 断言校验结果
        assert_eq!(effective_triplet(&current, &default, 0).class, 0x10); // 断言校验结果
        assert_eq!(effective_triplet(&current, &default, 1).class, 0x30); // 断言校验结果
        assert_eq!(effective_triplet(&current, &default, 1).code1, 0x3A); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn keyfunc_dot_fields_roundtrip() { // 定义函数 keyfunc_dot_fields_roundtrip
        let mut raw = vec![0u8; DATA_LEN]; // 声明可变变量 raw
        raw[29] = 0; // 赋值 raw[29]
        raw[30] = 8; // 赋值 raw[30]
        raw[31] = 200; // 赋值 raw[31]
        raw[32] = 5; // 赋值 raw[32]
        raw[33] = 1; // 赋值 raw[33]
        raw[34] = 3; // 赋值 raw[34]
        raw[35] = 0x12; // 赋值 raw[35]
        raw[36] = 0x34; // 赋值 raw[36]
        raw[37] = 0x56; // 赋值 raw[37]
        let f = KeyboardKeyFunc::parse(&raw); // 绑定变量 f
        assert!(f.dot_on); // 断言校验结果
        assert_eq!(f.dot_mode, 8); // 断言校验结果
        assert_eq!(f.dot_brightness, 200); // 断言校验结果
        assert_eq!(f.dot_speed, 5); // 断言校验结果
        assert!(f.dot_colorful); // 断言校验结果
        assert_eq!(f.dot_color_index, 3); // 断言校验结果
        assert_eq!(f.dot_color, [0x12, 0x34, 0x56]); // 断言校验结果
        let round = KeyboardKeyFunc::parse(&f.to_raw()); // 绑定变量 round
        assert_eq!(round.dot_mode, 8); // 断言校验结果
        assert_eq!(round.dot_brightness, 200); // 断言校验结果
        assert_eq!(round.dot_speed, 5); // 断言校验结果
        assert_eq!(round.dot_color, [0x12, 0x34, 0x56]); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[cfg(windows)] // 条件编译属性
    fn macro_keycode_mapping() { // 定义函数 macro_keycode_mapping
        assert_eq!(win::macro_keycode("A"), Some((0x04, false))); // 断言校验结果
        assert_eq!(win::macro_keycode("z"), Some((0x1D, false))); // 断言校验结果
        assert_eq!(win::macro_keycode("0"), Some((0x27, false))); // 断言校验结果
        assert_eq!(win::macro_keycode("1"), Some((0x1E, false))); // 断言校验结果
        assert_eq!(win::macro_keycode("F12"), Some((0x45, false))); // 断言校验结果
        assert_eq!(win::macro_keycode("Enter"), Some((0x28, false))); // 断言校验结果
        assert_eq!(win::macro_keycode("ctrl"), Some((0x01, true))); // 断言校验结果
        assert_eq!(win::macro_keycode("RShift"), Some((0x20, true))); // 断言校验结果
        assert_eq!(win::macro_keycode("不认识"), None); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[cfg(windows)] // 条件编译属性
    fn macro_buffer_layout() { // 定义函数 macro_buffer_layout
        use wp_domain::config::{KeyboardMacroCfg, KeyboardMacroStepCfg}; // 引入模块 wp_domain::config::
        let macros = vec![ // 绑定变量 macros
            KeyboardMacroCfg { // 构造或分支 KeyboardMacroCfg
                name: "测试".to_string(), // 字段/参数 name
                steps: vec![KeyboardMacroStepCfg { // 字段/参数 steps
                    key: "A".to_string(), // 字段/参数 key
                    delay_ms: 30, // 字段/参数 delay_ms
                    hold_ms: 45, // 字段/参数 hold_ms
                }], // 执行语句
            }, // 结束代码块
            KeyboardMacroCfg { // 构造或分支 KeyboardMacroCfg
                name: "组合".to_string(), // 字段/参数 name
                steps: vec![KeyboardMacroStepCfg { // 字段/参数 steps
                    key: "ctrl".to_string(), // 字段/参数 key
                    delay_ms: 10, // 字段/参数 delay_ms
                    hold_ms: 20, // 字段/参数 hold_ms
                }], // 执行语句
            }, // 结束代码块
        ]; // 执行语句
        let out = win::build_macro_buffer(&macros).expect("macro buffer"); // 绑定变量 out
        assert_eq!(&out[..2], &[0xAA, 0x55]); // 断言校验结果
        assert_eq!(u16::from_le_bytes([out[2], out[3]]) as usize, out.len()); // 断言校验结果
        assert_eq!(u16::from_le_bytes([out[4], out[5]]), 16); // 断言校验结果
        let first_offset = u16::from_le_bytes([out[8], out[9]]) as usize; // 绑定变量 first_offset
        assert_eq!(first_offset, 8 + 16 * 2); // 断言校验结果
        assert_eq!( // 断言校验结果
            u16::from_le_bytes([out[first_offset], out[first_offset + 1]]), // 字段/参数 u16
            2 // 执行语句
        ); // 执行语句
        // 第一条动作：30ms 后按下 A（普通键 flags 0x81）；45ms 后抬起（0x01）。
        assert_eq!( // 断言校验结果
            &out[first_offset + 4..first_offset + 8], // 执行语句
            &[30, 0, 0x04, 0x81] // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            &out[first_offset + 8..first_offset + 12], // 执行语句
            &[45, 0, 0x04, 0x01] // 执行语句
        ); // 执行语句
        let second_offset = u16::from_le_bytes([out[10], out[11]]) as usize; // 绑定变量 second_offset
        assert_eq!( // 断言校验结果
            u16::from_le_bytes([out[second_offset], out[second_offset + 1]]), // 字段/参数 u16
            2 // 执行语句
        ); // 执行语句
        // Ctrl 为修饰键：按下 0x82、抬起 0x02。
        assert_eq!( // 断言校验结果
            &out[second_offset + 4..second_offset + 8], // 执行语句
            &[10, 0, 0x01, 0x82] // 执行语句
        ); // 执行语句
        assert_eq!( // 断言校验结果
            &out[second_offset + 8..second_offset + 12], // 执行语句
            &[20, 0, 0x01, 0x02] // 执行语句
        ); // 执行语句
        // 其余 14 个空槽位 offset 指向空动作区，动作数为 0。
        let empty_offset = u16::from_le_bytes([out[8 + 15 * 2], out[9 + 15 * 2]]) as usize; // 绑定变量 empty_offset
        assert_eq!( // 断言校验结果
            u16::from_le_bytes([out[empty_offset], out[empty_offset + 1]]), // 字段/参数 u16
            0 // 执行语句
        ); // 执行语句
    } // 结束代码块

    /// 只读硬件冒烟测试：需要本机接着 ATK YOGO75 PRO。
    /// 运行：`cargo test --lib windows_hid_probe_smoke -- --ignored --nocapture`
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn windows_hid_probe_smoke() { // 定义函数 windows_hid_probe_smoke
        let snap = sample(&ArmouryCfg::default(), false); // 绑定变量 snap
        eprintln!( // 输出控制台信息
            "health={:?} name={:?} vid={:04X} pid={:04X} fw={:?}", // 执行语句
            snap.health, snap.name, snap.vid, snap.pid, snap.firmware // 执行语句
        ); // 执行语句
        assert!(snap.health_ok(), "keyboard probe failed: {:?}", snap.health); // 断言校验结果
    } // 结束代码块
} // 结束代码块
