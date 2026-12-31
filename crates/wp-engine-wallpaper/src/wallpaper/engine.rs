//! Cross-platform "set the desktop wallpaper" implementations.（中文说明：设置）

use std::path::Path; // 引入模块 std::path::Path

pub use wp_domain::contracts::wallpaper::Fit; // 引入模块 wp_domain::contracts::wallpaper::Fit

/// Set the desktop wallpaper to `path`. `fit` controls the display style on（中文说明：设置、显示器）
/// Windows (registry) and Linux (GNOME `picture-options`); macOS applies the image.（中文说明：应用、窗口）
pub fn set_wallpaper(path: &Path, fit: Fit) -> Result<(), String> { // 定义公开函数 set_wallpaper
    // 函数 set_wallpaper
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        return windows_impl(path, fit); // 返回
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    { // 开始代码块
        // 语句
        let _ = fit; // 变量 _
        return macos_impl(path); // 返回
    } // 块结束
    #[cfg(target_os = "android")] // 语句
    { // 开始代码块
        // 语句
        // On Android the wallpaper is applied through WallpaperManager over JNI（中文说明）
        // (`SET_WALLPAPER` permission); `fit` is handled by the system crop.（中文说明）
        let _ = fit; // 变量 _
        return wp_domain::android_bridge::set_wallpaper(path, false); // 返回
    } // 块结束
    #[cfg(target_os = "ios")] // 语句
    { // 开始代码块
        // 语句
        let _ = fit; // 变量 _
        return Err("iOS 不允许 App 直接更改壁纸，请把图片导出到相册后手动设为墙纸".to_string()); // 返回结果
        // 返回
    } // 块结束
    #[cfg(all( // 条件编译属性
        unix, // 传入或列举 unix
        not(target_os = "macos"), // 赋值 not(target_os
        not(target_os = "android"), // 赋值 not(target_os
        not(target_os = "ios") // 赋值 not(target_os
    ))] // 语句
    { // 开始代码块
        // 语句
        return linux_impl(path, fit); // 返回
    } // 块结束
    #[allow(unreachable_code)] // 语句
    Err("当前平台暂不支持设置壁纸".to_string()) // 调用 Err
} // 块结束

/// Set the **lock screen** image (best-effort, platform-specific).（中文说明：设置、加锁）
///
/// - Windows: writes `PersonalizationCSP` under HKEY_LOCAL_MACHINE (needs admin);（中文说明：写入、窗口）
///   on failure the caller can retry via [`wp_infra_platform::platform::elevate`] using the UAC prompt.（中文说明：重试、失败）
/// - Ubuntu / GNOME (Linux): `org.gnome.desktop.screensaver picture-uri`.（中文说明：屏幕）
/// - macOS: the lock screen wallpaper follows the system; not separately settable.（中文说明：加锁、屏幕）
pub fn set_lock_screen(path: &Path) -> Result<(), LockError> { // 定义公开函数 set_lock_screen
    // 函数 set_lock_screen
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        return windows_lock(path); // 返回
    } // 块结束
    #[cfg(target_os = "macos")] // 语句
    { // 开始代码块
        // 语句
        let _ = path; // 变量 _
        return Err(LockError::plain("macOS 锁屏壁纸跟随系统，暂不支持单独设置")); // 返回结果
        // 返回
    } // 块结束
    #[cfg(target_os = "android")] // 语句
    { // 开始代码块
        // 语句
        // `WallpaperManager.FLAG_LOCK`. Some OEM ROMs restrict this; failures（中文说明）
        // are surfaced to the user instead of silently ignored.（中文说明）
        return wp_domain::android_bridge::set_wallpaper(path, true).map_err(LockError::plain); // 返回结果
        // 返回
    } // 块结束
    #[cfg(target_os = "ios")] // 语句
    { // 开始代码块
        // 语句
        let _ = path; // 变量 _
        return Err(LockError::plain("iOS 不允许 App 更改锁屏壁纸")); // 返回
    } // 块结束
    #[cfg(all( // 条件编译属性
        unix, // 传入或列举 unix
        not(target_os = "macos"), // 赋值 not(target_os
        not(target_os = "android"), // 赋值 not(target_os
        not(target_os = "ios") // 赋值 not(target_os
    ))] // 语句
    { // 开始代码块
        // 语句
        return linux_lock(path).map_err(LockError::plain); // 返回
    } // 块结束
    #[allow(unreachable_code)] // 语句
    Err(LockError::plain("当前平台暂不支持设置锁屏壁纸")) // 调用 Err
} // 块结束

/// Failure from [`set_lock_screen`].（中文说明：失败、屏幕）
///
/// Besides the human-readable message it carries a flag telling the caller（中文说明）
/// whether the write was rejected purely for lack of administrator rights — the（中文说明：写入）
/// UI then re-runs the action through the Windows UAC prompt instead of just（中文说明：运行、窗口）
/// showing an error.（中文说明）
#[derive(Debug, Clone)] // 语句
pub struct LockError { // 定义结构体 LockError
    // 结构体 LockError
    pub message: String, // 字段 message
    /// `true` when the failure is an access-denied that elevation could fix.（中文说明：失败）
    pub needs_admin: bool, // 字段 needs_admin
} // 块结束

impl LockError { // 实现方法或特征
    // 实现
    fn plain(message: impl Into<String>) -> Self { // 定义函数 plain
        // 函数 plain
        Self { // 构造或分支 Self
            // 语句
            message: message.into(), // 字段 message
            needs_admin: false,      // 字段 needs_admin
        } // 块结束
    } // 块结束
    #[cfg(windows)] // 语句
    fn denied(message: impl Into<String>) -> Self { // 定义函数 denied
        // 函数 denied
        Self { // 构造或分支 Self
            // 语句
            message: message.into(), // 字段 message
            needs_admin: true,       // 字段 needs_admin
        } // 块结束
    } // 块结束
} // 块结束

