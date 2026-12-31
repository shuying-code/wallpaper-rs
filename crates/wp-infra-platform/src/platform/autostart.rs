//! Launch-at-login (autostart) integration.（中文说明）
//!
//! `Config::autostart` is the source of truth. At startup the app reconciles（中文说明：配置）
//! that setting with the actual OS registration, which repairs stale entries（中文说明）
//! left by an older executable path and removes entries after the user turns（中文说明：移除、移动）
//! the option off.（中文说明）

#[cfg(not(target_os = "android"))] // 条件编译属性
use std::path::PathBuf; // 引入模块 std::path::PathBuf

const AUTOSTART_ARG: &str = "--autostart"; // 定义常量 AUTOSTART_ARG

/// Whether this platform has an autostart implementation.（中文说明：启动）
pub fn supported() -> bool { // 定义公开函数 supported
    #[cfg(any( // 条件编译属性
        windows, // 传入或列举 windows
        target_os = "macos", // 赋值 target_os
        target_os = "android", // 赋值 target_os
        all(unix, not(target_os = "macos"), not(target_os = "android")) // 赋值 all(unix, not(target_os
    ))] // 执行语句
    { // 开始代码块
        true // 布尔常量值
    } // 结束代码块
    #[cfg(not(any( // 条件编译属性
        windows, // 传入或列举 windows
        target_os = "macos", // 赋值 target_os
        target_os = "android", // 赋值 target_os
        all(unix, not(target_os = "macos"), not(target_os = "android")) // 赋值 all(unix, not(target_os
    )))] // 执行语句
    { // 开始代码块
        false // 布尔常量值
    } // 结束代码块
} // 结束代码块

/// True when this process was launched by the autostart entry.（中文说明：启动）
pub fn started_from_autostart() -> bool { // 定义公开函数 started_from_autostart
    std::env::args().any(|arg| arg == AUTOSTART_ARG) // 字段/参数 std
        || std::env::var_os("WALLPAPER_RS_AUTOSTART").is_some_and(|value| !value.is_empty()) // 执行语句
} // 结束代码块

/// Apply the requested state and verify the result.（中文说明：验证、应用）
pub fn set_enabled(enable: bool) -> Result<(), String> { // 定义公开函数 set_enabled
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        return windows_set(enable); // 返回结果
    } // 结束代码块
    #[cfg(target_os = "macos")] // 条件编译属性
    { // 开始代码块
        return macos_set(enable); // 返回结果
    } // 结束代码块
    #[cfg(target_os = "android")] // 条件编译属性
    { // 开始代码块
        return android_set(enable); // 返回结果
    } // 结束代码块
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
    { // 开始代码块
        return linux_set(enable); // 返回结果
    } // 结束代码块
    #[allow(unreachable_code)] // 忽略指定编译警告
    Err("当前平台不支持开机自启".to_string()) // 返回错误结果
} // 结束代码块

/// Re-apply the persisted setting. This intentionally rewrites enabled（中文说明：写入、应用）
/// entries so an executable that was moved or renamed is repaired at launch.（中文说明：表）
pub fn reconcile(enable: bool) -> Result<(), String> { // 定义公开函数 reconcile
    set_enabled(enable) // 调用 set_enabled
} // 结束代码块

/// Return whether the OS currently has an entry for this app.（中文说明：返回）
#[allow(dead_code)] // 忽略指定编译警告
pub fn is_enabled() -> bool { // 定义公开函数 is_enabled
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        return windows_is_enabled(); // 返回结果
    } // 结束代码块
    #[cfg(target_os = "macos")] // 条件编译属性
    { // 开始代码块
        return macos_plist_path().is_file(); // 返回结果
    } // 结束代码块
    #[cfg(target_os = "android")] // 条件编译属性
    { // 开始代码块
        return wp_domain::android_bridge::is_autostart_enabled().unwrap_or(false); // 返回结果
    } // 结束代码块
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
    { // 开始代码块
        return linux_desktop_path().is_file(); // 返回结果
    } // 结束代码块
    #[allow(unreachable_code)] // 忽略指定编译警告
    false // 布尔常量值
} // 结束代码块

