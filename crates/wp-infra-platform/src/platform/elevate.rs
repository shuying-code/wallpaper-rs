//! On-demand privilege elevation (Windows UAC).（中文说明：窗口）
//!
//! A few actions need administrator rights — currently setting the Windows lock（中文说明：窗口）
//! screen image, which writes `HKLM\...\PersonalizationCSP`. Rather than telling（中文说明：写入、屏幕）
//! the user to "run as administrator", the app relaunches a short-lived copy of（中文说明：运行、复制）
//! itself through the UAC consent prompt (`ShellExecuteExW` with the `runas`（中文说明）
//! verb). That elevated copy performs the requested action and exits, and this（中文说明：复制、请求）
//! process waits for it and reports the outcome — so from the user's point of（中文说明：等待、端口）
//! view they just click the button, approve the prompt, and the action finishes.（中文说明）
//!
//! Protocol: the elevated copy is started as（中文说明：复制）
//!
//! ```text
//! wallpaper-rs.exe --elevated-action <action> [args...]
//! ```
//!
//! `main` detects [`HELPER_FLAG`] before opening any window, runs（中文说明：检测、窗口）
//! [`run_helper_action`], and exits with a status code (0 = success) that（中文说明）
//! [`run_elevated`] reads back from the child process handle.（中文说明：读取）

/// Action id: set the system lock screen image. Payload: one filesystem path.（中文说明：设置、加锁）
pub const ACTION_LOCK_SCREEN: &str = "lock-screen"; // 常量 ACTION_LOCK_SCREEN
/// Action id: terminate an unresponsive wallpaper-rs instance. Payload: PID.（中文说明：载荷）
pub const ACTION_TERMINATE_INSTANCE: &str = "terminate-instance"; // 定义常量 ACTION_TERMINATE_INSTANCE

/// CLI switch marking this process as an elevated helper (not a normal launch).（中文说明：辅助方法）
const HELPER_FLAG: &str = "--elevated-action"; // 常量 HELPER_FLAG

/// PID handed to the elevated copy so it waits for this process to release the（中文说明：等待、释放）
/// single-instance lock before starting.（中文说明：加锁）
pub const RELAUNCH_FLAG: &str = "--elevated-relaunch"; // 定义常量 RELAUNCH_FLAG

/// Outcome of asking the OS to run an action elevated.（中文说明：运行）
#[derive(Debug, Clone)] // 语句
pub enum ElevationResult { // 定义枚举 ElevationResult
    // 枚举 ElevationResult
    /// The elevated copy completed the action successfully.（中文说明：复制）
    Ok, // 语句
    /// The user dismissed or declined the UAC prompt.（中文说明）
    Cancelled, // 语句
    /// Elevation could not start, or the elevated action itself failed.（中文说明）
    Failed(String), // 调用 Failed
} // 块结束

/// If `args` marks a process launched by [`run_elevated`], return（中文说明）
/// `(action, args)` so `main` can perform the privileged work and exit. `None`（中文说明）
/// for a normal user-facing launch.（中文说明）
pub fn pending_helper_call(args: &[String]) -> Option<(String, Vec<String>)> { // 定义公开函数 pending_helper_call
    // 函数 pending_helper_call
    let pos = args.iter().position(|a| a == HELPER_FLAG)?; // 变量 pos
    let action = args.get(pos + 1)?.clone(); // 变量 action
    let rest = args.get(pos + 2..).map(|s| s.to_vec()).unwrap_or_default(); // 变量 rest
    Some((action, rest)) // 调用 Some
} // 块结束

/// PID of the pre-elevation process, if this launch came from（中文说明）
/// [`relaunch_elevated`].（中文说明）
pub fn pending_relaunch_pid(args: &[String]) -> Option<u32> { // 定义公开函数 pending_relaunch_pid
    let pos = args.iter().position(|arg| arg == RELAUNCH_FLAG)?; // 绑定变量 pos
    args.get(pos + 1)?.parse().ok() // 执行语句
} // 结束代码块