impl std::fmt::Display for LockError { // 实现方法或特征
    // 实现
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { // 定义函数 fmt
        // 函数 fmt
        f.write_str(&self.message) // 语句
    } // 块结束
} // 块结束

impl std::error::Error for LockError {} // 实现

#[cfg(windows)] // 语句
fn windows_lock(path: &Path) -> Result<(), LockError> { // 定义函数 windows_lock
    // 函数 windows_lock
    use std::os::windows::ffi::OsStrExt; // 引入依赖
    let subkey: Vec<u16> = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\PersonalizationCSP" // 变量 subkey
        .encode_utf16() // 语句
        .chain(std::iter::once(0)) // 语句
        .collect(); // 语句
    let mut hkey: isize = 0; // 变量 hkey
    let rc = unsafe { // 绑定变量 rc
        // 变量 rc
        RegCreateKeyExW( // 调用 RegCreateKeyExW
            // 调用 RegCreateKeyExW
            HKEY_LOCAL_MACHINE,   // 语句
            subkey.as_ptr(),      // 语句
            0,                    // 语句
            std::ptr::null(),     // 字段 std
            0,                    // 语句
            KEY_SET_VALUE,        // 语句
            std::ptr::null_mut(), // 字段 std
            &mut hkey,            // 语句
            std::ptr::null_mut(), // 字段 std
        ) // 块结束
    }; // 块结束
    if rc != 0 { // 条件判断
        // 条件分支
        return Err(lock_reg_error(rc)); // 返回
    } // 块结束
    let pwide: Vec<u16> = path // 变量 pwide
        .as_os_str() // 语句
        .encode_wide() // 语句
        .chain(std::iter::once(0)) // 语句
        .collect(); // 语句
    let set_sz = |name: &str, data: &[u16]| -> i32 { // 绑定变量 set_sz
        // 变量 set_sz
        let nw: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect(); // 变量 nw
        unsafe { // 不安全代码块
            // 语句
            RegSetValueExW( // 调用 RegSetValueExW
                // 调用 RegSetValueExW
                hkey,                       // 语句
                nw.as_ptr(),                // 语句
                0,                          // 语句
                REG_SZ,                     // 语句
                data.as_ptr() as *const u8, // 语句
                (data.len() * 2) as u32,    // 语句
            ) // 块结束
        } // 块结束
    }; // 块结束
    let mut last = 0; // 变量 last
    last |= set_sz("LockScreenImagePath", &pwide); // 语句
    last |= set_sz("LockScreenImageUrl", &pwide); // 语句
                                                  // LockScreenImageStatus = 1 (DWORD)（中文说明：屏幕）
    { // 开始代码块
        // 语句
        let nw: Vec<u16> = "LockScreenImageStatus" // 变量 nw
            .encode_utf16() // 语句
            .chain(std::iter::once(0)) // 语句
            .collect(); // 语句
        let val: u32 = 1; // 变量 val
        let rc2 = unsafe { // 绑定变量 rc2
            // 变量 rc2
            RegSetValueExW( // 调用 RegSetValueExW
                // 调用 RegSetValueExW
                hkey,                            // 语句
                nw.as_ptr(),                     // 语句
                0,                               // 语句
                REG_DWORD,                       // 语句
                &val as *const u32 as *const u8, // 语句
                4,                               // 语句
            ) // 块结束
        }; // 块结束
        last |= rc2; // 语句
    } // 块结束
    unsafe { // 不安全代码块
        // 语句
        RegCloseKey(hkey); // 调用 RegCloseKey
    } // 块结束
    if last != 0 { // 条件判断
        // 条件分支
        Err(lock_reg_error(last)) // 调用 Err
    } else { // 否则分支
        // 语句
        Ok(()) // 调用 Ok
    } // 块结束
} // 块结束

/// Map a Win32 registry error code from the lock-screen write into a（中文说明：写入、映射）
/// [`LockError`]. `ERROR_ACCESS_DENIED` (5) means we simply are not elevated.（中文说明）
#[cfg(windows)] // 语句
fn lock_reg_error(rc: i32) -> LockError { // 定义函数 lock_reg_error
    // 函数 lock_reg_error
    if rc == 5 { // 条件判断
        // 条件分支
        LockError::denied(format!("写入锁屏设置被拒绝，需要管理员权限 (code {rc})")) // 执行语句
    // 调用 denied
    } else { // 否则分支
        // 语句
        LockError::plain(format!("写入锁屏设置失败 (code {rc})")) // 调用 plain
    } // 块结束
} // 块结束

#[cfg(all(unix, not(target_os = "macos")))] // 语句
fn linux_lock(path: &Path) -> Result<(), String> { // 定义函数 linux_lock
    // 函数 linux_lock
    let uri = format!("file://{}", path.display()); // 变量 uri
    let mut ok = false; // 变量 ok
    for key in ["picture-uri", "picture-uri-dark"] { // 遍历循环
        // 循环
        let s = std::process::Command::new("gsettings") // 变量 s
            .args(["set", "org.gnome.desktop.screensaver", key, &uri]) // 语句
            .status() // 语句
            .map(|s| s.success()) // 语句
            .unwrap_or(false); // 语句
        ok |= s; // 语句
    } // 块结束
    if ok { // 条件判断
        // 条件分支
        Ok(()) // 调用 Ok
    } else { // 否则分支
        // 语句
        Err("Ubuntu / GNOME 需要 gsettings 才能设置锁屏壁纸".to_string()) // 调用 Err
    } // 块结束
} // 块结束

