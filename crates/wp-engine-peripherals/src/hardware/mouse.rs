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

use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
use std::time::Instant; // 引入模块 std::time::Instant

/// 达尔优 EM915 的 USB VID。
pub use wp_domain::contracts::hardware::mouse::{ // 引入模块 wp_domain::contracts::hardware::mouse::
    EM915_PID, EM915_VID, FEATURE_LEN, REPORT_LEN, TARGET_USAGE, TARGET_USAGE_PAGE, // 构造或分支 EM915_PID
}; // 结束代码块

// 只读命令
const CMD_GET_REPORT_RATE: u8 = 0x81; // 定义常量 CMD_GET_REPORT_RATE
const CMD_GET_PROFILE: u8 = 0x82; // 定义常量 CMD_GET_PROFILE
const CMD_GET_DPI_STAGE: u8 = 0x8B; // 定义常量 CMD_GET_DPI_STAGE
const CMD_GET_LIGHTING: u8 = 0x8D; // 定义常量 CMD_GET_LIGHTING
const CMD_GET_XY: u8 = 0x8E; // 定义常量 CMD_GET_XY
const CMD_GET_COLORS: u8 = 0x90; // 定义常量 CMD_GET_COLORS
const CMD_GET_DPI: u8 = 0x91; // 定义常量 CMD_GET_DPI
const CMD_GET_MATRIX: u8 = 0x92; // 定义常量 CMD_GET_MATRIX

// 写入命令
const CMD_SET_REPORT_RATE: u8 = 0x01; // 定义常量 CMD_SET_REPORT_RATE
const CMD_SET_PROFILE: u8 = 0x02; // 定义常量 CMD_SET_PROFILE
const CMD_SET_LIGHTING: u8 = 0x0D; // 定义常量 CMD_SET_LIGHTING
const CMD_SET_XY: u8 = 0x0E; // 定义常量 CMD_SET_XY
const CMD_SET_COLORS: u8 = 0x10; // 定义常量 CMD_SET_COLORS
const CMD_SET_DPI: u8 = 0x11; // 定义常量 CMD_SET_DPI
const CMD_SET_MATRIX: u8 = 0x12; // 定义常量 CMD_SET_MATRIX

/// 串行化所有 EM915 HID 访问：采样线程与下发线程不会同时打开控制接口。
static HID_IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(()); // 定义静态变量 HID_IO_LOCK

fn hid_io_guard() -> std::sync::MutexGuard<'static, ()> { // 定义函数 hid_io_guard
    HID_IO_LOCK // 执行语句
        .lock() // 调用方法 lock
        .unwrap_or_else(|poisoned| poisoned.into_inner()) // 调用方法 unwrap_or_else
} // 结束代码块

pub use wp_domain::contracts::hardware::mouse::{ // 引入模块 wp_domain::contracts::hardware::mouse::
    binding_label, decode_dpi, default_dpi_enabled, default_dpi_values, default_matrix, // 执行语句
    encode_dpi, key_usage_label, lighting_mode_label, lighting_packet, lighting_slider_text, // 执行语句
    lighting_ui_state, report_rate_label, snap_dpi, MouseHealth, MouseLighting, MouseOsInfo, // 执行语句
    MouseSnapshot, DEFAULT_COLORS, MOUSE_ACTION_GROUPS, SINGLE_KEYS, // 构造或分支 MouseSnapshot
}; // 结束代码块

