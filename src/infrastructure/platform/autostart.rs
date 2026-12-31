//! Launch-at-login (autostart) integration.
//!
//! `Config::autostart` is the source of truth. At startup the app reconciles
//! that setting with the actual OS registration, which repairs stale entries
//! left by an older executable path and removes entries after the user turns
//! the option off.

#[cfg(not(target_os = "android"))]
use std::path::PathBuf;

const AUTOSTART_ARG: &str = "--autostart";

/// Whether this platform has an autostart implementation.
pub fn supported() -> bool {
    #[cfg(any(
        windows,
        target_os = "macos",
        target_os = "android",
        all(unix, not(target_os = "macos"), not(target_os = "android"))
    ))]
    {
        true
    }
    #[cfg(not(any(
        windows,
        target_os = "macos",
        target_os = "android",
        all(unix, not(target_os = "macos"), not(target_os = "android"))
    )))]
    {
        false
    }
}

/// True when this process was launched by the autostart entry.
pub fn started_from_autostart() -> bool {
    std::env::args().any(|arg| arg == AUTOSTART_ARG)
        || std::env::var_os("WALLPAPER_RS_AUTOSTART").is_some_and(|value| !value.is_empty())
}

/// Apply the requested state and verify the result.
pub fn set_enabled(enable: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        return windows_set(enable);
    }
    #[cfg(target_os = "macos")]
    {
        return macos_set(enable);
    }
    #[cfg(target_os = "android")]
    {
        return android_set(enable);
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        return linux_set(enable);
    }
    #[allow(unreachable_code)]
    Err("当前平台不支持开机自启".to_string())
}

/// Re-apply the persisted setting. This intentionally rewrites enabled
/// entries so an executable that was moved or renamed is repaired at launch.
pub fn reconcile(enable: bool) -> Result<(), String> {
    set_enabled(enable)
}

/// Return whether the OS currently has an entry for this app.
#[allow(dead_code)]
pub fn is_enabled() -> bool {
    #[cfg(windows)]
    {
        return windows_is_enabled();
    }
    #[cfg(target_os = "macos")]
    {
        return macos_plist_path().is_file();
    }
    #[cfg(target_os = "android")]
    {
        return crate::interfaces::android_jni::is_autostart_enabled().unwrap_or(false);
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        return linux_desktop_path().is_file();
    }
    #[allow(unreachable_code)]
    false
}

#[cfg(any(
    windows,
    target_os = "macos",
    all(unix, not(target_os = "macos"), not(target_os = "android"))
))]
fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|error| format!("无法获取可执行文件路径：{error}"))
}

// ---- Windows -------------------------------------------------------------

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const STARTUP_APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
#[cfg(windows)]
const RUN_VALUE: &str = "wallpaper-rs";

#[cfg(windows)]
fn windows_command() -> Result<String, String> {
    let exe = current_exe()?;
    Ok(format!("\"{}\" {AUTOSTART_ARG}", exe.display()))
}

#[cfg(windows)]
fn windows_run_key(write: bool) -> Result<winreg::RegKey, String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if write {
        hkcu.create_subkey(RUN_KEY)
            .map(|(key, _)| key)
            .map_err(|error| format!("创建 Windows 自启注册表失败：{error}"))
    } else {
        hkcu.open_subkey_with_flags(RUN_KEY, KEY_READ)
            .map_err(|error| format!("打开 Windows 自启注册表失败：{error}"))
    }
}

#[cfg(windows)]
fn startup_approved_disabled(bytes: &[u8]) -> bool {
    // Explorer uses 02/06 for enabled and 03/07 for disabled.
    bytes.first().is_some_and(|byte| byte & 1 == 1)
}

#[cfg(windows)]
fn windows_startup_approved_disabled() -> bool {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey_with_flags(STARTUP_APPROVED_KEY, KEY_READ) else {
        return false;
    };
    key.get_raw_value(RUN_VALUE)
        .map(|value| startup_approved_disabled(&value.bytes))
        .unwrap_or(false)
}

#[cfg(windows)]
fn windows_clear_startup_approval() -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = match hkcu.open_subkey_with_flags(STARTUP_APPROVED_KEY, KEY_READ | KEY_WRITE) {
        Ok(key) => key,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("打开 Windows 启动审批注册表失败：{error}")),
    };
    match key.delete_value(RUN_VALUE) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("清理 Windows 启动审批记录失败：{error}")),
    }
}

#[cfg(windows)]
fn windows_is_enabled() -> bool {
    let Ok(expected) = windows_command() else {
        return false;
    };
    let Ok(key) = windows_run_key(false) else {
        return false;
    };
    key.get_value::<String, _>(RUN_VALUE)
        .map(|actual| actual.trim() == expected.trim() && !windows_startup_approved_disabled())
        .unwrap_or(false)
}

#[cfg(windows)]
fn windows_set(enable: bool) -> Result<(), String> {
    let key = windows_run_key(true)?;
    if !enable {
        if let Err(error) = key.delete_value(RUN_VALUE) {
            if error.kind() != std::io::ErrorKind::NotFound {
                return Err(format!("删除 Windows 自启项失败：{error}"));
            }
        }
        windows_clear_startup_approval()?;
        if windows_is_enabled() {
            return Err("关闭 Windows 自启后回读仍存在，请检查注册表权限".to_string());
        }
        return Ok(());
    }

    let expected = windows_command()?;
    key.set_value(RUN_VALUE, &expected)
        .map_err(|error| format!("写入 Windows 自启项失败：{error}"))?;
    if let Err(error) = windows_clear_startup_approval() {
        let _ = key.delete_value(RUN_VALUE);
        return Err(error);
    }
    let actual = key
        .get_value::<String, _>(RUN_VALUE)
        .map_err(|error| format!("回读 Windows 自启项失败：{error}"))?;
    if actual.trim() != expected.trim() {
        return Err(format!(
            "Windows 自启项回读不一致：期望 {expected}，实际 {actual}"
        ));
    }
    Ok(())
}