#[cfg(windows)] // 语句
fn windows_impl(path: &Path, fit: Fit) -> Result<(), String> { // 定义函数 windows_impl
    // 函数 windows_impl
    use std::os::windows::ffi::OsStrExt; // 引入依赖

    // Wallpaper display style via HKCU\Control Panel\Desktop（中文说明：显示器）
    let (style, tile) = match fit { // 解构绑定变量
        // 调用 let
        Fit::Center => ("0", "0"),  // 匹配分支
        Fit::Stretch => ("2", "0"), // 匹配分支
        Fit::Fit => ("6", "0"),     // 匹配分支
        Fit::Fill => ("10", "0"),   // 匹配分支
        Fit::Tile => ("0", "1"),    // 匹配分支
    }; // 块结束
    set_reg_sz("WallpaperStyle", style)?; // 调用 set_reg_sz
    set_reg_sz("TileWallpaper", tile)?; // 调用 set_reg_sz
                                        // Explicitly persist the wallpaper path; some shells/COM surfaces only pick（中文说明：路径）
                                        // up the change immediately when this value is present alongside SPI.（中文说明）
    let _ = set_reg_sz("WallPaper", &path.to_string_lossy()); // 变量 _

    let wide: Vec<u16> = path // 变量 wide
        .as_os_str() // 语句
        .encode_wide() // 语句
        .chain(std::iter::once(0)) // 语句
        .collect(); // 语句
    let call = || unsafe { // 绑定变量 call
        // 变量 call
        SystemParametersInfoW( // 调用 SystemParametersInfoW
            // 调用 SystemParametersInfoW
            SPI_SETDESKWALLPAPER,                   // 语句
            0,                                      // 语句
            wide.as_ptr() as *mut std::ffi::c_void, // 语句
            // 只用 SPIF_UPDATEINIFILE 落盘，不要 SPIF_SENDCHANGE：后者会同步
            // 广播 WM_SETTINGCHANGE 并等待所有顶层窗口响应，桌面里只要有一个
            // 程序卡住，设置壁纸就会阻塞数秒甚至更久。
            SPIF_UPDATEINIFILE, // 语句
        ) // 块结束
    }; // 块结束
    let mut ok = call(); // 变量 ok
    if ok != 0 { // 条件判断
        // 用 PostMessage 异步通知「桌面设置已变化」：立即返回，不等待其它
        // 窗口处理，因此不会被无响应的第三方程序拖住。
        post_setting_change(); // 调用 post_setting_change
    } // 结束代码块
    // If the readback doesn't match yet, nudge once more (some configurations（中文说明：配置）
    // need a second call before the desktop repaints immediately).（中文说明）
    if ok != 0 && !same_path(current_wallpaper().as_deref(), path) { // 条件判断
        // 条件分支
        std::thread::sleep(std::time::Duration::from_millis(60)); // 调用 sleep
        ok = call(); // 语句
    } // 块结束
    if ok == 0 { // 条件判断
        // 条件分支
        Err(format!( // 返回错误结果
            // 调用 Err
            "SystemParametersInfoW 失败：{}", // 语句
            std::io::Error::last_os_error()   // 调用 last_os_error
        )) // 语句
    } else { // 否则分支
        // 语句
        Ok(()) // 调用 Ok
    } // 块结束
} // 块结束

#[cfg(windows)] // 语句
fn same_path(a: Option<&Path>, b: &Path) -> bool { // 定义函数 same_path
    // 函数 same_path
    match a { // 模式匹配分支
        // 分支匹配
        Some(p) => p // 构造有值选项
            .to_string_lossy() // 调用方法 to_string_lossy
            .eq_ignore_ascii_case(&b.to_string_lossy()), // 匹配分支
        None => false, // 匹配分支
    } // 块结束
} // 块结束

/// Known third-party programs that take over the desktop wallpaper. If one is（中文说明）
/// running it can override a wallpaper we set (the registry/SPI changes but the（中文说明：设置）
/// user sees no visual change). Returned as friendly display names.（中文说明：显示器）
pub fn conflicting_wallpaper_managers() -> Vec<String> { // 定义公开函数 conflicting_wallpaper_managers
    // 函数 conflicting_wallpaper_managers
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        const SIGS: &[(&str, &str)] = &[ // 定义常量 SIGS
            // 常量 SIGS
            ("aura wallpaper", "华硕 Aura Wallpaper"), // 语句
            ("wallpaper engine", "Wallpaper Engine"),  // 语句
            ("wallpaper32", "Wallpaper Engine"),       // 语句
            ("wallpaper64", "Wallpaper Engine"),       // 语句
            ("dynamic theme", "Dynamic Theme"),        // 语句
            ("deskscapes", "DeskScapes"),              // 语句
            ("lively", "Lively Wallpaper"),            // 语句
            ("upupoo", "UPUPOO / 火萤"),               // 语句
        ]; // 语句
        let mut out: Vec<String> = Vec::new(); // 变量 out
        for_each_running_process(|name, _pid| { // 调用 for_each_running_process
            // 调用 for_each_running_process
            for (key, disp) in SIGS { // 遍历循环
                // 循环
                if name.contains(key) && !out.iter().any(|x| x == disp) { // 条件判断
                    // 条件分支
                    out.push((*disp).to_string()); // 语句
                } // 块结束
            } // 块结束
        }); // 语句
        out // 语句
    } // 块结束
    #[cfg(not(windows))] // 语句
    { // 开始代码块
        // 语句
        Vec::new() // 调用 new
    } // 块结束
} // 块结束

