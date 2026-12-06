//! 安全地打开外部链接。
//!
//! Windows 旧实现通过 `cmd /C start` 启动浏览器，链接里的 `&`、`|`、`^` 等
//! 字符会被 cmd 再次解析；在线壁纸 / 问题正文里的 URL 一旦被污染，就可能变成
//! 本机命令执行。这里统一先用 `url` 校验协议和主机，再直接用系统 Shell API
//! 打开，不经过任何 shell。

use url::{Host, Url};

const MAX_URL_LEN: usize = 8192;

/// 校验并返回可安全交给系统处理的 URL。
fn checked(raw: &str) -> Option<Url> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > MAX_URL_LEN || raw.chars().any(char::is_control) {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    match url.scheme() {
        // 网页链接必须有主机名；不允许 `https:///` 这类空主机。
        "http" | "https" => {
            // `url` 会把 `https:///missing-host` 也解析成 host=missing-host，
            // 规范地址必须是 `scheme://` 权威形式，显式拒绝这类写法。
            let rest = raw.get(url.scheme().len()..)?;
            if !rest.starts_with("://") || rest.starts_with(":///") {
                return None;
            }
            let host = url.host()?;
            if host_is_local(&host) {
                return None;
            }
        }
        // 仅用于打开 Windows 设置页，例如 `ms-settings:signinoptions`。
        "ms-settings" => {}
        _ => return None,
    }
    Some(url)
}

fn host_is_local(host: &Host<&str>) -> bool {
    match host {
        Host::Domain(name) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            name == "localhost" || name.ends_with(".localhost")
        }
        Host::Ipv4(ip) => {
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
        }
        Host::Ipv6(ip) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
        }
    }
}

/// 用系统默认处理程序打开链接。返回是否成功提交给系统。
pub fn open(raw: &str) -> bool {
    let Some(url) = checked(raw) else {
        return false;
    };
    open_checked(url.as_str())
}

#[cfg(windows)]
fn open_checked(url: &str) -> bool {
    use std::iter::once;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(once(0)).collect()
    }

    let operation = wide("open");
    let target = wide(url);
    // ShellExecuteW 直接调用 shell32，不拼接命令行，也不会把 `&` / `|` 当成
    // 控制字符。返回值 <= 32 表示失败（与 ShellExecute 文档一致）。
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    !result.is_null() && result as isize > 32
}

#[cfg(target_os = "macos")]
fn open_checked(url: &str) -> bool {
    std::process::Command::new("open")
        .arg(url)
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn open_checked(url: &str) -> bool {
    std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .is_ok()
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn open_checked(_url: &str) -> bool {
    false
}

#[cfg(not(any(
    windows,
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    unix
)))]
fn open_checked(_url: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::checked;

    #[test]
    fn accepts_web_and_settings_urls() {
        for raw in [
            "https://example.com/path?a=1&b=2",
            "http://example.com/",
            "ms-settings:signinoptions",
        ] {
            assert!(checked(raw).is_some(), "{raw}");
        }
    }

    #[test]
    fn rejects_shell_and_local_targets() {
        for raw in [
            "javascript:alert(1)",
            "file:///C:/Windows/win.ini",
            "https://user:pass@example.com/",
            "https://localhost/",
            "https://127.0.0.1/",
            "https://[::1]/",
            "https:///missing-host",
            "https://example.com/\ncalc.exe",
        ] {
            assert!(checked(raw).is_none(), "{raw:?}");
        }
    }
}
