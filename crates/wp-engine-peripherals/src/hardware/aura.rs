//! Aura 灯效：经内置 PowerShell 桥调用官方 `AsRogAuraService.ServiceMediator.1`。
//!
//! 为什么不用裸 FFI：本机实测 `IDispatch::Invoke` 直接调用会在 `oleaut32`
//! 内部访问冲突（`0xC0000005`），而 PowerShell 后期绑定（`Type.InvokeMember`）
//! 稳定可用；读取约 200 ms，写入约 10 s（服务内部做整组灯珠提交）。
//! 因此：
//! - 读：后台线程每 `poll_ms × 3` 采样一次；
//! - 写：**必须异步**，UI 只显示「下发中…」，完成后回传结果；
//! - 回写 XML 的 `<funcid>` 必须是 1（照抄 20 会被静默忽略）；
//! - 写前解除独占，写完还 1，否则 Armoury Crate 自己的 UI 会失联。

use super::{AuraDevice, AuraHealth, AuraSnapshot, LightMode}; // 引入模块 super::
use crate::hardware::xml; // 引入模块 crate::hardware::xml
use wp_domain::config::ArmouryCfg; // 引入模块 wp_domain::config::ArmouryCfg
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::mpsc::{channel, Receiver}; // 引入模块 std::sync::mpsc::

/// 桥脚本。写入配置目录后由 `powershell -File` 执行（避免命令行转义地狱）。
const BRIDGE: &str = r#"param(
    [string]$Out,
    [string]$Payload,
    [string]$Result,
    [string]$Device = "Group"
)
$ErrorActionPreference = "Stop"
try {
    $m = New-Object -ComObject "AsRogAuraService.ServiceMediator.1"
} catch {
    [System.IO.File]::WriteAllText("$Out.error", $_.Exception.Message, [System.Text.UTF8Encoding]::new($false))
    exit 3
}
if ($Out) {
    $enc = [System.Text.UTF8Encoding]::new($false)
    [System.IO.File]::WriteAllText("$Out.devices", $m.get_QueryAllDevice(), $enc)
    [System.IO.File]::WriteAllText("$Out.caps", $m.get_QueryAllDeviceCap(), $enc)
    [System.IO.File]::WriteAllText("$Out.status", $m.get_QueryAllDeviceStatus(), $enc)
    [System.IO.File]::WriteAllText("$Out.excl", [string]$m.get_AuraExclusive_Status(), $enc)
}
if ($Payload) {
    $xml = [System.IO.File]::ReadAllText($Payload)
    $xml = [regex]::Replace($xml, '<funcid>\d+</funcid>', '<funcid>1</funcid>', 1)
    $excl = $m.get_AuraExclusive_Status()
    if ($excl -ne 0) { $null = $m.set_AuraExclusive_Status(0) }
    try {
        $null = $m.GetType().InvokeMember(
            "SetProfile",
            [System.Reflection.BindingFlags]::SetProperty,
            $null, $m, @($Device, $xml)
        )
        [System.IO.File]::WriteAllText($Result, "ok", [System.Text.UTF8Encoding]::new($false))
    } catch {
        [System.IO.File]::WriteAllText($Result, ("err: " + $_.Exception.Message), [System.Text.UTF8Encoding]::new($false))
    } finally {
        $null = $m.set_AuraExclusive_Status(1)
    }
}
"#; // 执行语句

/// 桥工作目录：`<config>/armoury`。
pub fn work_dir() -> PathBuf { // 定义公开函数 work_dir
    wp_domain::config::config_dir().join("armoury") // 字段/参数 wp_domain
} // 结束代码块

/// 确保桥脚本与工作目录存在（幂等，每进程只需一次）。
pub fn ensure_bridge() -> Result<PathBuf, String> { // 定义公开函数 ensure_bridge
    let dir = work_dir(); // 绑定变量 dir
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建 {}：{e}", dir.display()))?; // 字段/参数 std
    cleanup_stale_snapshots(&dir); // 调用 cleanup_stale_snapshots
    let script = dir.join("aura_bridge.ps1"); // 绑定变量 script
    let need_write = std::fs::read_to_string(&script) // 绑定变量 need_write
        .map(|s| s != BRIDGE) // 映射转换值
        .unwrap_or(true); // 调用方法 unwrap_or
    if need_write { // 条件判断
        std::fs::write(&script, BRIDGE) // 字段/参数 std
            .map_err(|e| format!("无法写入桥脚本 {}：{e}", script.display()))?; // 错误处理与转换
    } // 结束代码块
    Ok(script) // 返回成功结果
} // 结束代码块

/// 应用启动时清理旧版本遗留的 Aura 采样临时文件（无需执行 PowerShell）。
pub fn cleanup_stale_files() { // 定义公开函数 cleanup_stale_files
    let dir = work_dir(); // 绑定变量 dir
    if dir.is_dir() { // 条件判断
        cleanup_stale_snapshots(&dir); // 调用 cleanup_stale_snapshots
    } // 结束代码块
} // 结束代码块