/// Enumerate every running process, invoking `f(lowercase exe name, pid)` for（中文说明）
/// each. Windows only; a no-op on other platforms.（中文说明：窗口）
#[cfg(windows)] // 语句
pub fn for_each_running_process(mut f: impl FnMut(&str, u32)) { // 定义公开函数 for_each_running_process
    // 调用 pub
    unsafe { // 不安全代码块
        // 语句
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); // 变量 snap
        if snap as isize == -1 { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let mut e: ProcessEntry32W = std::mem::zeroed(); // 变量 e
        e.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32; // 语句
        if Process32FirstW(snap, &mut e) != 0 { // 条件判断
            // 条件分支
            loop { // 持续循环
                // 循环
                let len = e // 变量 len
                    .sz_exe_file // 语句
                    .iter() // 语句
                    .position(|&c| c == 0) // 语句
                    .unwrap_or(e.sz_exe_file.len()); // 语句
                let name = String::from_utf16_lossy(&e.sz_exe_file[..len]).to_ascii_lowercase(); // 变量 name
                f(&name, e.th32_process_id); // 调用 f
                if Process32NextW(snap, &mut e) == 0 { // 条件判断
                    // 条件分支
                    break; // 语句
                } // 块结束
            } // 块结束
        } // 块结束
        CloseHandle(snap); // 调用 CloseHandle
    } // 块结束
} // 块结束

#[cfg(windows)] // 语句
const TH32CS_SNAPPROCESS: u32 = 0x0000_0002; // 常量 TH32CS_SNAPPROCESS

#[cfg(windows)] // 语句
#[repr(C)] // 语句
struct ProcessEntry32W { // 定义结构体 ProcessEntry32W
    // 结构体 ProcessEntry32W
    dw_size: u32,                // 字段 dw_size
    cnt_usage: u32,              // 字段 cnt_usage
    th32_process_id: u32,        // 字段 th32_process_id
    th32_default_heap_id: usize, // 字段 th32_default_heap_id
    th32_module_id: u32,         // 字段 th32_module_id
    cnt_threads: u32,            // 字段 cnt_threads
    th32_parent_process_id: u32, // 字段 th32_parent_process_id
    pc_pri_class_base: i32,      // 字段 pc_pri_class_base
    dw_flags: u32,               // 字段 dw_flags
    sz_exe_file: [u16; 260],     // 字段 sz_exe_file
} // 块结束

#[cfg(windows)] // 语句
#[link(name = "kernel32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut std::ffi::c_void; // 函数 CreateToolhelp32Snapshot
    fn Process32FirstW(h_snapshot: *mut std::ffi::c_void, lppe: *mut ProcessEntry32W) -> i32; // 函数 Process32FirstW
    fn Process32NextW(h_snapshot: *mut std::ffi::c_void, lppe: *mut ProcessEntry32W) -> i32; // 函数 Process32NextW
    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32; // 函数 CloseHandle
} // 块结束

#[cfg(windows)] // 语句
const SPI_SETDESKWALLPAPER: u32 = 0x0014; // 常量 SPI_SETDESKWALLPAPER
#[cfg(windows)] // 语句
const SPI_GETDESKWALLPAPER: u32 = 0x0073; // 常量 SPI_GETDESKWALLPAPER
#[cfg(windows)] // 语句
const SPIF_UPDATEINIFILE: u32 = 0x0001; // 常量 SPIF_UPDATEINIFILE
#[cfg(windows)] // 语句
const HKEY_CURRENT_USER: isize = 0x80000001u32 as i32 as isize; // 常量 HKEY_CURRENT_USER
#[cfg(windows)] // 语句
const HKEY_LOCAL_MACHINE: isize = 0x80000002u32 as i32 as isize; // 常量 HKEY_LOCAL_MACHINE
#[cfg(windows)] // 语句
const KEY_SET_VALUE: u32 = 0x0002; // 常量 KEY_SET_VALUE
#[cfg(windows)] // 语句
const REG_SZ: u32 = 1; // 常量 REG_SZ
#[cfg(windows)] // 语句
const REG_DWORD: u32 = 4; // 常量 REG_DWORD

#[cfg(windows)] // 语句
const KEY_QUERY_VALUE: u32 = 0x0001; // 常量 KEY_QUERY_VALUE
#[cfg(windows)] // 语句
const KEY_READ: u32 = 0x0002_0019; // 常量 KEY_READ
#[cfg(windows)] // 语句
const KEY_ENUMERATE_SUB_KEYS: u32 = 0x0008; // 常量 KEY_ENUMERATE_SUB_KEYS
#[cfg(windows)] // 语句
const REG_EXPAND_SZ: u32 = 2; // 常量 REG_EXPAND_SZ

#[cfg(windows)] // 语句
#[link(name = "user32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn SystemParametersInfoW( // 定义函数 SystemParametersInfoW
        // 函数 SystemParametersInfoW
        u_action: u32,                   // 字段 u_action
        u_param: u32,                    // 字段 u_param
        pv_param: *mut std::ffi::c_void, // 字段 pv_param
        f_win_ini: u32,                  // 字段 f_win_ini
    ) -> i32; // 语句
    fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32; // 函数 PostMessageW
} // 块结束