/// Run one privileged action inside the elevated helper. Returns a process exit（中文说明：返回、运行）
/// code (0 = success) that [`run_elevated`] reads back.（中文说明：读取）
pub fn run_helper_action( // 定义公开函数 run_helper_action
    action: &str, // 字段/参数 action
    args: &[String], // 字段/参数 args
    terminate_instance: fn(u32) -> bool, // 字段/参数 terminate_instance
    set_lock_screen: fn(&std::path::Path) -> Result<(), String>, // 字段/参数 set_lock_screen
) -> i32 { // 执行语句
    // 函数 run_helper_action
    match action { // 模式匹配分支
        // 分支匹配
        ACTION_TERMINATE_INSTANCE => match args.first().and_then(|pid| pid.parse::<u32>().ok()) { // 匹配分支处理
            Some(pid) if terminate_instance(pid) => 0, // 构造有值选项
            Some(pid) => { // 构造有值选项
                eprintln!("elevated action '{action}': failed to terminate pid {pid}"); // 输出控制台信息
                1 // 执行语句
            } // 结束代码块
            None => { // 匹配分支处理
                eprintln!("elevated action '{action}': missing or invalid PID"); // 输出控制台信息
                2 // 执行语句
            } // 结束代码块
        }, // 结束代码块
        ACTION_LOCK_SCREEN => match args.first() { // 匹配分支处理
            // 匹配分支
            Some(p) => match set_lock_screen(std::path::Path::new(p)) { // 构造有值选项
                // 匹配分支
                Ok(()) => 0, // 匹配分支
                Err(e) => { // 返回错误结果
                    // 匹配分支
                    eprintln!("elevated action '{action}' failed: {e}"); // 语句
                    1 // 语句
                } // 块结束
            }, // 块结束
            None => { // 匹配分支处理
                // 匹配分支
                eprintln!("elevated action '{action}': missing path argument"); // 语句
                2 // 语句
            } // 块结束
        }, // 块结束
        other => { // 匹配分支处理
            // 匹配分支
            eprintln!("unknown elevated action: {other}"); // 语句
            3 // 语句
        } // 块结束
    } // 块结束
} // 块结束

/// True when this process already has administrator rights. Always `true` on（中文说明）
/// non-Windows platforms (there is nothing to elevate against).（中文说明：窗口）
#[cfg(windows)] // 语句
pub fn is_elevated() -> bool { // 定义公开函数 is_elevated
    // 函数 is_elevated
    use std::ffi::c_void; // 引入依赖
    unsafe { // 不安全代码块
        // 语句
        let mut token: *mut c_void = std::ptr::null_mut(); // 变量 token
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 { // 条件判断
            // 条件分支
            return false; // 返回
        } // 块结束
        let mut elevation: u32 = 0; // 变量 elevation
        let mut ret_len: u32 = 0; // 变量 ret_len
        let ok = GetTokenInformation( // 绑定变量 ok
            // 变量 ok
            token,                                     // 语句
            TOKEN_ELEVATION,                           // 语句
            &mut elevation as *mut u32 as *mut c_void, // 语句
            std::mem::size_of::<u32>() as u32,         // 字段 std
            &mut ret_len,                              // 语句
        ); // 块结束
        CloseHandle(token); // 调用 CloseHandle
        ok != 0 && elevation != 0 // 语句
    } // 块结束
} // 块结束

#[cfg(not(windows))] // 语句
pub fn is_elevated() -> bool { // 定义公开函数 is_elevated
    // 函数 is_elevated
    true // 语句
} // 块结束