/// 采样鼠标。只读，不会修改设备状态。
pub fn sample(cfg: &ArmouryCfg) -> MouseSnapshot { // 定义公开函数 sample
    let sampled = Some(Instant::now()); // 绑定变量 sampled
    if !cfg.mouse.enabled { // 条件判断
        return MouseSnapshot { // 返回结果
            health: Some(MouseHealth::Disabled), // 字段/参数 health
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        }; // 结束代码块
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        MouseSnapshot { // 构造或分支 MouseSnapshot
            health: Some(MouseHealth::Unsupported( // 字段/参数 health
                "鼠标 HID 控制仅在 Windows 上提供".to_string(), // 执行语句
            )), // 执行语句
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        } // 结束代码块
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::sample(sampled) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 下发 DPI 档位与档位颜色（0x11 + 0x10）。
pub fn apply_dpi(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_dpi
    if !cfg.mouse.enabled { // 条件判断
        return Err("鼠标页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("鼠标控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_dpi(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 下发灯效模式（0x0D）。
pub fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_lighting
    if !cfg.mouse.enabled { // 条件判断
        return Err("鼠标页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("鼠标控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_lighting(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 下发回报率与 X/Y 灵敏度（0x01 + 0x0E）。
pub fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_performance
    if !cfg.mouse.enabled { // 条件判断
        return Err("鼠标页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("鼠标控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_performance(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 下发完整 16 项按键矩阵（0x12 + 两个输出报告）。
pub fn apply_matrix(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_matrix
    if !cfg.mouse.enabled { // 条件判断
        return Err("鼠标页已关闭".to_string()); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("鼠标控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_matrix(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 切换设备当前配置（0x02）。
pub fn apply_profile(profile: u8) -> Result<String, String> { // 定义公开函数 apply_profile
    if !(1..=6).contains(&profile) { // 条件判断
        return Err(format!("配置编号 {profile} 超出 1..6")); // 返回结果
    } // 结束代码块
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = profile; // 绑定变量 _
        Err("鼠标控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_profile(profile) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 下发 Windows 指针速度 / 双击速度 / 滚轮行数。
pub fn apply_os(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_os
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = cfg; // 绑定变量 _
        Err("Windows 鼠标系统设置仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_os(cfg) // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 恢复出厂设置：官方驱动「恢复出厂设置」同款，把官方默认配置写回鼠标。
///
/// 官方 UI 的确认按钮执行 `ui_View.resetProfile(profileNo)` 后重新下发每个页面的默认值：
/// 回报率（0x01）、X/Y 灵敏度（0x0E）、DPI 档位与颜色（0x11 + 0x10）、灯效（0x0D）、
/// 按键矩阵（0x12），以及 Windows 指针 / 双击 / 滚轮默认值（与官方
/// `mouseRateMain / doubleRateMain / scrollRateMain.init(true)` 一致）。
pub fn apply_factory_reset() -> Result<String, String> { // 定义公开函数 apply_factory_reset
    let _guard = hid_io_guard(); // 绑定变量 _guard
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        Err("鼠标控制仅在 Windows 上可用".to_string()) // 返回错误结果
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        win::apply_factory_reset() // 字段/参数 win
    } // 结束代码块
} // 结束代码块

/// 供日志 / 测试使用的十六进制串。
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
        HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid, // 构造或分支 HidD_FreePreparsedData
        HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature, HidP_GetCaps, // 构造或分支 HidD_GetPreparsedData
        HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS, // 构造或分支 HIDD_ATTRIBUTES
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
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED}; // 引入模块 windows_sys::Win32::System::IO::

    const IO_TIMEOUT_MS: u32 = 800; // 定义常量 IO_TIMEOUT_MS
    const DRAIN_TIMEOUT_MS: u32 = 20; // 定义常量 DRAIN_TIMEOUT_MS

    struct Device { // 定义结构体 Device
        /// 读句柄：`FILE_FLAG_OVERLAPPED`，用于带超时的 33 字节输入报告。
        read_handle: HANDLE, // 字段/参数 read_handle
        /// 写句柄：普通同步句柄，用于 Feature / 33 字节输出报告。
        /// 以只读方式打开时为 `INVALID_HANDLE_VALUE`。
        write_handle: HANDLE, // 字段/参数 write_handle
        event: HANDLE, // 字段/参数 event
        input_len: u32, // 字段/参数 input_len
        output_len: u32, // 字段/参数 output_len
        feature_len: u32, // 字段/参数 feature_len
        can_write: bool, // 字段/参数 can_write
        version: u16, // 字段/参数 version
        product: String, // 字段/参数 product
    } // 结束代码块

    impl Device { // 实现方法或特征
        fn io_handle(&self) -> HANDLE { // 定义函数 io_handle
            if self.write_handle != INVALID_HANDLE_VALUE { // 条件判断
                self.write_handle // 执行语句
            } else { // 否则分支
                self.read_handle // 执行语句
            } // 结束代码块
        } // 结束代码块

        fn set_feature(&mut self, cmd: u8, payload: &[u8]) -> Result<(), String> { // 定义函数 set_feature
            if !self.can_write { // 条件判断
                return Err( // 返回结果
                    "鼠标控制接口以只读方式打开，无法发送命令。请关闭 EM915-4000dpi 官方驱动。" // 执行语句
                        .to_string(), // 类型/字符串转换
                ); // 执行语句
            } // 结束代码块
            let packet = feature_packet(cmd, payload)?; // 绑定变量 packet
            let ok = unsafe { // 绑定变量 ok
                HidD_SetFeature( // 调用 HidD_SetFeature
                    self.io_handle(), // 调用 io_handle
                    packet.as_ptr() as *const c_void, // 执行语句
                    FEATURE_LEN as u32, // 执行语句
                ) // 结束代码块
            }; // 结束代码块
            if !ok { // 条件判断
                return Err(format!( // 返回结果
                    "鼠标特性报告写入失败（命令 0x{cmd:02X}，错误码 {}）", // 执行语句
                    unsafe { GetLastError() } // 不安全代码块
                )); // 执行语句
            } // 结束代码块
            std::thread::sleep(std::time::Duration::from_millis(15)); // 字段/参数 std
            Ok(()) // 返回成功结果
        } // 结束代码块

        fn get_feature(&mut self) -> Result<[u8; FEATURE_LEN], String> { // 定义函数 get_feature
            let mut buf = [0u8; FEATURE_LEN]; // 声明可变变量 buf
            let ok = unsafe { // 绑定变量 ok
                HidD_GetFeature( // 调用 HidD_GetFeature
                    self.io_handle(), // 调用 io_handle
                    buf.as_mut_ptr() as *mut c_void, // 执行语句
                    FEATURE_LEN as u32, // 执行语句
                ) // 结束代码块
            }; // 结束代码块
            if !ok { // 条件判断
                return Err(format!( // 返回结果
                    "鼠标特性报告读取失败（错误码 {}）", // 执行语句
                    unsafe { GetLastError() } // 不安全代码块
                )); // 执行语句
            } // 结束代码块
            Ok(buf) // 返回成功结果
        } // 结束代码块

        /// 简单只读命令：响应直接放在 Feature 报告里。
        fn simple_get(&mut self, cmd: u8) -> Result<[u8; FEATURE_LEN], String> { // 定义函数 simple_get
            self.set_feature(cmd, &[])?; // 调用 set_feature
            let mut last = [0u8; FEATURE_LEN]; // 声明可变变量 last
            for _ in 0..5 { // 遍历循环
                std::thread::sleep(std::time::Duration::from_millis(10)); // 字段/参数 std
                let resp = self.get_feature()?; // 绑定变量 resp
                last = resp; // 赋值 last
                if resp[0] == 0 && resp[1] == cmd { // 条件判断
                    return Ok(resp); // 返回结果
                } // 结束代码块
            } // 结束代码块
            Err(format!( // 返回错误结果
                "鼠标命令 0x{cmd:02X} 无匹配响应（最后收到 {}）", // 执行语句
                hex_bytes(&last) // 调用 hex_bytes
            )) // 执行语句
        } // 结束代码块

        fn read_report_timeout(&mut self, timeout_ms: u32) -> Result<[u8; REPORT_LEN], String> { // 定义函数 read_report_timeout
            let mut ov = zero_overlapped(); // 声明可变变量 ov
            ov.hEvent = self.event; // 赋值 ov.hEvent
            unsafe { ResetEvent(self.event) }; // 不安全代码块
            let mut buf = [0u8; REPORT_LEN]; // 声明可变变量 buf
            let read: u32; // 绑定变量 read
            let ok = unsafe { // 绑定变量 ok
                ReadFile( // 调用 ReadFile
                    self.read_handle, // 执行语句
                    buf.as_mut_ptr() as *mut u8, // 执行语句
                    REPORT_LEN as u32, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                    &mut ov, // 执行语句
                ) // 结束代码块
            }; // 结束代码块
            if ok == 0 { // 条件判断
                let err = unsafe { GetLastError() }; // 绑定变量 err
                if err != ERROR_IO_PENDING { // 条件判断
                    return Err(format!("鼠标 HID 读取失败（错误码 {err}）")); // 返回结果
                } // 结束代码块
                match unsafe { WaitForSingleObject(self.event, timeout_ms) } { // 模式匹配分支
                    WAIT_OBJECT_0 => {} // 匹配分支处理
                    WAIT_TIMEOUT => { // 匹配分支处理
                        unsafe { CancelIoEx(self.read_handle, &ov) }; // 不安全代码块
                        // 等取消完成后再释放栈上的读缓冲，避免内核仍在使用该地址。
                        unsafe { WaitForSingleObject(self.event, 100) }; // 不安全代码块
                        return Err("鼠标 HID 读取超时".to_string()); // 返回结果
                    } // 结束代码块
                    other => return Err(format!("等待鼠标 HID 读取完成失败（等待码 {other}）")), // 匹配分支处理
                } // 结束代码块
                let mut transferred = 0u32; // 声明可变变量 transferred
                let got = // 绑定变量 got
                    unsafe { GetOverlappedResult(self.read_handle, &ov, &mut transferred, 0) }; // 不安全代码块
                if got == 0 { // 条件判断
                    let err = unsafe { GetLastError() }; // 绑定变量 err
                    return Err(format!("鼠标 HID 读取未完成（错误码 {err}）")); // 返回结果
                } // 结束代码块
                read = transferred; // 赋值 read
            } else { // 否则分支
                let mut transferred = 0u32; // 声明可变变量 transferred
                unsafe { // 不安全代码块
                    GetOverlappedResult(self.read_handle, &ov, &mut transferred, 0); // 调用 GetOverlappedResult
                } // 结束代码块
                read = transferred; // 赋值 read
            } // 结束代码块
            if read < REPORT_LEN as u32 { // 条件判断
                return Err(format!("鼠标 HID 报告长度不足：{read}")); // 返回结果
            } // 结束代码块
            Ok(buf) // 返回成功结果
        } // 结束代码块

        fn read_report(&mut self) -> Result<[u8; REPORT_LEN], String> { // 定义函数 read_report
            self.read_report_timeout(IO_TIMEOUT_MS) // 调用 read_report_timeout
        } // 结束代码块

        fn write_report(&mut self, report: &[u8; REPORT_LEN]) -> Result<(), String> { // 定义函数 write_report
            if !self.can_write { // 条件判断
                return Err("鼠标控制接口以只读方式打开，无法写入".to_string()); // 返回结果
            } // 结束代码块
            // EM915 的 33 字节输出报告无法通过 OVERLAPPED 句柄写入
            // （WriteFile 返回错误 87）；这里改用同步句柄 + NULL OVERLAPPED。
            let mut written = 0u32; // 声明可变变量 written
            let ok = unsafe { // 绑定变量 ok
                WriteFile( // 调用 WriteFile
                    self.write_handle, // 执行语句
                    report.as_ptr() as *const u8, // 执行语句
                    REPORT_LEN as u32, // 执行语句
                    &mut written, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                ) // 结束代码块
            }; // 结束代码块
            if ok == 0 { // 条件判断
                let err = unsafe { GetLastError() }; // 绑定变量 err
                return Err(format!("鼠标 HID 写入失败（错误码 {err}）")); // 返回结果
            } // 结束代码块
            if written < REPORT_LEN as u32 { // 条件判断
                return Err(format!("鼠标 HID 写入长度不足：{written}")); // 返回结果
            } // 结束代码块
            Ok(()) // 返回成功结果
        } // 结束代码块

        fn drain_input(&mut self) { // 定义函数 drain_input
            for _ in 0..16 { // 遍历循环
                if self.read_report_timeout(DRAIN_TIMEOUT_MS).is_err() { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        /// 批量只读命令：先发 Feature，再读取 1~2 个 33 字节输入报告。
        fn bulk_get(&mut self, cmd: u8, payload: &[u8], reports: usize) -> Result<Vec<u8>, String> { // 定义函数 bulk_get
            self.drain_input(); // 调用 drain_input
            self.set_feature(cmd, payload)?; // 调用 set_feature
            let _ = self.get_feature(); // 消费命令 ack；数据走 ReadFile。
            let mut out = Vec::with_capacity(reports * (REPORT_LEN - 1)); // 声明可变变量 out
            for _ in 0..reports { // 遍历循环
                let rep = self.read_report()?; // 绑定变量 rep
                out.extend_from_slice(&rep[1..]); // 执行语句
            } // 结束代码块
            Ok(out) // 返回成功结果
        } // 结束代码块
    } // 结束代码块

    impl Drop for Device { // 实现方法或特征
        fn drop(&mut self) { // 定义函数 drop
            unsafe { // 不安全代码块
                if !self.event.is_null() && self.event != INVALID_HANDLE_VALUE { // 条件判断
                    CloseHandle(self.event); // 调用 CloseHandle
                } // 结束代码块
                if self.read_handle != INVALID_HANDLE_VALUE { // 条件判断
                    CloseHandle(self.read_handle); // 调用 CloseHandle
                } // 结束代码块
                if self.write_handle != INVALID_HANDLE_VALUE { // 条件判断
                    CloseHandle(self.write_handle); // 调用 CloseHandle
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

    pub(super) fn feature_packet(cmd: u8, payload: &[u8]) -> Result<[u8; FEATURE_LEN], String> { // 定义公开函数 feature_packet
        if payload.len() > 6 { // 条件判断
            return Err(format!( // 返回结果
                "鼠标命令 0x{cmd:02X} 载荷过长（{} 字节，最多 6）", // 执行语句
                payload.len() // 执行语句
            )); // 执行语句
        } // 结束代码块
        let mut packet = [0u8; FEATURE_LEN]; // 声明可变变量 packet
        packet[1] = cmd; // 赋值 packet[1]
        packet[2..2 + payload.len()].copy_from_slice(payload); // 执行语句
        let sum = packet[..8].iter().map(|b| *b as u16).sum::<u16>(); // 绑定变量 sum
        packet[8] = 0xFFu16.wrapping_sub(sum & 0xFF) as u8; // 赋值 packet[8]
        Ok(packet) // 返回成功结果
    } // 结束代码块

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
                if probe_path(&path)? { // 条件判断
                    paths.push(path); // 执行语句
                } // 结束代码块
            } // 结束代码块
            SetupDiDestroyDeviceInfoList(info); // 调用 SetupDiDestroyDeviceInfoList
        } // 结束代码块
        Ok(paths) // 返回成功结果
    } // 结束代码块

    fn probe_path(path: &str) -> Result<bool, String> { // 定义函数 probe_path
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
            return Ok(false); // 返回结果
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
                    matched = attrs.VendorID == EM915_VID // 赋值 matched
                        && attrs.ProductID == EM915_PID // 执行语句
                        && caps.UsagePage == TARGET_USAGE_PAGE // 执行语句
                        && caps.Usage == TARGET_USAGE // 执行语句
                        && caps.FeatureReportByteLength >= FEATURE_LEN as u16; // 执行语句
                } // 结束代码块
                HidD_FreePreparsedData(preparsed); // 调用 HidD_FreePreparsedData
            } // 结束代码块
            CloseHandle(handle); // 调用 CloseHandle
        } // 结束代码块
        Ok(matched) // 返回成功结果
    } // 结束代码块

    fn open_device() -> Result<Option<Device>, String> { // 定义函数 open_device
        let paths = find_interfaces()?; // 绑定变量 paths
        if paths.is_empty() { // 条件判断
            return Ok(None); // 返回结果
        } // 结束代码块
        let mut last_err = String::new(); // 声明可变变量 last_err
        for path in paths { // 遍历循环
            match open_path(&path, true) { // 模式匹配分支
                Ok(dev) => return Ok(Some(dev)), // 返回成功结果
                Err(e) => last_err = e, // 返回错误结果
            } // 结束代码块
            if let Ok(dev) = open_path(&path, false) { // 模式匹配条件分支
                return Ok(Some(dev)); // 返回结果
            } // 结束代码块
        } // 结束代码块
        Err(if last_err.is_empty() { // 返回错误结果
            "无法打开鼠标控制接口".to_string() // 执行语句
        } else { // 否则分支
            last_err // 执行语句
        }) // 结束代码块
    } // 结束代码块

    fn open_path(path: &str, write: bool) -> Result<Device, String> { // 定义函数 open_path
        let wide_path = wide(path); // 绑定变量 wide_path
        // 读句柄必须 OVERLAPPED，才能在 ReadFile 上做超时等待。
        let read_handle = unsafe { // 绑定变量 read_handle
            CreateFileW( // 调用 CreateFileW
                wide_path.as_ptr(), // 执行语句
                GENERIC_READ, // 构造或分支 GENERIC_READ
                FILE_SHARE_READ | FILE_SHARE_WRITE, // 执行语句
                std::ptr::null(), // 字段/参数 std
                OPEN_EXISTING, // 构造或分支 OPEN_EXISTING
                FILE_FLAG_OVERLAPPED, // 构造或分支 FILE_FLAG_OVERLAPPED
                std::ptr::null_mut(), // 字段/参数 std
            ) // 结束代码块
        }; // 结束代码块
        if read_handle == INVALID_HANDLE_VALUE { // 条件判断
            let err = unsafe { GetLastError() }; // 绑定变量 err
            return Err(format!( // 返回结果
                "无法打开鼠标控制接口（错误码 {err}）。请关闭 EM915-4000dpi 官方驱动后重试。" // 执行语句
            )); // 执行语句
        } // 结束代码块
        let mut caps = HIDP_CAPS::default(); // 声明可变变量 caps
        let mut attrs = HIDD_ATTRIBUTES { // 声明可变变量 attrs
            Size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32, // 执行语句
            ..Default::default() // 链式调用
        }; // 结束代码块
        let mut preparsed: isize = 0; // 声明可变变量 preparsed
        let mut ok = false; // 声明可变变量 ok
        unsafe { // 不安全代码块
            if HidD_GetAttributes(read_handle, &mut attrs) // 条件判断
                && HidD_GetPreparsedData(read_handle, &mut preparsed) // 执行语句
            { // 开始代码块
                if HidP_GetCaps(preparsed, &mut caps) == HIDP_STATUS_SUCCESS { // 条件判断
                    ok = caps.UsagePage == TARGET_USAGE_PAGE // 赋值 ok
                        && caps.Usage == TARGET_USAGE // 执行语句
                        && caps.FeatureReportByteLength >= FEATURE_LEN as u16 // 执行语句
                        && caps.InputReportByteLength >= REPORT_LEN as u16 // 执行语句
                        && caps.OutputReportByteLength >= REPORT_LEN as u16; // 执行语句
                } // 结束代码块
                HidD_FreePreparsedData(preparsed); // 调用 HidD_FreePreparsedData
            } // 结束代码块
        } // 结束代码块
        if !ok { // 条件判断
            unsafe { CloseHandle(read_handle) }; // 不安全代码块
            return Err("打开的 HID 接口不是 EM915 控制接口".to_string()); // 返回结果
        } // 结束代码块
        // 写句柄使用普通同步句柄：EM915 的 33 字节输出报告在 OVERLAPPED
        // 句柄上会返回 ERROR_INVALID_PARAMETER（87）。
        let write_handle = if write { // 绑定变量 write_handle
            let handle = unsafe { // 绑定变量 handle
                CreateFileW( // 调用 CreateFileW
                    wide_path.as_ptr(), // 执行语句
                    GENERIC_READ | GENERIC_WRITE, // 执行语句
                    FILE_SHARE_READ | FILE_SHARE_WRITE, // 执行语句
                    std::ptr::null(), // 字段/参数 std
                    OPEN_EXISTING, // 构造或分支 OPEN_EXISTING
                    0, // 执行语句
                    std::ptr::null_mut(), // 字段/参数 std
                ) // 结束代码块
            }; // 结束代码块
            if handle == INVALID_HANDLE_VALUE { // 条件判断
                let err = unsafe { GetLastError() }; // 绑定变量 err
                unsafe { CloseHandle(read_handle) }; // 不安全代码块
                return Err(format!( // 返回结果
                    "鼠标控制接口可读但不可写（错误码 {err}）。请关闭 EM915-4000dpi 官方驱动后重试。" // 执行语句
                )); // 执行语句
            } // 结束代码块
            handle // 执行语句
        } else { // 否则分支
            INVALID_HANDLE_VALUE // 执行语句
        }; // 结束代码块
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) }; // 绑定变量 event
        if event.is_null() { // 条件判断
            unsafe { // 不安全代码块
                if write_handle != INVALID_HANDLE_VALUE { // 条件判断
                    CloseHandle(write_handle); // 调用 CloseHandle
                } // 结束代码块
                CloseHandle(read_handle); // 调用 CloseHandle
            } // 结束代码块
            return Err("无法创建鼠标 HID 等待事件".to_string()); // 返回结果
        } // 结束代码块
        let mut name_buf = [0u16; 128]; // 声明可变变量 name_buf
        let product = unsafe { // 绑定变量 product
            if HidD_GetProductString( // 条件判断
                read_handle, // 传入或列举 read_handle
                name_buf.as_mut_ptr() as *mut c_void, // 执行语句
                (name_buf.len() * 2) as u32, // 执行语句
            ) { // 执行语句
                let len = name_buf.iter().position(|&c| c == 0).unwrap_or(0); // 绑定变量 len
                String::from_utf16_lossy(&name_buf[..len]) // 执行语句
            } else { // 否则分支
                String::new() // 执行语句
            } // 结束代码块
        }; // 结束代码块
        Ok(Device { // 返回成功结果
            read_handle, // 传入或列举 read_handle
            write_handle, // 传入或列举 write_handle
            event, // 传入或列举 event
            input_len: caps.InputReportByteLength as u32, // 字段/参数 input_len
            output_len: caps.OutputReportByteLength as u32, // 字段/参数 output_len
            feature_len: caps.FeatureReportByteLength as u32, // 字段/参数 feature_len
            can_write: write, // 字段/参数 can_write
            version: attrs.VersionNumber, // 字段/参数 version
            product, // 传入或列举 product
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn sample(sampled: Option<Instant>) -> MouseSnapshot { // 定义公开函数 sample
        let mut snap = MouseSnapshot { // 声明可变变量 snap
            os: read_os(), // 字段/参数 os
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        }; // 结束代码块
        let mut dev = match open_device() { // 声明可变变量 dev
            Ok(Some(d)) => d, // 返回成功结果
            Ok(None) => { // 返回成功结果
                snap.health = Some(MouseHealth::Missing(format!( // 赋值 snap.health
                    "未找到 EM915 控制接口（VID {:04X} / PID {:04X} / UsagePage FF00）", // 执行语句
                    EM915_VID, EM915_PID // 构造或分支 EM915_VID
                ))); // 执行语句
                return snap; // 返回结果
            } // 结束代码块
            Err(e) => { // 返回错误结果
                snap.health = Some(MouseHealth::Error(e.clone())); // 赋值 snap.health
                snap.error = Some(e); // 赋值 snap.error
                return snap; // 返回结果
            } // 结束代码块
        }; // 结束代码块
        if dev.input_len < REPORT_LEN as u32 // 条件判断
            || dev.output_len < REPORT_LEN as u32 // 执行语句
            || dev.feature_len < FEATURE_LEN as u32 // 执行语句
        { // 开始代码块
            let msg = format!( // 绑定变量 msg
                "HID 报告长度异常：in={} out={} feature={}", // 执行语句
                dev.input_len, dev.output_len, dev.feature_len // 执行语句
            ); // 执行语句
            snap.health = Some(MouseHealth::Error(msg.clone())); // 赋值 snap.health
            snap.error = Some(msg); // 赋值 snap.error
            return snap; // 返回结果
        } // 结束代码块
        snap.name = if dev.product.is_empty() { // 赋值 snap.name
            "USB Gaming Mouse".to_string() // 执行语句
        } else { // 否则分支
            dev.product.clone() // 执行语句
        }; // 结束代码块
        snap.vid = EM915_VID; // 赋值 snap.vid
        snap.pid = EM915_PID; // 赋值 snap.pid
        snap.hid_version = format!("{:04X}", dev.version); // 赋值 snap.hid_version
        let run = (|| -> Result<(), String> { // 绑定变量 run
            let rate = dev.simple_get(CMD_GET_REPORT_RATE)?; // 绑定变量 rate
            snap.report_rate = rate[2]; // 赋值 snap.report_rate
            let profile = dev.simple_get(CMD_GET_PROFILE)?; // 绑定变量 profile
            snap.profile = profile[2]; // 赋值 snap.profile
            let stage = dev.simple_get(CMD_GET_DPI_STAGE)?; // 绑定变量 stage
            snap.current_dpi_stage = stage[2]; // 赋值 snap.current_dpi_stage
            let led = dev.simple_get(CMD_GET_LIGHTING)?; // 绑定变量 led
            snap.lighting = MouseLighting { // 赋值 snap.lighting
                effect: led[2], // 字段/参数 effect
                option1: led[3], // 字段/参数 option1
                option2: led[4], // 字段/参数 option2
            }; // 结束代码块
            let xy = dev.simple_get(CMD_GET_XY)?; // 绑定变量 xy
            snap.xy = (xy[2], xy[3]); // 赋值 snap.xy

            let dpi = dev.bulk_get(CMD_GET_DPI, &[0x01], 1)?; // 绑定变量 dpi
            if dpi.len() < 8 { // 条件判断
                return Err(format!("DPI 返回长度不足：{}", dpi.len())); // 返回结果
            } // 结束代码块
            for i in 0..8 { // 遍历循环
                match decode_dpi(dpi[i]) { // 模式匹配分支
                    Some(v) => { // 构造有值选项
                        snap.dpi[i] = v; // 赋值 snap.dpi[i]
                        snap.dpi_enabled[i] = true; // 赋值 snap.dpi_enabled[i]
                    } // 结束代码块
                    None => { // 匹配分支处理
                        snap.dpi[i] = 0; // 赋值 snap.dpi[i]
                        snap.dpi_enabled[i] = false; // 赋值 snap.dpi_enabled[i]
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块

            let colors = dev.bulk_get(CMD_GET_COLORS, &[0x01], 1)?; // 绑定变量 colors
            if colors.len() < 18 { // 条件判断
                return Err(format!("档位颜色返回长度不足：{}", colors.len())); // 返回结果
            } // 结束代码块
            for i in 0..6 { // 遍历循环
                snap.colors[i] = [colors[i * 3], colors[i * 3 + 1], colors[i * 3 + 2]]; // 赋值 snap.colors[i]
            } // 结束代码块

            snap.matrix = read_matrix(&mut dev)?.to_vec(); // 赋值 snap.matrix
            Ok(()) // 返回成功结果
        })(); // 执行语句
        match run { // 模式匹配分支
            Ok(()) => { // 返回成功结果
                snap.health = Some(MouseHealth::Ready); // 赋值 snap.health
                snap.connected = true; // 赋值 snap.connected
                snap.error = None; // 赋值 snap.error
            } // 结束代码块
            Err(e) => { // 返回错误结果
                snap.health = Some(MouseHealth::Error(e.clone())); // 赋值 snap.health
                snap.error = Some(e); // 赋值 snap.error
                snap.connected = false; // 赋值 snap.connected
            } // 结束代码块
        } // 结束代码块
        snap // 执行语句
    } // 结束代码块

    fn with_device<T>(f: impl FnOnce(&mut Device) -> Result<T, String>) -> Result<T, String> { // 定义函数 with_device
        let mut dev = open_device()?.ok_or_else(|| { // 声明可变变量 dev
            format!( // 格式化字符串
                "未找到 EM915 控制接口（VID {:04X} / PID {:04X}）", // 执行语句
                EM915_VID, EM915_PID // 构造或分支 EM915_VID
            ) // 结束代码块
        })?; // 错误向上传播
        if !dev.can_write { // 条件判断
            return Err( // 返回结果
                "鼠标控制接口被占用：只能读取，无法下发。请关闭 EM915-4000dpi 官方驱动。" // 执行语句
                    .to_string(), // 类型/字符串转换
            ); // 执行语句
        } // 结束代码块
        f(&mut dev) // 调用 f
    } // 结束代码块

    fn dpi_codes(cfg: &ArmouryCfg) -> [u8; 8] { // 定义函数 dpi_codes
        let mut out = [0x80u8; 8]; // 声明可变变量 out
        for i in 0..8 { // 遍历循环
            let value = cfg.mouse.dpi.get(i).copied().unwrap_or(0); // 绑定变量 value
            let enabled = cfg.mouse.dpi_enabled.get(i).copied().unwrap_or(false); // 绑定变量 enabled
            out[i] = encode_dpi(value, enabled && value > 0); // 赋值 out[i]
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    fn color_bytes(cfg: &ArmouryCfg) -> [u8; 18] { // 定义函数 color_bytes
        let mut out = [0u8; 18]; // 声明可变变量 out
        for i in 0..6 { // 遍历循环
            let hex = cfg // 绑定变量 hex
                .mouse // 调用方法 mouse
                .colors // 调用方法 colors
                .get(i) // 调用方法 get
                .map(String::as_str) // 映射转换值
                .unwrap_or("#000000"); // 调用方法 unwrap_or
            let c = wp_domain::util::parse_hex_rgb(hex); // 绑定变量 c
            out[i * 3] = c[0]; // 赋值 out[i * 3]
            out[i * 3 + 1] = c[1]; // 赋值 out[i * 3 + 1]
            out[i * 3 + 2] = c[2]; // 赋值 out[i * 3 + 2]
        } // 结束代码块
        out // 执行语句
    } // 结束代码块

    fn read_matrix(dev: &mut Device) -> Result<[[u8; 4]; 16], String> { // 定义函数 read_matrix
        let raw = dev.bulk_get(CMD_GET_MATRIX, &[0x00], 2)?; // 绑定变量 raw
        if raw.len() < 64 { // 条件判断
            return Err(format!("按键矩阵返回长度不足：{}", raw.len())); // 返回结果
        } // 结束代码块
        let mut out = [[0u8; 4]; 16]; // 声明可变变量 out
        for (i, item) in out.iter_mut().enumerate() { // 遍历循环
            *item = [raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]]; // 赋值 *item
        } // 结束代码块
        Ok(out) // 返回成功结果
    } // 结束代码块

    pub(super) fn apply_dpi(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_dpi
        with_device(|dev| { // 调用 with_device
            let codes = dpi_codes(cfg); // 绑定变量 codes
            dev.set_feature(CMD_SET_DPI, &[0x07, 0x08])?; // 错误向上传播
            let mut report = [0u8; REPORT_LEN]; // 声明可变变量 report
            report[1..9].copy_from_slice(&codes); // 执行语句
            dev.write_report(&report)?; // 错误向上传播
            let colors = color_bytes(cfg); // 绑定变量 colors
            dev.set_feature(CMD_SET_COLORS, &[0x01, 0x18])?; // 错误向上传播
            let mut report = [0u8; REPORT_LEN]; // 声明可变变量 report
            report[1..19].copy_from_slice(&colors); // 执行语句
            dev.write_report(&report)?; // 错误向上传播
            let list = (0..6) // 绑定变量 list
                .map(|i| { // 映射转换值
                    if cfg.mouse.dpi_enabled.get(i).copied().unwrap_or(false) { // 条件判断
                        cfg.mouse.dpi.get(i).copied().unwrap_or(0).to_string() // 执行语句
                    } else { // 否则分支
                        "关".to_string() // 执行语句
                    } // 结束代码块
                }) // 结束代码块
                .collect::<Vec<_>>() // 收集为集合
                .join(" / "); // 调用方法 join
            Ok(format!("鼠标 DPI 已下发：{list}")) // 返回成功结果
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn apply_lighting(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_lighting
        with_device(|dev| { // 调用 with_device
            let effect = cfg.mouse.lighting_mode.clamp(1, 4); // 绑定变量 effect
            let slider = cfg.mouse.lighting_slider.min(4); // 绑定变量 slider
            let (effect, option1, option2) = lighting_packet(effect, slider); // 解构绑定变量
            dev.set_feature(CMD_SET_LIGHTING, &[effect, option1, option2])?; // 错误向上传播
            if effect == 0 { // 条件判断
                Ok("鼠标灯光已关闭（亮度 0%）".to_string()) // 返回成功结果
            } else { // 否则分支
                Ok(format!( // 返回成功结果
                    "鼠标灯效已下发：{} · {}", // 执行语句
                    lighting_mode_label(effect), // 调用 lighting_mode_label
                    lighting_slider_text(effect, slider) // 调用 lighting_slider_text
                )) // 执行语句
            } // 结束代码块
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn apply_performance(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_performance
        with_device(|dev| { // 调用 with_device
            let rate = match cfg.mouse.report_rate { // 绑定变量 rate
                1 | 2 | 4 | 8 => cfg.mouse.report_rate, // 匹配分支处理
                _ => 2, // 匹配分支处理
            }; // 结束代码块
            dev.set_feature(CMD_SET_REPORT_RATE, &[rate])?; // 错误向上传播
            let x = cfg.mouse.xy[0].clamp(20, 200); // 绑定变量 x
            let y = cfg.mouse.xy[1].clamp(20, 200); // 绑定变量 y
            dev.set_feature(CMD_SET_XY, &[x, y])?; // 错误向上传播
            Ok(format!( // 返回成功结果
                "鼠标性能已下发：{} · X/Y {} / {}", // 执行语句
                report_rate_label(rate), // 调用 report_rate_label
                x, // 传入或列举 x
                y // 执行语句
            )) // 执行语句
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn apply_matrix(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_matrix
        with_device(|dev| { // 调用 with_device
            // 先读回设备当前矩阵：只覆盖前 7 个可编辑键，滚轮、宏等其余项保持原样。
            let mut matrix = read_matrix(dev)?; // 声明可变变量 matrix
            for (i, item) in matrix.iter_mut().take(7).enumerate() { // 遍历循环
                if let Some(cfg_item) = cfg.mouse.matrix.get(i) { // 模式匹配条件分支
                    *item = *cfg_item; // 赋值 *item
                } // 结束代码块
            } // 结束代码块
            dev.set_feature(CMD_SET_MATRIX, &[0x01, 0x40, 0x08])?; // 错误向上传播
            let flat: Vec<u8> = matrix // 绑定变量 flat
                .iter() // 调用方法 iter
                .flat_map(|item| item.iter().copied()) // 调用方法 flat_map
                .collect(); // 收集为集合
            let mut first = [0u8; REPORT_LEN]; // 声明可变变量 first
            first[1..33].copy_from_slice(&flat[..32]); // 执行语句
            dev.write_report(&first)?; // 错误向上传播
            let mut second = [0u8; REPORT_LEN]; // 声明可变变量 second
            second[1..33].copy_from_slice(&flat[32..64]); // 执行语句
            dev.write_report(&second)?; // 错误向上传播
            Ok("鼠标按键矩阵已下发（16 项完整写入，前 7 项可在本页编辑）".to_string()) // 返回成功结果
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn apply_profile(profile: u8) -> Result<String, String> { // 定义公开函数 apply_profile
        with_device(|dev| { // 调用 with_device
            dev.set_feature(CMD_SET_PROFILE, &[profile])?; // 错误向上传播
            Ok(format!("已切换到设备配置 {profile}")) // 返回成功结果
        }) // 结束代码块
    } // 结束代码块

    pub(super) fn apply_factory_reset() -> Result<String, String> { // 定义公开函数 apply_factory_reset
        let defaults = wp_domain::config::MouseCfg::default(); // 绑定变量 defaults
        with_device(|dev| { // 调用 with_device
            // 官方默认：500Hz 回报率 + X/Y 100 / 100。
            dev.set_feature(CMD_SET_REPORT_RATE, &[defaults.report_rate])?; // 错误向上传播
            dev.set_feature(CMD_SET_XY, &[defaults.xy[0], defaults.xy[1]])?; // 错误向上传播

            // 8 个 DPI 档位（官方默认前 6 档开启）。
            let dpi = defaults.dpi8(); // 绑定变量 dpi
            let enabled = defaults.dpi_enabled8(); // 绑定变量 enabled
            let mut codes = [0x80u8; 8]; // 声明可变变量 codes
            for i in 0..8 { // 遍历循环
                codes[i] = encode_dpi(dpi[i], enabled[i]); // 赋值 codes[i]
            } // 结束代码块
            dev.set_feature(CMD_SET_DPI, &[0x07, 0x08])?; // 错误向上传播
            let mut report = [0u8; REPORT_LEN]; // 声明可变变量 report
            report[1..9].copy_from_slice(&codes); // 执行语句
            dev.write_report(&report)?; // 错误向上传播

            // 6 个档位默认颜色。
            let mut color_data = [0u8; 18]; // 声明可变变量 color_data
            for i in 0..6 { // 遍历循环
                let hex = defaults // 绑定变量 hex
                    .colors // 调用方法 colors
                    .get(i) // 调用方法 get
                    .map(String::as_str) // 映射转换值
                    .unwrap_or("#000000"); // 调用方法 unwrap_or
                let c = wp_domain::util::parse_hex_rgb(hex); // 绑定变量 c
                color_data[i * 3] = c[0]; // 赋值 color_data[i * 3]
                color_data[i * 3 + 1] = c[1]; // 赋值 color_data[i * 3 + 1]
                color_data[i * 3 + 2] = c[2]; // 赋值 color_data[i * 3 + 2]
            } // 结束代码块
            dev.set_feature(CMD_SET_COLORS, &[0x01, 0x18])?; // 错误向上传播
            let mut report = [0u8; REPORT_LEN]; // 声明可变变量 report
            report[1..19].copy_from_slice(&color_data); // 执行语句
            dev.write_report(&report)?; // 错误向上传播

            // 出厂灯效：呼吸 5 秒——与官方 `pD_standard.bin` 的 `ledEffect=2,4,2`
            // 及本机 EM915 实测出厂读数一致（官方 UI 滑杆第 1 档）。
            let (effect, option1, option2) = lighting_packet(2, 1); // 解构绑定变量
            dev.set_feature(CMD_SET_LIGHTING, &[effect, option1, option2])?; // 错误向上传播

            // 官方默认 16 项按键矩阵。
            let matrix = default_matrix(); // 绑定变量 matrix
            if matrix.len() < 16 { // 条件判断
                return Err("本地默认按键矩阵不完整".to_string()); // 返回结果
            } // 结束代码块
            dev.set_feature(CMD_SET_MATRIX, &[0x01, 0x40, 0x08])?; // 错误向上传播
            let flat: Vec<u8> = matrix // 绑定变量 flat
                .iter() // 调用方法 iter
                .take(16) // 调用方法 take
                .flat_map(|item| item.iter().copied()) // 调用方法 flat_map
                .collect(); // 收集为集合
            let mut first = [0u8; REPORT_LEN]; // 声明可变变量 first
            first[1..33].copy_from_slice(&flat[..32]); // 执行语句
            dev.write_report(&first)?; // 错误向上传播
            let mut second = [0u8; REPORT_LEN]; // 声明可变变量 second
            second[1..33].copy_from_slice(&flat[32..64]); // 执行语句
            dev.write_report(&second)?; // 错误向上传播
            Ok("鼠标默认配置已写入设备".to_string()) // 返回成功结果
        })?; // 错误向上传播

        // 官方重置同样会把 Windows 指针 / 双击 / 滚轮恢复默认（SystemParametersInfo）。
        let os_cfg = wp_domain::config::ArmouryCfg { // 绑定变量 os_cfg
            mouse: defaults.clone(), // 字段/参数 mouse
            ..wp_domain::config::ArmouryCfg::default() // 链式调用
        }; // 结束代码块
        let os_msg = apply_os(&os_cfg)?; // 绑定变量 os_msg
        Ok(format!("鼠标已恢复出厂设置：{os_msg}")) // 返回成功结果
    } // 结束代码块

    pub(super) fn read_os() -> MouseOsInfo { // 定义公开函数 read_os
        use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
            SystemParametersInfoW, SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES, // 构造或分支 SystemParametersInfoW
        }; // 结束代码块
        let mut info = MouseOsInfo::default(); // 声明可变变量 info
        unsafe { // 不安全代码块
            let mut speed: i32 = 0; // 声明可变变量 speed
            if SystemParametersInfoW( // 条件判断
                SPI_GETMOUSESPEED, // 构造或分支 SPI_GETMOUSESPEED
                0, // 执行语句
                &mut speed as *mut i32 as *mut c_void, // 执行语句
                0, // 执行语句
            ) != 0 // 执行语句
            { // 开始代码块
                info.speed = speed.clamp(1, 20) as u8; // 赋值 info.speed
            } // 结束代码块
            let mut dbl: u32 = 0; // 声明可变变量 dbl
            const SPI_GETDOUBLECLICKTIME: u32 = 0x0020; // 定义常量 SPI_GETDOUBLECLICKTIME
            if SystemParametersInfoW( // 条件判断
                SPI_GETDOUBLECLICKTIME, // 构造或分支 SPI_GETDOUBLECLICKTIME
                0, // 执行语句
                &mut dbl as *mut u32 as *mut c_void, // 执行语句
                0, // 执行语句
            ) != 0 // 执行语句
            { // 开始代码块
                info.double_click_ms = dbl.clamp(100, 2000) as u16; // 赋值 info.double_click_ms
            } // 结束代码块
            let mut lines: u32 = 0; // 声明可变变量 lines
            if SystemParametersInfoW( // 条件判断
                SPI_GETWHEELSCROLLLINES, // 构造或分支 SPI_GETWHEELSCROLLLINES
                0, // 执行语句
                &mut lines as *mut u32 as *mut c_void, // 执行语句
                0, // 执行语句
            ) != 0 // 执行语句
            { // 开始代码块
                info.scroll_lines = if lines == u32::MAX { // 赋值 info.scroll_lines
                    0 // 执行语句
                } else { // 否则分支
                    lines.min(u16::MAX as u32) as u16 // 执行语句
                }; // 结束代码块
            } // 结束代码块
        } // 结束代码块
        info // 执行语句
    } // 结束代码块

    pub(super) fn apply_os(cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 apply_os
        use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
            SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDOUBLECLICKTIME, // 构造或分支 SystemParametersInfoW
            SPI_SETMOUSESPEED, SPI_SETWHEELSCROLLLINES, // 构造或分支 SPI_SETMOUSESPEED
        }; // 结束代码块
        let flags = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE; // 绑定变量 flags
        let speed = cfg.mouse.cursor_speed.clamp(1, 20) as u32; // 绑定变量 speed
        let dbl = cfg.mouse.double_click_ms.clamp(200, 900) as u32; // 绑定变量 dbl
        let lines = if cfg.mouse.scroll_lines == 0 { // 绑定变量 lines
            u32::MAX // 字段/参数 u32
        } else { // 否则分支
            cfg.mouse.scroll_lines as u32 // 执行语句
        }; // 结束代码块
        unsafe { // 不安全代码块
            let ok_speed = // 绑定变量 ok_speed
                SystemParametersInfoW(SPI_SETMOUSESPEED, speed, std::ptr::null_mut(), flags); // 调用 SystemParametersInfoW
            let ok_dbl = // 绑定变量 ok_dbl
                SystemParametersInfoW(SPI_SETDOUBLECLICKTIME, dbl, std::ptr::null_mut(), flags); // 调用 SystemParametersInfoW
            let ok_lines = // 绑定变量 ok_lines
                SystemParametersInfoW(SPI_SETWHEELSCROLLLINES, lines, std::ptr::null_mut(), flags); // 调用 SystemParametersInfoW
            if ok_speed == 0 || ok_dbl == 0 || ok_lines == 0 { // 条件判断
                return Err("部分 Windows 鼠标设置写入失败".to_string()); // 返回结果
            } // 结束代码块
        } // 结束代码块
        Ok(format!( // 返回成功结果
            "Windows 鼠标设置已更新：指针速度 {} · 双击 {} ms · 滚轮 {}", // 执行语句
            speed, // 传入或列举 speed
            dbl, // 传入或列举 dbl
            if cfg.mouse.scroll_lines == 0 { // 条件判断
                "一屏".to_string() // 执行语句
            } else { // 否则分支
                format!("{} 行", cfg.mouse.scroll_lines) // 格式化字符串
            } // 结束代码块
        )) // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn dpi_codec_matches_official_defaults() { // 定义函数 dpi_codec_matches_official_defaults
        let values = default_dpi_values(); // 绑定变量 values
        let enabled = default_dpi_enabled(); // 绑定变量 enabled
        let codes: Vec<u8> = (0..8).map(|i| encode_dpi(values[i], enabled[i])).collect(); // 绑定变量 codes
        assert_eq!(codes, vec![0x04, 0x09, 0x13, 0x1D, 0x27, 0x5D, 0x80, 0x80]); // 断言校验结果
        for i in 0..6 { // 遍历循环
            assert_eq!(decode_dpi(codes[i]), Some(values[i])); // 断言校验结果
        } // 结束代码块
        assert_eq!(decode_dpi(0x80), None); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn dpi_codec_handles_high_range() { // 定义函数 dpi_codec_handles_high_range
        assert_eq!(encode_dpi(5200, true), 0x40 | 25); // 断言校验结果
        assert_eq!(decode_dpi(0x40 | 25), Some(5200)); // 断言校验结果
        assert_eq!(encode_dpi(9900, true), 0x40 | 48); // 断言校验结果
        assert_eq!(decode_dpi(0x40 | 48), Some(9800)); // 断言校验结果
        assert_eq!(snap_dpi(5100), 5200); // 断言校验结果
        assert_eq!(snap_dpi(4949), 4900); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn lighting_packet_matches_official_main_qml() { // 定义函数 lighting_packet_matches_official_main_qml
        // 常亮：0% 关闭，其余 25/50/75/100% -> 2/4/6/10。
        assert_eq!(lighting_packet(1, 0), (0, 0, 0)); // 断言校验结果
        assert_eq!(lighting_packet(1, 1), (1, 2, 2)); // 断言校验结果
        assert_eq!(lighting_packet(1, 2), (1, 4, 2)); // 断言校验结果
        assert_eq!(lighting_packet(1, 3), (1, 6, 2)); // 断言校验结果
        assert_eq!(lighting_packet(1, 4), (1, 10, 2)); // 断言校验结果
        // 呼吸：4..8 秒 -> 5..1。
        assert_eq!(lighting_packet(2, 0), (2, 5, 2)); // 断言校验结果
        assert_eq!(lighting_packet(2, 4), (2, 1, 2)); // 断言校验结果
        // 霓虹 / 指动：3..15 秒 -> 6..30。
        assert_eq!(lighting_packet(3, 0), (3, 6, 2)); // 断言校验结果
        assert_eq!(lighting_packet(3, 4), (3, 30, 2)); // 断言校验结果
        assert_eq!(lighting_packet(4, 2), (4, 18, 2)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn lighting_ui_state_decodes_official_values() { // 定义函数 lighting_ui_state_decodes_official_values
        assert_eq!(lighting_ui_state(0, 0), (1, 0)); // 断言校验结果
        assert_eq!(lighting_ui_state(1, 0xFF), (1, 0)); // 断言校验结果
        assert_eq!(lighting_ui_state(1, 2), (1, 1)); // 断言校验结果
        assert_eq!(lighting_ui_state(1, 10), (1, 4)); // 断言校验结果
        assert_eq!(lighting_ui_state(2, 5), (2, 0)); // 断言校验结果
        assert_eq!(lighting_ui_state(2, 1), (2, 4)); // 断言校验结果
        assert_eq!(lighting_ui_state(3, 30), (3, 4)); // 断言校验结果
        assert_eq!(lighting_ui_state(4, 6), (4, 0)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn binding_labels_cover_default_matrix() { // 定义函数 binding_labels_cover_default_matrix
        let matrix = default_matrix(); // 绑定变量 matrix
        assert_eq!(binding_label(&matrix[0]), "鼠标左键"); // 断言校验结果
        assert_eq!(binding_label(&matrix[3]), "前进"); // 断言校验结果
        assert_eq!(binding_label(&matrix[4]), "后退"); // 断言校验结果
        assert_eq!(binding_label(&matrix[5]), "DPI +"); // 断言校验结果
        assert_eq!(binding_label(&matrix[14]), "滚轮上"); // 断言校验结果
        assert_eq!(binding_label(&[0, 0, 0x04, 0]), "键盘 A"); // 断言校验结果
        assert_eq!(binding_label(&[0, 0, 0, 0]), "按键关闭"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn binding_labels_cover_official_key_menu() { // 定义函数 binding_labels_cover_official_key_menu
        assert_eq!(binding_label(&[0x0A, 0xF0, 0x20, 0x03]), "火力键"); // 断言校验结果
        assert_eq!(binding_label(&[0x03, 0x00, 0xCD, 0x00]), "播放 / 暂停"); // 断言校验结果
        assert_eq!(binding_label(&[0x03, 0x00, 0xE9, 0x00]), "音量 +"); // 断言校验结果
        assert_eq!(binding_label(&[0x00, 0x00, 0xE0, 0x06]), "Ctrl+C"); // 断言校验结果
        assert_eq!(binding_label(&[0x00, 0x00, 0xE3, 0x07]), "Win+D"); // 断言校验结果
        assert_eq!( // 断言校验结果
            binding_label(&[0x00, 0x04, 0x2C, 0x1B]), // 调用 binding_label
            "最大化（Alt+Space, X）" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn feature_packet_checksum() { // 定义函数 feature_packet_checksum
        let p = win::feature_packet(CMD_SET_LIGHTING, &[2, 1, 2]).expect("packet"); // 绑定变量 p
        assert_eq!(p, [0x00, 0x0D, 0x02, 0x01, 0x02, 0, 0, 0, 0xED]); // 断言校验结果
        let p = win::feature_packet(CMD_GET_DPI, &[0x01]).expect("packet"); // 绑定变量 p
        assert_eq!(p, [0x00, 0x91, 0x01, 0, 0, 0, 0, 0, 0x6D]); // 断言校验结果
    } // 结束代码块

    /// 只读硬件冒烟测试：需要本机接着 EM915，且官方驱动已关闭。
    /// `cargo test --lib em915_probe_smoke -- --ignored --nocapture`（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn em915_probe_smoke() { // 定义函数 em915_probe_smoke
        let snap = sample(&ArmouryCfg::default()); // 绑定变量 snap
        eprintln!( // 输出控制台信息
            "health={:?} name={:?} hid={} rate={} dpi={:?} xy={:?} led={:?}", // 执行语句
            snap.health, // 执行语句
            snap.name, // 执行语句
            snap.hid_version, // 执行语句
            snap.report_rate, // 执行语句
            &snap.dpi[..6], // 执行语句
            snap.xy, // 执行语句
            snap.lighting // 执行语句
        ); // 执行语句
        assert!(snap.health_ok(), "mouse probe failed: {:?}", snap.health); // 断言校验结果
    } // 结束代码块

    /// 写入冒烟：把回报率切到官方的 500Hz，并把当前按键矩阵原样写回。
    /// 需要真实 EM915 且官方驱动已关闭；默认 ignored，避免 CI / 无设备环境误跑。
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn em915_write_roundtrip_smoke() { // 定义函数 em915_write_roundtrip_smoke
        let before = sample(&ArmouryCfg::default()); // 绑定变量 before
        assert!( // 断言校验结果
            before.health_ok(), // 执行语句
            "mouse probe failed: {:?}", // 执行语句
            before.health // 执行语句
        ); // 执行语句
        assert!( // 断言校验结果
            before.matrix.iter().all(|item| item[0] != 0x09), // 执行语句
            "设备当前含宏项，跳过矩阵写回测试" // 执行语句
        ); // 执行语句

        let mut cfg = ArmouryCfg::default(); // 声明可变变量 cfg
        cfg.mouse.report_rate = 2; // 赋值 cfg.mouse.report_rate
        apply_performance(&cfg).expect("write report rate"); // 调用 apply_performance
        let after_rate = sample(&ArmouryCfg::default()); // 绑定变量 after_rate
        assert_eq!(after_rate.report_rate, 2, "report rate not persisted"); // 断言校验结果

        cfg.mouse.dpi = before.dpi.to_vec(); // 赋值 cfg.mouse.dpi
        cfg.mouse.dpi_enabled = before.dpi_enabled.to_vec(); // 赋值 cfg.mouse.dpi_enabled
        cfg.mouse.colors = before // 赋值 cfg.mouse.colors
            .colors // 调用方法 colors
            .iter() // 调用方法 iter
            .map(|rgb| format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])) // 映射转换值
            .collect(); // 收集为集合
        apply_dpi(&cfg).expect("write dpi"); // 调用 apply_dpi
        let after_dpi = sample(&ArmouryCfg::default()); // 绑定变量 after_dpi
        assert_eq!(after_dpi.dpi, before.dpi, "dpi roundtrip mismatch"); // 断言校验结果
        assert_eq!(after_dpi.colors, before.colors, "colors roundtrip mismatch"); // 断言校验结果

        cfg.mouse.matrix = before.matrix.clone(); // 赋值 cfg.mouse.matrix
        apply_matrix(&cfg).expect("write matrix"); // 调用 apply_matrix
        let after_matrix = sample(&ArmouryCfg::default()); // 绑定变量 after_matrix
        assert_eq!( // 断言校验结果
            after_matrix.matrix, before.matrix, // 执行语句
            "matrix roundtrip mismatch" // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块