/// 异步广播「桌面设置已变化」，不等待任何窗口响应。
#[cfg(windows)] // 语句
fn post_setting_change() { // 定义函数 post_setting_change
    // 函数 post_setting_change
    const HWND_BROADCAST: usize = 0xFFFF; // 常量 HWND_BROADCAST
    const WM_SETTINGCHANGE: u32 = 0x001A; // 常量 WM_SETTINGCHANGE
                                          // WM_SETTINGCHANGE 的 lParam 必须指向以 NUL 结尾的 "Wallpaper" 字符串，
                                          // 且消息处理前要保持有效；静态数组满足这个生命周期要求。
    const WALLPAPER: [u16; 10] = [87, 97, 108, 108, 112, 97, 112, 101, 114, 0]; // 定义常量 WALLPAPER
    unsafe { // 不安全代码块
        PostMessageW( // 调用 PostMessageW
            HWND_BROADCAST as isize, // 执行语句
            WM_SETTINGCHANGE, // 构造或分支 WM_SETTINGCHANGE
            SPI_SETDESKWALLPAPER as usize, // 执行语句
            WALLPAPER.as_ptr() as isize, // 执行语句
        ); // 调用 PostMessageW
    } // 块结束
} // 块结束

#[cfg(windows)] // 语句
#[link(name = "advapi32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn RegOpenKeyExW( // 定义函数 RegOpenKeyExW
        // 函数 RegOpenKeyExW
        h_key: isize,           // 字段 h_key
        lp_sub_key: *const u16, // 字段 lp_sub_key
        ul_options: u32,        // 字段 ul_options
        sam_desired: u32,       // 字段 sam_desired
        phk_result: *mut isize, // 字段 phk_result
    ) -> i32; // 语句
    fn RegSetValueExW( // 定义函数 RegSetValueExW
        // 函数 RegSetValueExW
        h_key: isize,              // 字段 h_key
        lp_value_name: *const u16, // 字段 lp_value_name
        reserved: u32,             // 字段 reserved
        dw_type: u32,              // 字段 dw_type
        lp_data: *const u8,        // 字段 lp_data
        cb_data: u32,              // 字段 cb_data
    ) -> i32; // 语句
    fn RegCreateKeyExW( // 定义函数 RegCreateKeyExW
        // 函数 RegCreateKeyExW
        h_key: isize,                                  // 字段 h_key
        lp_sub_key: *const u16,                        // 字段 lp_sub_key
        reserved: u32,                                 // 字段 reserved
        lp_class: *const u16,                          // 字段 lp_class
        dw_options: u32,                               // 字段 dw_options
        sam_desired: u32,                              // 字段 sam_desired
        lp_security_attributes: *mut std::ffi::c_void, // 字段 lp_security_attributes
        phk_result: *mut isize,                        // 字段 phk_result
        lpdw_disposition: *mut u32,                    // 字段 lpdw_disposition
    ) -> i32; // 语句
    fn RegCloseKey(h_key: isize) -> i32; // 函数 RegCloseKey
} // 块结束

#[cfg(windows)] // 语句
#[link(name = "advapi32")] // 语句
extern "system" { // 执行语句
    fn RegQueryValueExW( // 定义函数 RegQueryValueExW
        h_key: isize, // 字段/参数 h_key
        lp_value_name: *const u16, // 字段/参数 lp_value_name
        lp_reserved: *mut u32, // 字段/参数 lp_reserved
        lp_type: *mut u32, // 字段/参数 lp_type
        lp_data: *mut u8, // 字段/参数 lp_data
        lpcb_data: *mut u32, // 字段/参数 lpcb_data
    ) -> i32; // 执行语句
} // 块结束

#[cfg(windows)] // 语句
fn set_reg_sz(name: &str, val: &str) -> Result<(), String> { // 定义函数 set_reg_sz
    // 函数 set_reg_sz
    let subkey: Vec<u16> = "Control Panel\\Desktop" // 变量 subkey
        .encode_utf16() // 语句
        .chain(std::iter::once(0)) // 语句
        .collect(); // 语句
    let value_name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect(); // 变量 value_name
    let data: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect(); // 变量 data
    let mut hkey: isize = 0; // 变量 hkey
    let rc = unsafe { // 绑定变量 rc
        // 变量 rc
        RegOpenKeyExW( // 调用 RegOpenKeyExW
            // 调用 RegOpenKeyExW
            HKEY_CURRENT_USER, // 语句
            subkey.as_ptr(),   // 语句
            0,                 // 语句
            KEY_SET_VALUE,     // 语句
            &mut hkey,         // 语句
        ) // 块结束
    }; // 块结束
    if rc != 0 { // 条件判断
        // 条件分支
        return Err(format!("RegOpenKeyExW 失败 code={rc}")); // 返回
    } // 块结束
    let rc2 = unsafe { // 绑定变量 rc2
        // 变量 rc2
        RegSetValueExW( // 调用 RegSetValueExW
            // 调用 RegSetValueExW
            hkey,                       // 语句
            value_name.as_ptr(),        // 语句
            0,                          // 语句
            REG_SZ,                     // 语句
            data.as_ptr() as *const u8, // 语句
            (data.len() * 2) as u32,    // 语句
        ) // 块结束
    }; // 块结束
    unsafe { // 不安全代码块
        // 语句
        RegCloseKey(hkey); // 调用 RegCloseKey
    } // 块结束
    if rc2 != 0 { // 条件判断
        // 条件分支
        Err(format!("RegSetValueExW 失败 code={rc2}")) // 调用 Err
    } else { // 否则分支
        // 语句
        Ok(()) // 调用 Ok
    } // 块结束
} // 块结束

