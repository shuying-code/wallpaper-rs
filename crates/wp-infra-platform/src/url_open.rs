//! 安全地打开外部链接。
//!
//! Windows 旧实现通过 `cmd /C start` 启动浏览器，链接里的 `&`、`|`、`^` 等
//! 字符会被 cmd 再次解析；在线壁纸 / 问题正文里的 URL 一旦被污染，就可能变成
//! 本机命令执行。这里统一先用 `url` 校验协议和主机，再直接用系统 Shell API
//! 打开，不经过任何 shell。

use url::{Host, Url}; // 引入模块 url::

const MAX_URL_LEN: usize = 8192; // 定义常量 MAX_URL_LEN

/// 校验并返回可安全交给系统处理的 URL。
fn checked(raw: &str) -> Option<Url> { // 定义函数 checked
    let raw = raw.trim(); // 绑定变量 raw
    if raw.is_empty() || raw.len() > MAX_URL_LEN || raw.chars().any(char::is_control) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let url = Url::parse(raw).ok()?; // 绑定变量 url
    if !url.username().is_empty() || url.password().is_some() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    match url.scheme() { // 模式匹配分支
        // 网页链接必须有主机名；不允许 `https:///` 这类空主机。
        "http" | "https" => { // 匹配分支处理
            // `url` 会把 `https:///missing-host` 也解析成 host=missing-host，
            // 规范地址必须是 `scheme://` 权威形式，显式拒绝这类写法。
            let rest = raw.get(url.scheme().len()..)?; // 绑定变量 rest
            if !rest.starts_with("://") || rest.starts_with(":///") { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            let host = url.host()?; // 绑定变量 host
            if host_is_local(&host) { // 条件判断
                return None; // 返回结果
            } // 结束代码块
        } // 结束代码块
        // 仅用于打开 Windows 设置页，例如 `ms-settings:signinoptions`。
        "ms-settings" => {} // 匹配分支处理
        _ => return None, // 匹配分支处理
    } // 结束代码块
    Some(url) // 构造有值选项
} // 结束代码块

fn host_is_local(host: &Host<&str>) -> bool { // 定义函数 host_is_local
    match host { // 模式匹配分支
        Host::Domain(name) => { // 匹配分支处理
            let name = name.trim_end_matches('.').to_ascii_lowercase(); // 绑定变量 name
            name == "localhost" || name.ends_with(".localhost") // 执行语句
        } // 结束代码块
        Host::Ipv4(ip) => { // 匹配分支处理
            ip.is_private() // 执行语句
                || ip.is_loopback() // 执行语句
                || ip.is_link_local() // 执行语句
                || ip.is_unspecified() // 执行语句
                || ip.is_broadcast() // 执行语句
        } // 结束代码块
        Host::Ipv6(ip) => { // 匹配分支处理
            ip.is_loopback() // 执行语句
                || ip.is_unspecified() // 执行语句
                || ip.is_unique_local() // 执行语句
                || ip.is_unicast_link_local() // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 用系统默认处理程序打开链接。返回是否成功提交给系统。
pub fn open(raw: &str) -> bool { // 定义公开函数 open
    let Some(url) = checked(raw) else { // 绑定变量 Some
        return false; // 返回结果
    }; // 结束代码块
    open_checked(url.as_str()) // 调用 open_checked
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn open_checked(url: &str) -> bool { // 定义函数 open_checked
    use std::iter::once; // 引入模块 std::iter::once
    use windows_sys::Win32::UI::Shell::ShellExecuteW; // 引入模块 windows_sys::Win32::UI::Shell::ShellE...
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL; // 引入模块 windows_sys::Win32::UI::WindowsAndMes...

    fn wide(value: &str) -> Vec<u16> { // 定义函数 wide
        value.encode_utf16().chain(once(0)).collect() // 执行语句
    } // 结束代码块

    let operation = wide("open"); // 绑定变量 operation
    let target = wide(url); // 绑定变量 target
    // ShellExecuteW 直接调用 shell32，不拼接命令行，也不会把 `&` / `|` 当成
    // 控制字符。返回值 <= 32 表示失败（与 ShellExecute 文档一致）。
    let result = unsafe { // 绑定变量 result
        ShellExecuteW( // 调用 ShellExecuteW
            std::ptr::null_mut(), // 字段/参数 std
            operation.as_ptr(), // 执行语句
            target.as_ptr(), // 执行语句
            std::ptr::null(), // 字段/参数 std
            std::ptr::null(), // 字段/参数 std
            SW_SHOWNORMAL, // 构造或分支 SW_SHOWNORMAL
        ) // 结束代码块
    }; // 结束代码块
    !result.is_null() && result as isize > 32 // 执行语句
} // 结束代码块

#[cfg(target_os = "macos")] // 条件编译属性
fn open_checked(url: &str) -> bool { // 定义函数 open_checked
    std::process::Command::new("open") // 字段/参数 std
        .arg(url) // 调用方法 arg
        .status() // 调用方法 status
        .is_ok_and(|status| status.success()) // 调用方法 is_ok_and
} // 结束代码块

#[cfg(all( // 条件编译属性
    unix, // 传入或列举 unix
    not(target_os = "macos"), // 赋值 not(target_os
    not(target_os = "android"), // 赋值 not(target_os
    not(target_os = "ios") // 赋值 not(target_os
))] // 执行语句
fn open_checked(url: &str) -> bool { // 定义函数 open_checked
    std::process::Command::new("xdg-open") // 字段/参数 std
        .arg(url) // 调用方法 arg
        .spawn() // 调用方法 spawn
        .is_ok() // 调用方法 is_ok
} // 结束代码块

#[cfg(any(target_os = "android", target_os = "ios"))] // 条件编译属性
fn open_checked(_url: &str) -> bool { // 定义函数 open_checked
    false // 布尔常量值
} // 结束代码块

#[cfg(not(any( // 条件编译属性
    windows, // 传入或列举 windows
    target_os = "macos", // 赋值 target_os
    target_os = "android", // 赋值 target_os
    target_os = "ios", // 赋值 target_os
    unix // 执行语句
)))] // 执行语句
fn open_checked(_url: &str) -> bool { // 定义函数 open_checked
    false // 布尔常量值
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::checked; // 引入模块 super::checked

    #[test] // 单元测试用例标记
    fn accepts_web_and_settings_urls() { // 定义函数 accepts_web_and_settings_urls
        for raw in [ // 遍历循环
            "https://example.com/path?a=1&b=2", // 执行语句
            "http://example.com/", // 执行语句
            "ms-settings:signinoptions", // 执行语句
        ] { // 执行语句
            assert!(checked(raw).is_some(), "{raw}"); // 断言校验结果
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn rejects_shell_and_local_targets() { // 定义函数 rejects_shell_and_local_targets
        for raw in [ // 遍历循环
            "javascript:alert(1)", // 执行语句
            "file:///C:/Windows/win.ini", // 执行语句
            "https://user:pass@example.com/", // 执行语句
            "https://localhost/", // 执行语句
            "https://127.0.0.1/", // 执行语句
            "https://[::1]/", // 执行语句
            "https:///missing-host", // 执行语句
            "https://example.com/\ncalc.exe", // 执行语句
        ] { // 执行语句
            assert!(checked(raw).is_none(), "{raw:?}"); // 断言校验结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
