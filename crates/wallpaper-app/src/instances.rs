//! Startup-time coordination for every running copy of the app.（中文说明：复制）
//!
//! Only one copy should keep running. On startup the new process compares its（中文说明：复制）
//! version with every sibling process:
//!
//! * newer than all siblings: terminate them and continue starting;（中文说明）
//! * older than, or equal to, the best sibling: ask that sibling to show its（中文说明）
//!   main window and exit immediately.（中文说明：窗口）
//!
//! A process-wide lock closes the gap between the scan and the first window.（中文说明：关闭、加锁）

const EXE_STEM: &str = "wallpaper-rs"; // 定义常量 EXE_STEM
const STARTUP_ATTEMPTS: usize = 10; // 定义常量 STARTUP_ATTEMPTS
const RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(100); // 定义常量 RETRY_DELAY
const SHOW_REQUEST_PREFIX: &str = "show-main-"; // 定义常量 SHOW_REQUEST_PREFIX
const SHOW_REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(6); // 定义常量 SHOW_REQUEST_TIMEOUT
const SHOW_REQUEST_POLL: std::time::Duration = std::time::Duration::from_millis(50); // 定义常量 SHOW_REQUEST_POLL

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
pub fn claim_single_instance(current_version: &str, show_existing: bool) -> bool { // 定义公开函数 claim_single_instance
    desktop::claim_single_instance(current_version, show_existing) // 字段/参数 desktop
} // 结束代码块

#[cfg(not(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios")))))] // 条件编译属性
pub fn claim_single_instance(current_version: &str, show_existing: bool) -> bool { // 定义公开函数 claim_single_instance
    let _ = (current_version, show_existing); // 绑定变量 _
    true // 布尔常量值
} // 结束代码块

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
pub fn take_show_request() -> bool { // 定义公开函数 take_show_request
    desktop::take_show_request() // 字段/参数 desktop
} // 结束代码块

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
pub fn show_request_pending() -> bool { // 定义公开函数 show_request_pending
    desktop::show_request_pending() // 字段/参数 desktop
} // 结束代码块

#[cfg(not(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios")))))] // 条件编译属性
pub fn show_request_pending() -> bool { // 定义公开函数 show_request_pending
    false // 布尔常量值
} // 结束代码块

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
pub fn acknowledge_show_request() { // 定义公开函数 acknowledge_show_request
    desktop::acknowledge_show_request(); // 字段/参数 desktop
} // 结束代码块

#[cfg(not(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios")))))] // 条件编译属性
pub fn acknowledge_show_request() {} // 定义公开函数 acknowledge_show_request

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
pub fn terminate_instance(pid: u32) -> bool { // 定义公开函数 terminate_instance
    desktop::terminate_instance(pid) // 字段/参数 desktop
} // 结束代码块

#[cfg(not(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios")))))] // 条件编译属性
pub fn terminate_instance(_pid: u32) -> bool { // 定义公开函数 terminate_instance
    false // 布尔常量值
} // 结束代码块

#[cfg(not(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios")))))] // 条件编译属性
pub fn take_show_request() -> bool { // 定义公开函数 take_show_request
    false // 布尔常量值
} // 结束代码块

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
pub fn terminate_other_instances() { // 定义公开函数 terminate_other_instances
    desktop::terminate_other_instances(); // 字段/参数 desktop
} // 结束代码块

#[cfg(not(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios")))))] // 条件编译属性
pub fn terminate_other_instances() {} // 定义公开函数 terminate_other_instances

#[cfg(any(windows, all(unix, not(target_os = "android"), not(target_os = "ios"))))] // 条件编译属性
mod desktop { // 声明子模块 desktop
    use semver::Version; // 引入模块 semver::Version
    use std::io::Read; // 引入模块 std::io::Read
    use std::path::PathBuf; // 引入模块 std::path::PathBuf
    use std::process::{Command, Stdio}; // 引入模块 std::process::
    use std::time::{Duration, Instant}; // 引入模块 std::time::

    use super::{ // 引入模块 super::
        EXE_STEM, RETRY_DELAY, SHOW_REQUEST_POLL, SHOW_REQUEST_PREFIX, SHOW_REQUEST_TIMEOUT, // 构造或分支 EXE_STEM
        STARTUP_ATTEMPTS, // 构造或分支 STARTUP_ATTEMPTS
    }; // 结束代码块

    const VERSION_QUERY_TIMEOUT: Duration = Duration::from_secs(2); // 定义常量 VERSION_QUERY_TIMEOUT

    #[derive(Debug, Clone)] // 派生常用特征实现
    struct RunningCopy { // 定义结构体 RunningCopy
        pid: u32, // 字段/参数 pid
        version: Option<Version>, // 字段/参数 version
    } // 结束代码块

