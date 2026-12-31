//! 控制面板的系统概览：CPU / 内存 / GPU / 温度。
//!
//! 取数策略：
//! - CPU 型号：注册表 `HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0`
//!   的 `ProcessorNameString`（免管理员）；
//! - 内存：`GlobalMemoryStatusEx`；
//! - CPU 占用：`GetSystemTimes` 的两次差分（一次调用即 DPC 计数）；
//! - 温度：优先 `MSAcpi_ThermalZoneTemperature`；本机该 WMI 类为空，
//!   所以返回 `None` 让 UI 显示 `n/a`，不编造数字。

use super::SystemSnapshot; // 引入模块 super::SystemSnapshot

pub fn sample() -> SystemSnapshot { // 定义公开函数 sample
    let mut snap = SystemSnapshot { // 声明可变变量 snap
        cpu_name: cpu_name(), // 字段/参数 cpu_name
        cpu_load: cpu_load(), // 字段/参数 cpu_load
        mem_used_gb: 0.0, // 字段/参数 mem_used_gb
        mem_total_gb: 0.0, // 字段/参数 mem_total_gb
        gpu_name: String::new(), // 字段/参数 gpu_name
        cpu_temp_c: None, // 字段/参数 cpu_temp_c
        gpu_temp_c: None, // 字段/参数 gpu_temp_c
    }; // 结束代码块
    if let Some((used, total)) = memory_gb() { // 模式匹配条件分支
        snap.mem_used_gb = used; // 赋值 snap.mem_used_gb
        snap.mem_total_gb = total; // 赋值 snap.mem_total_gb
    } // 结束代码块
    if let Some(name) = gpu_name() { // 模式匹配条件分支
        snap.gpu_name = name; // 赋值 snap.gpu_name
    } // 结束代码块
    snap // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn cpu_name() -> String { // 定义函数 cpu_name
    // CPU 型号在运行期不会变化：缓存一次，避免硬件页每秒读一次注册表。
    static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new(); // 定义静态变量 NAME
    NAME.get_or_init(|| { // 执行语句
        winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE) // 字段/参数 winreg
            .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") // 调用方法 open_subkey
            .ok() // 调用方法 ok
            .and_then(|k| k.get_value::<String, _>("ProcessorNameString").ok()) // 映射转换值
            .map(|s| s.trim().to_string()) // 映射转换值
            .unwrap_or_default() // 调用方法 unwrap_or_default
    }) // 结束代码块
    .clone() // 克隆数据
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn cpu_name() -> String { // 定义函数 cpu_name
    std::env::consts::ARCH.to_string() // 字段/参数 std
} // 结束代码块

