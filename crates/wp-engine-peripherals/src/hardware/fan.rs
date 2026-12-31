//! Fan Xpert：**只读**。
//!
//! 实测四类通道全部不可写（见 `ac_api_findings.md` 6.2）：
//! `AsusFanControlService` 64 位 `REGDB_E_CLASSNOTREG`、32 位 `E_ACCESSDENIED`；
//! `\\.\Asusgio3` 的 SDDL 只给 SYSTEM / Administrators；`\\.\ATKACPI` 等本机不存在。
//!
//! 因此首版做「真实读数 + 曲线可视化」：读 ASUS 自己的标定表与预设曲线，
//! 实时转速没有可信来源时显示 `n/a`，**不显示 0**（0 会被误读成风扇停转）。

use super::{FanChannel, FanSnapshot}; // 引入模块 super::
use crate::hardware::xml; // 引入模块 crate::hardware::xml
use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
use std::path::PathBuf; // 引入模块 std::path::PathBuf

/// ASUS 发布数据目录。
fn data_dir() -> Option<PathBuf> { // 定义函数 data_dir
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        let p = PathBuf::from(std::env::var_os("ProgramData")?) // 绑定变量 p
            .join("ASUS") // 调用方法 join
            .join("Dip") // 调用方法 join
            .join("FanXpert"); // 调用方法 join
        if p.is_dir() { // 条件判断
            return Some(p); // 返回结果
        } // 结束代码块
        return None; // 返回结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        None // 空选项值
    } // 结束代码块
} // 结束代码块