/// Relaunch this executable elevated (UAC) to perform `action`, wait for it to（中文说明：等待、表）
/// finish, and report the result. Blocks the calling thread while the elevated（中文说明：读取、加锁）
/// copy runs.（中文说明：复制）
#[cfg(windows)] // 语句
pub fn run_elevated(action: &str, args: &[String]) -> ElevationResult { // 定义公开函数 run_elevated
    // 函数 run_elevated
    use std::ffi::c_void; // 引入依赖
    use std::os::windows::ffi::OsStrExt; // 引入依赖

    let exe = match std::env::current_exe() { // 绑定变量 exe
        // 变量 exe
        Ok(p) => p, // 匹配分支
        Err(e) => return ElevationResult::Failed(format!("无法获取程序路径：{e}")), // 匹配分支
    }; // 块结束

    // Parameter string: `<helper flag> <action> [quoted args...]`.（中文说明：辅助方法）
    let mut params = format!("{} {}", quote(HELPER_FLAG), quote(action)); // 变量 params
    for a in args { // 遍历循环
        // 循环
        params.push(' '); // 语句
        params.push_str(&quote(a)); // 语句
    } // 块结束

    let verb: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect(); // 变量 verb
    let file: Vec<u16> = exe // 变量 file
        .as_os_str() // 语句
        .encode_wide() // 语句
        .chain(std::iter::once(0)) // 语句
        .collect(); // 语句
    let params_w: Vec<u16> = params.encode_utf16().chain(std::iter::once(0)).collect(); // 变量 params_w

    let mut sei: ShellExecuteInfoW = unsafe { std::mem::zeroed() }; // 变量 sei
    sei.cb_size = std::mem::size_of::<ShellExecuteInfoW>() as u32; // 语句
    sei.f_mask = SEE_MASK_NOCLOSEPROCESS; // 语句
    sei.lp_verb = verb.as_ptr(); // 语句
    sei.lp_file = file.as_ptr(); // 语句
    sei.lp_parameters = params_w.as_ptr(); // 语句
    sei.n_show = SW_HIDE; // 语句

    let ok = unsafe { ShellExecuteExW(&mut sei) }; // 变量 ok
    if ok == 0 { // 条件判断
        // 条件分支
        // Read the error immediately after the call (via the std shim so we（中文说明：读取、错误）
        // don't duplicate the `GetLastError` FFI declaration used elsewhere).（中文说明）
        let err = std::io::Error::last_os_error() // 变量 err
            .raw_os_error() // 语句
            .unwrap_or(0); // 语句
                           // 1223 = ERROR_CANCELLED → the user declined the UAC prompt.（中文说明）
        return if err == ERROR_CANCELLED { // 返回结果
            // 返回
            ElevationResult::Cancelled // 语句
        } else { // 否则分支
            // 语句
            ElevationResult::Failed(format!("请求管理员权限失败 (code {err})")) // 调用 Failed
        }; // 块结束
    } // 块结束

    // Wait for the elevated copy and read its exit code.（中文说明：读取、等待）
    let code = unsafe { // 绑定变量 code
        // 变量 code
        let h: *mut c_void = sei.h_process; // 变量 h
        if h.is_null() { // 条件判断
            // 条件分支
            return ElevationResult::Failed("提升权限后未能获取子进程句柄".to_string()); // 返回结果
            // 返回
        } // 块结束
        WaitForSingleObject(h, INFINITE); // 调用 WaitForSingleObject
        let mut code: u32 = 1; // 变量 code
        GetExitCodeProcess(h, &mut code); // 调用 GetExitCodeProcess
        CloseHandle(h); // 调用 CloseHandle
        code // 语句
    }; // 块结束
    if code == 0 { // 条件判断
        // 条件分支
        ElevationResult::Ok // 语句
    } else { // 否则分支
        // 语句
        ElevationResult::Failed(format!("提升权限后执行失败 (code {code})")) // 调用 Failed
    } // 块结束
} // 块结束

#[cfg(not(windows))] // 语句
pub fn run_elevated(_action: &str, _args: &[String]) -> ElevationResult { // 定义公开函数 run_elevated
    // 函数 run_elevated
    ElevationResult::Failed("当前平台不需要或不支持提权".to_string()) // 调用 Failed
} // 块结束

/// Ask Windows for administrator rights and relaunch the full app through the（中文说明：窗口）
/// UAC prompt. Returns `Ok(true)` when a new elevated copy was started,（中文说明：返回、复制）
/// `Ok(false)` when this process is already elevated, and `Err` when the user（中文说明）
/// cancelled or the shell refused to start it.（中文说明：启动、用于）
#[cfg(windows)] // 语句
pub fn relaunch_elevated() -> Result<bool, String> { // 定义公开函数 relaunch_elevated
    use std::os::windows::ffi::OsStrExt; // 引入依赖

    if is_elevated() { // 条件判断
        return Ok(false); // 返回结果
    } // 结束代码块
    let exe = std::env::current_exe().map_err(|error| format!("无法获取程序路径：{error}"))?; // 绑定变量 exe
    let verb: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect(); // 绑定变量 verb
    let file: Vec<u16> = exe // 绑定变量 file
        .as_os_str() // 调用方法 as_os_str
        .encode_wide() // 调用方法 encode_wide
        .chain(std::iter::once(0)) // 调用方法 chain
        .collect(); // 收集为集合
    let parameters = format!("{RELAUNCH_FLAG} {}", std::process::id()); // 绑定变量 parameters
    let parameters: Vec<u16> = parameters // 绑定变量 parameters
        .encode_utf16() // 调用方法 encode_utf16
        .chain(std::iter::once(0)) // 调用方法 chain
        .collect(); // 收集为集合
    let mut sei: ShellExecuteInfoW = unsafe { std::mem::zeroed() }; // 声明可变变量 sei
    sei.cb_size = std::mem::size_of::<ShellExecuteInfoW>() as u32; // 赋值 sei.cb_size
    sei.f_mask = SEE_MASK_NOCLOSEPROCESS; // 赋值 sei.f_mask
    sei.lp_verb = verb.as_ptr(); // 赋值 sei.lp_verb
    sei.lp_file = file.as_ptr(); // 赋值 sei.lp_file
    sei.lp_parameters = parameters.as_ptr(); // 赋值 sei.lp_parameters
    sei.n_show = SW_SHOWNORMAL; // 赋值 sei.n_show

    let ok = unsafe { ShellExecuteExW(&mut sei) }; // 绑定变量 ok
    if ok == 0 { // 条件判断
        let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0); // 绑定变量 err
        return if err == ERROR_CANCELLED { // 返回结果
            Err("已取消管理员授权".to_string()) // 返回错误结果
        } else { // 否则分支
            Err(format!("请求管理员授权失败 (code {err})")) // 返回错误结果
        }; // 结束代码块
    } // 结束代码块
    unsafe { // 不安全代码块
        if !sei.h_process.is_null() { // 条件判断
            CloseHandle(sei.h_process); // 调用 CloseHandle
        } // 结束代码块
    } // 结束代码块
    Ok(true) // 返回成功结果
} // 结束代码块