#[cfg(any( // 条件编译属性
    windows, // 传入或列举 windows
    target_os = "macos", // 赋值 target_os
    all(unix, not(target_os = "macos"), not(target_os = "android")) // 赋值 all(unix, not(target_os
))] // 执行语句
fn current_exe() -> Result<PathBuf, String> { // 定义函数 current_exe
    std::env::current_exe().map_err(|error| format!("无法获取可执行文件路径：{error}")) // 字段/参数 std
} // 结束代码块

// ---- Windows -------------------------------------------------------------（中文说明：窗口）

#[cfg(windows)] // 条件编译属性
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run"; // 定义常量 RUN_KEY
#[cfg(windows)] // 条件编译属性
const STARTUP_APPROVED_KEY: &str = // 定义常量 STARTUP_APPROVED_KEY
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; // 执行语句
#[cfg(windows)] // 条件编译属性
const RUN_VALUE: &str = "wallpaper-rs"; // 定义常量 RUN_VALUE

#[cfg(windows)] // 条件编译属性
fn windows_command() -> Result<String, String> { // 定义函数 windows_command
    let exe = current_exe()?; // 绑定变量 exe
    Ok(format!("\"{}\" {AUTOSTART_ARG}", exe.display())) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn windows_run_key(write: bool) -> Result<winreg::RegKey, String> { // 定义函数 windows_run_key
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ}; // 引入模块 winreg::enums::
    use winreg::RegKey; // 引入模块 winreg::RegKey

    let hkcu = RegKey::predef(HKEY_CURRENT_USER); // 绑定变量 hkcu
    if write { // 条件判断
        hkcu.create_subkey(RUN_KEY) // 执行语句
            .map(|(key, _)| key) // 映射转换值
            .map_err(|error| format!("创建 Windows 自启注册表失败：{error}")) // 错误处理与转换
    } else { // 否则分支
        hkcu.open_subkey_with_flags(RUN_KEY, KEY_READ) // 执行语句
            .map_err(|error| format!("打开 Windows 自启注册表失败：{error}")) // 错误处理与转换
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn startup_approved_disabled(bytes: &[u8]) -> bool { // 定义函数 startup_approved_disabled
    // Explorer uses 02/06 for enabled and 03/07 for disabled.（中文说明：启用、禁用）
    bytes.first().is_some_and(|byte| byte & 1 == 1) // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn windows_startup_approved_disabled() -> bool { // 定义函数 windows_startup_approved_disabled
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ}; // 引入模块 winreg::enums::
    use winreg::RegKey; // 引入模块 winreg::RegKey

    let hkcu = RegKey::predef(HKEY_CURRENT_USER); // 绑定变量 hkcu
    let Ok(key) = hkcu.open_subkey_with_flags(STARTUP_APPROVED_KEY, KEY_READ) else { // 绑定变量 Ok
        return false; // 返回结果
    }; // 结束代码块
    key.get_raw_value(RUN_VALUE) // 执行语句
        .map(|value| startup_approved_disabled(&value.bytes)) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn windows_clear_startup_approval() -> Result<(), String> { // 定义函数 windows_clear_startup_approval
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE}; // 引入模块 winreg::enums::
    use winreg::RegKey; // 引入模块 winreg::RegKey

    let hkcu = RegKey::predef(HKEY_CURRENT_USER); // 绑定变量 hkcu
    let key = match hkcu.open_subkey_with_flags(STARTUP_APPROVED_KEY, KEY_READ | KEY_WRITE) { // 绑定变量 key
        Ok(key) => key, // 返回成功结果
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()), // 返回错误结果
        Err(error) => return Err(format!("打开 Windows 启动审批注册表失败：{error}")), // 返回错误结果
    }; // 结束代码块
    match key.delete_value(RUN_VALUE) { // 模式匹配分支
        Ok(()) => Ok(()), // 返回成功结果
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()), // 返回错误结果
        Err(error) => Err(format!("清理 Windows 启动审批记录失败：{error}")), // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn windows_is_enabled() -> bool { // 定义函数 windows_is_enabled
    let Ok(expected) = windows_command() else { // 绑定变量 Ok
        return false; // 返回结果
    }; // 结束代码块
    let Ok(key) = windows_run_key(false) else { // 绑定变量 Ok
        return false; // 返回结果
    }; // 结束代码块
    key.get_value::<String, _>(RUN_VALUE) // 执行语句
        .map(|actual| actual.trim() == expected.trim() && !windows_startup_approved_disabled()) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn windows_set(enable: bool) -> Result<(), String> { // 定义函数 windows_set
    let key = windows_run_key(true)?; // 绑定变量 key
    if !enable { // 条件判断
        if let Err(error) = key.delete_value(RUN_VALUE) { // 模式匹配条件分支
            if error.kind() != std::io::ErrorKind::NotFound { // 条件判断
                return Err(format!("删除 Windows 自启项失败：{error}")); // 返回结果
            } // 结束代码块
        } // 结束代码块
        windows_clear_startup_approval()?; // 调用 windows_clear_startup_approval
        if windows_is_enabled() { // 条件判断
            return Err("关闭 Windows 自启后回读仍存在，请检查注册表权限".to_string()); // 返回结果
        } // 结束代码块
        return Ok(()); // 返回结果
    } // 结束代码块

    let expected = windows_command()?; // 绑定变量 expected
    key.set_value(RUN_VALUE, &expected) // 执行语句
        .map_err(|error| format!("写入 Windows 自启项失败：{error}"))?; // 错误处理与转换
    if let Err(error) = windows_clear_startup_approval() { // 模式匹配条件分支
        let _ = key.delete_value(RUN_VALUE); // 绑定变量 _
        return Err(error); // 返回结果
    } // 结束代码块
    let actual = key // 绑定变量 actual
        .get_value::<String, _>(RUN_VALUE) // 调用方法 get_value
        .map_err(|error| format!("回读 Windows 自启项失败：{error}"))?; // 错误处理与转换
    if actual.trim() != expected.trim() { // 条件判断
        return Err(format!( // 返回结果
            "Windows 自启项回读不一致：期望 {expected}，实际 {actual}" // 执行语句
        )); // 执行语句
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

// ---- macOS ---------------------------------------------------------------（中文说明）

#[cfg(target_os = "macos")] // 条件编译属性
fn macos_plist_path() -> PathBuf { // 定义函数 macos_plist_path
    let home = std::env::var_os("HOME") // 绑定变量 home
        .map(PathBuf::from) // 映射转换值
        .unwrap_or_else(|| PathBuf::from(".")); // 调用方法 unwrap_or_else
    home.join("Library") // 执行语句
        .join("LaunchAgents") // 调用方法 join
        .join("com.shuying-code.wallpaper-rs.plist") // 调用方法 join
} // 结束代码块

#[cfg(target_os = "macos")] // 条件编译属性
fn xml_escape(value: &str) -> String { // 定义函数 xml_escape
    value // 执行语句
        .replace('&', "&amp;") // 调用方法 replace
        .replace('<', "&lt;") // 调用方法 replace
        .replace('>', "&gt;") // 调用方法 replace
        .replace('"', "&quot;") // 调用方法 replace
        .replace('\'', "&apos;") // 调用方法 replace
} // 结束代码块

#[cfg(target_os = "macos")] // 条件编译属性
fn macos_set(enable: bool) -> Result<(), String> { // 定义函数 macos_set
    let path = macos_plist_path(); // 绑定变量 path
    if !enable { // 条件判断
        if path.exists() { // 条件判断
            std::fs::remove_file(&path) // 字段/参数 std
                .map_err(|error| format!("删除 macOS 自启项失败：{error}"))?; // 错误处理与转换
        } // 结束代码块
        return Ok(()); // 返回结果
    } // 结束代码块

    let exe = xml_escape(&current_exe()?.to_string_lossy()); // 绑定变量 exe
    let plist = format!( // 绑定变量 plist
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.shuying-code.wallpaper-rs</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe}</string>
    <string>{AUTOSTART_ARG}</string>
  </array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"# // 执行语句
    ); // 执行语句
    if let Some(dir) = path.parent() { // 模式匹配条件分支
        std::fs::create_dir_all(dir) // 字段/参数 std
            .map_err(|error| format!("创建 macOS LaunchAgents 目录失败：{error}"))?; // 错误处理与转换
    } // 结束代码块
    std::fs::write(&path, plist).map_err(|error| format!("写入 macOS 自启项失败：{error}"))?; // 字段/参数 std
    let written = std::fs::read_to_string(&path) // 绑定变量 written
        .map_err(|error| format!("回读 macOS 自启项失败：{error}"))?; // 错误处理与转换
    if !written.contains(AUTOSTART_ARG) { // 条件判断
        return Err("macOS 自启项缺少 --autostart 标记".to_string()); // 返回结果
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

// ---- Linux ---------------------------------------------------------------（中文说明）

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
fn linux_desktop_path() -> PathBuf { // 定义函数 linux_desktop_path
    let config = std::env::var_os("XDG_CONFIG_HOME") // 绑定变量 config
        .map(PathBuf::from) // 映射转换值
        .unwrap_or_else(|| { // 调用方法 unwrap_or_else
            std::env::var_os("HOME") // 字段/参数 std
                .map(PathBuf::from) // 映射转换值
                .unwrap_or_else(|| PathBuf::from(".")) // 调用方法 unwrap_or_else
                .join(".config") // 调用方法 join
        }); // 结束代码块
    config.join("autostart").join("wallpaper-rs.desktop") // 执行语句
} // 结束代码块

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
fn desktop_exec_quote(path: &std::path::Path) -> String { // 定义函数 desktop_exec_quote
    path.to_string_lossy() // 执行语句
        .replace('\\', "\\\\") // 调用方法 replace
        .replace('"', "\\\"") // 调用方法 replace
        .replace('$', "\\$") // 调用方法 replace
        .replace('`', "\\`") // 调用方法 replace
} // 结束代码块

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 条件编译属性
fn linux_set(enable: bool) -> Result<(), String> { // 定义函数 linux_set
    let path = linux_desktop_path(); // 绑定变量 path
    if !enable { // 条件判断
        if path.exists() { // 条件判断
            std::fs::remove_file(&path) // 字段/参数 std
                .map_err(|error| format!("删除 Linux 自启项失败：{error}"))?; // 错误处理与转换
        } // 结束代码块
        return Ok(()); // 返回结果
    } // 结束代码块

    let exe = desktop_exec_quote(&current_exe()?); // 绑定变量 exe
    let entry = format!( // 绑定变量 entry
        "[Desktop Entry]\nType=Application\nName=Wallpaper Studio\nExec=\"{exe}\" {AUTOSTART_ARG}\nX-GNOME-Autostart-enabled=true\n" // 执行语句
    ); // 执行语句
    if let Some(dir) = path.parent() { // 模式匹配条件分支
        std::fs::create_dir_all(dir) // 字段/参数 std
            .map_err(|error| format!("创建 Linux autostart 目录失败：{error}"))?; // 错误处理与转换
    } // 结束代码块
    std::fs::write(&path, entry).map_err(|error| format!("写入 Linux 自启项失败：{error}"))?; // 字段/参数 std
    let written = std::fs::read_to_string(&path) // 绑定变量 written
        .map_err(|error| format!("回读 Linux 自启项失败：{error}"))?; // 错误处理与转换
    if !written.contains(AUTOSTART_ARG) { // 条件判断
        return Err("Linux 自启项缺少 --autostart 标记".to_string()); // 返回结果
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

// ---- Android -------------------------------------------------------------（中文说明）

#[cfg(target_os = "android")] // 条件编译属性
fn android_set(enable: bool) -> Result<(), String> { // 定义函数 android_set
    wp_domain::android_bridge::set_autostart(enable)?; // 字段/参数 wp_domain
    let actual = wp_domain::android_bridge::is_autostart_enabled()?; // 绑定变量 actual
    if actual != enable { // 条件判断
        return Err(format!( // 返回结果
            "Android 自启设置回读不一致：期望 {enable}，实际 {actual}" // 执行语句
        )); // 执行语句
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(all(test, windows))] // 条件编译属性
mod tests { // 声明子模块 tests
    use super::{ // 引入模块 super::
        set_enabled, startup_approved_disabled, windows_command, windows_is_enabled, // 执行语句
        windows_startup_approved_disabled, RUN_KEY, RUN_VALUE, STARTUP_APPROVED_KEY, // 执行语句
    }; // 结束代码块
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ}; // 引入模块 winreg::enums::
    use winreg::{RegKey, RegValue}; // 引入模块 winreg::

    fn read_value(path: &str) -> Option<RegValue> { // 定义函数 read_value
        RegKey::predef(HKEY_CURRENT_USER) // 执行语句
            .open_subkey_with_flags(path, KEY_READ) // 调用方法 open_subkey_with_flags
            .ok()? // 调用方法 ok
            .get_raw_value(RUN_VALUE) // 调用方法 get_raw_value
            .ok() // 调用方法 ok
    } // 结束代码块

    fn restore_value(path: &str, value: Option<RegValue>) { // 定义函数 restore_value
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER) // 解构绑定变量
            .create_subkey(path) // 调用方法 create_subkey
            .expect("open registry key for restore"); // 提取结果值
        match value { // 模式匹配分支
            Some(value) => key // 构造有值选项
                .set_raw_value(RUN_VALUE, &value) // 调用方法 set_raw_value
                .expect("restore registry value"), // 提取结果值
            None => match key.delete_value(RUN_VALUE) { // 匹配分支处理
                Ok(()) => {} // 返回成功结果
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {} // 返回错误结果
                Err(error) => panic!("remove test registry value: {error}"), // 返回错误结果
            }, // 结束代码块
        } // 结束代码块
    } // 结束代码块

    struct Restore { // 定义结构体 Restore
        run: Option<RegValue>, // 字段/参数 run
        approved: Option<RegValue>, // 字段/参数 approved
    } // 结束代码块

    impl Drop for Restore { // 实现方法或特征
        fn drop(&mut self) { // 定义函数 drop
            restore_value(STARTUP_APPROVED_KEY, self.approved.take()); // 调用 restore_value
            restore_value(RUN_KEY, self.run.take()); // 调用 restore_value
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_windows_startup_approval_state() { // 定义函数 parses_windows_startup_approval_state
        assert!(!startup_approved_disabled(&[])); // 断言校验结果
        assert!(!startup_approved_disabled(&[0x02, 0, 0, 0])); // 断言校验结果
        assert!(!startup_approved_disabled(&[0x06, 0, 0, 0])); // 断言校验结果
        assert!(startup_approved_disabled(&[0x03, 0, 0, 0])); // 断言校验结果
        assert!(startup_approved_disabled(&[0x07, 0, 0, 0])); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "writes and restores the current user's autostart registry values"] // 默认忽略此测试
    fn windows_autostart_round_trip() { // 定义函数 windows_autostart_round_trip
        let _restore = Restore { // 绑定变量 _restore
            run: read_value(RUN_KEY), // 字段/参数 run
            approved: read_value(STARTUP_APPROVED_KEY), // 字段/参数 approved
        }; // 结束代码块

        set_enabled(true).expect("enable autostart"); // 调用 set_enabled
        assert!(windows_is_enabled()); // 断言校验结果
        let key = RegKey::predef(HKEY_CURRENT_USER) // 绑定变量 key
            .open_subkey_with_flags(RUN_KEY, KEY_READ) // 调用方法 open_subkey_with_flags
            .expect("open Run key"); // 提取结果值
        assert_eq!( // 断言校验结果
            key.get_value::<String, _>(RUN_VALUE) // 执行语句
                .expect("read Run value"), // 提取结果值
            windows_command().expect("current command") // 调用 windows_command
        ); // 执行语句
        assert!(!windows_startup_approved_disabled()); // 断言校验结果

        set_enabled(false).expect("disable autostart"); // 调用 set_enabled
        assert!(!windows_is_enabled()); // 断言校验结果
        assert!(key.get_value::<String, _>(RUN_VALUE).is_err()); // 断言校验结果
        assert!(read_value(STARTUP_APPROVED_KEY).is_none()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