    enum PeerOutcome { // 定义枚举 PeerOutcome
        Handled, // 构造或分支 Handled
        Retry, // 构造或分支 Retry
        GiveUp, // 构造或分支 GiveUp
    } // 结束代码块

    struct ProcessEntry { // 定义结构体 ProcessEntry
        pid: u32, // 字段/参数 pid
        name: String, // 字段/参数 name
        path: Option<PathBuf>, // 字段/参数 path
    } // 结束代码块

    fn looks_like_our_build(exe_name: &str) -> bool { // 定义函数 looks_like_our_build
        let base = exe_name // 绑定变量 base
            .rsplit(['/', '\\']) // 调用方法 rsplit
            .next() // 调用方法 next
            .unwrap_or(exe_name) // 调用方法 unwrap_or
            .to_ascii_lowercase(); // 调用方法 to_ascii_lowercase
        let stem = base.strip_suffix(".exe").unwrap_or(&base); // 绑定变量 stem
        stem.starts_with(EXE_STEM) || stem.starts_with("wallpaper_rs") // 执行语句
    } // 结束代码块

    pub fn claim_single_instance(current_version: &str, show_existing: bool) -> bool { // 定义公开函数 claim_single_instance
        let Some(current) = Version::parse(current_version.trim()).ok() else { // 绑定变量 Some
            return true; // 返回结果
        }; // 结束代码块
        let self_pid = std::process::id(); // 绑定变量 self_pid

        for _ in 0..STARTUP_ATTEMPTS { // 遍历循环
            let copies = running_copies(self_pid); // 绑定变量 copies
            if copies.is_empty() { // 条件判断
                if platform::acquire_lock() { // 条件判断
                    return true; // 返回结果
                } // 结束代码块
                std::thread::sleep(RETRY_DELAY); // 字段/参数 std
                continue; // 跳过本轮继续循环
            } // 结束代码块

            let best = best_copy(&copies).expect("copies is not empty"); // 绑定变量 best
            if current_is_newer(&current, best) { // 条件判断
                let survivors = terminate_copies(&copies); // 绑定变量 survivors
                if let Some(survivor) = best_copy(&survivors) { // 模式匹配条件分支
                    match forward_or_recover(survivor, &current, show_existing) { // 模式匹配分支
                        PeerOutcome::Retry => continue, // 匹配分支处理
                        PeerOutcome::Handled | PeerOutcome::GiveUp => return false, // 匹配分支处理
                    } // 结束代码块
                } // 结束代码块
                continue; // 跳过本轮继续循环
            } // 结束代码块

            if best.version.as_ref() == Some(&current) && platform::acquire_lock() { // 条件判断
                let survivors = terminate_copies(&copies); // 绑定变量 survivors
                if let Some(survivor) = best_copy(&survivors) { // 模式匹配条件分支
                    match forward_or_recover(survivor, &current, show_existing) { // 模式匹配分支
                        PeerOutcome::Retry => continue, // 匹配分支处理
                        PeerOutcome::Handled | PeerOutcome::GiveUp => return false, // 匹配分支处理
                    } // 结束代码块
                } // 结束代码块
                return true; // 返回结果
            } // 结束代码块

            match forward_or_recover(best, &current, show_existing) { // 模式匹配分支
                PeerOutcome::Retry => continue, // 匹配分支处理
                PeerOutcome::Handled | PeerOutcome::GiveUp => { // 匹配分支处理
                    for copy in &copies { // 遍历循环
                        if copy.pid != best.pid { // 条件判断
                            let _ = platform::terminate(copy.pid); // 绑定变量 _
                        } // 结束代码块
                    } // 结束代码块
                    return false; // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        if let Some(best) = best_copy(&running_copies(self_pid)) { // 模式匹配条件分支
            forward_to(best, show_existing); // 调用 forward_to
        } // 结束代码块
        false // 布尔常量值
    } // 结束代码块

    pub fn terminate_other_instances() { // 定义公开函数 terminate_other_instances
        let self_pid = std::process::id(); // 绑定变量 self_pid
        for entry in process_entries() { // 遍历循环
            if entry.pid != self_pid && looks_like_our_build(&entry.name) { // 条件判断
                let _ = platform::terminate(entry.pid); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn take_show_request() -> bool { // 定义公开函数 take_show_request
        let path = show_request_path(std::process::id()); // 绑定变量 path
        if !path.is_file() { // 条件判断
            return false; // 返回结果
        } // 结束代码块
        let _ = std::fs::remove_file(&path); // 绑定变量 _
        true // 布尔常量值
    } // 结束代码块

    pub fn show_request_pending() -> bool { // 定义公开函数 show_request_pending
        show_request_path(std::process::id()).is_file() // 调用 show_request_path
    } // 结束代码块

    pub fn acknowledge_show_request() { // 定义公开函数 acknowledge_show_request
        let path = show_ack_path(std::process::id()); // 绑定变量 path
        if let Some(dir) = path.parent() { // 模式匹配条件分支
            let _ = std::fs::create_dir_all(dir); // 绑定变量 _
        } // 结束代码块
        let _ = std::fs::write(path, format!("pid={}\n", std::process::id())); // 绑定变量 _
    } // 结束代码块

    pub fn terminate_instance(pid: u32) -> bool { // 定义公开函数 terminate_instance
        platform::terminate(pid) // 字段/参数 platform
    } // 结束代码块

    fn running_copies(self_pid: u32) -> Vec<RunningCopy> { // 定义函数 running_copies
        process_entries() // 调用 process_entries
            .into_iter() // 调用方法 into_iter
            .filter(|entry| entry.pid != self_pid && looks_like_our_build(&entry.name)) // 按条件过滤
            .map(|entry| RunningCopy { // 映射转换值
                pid: entry.pid, // 字段/参数 pid
                version: entry.path.as_deref().and_then(query_version), // 字段/参数 version
            }) // 结束代码块
            .collect() // 收集为集合
    } // 结束代码块

    fn terminate_copies(copies: &[RunningCopy]) -> Vec<RunningCopy> { // 定义函数 terminate_copies
        copies // 执行语句
            .iter() // 调用方法 iter
            .filter(|copy| !platform::terminate(copy.pid)) // 按条件过滤
            .cloned() // 调用方法 cloned
            .collect() // 收集为集合
    } // 结束代码块

    fn current_is_newer(current: &Version, best: &RunningCopy) -> bool { // 定义函数 current_is_newer
        best.version // 执行语句
            .as_ref() // 调用方法 as_ref
            .is_some_and(|version| current > version) // 调用方法 is_some_and
    } // 结束代码块

    fn current_can_replace(current: &Version, copy: &RunningCopy) -> bool { // 定义函数 current_can_replace
        copy.version // 执行语句
            .as_ref() // 调用方法 as_ref
            .is_some_and(|version| current >= version) // 调用方法 is_some_and
    } // 结束代码块

    fn best_copy(copies: &[RunningCopy]) -> Option<&RunningCopy> { // 定义函数 best_copy
        copies.iter().reduce(|best, next| { // 执行语句
            if copy_precedes(next, best) { // 条件判断
                next // 执行语句
            } else { // 否则分支
                best // 执行语句
            } // 结束代码块
        }) // 结束代码块
    } // 结束代码块

    fn copy_precedes(left: &RunningCopy, right: &RunningCopy) -> bool { // 定义函数 copy_precedes
        match (&left.version, &right.version) { // 模式匹配分支
            (None, None) => left.pid < right.pid, // 匹配分支处理
            (None, Some(_)) => true, // 匹配分支处理
            (Some(_), None) => false, // 匹配分支处理
            (Some(a), Some(b)) => a > b || (a == b && left.pid < right.pid), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn forward_or_recover( // 定义函数 forward_or_recover
        copy: &RunningCopy, // 字段/参数 copy
        current: &Version, // 字段/参数 current
        show_existing: bool, // 字段/参数 show_existing
    ) -> PeerOutcome { // 执行语句
        let forwarded = forward_to(copy, show_existing); // 绑定变量 forwarded
        if forwarded == Some(true) { // 条件判断
            return PeerOutcome::Handled; // 返回结果
        } // 结束代码块
        if !show_existing || forwarded.is_none() || !current_can_replace(current, copy) { // 条件判断
            return PeerOutcome::GiveUp; // 返回结果
        } // 结束代码块

        crate::report_api::note("单实例：旧实例未响应，尝试结束并接管"); // 字段/参数 crate
        if terminate_with_fallback(copy.pid) { // 条件判断
            PeerOutcome::Retry // 执行语句
        } else { // 否则分支
            crate::report_api::note("单实例：旧实例无法结束，本次启动取消"); // 字段/参数 crate
            PeerOutcome::GiveUp // 执行语句
        } // 结束代码块
    } // 结束代码块

    /// Ask the running copy to show its window. `Some(true)` means its UI thread（中文说明：复制、线程）
    /// acknowledged the request, `Some(false)` means the acknowledgement timed（中文说明：请求）
    /// out, and `None` means we could not create the request at all (so the peer（中文说明：创建、请求）
    /// must not be killed).（中文说明）
    fn forward_to(copy: &RunningCopy, show_existing: bool) -> Option<bool> { // 定义函数 forward_to
        if !show_existing { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        #[cfg(windows)] // 条件编译属性
        platform::allow_foreground(copy.pid); // 字段/参数 platform
        let ack = show_ack_path(copy.pid); // 绑定变量 ack
        let request = show_request_path(copy.pid); // 绑定变量 request
        request_show(copy.pid).ok()?; // 调用 request_show

        let deadline = Instant::now() + SHOW_REQUEST_TIMEOUT; // 绑定变量 deadline
        while Instant::now() < deadline { // 条件循环
            if ack.is_file() { // 条件判断
                let _ = std::fs::remove_file(&ack); // 绑定变量 _
                return Some(true); // 返回结果
            } // 结束代码块
            std::thread::sleep(SHOW_REQUEST_POLL); // 字段/参数 std
        } // 结束代码块
        let _ = std::fs::remove_file(&request); // 绑定变量 _
        Some(false) // 构造有值选项
    } // 结束代码块

    fn terminate_with_fallback(pid: u32) -> bool { // 定义函数 terminate_with_fallback
        if platform::terminate(pid) { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            if !wp_infra_platform::platform::elevate::is_elevated() // 条件判断
                && matches!( // 执行语句
                    wp_infra_platform::platform::elevate::run_elevated( // 字段/参数 wp_infra_platform
                        wp_infra_platform::platform::elevate::ACTION_TERMINATE_INSTANCE, // 字段/参数 wp_infra_platform
                        &[pid.to_string()], // 执行语句
                    ), // 结束代码块
                    wp_infra_platform::platform::elevate::ElevationResult::Ok // 字段/参数 wp_infra_platform
                ) // 结束代码块
            { // 开始代码块
                return true; // 返回结果
            } // 结束代码块
        } // 结束代码块
        false // 布尔常量值
    } // 结束代码块

    fn show_request_path(pid: u32) -> PathBuf { // 定义函数 show_request_path
        wp_domain::config::config_dir() // 字段/参数 wp_domain
            .join(format!("{SHOW_REQUEST_PREFIX}{pid}.request")) // 调用方法 join
    } // 结束代码块

    fn show_ack_path(pid: u32) -> PathBuf { // 定义函数 show_ack_path
        wp_domain::config::config_dir().join(format!("{SHOW_REQUEST_PREFIX}{pid}.ack")) // 字段/参数 wp_domain
    } // 结束代码块

    fn request_show(pid: u32) -> std::io::Result<()> { // 定义函数 request_show
        let target = show_request_path(pid); // 绑定变量 target
        let _ = std::fs::remove_file(show_ack_path(pid)); // 绑定变量 _
        let dir = target // 绑定变量 dir
            .parent() // 调用方法 parent
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "no parent"))?; // 错误处理与转换
        std::fs::create_dir_all(dir)?; // 字段/参数 std
        let temp = dir.join(format!( // 绑定变量 temp
            ".{SHOW_REQUEST_PREFIX}{pid}-{}.tmp", // 执行语句
            std::process::id() // 字段/参数 std
        )); // 执行语句
        std::fs::write( // 字段/参数 std
            &temp, // 执行语句
            format!("target_pid={pid}\nrequested_by={}\n", std::process::id()), // 格式化字符串
        )?; // 错误向上传播
        let _ = std::fs::remove_file(&target); // 绑定变量 _
        std::fs::rename(&temp, &target) // 字段/参数 std
    } // 结束代码块

    fn parse_version_output(output: &str) -> Option<Version> { // 定义函数 parse_version_output
        output // 执行语句
            .split_whitespace() // 调用方法 split_whitespace
            .filter_map(|part| Version::parse(part).ok()) // 调用方法 filter_map
            .last() // 调用方法 last
    } // 结束代码块

    fn query_version(path: &std::path::Path) -> Option<Version> { // 定义函数 query_version
        let mut command = Command::new(path); // 声明可变变量 command
        command // 执行语句
            .arg("--version") // 调用方法 arg
            .stdin(Stdio::null()) // 调用方法 stdin
            .stdout(Stdio::piped()) // 调用方法 stdout
            .stderr(Stdio::null()); // 调用方法 stderr
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
            command.creation_flags(0x0800_0000); // 执行语句
        } // 结束代码块

        let mut child = command.spawn().ok()?; // 声明可变变量 child
        let deadline = Instant::now() + VERSION_QUERY_TIMEOUT; // 绑定变量 deadline
        loop { // 持续循环
            match child.try_wait() { // 模式匹配分支
                Ok(Some(_)) => { // 返回成功结果
                    let mut output = String::new(); // 声明可变变量 output
                    child.stdout.take()?.read_to_string(&mut output).ok()?; // 错误向上传播
                    return parse_version_output(&output); // 返回结果
                } // 结束代码块
                Ok(None) if Instant::now() < deadline => { // 返回成功结果
                    std::thread::sleep(Duration::from_millis(10)); // 字段/参数 std
                } // 结束代码块
                _ => { // 匹配分支处理
                    let _ = child.kill(); // 绑定变量 _
                    let _ = child.wait(); // 绑定变量 _
                    return None; // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    fn process_entries() -> Vec<ProcessEntry> { // 定义函数 process_entries
        windows::process_entries() // 字段/参数 windows
    } // 结束代码块

    #[cfg(all(unix, not(target_os = "android"), not(target_os = "ios")))] // 条件编译属性
    fn process_entries() -> Vec<ProcessEntry> { // 定义函数 process_entries
        unix::process_entries() // 字段/参数 unix
    } // 结束代码块

    #[cfg(all(unix, not(target_os = "android"), not(target_os = "ios")))] // 条件编译属性
    use unix as platform; // 引入模块 unix as platform
    #[cfg(windows)] // 条件编译属性
    use windows as platform; // 引入模块 windows as platform

    #[cfg(windows)] // 条件编译属性
    mod windows { // 声明子模块 windows
        use std::ffi::{c_void, OsString}; // 引入模块 std::ffi::
        use std::os::windows::ffi::OsStringExt; // 引入模块 std::os::windows::ffi::OsStringExt
        use std::path::PathBuf; // 引入模块 std::path::PathBuf
        use std::sync::Mutex; // 引入模块 std::sync::Mutex

        use super::ProcessEntry; // 引入模块 super::ProcessEntry

        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000; // 定义常量 PROCESS_QUERY_LIMITED_INFORMATION
        const PROCESS_TERMINATE: u32 = 0x0001; // 定义常量 PROCESS_TERMINATE
        const SYNCHRONIZE: u32 = 0x0010_0000; // 定义常量 SYNCHRONIZE
        const WAIT_TIMEOUT: u32 = 258; // 定义常量 WAIT_TIMEOUT
        const ERROR_ALREADY_EXISTS: u32 = 183; // 定义常量 ERROR_ALREADY_EXISTS
        const ERROR_INVALID_PARAMETER: u32 = 87; // 定义常量 ERROR_INVALID_PARAMETER
        const INSTANCE_MUTEX: &str = "Local\\wallpaper-rs-single-instance-v1"; // 定义常量 INSTANCE_MUTEX

        pub fn allow_foreground(pid: u32) { // 定义公开函数 allow_foreground
            unsafe { // 不安全代码块
                AllowSetForegroundWindow(pid); // 调用 AllowSetForegroundWindow
            } // 结束代码块
        } // 结束代码块

        pub fn process_entries() -> Vec<ProcessEntry> { // 定义公开函数 process_entries
            let mut entries = Vec::new(); // 声明可变变量 entries
            wp_engine_wallpaper::wallpaper::for_each_running_process(|name, pid| { // 字段/参数 wp_engine_wallpaper
                let path = if super::looks_like_our_build(name) { // 绑定变量 path
                    full_image_path(pid) // 调用 full_image_path
                } else { // 否则分支
                    None // 空选项值
                }; // 结束代码块
                entries.push(ProcessEntry { // 执行语句
                    pid, // 传入或列举 pid
                    name: name.to_string(), // 字段/参数 name
                    path, // 传入或列举 path
                }); // 结束代码块
            }); // 结束代码块
            entries // 执行语句
        } // 结束代码块

        pub fn acquire_lock() -> bool { // 定义公开函数 acquire_lock
            static HELD: Mutex<Option<isize>> = Mutex::new(None); // 定义静态变量 HELD
            let mut held = match HELD.lock() { // 声明可变变量 held
                Ok(guard) => guard, // 返回成功结果
                Err(poisoned) => poisoned.into_inner(), // 返回错误结果
            }; // 结束代码块
            if held.is_some() { // 条件判断
                return true; // 返回结果
            } // 结束代码块

            let name = wide(INSTANCE_MUTEX); // 绑定变量 name
            unsafe { // 不安全代码块
                SetLastError(0); // 调用 SetLastError
                let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr()); // 绑定变量 handle
                if handle.is_null() { // 条件判断
                    return false; // 返回结果
                } // 结束代码块
                if GetLastError() == ERROR_ALREADY_EXISTS as i32 { // 条件判断
                    CloseHandle(handle); // 调用 CloseHandle
                    return false; // 返回结果
                } // 结束代码块
                *held = Some(handle as isize); // 赋值 *held
            } // 结束代码块
            true // 布尔常量值
        } // 结束代码块

        pub fn terminate(pid: u32) -> bool { // 定义公开函数 terminate
            unsafe { // 不安全代码块
                let handle = OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, pid); // 绑定变量 handle
                if handle.is_null() { // 条件判断
                    return !process_alive(pid); // 返回结果
                } // 结束代码块
                if TerminateProcess(handle, 1) != 0 { // 条件判断
                    WaitForSingleObject(handle, 3000); // 调用 WaitForSingleObject
                } // 结束代码块
                CloseHandle(handle); // 调用 CloseHandle
                !process_alive(pid) // 执行语句
            } // 结束代码块
        } // 结束代码块

        fn process_alive(pid: u32) -> bool { // 定义函数 process_alive
            unsafe { // 不安全代码块
                let handle = OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid); // 绑定变量 handle
                if handle.is_null() { // 条件判断
                    // Access denied still means the process exists. Treating it（中文说明）
                    // as dead made terminate() report success without killing（中文说明：端口）
                    // an elevated / otherwise protected stale instance.（中文说明）
                    return process_open_error_means_alive(GetLastError()); // 返回结果
                } // 结束代码块
                let wait = WaitForSingleObject(handle, 0); // 绑定变量 wait
                CloseHandle(handle); // 调用 CloseHandle
                wait == WAIT_TIMEOUT // 执行语句
            } // 结束代码块
        } // 结束代码块

        fn process_open_error_means_alive(error: i32) -> bool { // 定义函数 process_open_error_means_alive
            error as u32 != ERROR_INVALID_PARAMETER // 执行语句
        } // 结束代码块

        fn full_image_path(pid: u32) -> Option<PathBuf> { // 定义函数 full_image_path
            unsafe { // 不安全代码块
                let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid); // 绑定变量 handle
                if handle.is_null() { // 条件判断
                    return None; // 返回结果
                } // 结束代码块
                let mut buffer = vec![0u16; 32_768]; // 声明可变变量 buffer
                let mut len = buffer.len() as u32; // 声明可变变量 len
                let ok = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut len); // 绑定变量 ok
                CloseHandle(handle); // 调用 CloseHandle
                if ok == 0 { // 条件判断
                    return None; // 返回结果
                } // 结束代码块
                buffer.truncate(len as usize); // 执行语句
                Some(PathBuf::from(OsString::from_wide(&buffer))) // 构造有值选项
            } // 结束代码块
        } // 结束代码块

        fn wide(value: &str) -> Vec<u16> { // 定义函数 wide
            value.encode_utf16().chain(std::iter::once(0)).collect() // 执行语句
        } // 结束代码块

        #[link(name = "kernel32")] // 编译属性配置
        extern "system" { // 执行语句
            fn OpenProcess(desired_access: u32, inherit_handle: i32, pid: u32) -> *mut c_void; // 定义函数 OpenProcess
            fn QueryFullProcessImageNameW( // 定义函数 QueryFullProcessImageNameW
                process: *mut c_void, // 字段/参数 process
                flags: u32, // 字段/参数 flags
                exe_name: *mut u16, // 字段/参数 exe_name
                size: *mut u32, // 字段/参数 size
            ) -> i32; // 执行语句
            fn TerminateProcess(process: *mut c_void, exit_code: u32) -> i32; // 定义函数 TerminateProcess
            fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32; // 定义函数 WaitForSingleObject
            fn CreateMutexW( // 定义函数 CreateMutexW
                attributes: *const c_void, // 字段/参数 attributes
                initial_owner: i32, // 字段/参数 initial_owner
                name: *const u16, // 字段/参数 name
            ) -> *mut c_void; // 执行语句
            fn CloseHandle(handle: *mut c_void) -> i32; // 定义函数 CloseHandle
            fn GetLastError() -> i32; // 定义函数 GetLastError
            fn SetLastError(error: u32); // 定义函数 SetLastError
        } // 结束代码块

        #[link(name = "user32")] // 编译属性配置
        extern "system" { // 执行语句
            fn AllowSetForegroundWindow(pid: u32) -> i32; // 定义函数 AllowSetForegroundWindow
        } // 结束代码块

        #[cfg(test)] // 仅测试环境编译
        mod tests { // 声明子模块 tests
            use super::process_open_error_means_alive; // 引入模块 super::process_open_error_means_alive

            #[test] // 单元测试用例标记
            fn access_denied_is_not_death() { // 定义函数 access_denied_is_not_death
                assert!(process_open_error_means_alive(5)); // ERROR_ACCESS_DENIED（断言校验结果）
                assert!(!process_open_error_means_alive(87)); // ERROR_INVALID_PARAMETER（断言校验结果）
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[cfg(all(unix, not(target_os = "android"), not(target_os = "ios")))] // 条件编译属性
    mod unix { // 声明子模块 unix
        use std::fs::{File, OpenOptions}; // 引入模块 std::fs::
        use std::os::unix::io::AsRawFd; // 引入模块 std::os::unix::io::AsRawFd
        use std::sync::Mutex; // 引入模块 std::sync::Mutex
        use std::time::{Duration, Instant}; // 引入模块 std::time::

        use super::ProcessEntry; // 引入模块 super::ProcessEntry

        const LOCK_EX: i32 = 2; // 定义常量 LOCK_EX
        const LOCK_NB: i32 = 4; // 定义常量 LOCK_NB
        const SIGKILL: i32 = 9; // 定义常量 SIGKILL
        const SIGTERM: i32 = 15; // 定义常量 SIGTERM

        pub fn process_entries() -> Vec<ProcessEntry> { // 定义公开函数 process_entries
            #[cfg(target_os = "macos")] // 条件编译属性
            { // 开始代码块
                macos_process_entries() // 调用 macos_process_entries
            } // 结束代码块
            #[cfg(not(target_os = "macos"))] // 条件编译属性
            { // 开始代码块
                procfs_process_entries() // 调用 procfs_process_entries
            } // 结束代码块
        } // 结束代码块

        pub fn acquire_lock() -> bool { // 定义公开函数 acquire_lock
            static HELD: Mutex<Option<File>> = Mutex::new(None); // 定义静态变量 HELD
            let mut held = match HELD.lock() { // 声明可变变量 held
                Ok(guard) => guard, // 返回成功结果
                Err(poisoned) => poisoned.into_inner(), // 返回错误结果
            }; // 结束代码块
            if held.is_some() { // 条件判断
                return true; // 返回结果
            } // 结束代码块

            let path = std::env::temp_dir().join("wallpaper-rs-single-instance.lock"); // 绑定变量 path
            let Ok(file) = OpenOptions::new() // 绑定变量 Ok
                .create(true) // 调用方法 create
                .read(true) // 调用方法 read
                .write(true) // 调用方法 write
                .open(path) // 调用方法 open
            else { // 否则分支
                return false; // 返回结果
            }; // 结束代码块
            let locked = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) } == 0; // 绑定变量 locked
            if locked { // 条件判断
                *held = Some(file); // 赋值 *held
            } // 结束代码块
            locked // 执行语句
        } // 结束代码块

        pub fn terminate(pid: u32) -> bool { // 定义公开函数 terminate
            if !process_alive(pid) { // 条件判断
                return true; // 返回结果
            } // 结束代码块
            unsafe { // 不安全代码块
                kill(pid as i32, SIGTERM); // 调用 kill
            } // 结束代码块
            if wait_until_gone(pid, Duration::from_millis(1500)) { // 条件判断
                return true; // 返回结果
            } // 结束代码块
            unsafe { // 不安全代码块
                kill(pid as i32, SIGKILL); // 调用 kill
            } // 结束代码块
            wait_until_gone(pid, Duration::from_millis(1500)) // 调用 wait_until_gone
        } // 结束代码块

        fn wait_until_gone(pid: u32, timeout: Duration) -> bool { // 定义函数 wait_until_gone
            let deadline = Instant::now() + timeout; // 绑定变量 deadline
            while Instant::now() < deadline { // 条件循环
                if !process_alive(pid) { // 条件判断
                    return true; // 返回结果
                } // 结束代码块
                std::thread::sleep(Duration::from_millis(25)); // 字段/参数 std
            } // 结束代码块
            !process_alive(pid) // 执行语句
        } // 结束代码块

        fn process_alive(pid: u32) -> bool { // 定义函数 process_alive
            let result = unsafe { kill(pid as i32, 0) }; // 绑定变量 result
            result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(1) // 执行语句
        } // 结束代码块

        #[cfg(target_os = "macos")] // 条件编译属性
        fn macos_process_entries() -> Vec<ProcessEntry> { // 定义函数 macos_process_entries
            use std::path::PathBuf; // 引入模块 std::path::PathBuf

            let Ok(output) = std::process::Command::new("ps") // 绑定变量 Ok
                .args(["-axo", "pid=,comm="]) // 调用方法 args
                .output() // 调用方法 output
            else { // 否则分支
                return Vec::new(); // 返回结果
            }; // 结束代码块
            String::from_utf8_lossy(&output.stdout) // 执行语句
                .lines() // 调用方法 lines
                .filter_map(|line| { // 调用方法 filter_map
                    let (pid, command) = line.trim().split_once(char::is_whitespace)?; // 解构绑定变量
                    let pid = pid.parse().ok()?; // 绑定变量 pid
                    let path = PathBuf::from(command.trim()); // 绑定变量 path
                    let name = path // 绑定变量 name
                        .file_name() // 调用方法 file_name
                        .map(|name| name.to_string_lossy().into_owned()) // 映射转换值
                        .unwrap_or_else(|| command.trim().to_string()); // 调用方法 unwrap_or_else
                    Some(ProcessEntry { // 构造有值选项
                        pid, // 传入或列举 pid
                        name, // 传入或列举 name
                        path: Some(path), // 字段/参数 path
                    }) // 结束代码块
                }) // 结束代码块
                .collect() // 收集为集合
        } // 结束代码块

        #[cfg(not(target_os = "macos"))] // 条件编译属性
        fn procfs_process_entries() -> Vec<ProcessEntry> { // 定义函数 procfs_process_entries
            let Ok(entries) = std::fs::read_dir("/proc") else { // 绑定变量 Ok
                return Vec::new(); // 返回结果
            }; // 结束代码块
            entries // 执行语句
                .filter_map(Result::ok) // 调用方法 filter_map
                .filter_map(|entry| { // 调用方法 filter_map
                    let pid = entry.file_name().to_string_lossy().parse().ok()?; // 绑定变量 pid
                    let dir = entry.path(); // 绑定变量 dir
                    let path = std::fs::read_link(dir.join("exe")).ok(); // 绑定变量 path
                    let name = path // 绑定变量 name
                        .as_ref() // 调用方法 as_ref
                        .and_then(|path| path.file_name()) // 映射转换值
                        .map(|name| name.to_string_lossy().into_owned()) // 映射转换值
                        .or_else(|| std::fs::read_to_string(dir.join("comm")).ok()) // 调用方法 or_else
                        .map(|name| name.trim().to_string())?; // 映射转换值
                    Some(ProcessEntry { pid, name, path }) // 构造有值选项
                }) // 结束代码块
                .collect() // 收集为集合
        } // 结束代码块

        extern "C" { // 执行语句
            fn flock(fd: i32, operation: i32) -> i32; // 定义函数 flock
            fn kill(pid: i32, signal: i32) -> i32; // 定义函数 kill
        } // 结束代码块
    } // 结束代码块

    #[cfg(test)] // 仅测试环境编译
    mod tests { // 声明子模块 tests
        use super::{ // 引入模块 super::
            best_copy, copy_precedes, current_can_replace, current_is_newer, parse_version_output, // 执行语句
            RunningCopy, // 构造或分支 RunningCopy
        }; // 结束代码块
        use semver::Version; // 引入模块 semver::Version

        fn copy(pid: u32, version: &str) -> RunningCopy { // 定义函数 copy
            RunningCopy { // 构造或分支 RunningCopy
                pid, // 传入或列举 pid
                version: Some(Version::parse(version).unwrap()), // 字段/参数 version
            } // 结束代码块
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn parses_version_from_cli_output() { // 定义函数 parses_version_from_cli_output
            assert_eq!( // 断言校验结果
                parse_version_output("wallpaper-rs 0.14.13\r\n"), // 调用 parse_version_output
                Some(Version::new(0, 14, 13)) // 构造有值选项
            ); // 执行语句
            assert_eq!(parse_version_output("not a version"), None); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn newer_current_replaces_older_instances() { // 定义函数 newer_current_replaces_older_instances
            let current = Version::new(0, 15, 0); // 绑定变量 current
            let running = copy(10, "0.14.13"); // 绑定变量 running
            assert!(current_is_newer(&current, &running)); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn equal_version_never_replaces_running_instance() { // 定义函数 equal_version_never_replaces_running_instance
            let current = Version::new(0, 14, 13); // 绑定变量 current
            let running = copy(10, "0.14.13"); // 绑定变量 running
            assert!(!current_is_newer(&current, &running)); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn older_current_never_replaces_newer_instance() { // 定义函数 older_current_never_replaces_newer_instance
            let current = Version::new(0, 14, 12); // 绑定变量 current
            let running = copy(10, "0.14.13"); // 绑定变量 running
            assert!(!current_is_newer(&current, &running)); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn unresponsive_equal_version_instance_can_be_replaced() { // 定义函数 unresponsive_equal_version_instance_can_be_replaced
            let current = Version::new(0, 14, 13); // 绑定变量 current
            let running = copy(10, "0.14.13"); // 绑定变量 running
            assert!(current_can_replace(&current, &running)); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn unresponsive_newer_instance_is_not_replaced() { // 定义函数 unresponsive_newer_instance_is_not_replaced
            let current = Version::new(0, 14, 12); // 绑定变量 current
            let running = copy(10, "0.14.13"); // 绑定变量 running
            assert!(!current_can_replace(&current, &running)); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn unknown_running_version_is_not_killed() { // 定义函数 unknown_running_version_is_not_killed
            let current = Version::new(99, 0, 0); // 绑定变量 current
            let running = RunningCopy { // 绑定变量 running
                pid: 10, // 字段/参数 pid
                version: None, // 字段/参数 version
            }; // 结束代码块
            assert!(!current_is_newer(&current, &running)); // 断言校验结果
            assert!(!current_can_replace(&current, &running)); // 断言校验结果
        } // 结束代码块

        #[test] // 单元测试用例标记
        fn best_copy_prefers_highest_version_then_lowest_pid() { // 定义函数 best_copy_prefers_highest_version_then_lowest_pid
            let copies = vec![ // 绑定变量 copies
                copy(30, "0.14.12"), // 调用 copy
                copy(20, "0.14.13"), // 调用 copy
                copy(10, "0.14.13"), // 调用 copy
            ]; // 执行语句
            assert_eq!(best_copy(&copies).unwrap().pid, 10); // 断言校验结果
            assert!(copy_precedes(&copy(10, "0.15.0"), &copy(5, "0.14.99"))); // 断言校验结果
            assert!(copy_precedes( // 断言校验结果
                &RunningCopy { // 执行语句
                    pid: 10, // 字段/参数 pid
                    version: None, // 字段/参数 version
                }, // 结束代码块
                &copy(5, "99.0.0") // 执行语句
            )); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