#[cfg(not(windows))] // 语句
pub fn relaunch_elevated() -> Result<bool, String> { // 定义公开函数 relaunch_elevated
    Ok(false) // 返回成功结果
} // 结束代码块

/// Wait until the pre-elevation process exits so its single-instance mutex is（中文说明：等待）
/// released. Bounded, so a wedged old process cannot block the new one forever.（中文说明：加锁）
#[cfg(windows)] // 语句
pub fn wait_for_relaunch_handoff(pid: u32) { // 定义公开函数 wait_for_relaunch_handoff
    const SYNCHRONIZE: u32 = 0x0010_0000; // 定义常量 SYNCHRONIZE
    const HANDOFF_TIMEOUT_MS: u32 = 10_000; // 定义常量 HANDOFF_TIMEOUT_MS
    unsafe { // 不安全代码块
        let handle = OpenProcess(SYNCHRONIZE, 0, pid); // 绑定变量 handle
        if !handle.is_null() { // 条件判断
            WaitForSingleObject(handle, HANDOFF_TIMEOUT_MS); // 调用 WaitForSingleObject
            CloseHandle(handle); // 调用 CloseHandle
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 语句
pub fn wait_for_relaunch_handoff(_pid: u32) {} // 定义公开函数 wait_for_relaunch_handoff

/// Quote one token for a Windows command line (used to build the helper's（中文说明：构建、用于）
/// parameters, so paths with spaces survive intact).（中文说明：路径）
#[cfg(windows)] // 语句
fn quote(s: &str) -> String { // 定义函数 quote
    // 函数 quote
    if s.is_empty() || s.contains(' ') || s.contains('"') || s.contains('\t') { // 条件判断
        // 条件分支
        format!("\"{}\"", s.replace('"', "\\\"")) // 语句
    } else { // 否则分支
        // 语句
        s.to_string() // 语句
    } // 块结束
} // 块结束

#[cfg(windows)] // 语句
const TOKEN_QUERY: u32 = 0x0008; // 常量 TOKEN_QUERY
#[cfg(windows)] // 语句
const TOKEN_ELEVATION: u32 = 20; // 常量 TOKEN_ELEVATION
#[cfg(windows)] // 语句
const SEE_MASK_NOCLOSEPROCESS: u32 = 0x0000_0040; // 常量 SEE_MASK_NOCLOSEPROCESS
#[cfg(windows)] // 语句
const SW_HIDE: i32 = 0; // 常量 SW_HIDE
const SW_SHOWNORMAL: i32 = 1; // 常量 SW_SHOWNORMAL
#[cfg(windows)] // 语句
const INFINITE: u32 = 0xFFFF_FFFF; // 常量 INFINITE
#[cfg(windows)] // 语句
const ERROR_CANCELLED: i32 = 1223; // 常量 ERROR_CANCELLED

#[cfg(windows)] // 语句
#[repr(C)] // 语句
struct ShellExecuteInfoW { // 定义结构体 ShellExecuteInfoW
    // 结构体 ShellExecuteInfoW
    cb_size: u32,                      // 字段 cb_size
    f_mask: u32,                       // 字段 f_mask
    hwnd: *mut std::ffi::c_void,       // 字段 hwnd
    lp_verb: *const u16,               // 字段 lp_verb
    lp_file: *const u16,               // 字段 lp_file
    lp_parameters: *const u16,         // 字段 lp_parameters
    lp_directory: *const u16,          // 字段 lp_directory
    n_show: i32,                       // 字段 n_show
    h_inst_app: *mut std::ffi::c_void, // 字段 h_inst_app
    lp_id_list: *mut std::ffi::c_void, // 字段 lp_id_list
    lp_class: *const u16,              // 字段 lp_class
    hkey_class: *mut std::ffi::c_void, // 字段 hkey_class
    dw_hot_key: u32,                   // 字段 dw_hot_key
    /// Union `{ hIcon; hMonitor }` in the Win32 header.（中文说明：头部）
    h_icon_or_monitor: *mut std::ffi::c_void, // 字段 h_icon_or_monitor
    h_process: *mut std::ffi::c_void,  // 字段 h_process
} // 块结束

#[cfg(windows)] // 语句
#[link(name = "kernel32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn GetCurrentProcess() -> *mut std::ffi::c_void; // 函数 GetCurrentProcess
    fn OpenProcess( // 定义函数 OpenProcess
        desired_access: u32, // 字段/参数 desired_access
        inherit_handle: i32, // 字段/参数 inherit_handle
        process_id: u32, // 字段/参数 process_id
    ) -> *mut std::ffi::c_void; // 函数 OpenProcess
    fn WaitForSingleObject(h_handle: *mut std::ffi::c_void, ms: u32) -> u32; // 函数 WaitForSingleObject
    fn GetExitCodeProcess(h_process: *mut std::ffi::c_void, code: *mut u32) -> i32; // 函数 GetExitCodeProcess
    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32; // 函数 CloseHandle
} // 块结束

#[cfg(windows)] // 语句
#[link(name = "advapi32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn OpenProcessToken( // 定义函数 OpenProcessToken
        // 函数 OpenProcessToken
        process: *mut std::ffi::c_void,    // 字段 process
        desired_access: u32,               // 字段 desired_access
        token: *mut *mut std::ffi::c_void, // 字段 token
    ) -> i32; // 语句
    fn GetTokenInformation( // 定义函数 GetTokenInformation
        // 函数 GetTokenInformation
        token: *mut std::ffi::c_void, // 字段 token
        info_class: u32,              // 字段 info_class
        info: *mut std::ffi::c_void,  // 字段 info
        info_len: u32,                // 字段 info_len
        ret_len: *mut u32,            // 字段 ret_len
    ) -> i32; // 语句
} // 块结束