#[cfg(target_os = "macos")] // 语句
fn macos_impl(path: &Path) -> Result<(), String> { // 定义函数 macos_impl
    // 函数 macos_impl
    let p = path.to_string_lossy().replace('"', "\\\""); // 变量 p
    let script = format!( // 绑定变量 script
        // 变量 script
        "tell application \"System Events\" to set picture of every desktop to \"{}\"", // 语句
        p                                                                               // 语句
    ); // 块结束
    let out = std::process::Command::new("osascript") // 变量 out
        .arg("-e") // 语句
        .arg(&script) // 语句
        .output() // 语句
        .map_err(|e| e.to_string())?; // 语句
    if out.status.success() { // 条件判断
        // 条件分支
        Ok(()) // 调用 Ok
    } else { // 否则分支
        // 语句
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) // 调用 Err
    } // 块结束
} // 块结束

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 语句
fn linux_impl(path: &Path, fit: Fit) -> Result<(), String> { // 定义函数 linux_impl
    // 函数 linux_impl
    let uri = format!("file://{}", path.display()); // 变量 uri
    let set = |key: &str| -> bool { // 绑定变量 set
        // 变量 set
        std::process::Command::new("gsettings") // 调用 new
            .args(["set", "org.gnome.desktop.background", key, &uri]) // 语句
            .status() // 语句
            .map(|s| s.success()) // 语句
            .unwrap_or(false) // 语句
    }; // 块结束
       // GNOME picture-options: none | wallpaper(tile) | centered | scaled(fit) |（中文说明）
       // stretched | zoom(fill) | spanned（中文说明）
    let option = match fit { // 绑定变量 option
        // 变量 option
        Fit::Fill => "zoom",         // 匹配分支
        Fit::Fit => "scaled",        // 匹配分支
        Fit::Stretch => "stretched", // 匹配分支
        Fit::Center => "centered",   // 匹配分支
        Fit::Tile => "wallpaper",    // 匹配分支
    }; // 块结束
    let set_option = || -> bool { // 绑定变量 set_option
        // 变量 set_option
        std::process::Command::new("gsettings") // 调用 new
            .args([ // 调用方法 args
                // 语句
                "set",                          // 语句
                "org.gnome.desktop.background", // 语句
                "picture-options",              // 语句
                option,                         // 语句
            ]) // 语句
            .status() // 语句
            .map(|s| s.success()) // 语句
            .unwrap_or(false) // 语句
    }; // 块结束
       // KDE Plasma 会话下 `gsettings` 无效（那是 GNOME 的配置后端），应走 Plasma 的
       // 脚本接口；否则在 KDE 上会「设置了却没反应」。
    let try_plasma = || -> Result<(), String> { plasma_apply(path) }; // 变量 try_plasma
    if desktop_is_kde() { // 条件判断
        // 条件分支
        if let Ok(()) = try_plasma() { // 模式匹配条件分支
            // 条件分支
            return Ok(()); // 返回
        } // 块结束
    } // 块结束
    if set("picture-uri") || set("picture-uri-dark") { // 条件判断
        // 条件分支
        let _ = set_option(); // 变量 _
        return Ok(()); // 返回
    } // 块结束
      // 非 GNOME（或 gsettings 不可用）：再试一次 Plasma，然后退到 feh。
    if let Ok(()) = try_plasma() { // 模式匹配条件分支
        // 条件分支
        return Ok(()); // 返回
    } // 块结束
    let feh = std::process::Command::new("feh") // 变量 feh
        .arg("--bg-fill") // 语句
        .arg(path) // 语句
        .status() // 语句
        .map(|s| s.success()) // 语句
        .unwrap_or(false); // 语句
    if feh { // 条件判断
        // 条件分支
        Ok(()) // 调用 Ok
    } else { // 否则分支
        // 语句
        Err("Linux 需要 GNOME(gsettings)、KDE Plasma(qdbus) 或 feh 才能设置壁纸".to_string()) // 返回错误结果
        // 调用 Err
    } // 块结束
} // 块结束

/// 当前会话是否为 KDE Plasma（含 `XDG_CURRENT_DESKTOP` / `KDE_FULL_SESSION` 判定）。
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 语句
pub fn desktop_is_kde() -> bool { // 定义公开函数 desktop_is_kde
    // 函数 desktop_is_kde
    let de = std::env::var("XDG_CURRENT_DESKTOP") // 变量 de
        .unwrap_or_default() // 语句
        .to_ascii_lowercase(); // 语句
    de.contains("kde") || de.contains("plasma") || std::env::var_os("KDE_FULL_SESSION").is_some() // 执行语句
    // 语句
} // 块结束