/// 旧版本每次采样都会把 `snap-<pid>.*` 写在配置目录里且从不删除，长期使用会
/// 留下成百上千个临时文件。启动后清理超过 1 小时的残留（当前采样的文件会
/// 在读取完成后立即删除）。
fn cleanup_stale_snapshots(dir: &Path) { // 定义函数 cleanup_stale_snapshots
    static CLEANED: std::sync::OnceLock<()> = std::sync::OnceLock::new(); // 定义静态变量 CLEANED
    CLEANED.get_or_init(|| { // 执行语句
        let Ok(entries) = std::fs::read_dir(dir) else { // 绑定变量 Ok
            return; // 返回结果
        }; // 结束代码块
        let now = std::time::SystemTime::now(); // 绑定变量 now
        for entry in entries.flatten() { // 遍历循环
            let name = entry.file_name().to_string_lossy().to_string(); // 绑定变量 name
            if !name.starts_with("snap-") { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            let stale = entry // 绑定变量 stale
                .metadata() // 调用方法 metadata
                .ok() // 调用方法 ok
                .and_then(|m| m.modified().ok()) // 映射转换值
                .and_then(|t| now.duration_since(t).ok()) // 映射转换值
                .map(|age| age > std::time::Duration::from_secs(3600)) // 映射转换值
                .unwrap_or(false); // 调用方法 unwrap_or
            if stale { // 条件判断
                let _ = std::fs::remove_file(entry.path()); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn powershell() -> &'static str { // 定义函数 powershell
    "powershell" // 执行语句
} // 结束代码块

/// PowerShell 只用于后台 COM 采样/下发，绝不能让控制台窗口出现在用户桌面上。
fn powershell_command() -> std::process::Command { // 定义函数 powershell_command
    let mut cmd = std::process::Command::new(powershell()); // 声明可变变量 cmd
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
        const CREATE_NO_WINDOW: u32 = 0x0800_0000; // 定义常量 CREATE_NO_WINDOW
        cmd.creation_flags(CREATE_NO_WINDOW); // 执行语句
    } // 结束代码块
    cmd // 执行语句
} // 结束代码块

/// 一次同步读取（200 ms 级）。仅供后台线程调用。
pub fn sample(cfg: &ArmouryCfg) -> AuraSnapshot { // 定义公开函数 sample
    let sampled = Some(std::time::Instant::now()); // 绑定变量 sampled
    if !cfg!(windows) { // 条件判断
        return AuraSnapshot { // 返回结果
            health: Some(AuraHealth::Unsupported( // 字段/参数 health
                "Aura 灯效仅支持 Windows（LocalServer COM）", // 执行语句
            )), // 执行语句
            sampled, // 传入或列举 sampled
            ..Default::default() // 链式调用
        }; // 结束代码块
    } // 结束代码块
    let script = match ensure_bridge() { // 绑定变量 script
        Ok(p) => p, // 返回成功结果
        Err(e) => { // 返回错误结果
            return AuraSnapshot { // 返回结果
                health: Some(AuraHealth::Missing(e)), // 字段/参数 health
                sampled, // 传入或列举 sampled
                ..Default::default() // 链式调用
            } // 结束代码块
        } // 结束代码块
    }; // 结束代码块
    let dir = work_dir(); // 绑定变量 dir
    let out = dir.join(format!("snap-{}", std::process::id())); // 绑定变量 out
    let out_s = out.to_string_lossy().to_string(); // 绑定变量 out_s
    let _ = std::fs::remove_file(format!("{out_s}.error")); // 绑定变量 _
    let status = powershell_command() // 绑定变量 status
        .args([ // 调用方法 args
            "-NoProfile", // 执行语句
            "-NonInteractive", // 执行语句
            "-ExecutionPolicy", // 执行语句
            "Bypass", // 执行语句
            "-File", // 执行语句
        ]) // 执行语句
        .arg(&script) // 调用方法 arg
        .arg("-Out") // 调用方法 arg
        .arg(&out_s) // 调用方法 arg
        .stdout(std::process::Stdio::null()) // 调用方法 stdout
        .stderr(std::process::Stdio::null()) // 调用方法 stderr
        .status(); // 调用方法 status
    let read = |ext: &str| std::fs::read_to_string(format!("{out_s}.{ext}")).unwrap_or_default(); // 绑定变量 read
    let cleanup = || { // 绑定变量 cleanup
        for ext in ["devices", "caps", "status", "excl", "error"] { // 遍历循环
            let _ = std::fs::remove_file(format!("{out_s}.{ext}")); // 绑定变量 _
        } // 结束代码块
    }; // 结束代码块
    let err = read("error"); // 绑定变量 err
    match status { // 模式匹配分支
        Ok(s) if s.success() && err.is_empty() => {} // 返回成功结果
        _ => { // 匹配分支处理
            cleanup(); // 调用 cleanup
            let why = if err.trim().is_empty() { // 绑定变量 why
                "powershell 调用失败（Aura 服务未安装或 COM 被拦截）".to_string() // 执行语句
            } else { // 否则分支
                err.trim().to_string() // 执行语句
            }; // 结束代码块
            return AuraSnapshot { // 返回结果
                health: Some(AuraHealth::Missing(why)), // 字段/参数 health
                sampled, // 传入或列举 sampled
                ..Default::default() // 链式调用
            }; // 结束代码块
        } // 结束代码块
    } // 结束代码块

    let devices = read("devices"); // 绑定变量 devices
    let caps = read("caps"); // 绑定变量 caps
    let status_xml = read("status"); // 绑定变量 status_xml
    let excl = read("excl"); // 绑定变量 excl
    // 读取完成后立即删除本次采样的临时文件，避免无限累积。
    cleanup(); // 调用 cleanup

    let mut snap = AuraSnapshot { // 声明可变变量 snap
        health: Some(AuraHealth::Ready), // 字段/参数 health
        devices: parse_devices(&devices), // 字段/参数 devices
        modes: parse_modes(&caps), // 字段/参数 modes
        switchable_devices: parse_switchable_devices(&status_xml), // 字段/参数 switchable_devices
        exclusive: excl.trim().parse::<i32>().map(|v| v != 0).unwrap_or(true), // 字段/参数 exclusive
        sampled, // 传入或列举 sampled
        ..Default::default() // 链式调用
    }; // 结束代码块
    snap.led_count = xml::text(&caps, "ledcount") // 赋值 snap.led_count
        .and_then(|v| v.parse().ok()) // 映射转换值
        .unwrap_or_else(|| snap.devices.iter().map(|d| d.leds).sum()); // 调用方法 unwrap_or_else
    let (mode_key, hsl, brightness, speed) = parse_active(&status_xml); // 解构绑定变量
    snap.active_mode = mode_key.and_then(|k| { // 赋值 snap.active_mode
        snap.modes // 执行语句
            .iter() // 调用方法 iter
            .find(|m| m.key == k) // 调用方法 find
            .map(|m| m.name.clone()) // 映射转换值
    }); // 结束代码块
    snap.active_color = hsl.map(|(h, s, l)| { // 赋值 snap.active_color
        let (r, g, b) = hue2rgb(h, s, l); // 解构绑定变量
        format!("#{r:02X}{g:02X}{b:02X}") // 格式化字符串
    }); // 结束代码块
    if hsl.is_some() { // 条件判断
        snap.brightness = brightness; // 赋值 snap.brightness
        snap.speed = speed; // 赋值 snap.speed
    } // 结束代码块
    // 落盘模板：下发时必须「读—改—写」，手搓全量 XML 会被服务拒绝。
    let _ = cache_status_template(&status_xml); // 绑定变量 _
    // 让目标值与会话内的期望保持一致，避免 UI 上的滑杆每帧跳回。
    if snap.brightness == 0 { // 条件判断
        snap.brightness = cfg.lighting.brightness; // 赋值 snap.brightness
    } // 结束代码块
    snap // 执行语句
} // 结束代码块

/// 下发结果。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub enum ApplyState { // 定义枚举 ApplyState
    Idle, // 构造或分支 Idle
    Running, // 构造或分支 Running
    Ok, // 构造或分支 Ok
    Err(String), // 返回错误结果
} // 结束代码块

/// 异步下发：Aura 提交要 ~10 秒，绝不能阻塞 UI 线程。
pub fn apply_async(cfg: ArmouryCfg) -> Receiver<Result<(), String>> { // 定义公开函数 apply_async
    let (tx, rx) = channel(); // 解构绑定变量
    std::thread::spawn(move || { // 字段/参数 std
        crate::report::thread_state("aura", "Aura 灯效下发", true); // 字段/参数 crate
        let res = apply(&cfg); // 绑定变量 res
        crate::report::thread_state("aura", "Aura 灯效下发", false); // 字段/参数 crate
        let _ = tx.send(res); // 绑定变量 _
    }); // 结束代码块
    rx // 执行语句
} // 结束代码块

/// 同步下发（只在后台线程调用）。
pub fn apply(cfg: &ArmouryCfg) -> Result<(), String> { // 定义公开函数 apply
    let script = ensure_bridge()?; // 绑定变量 script
    let dir = work_dir(); // 绑定变量 dir
    // 1) 读当前状态作为模板：手搓全量 XML 会被服务拒绝。
    let snap = sample(cfg); // 绑定变量 snap
    if snap.health.as_ref().map(|h| !h.ok()).unwrap_or(true) { // 条件判断
        return Err(snap // 返回结果
            .health // 调用方法 health
            .map(|h| h.summary()) // 映射转换值
            .unwrap_or_else(|| "Aura 服务不可用".to_string())); // 调用方法 unwrap_or_else
    } // 结束代码块
    let status_path = dir.join("status-template.xml"); // 绑定变量 status_path
    if !status_path.is_file() { // 条件判断
        return Err("缺少状态模板（请先在「灯效」页刷新一次）".to_string()); // 返回结果
    } // 结束代码块
    let status = std::fs::read_to_string(&status_path).map_err(|e| e.to_string())?; // 绑定变量 status
    if status.trim().is_empty() { // 条件判断
        return Err("状态模板为空，拒绝下发".to_string()); // 返回结果
    } // 结束代码块
    let payload = build_payload(&status, cfg)?; // 绑定变量 payload
    let payload_path = dir.join("apply.xml"); // 绑定变量 payload_path
    std::fs::write(&payload_path, payload.as_bytes()).map_err(|e| e.to_string())?; // 字段/参数 std
    let result_path = dir.join("apply.txt"); // 绑定变量 result_path
    let _ = std::fs::remove_file(&result_path); // 绑定变量 _

    let out = powershell_command() // 绑定变量 out
        .args([ // 调用方法 args
            "-NoProfile", // 执行语句
            "-NonInteractive", // 执行语句
            "-ExecutionPolicy", // 执行语句
            "Bypass", // 执行语句
            "-File", // 执行语句
        ]) // 执行语句
        .arg(&script) // 调用方法 arg
        .arg("-Payload") // 调用方法 arg
        .arg(&payload_path) // 调用方法 arg
        .arg("-Result") // 调用方法 arg
        .arg(&result_path) // 调用方法 arg
        .stdout(std::process::Stdio::null()) // 调用方法 stdout
        .stderr(std::process::Stdio::null()) // 调用方法 stderr
        .status(); // 调用方法 status
    let text = std::fs::read_to_string(&result_path).unwrap_or_default(); // 绑定变量 text
    match out { // 模式匹配分支
        Ok(s) if s.success() && text.trim() == "ok" => Ok(()), // 返回成功结果
        _ => Err(if text.trim().is_empty() { // 匹配分支处理
            "下发未返回结果（服务超时或拒绝）".to_string() // 执行语句
        } else { // 否则分支
            text.trim().to_string() // 执行语句
        }), // 执行语句
    } // 结束代码块
} // 结束代码块

/// 把最近一次采样得到的状态 XML 落盘，作为下发模板。
pub fn cache_status_template(snap_status: &str) -> Result<(), String> { // 定义公开函数 cache_status_template
    let dir = work_dir(); // 绑定变量 dir
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?; // 字段/参数 std
    std::fs::write(dir.join("status-template.xml"), snap_status.as_bytes()) // 字段/参数 std
        .map_err(|e| e.to_string()) // 错误处理与转换
} // 结束代码块

pub fn is_windows() -> bool { // 定义公开函数 is_windows
    cfg!(windows) // 执行语句
} // 结束代码块

#[allow(dead_code)] // 忽略指定编译警告
fn _unused(_p: &Path) {} // 定义函数 _unused

// ---- 解析 -----------------------------------------------------------------

fn parse_devices(body: &str) -> Vec<AuraDevice> { // 定义函数 parse_devices
    xml::nodes(body, "device") // 字段/参数 xml
        .into_iter() // 调用方法 into_iter
        .filter(|n| xml::child_text(body, n, "type").is_some()) // 按条件过滤
        .map(|n| AuraDevice { // 映射转换值
            kind: xml::child_text(body, &n, "type").unwrap_or_default(), // 字段/参数 kind
            model: xml::child_text(body, &n, "model").unwrap_or_default(), // 字段/参数 model
            manufacture: xml::child_text(body, &n, "manufacture").unwrap_or_default(), // 字段/参数 manufacture
            leds: xml::child_text(body, &n, "count") // 字段/参数 leds
                .and_then(|v| v.parse().ok()) // 映射转换值
                .unwrap_or(1), // 调用方法 unwrap_or
            width: xml::child_text(body, &n, "width") // 字段/参数 width
                .and_then(|v| v.parse().ok()) // 映射转换值
                .unwrap_or(1), // 调用方法 unwrap_or
            height: xml::child_text(body, &n, "height") // 字段/参数 height
                .and_then(|v| v.parse().ok()) // 映射转换值
                .unwrap_or(1), // 调用方法 unwrap_or
            index: xml::child_text(body, &n, "index") // 字段/参数 index
                .and_then(|v| v.parse().ok()) // 映射转换值
                .unwrap_or(0), // 调用方法 unwrap_or
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

fn parse_modes(body: &str) -> Vec<LightMode> { // 定义函数 parse_modes
    let mut seen = std::collections::BTreeSet::new(); // 声明可变变量 seen
    xml::nodes(body, "mode") // 字段/参数 xml
        .into_iter() // 调用方法 into_iter
        .filter_map(|n| { // 调用方法 filter_map
            let key = xml::key_of(&n)?; // 绑定变量 key
            // S0 / Non-S0 两个场景各有一份 mode 列表，去重后才是真实模式数。
            if !seen.insert(key) { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            let name = xml::child_text(body, &n, "name").unwrap_or_default(); // 绑定变量 name
            if name.is_empty() { // 条件判断
                return None; // 返回结果
            } // 结束代码块
            Some(LightMode { // 构造有值选项
                key, // 传入或列举 key
                name, // 传入或列举 name
                can_color: xml::child_text(body, &n, "cansetcolor").as_deref() == Some("1"), // 字段/参数 can_color
                can_speed: xml::child_text(body, &n, "cansetspeed").as_deref() == Some("1"), // 字段/参数 can_speed
                can_direction: xml::child_text(body, &n, "cansetdirection").as_deref() == Some("1"), // 字段/参数 can_direction
            }) // 结束代码块
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

/// Group S0 中实际带 LED 节点的设备（可被逐设备熄灭）。
fn parse_switchable_devices(status: &str) -> std::collections::BTreeSet<String> { // 定义函数 parse_switchable_devices
    let mut out = std::collections::BTreeSet::new(); // 声明可变变量 out
    let Some(group) = xml::nodes(status, "device") // 绑定变量 Some
        .into_iter() // 调用方法 into_iter
        .find(|n| xml::attr(&n.tag, "key").as_deref() == Some("Group")) // 调用方法 find
    else { // 否则分支
        return out; // 返回结果
    }; // 结束代码块
    let group_body = &status[group.body_start..group.body_end]; // 绑定变量 group_body
    let Some(scene) = xml::nodes(group_body, "scene") // 绑定变量 Some
        .into_iter() // 调用方法 into_iter
        .find(|n| matches!(xml::attr(&n.tag, "key").as_deref(), Some("S0") | Some("0"))) // 调用方法 find
    else { // 否则分支
        return out; // 返回结果
    }; // 结束代码块
    let scene_body = &group_body[scene.body_start..scene.body_end]; // 绑定变量 scene_body
    let mut seen: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new(); // 声明可变变量 seen
    for led in xml::nodes(scene_body, "led") { // 遍历循环
        let Some(name) = xml::child_text(scene_body, &led, "DeviceName") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let index = seen.entry(name.clone()).or_insert(0); // 绑定变量 index
        out.insert(AuraDevice::key_for(&name, *index)); // 执行语句
        *index += 1; // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 当前生效模式 + 第一颗灯珠的 HSL + 亮度 + 速度。
fn parse_active(status: &str) -> (Option<u32>, Option<(f32, f32, f32)>, u8, u8) { // 定义函数 parse_active
    let group = xml::nodes(status, "device") // 绑定变量 group
        .into_iter() // 调用方法 into_iter
        .find(|n| xml::attr(&n.tag, "key").as_deref() == Some("Group")); // 调用方法 find
    let Some(group) = group else { // 绑定变量 Some
        return (None, None, 0, 0); // 返回结果
    }; // 结束代码块
    let body = &status[group.body_start..group.body_end]; // 绑定变量 body
    let mode_key = xml::nodes(body, "mode") // 绑定变量 mode_key
        .into_iter() // 调用方法 into_iter
        .next() // 调用方法 next
        .and_then(|n| xml::key_of(&n)); // 映射转换值
    // 只取 S0（正常开机态）场景：Non-S0 是关机 / 休眠态，颜色常全 0。
    // 取错场景会让预览条与当前色显示成纯黑（实测于本机）。
    let scene_body = xml::nodes(body, "scene") // 绑定变量 scene_body
        .into_iter() // 调用方法 into_iter
        .find(|n| xml::attr(&n.tag, "key").as_deref() == Some("S0")) // 调用方法 find
        .map(|n| &body[n.body_start..n.body_end]) // 映射转换值
        .unwrap_or(body); // 调用方法 unwrap_or
    let led = xml::nodes(scene_body, "led").into_iter().next(); // 绑定变量 led
    let mut hsl = None; // 声明可变变量 hsl
    let mut speed = 0u8; // 声明可变变量 speed
    if let Some(led) = led { // 模式匹配条件分支
        let led_body = &scene_body[led.body_start..led.body_end]; // 绑定变量 led_body
        let h = xml::text(led_body, "hue").and_then(|v| v.parse::<f32>().ok()); // 绑定变量 h
        let s = xml::text(led_body, "saturation").and_then(|v| v.parse::<f32>().ok()); // 绑定变量 s
        let l = xml::text(led_body, "lightness").and_then(|v| v.parse::<f32>().ok()); // 绑定变量 l
        if let (Some(h), Some(s), Some(l)) = (h, s, l) { // 模式匹配条件分支
            hsl = Some((h, s, l)); // 赋值 hsl
        } // 结束代码块
        speed = xml::text(led_body, "speed") // 赋值 speed
            .and_then(|v| v.parse::<f32>().ok()) // 映射转换值
            .map(|v| v.clamp(0.0, 100.0) as u8) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
    } // 结束代码块
    let brightness = hsl // 绑定变量 brightness
        .map(|(_, _, l)| (l * 100.0).clamp(0.0, 100.0) as u8) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    (mode_key, hsl, brightness, speed) // 执行语句
} // 结束代码块

pub fn hue2rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) { // 定义公开函数 hue2rgb
    let h = h.rem_euclid(1.0) * 6.0; // 绑定变量 h
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s; // 绑定变量 c
    let x = c * (1.0 - (h % 2.0 - 1.0).abs()); // 绑定变量 x
    let m = l - c / 2.0; // 绑定变量 m
    let (r, g, b) = match h as u32 { // 解构绑定变量
        0 => (c, x, 0.0), // 匹配分支处理
        1 => (x, c, 0.0), // 匹配分支处理
        2 => (0.0, c, x), // 匹配分支处理
        3 => (0.0, x, c), // 匹配分支处理
        4 => (x, 0.0, c), // 匹配分支处理
        _ => (c, 0.0, x), // 匹配分支处理
    }; // 结束代码块
    let f = |v: f32| ((v + m) * 255.0).clamp(0.0, 255.0).round() as u8; // 绑定变量 f
    (f(r), f(g), f(b)) // 执行语句
} // 结束代码块

pub fn rgb2hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) { // 定义公开函数 rgb2hsl
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0); // 解构绑定变量
    let max = r.max(g).max(b); // 绑定变量 max
    let min = r.min(g).min(b); // 绑定变量 min
    let l = (max + min) / 2.0; // 绑定变量 l
    if (max - min).abs() < f32::EPSILON { // 条件判断
        return (0.0, 0.0, l); // 返回结果
    } // 结束代码块
    let d = max - min; // 绑定变量 d
    let s = if l > 0.5 { // 绑定变量 s
        d / (2.0 - max - min) // 执行语句
    } else { // 否则分支
        d / (max + min) // 执行语句
    }; // 结束代码块
    let h = if max == r { // 绑定变量 h
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0 // 执行语句
    } else if max == g { // 否则若满足条件
        ((b - r) / d + 2.0) / 6.0 // 执行语句
    } else { // 否则分支
        ((r - g) / d + 4.0) / 6.0 // 执行语句
    }; // 结束代码块
    (h, s, l) // 执行语句
} // 结束代码块

/// 一处文本替换 `(start, end, replacement)`。
type Edit = (usize, usize, String); // 定义类型别名 Edit

fn apply_edits(src: &str, mut edits: Vec<Edit>) -> String { // 定义函数 apply_edits
    // 从后往前改，避免前面的偏移量失效。
    edits.sort_by(|a, b| b.0.cmp(&a.0)); // 执行语句
    let mut out = src.to_string(); // 声明可变变量 out
    for (start, end, text) in edits { // 遍历循环
        if start <= end && end <= out.len() { // 条件判断
            out.replace_range(start..end, &text); // 执行语句
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 把起始标签里的 `key="N"` 换掉。
fn retag_key(tag: &str, key: u32) -> String { // 定义函数 retag_key
    for quote in ['"', '\''] { // 遍历循环
        let pat = format!("key={quote}"); // 绑定变量 pat
        if let Some(i) = tag.find(&pat) { // 模式匹配条件分支
            let rest = &tag[i + pat.len()..]; // 绑定变量 rest
            if let Some(j) = rest.find(quote) { // 模式匹配条件分支
                return format!("{}{}{}", &tag[..i + pat.len()], key, &rest[j..]); // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    tag.to_string() // 执行语句
} // 结束代码块

/// 以查询结果为模板改目标字段。返回的 XML 已把 `<funcid>` 置 1。
pub fn build_payload(status: &str, cfg: &ArmouryCfg) -> Result<String, String> { // 定义公开函数 build_payload
    let mut edits: Vec<Edit> = Vec::new(); // 声明可变变量 edits

    let group = xml::nodes(status, "device") // 绑定变量 group
        .into_iter() // 调用方法 into_iter
        .find(|n| xml::attr(&n.tag, "key").as_deref() == Some("Group")) // 调用方法 find
        .ok_or_else(|| "状态 XML 缺少 Group 节点".to_string())?; // 错误处理与转换
    let group_body = &status[group.body_start..group.body_end]; // 绑定变量 group_body

    // 1) S0 场景下第一个 `mode key` 改成目标模式。
    // 2) S0 场景下每颗灯珠的 HSL 与速度（只改已存在的标签，不新增字段）。
    //    逐设备开关也只作用于 Group S0：关闭的设备写 0，其他设备保持当前效果。
    //    Non-S0 是关机 / 休眠态，不能拿来做正常灯效模板。
    let scenes = xml::nodes(group_body, "scene"); // 绑定变量 scenes
    let scene = scenes // 绑定变量 scene
        .iter() // 调用方法 iter
        .find(|n| matches!(xml::attr(&n.tag, "key").as_deref(), Some("S0") | Some("0"))); // 调用方法 find
    if let Some(scene) = scene { // 模式匹配条件分支
        let scene_body = &group_body[scene.body_start..scene.body_end]; // 绑定变量 scene_body
        if let Some(mode) = xml::nodes(scene_body, "mode").into_iter().next() { // 模式匹配条件分支
            let tag_start = group.body_start + scene.body_start + mode.body_start - mode.tag.len(); // 绑定变量 tag_start
            let tag_end = group.body_start + scene.body_start + mode.body_start; // 绑定变量 tag_end
            edits.push((tag_start, tag_end, retag_key(&mode.tag, cfg.lighting.mode))); // 执行语句
        } // 结束代码块

        let (h, s, l) = { // 解构绑定变量
            let c = wp_domain::util::parse_hex_rgb(&cfg.lighting.color); // 绑定变量 c
            rgb2hsl(c[0], c[1], c[2]) // 调用 rgb2hsl
        }; // 结束代码块
        let mut seen: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new(); // 声明可变变量 seen
        for led in xml::nodes(scene_body, "led") { // 遍历循环
            let led_start = group.body_start + scene.body_start + led.body_start; // 绑定变量 led_start
            let led_body = &scene_body[led.body_start..led.body_end]; // 绑定变量 led_body
            let device = xml::text(led_body, "DeviceName").unwrap_or_default(); // 绑定变量 device
            let index = seen.entry(device.clone()).or_insert(0); // 绑定变量 index
            let key = AuraDevice::key_for(&device, *index); // 绑定变量 key
            *index += 1; // 执行语句
            let on = cfg.lighting.device_enabled(&key); // 绑定变量 on
            let values = if on { // 绑定变量 values
                [ // 开始代码块
                    ("hue", format!("{h:.6}")), // 执行语句
                    ("saturation", format!("{s:.6}")), // 执行语句
                    ("lightness", format!("{l:.6}")), // 执行语句
                    ("hashue2", format!("{h:.6}")), // 执行语句
                    ("hue2", format!("{h:.6}")), // 执行语句
                    ("speed", format!("{:.0}", cfg.lighting.speed as f32)), // 执行语句
                ] // 结束代码块
            } else { // 否则分支
                [ // 开始代码块
                    ("hue", "0.000000".to_string()), // 执行语句
                    ("saturation", "0.000000".to_string()), // 执行语句
                    ("lightness", "0.000000".to_string()), // 执行语句
                    ("hashue2", "0.000000".to_string()), // 执行语句
                    ("hue2", "0.000000".to_string()), // 执行语句
                    ("speed", "0".to_string()), // 执行语句
                ] // 结束代码块
            }; // 结束代码块
            for (tag, value) in values { // 遍历循环
                if let Some(node) = xml::nodes(led_body, tag).into_iter().next() { // 模式匹配条件分支
                    edits.push(( // 执行语句
                        led_start + node.body_start, // 执行语句
                        led_start + node.body_end, // 执行语句
                        value, // 传入或列举 value
                    )); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    Ok(xml::force_funcid_one(&apply_edits(status, edits))) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    const STATUS: &str = r#"<root><funcid>20</funcid>
<device key="Group"><isenabled>0</isenabled>
<scene key="S0"><state>S0</state><mode key="1">
<led key="0"><DeviceName>Mainboard_Master</DeviceName><hue>0.500000</hue>
<saturation>1.000000</saturation><lightness>0.500000</lightness><speed>0</speed></led>
<color_type>Plain</color_type></mode></scene></device></root>"#; // 执行语句

    #[test] // 单元测试用例标记
    fn payload_forces_funcid_and_sets_mode() { // 定义函数 payload_forces_funcid_and_sets_mode
        let mut cfg = ArmouryCfg::default(); // 声明可变变量 cfg
        cfg.lighting.mode = 5; // 赋值 cfg.lighting.mode
        cfg.lighting.color = "#FF0000".to_string(); // 赋值 cfg.lighting.color
        let p = build_payload(STATUS, &cfg).expect("payload"); // 绑定变量 p
        assert!(p.contains("<funcid>1</funcid>"), "funcid 必须为 1: {p}"); // 断言校验结果
        assert!(p.contains(r#"<mode key="5">"#), "模式应被改写: {p}"); // 断言校验结果
        assert!(p.contains("<hue>0.000000</hue>"), "红色 hue=0: {p}"); // 断言校验结果
        assert!(p.contains("<saturation>1.000000</saturation>"), "{p}"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn payload_keeps_unknown_fields_untouched() { // 定义函数 payload_keeps_unknown_fields_untouched
        let cfg = ArmouryCfg::default(); // 绑定变量 cfg
        let p = build_payload(STATUS, &cfg).expect("payload"); // 绑定变量 p
        // 读—改—写：模板里的其余字段必须原样保留，否则服务会拒绝。
        assert!(p.contains("<color_type>Plain</color_type>")); // 断言校验结果
        assert!(p.contains("<DeviceName>Mainboard_Master</DeviceName>")); // 断言校验结果
        assert!(p.contains(r#"<scene key="S0">"#)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn color_roundtrip_is_stable() { // 定义函数 color_roundtrip_is_stable
        let cases = [ // 绑定变量 cases
            (0xFFu8, 0x00u8, 0x00u8), // 执行语句
            (0x2F, 0x4B, 0xFF), // 执行语句
            (0x0E, 0x9F, 0x6E), // 执行语句
            (0x00, 0x00, 0x00), // 执行语句
        ]; // 执行语句
        for (r, g, b) in cases { // 遍历循环
            let (h, s, l) = rgb2hsl(r, g, b); // 解构绑定变量
            let (r2, g2, b2) = hue2rgb(h, s, l); // 解构绑定变量
            assert!( // 断言校验结果
                (r as i32 - r2 as i32).abs() <= 1 // 执行语句
                    && (g as i32 - g2 as i32).abs() <= 1 // 执行语句
                    && (b as i32 - b2 as i32).abs() <= 1, // 执行语句
                "{r},{g},{b} -> {r2},{g2},{b2}" // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn missing_group_is_an_error_not_a_silent_write() { // 定义函数 missing_group_is_an_error_not_a_silent_write
        let cfg = ArmouryCfg::default(); // 绑定变量 cfg
        assert!(build_payload("<root></root>", &cfg).is_err()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn per_device_switch_only_dims_that_device() { // 定义函数 per_device_switch_only_dims_that_device
        let status = r#"<root><funcid>1</funcid><device key="Group">
<scene key="S0"><mode key="1">
<led key="0"><DeviceName>Mainboard_Master</DeviceName><hue>0.1</hue><saturation>0.2</saturation><lightness>0.3</lightness><speed>4</speed></led>
<led key="1"><DeviceName>AddressableStrip</DeviceName><hue>0.1</hue><saturation>0.2</saturation><lightness>0.3</lightness><speed>4</speed></led>
</mode></scene></device></root>"#; // 执行语句
        let mut cfg = ArmouryCfg::default(); // 声明可变变量 cfg
        cfg.lighting.set_device_enabled("AddressableStrip#0", false); // 执行语句
        let p = build_payload(status, &cfg).expect("payload"); // 绑定变量 p

        let first = p.find("Mainboard_Master").unwrap(); // 绑定变量 first
        let second = p.find("AddressableStrip").unwrap(); // 绑定变量 second
        let mainboard = &p[first..second]; // 绑定变量 mainboard
        let strip = &p[second..]; // 绑定变量 strip
        assert!(mainboard.contains("<lightness>"), "主板灯光应保留: {p}"); // 断言校验结果
        assert!( // 断言校验结果
            !mainboard.contains("<lightness>0.000000</lightness>"), // 执行语句
            "主板不应被熄灭: {p}" // 执行语句
        ); // 执行语句
        assert!( // 断言校验结果
            strip.contains("<lightness>0.000000</lightness>"), // 执行语句
            "ARGB 设备应被熄灭: {p}" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn per_device_switch_leaves_non_s0_scene_untouched() { // 定义函数 per_device_switch_leaves_non_s0_scene_untouched
        let status = r#"<root><funcid>1</funcid><device key="Group">
<scene key="S0"><mode key="1">
<led key="0"><DeviceName>AddressableStrip</DeviceName><hue>0.1</hue><saturation>0.2</saturation><lightness>0.3</lightness><speed>4</speed></led>
</mode></scene>
<scene key="Non-S0"><mode key="5">
<led key="0"><DeviceName>Other</DeviceName><hue>0.4</hue><saturation>0.5</saturation><lightness>0.6</lightness><speed>7</speed></led>
</mode></scene></device></root>"#; // 执行语句
        let mut cfg = ArmouryCfg::default(); // 声明可变变量 cfg
        cfg.lighting.set_device_enabled("AddressableStrip#0", false); // 执行语句
        cfg.lighting.set_device_enabled("Other#0", false); // 执行语句
        let p = build_payload(status, &cfg).expect("payload"); // 绑定变量 p

        let other = p.find("Other").expect("Non-S0 LED 必须保留"); // 绑定变量 other
        let tail = &p[other..]; // 绑定变量 tail
        assert!(tail.contains("<hue>0.4</hue>"), "Non-S0 不应被改写: {p}"); // 断言校验结果
        assert!( // 断言校验结果
            tail.contains("<saturation>0.5</saturation>"), // 执行语句
            "Non-S0 不应被改写: {p}" // 执行语句
        ); // 执行语句
        assert!( // 断言校验结果
            tail.contains("<lightness>0.6</lightness>"), // 执行语句
            "Non-S0 不应被熄灭: {p}" // 执行语句
        ); // 执行语句
        assert!(tail.contains("<speed>7</speed>"), "Non-S0 速度应保留: {p}"); // 断言校验结果
        assert!( // 断言校验结果
            p.contains(r#"<scene key="Non-S0"><mode key="5">"#), // 执行语句
            "Non-S0 的模式不应被改写: {p}" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn switchable_devices_follow_group_s0_leds() { // 定义函数 switchable_devices_follow_group_s0_leds
        let status = r#"<root><device key="Group"><scene key="S0"><mode key="1">
<led><DeviceName>Mainboard_Master</DeviceName></led>
<led><DeviceName>AddressableStrip</DeviceName></led>
<led><DeviceName>AddressableStrip</DeviceName></led>
</mode></scene><scene key="Non-S0"><mode key="5"><led><DeviceName>Other</DeviceName></led></mode></scene></device></root>"#; // 执行语句
        let keys = parse_switchable_devices(status); // 绑定变量 keys
        assert!(keys.contains("Mainboard_Master#0")); // 断言校验结果
        assert!(keys.contains("AddressableStrip#0")); // 断言校验结果
        assert!(keys.contains("AddressableStrip#1")); // 断言校验结果
        assert!(!keys.contains("Other#0")); // 断言校验结果
    } // 结束代码块

    /// 真实服务集成测试：默认忽略，用 `cargo test --lib aura -- --ignored` 手动跑。
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn live_read_aura_service() { // 定义函数 live_read_aura_service
        let cfg = ArmouryCfg::default(); // 绑定变量 cfg
        let snap = sample(&cfg); // 绑定变量 snap
        match &snap.health { // 模式匹配分支
            Some(AuraHealth::Ready) => { // 构造有值选项
                assert!(!snap.devices.is_empty(), "应读到至少一台灯效设备"); // 断言校验结果
                assert!(!snap.modes.is_empty(), "应读到灯效模式"); // 断言校验结果
                assert!(snap.led_count > 0, "应读到灯珠总数"); // 断言校验结果
                println!( // 输出控制台信息
                    "设备 {} 台 / 灯珠 {} / 模式 {} / 当前 {}", // 执行语句
                    snap.devices.len(), // 执行语句
                    snap.led_count, // 执行语句
                    snap.modes.len(), // 执行语句
                    snap.active_mode.clone().unwrap_or_default() // 执行语句
                ); // 执行语句
            } // 结束代码块
            other => panic!("Aura 服务不可用：{other:?}"), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