#[cfg(windows)] // 语句
#[link(name = "shell32")] // 语句
extern "system" { // 执行语句
    // 语句
    fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32; // 函数 ShellExecuteExW
} // 块结束

#[cfg(test)] // 语句
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    #[test] // 语句
    fn helper_flag_roundtrips() { // 定义函数 helper_flag_roundtrips
        // 函数 helper_flag_roundtrips
        // A normal launch (no flag) must not look like a helper call.（中文说明：辅助方法）
        assert!(HELPER_FLAG.starts_with("--")); // 语句
        assert_eq!(ACTION_LOCK_SCREEN, "lock-screen"); // 语句
        assert!(pending_helper_call(&["app.exe".into(), "--version".into()]).is_none()); // 语句
        let call = pending_helper_call(&[ // 绑定变量 call
            // 变量 call
            "app.exe".into(),          // 语句
            HELPER_FLAG.into(),        // 语句
            ACTION_LOCK_SCREEN.into(), // 语句
            "C:\\pic one.png".into(),  // 语句
        ]); // 块结束
        assert_eq!( // 断言校验结果
            // 语句
            call, // 语句
            Some(( // 构造有值选项
                // 调用 Some
                ACTION_LOCK_SCREEN.to_string(),      // 语句
                vec!["C:\\pic one.png".to_string()]  // 语句
            ))  // 语句
        ); // 块结束
    } // 块结束

    #[test] // 语句
    fn relaunch_handoff_pid_roundtrips() { // 定义函数 relaunch_handoff_pid_roundtrips
        assert_eq!( // 断言校验结果
            pending_relaunch_pid(&["app.exe".into(), RELAUNCH_FLAG.into(), "4242".into()]), // 调用 pending_relaunch_pid
            Some(4242) // 构造有值选项
        ); // 执行语句
        assert!(pending_relaunch_pid(&["app.exe".into()]).is_none()); // 断言校验结果
        assert!(pending_relaunch_pid(&[ // 断言校验结果
            "app.exe".into(), // 执行语句
            RELAUNCH_FLAG.into(), // 执行语句
            "not-a-pid".into() // 执行语句
        ]) // 执行语句
        .is_none()); // 调用方法 is_none
    } // 结束代码块
} // 块结束