/// 用 KDE Plasma 的脚本接口设置壁纸（Plasma 5 / 6 通用）。
///
/// 依次尝试 `qdbus6` / `qdbus` / `gdbus`，调用
/// `org.kde.plasmashell` → `/PlasmaShell` → `org.kde.PlasmaShell.evaluateScript`。（中文说明）
/// 走脚本接口而不是直接写配置文件，是因为 Plasma 需要在桌面外壳里即时生效。
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))] // 语句
fn plasma_apply(image: &Path) -> Result<(), String> { // 定义函数 plasma_apply
    // 函数 plasma_apply
    let uri = format!("file://{}", image.display()); // 变量 uri
    let script = format!( // 绑定变量 script
        // 变量 script
        "var ds = desktops();\n\
         for (var i = 0; i < ds.length; i++) {{\n\
           var d = ds[i];\n\
           d.wallpaperPlugin = \"org.kde.image\";\n\
           d.currentConfigGroup = [\"Wallpaper\", \"org.kde.image\", \"General\"];\n\
           d.writeConfig(\"Image\", \"{uri}\");\n\
         }}" // 语句
    ); // 块结束
    let mut last = String::new(); // 变量 last
    for tool in ["qdbus6", "qdbus"] { // 遍历循环
        // 循环
        match std::process::Command::new(tool) // 分支匹配
            .args([ // 语句
                "org.kde.plasmashell", // 语句
                "/PlasmaShell", // 语句
                "org.kde.PlasmaShell.evaluateScript", // 语句
                script.as_str(), // 语句
            ]) // 语句
            .output() // 语句
        { // 块结束
            Ok(o) if o.status.success() => return Ok(()), // 匹配分支
            Ok(o) => last = format!("{tool}: {}", String::from_utf8_lossy(&o.stderr).trim()), // 匹配分支
            Err(e) => last = format!("{tool}: {e}"), // 匹配分支
        } // 块结束
    } // 块结束
      // gdbus 的参数是 GVariant 字面量：字符串要再包一层双引号并转义内部引号。
    let gvarg = format!("\"{}\"", script.replace('\\', "\\\\").replace('"', "\\\"")); // 变量 gvarg
    match std::process::Command::new("gdbus") // 分支匹配
        .args([ // 语句
            "call", // 语句
            "--session", // 语句
            "--dest", // 语句
            "org.kde.plasmashell", // 语句
            "--object-path", // 语句
            "/PlasmaShell", // 语句
            "--method", // 语句
            "org.kde.PlasmaShell.evaluateScript", // 语句
            gvarg.as_str(), // 语句
        ]) // 语句
        .output() // 语句
    { // 块结束
        Ok(o) if o.status.success() => Ok(()), // 匹配分支
        Ok(o) => Err(format!( // 匹配分支
            "Plasma 脚本执行失败（{last}；gdbus: {}）", // 语句
            String::from_utf8_lossy(&o.stderr).trim() // 语句
        )), // 语句
        Err(e) => Err(format!("Plasma 脚本执行失败（{last}；gdbus: {e}）")), // 匹配分支
    } // 块结束
} // 块结束

// ---- Display / monitor info ------------------------------------------------（中文说明：显示器）

#[cfg(windows)] // 语句
#[link(name = "user32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn GetSystemMetrics(n_index: i32) -> i32; // 函数 GetSystemMetrics
} // 块结束

/// Number of monitors currently attached (best-effort).（中文说明）
pub fn monitor_count() -> usize { // 定义公开函数 monitor_count
    // 函数 monitor_count
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        // SM_CMONITORS = 80（中文说明）
        let n = unsafe { GetSystemMetrics(80) }; // 变量 n
        if n > 0 { // 条件判断
            // 条件分支
            n as usize // 语句
        } else { // 否则分支
            // 语句
            1 // 语句
        } // 块结束
    } // 块结束
    #[cfg(not(windows))] // 语句
    { // 开始代码块
        // 语句
        1 // 语句
    } // 块结束
} // 块结束

/// Primary display resolution in physical pixels (best-effort; 0,0 if unknown).（中文说明：像素、显示器）
pub fn primary_resolution() -> (i32, i32) { // 定义公开函数 primary_resolution
    // 函数 primary_resolution
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) } // 语句
    } // 块结束
    #[cfg(not(windows))] // 语句
    { // 开始代码块
        // 语句
        (0, 0) // 语句
    } // 块结束
} // 块结束

/// Path of the current desktop wallpaper (best-effort; Windows only).（中文说明：窗口、路径）
pub fn current_wallpaper() -> Option<std::path::PathBuf> { // 定义公开函数 current_wallpaper
    // 函数 current_wallpaper
    #[cfg(windows)] // 语句
    { // 开始代码块
        // 语句
        let mut buf = vec![0u16; 1024]; // 变量 buf
        let ok = unsafe { // 绑定变量 ok
            // 变量 ok
            SystemParametersInfoW( // 调用 SystemParametersInfoW
                // 调用 SystemParametersInfoW
                SPI_GETDESKWALLPAPER,                      // 语句
                buf.len() as u32,                          // 语句
                buf.as_mut_ptr() as *mut std::ffi::c_void, // 语句
                0,                                         // 语句
            ) // 块结束
        }; // 块结束
        if ok == 0 { // 条件判断
            // 条件分支
            return None; // 返回
        } // 块结束
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len()); // 变量 len
        let s = String::from_utf16_lossy(&buf[..len]); // 变量 s
        if s.is_empty() { // 条件判断
            // 条件分支
            None // 语句
        } else { // 否则分支
            // 语句
            Some(std::path::PathBuf::from(s)) // 调用 Some
        } // 块结束
    } // 块结束
    #[cfg(not(windows))] // 语句
    { // 开始代码块
        // 语句
        None // 语句
    } // 块结束
} // 块结束