// ---- macOS ---------------------------------------------------------------

#[cfg(target_os = "macos")]
fn macos_plist_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("Library")
        .join("LaunchAgents")
        .join("com.shuying-code.wallpaper-rs.plist")
}

#[cfg(target_os = "macos")]
fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(target_os = "macos")]
fn macos_set(enable: bool) -> Result<(), String> {
    let path = macos_plist_path();
    if !enable {
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| format!("删除 macOS 自启项失败：{error}"))?;
        }
        return Ok(());
    }

    let exe = xml_escape(&current_exe()?.to_string_lossy());
    let plist = format!(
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
"#
    );
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("创建 macOS LaunchAgents 目录失败：{error}"))?;
    }
    std::fs::write(&path, plist).map_err(|error| format!("写入 macOS 自启项失败：{error}"))?;
    let written = std::fs::read_to_string(&path)
        .map_err(|error| format!("回读 macOS 自启项失败：{error}"))?;
    if !written.contains(AUTOSTART_ARG) {
        return Err("macOS 自启项缺少 --autostart 标记".to_string());
    }
    Ok(())
}

// ---- Linux ---------------------------------------------------------------

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn linux_desktop_path() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config")
        });
    config.join("autostart").join("wallpaper-rs.desktop")
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn desktop_exec_quote(path: &std::path::Path) -> String {
    path.to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`")
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn linux_set(enable: bool) -> Result<(), String> {
    let path = linux_desktop_path();
    if !enable {
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| format!("删除 Linux 自启项失败：{error}"))?;
        }
        return Ok(());
    }

    let exe = desktop_exec_quote(&current_exe()?);
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Wallpaper Studio\nExec=\"{exe}\" {AUTOSTART_ARG}\nX-GNOME-Autostart-enabled=true\n"
    );
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("创建 Linux autostart 目录失败：{error}"))?;
    }
    std::fs::write(&path, entry).map_err(|error| format!("写入 Linux 自启项失败：{error}"))?;
    let written = std::fs::read_to_string(&path)
        .map_err(|error| format!("回读 Linux 自启项失败：{error}"))?;
    if !written.contains(AUTOSTART_ARG) {
        return Err("Linux 自启项缺少 --autostart 标记".to_string());
    }
    Ok(())
}

// ---- Android -------------------------------------------------------------

#[cfg(target_os = "android")]
fn android_set(enable: bool) -> Result<(), String> {
    crate::interfaces::android_jni::set_autostart(enable)?;
    let actual = crate::interfaces::android_jni::is_autostart_enabled()?;
    if actual != enable {
        return Err(format!(
            "Android 自启设置回读不一致：期望 {enable}，实际 {actual}"
        ));
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::{
        set_enabled, startup_approved_disabled, windows_command, windows_is_enabled,
        windows_startup_approved_disabled, RUN_KEY, RUN_VALUE, STARTUP_APPROVED_KEY,
    };
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::{RegKey, RegValue};

    fn read_value(path: &str) -> Option<RegValue> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(path, KEY_READ)
            .ok()?
            .get_raw_value(RUN_VALUE)
            .ok()
    }

    fn restore_value(path: &str, value: Option<RegValue>) {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(path)
            .expect("open registry key for restore");
        match value {
            Some(value) => key
                .set_raw_value(RUN_VALUE, &value)
                .expect("restore registry value"),
            None => match key.delete_value(RUN_VALUE) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => panic!("remove test registry value: {error}"),
            },
        }
    }

    struct Restore {
        run: Option<RegValue>,
        approved: Option<RegValue>,
    }

    impl Drop for Restore {
        fn drop(&mut self) {
            restore_value(STARTUP_APPROVED_KEY, self.approved.take());
            restore_value(RUN_KEY, self.run.take());
        }
    }

    #[test]
    fn parses_windows_startup_approval_state() {
        assert!(!startup_approved_disabled(&[]));
        assert!(!startup_approved_disabled(&[0x02, 0, 0, 0]));
        assert!(!startup_approved_disabled(&[0x06, 0, 0, 0]));
        assert!(startup_approved_disabled(&[0x03, 0, 0, 0]));
        assert!(startup_approved_disabled(&[0x07, 0, 0, 0]));
    }

    #[test]
    #[ignore = "writes and restores the current user's autostart registry values"]
    fn windows_autostart_round_trip() {
        let _restore = Restore {
            run: read_value(RUN_KEY),
            approved: read_value(STARTUP_APPROVED_KEY),
        };

        set_enabled(true).expect("enable autostart");
        assert!(windows_is_enabled());
        let key = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(RUN_KEY, KEY_READ)
            .expect("open Run key");
        assert_eq!(
            key.get_value::<String, _>(RUN_VALUE)
                .expect("read Run value"),
            windows_command().expect("current command")
        );
        assert!(!windows_startup_approved_disabled());

        set_enabled(false).expect("disable autostart");
        assert!(!windows_is_enabled());
        assert!(key.get_value::<String, _>(RUN_VALUE).is_err());
        assert!(read_value(STARTUP_APPROVED_KEY).is_none());
    }
}