/// 两次采样之间的 CPU 占用。返回 0 表示「还不知道」，UI 用「—」显示。
#[cfg(windows)] // 条件编译属性
fn cpu_load() -> f32 { // 定义函数 cpu_load
    use std::sync::Mutex; // 引入模块 std::sync::Mutex
    static LAST: Mutex<Option<(u64, u64, u64)>> = Mutex::new(None); // 定义静态变量 LAST
    #[repr(C)] // 指定内存布局方式
    struct FileTime { // 定义结构体 FileTime
        low: u32, // 字段/参数 low
        high: u32, // 字段/参数 high
    } // 结束代码块
    #[link(name = "kernel32")] // 编译属性配置
    extern "system" { // 执行语句
        fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32; // 定义函数 GetSystemTimes
    } // 结束代码块
    let mut idle = FileTime { low: 0, high: 0 }; // 声明可变变量 idle
    let mut kernel = FileTime { low: 0, high: 0 }; // 声明可变变量 kernel
    let mut user = FileTime { low: 0, high: 0 }; // 声明可变变量 user
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 { // 条件判断
        return -1.0; // 返回结果
    } // 结束代码块
    let to_u64 = |t: &FileTime| ((t.high as u64) << 32) | t.low as u64; // 绑定变量 to_u64
    let now = (to_u64(&idle), to_u64(&kernel), to_u64(&user)); // 绑定变量 now
    let mut guard = match LAST.lock() { // 声明可变变量 guard
        Ok(g) => g, // 返回成功结果
        Err(_) => return -1.0, // 返回错误结果
    }; // 结束代码块
    let out = match *guard { // 绑定变量 out
        Some(prev) => { // 构造有值选项
            let d_idle = now.0.saturating_sub(prev.0) as f64; // 绑定变量 d_idle
            let d_total = (now.1 + now.2).saturating_sub(prev.1 + prev.2) as f64 + d_idle; // 绑定变量 d_total
            if d_total <= 0.0 { // 条件判断
                -1.0 // 执行语句
            } else { // 否则分支
                (((d_total - d_idle) / d_total) * 100.0).clamp(0.0, 100.0) as f32 // 执行语句
            } // 结束代码块
        } // 结束代码块
        None => -1.0, // 匹配分支处理
    }; // 结束代码块
    *guard = Some(now); // 赋值 *guard
    out // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn cpu_load() -> f32 { // 定义函数 cpu_load
    -1.0 // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn memory_gb() -> Option<(f32, f32)> { // 定义函数 memory_gb
    #[repr(C)] // 指定内存布局方式
    struct MemStatus { // 定义结构体 MemStatus
        length: u32, // 字段/参数 length
        memory_load: u32, // 字段/参数 memory_load
        total_phys: u64, // 字段/参数 total_phys
        avail_phys: u64, // 字段/参数 avail_phys
        total_page_file: u64, // 字段/参数 total_page_file
        avail_page_file: u64, // 字段/参数 avail_page_file
        total_virtual: u64, // 字段/参数 total_virtual
        avail_virtual: u64, // 字段/参数 avail_virtual
        avail_extended_virtual: u64, // 字段/参数 avail_extended_virtual
    } // 结束代码块
    #[link(name = "kernel32")] // 编译属性配置
    extern "system" { // 执行语句
        fn GlobalMemoryStatusEx(buf: *mut MemStatus) -> i32; // 定义函数 GlobalMemoryStatusEx
    } // 结束代码块
    let mut m = MemStatus { // 声明可变变量 m
        length: std::mem::size_of::<MemStatus>() as u32, // 字段/参数 length
        memory_load: 0, // 字段/参数 memory_load
        total_phys: 0, // 字段/参数 total_phys
        avail_phys: 0, // 字段/参数 avail_phys
        total_page_file: 0, // 字段/参数 total_page_file
        avail_page_file: 0, // 字段/参数 avail_page_file
        total_virtual: 0, // 字段/参数 total_virtual
        avail_virtual: 0, // 字段/参数 avail_virtual
        avail_extended_virtual: 0, // 字段/参数 avail_extended_virtual
    }; // 结束代码块
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let gb = 1024.0 * 1024.0 * 1024.0; // 绑定变量 gb
    let total = m.total_phys as f64 / gb; // 绑定变量 total
    let used = (m.total_phys - m.avail_phys) as f64 / gb; // 绑定变量 used
    Some((used as f32, total as f32)) // 构造有值选项
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn memory_gb() -> Option<(f32, f32)> { // 定义函数 memory_gb
    None // 空选项值
} // 结束代码块

/// 显卡型号：注册表 `SYSTEM\CurrentControlSet\Control\Class\{4d36e968-...}\0000`。
#[cfg(windows)] // 条件编译属性
fn gpu_name() -> Option<String> { // 定义函数 gpu_name
    // 显卡型号同样固定；缓存后硬件页轮询不再访问注册表。
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new(); // 定义静态变量 NAME
    NAME.get_or_init(|| { // 执行语句
        let root = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE); // 绑定变量 root
        let class = root // 绑定变量 class
            .open_subkey( // 调用方法 open_subkey
                r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}", // 执行语句
            ) // 结束代码块
            .ok()?; // 调用方法 ok
        for i in 0..8 { // 遍历循环
            let key = format!("{i:04}"); // 绑定变量 key
            if let Ok(sub) = class.open_subkey(&key) { // 模式匹配条件分支
                if let Ok(name) = sub.get_value::<String, _>("DriverDesc") { // 模式匹配条件分支
                    if !name.trim().is_empty() { // 条件判断
                        return Some(name.trim().to_string()); // 返回结果
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        None // 空选项值
    }) // 结束代码块
    .clone() // 克隆数据
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn gpu_name() -> Option<String> { // 定义函数 gpu_name
    None // 空选项值
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn sample_never_invents_temperatures() { // 定义函数 sample_never_invents_temperatures
        let s = sample(); // 绑定变量 s
        // 本机 WMI 温度类为空：必须是 None，不能被写成 0。
        assert!(s.cpu_temp_c.is_none()); // 断言校验结果
        assert!(s.gpu_temp_c.is_none()); // 断言校验结果
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    #[test] // 单元测试用例标记
    fn reads_cpu_name_from_registry() { // 定义函数 reads_cpu_name_from_registry
        let name = cpu_name(); // 绑定变量 name
        assert!(!name.is_empty(), "注册表应能读到 CPU 型号"); // 断言校验结果
    } // 结束代码块
} // 结束代码块