/// 解析 `FanCalibrationData.xml`：每路风扇的转速表与占空比上下限。
pub fn parse_calibration(src: &str) -> Vec<FanChannel> { // 定义公开函数 parse_calibration
    xml::nodes(src, "fan") // 字段/参数 xml
        .into_iter() // 调用方法 into_iter
        .map(|n| { // 映射转换值
            let body = &src[n.body_start..n.body_end]; // 绑定变量 body
            let index = xml::key_of(&n).unwrap_or(0); // 绑定变量 index
            let name = xml::text(body, "name").unwrap_or_else(|| format!("Fan {index}")); // 绑定变量 name
            let rpm: Vec<u32> = (0..11) // 绑定变量 rpm
                .filter_map(|i| xml::text(body, &format!("rpm_{i}")).and_then(|v| v.parse().ok())) // 调用方法 filter_map
                .collect(); // 收集为集合
            let max_rpm = rpm.iter().cloned().max().unwrap_or(0); // 绑定变量 max_rpm
            let min_duty = xml::text(body, "maxdutytokeepstill") // 绑定变量 min_duty
                .and_then(|v| v.parse().ok()) // 映射转换值
                .unwrap_or(0); // 调用方法 unwrap_or
            FanChannel { // 构造或分支 FanChannel
                index, // 传入或列举 index
                name, // 传入或列举 name
                max_rpm, // 传入或列举 max_rpm
                min_duty, // 传入或列举 min_duty
                curve: Vec::new(), // 字段/参数 curve
            } // 结束代码块
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

/// 解析预设里的 `curvedata`：`(温度, 占空比)` 升序。
pub fn parse_curve(src: &str, fan_index: u32) -> Vec<(u8, u8)> { // 定义公开函数 parse_curve
    let fan = xml::nodes(src, "fan") // 绑定变量 fan
        .into_iter() // 调用方法 into_iter
        .find(|n| xml::key_of(n) == Some(fan_index)); // 调用方法 find
    let Some(fan) = fan else { // 绑定变量 Some
        return Vec::new(); // 返回结果
    }; // 结束代码块
    let body = &src[fan.body_start..fan.body_end]; // 绑定变量 body
    let curve = xml::nodes(body, "curvedata").into_iter().next(); // 绑定变量 curve
    let Some(curve) = curve else { // 绑定变量 Some
        return Vec::new(); // 返回结果
    }; // 结束代码块
    let curve_body = &body[curve.body_start..curve.body_end]; // 绑定变量 curve_body
    let mut pts: Vec<(u8, u8)> = xml::nodes(curve_body, "point") // 声明可变变量 pts
        .into_iter() // 调用方法 into_iter
        .filter_map(|p| { // 调用方法 filter_map
            let pb = &curve_body[p.body_start..p.body_end]; // 绑定变量 pb
            let x = xml::text(pb, "x").and_then(|v| v.parse::<f32>().ok())?; // 绑定变量 x
            let y = xml::text(pb, "y").and_then(|v| v.parse::<f32>().ok())?; // 绑定变量 y
            if x < 0.0 || y < 0.0 { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            Some((x.clamp(0.0, 100.0) as u8, y.clamp(0.0, 100.0) as u8)) // 构造有值选项
        }) // 结束代码块
        .collect(); // 收集为集合
    pts.sort_by_key(|p| p.0); // 执行语句
    pts // 执行语句
} // 结束代码块

pub fn sample(cfg: &ArmouryCfg) -> FanSnapshot { // 定义公开函数 sample
    let sampled = Some(std::time::Instant::now()); // 绑定变量 sampled
    let Some(dir) = data_dir() else { // 绑定变量 Some
        return FanSnapshot { // 返回结果
            error: Some(if cfg!(windows) { // 字段/参数 error
                "未找到 ASUS Fan Xpert 数据目录（未安装 Armoury Crate？）".to_string() // 执行语句
            } else { // 否则分支
                "Fan Xpert 仅支持 Windows".to_string() // 执行语句
            }), // 执行语句
            can_write: false, // 字段/参数 can_write
            sampled, // 传入或列举 sampled
            active_profile: cfg.fans.preset.clone(), // 字段/参数 active_profile
            ..Default::default() // 链式调用
        }; // 结束代码块
    }; // 结束代码块
    let calib = std::fs::read_to_string(dir.join("FanCalibrationData.xml")).ok(); // 绑定变量 calib
    let mut channels = calib.as_deref().map(parse_calibration).unwrap_or_default(); // 声明可变变量 channels

    let profiles_dir = dir.join("Profiles"); // 绑定变量 profiles_dir
    let mut profiles = Vec::new(); // 声明可变变量 profiles
    if let Ok(rd) = std::fs::read_dir(&profiles_dir) { // 模式匹配条件分支
        for e in rd.flatten() { // 遍历循环
            let name = e.file_name().to_string_lossy().to_string(); // 绑定变量 name
            if let Some(stem) = name.strip_suffix(".xml") { // 模式匹配条件分支
                profiles.push(stem.trim_end_matches(" (ASUS)").to_string()); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    profiles.sort(); // 执行语句

    // 用当前预设的曲线填充通道（找不到就回落 Standard）。
    let want = format!("{} (ASUS).xml", title_case(&cfg.fans.preset)); // 绑定变量 want
    let alt = format!("{}.xml", title_case(&cfg.fans.preset)); // 绑定变量 alt
    let profile_path = [profiles_dir.join(&want), profiles_dir.join(&alt)] // 绑定变量 profile_path
        .into_iter() // 调用方法 into_iter
        .find(|p| p.is_file()); // 调用方法 find
    if let Some(path) = profile_path { // 模式匹配条件分支
        if let Ok(src) = std::fs::read_to_string(&path) { // 模式匹配条件分支
            for ch in &mut channels { // 遍历循环
                ch.curve = parse_curve(&src, ch.index); // 赋值 ch.curve
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    FanSnapshot { // 构造或分支 FanSnapshot
        error: if calib.is_none() { // 字段/参数 error
            Some("标定文件缺失".to_string()) // 构造有值选项
        } else { // 否则分支
            None // 空选项值
        }, // 结束代码块
        channels, // 传入或列举 channels
        profiles, // 传入或列举 profiles
        active_profile: cfg.fans.preset.clone(), // 字段/参数 active_profile
        // 首版如实告知：普通会话不能下发。
        can_write: false, // 字段/参数 can_write
        sampled, // 传入或列举 sampled
    } // 结束代码块
} // 结束代码块

fn title_case(s: &str) -> String { // 定义函数 title_case
    let mut c = s.chars(); // 声明可变变量 c
    match c.next() { // 模式匹配分支
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), // 构造有值选项
        None => String::new(), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    const CALIB: &str = r#"<root>
<fan key="0"><name>CPU Fan</name><rpmtable>
<rpm_0>623</rpm_0><rpm_1>849</rpm_1><rpm_2>1962</rpm_2></rpmtable>
<maxdutytokeepstill>23</maxdutytokeepstill></fan>
<fan key="1"><name>Chassis Fan 1</name><rpmtable><rpm_0>0</rpm_0></rpmtable></fan>
</root>"#; // 执行语句

    const PROFILE: &str = r#"<root><fan key="0"><curvedata>
<point key="0"><x>20</x><y>51</y></point>
<point key="1"><x>40</x><y>87</y></point>
<point key="2"><x>100</x><y>255</y></point>
</curvedata></fan></root>"#; // 执行语句

    #[test] // 单元测试用例标记
    fn calibration_reports_real_max_rpm() { // 定义函数 calibration_reports_real_max_rpm
        let ch = parse_calibration(CALIB); // 绑定变量 ch
        assert_eq!(ch.len(), 2); // 断言校验结果
        assert_eq!(ch[0].name, "CPU Fan"); // 断言校验结果
        assert_eq!(ch[0].max_rpm, 1962); // 断言校验结果
        assert_eq!(ch[0].min_duty, 23); // 断言校验结果
        // 全 0 的通道 max_rpm 必须如实为 0（没有可信读数），而不是编造。
        assert_eq!(ch[1].max_rpm, 0); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn curve_is_sorted_and_clamped() { // 定义函数 curve_is_sorted_and_clamped
        let pts = parse_curve(PROFILE, 0); // 绑定变量 pts
        assert_eq!(pts.len(), 3); // 断言校验结果
        assert!(pts.windows(2).all(|w| w[0].0 <= w[1].0)); // 断言校验结果
        // y=255 是 8bit 满量程，钳到 100 而不是溢出成 255。
        assert_eq!(pts[2].1, 100); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn missing_curve_is_empty_not_fake() { // 定义函数 missing_curve_is_empty_not_fake
        assert!(parse_curve(PROFILE, 7).is_empty()); // 断言校验结果
    } // 结束代码块
} // 结束代码块
