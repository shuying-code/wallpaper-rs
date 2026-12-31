//! 今日统计与事件日志（落地到配置目录，跨进程保留当天数据）。

use serde::{Deserialize, Serialize}; // 引入模块 serde::
use std::path::PathBuf; // 引入模块 std::path::PathBuf

/// 一天的统计。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] // 派生常用特征实现
pub struct DailyStats { // 定义结构体 DailyStats
    /// 本地日期 `YYYYMMDD`。
    pub date: String, // 字段/参数 date
    pub locked: u32, // 字段/参数 locked
    pub unlock_hints: u32, // 字段/参数 unlock_hints
    pub strangers: u32, // 字段/参数 strangers
    pub away_events: u32, // 字段/参数 away_events
} // 结束代码块

fn path() -> PathBuf { // 定义函数 path
    crate::config::config_dir().join("sense-stats.json") // 字段/参数 crate
} // 结束代码块

fn today() -> String { // 定义函数 today
    // 不引入 chrono：用系统时间换算 UTC 日期即可（只用于「今天」分桶）。
    let secs = std::time::SystemTime::now() // 绑定变量 secs
        .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_secs()) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    let days = secs / 86_400; // 绑定变量 days
    // 1970-01-01 起的天数 → 日期（Howard Hinnant 的 civil_from_days）。
    let z = days as i64 + 719_468; // 绑定变量 z
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097; // 绑定变量 era
    let doe = (z - era * 146_097) as i64; // 绑定变量 doe
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // 绑定变量 yoe
    let y = yoe + era * 400; // 绑定变量 y
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 绑定变量 doy
    let mp = (5 * doy + 2) / 153; // 绑定变量 mp
    let d = doy - (153 * mp + 2) / 5 + 1; // 绑定变量 d
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // 绑定变量 m
    let y = if m <= 2 { y + 1 } else { y }; // 绑定变量 y
    format!("{y:04}{m:02}{d:02}") // 格式化字符串
} // 结束代码块

impl DailyStats { // 实现方法或特征
    /// 读取当天统计；日期变了就清零。
    pub fn load() -> Self { // 定义公开函数 load
        let t = today(); // 绑定变量 t
        let mut s = std::fs::read_to_string(path()) // 声明可变变量 s
            .ok() // 调用方法 ok
            .and_then(|s| serde_json::from_str::<DailyStats>(&s).ok()) // 映射转换值
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        if s.date != t { // 条件判断
            s = DailyStats { // 赋值 s
                date: t, // 字段/参数 date
                ..Default::default() // 链式调用
            }; // 结束代码块
        } // 结束代码块
        s // 执行语句
    } // 结束代码块

    pub fn save(&self) { // 定义公开函数 save
        let _ = std::fs::create_dir_all(crate::config::config_dir()); // 绑定变量 _
        if let Ok(s) = serde_json::to_string(self) { // 模式匹配条件分支
            let _ = std::fs::write(path(), s); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    pub fn bump_lock(&mut self) { // 定义公开函数 bump_lock
        self.locked = self.locked.saturating_add(1); // 赋值 self.locked
        self.save(); // 调用 save
    } // 结束代码块
    pub fn bump_unlock_hint(&mut self) { // 定义公开函数 bump_unlock_hint
        self.unlock_hints = self.unlock_hints.saturating_add(1); // 赋值 self.unlock_hints
        self.save(); // 调用 save
    } // 结束代码块
    pub fn bump_stranger(&mut self) { // 定义公开函数 bump_stranger
        self.strangers = self.strangers.saturating_add(1); // 赋值 self.strangers
        self.save(); // 调用 save
    } // 结束代码块
    pub fn bump_away(&mut self) { // 定义公开函数 bump_away
        self.away_events = self.away_events.saturating_add(1); // 赋值 self.away_events
        self.save(); // 调用 save
    } // 结束代码块
} // 结束代码块

/// `HH:MM` 本地时间（用于事件时间线）。
pub fn clock() -> String { // 定义公开函数 clock
    // 用本地时区偏移：Windows 上 TZ 由系统决定，这里取 UTC+8 的常见情形交给
    // 系统 「GetLocalTime」；非 Windows 回落 UTC。
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        #[repr(C)] // 指定内存布局方式
        struct SystemTime { // 定义结构体 SystemTime
            year: u16, // 字段/参数 year
            month: u16, // 字段/参数 month
            day_of_week: u16, // 字段/参数 day_of_week
            day: u16, // 字段/参数 day
            hour: u16, // 字段/参数 hour
            minute: u16, // 字段/参数 minute
            second: u16, // 字段/参数 second
            millis: u16, // 字段/参数 millis
        } // 结束代码块
        #[link(name = "kernel32")] // 编译属性配置
        extern "system" { // 执行语句
            fn GetLocalTime(t: *mut SystemTime); // 定义函数 GetLocalTime
        } // 结束代码块
        let mut t = SystemTime { // 声明可变变量 t
            year: 0, // 字段/参数 year
            month: 0, // 字段/参数 month
            day_of_week: 0, // 字段/参数 day_of_week
            day: 0, // 字段/参数 day
            hour: 0, // 字段/参数 hour
            minute: 0, // 字段/参数 minute
            second: 0, // 字段/参数 second
            millis: 0, // 字段/参数 millis
        }; // 结束代码块
        unsafe { GetLocalTime(&mut t) }; // 不安全代码块
        return format!("{:02}:{:02}", t.hour, t.minute); // 返回结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let secs = std::time::SystemTime::now() // 绑定变量 secs
            .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
            .map(|d| d.as_secs()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let s = (secs % 86_400) as u32; // 绑定变量 s
        format!("{:02}:{:02}", s / 3600, (s % 3600) / 60) // 格式化字符串
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn today_is_eight_digits() { // 定义函数 today_is_eight_digits
        let t = today(); // 绑定变量 t
        assert_eq!(t.len(), 8, "{t}"); // 断言校验结果
        assert!(t.chars().all(|c| c.is_ascii_digit())); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn counters_saturate() { // 定义函数 counters_saturate
        let mut s = DailyStats { // 声明可变变量 s
            locked: u32::MAX, // 字段/参数 locked
            ..Default::default() // 链式调用
        }; // 结束代码块
        s.bump_lock(); // 执行语句
        assert_eq!(s.locked, u32::MAX); // 断言校验结果
    } // 结束代码块
} // 结束代码块