/// 系统诊断快照：桌面壁纸策略、相关注册表值、运行中的壁纸接管程序与
/// 最近系统事件（Windows 读取事件日志；其它平台尽力读取常见日志）。
/// 内容只用于远程修复定位，不含壁纸图片本身。
pub fn system_snapshot() -> String { // 定义公开函数 system_snapshot
    let mut out = String::new(); // 声明可变变量 out
    out.push_str(&format!( // 执行语句
        "壁纸路径    : {}\n显示器数量  : {}\n主屏分辨率  : {}\n", // 执行语句
        current_wallpaper() // 调用 current_wallpaper
            .map(|p| p.display().to_string()) // 映射转换值
            .unwrap_or_else(|| "<未知>".into()), // 调用方法 unwrap_or_else
        monitor_count(), // 调用 monitor_count
        { // 开始代码块
            let (w, h) = primary_resolution(); // 解构绑定变量
            format!("{w}x{h}") // 格式化字符串
        } // 结束代码块
    )); // 执行语句
    for name in conflicting_wallpaper_managers() { // 遍历循环
        out.push_str(&format!("壁纸接管    : {name}\n")); // 执行语句
    } // 结束代码块
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        for name in ["WallpaperStyle", "TileWallpaper", "WallPaper"] { // 遍历循环
            match read_reg_sz(HKEY_CURRENT_USER, "Control Panel\\Desktop", name) { // 模式匹配分支
                Ok(v) => out.push_str(&format!("注册表      : {name}={v}\n")), // 返回成功结果
                Err(e) => out.push_str(&format!("注册表      : {name}=<读取失败 {e}>\n")), // 返回错误结果
            } // 结束代码块
        } // 结束代码块
        for event in recent_system_events() { // 遍历循环
            out.push_str(&format!("{event}\n")); // 执行语句
        } // 结束代码块
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        if let Ok(text) = std::fs::read_to_string("/var/log/syslog") { // 模式匹配条件分支
            out.push_str("系统日志尾部（/var/log/syslog）：\n"); // 执行语句
            let lines: Vec<&str> = text.lines().rev().take(20).collect(); // 绑定变量 lines
            for l in lines.into_iter().rev() { // 遍历循环
                out.push_str(&format!("{l}\n")); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 最近系统事件，尽力而为；读取失败返回空。
#[cfg(windows)] // 条件编译属性
fn recent_system_events() -> Vec<String> { // 定义函数 recent_system_events
    let mut out = Vec::new(); // 声明可变变量 out
    for log in ["System", "Application"] { // 遍历循环
        for cmd in [ // 遍历循环
        ("powershell", vec![ // 执行语句
            "-NoProfile", // 执行语句
            "-Command", // 执行语句
            &format!("Get-WinEvent -FilterHashtable @{{LogName='{log}'; StartTime=(Get-Date).AddHours(-24)}} -MaxEvents 12 | Select-Object TimeCreated,LevelDisplayName,ProviderName,Id,Message | ConvertTo-Json -Compress"), // 执行语句
        ]), // 执行语句
        ] { // 执行语句
            if let Ok(output) = std::process::Command::new(cmd.0).args(&cmd.1).output() { // 模式匹配条件分支
                if output.status.success() { // 条件判断
                    out.push(format!( // 执行语句
                        "系统事件最近24小时（{log}）：\n{}", // 执行语句
                        String::from_utf8_lossy(&output.stdout).trim() // 执行语句
                    )); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 读取 `REG_SZ` / `REG_EXPAND_SZ` 值（诊断用）。
#[cfg(windows)] // 条件编译属性
fn read_reg_sz(root: isize, subkey: &str, name: &str) -> Result<String, String> { // 定义函数 read_reg_sz
    let sub: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect(); // 绑定变量 sub
    let val: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect(); // 绑定变量 val
    unsafe { // 不安全代码块
        let mut hkey = 0isize; // 声明可变变量 hkey
        let access = KEY_QUERY_VALUE | KEY_READ | KEY_ENUMERATE_SUB_KEYS; // 绑定变量 access
        if RegOpenKeyExW(root, sub.as_ptr(), 0, access, &mut hkey) != 0 { // 条件判断
            return Err(format!("RegOpenKeyExW {}", std::io::Error::last_os_error())); // 返回结果
        } // 结束代码块
        let mut ty = 0u32; // 声明可变变量 ty
        let mut size = 0u32; // 声明可变变量 size
        if RegQueryValueExW( // 条件判断
            hkey, // 传入或列举 hkey
            val.as_ptr(), // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            &mut ty, // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            &mut size, // 执行语句
        ) != 0 // 执行语句
        { // 开始代码块
            RegCloseKey(hkey); // 调用 RegCloseKey
            return Err(format!( // 返回结果
                "RegQueryValueExW {}", // 执行语句
                std::io::Error::last_os_error() // 字段/参数 std
            )); // 执行语句
        } // 结束代码块
        if !matches!(ty, REG_SZ | REG_EXPAND_SZ) { // 条件判断
            RegCloseKey(hkey); // 调用 RegCloseKey
            return Err(format!("非字符串类型 type={ty}")); // 返回结果
        } // 结束代码块
        let mut data = vec![0u8; size.max(1) as usize]; // 声明可变变量 data
        if RegQueryValueExW( // 条件判断
            hkey, // 传入或列举 hkey
            val.as_ptr(), // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            std::ptr::null_mut(), // 字段/参数 std
            data.as_mut_ptr(), // 执行语句
            &mut size, // 执行语句
        ) != 0 // 执行语句
        { // 开始代码块
            RegCloseKey(hkey); // 调用 RegCloseKey
            return Err(format!( // 返回结果
                "RegQueryValueExW {}", // 执行语句
                std::io::Error::last_os_error() // 字段/参数 std
            )); // 执行语句
        } // 结束代码块
        RegCloseKey(hkey); // 调用 RegCloseKey
        let wide: Vec<u16> = data // 绑定变量 wide
            .chunks_exact(2) // 调用方法 chunks_exact
            .map(|c| u16::from_le_bytes([c[0], c[1]])) // 映射转换值
            .collect(); // 收集为集合
        let len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len()); // 绑定变量 len
        Ok(String::from_utf16_lossy(&wide[..len])) // 返回成功结果
    } // 结束代码块
} // 结束代码块
