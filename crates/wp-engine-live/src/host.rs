//! Hidden WebView2 host process and the small JSON-Lines protocol it shares（中文说明）
//! with the main wallpaper-rs process.（中文说明）

use super::guide::{self, EpgProgram}; // 引入模块 super::guide::
use super::{overlay, transition, BridgeEvent, ChannelCatalog, OverlayState}; // 引入模块 super::
use wp_domain::contracts::live::LiveEmbedViewport; // 引入内嵌视口契约
use std::io::{BufRead, BufReader, Write}; // 引入模块 std::io::
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::process::{Child, ChildStdin, Command, Stdio}; // 引入模块 std::process::
use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
use url::Url; // 引入模块 url::Url

#[derive(Debug)] // 派生常用特征实现
pub(crate) enum HostEvent { // 定义枚举 HostEvent
    Ready, // 构造或分支 Ready
    Bridge(BridgeEvent), // 调用 Bridge
    Official { fullscreen: bool }, // 构造或分支 Official
    SelectChannel(String), // 调用 SelectChannel
    Quality(String), // 调用 Quality
    QualityFailed(String), // 调用 QualityFailed
    Fullscreen(bool), // 调用 Fullscreen
    ExitRequested, // 构造或分支 ExitRequested
    Error(String), // 调用 Error
    Closed, // 构造或分支 Closed
} // 结束代码块

#[derive(Debug)] // 派生常用特征实现
pub(crate) enum HostCommand { // 定义枚举 HostCommand
    Native, // 构造或分支 Native
    Official { fullscreen: bool }, // 构造或分支 Official
    LoadChannel(String), // 调用 LoadChannel
    ApplyQuality(String), // 调用 ApplyQuality
    Overlay(OverlayState), // 调用 Overlay
    TransitionDone, // 构造或分支 TransitionDone
    Fullscreen, // 构造或分支 Fullscreen
    Windowed, // 构造或分支 Windowed
    EmbedBounds(LiveEmbedViewport), // 同步主窗口内嵌舞台位置与显隐
    Pause(bool), // 暂停或恢复官方播放器
    Volume(f64), // 调用 Volume
    Mute(bool), // 调用 Mute
    Stop, // 构造或分支 Stop
} // 结束代码块

pub(crate) struct LiveHost { // 定义结构体 LiveHost
    child: Child, // 字段/参数 child
    stdin: ChildStdin, // 字段/参数 stdin
    rx: Receiver<HostEvent>, // 字段/参数 rx
    closed: bool, // 字段/参数 closed
} // 结束代码块

impl LiveHost { // 实现方法或特征
    pub(crate) fn spawn(pid: &str) -> Result<Self, String> { // 定义公开函数 spawn
        super::validate_pid(pid).map_err(|error| error.to_string())?; // 字段/参数 super
        let executable = // 绑定变量 executable
            std::env::current_exe().map_err(|error| format!("定位直播宿主程序失败：{error}"))?; // 字段/参数 std
        let mut command = Command::new(executable); // 声明可变变量 command
        command // 执行语句
            .arg(super::HOST_HELPER_ARG) // 调用方法 arg
            .arg(pid) // 调用方法 arg
            .stdin(Stdio::piped()) // 调用方法 stdin
            .stdout(Stdio::piped()) // 调用方法 stdout
            .stderr(Stdio::null()); // 调用方法 stderr
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
            const CREATE_NO_WINDOW: u32 = 0x0800_0000; // 定义常量 CREATE_NO_WINDOW
            command.creation_flags(CREATE_NO_WINDOW); // 执行语句
        } // 结束代码块
        let mut child = command // 声明可变变量 child
            .spawn() // 调用方法 spawn
            .map_err(|error| format!("启动直播宿主失败：{error}"))?; // 错误处理与转换
        let stdin = child // 绑定变量 stdin
            .stdin // 调用方法 stdin
            .take() // 调用方法 take
            .ok_or_else(|| "直播宿主 stdin 不可用".to_string())?; // 错误处理与转换
        let stdout = child // 绑定变量 stdout
            .stdout // 调用方法 stdout
            .take() // 调用方法 take
            .ok_or_else(|| "直播宿主 stdout 不可用".to_string())?; // 错误处理与转换
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        std::thread::spawn(move || { // 字段/参数 std
            let reader = BufReader::new(stdout); // 绑定变量 reader
            for line in reader.lines() { // 遍历循环
                let Ok(line) = line else { // 绑定变量 Ok
                    break; // 跳出循环
                }; // 结束代码块
                match parse_host_line(&line) { // 模式匹配分支
                    Some(event) => { // 构造有值选项
                        if tx.send(event).is_err() { // 条件判断
                            break; // 跳出循环
                        } // 结束代码块
                    } // 结束代码块
                    None => { // 匹配分支处理
                        let _ = // 绑定变量 _
                            tx.send(HostEvent::Error("直播宿主返回了无法识别的消息".to_string())); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            let _ = tx.send(HostEvent::Closed); // 绑定变量 _
        }); // 结束代码块
        Ok(Self { // 返回成功结果
            child, // 传入或列举 child
            stdin, // 传入或列举 stdin
            rx, // 传入或列举 rx
            closed: false, // 字段/参数 closed
        }) // 结束代码块
    } // 结束代码块

    pub(crate) fn send(&mut self, command: HostCommand) -> Result<(), String> { // 定义公开函数 send
        if self.closed { // 条件判断
            return Err("直播宿主已结束".to_string()); // 返回结果
        } // 结束代码块
        let value = match command { // 绑定变量 value
            HostCommand::Native => serde_json::json!({ "cmd": "native" }), // 匹配分支处理
            HostCommand::Official { fullscreen } => { // 匹配分支处理
                serde_json::json!({ "cmd": "official", "fullscreen": fullscreen }) // 字段/参数 serde_json
            } // 结束代码块
            HostCommand::LoadChannel(pid) => { // 匹配分支处理
                serde_json::json!({ "cmd": "load_channel", "pid": pid }) // 字段/参数 serde_json
            } // 结束代码块
            HostCommand::ApplyQuality(definition) => { // 匹配分支处理
                serde_json::json!({ "cmd": "quality", "definition": definition }) // 字段/参数 serde_json
            } // 结束代码块
            HostCommand::Overlay(state) => { // 匹配分支处理
                serde_json::json!({ "cmd": "overlay", "state": state }) // 字段/参数 serde_json
            } // 结束代码块
            HostCommand::TransitionDone => serde_json::json!({ "cmd": "transition_done" }), // 匹配分支处理
            HostCommand::Fullscreen => serde_json::json!({ "cmd": "fullscreen" }), // 匹配分支处理
            HostCommand::Windowed => serde_json::json!({ "cmd": "windowed" }), // 匹配分支处理
            HostCommand::EmbedBounds(vp) => serde_json::json!({
                "cmd": "embed_bounds",
                "parent_hwnd": vp.parent_hwnd,
                "x": vp.x,
                "y": vp.y,
                "width": vp.width,
                "height": vp.height,
                "visible": vp.visible,
            }),
            HostCommand::Pause(paused) => {
                serde_json::json!({ "cmd": "pause", "paused": paused })
            }
            HostCommand::Volume(volume) => { // 匹配分支处理
                serde_json::json!({ "cmd": "volume", "volume": volume }) // 字段/参数 serde_json
            } // 结束代码块
            HostCommand::Mute(mute) => serde_json::json!({ "cmd": "mute", "mute": mute }), // 匹配分支处理
            HostCommand::Stop => serde_json::json!({ "cmd": "stop" }), // 匹配分支处理
        }; // 结束代码块
        writeln!(self.stdin, "{value}") // 执行语句
            .and_then(|_| self.stdin.flush()) // 映射转换值
            .map_err(|error| format!("向直播宿主发送命令失败：{error}")) // 错误处理与转换
    } // 结束代码块

    pub(crate) fn try_recv(&self) -> Option<HostEvent> { // 定义公开函数 try_recv
        self.rx.try_recv().ok() // 执行语句
    } // 结束代码块

    pub(crate) fn is_alive(&mut self) -> bool { // 定义公开函数 is_alive
        if self.closed { // 条件判断
            return false; // 返回结果
        } // 结束代码块
        match self.child.try_wait() { // 模式匹配分支
            Ok(None) => true, // 返回成功结果
            Ok(Some(_)) | Err(_) => { // 返回成功结果
                self.closed = true; // 赋值 self.closed
                false // 布尔常量值
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub(crate) fn stop(&mut self) { // 定义公开函数 stop
        let _ = self.send(HostCommand::Stop); // 绑定变量 _
        self.closed = true; // 赋值 self.closed
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(450); // 绑定变量 deadline
        while std::time::Instant::now() < deadline { // 条件循环
            match self.child.try_wait() { // 模式匹配分支
                Ok(Some(_)) | Err(_) => return, // 返回成功结果
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)), // 返回成功结果
            } // 结束代码块
        } // 结束代码块
        let _ = self.child.kill(); // 绑定变量 _
        let _ = self.child.wait(); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

impl Drop for LiveHost { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.stop(); // 调用 stop
    } // 结束代码块
} // 结束代码块

fn parse_host_line(line: &str) -> Option<HostEvent> { // 定义函数 parse_host_line
    let value: serde_json::Value = serde_json::from_str(line).ok()?; // 绑定变量 value
    match value.get("type")?.as_str()? { // 模式匹配分支
        "host_ready" => Some(HostEvent::Ready), // 匹配分支处理
        "host_official" => Some(HostEvent::Official { // 匹配分支处理
            fullscreen: value // 字段/参数 fullscreen
                .get("fullscreen") // 调用方法 get
                .and_then(serde_json::Value::as_bool) // 映射转换值
                .unwrap_or(true), // 调用方法 unwrap_or
        }), // 执行语句
        "host_channel" => Some(HostEvent::SelectChannel( // 匹配分支处理
            value // 执行语句
                .get("pid") // 调用方法 get
                .and_then(serde_json::Value::as_str)? // 映射转换值
                .to_string(), // 类型/字符串转换
        )), // 执行语句
        "host_quality" => Some(HostEvent::Quality( // 匹配分支处理
            value // 执行语句
                .get("definition") // 调用方法 get
                .and_then(serde_json::Value::as_str)? // 映射转换值
                .to_string(), // 类型/字符串转换
        )), // 执行语句
        "host_quality_error" => Some(HostEvent::QualityFailed( // 匹配分支处理
            value // 执行语句
                .get("message") // 调用方法 get
                .and_then(serde_json::Value::as_str) // 映射转换值
                .unwrap_or("当前频道暂不支持切换清晰度") // 调用方法 unwrap_or
                .to_string(), // 类型/字符串转换
        )), // 执行语句
        "host_fullscreen" => Some(HostEvent::Fullscreen( // 匹配分支处理
            value // 执行语句
                .get("fullscreen") // 调用方法 get
                .and_then(serde_json::Value::as_bool) // 映射转换值
                .unwrap_or(false), // 调用方法 unwrap_or
        )), // 执行语句
        "host_exit" => Some(HostEvent::ExitRequested), // 匹配分支处理
        "host_error" => Some(HostEvent::Error( // 匹配分支处理
            value // 执行语句
                .get("message") // 调用方法 get
                .and_then(serde_json::Value::as_str) // 映射转换值
                .unwrap_or("直播宿主未知错误") // 调用方法 unwrap_or
                .to_string(), // 类型/字符串转换
        )), // 执行语句
        "host_closed" => Some(HostEvent::Closed), // 匹配分支处理
        "bridge" => { // 匹配分支处理
            let payload = value.get("payload")?; // 绑定变量 payload
            let raw = serde_json::to_string(payload).ok()?; // 绑定变量 raw
            BridgeEvent::from_ipc(&raw).ok().map(HostEvent::Bridge) // 执行语句
        } // 结束代码块
        _ => None, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub(crate) use windows_impl::run_helper_cli; // 引入模块 windows_impl::run_helper_cli

#[cfg(not(windows))] // 条件编译属性
pub(crate) fn run_helper_cli(_pid: &str) -> i32 { // 定义公开函数 run_helper_cli
    eprintln!("电视直播的 WebView2 宿主仅支持 Windows"); // 输出控制台信息
    2 // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
mod windows_impl { // 声明子模块 windows_impl
    use super::*; // 引入模块 super::*
    use std::collections::{HashMap, VecDeque}; // 引入模块 std::collections::
    use std::sync::{Arc, Mutex}; // 引入模块 std::sync::
    use std::time::{Duration, Instant}; // 引入模块 std::time::
    use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize}; // 引入模块 tao::dpi::
    use tao::event::{Event, WindowEvent}; // 引入模块 tao::event::
    use tao::event_loop::{ControlFlow, EventLoopBuilder}; // 引入模块 tao::event_loop::
    #[cfg(windows)] // 条件编译属性
    use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows}; // 引入模块 tao::platform::windows::
    use tao::window::{Fullscreen, Window, WindowBuilder}; // 引入模块 tao::window::
    use wry::{WebView, WebViewBuilder}; // 引入模块 wry::

    const AUTH_TIMEOUT: Duration = Duration::from_secs(60); // 定义常量 AUTH_TIMEOUT
    const QUALITY_TIMEOUT: Duration = Duration::from_secs(12); // 定义常量 QUALITY_TIMEOUT
    const POLL_INTERVAL: Duration = Duration::from_millis(40); // 定义常量 POLL_INTERVAL
    const OVERLAY_HIDE_DELAY: Duration = Duration::from_secs(5); // 定义常量 OVERLAY_HIDE_DELAY
    const TRANSITION_TIMEOUT: Duration = Duration::from_secs(20); // 定义常量 TRANSITION_TIMEOUT
    const TRANSITION_NATIVE_SETTLE: Duration = Duration::from_millis(450); // 定义常量 TRANSITION_NATIVE_SETTLE
    const TRANSITION_RAISE_INTERVAL: Duration = Duration::from_millis(350); // 定义常量 TRANSITION_RAISE_INTERVAL

    #[derive(Debug, Clone)] // 派生常用特征实现
    enum HelperCommand { // 定义枚举 HelperCommand
        Native, // 构造或分支 Native
        Official { fullscreen: bool }, // 构造或分支 Official
        LoadChannel(String), // 调用 LoadChannel
        Quality(String), // 调用 Quality
        Overlay(OverlayState), // 调用 Overlay
        TransitionDone, // 构造或分支 TransitionDone
        Fullscreen, // 构造或分支 Fullscreen
        Windowed, // 构造或分支 Windowed
        EmbedBounds(LiveEmbedViewport), // 同步主窗口内嵌舞台位置与显隐
        Pause(bool), // 暂停或恢复官方播放器
        Volume(f64), // 调用 Volume
        Mute(bool), // 调用 Mute
        Stop, // 构造或分支 Stop
    } // 结束代码块

    #[derive(Debug, Clone, Copy)] // 派生常用特征实现
    enum HostControl { // 定义枚举 HostControl
        Escape, // 构造或分支 Escape
        Exit, // 构造或分支 Exit
    } // 结束代码块

    #[derive(Default)] // 派生常用特征实现
    struct TransitionState { // 定义结构体 TransitionState
        active: bool, // 字段/参数 active
        done: bool, // 字段/参数 done
        started_at: Option<Instant>, // 字段/参数 started_at
        done_at: Option<Instant>, // 字段/参数 done_at
        last_raised_at: Option<Instant>, // 字段/参数 last_raised_at
    } // 结束代码块

    struct EpgResult { // 定义结构体 EpgResult
        generation: u64, // 字段/参数 generation
        pid: String, // 字段/参数 pid
        result: Result<Vec<EpgProgram>, String>, // 字段/参数 result
    } // 结束代码块

    #[derive(Clone, Copy)] // 派生常用特征实现
    struct ScreenBounds { // 定义结构体 ScreenBounds
        x: i32, // 字段/参数 x
        y: i32, // 字段/参数 y
        width: u32, // 字段/参数 width
        height: u32, // 字段/参数 height
    } // 结束代码块

    pub(crate) fn run_helper_cli(pid: &str) -> i32 { // 定义公开函数 run_helper_cli
        match run(pid) { // 模式匹配分支
            Ok(()) => 0, // 返回成功结果
            Err(error) => { // 返回错误结果
                emit(&serde_json::json!({ // 调用 emit
                    "type": "host_error", // 执行语句
                    "message": error, // 执行语句
                })); // 执行语句
                1 // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn run(pid: &str) -> Result<(), String> { // 定义函数 run
        let catalog = // 绑定变量 catalog
            ChannelCatalog::bundled().map_err(|error| format!("读取内置频道失败：{error}"))?; // 错误向上传播
        let channel = catalog // 绑定变量 channel
            .find_pid(pid) // 调用方法 find_pid
            .ok_or_else(|| "未知频道 PID".to_string())?; // 错误处理与转换
        let page_url = channel // 绑定变量 page_url
            .page_url() // 调用方法 page_url
            .map_err(|error| format!("生成官方页面地址失败：{error}"))?; // 错误处理与转换

        let event_loop = EventLoopBuilder::<HelperCommand>::with_user_event().build(); // 绑定变量 event_loop
        let proxy = event_loop.create_proxy(); // 绑定变量 proxy
        std::thread::spawn(move || { // 字段/参数 std
            use std::io::BufRead; // 引入模块 std::io::BufRead
            let stdin = std::io::stdin(); // 绑定变量 stdin
            for line in stdin.lock().lines() { // 遍历循环
                let Ok(line) = line else { // 绑定变量 Ok
                    break; // 跳出循环
                }; // 结束代码块
                let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else { // 绑定变量 Ok
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                let command = match value.get("cmd").and_then(serde_json::Value::as_str) { // 绑定变量 command
                    Some("native") => Some(HelperCommand::Native), // 构造有值选项
                    Some("official") => Some(HelperCommand::Official { // 构造有值选项
                        fullscreen: value // 字段/参数 fullscreen
                            .get("fullscreen") // 调用方法 get
                            .and_then(serde_json::Value::as_bool) // 映射转换值
                            .unwrap_or(true), // 调用方法 unwrap_or
                    }), // 执行语句
                    Some("load_channel") => Some(HelperCommand::LoadChannel( // 构造有值选项
                        value // 执行语句
                            .get("pid") // 调用方法 get
                            .and_then(serde_json::Value::as_str) // 映射转换值
                            .unwrap_or_default() // 调用方法 unwrap_or_default
                            .to_string(), // 类型/字符串转换
                    )), // 执行语句
                    Some("quality") => Some(HelperCommand::Quality( // 构造有值选项
                        value // 执行语句
                            .get("definition") // 调用方法 get
                            .and_then(serde_json::Value::as_str) // 映射转换值
                            .unwrap_or_default() // 调用方法 unwrap_or_default
                            .to_string(), // 类型/字符串转换
                    )), // 执行语句
                    Some("overlay") => serde_json::from_value::<OverlayState>( // 构造有值选项
                        value.get("state").cloned().unwrap_or_default(), // 执行语句
                    ) // 结束代码块
                    .ok() // 调用方法 ok
                    .map(HelperCommand::Overlay), // 映射转换值
                    Some("transition_done") => Some(HelperCommand::TransitionDone), // 构造有值选项
                    Some("fullscreen") => Some(HelperCommand::Fullscreen), // 构造有值选项
                    Some("windowed") => Some(HelperCommand::Windowed), // 构造有值选项
                    Some("embed_bounds") => Some(HelperCommand::EmbedBounds(LiveEmbedViewport {
                        parent_hwnd: value
                            .get("parent_hwnd")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0) as isize,
                        x: value
                            .get("x")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0) as i32,
                        y: value
                            .get("y")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0) as i32,
                        width: value
                            .get("width")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0) as i32,
                        height: value
                            .get("height")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0) as i32,
                        visible: value
                            .get("visible")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                    })),
                    Some("pause") => Some(HelperCommand::Pause(
                        value
                            .get("paused")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                    )),
                    Some("volume") => Some(HelperCommand::Volume( // 构造有值选项
                        value // 执行语句
                            .get("volume") // 调用方法 get
                            .and_then(serde_json::Value::as_f64) // 映射转换值
                            .unwrap_or(80.0), // 调用方法 unwrap_or
                    )), // 执行语句
                    Some("mute") => Some(HelperCommand::Mute( // 构造有值选项
                        value // 执行语句
                            .get("mute") // 调用方法 get
                            .and_then(serde_json::Value::as_bool) // 映射转换值
                            .unwrap_or(false), // 调用方法 unwrap_or
                    )), // 执行语句
                    Some("stop") => Some(HelperCommand::Stop), // 构造有值选项
                    _ => None, // 匹配分支处理
                }; // 结束代码块
                if let Some(command) = command { // 模式匹配条件分支
                    if proxy.send_event(command).is_err() { // 条件判断
                        break; // 跳出循环
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块

        let window = WindowBuilder::new() // 绑定变量 window
            .with_title("Wallpaper Studio · 电视直播") // 调用方法 with_title
            .with_inner_size(LogicalSize::new(1280.0, 720.0)) // 调用方法 with_inner_size
            .with_visible(false) // 调用方法 with_visible
            .with_decorations(true) // 调用方法 with_decorations
            .build(&event_loop) // 调用方法 build
            .map_err(|error| format!("创建直播窗口失败：{error}"))?; // 错误处理与转换

        let overlay_html = overlay::build_html(&catalog, Some(pid))?; // 绑定变量 overlay_html
        let overlay_window = WindowBuilder::new() // 绑定变量 overlay_window
            .with_title("Wallpaper Studio · 直播控制") // 调用方法 with_title
            .with_inner_size(LogicalSize::new(470.0, 720.0)) // 调用方法 with_inner_size
            .with_visible(false) // 调用方法 with_visible
            .with_decorations(false) // 调用方法 with_decorations
            .with_resizable(false) // 调用方法 with_resizable
            .with_always_on_top(true) // 调用方法 with_always_on_top
            .with_skip_taskbar(true) // 调用方法 with_skip_taskbar
            .build(&event_loop) // 调用方法 build
            .map_err(|error| format!("创建直播控制面板失败：{error}"))?; // 错误处理与转换
        overlay_window.set_visible(false); // 执行语句
        let overlay_window_id = overlay_window.id(); // 绑定变量 overlay_window_id

        let screen = primary_screen_bounds(&event_loop); // 绑定变量 screen
        let transition_window = WindowBuilder::new() // 绑定变量 transition_window
            .with_title("Wallpaper Studio · 正在切换频道") // 调用方法 with_title
            .with_inner_size(PhysicalSize::new(screen.width, screen.height)) // 调用方法 with_inner_size
            .with_position(PhysicalPosition::new(screen.x, screen.y)) // 调用方法 with_position
            .with_visible(false) // 调用方法 with_visible
            .with_focused(false) // 调用方法 with_focused
            .with_focusable(false) // 调用方法 with_focusable
            .with_decorations(false) // 调用方法 with_decorations
            .with_resizable(false) // 调用方法 with_resizable
            .with_always_on_top(true) // 调用方法 with_always_on_top
            .with_skip_taskbar(true) // 调用方法 with_skip_taskbar
            .build(&event_loop) // 调用方法 build
            .map_err(|error| format!("创建切台过渡窗口失败：{error}"))?; // 错误处理与转换
        transition_window.set_visible(false); // 执行语句

        let bridge_events = Arc::new(Mutex::new(VecDeque::<String>::new())); // 绑定变量 bridge_events
        let handler_events = Arc::clone(&bridge_events); // 绑定变量 handler_events
        let control_events = Arc::new(Mutex::new(VecDeque::<HostControl>::new())); // 绑定变量 control_events
        let handler_controls = Arc::clone(&control_events); // 绑定变量 handler_controls
        let ipc = move |request: wry::http::Request<String>| { // 绑定变量 ipc
            let raw = request.body(); // 绑定变量 raw
            if raw.len() > 64 * 1024 { // 条件判断
                return; // 返回结果
            } // 结束代码块
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) { // 模式匹配条件分支
                let control = match value // 绑定变量 control
                    .get("type") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .unwrap_or_default() // 调用方法 unwrap_or_default
                { // 开始代码块
                    "host_escape" => Some(HostControl::Escape), // 匹配分支处理
                    "host_exit" => Some(HostControl::Exit), // 匹配分支处理
                    _ => None, // 匹配分支处理
                }; // 结束代码块
                if let Some(control) = control { // 模式匹配条件分支
                    if let Ok(mut events) = handler_controls.lock() { // 模式匹配条件分支
                        if events.len() < 32 { // 条件判断
                            events.push_back(control); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    return; // 返回结果
                } // 结束代码块
            } // 结束代码块
            if BridgeEvent::from_ipc(raw).is_ok() { // 条件判断
                if let Ok(mut events) = handler_events.lock() { // 模式匹配条件分支
                    if events.len() < 128 { // 条件判断
                        events.push_back(raw.clone()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }; // 结束代码块

        let transition_controls = Arc::clone(&control_events); // 绑定变量 transition_controls
        let transition_ipc = move |request: wry::http::Request<String>| { // 绑定变量 transition_ipc
            let raw = request.body(); // 绑定变量 raw
            if raw.len() > 64 * 1024 { // 条件判断
                return; // 返回结果
            } // 结束代码块
            let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else { // 绑定变量 Ok
                return; // 返回结果
            }; // 结束代码块
            let control = match value // 绑定变量 control
                .get("type") // 调用方法 get
                .and_then(serde_json::Value::as_str) // 映射转换值
                .unwrap_or_default() // 调用方法 unwrap_or_default
            { // 开始代码块
                "host_escape" => Some(HostControl::Escape), // 匹配分支处理
                "host_exit" => Some(HostControl::Exit), // 匹配分支处理
                _ => None, // 匹配分支处理
            }; // 结束代码块
            if let Some(control) = control { // 模式匹配条件分支
                if let Ok(mut events) = transition_controls.lock() { // 模式匹配条件分支
                    if events.len() < 32 { // 条件判断
                        events.push_back(control); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }; // 结束代码块

        let overlay_events = Arc::new(Mutex::new(VecDeque::<String>::new())); // 绑定变量 overlay_events
        let handler_overlay = Arc::clone(&overlay_events); // 绑定变量 handler_overlay
        let overlay_ipc = move |request: wry::http::Request<String>| { // 绑定变量 overlay_ipc
            let raw = request.body(); // 绑定变量 raw
            if raw.len() <= 64 * 1024 { // 条件判断
                if let Ok(mut events) = handler_overlay.lock() { // 模式匹配条件分支
                    if events.len() < 64 { // 条件判断
                        events.push_back(raw.clone()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        }; // 结束代码块

        let data_dir = webview_data_dir()?; // 绑定变量 data_dir
        std::fs::create_dir_all(&data_dir) // 字段/参数 std
            .map_err(|error| format!("创建 WebView2 数据目录失败：{error}"))?; // 错误处理与转换
        let mut web_context = wry::WebContext::new(Some(data_dir)); // 声明可变变量 web_context
        let webview = WebViewBuilder::new_with_web_context(&mut web_context) // 绑定变量 webview
            .with_url(&page_url) // 调用方法 with_url
            .with_autoplay(true) // 调用方法 with_autoplay
            .with_initialization_script(include_str!("../../../assets/live/auth_bridge.js")) // 调用方法 with_initialization_script
            .with_navigation_handler(|url| navigation_allowed(&url)) // 调用方法 with_navigation_handler
            .with_ipc_handler(ipc) // 调用方法 with_ipc_handler
            .build(&window) // 调用方法 build
            .map_err(|error| format!("创建 WebView2 失败：{error}"))?; // 错误处理与转换
        // 悬浮控制面板与切台过渡页共用主 WebContext：不会在 exe 旁生成
        // `<exe>.WebView2`，也避免为两个本地页面再建一套浏览器进程与 profile。
        let overlay_webview = WebViewBuilder::new_with_web_context(&mut web_context) // 绑定变量 overlay_webview
            .with_html(overlay_html) // 调用方法 with_html
            .with_ipc_handler(overlay_ipc) // 调用方法 with_ipc_handler
            .build(&overlay_window) // 调用方法 build
            .map_err(|error| format!("创建直播控制面板 WebView2 失败：{error}"))?; // 错误处理与转换
        let transition_webview = WebViewBuilder::new_with_web_context(&mut web_context) // 绑定变量 transition_webview
            .with_html(transition::build_html()) // 调用方法 with_html
            .with_ipc_handler(transition_ipc) // 调用方法 with_ipc_handler
            .build(&transition_window) // 调用方法 build
            .map_err(|error| format!("创建切台过渡页面失败：{error}"))?; // 错误处理与转换

        emit(&serde_json::json!({ "type": "host_ready" })); // 调用 emit
        let mut got_info = false; // 声明可变变量 got_info
        let mut official = false; // 声明可变变量 official
        let mut official_fullscreen = false; // 官方播放器是否处于全屏模式
        let mut official_embed_styled = false; // 是否已为内嵌模式应用无边框 owned-popup 样式
        let mut embed_vp = LiveEmbedViewport::default(); // 主窗口内嵌舞台区域
        let mut last_applied_embed: Option<(i32, i32, i32, i32, bool)> = None; // 上次应用的屏幕坐标
        let mut official_volume: f64 = 80.0; // 记录当前音量以便恢复播放时重新应用
        let mut official_muted = false; // 记录当前静音状态以便恢复播放时重新应用
        let mut deadline = Instant::now() + AUTH_TIMEOUT; // 声明可变变量 deadline
        let mut quality_deadline: Option<Instant> = None; // 声明可变变量 quality_deadline
        let mut exiting = false; // 声明可变变量 exiting
        let mut overlay_state = OverlayState::default(); // 声明可变变量 overlay_state
        let mut overlay_visible = false; // 声明可变变量 overlay_visible
        let mut overlay_hide_at: Option<Instant> = None; // 声明可变变量 overlay_hide_at
        let mut last_cursor: Option<(i32, i32)> = None; // 声明可变变量 last_cursor
        let mut last_input_tick = current_input_tick(); // 声明可变变量 last_input_tick
        let mut last_overlay_bounds: Option<ScreenRect> = None; // 声明可变变量 last_overlay_bounds
        let mut transition = TransitionState::default(); // 声明可变变量 transition
        let mut official_info_seen = false; // 声明可变变量 official_info_seen
        let mut official_ready = false; // 声明可变变量 official_ready
        let mut epg_cache: HashMap<String, (String, Vec<EpgProgram>)> = HashMap::new(); // 声明可变变量 epg_cache
        let (epg_tx, epg_rx) = mpsc::channel::<EpgResult>(); // 解构绑定变量
        let mut guide_generation = 0u64; // 声明可变变量 guide_generation
        let mut guide_request_pid: Option<String> = None; // 声明可变变量 guide_request_pid
        let screen_scale = event_loop // 绑定变量 screen_scale
            .primary_monitor() // 调用方法 primary_monitor
            .map(|monitor| monitor.scale_factor()) // 映射转换值
            .unwrap_or(1.0); // 调用方法 unwrap_or

        event_loop.run(move |event, _, control_flow| { // 执行语句
            *control_flow = ControlFlow::WaitUntil(Instant::now() + POLL_INTERVAL); // 赋值 *control_flow

            if quality_deadline.is_some_and(|limit| Instant::now() >= limit) { // 条件判断
                quality_deadline = None; // 赋值 quality_deadline
                got_info = true; // 赋值 got_info
                emit(&serde_json::json!({ // 调用 emit
                    "type": "host_quality_error", // 执行语句
                    "message": "清晰度请求超时，已保留当前画面", // 执行语句
                })); // 执行语句
            } // 结束代码块
            if !got_info && quality_deadline.is_none() && Instant::now() >= deadline { // 条件判断
                emit(&serde_json::json!({ // 调用 emit
                    "type": "host_error", // 执行语句
                    "message": "官方页面在 60 秒内未返回可用直播流", // 执行语句
                })); // 执行语句
                *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                return; // 返回结果
            } // 结束代码块

            let mut pending = Vec::new(); // 声明可变变量 pending
            if let Ok(mut events) = bridge_events.lock() { // 模式匹配条件分支
                while let Some(raw) = events.pop_front() { // 模式匹配循环
                    pending.push(raw); // 执行语句
                } // 结束代码块
            } // 结束代码块
            for raw in pending { // 遍历循环
                let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else { // 绑定变量 Ok
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                let kind = value // 绑定变量 kind
                    .get("type") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .unwrap_or_default(); // 调用方法 unwrap_or_default
                if kind == "live_info" { // 条件判断
                    got_info = true; // 赋值 got_info
                    quality_deadline = None; // 赋值 quality_deadline
                    official_info_seen = true; // 赋值 official_info_seen
                    official_ready = false; // 赋值 official_ready
                    pause_official(&webview); // 调用 pause_official
                } // 结束代码块
                if official_info_seen && kind == "playing" { // 条件判断
                    official_ready = true; // 赋值 official_ready
                } // 结束代码块
                if official_info_seen && kind == "video_size" { // 条件判断
                    let width = value // 绑定变量 width
                        .get("width") // 调用方法 get
                        .and_then(serde_json::Value::as_u64) // 映射转换值
                        .unwrap_or(0); // 调用方法 unwrap_or
                    let height = value // 绑定变量 height
                        .get("height") // 调用方法 get
                        .and_then(serde_json::Value::as_u64) // 映射转换值
                        .unwrap_or(0); // 调用方法 unwrap_or
                    if width > 0 && height > 0 { // 条件判断
                        official_ready = true; // 赋值 official_ready
                    } // 结束代码块
                } // 结束代码块
                emit(&serde_json::json!({ "type": "bridge", "payload": value })); // 调用 emit
            } // 结束代码块

            let mut pending_controls = Vec::new(); // 声明可变变量 pending_controls
            if let Ok(mut events) = control_events.lock() { // 模式匹配条件分支
                while let Some(control) = events.pop_front() { // 模式匹配循环
                    pending_controls.push(control); // 执行语句
                } // 结束代码块
            } // 结束代码块
            for control in pending_controls { // 遍历循环
                match control { // 模式匹配分支
                    HostControl::Escape => { // 匹配分支处理
                        // 全屏时按 Esc 先退回内嵌窗口，不直接结束直播会话。
                        if official && official_fullscreen && embed_vp.parent_hwnd != 0 {
                            official_fullscreen = false;
                            official_embed_styled = false;
                            last_applied_embed = None;
                            window.set_fullscreen(None);
                            hide_overlay(&overlay_window, &mut overlay_visible, &mut overlay_hide_at);
                            sync_official_embed(
                                &window,
                                &webview,
                                embed_vp,
                                &mut last_applied_embed,
                                &mut official_embed_styled,
                            );
                            emit(&serde_json::json!({
                                "type": "host_official",
                                "fullscreen": false,
                            }));
                            continue;
                        }
                        if !exiting { // 条件判断
                            exiting = true; // 赋值 exiting
                            emit(&serde_json::json!({ "type": "host_exit" })); // 调用 emit
                        } // 结束代码块
                        *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                        return; // 返回结果
                    } // 结束代码块
                    HostControl::Exit => { // 匹配分支处理
                        if !exiting { // 条件判断
                            exiting = true; // 赋值 exiting
                            emit(&serde_json::json!({ "type": "host_exit" })); // 调用 emit
                        } // 结束代码块
                        *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                        return; // 返回结果
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块

            let mut pending_overlay = Vec::new(); // 声明可变变量 pending_overlay
            if let Ok(mut events) = overlay_events.lock() { // 模式匹配条件分支
                while let Some(raw) = events.pop_front() { // 模式匹配循环
                    pending_overlay.push(raw); // 执行语句
                } // 结束代码块
            } // 结束代码块
            for raw in pending_overlay { // 遍历循环
                let Some(message) = overlay::OverlayMessage::parse(&raw) else { // 绑定变量 Some
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                match message { // 模式匹配分支
                    overlay::OverlayMessage::SelectChannel(target_pid) => { // 匹配分支处理
                        if let Some(channel) = catalog.find_pid(&target_pid) { // 模式匹配条件分支
                            show_transition( // 调用 show_transition
                                &transition_window, // 执行语句
                                &transition_webview, // 执行语句
                                &channel.name, // 执行语句
                                screen, // 传入或列举 screen
                                &mut transition, // 执行语句
                            ); // 执行语句
                        } // 结束代码块
                        official_info_seen = false; // 赋值 official_info_seen
                        official_ready = false; // 赋值 official_ready
                        hide_overlay( // 调用 hide_overlay
                            &overlay_window, // 执行语句
                            &mut overlay_visible, // 执行语句
                            &mut overlay_hide_at, // 执行语句
                        ); // 执行语句
                        emit(&serde_json::json!({ // 调用 emit
                            "type": "host_channel", // 执行语句
                            "pid": target_pid, // 执行语句
                        })); // 执行语句
                    } // 结束代码块
                    overlay::OverlayMessage::Quality(definition) => { // 匹配分支处理
                        emit(&serde_json::json!({ // 调用 emit
                            "type": "host_quality", // 执行语句
                            "definition": definition, // 执行语句
                        })); // 执行语句
                    } // 结束代码块
                    overlay::OverlayMessage::Windowed => { // 匹配分支处理
                        if official { // 条件判断
                            official_fullscreen = false;
                            official_embed_styled = false;
                            last_applied_embed = None;
                            window.set_fullscreen(None);
                            hide_overlay(&overlay_window, &mut overlay_visible, &mut overlay_hide_at);
                            if embed_vp.parent_hwnd != 0 {
                                sync_official_embed(
                                    &window,
                                    &webview,
                                    embed_vp,
                                    &mut last_applied_embed,
                                    &mut official_embed_styled,
                                );
                            } else {
                                show_official(&window, &webview, false);
                            }
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_official", // 执行语句
                                "fullscreen": false, // 执行语句
                            })); // 执行语句
                        } else { // 否则分支
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_fullscreen", // 执行语句
                                "fullscreen": false, // 执行语句
                            })); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    overlay::OverlayMessage::Fullscreen => { // 匹配分支处理
                        if official { // 条件判断
                            official_fullscreen = true;
                            official_embed_styled = false;
                            last_applied_embed = None;
                            show_official(&window, &webview, true); // 调用 show_official
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_official", // 执行语句
                                "fullscreen": true, // 执行语句
                            })); // 执行语句
                        } else { // 否则分支
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_fullscreen", // 执行语句
                                "fullscreen": true, // 执行语句
                            })); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    overlay::OverlayMessage::Exit => { // 匹配分支处理
                        if !exiting { // 条件判断
                            exiting = true; // 赋值 exiting
                            emit(&serde_json::json!({ "type": "host_exit" })); // 调用 emit
                        } // 结束代码块
                        *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                        return; // 返回结果
                    } // 结束代码块
                    overlay::OverlayMessage::Escape => { // 匹配分支处理
                        if !exiting { // 条件判断
                            exiting = true; // 赋值 exiting
                            emit(&serde_json::json!({ "type": "host_exit" })); // 调用 emit
                        } // 结束代码块
                        *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                        return; // 返回结果
                    } // 结束代码块
                    overlay::OverlayMessage::Close => { // 匹配分支处理
                        hide_overlay(&overlay_window, &mut overlay_visible, &mut overlay_hide_at); // 调用 hide_overlay
                    } // 结束代码块
                    overlay::OverlayMessage::Activity => { // 匹配分支处理
                        if overlay_visible { // 条件判断
                            overlay_hide_at = Some(Instant::now() + OVERLAY_HIDE_DELAY); // 赋值 overlay_hide_at
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块

            match event { // 模式匹配分支
                Event::UserEvent(command) => match command { // 匹配分支处理
                    HelperCommand::Native => { // 匹配分支处理
                        official = false; // 赋值 official
                        official_fullscreen = false;
                        official_embed_styled = false;
                        last_applied_embed = None;
                        window.set_fullscreen(None); // 执行语句
                        window.set_decorations(true); // 执行语句
                        hide_official_window(&window); // 无条件确保原生窗口隐藏
                        pause_official(&webview); // 调用 pause_official
                    } // 结束代码块
                    HelperCommand::Official { fullscreen: want } => { // 匹配分支处理
                        official = true; // 赋值 official
                        official_fullscreen = want;
                        official_embed_styled = false;
                        last_applied_embed = None;
                        if want || embed_vp.parent_hwnd == 0 {
                            show_official(&window, &webview, want);
                        } else {
                            sync_official_embed(
                                &window,
                                &webview,
                                embed_vp,
                                &mut last_applied_embed,
                                &mut official_embed_styled,
                            );
                            let script = "window.__yspSetNativeMode&&window.__yspSetNativeMode(false);\
                                          window.__yspUseOfficialPlayer&&window.__yspUseOfficialPlayer();\
                                          window.__yspFocusOfficialVideo&&window.__yspFocusOfficialVideo();";
                            let _ = webview.evaluate_script(script);
                        }
                        emit(&serde_json::json!({ // 调用 emit
                            "type": "host_official", // 执行语句
                            "fullscreen": want, // 执行语句
                        })); // 执行语句
                    } // 结束代码块
                    HelperCommand::LoadChannel(target_pid) => { // 匹配分支处理
                        if let Some(channel) = catalog.find_pid(&target_pid) { // 模式匹配条件分支
                            if overlay_state.fullscreen {
                                show_transition(
                                    &transition_window,
                                    &transition_webview,
                                    &channel.name,
                                    screen,
                                    &mut transition,
                                );
                            }
                            official_info_seen = false; // 赋值 official_info_seen
                            official_ready = false; // 赋值 official_ready
                            match channel.page_url() { // 模式匹配分支
                                Ok(target_url) => { // 返回成功结果
                                    if let Ok(mut events) = bridge_events.lock() { // 模式匹配条件分支
                                        events.clear(); // 执行语句
                                    } // 结束代码块
                                    pause_official(&webview); // 调用 pause_official
                                    if let Err(error) = webview.load_url(&target_url) { // 模式匹配条件分支
                                        emit(&serde_json::json!({ // 调用 emit
                                            "type": "host_error", // 执行语句
                                            "message": format!("切换频道页面失败：{error}"), // 执行语句
                                        })); // 执行语句
                                    } else { // 否则分支
                                        got_info = false; // 赋值 got_info
                                        quality_deadline = None; // 赋值 quality_deadline
                                        deadline = Instant::now() + AUTH_TIMEOUT; // 赋值 deadline
                                    } // 结束代码块
                                } // 结束代码块
                                Err(error) => emit(&serde_json::json!({ // 返回错误结果
                                    "type": "host_error", // 执行语句
                                    "message": format!("生成官方页面地址失败：{error}"), // 执行语句
                                })), // 执行语句
                            } // 结束代码块
                        } else { // 否则分支
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_error", // 执行语句
                                "message": "频道不存在或目录已损坏", // 执行语句
                            })); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    HelperCommand::Quality(definition) => { // 匹配分支处理
                        if let Ok(quoted) = serde_json::to_string(&definition) { // 模式匹配条件分支
                            got_info = false; // 赋值 got_info
                            quality_deadline = Some(Instant::now() + QUALITY_TIMEOUT); // 赋值 quality_deadline
                            let script = format!( // 绑定变量 script
                                "(function(){{try{{return (window.__yspApplyLiveQuality&&\
                                 window.__yspApplyLiveQuality({quoted}))?'ok':'unsupported';}}\
                                 catch(_){{return 'error';}}}})();" // 调用 catch
                            ); // 执行语句
                            let callback_definition = definition.clone(); // 绑定变量 callback_definition
                            if webview // 条件判断
                                .evaluate_script_with_callback(&script, move |result| { // 调用方法 evaluate_script_with_callback
                                    if result.contains("unsupported") || result.contains("error") { // 条件判断
                                        emit(&serde_json::json!({ // 调用 emit
                                            "type": "host_quality_error", // 执行语句
                                            "message": format!( // 执行语句
                                                "「{callback_definition}」清晰度请求未被官方页面接受" // 执行语句
                                            ), // 结束代码块
                                        })); // 执行语句
                                    } // 结束代码块
                                }) // 结束代码块
                                .is_err() // 调用方法 is_err
                            { // 开始代码块
                                emit(&serde_json::json!({ // 调用 emit
                                    "type": "host_quality_error", // 执行语句
                                    "message": "无法向官方页面请求清晰度", // 执行语句
                                })); // 执行语句
                            } // 结束代码块
                        } else { // 否则分支
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_quality_error", // 执行语句
                                "message": "清晰度参数无效", // 执行语句
                            })); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    HelperCommand::TransitionDone => { // 匹配分支处理
                        transition.done = true; // 赋值 transition.done
                        transition.done_at = Some(Instant::now()); // 赋值 transition.done_at
                    } // 结束代码块
                    HelperCommand::Overlay(state) => { // 匹配分支处理
                        let channel_changed = overlay_state.channel != state.channel; // 绑定变量 channel_changed
                        overlay_state = state; // 赋值 overlay_state
                        sync_overlay(&overlay_webview, &overlay_state); // 调用 sync_overlay
                        if channel_changed { // 条件判断
                            request_guide( // 调用 request_guide
                                &overlay_webview, // 执行语句
                                &overlay_state, // 执行语句
                                &mut epg_cache, // 执行语句
                                &epg_tx, // 执行语句
                                &mut guide_generation, // 执行语句
                                &mut guide_request_pid, // 执行语句
                            ); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    HelperCommand::Fullscreen => { // 匹配分支处理
                        if official { // 条件判断
                            official_fullscreen = true;
                            official_embed_styled = false;
                            last_applied_embed = None;
                            show_official(&window, &webview, true); // 调用 show_official
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_official", // 执行语句
                                "fullscreen": true, // 执行语句
                            })); // 执行语句
                        } else { // 否则分支
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_fullscreen", // 执行语句
                                "fullscreen": true, // 执行语句
                            })); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    HelperCommand::Windowed => { // 匹配分支处理
                        if official { // 条件判断
                            official_fullscreen = false;
                            official_embed_styled = false;
                            last_applied_embed = None;
                            window.set_fullscreen(None);
                            hide_overlay(&overlay_window, &mut overlay_visible, &mut overlay_hide_at);
                            if embed_vp.parent_hwnd != 0 {
                                sync_official_embed(
                                    &window,
                                    &webview,
                                    embed_vp,
                                    &mut last_applied_embed,
                                    &mut official_embed_styled,
                                );
                            } else {
                                show_official(&window, &webview, false);
                            }
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_official", // 执行语句
                                "fullscreen": false, // 执行语句
                            })); // 执行语句
                        } else { // 否则分支
                            emit(&serde_json::json!({ // 调用 emit
                                "type": "host_fullscreen", // 执行语句
                                "fullscreen": false, // 执行语句
                            })); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    HelperCommand::EmbedBounds(vp) => {
                        embed_vp = vp;
                        if official && !official_fullscreen {
                            sync_official_embed(
                                &window,
                                &webview,
                                embed_vp,
                                &mut last_applied_embed,
                                &mut official_embed_styled,
                            );
                        }
                    }
                    HelperCommand::Pause(paused) => {
                        if paused {
                            let _ = webview.evaluate_script(
                                "document.querySelectorAll('video,audio').forEach(function(v){\
                                 try{v.pause();}catch(_){}});",
                            );
                        } else if official {
                            let vol = official_volume.clamp(0.0, 100.0) / 100.0;
                            let muted = if official_muted { "true" } else { "false" };
                            let script = format!(
                                "(function(){{\
                                  try{{\
                                    if(window.__yspRecoverOfficialVideo){{window.__yspRecoverOfficialVideo();}}\
                                    else if(window.__yspResumeOfficialVideo){{window.__yspResumeOfficialVideo();}}\
                                    else{{document.querySelectorAll('video').forEach(function(v){{var r=v.play();if(r&&r.catch)r.catch(function(){{}});}});}}\
                                  }}catch(_){{}}\
                                  document.querySelectorAll('video,audio').forEach(function(v){{\
                                    try{{v.volume={vol:.3};v.muted={muted};}}catch(_){{}}\
                                  }});\
                                }})();"
                            );
                            let _ = webview.evaluate_script(&script);
                        }
                    }
                    HelperCommand::Volume(volume) => { // 匹配分支处理
                        official_volume = volume.clamp(0.0, 100.0);
                        let volume = official_volume / 100.0; // 绑定变量 volume
                        let script = format!( // 绑定变量 script
                            "document.querySelectorAll('video,audio').forEach(function(v){{\
                             try{{v.volume={volume:.3};}}catch(_){{}}}});" // 执行语句
                        ); // 执行语句
                        let _ = webview.evaluate_script(&script); // 绑定变量 _
                    } // 结束代码块
                    HelperCommand::Mute(mute) => { // 匹配分支处理
                        official_muted = mute;
                        let flag = if mute { "true" } else { "false" };
                        let script = format!( // 绑定变量 script
                            "window.__yspHostMuted={flag};document.querySelectorAll('video,audio').forEach(function(v){{\
                             try{{v.muted={flag};}}catch(_){{}}}});" // 执行语句
                        ); // 执行语句
                        let _ = webview.evaluate_script(&script); // 绑定变量 _
                    } // 结束代码块
                    HelperCommand::Stop => { // 匹配分支处理
                        exiting = true; // 赋值 exiting
                        *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                    } // 结束代码块
                }, // 结束代码块
                Event::WindowEvent { // 执行语句
                    window_id, // 传入或列举 window_id
                    event: WindowEvent::CloseRequested, // 字段/参数 event
                    .. // 链式调用
                } => { // 匹配分支处理
                    if window_id == overlay_window_id { // 条件判断
                        hide_overlay( // 调用 hide_overlay
                            &overlay_window, // 执行语句
                            &mut overlay_visible, // 执行语句
                            &mut overlay_hide_at, // 执行语句
                        ); // 执行语句
                        return; // 返回结果
                    } // 结束代码块
                    if !exiting { // 条件判断
                        exiting = true; // 赋值 exiting
                        emit(&serde_json::json!({ "type": "host_closed" })); // 调用 emit
                    } // 结束代码块
                    *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块

            while let Ok(result) = epg_rx.try_recv() { // 模式匹配循环
                if result.generation != guide_generation { // 条件判断
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                if overlay_state.channel.as_deref() != Some(result.pid.as_str()) { // 条件判断
                    guide_request_pid = None; // 赋值 guide_request_pid
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                guide_request_pid = None; // 赋值 guide_request_pid
                match result.result { // 模式匹配分支
                    Ok(programs) => { // 返回成功结果
                        let status = if programs.is_empty() { "empty" } else { "ready" }; // 绑定变量 status
                        epg_cache.insert( // 执行语句
                            result.pid.clone(), // 执行语句
                            (guide::today_key(), programs.clone()), // 执行语句
                        ); // 执行语句
                        set_guide(&overlay_webview, &result.pid, &programs, status, ""); // 调用 set_guide
                    } // 结束代码块
                    Err(error) => { // 返回错误结果
                        set_guide(&overlay_webview, &result.pid, &[], "error", &error); // 调用 set_guide
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块

            if transition.active { // 条件判断
                let should_raise = transition // 绑定变量 should_raise
                    .last_raised_at // 调用方法 last_raised_at
                    .is_none_or(|raised| raised.elapsed() >= TRANSITION_RAISE_INTERVAL); // 调用方法 is_none_or
                if should_raise { // 条件判断
                    raise_topmost(&transition_window); // 调用 raise_topmost
                    transition.last_raised_at = Some(Instant::now()); // 赋值 transition.last_raise...
                } // 结束代码块
                let native_settled = transition.done // 绑定变量 native_settled
                    && !official // 执行语句
                    && transition // 执行语句
                        .done_at // 调用方法 done_at
                        .is_some_and(|done| done.elapsed() >= TRANSITION_NATIVE_SETTLE); // 调用方法 is_some_and
                let official_settled = transition.done && official && official_ready; // 绑定变量 official_settled
                let timed_out = transition // 绑定变量 timed_out
                    .started_at // 调用方法 started_at
                    .is_some_and(|started| started.elapsed() >= TRANSITION_TIMEOUT); // 调用方法 is_some_and
                if native_settled || official_settled || timed_out { // 条件判断
                    hide_transition(&transition_window, &mut transition); // 调用 hide_transition
                } // 结束代码块
            } // 结束代码块

            // 内嵌模式下以高频率跟随主窗口移动/缩放/最小化，避免跨进程 SetParent 导致 COM 死锁。
            if official && !official_fullscreen && embed_vp.parent_hwnd != 0 {
                sync_official_embed(
                    &window,
                    &webview,
                    embed_vp,
                    &mut last_applied_embed,
                    &mut official_embed_styled,
                );
                *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(16));
            }

            // 仅在全屏模式下启用悬浮控制面板，内嵌模式使用主界面自带控制坞。
            let playback_bounds = if !overlay_state.fullscreen {
                None
            } else {
                match overlay_state.mode.as_deref() {
                    Some("native") => overlay_state
                        .player_pid
                        .and_then(|pid| process_window_rect(pid, screen_scale)),
                    Some("official") => {
                        if official && window.is_visible() {
                            window_rect(&window)
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            };
            let foreground_ok = foreground_pid().is_some_and(|pid| { // 绑定变量 foreground_ok
                pid == std::process::id() || Some(pid) == overlay_state.player_pid // 执行语句
            }); // 结束代码块
            let cursor = cursor_position(); // 绑定变量 cursor
            let cursor_moved = cursor.is_some() && cursor != last_cursor; // 绑定变量 cursor_moved
            last_cursor = cursor; // 赋值 last_cursor
            let input_tick = current_input_tick(); // 绑定变量 input_tick
            let input_active = matches!( // 绑定变量 input_active
                (last_input_tick, input_tick), // 执行语句
                (Some(previous), Some(current)) if current != previous // 执行语句
            ); // 执行语句
            if input_tick.is_some() { // 条件判断
                last_input_tick = input_tick; // 赋值 last_input_tick
            } // 结束代码块

            let overlay_rect = window_rect(&overlay_window); // 绑定变量 overlay_rect
            let cursor_on_overlay = cursor // 绑定变量 cursor_on_overlay
                .zip(overlay_rect) // 调用方法 zip
                .is_some_and(|((x, y), rect)| rect.contains(x, y)); // 调用方法 is_some_and

            if let Some(bounds) = playback_bounds { // 模式匹配条件分支
                let cursor_on_video = cursor.is_some_and(|(x, y)| bounds.contains(x, y)); // 绑定变量 cursor_on_video
                // 鼠标移动只在画面/面板范围内唤出；键盘按键、点击或滚轮即使
                // 指针没有移动，也视为对前台播放器的操作并刷新面板计时。
                let pointer_activity = cursor_moved && (cursor_on_video || cursor_on_overlay); // 绑定变量 pointer_activity
                let keyboard_activity = input_active && !cursor_moved; // 绑定变量 keyboard_activity
                let should_show = foreground_ok // 绑定变量 should_show
                    && !transition.active // 执行语句
                    && (pointer_activity || keyboard_activity); // 执行语句
                if should_show { // 条件判断
                    layout_overlay(&overlay_window, bounds); // 调用 layout_overlay
                    if !overlay_visible { // 条件判断
                        overlay_window.set_visible(true); // 执行语句
                        overlay_visible = true; // 赋值 overlay_visible
                        sync_overlay(&overlay_webview, &overlay_state); // 调用 sync_overlay
                        request_guide( // 调用 request_guide
                            &overlay_webview, // 执行语句
                            &overlay_state, // 执行语句
                            &mut epg_cache, // 执行语句
                            &epg_tx, // 执行语句
                            &mut guide_generation, // 执行语句
                            &mut guide_request_pid, // 执行语句
                        ); // 执行语句
                    } // 结束代码块
                    overlay_hide_at = Some(Instant::now() + OVERLAY_HIDE_DELAY); // 赋值 overlay_hide_at
                    last_overlay_bounds = Some(bounds); // 赋值 last_overlay_bounds
                } else if overlay_visible && last_overlay_bounds != Some(bounds) { // 否则若满足条件
                    layout_overlay(&overlay_window, bounds); // 调用 layout_overlay
                    last_overlay_bounds = Some(bounds); // 赋值 last_overlay_bounds
                } // 结束代码块
            } // 结束代码块

            if overlay_visible { // 条件判断
                let expired = overlay_hide_at.is_some_and(|limit| Instant::now() >= limit); // 绑定变量 expired
                if !foreground_ok // 条件判断
                    || expired // 执行语句
                    || playback_bounds.is_none() // 执行语句
                    || transition.active // 执行语句
                { // 开始代码块
                    hide_overlay( // 调用 hide_overlay
                        &overlay_window, // 执行语句
                        &mut overlay_visible, // 执行语句
                        &mut overlay_hide_at, // 执行语句
                    ); // 执行语句
                    last_overlay_bounds = None; // 赋值 last_overlay_bounds
                } // 结束代码块
            } // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    fn webview_data_dir() -> Result<PathBuf, String> { // 定义函数 webview_data_dir
        if let Some(dir) = std::env::var_os("WALLPAPER_WEBVIEW_DATA_DIR") { // 模式匹配条件分支
            if !dir.is_empty() { // 条件判断
                return Ok(PathBuf::from(dir)); // 返回结果
            } // 结束代码块
        } // 结束代码块
        std::env::var_os("LOCALAPPDATA") // 字段/参数 std
            .map(PathBuf::from) // 映射转换值
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from)) // 调用方法 or_else
            .map(|base| base.join("wallpaper-rs").join("webview2")) // 映射转换值
            .ok_or_else(|| "无法确定 WebView2 数据目录".to_string()) // 错误处理与转换
    } // 结束代码块

    fn pause_official(webview: &wry::WebView) { // 定义函数 pause_official
        let script = "window.__yspSetNativeMode&&window.__yspSetNativeMode(true);\
                      window.__yspPauseOfficialVideo&&window.__yspPauseOfficialVideo();"; // 执行语句
        let _ = webview.evaluate_script(script); // 绑定变量 _
    } // 结束代码块

    fn hide_official_window(window: &tao::window::Window) {
        window.set_visible(false);
        let hwnd = window.hwnd() as Hwnd;
        unsafe {
            ShowWindow(hwnd, SW_HIDE);
        }
    }

    fn show_official(window: &tao::window::Window, webview: &wry::WebView, fullscreen: bool) { // 定义函数 show_official
        let hwnd = window.hwnd() as Hwnd;
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, 0);
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            SetWindowLongPtrW(hwnd, GWL_STYLE, (style & !WS_POPUP) as isize);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                ((ex & !WS_EX_TOOLWINDOW) | WS_EX_APPWINDOW) as isize,
            );
        }
        window.set_visible(true); // 执行语句
        if fullscreen { // 条件判断
            window.set_decorations(false); // 执行语句
            window.set_fullscreen(Some(Fullscreen::Borderless(None))); // 执行语句
        } else { // 否则分支
            window.set_fullscreen(None); // 执行语句
            window.set_decorations(true); // 执行语句
            window.set_inner_size(PhysicalSize::new(1280, 720)); // 执行语句
        } // 结束代码块
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
        }
        let size = window.inner_size();
        if size.width > 0 && size.height > 0 {
            let _ = webview.set_bounds(wry::Rect {
                position: wry::dpi::PhysicalPosition::new(0, 0).into(),
                size: wry::dpi::PhysicalSize::new(size.width, size.height).into(),
            });
        }
        window.set_focus(); // 执行语句
        let script = "window.__yspSetNativeMode&&window.__yspSetNativeMode(false);\
                      window.__yspUseOfficialPlayer&&window.__yspUseOfficialPlayer();\
                      window.__yspFocusOfficialVideo&&window.__yspFocusOfficialVideo();"; // 执行语句
        let _ = webview.evaluate_script(script); // 绑定变量 _
    } // 结束代码块

    const GWL_STYLE: i32 = -16;
    const GWLP_HWNDPARENT: i32 = -8;
    const GWL_EXSTYLE: i32 = -20;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_CLIPCHILDREN: u32 = 0x0200_0000;
    const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_THICKFRAME: u32 = 0x0004_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const WS_DLGFRAME: u32 = 0x0040_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_MINIMIZEBOX: u32 = 0x0002_0000;
    const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
    const WS_EX_DLGMODALFRAME: u32 = 0x0000_0001;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const WS_EX_WINDOWEDGE: u32 = 0x0000_0100;
    const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
    const WS_EX_STATICEDGE: u32 = 0x0002_0000;
    const WS_EX_APPWINDOW: u32 = 0x0004_0000;
    const WS_EX_LAYERED: u32 = 0x0008_0000;
    const LWA_ALPHA: u32 = 0x0000_0002;
    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    const SW_SHOW: i32 = 5;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const GW_HWNDPREV: u32 = 3;

    unsafe fn parent_visible_client_size(parent: Hwnd) -> Option<(i32, i32)> {
        if parent == 0
            || IsWindow(parent) == 0
            || IsWindowVisible(parent) == 0
            || IsIconic(parent) != 0
        {
            return None;
        }
        let ex = GetWindowLongPtrW(parent, GWL_EXSTYLE) as u32;
        if ex & WS_EX_LAYERED != 0 {
            let mut key: u32 = 0;
            let mut alpha: u8 = 255;
            let mut flags: u32 = 0;
            if GetLayeredWindowAttributes(parent, &mut key, &mut alpha, &mut flags) != 0
                && (flags & LWA_ALPHA) != 0
                && alpha == 0
            {
                return None;
            }
        }
        let mut client = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetClientRect(parent, &mut client) == 0 {
            return None;
        }
        let cw = client.right - client.left;
        let ch = client.bottom - client.top;
        if cw <= 1 || ch <= 1 {
            return None;
        }
        Some((cw, ch))
    }

    /// 将官方 WebView2 宿主窗口作为主窗口的无边框 owned popup 精确贴合到内嵌舞台。
    fn sync_official_embed(
        window: &tao::window::Window,
        webview: &wry::WebView,
        vp: LiveEmbedViewport,
        last: &mut Option<(i32, i32, i32, i32, bool)>,
        embed_styled: &mut bool,
    ) {
        let hwnd = window.hwnd() as Hwnd;
        let clamped = if vp.visible {
            unsafe { parent_visible_client_size(vp.parent_hwnd) }
                .and_then(|(cw, ch)| clamp_embed_rect(vp, cw, ch))
        } else {
            None
        };
        let Some((cx, cy, cw, ch)) = clamped else {
            let currently_visible = unsafe { IsWindowVisible(hwnd) != 0 };
            if currently_visible || last.is_none_or(|(_, _, _, _, vis)| vis) {
                hide_official_window(window);
                *last = Some((0, 0, 0, 0, false));
            }
            return;
        };
        let mut origin = Point { x: cx, y: cy };
        let ok = unsafe { ClientToScreen(vp.parent_hwnd, &mut origin) != 0 };
        if !ok {
            return;
        }
        let key = (origin.x, origin.y, cw, ch, true);
        let was_visible = unsafe { IsWindowVisible(hwnd) != 0 };
        if *last == Some(key) && *embed_styled && was_visible {
            return;
        }
        let size_changed = last.is_none_or(|(_, _, pw, ph, vis)| !vis || pw != cw || ph != ch);
        let style_just_applied = !*embed_styled;
        if style_just_applied {
            window.set_fullscreen(None);
            window.set_decorations(false);
            unsafe {
                let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
                let stripped_style = (style
                    & !(WS_CAPTION
                        | WS_THICKFRAME
                        | WS_BORDER
                        | WS_DLGFRAME
                        | WS_SYSMENU
                        | WS_MINIMIZEBOX
                        | WS_MAXIMIZEBOX))
                    | WS_POPUP
                    | WS_CLIPCHILDREN
                    | WS_CLIPSIBLINGS;
                SetWindowLongPtrW(hwnd, GWL_STYLE, stripped_style as isize);
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
                let stripped_ex = (ex
                    & !(WS_EX_APPWINDOW
                        | WS_EX_WINDOWEDGE
                        | WS_EX_DLGMODALFRAME
                        | WS_EX_CLIENTEDGE
                        | WS_EX_STATICEDGE))
                    | WS_EX_TOOLWINDOW;
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, stripped_ex as isize);
                SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, vp.parent_hwnd);
            }
            *embed_styled = true;
        }
        unsafe {
            let mut flags = SWP_NOACTIVATE;
            if style_just_applied {
                flags |= SWP_FRAMECHANGED;
            }
            let insert_after = if !was_visible || style_just_applied {
                let prev = GetWindow(vp.parent_hwnd, GW_HWNDPREV);
                if prev == hwnd {
                    flags |= SWP_NOZORDER;
                    std::ptr::null_mut()
                } else {
                    prev as *mut std::ffi::c_void
                }
            } else {
                flags |= SWP_NOZORDER;
                std::ptr::null_mut()
            };
            SetWindowPos(
                hwnd as *mut std::ffi::c_void,
                insert_after,
                origin.x,
                origin.y,
                cw,
                ch,
                flags,
            );
            if !was_visible {
                // 不调用 tao 的 window.set_visible(true)，避免其内部 apply_diff
                // 把刚剥离的无边框 GWL_STYLE / GWL_EXSTYLE 覆盖回去。
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
        if size_changed || !was_visible || style_just_applied {
            let _ = webview.set_bounds(wry::Rect {
                position: wry::dpi::PhysicalPosition::new(0, 0).into(),
                size: wry::dpi::PhysicalSize::new(cw as u32, ch as u32).into(),
            });
        }
        if !was_visible {
            let _ = webview
                .evaluate_script("window.__yspFocusOfficialVideo&&window.__yspFocusOfficialVideo();");
        }
        *last = Some(key);
    }

    #[derive(Clone, Copy, Debug, PartialEq)] // 派生常用特征实现
    struct ScreenRect { // 定义结构体 ScreenRect
        x: i32, // 字段/参数 x
        y: i32, // 字段/参数 y
        width: u32, // 字段/参数 width
        height: u32, // 字段/参数 height
        scale: f64, // 字段/参数 scale
    } // 结束代码块

    impl ScreenRect { // 实现方法或特征
        fn contains(self, x: i32, y: i32) -> bool { // 定义函数 contains
            x >= self.x // 执行语句
                && y >= self.y // 执行语句
                && x < self.x + self.width as i32 // 执行语句
                && y < self.y + self.height as i32 // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn window_rect(window: &Window) -> Option<ScreenRect> { // 定义函数 window_rect
        let position = window.outer_position().ok()?; // 绑定变量 position
        let size = window.inner_size(); // 绑定变量 size
        if size.width == 0 || size.height == 0 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        Some(ScreenRect { // 构造有值选项
            x: position.x, // 字段/参数 x
            y: position.y, // 字段/参数 y
            width: size.width, // 字段/参数 width
            height: size.height, // 字段/参数 height
            scale: window.scale_factor(), // 字段/参数 scale
        }) // 结束代码块
    } // 结束代码块

    fn primary_screen_bounds( // 定义函数 primary_screen_bounds
        event_loop: &tao::event_loop::EventLoop<HelperCommand>, // 字段/参数 event_loop
    ) -> ScreenBounds { // 执行语句
        if let Some(monitor) = event_loop.primary_monitor() { // 模式匹配条件分支
            let position = monitor.position(); // 绑定变量 position
            let size = monitor.size(); // 绑定变量 size
            if size.width > 0 && size.height > 0 { // 条件判断
                return ScreenBounds { // 返回结果
                    x: position.x, // 字段/参数 x
                    y: position.y, // 字段/参数 y
                    width: size.width, // 字段/参数 width
                    height: size.height, // 字段/参数 height
                }; // 结束代码块
            } // 结束代码块
        } // 结束代码块
        ScreenBounds { // 构造或分支 ScreenBounds
            x: 0, // 字段/参数 x
            y: 0, // 字段/参数 y
            width: 1280, // 字段/参数 width
            height: 720, // 字段/参数 height
        } // 结束代码块
    } // 结束代码块

    fn show_transition( // 定义函数 show_transition
        window: &Window, // 字段/参数 window
        webview: &WebView, // 字段/参数 webview
        channel_name: &str, // 字段/参数 channel_name
        screen: ScreenBounds, // 字段/参数 screen
        state: &mut TransitionState, // 字段/参数 state
    ) { // 执行语句
        window.set_outer_position(PhysicalPosition::new(screen.x, screen.y)); // 执行语句
        window.set_inner_size(PhysicalSize::new(screen.width.max(1), screen.height.max(1))); // 执行语句
        window.set_always_on_top(true); // 执行语句
        let script = transition::channel_script(channel_name); // 绑定变量 script
        let _ = webview.evaluate_script(&script); // 绑定变量 _
        window.set_visible(true); // 执行语句
        raise_topmost(window); // 调用 raise_topmost
        let now = Instant::now(); // 绑定变量 now
        state.active = true; // 赋值 state.active
        state.done = false; // 赋值 state.done
        state.started_at = Some(now); // 赋值 state.started_at
        state.done_at = None; // 赋值 state.done_at
        state.last_raised_at = Some(now); // 赋值 state.last_raised_at
    } // 结束代码块

    fn hide_transition(window: &Window, state: &mut TransitionState) { // 定义函数 hide_transition
        if !state.active { // 条件判断
            return; // 返回结果
        } // 结束代码块
        window.set_visible(false); // 执行语句
        *state = TransitionState::default(); // 赋值 *state
    } // 结束代码块

    fn set_guide( // 定义函数 set_guide
        webview: &WebView, // 字段/参数 webview
        pid: &str, // 字段/参数 pid
        programs: &[EpgProgram], // 字段/参数 programs
        status: &str, // 字段/参数 status
        message: &str, // 字段/参数 message
    ) { // 执行语句
        if let Ok(script) = overlay::guide_script(pid, programs, status, message) { // 模式匹配条件分支
            let _ = webview.evaluate_script(&script); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    fn request_guide( // 定义函数 request_guide
        webview: &WebView, // 字段/参数 webview
        state: &OverlayState, // 字段/参数 state
        cache: &mut HashMap<String, (String, Vec<EpgProgram>)>, // 字段/参数 cache
        tx: &mpsc::Sender<EpgResult>, // 字段/参数 tx
        generation: &mut u64, // 字段/参数 generation
        pending: &mut Option<String>, // 字段/参数 pending
    ) { // 执行语句
        let Some(pid) = state // 绑定变量 Some
            .channel // 调用方法 channel
            .as_deref() // 调用方法 as_deref
            .filter(|pid| !pid.is_empty()) // 按条件过滤
            .map(str::to_string) // 映射转换值
        else { // 否则分支
            set_guide(webview, "", &[], "idle", ""); // 调用 set_guide
            *pending = None; // 赋值 *pending
            return; // 返回结果
        }; // 结束代码块

        let date = guide::today_key(); // 绑定变量 date
        if let Some((cached_date, programs)) = cache.get(&pid) { // 模式匹配条件分支
            if cached_date == &date { // 条件判断
                let status = if programs.is_empty() { // 绑定变量 status
                    "empty" // 执行语句
                } else { // 否则分支
                    "ready" // 执行语句
                }; // 结束代码块
                set_guide(webview, &pid, programs, status, ""); // 调用 set_guide
                return; // 返回结果
            } // 结束代码块
        } // 结束代码块
        if pending.as_deref() == Some(pid.as_str()) { // 条件判断
            return; // 返回结果
        } // 结束代码块

        *generation = generation.wrapping_add(1); // 赋值 *generation
        let request_generation = *generation; // 绑定变量 request_generation
        *pending = Some(pid.clone()); // 赋值 *pending
        set_guide(webview, &pid, &[], "loading", ""); // 调用 set_guide
        let tx = tx.clone(); // 绑定变量 tx
        std::thread::spawn(move || { // 字段/参数 std
            let result = guide::fetch_today(&pid); // 绑定变量 result
            let _ = tx.send(EpgResult { // 绑定变量 _
                generation: request_generation, // 字段/参数 generation
                pid, // 传入或列举 pid
                result, // 传入或列举 result
            }); // 结束代码块
        }); // 结束代码块
    } // 结束代码块

    fn layout_overlay(window: &Window, bounds: ScreenRect) { // 定义函数 layout_overlay
        let scale = bounds.scale.max(1.0); // 绑定变量 scale
        let margin = (12.0 * scale) as u32; // 绑定变量 margin
        let max_width = bounds.width.saturating_sub(margin * 2).max(280); // 绑定变量 max_width
        let width = ((470.0 * scale) as u32) // 绑定变量 width
            .min(max_width) // 调用方法 min
            .max((280u32).min(bounds.width)) // 调用方法 max
            .min(bounds.width); // 调用方法 min
        let height = bounds // 绑定变量 height
            .height // 调用方法 height
            .saturating_sub(margin * 2) // 调用方法 saturating_sub
            .max((240u32).min(bounds.height)) // 调用方法 max
            .min(bounds.height); // 调用方法 min
        window.set_outer_position(PhysicalPosition::new( // 执行语句
            bounds.x + margin as i32, // 执行语句
            bounds.y + margin as i32, // 执行语句
        )); // 执行语句
        window.set_inner_size(PhysicalSize::new(width, height)); // 执行语句
        raise_topmost(window); // 调用 raise_topmost
    } // 结束代码块

    fn hide_overlay(window: &Window, visible: &mut bool, hide_at: &mut Option<Instant>) { // 定义函数 hide_overlay
        if *visible { // 条件判断
            window.set_visible(false); // 执行语句
            *visible = false; // 赋值 *visible
        } // 结束代码块
        *hide_at = None; // 赋值 *hide_at
    } // 结束代码块

    fn sync_overlay(webview: &WebView, state: &OverlayState) { // 定义函数 sync_overlay
        if let Ok(script) = overlay::state_script(state) { // 模式匹配条件分支
            let _ = webview.evaluate_script(&script); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    #[repr(C)] // 指定内存布局方式
    struct Rect { // 定义结构体 Rect
        left: i32, // 字段/参数 left
        top: i32, // 字段/参数 top
        right: i32, // 字段/参数 right
        bottom: i32, // 字段/参数 bottom
    } // 结束代码块

    #[repr(C)] // 指定内存布局方式
    struct Point { // 定义结构体 Point
        x: i32, // 字段/参数 x
        y: i32, // 字段/参数 y
    } // 结束代码块

    #[repr(C)] // 指定内存布局方式
    struct LastInputInfo { // 定义结构体 LastInputInfo
        cb_size: u32, // 字段/参数 cb_size
        time: u32, // 字段/参数 time
    } // 结束代码块

    type Hwnd = isize; // 定义类型别名 Hwnd

    #[link(name = "user32")] // 编译属性配置
    extern "system" { // 执行语句
        fn GetCursorPos(point: *mut Point) -> i32; // 定义函数 GetCursorPos
        fn GetLastInputInfo(info: *mut LastInputInfo) -> i32; // 定义函数 GetLastInputInfo
        fn GetForegroundWindow() -> *mut std::ffi::c_void; // 定义函数 GetForegroundWindow
        fn GetWindowThreadProcessId(window: *mut std::ffi::c_void, process_id: *mut u32) -> u32; // 定义函数 GetWindowThreadProcessId
        fn GetWindowRect(window: *mut std::ffi::c_void, rect: *mut Rect) -> i32; // 定义函数 GetWindowRect
        fn IsWindow(window: Hwnd) -> i32; // 判断窗口句柄是否有效
        fn IsWindowVisible(window: Hwnd) -> i32; // 定义函数 IsWindowVisible
        fn IsIconic(window: Hwnd) -> i32; // 判断窗口是否最小化
        fn GetClientRect(window: Hwnd, rect: *mut Rect) -> i32; // 获取客户区尺寸
        fn GetLayeredWindowAttributes(
            window: Hwnd,
            color_key: *mut u32,
            alpha: *mut u8,
            flags: *mut u32,
        ) -> i32; // 检测托盘隐藏时的 alpha=0 透明态
        fn ShowWindow(window: Hwnd, cmd_show: i32) -> i32; // 直接控制原生窗口显隐
        fn GetWindow(window: Hwnd, cmd: u32) -> Hwnd; // 查询 Z 序相邻窗口
        fn ClientToScreen(window: Hwnd, point: *mut Point) -> i32; // 客户区坐标转屏幕坐标
        fn GetWindowLongPtrW(window: Hwnd, index: i32) -> isize;
        fn SetWindowLongPtrW(window: Hwnd, index: i32, new_long: isize) -> isize;
        fn EnumWindows( // 定义函数 EnumWindows
            callback: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>, // 字段/参数 callback
            lparam: isize, // 字段/参数 lparam
        ) -> i32; // 执行语句
        fn SetWindowPos( // 定义函数 SetWindowPos
            window: *mut std::ffi::c_void, // 字段/参数 window
            insert_after: *mut std::ffi::c_void, // 字段/参数 insert_after
            x: i32, // 字段/参数 x
            y: i32, // 字段/参数 y
            width: i32, // 字段/参数 width
            height: i32, // 字段/参数 height
            flags: u32, // 字段/参数 flags
        ) -> i32; // 执行语句
    } // 结束代码块

    fn cursor_position() -> Option<(i32, i32)> { // 定义函数 cursor_position
        let mut point = Point { x: 0, y: 0 }; // 声明可变变量 point
        (unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y)) // 执行语句
    } // 结束代码块

    /// 系统最近一次键盘或鼠标输入的时间戳（毫秒 tick）。用于在鼠标静止
    /// 时仍能感知按键，让悬浮面板按真实输入活动显隐。
    fn current_input_tick() -> Option<u32> { // 定义函数 current_input_tick
        let mut info = LastInputInfo { // 声明可变变量 info
            cb_size: std::mem::size_of::<LastInputInfo>() as u32, // 字段/参数 cb_size
            time: 0, // 字段/参数 time
        }; // 结束代码块
        (unsafe { GetLastInputInfo(&mut info) } != 0).then_some(info.time) // 执行语句
    } // 结束代码块

    fn foreground_pid() -> Option<u32> { // 定义函数 foreground_pid
        let window = unsafe { GetForegroundWindow() }; // 绑定变量 window
        if window.is_null() { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let mut process_id = 0u32; // 声明可变变量 process_id
        unsafe { GetWindowThreadProcessId(window, &mut process_id) }; // 不安全代码块
        (process_id != 0).then_some(process_id) // 执行语句
    } // 结束代码块

    fn process_window_rect(process_id: u32, scale: f64) -> Option<ScreenRect> { // 定义函数 process_window_rect
        struct Search { // 定义结构体 Search
            process_id: u32, // 字段/参数 process_id
            window: Hwnd, // 字段/参数 window
            area: i64, // 字段/参数 area
        } // 结束代码块

        unsafe extern "system" fn callback(window: Hwnd, lparam: isize) -> i32 { // 定义函数 callback
            let search = &mut *(lparam as *mut Search); // 绑定变量 search
            let mut owner = 0u32; // 声明可变变量 owner
            GetWindowThreadProcessId(window as *mut std::ffi::c_void, &mut owner); // 调用 GetWindowThreadProcessId
            if owner != search.process_id || IsWindowVisible(window) == 0 { // 条件判断
                return 1; // 返回结果
            } // 结束代码块
            let mut rect = Rect { // 声明可变变量 rect
                left: 0, // 字段/参数 left
                top: 0, // 字段/参数 top
                right: 0, // 字段/参数 right
                bottom: 0, // 字段/参数 bottom
            }; // 结束代码块
            if GetWindowRect(window as *mut std::ffi::c_void, &mut rect) == 0 { // 条件判断
                return 1; // 返回结果
            } // 结束代码块
            let width = (rect.right - rect.left).max(0) as i64; // 绑定变量 width
            let height = (rect.bottom - rect.top).max(0) as i64; // 绑定变量 height
            let area = width * height; // 绑定变量 area
            if area > search.area { // 条件判断
                search.window = window; // 赋值 search.window
                search.area = area; // 赋值 search.area
            } // 结束代码块
            1 // 执行语句
        } // 结束代码块

        let mut search = Search { // 声明可变变量 search
            process_id, // 传入或列举 process_id
            window: 0, // 字段/参数 window
            area: 0, // 字段/参数 area
        }; // 结束代码块
        unsafe { // 不安全代码块
            EnumWindows(Some(callback), &mut search as *mut Search as isize); // 调用 EnumWindows
        } // 结束代码块
        if search.window == 0 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let mut rect = Rect { // 声明可变变量 rect
            left: 0, // 字段/参数 left
            top: 0, // 字段/参数 top
            right: 0, // 字段/参数 right
            bottom: 0, // 字段/参数 bottom
        }; // 结束代码块
        if unsafe { GetWindowRect(search.window as *mut std::ffi::c_void, &mut rect) } == 0 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        Some(ScreenRect { // 构造有值选项
            x: rect.left, // 字段/参数 x
            y: rect.top, // 字段/参数 y
            width: (rect.right - rect.left).max(0) as u32, // 字段/参数 width
            height: (rect.bottom - rect.top).max(0) as u32, // 字段/参数 height
            scale, // 传入或列举 scale
        }) // 结束代码块
    } // 结束代码块

    fn raise_topmost(window: &Window) { // 定义函数 raise_topmost
        let hwnd = window.hwnd() as *mut std::ffi::c_void; // 绑定变量 hwnd
        const HWND_TOPMOST: isize = -1; // 定义常量 HWND_TOPMOST
        const SWP_NOSIZE: u32 = 0x0001; // 定义常量 SWP_NOSIZE
        const SWP_NOMOVE: u32 = 0x0002; // 定义常量 SWP_NOMOVE
        const SWP_SHOWWINDOW: u32 = 0x0040; // 定义常量 SWP_SHOWWINDOW
        unsafe { // 不安全代码块
            SetWindowPos( // 调用 SetWindowPos
                hwnd, // 传入或列举 hwnd
                HWND_TOPMOST as *mut std::ffi::c_void, // 执行语句
                0, // 执行语句
                0, // 执行语句
                0, // 执行语句
                0, // 执行语句
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW, // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn emit(value: &serde_json::Value) { // 定义函数 emit
        let mut stdout = std::io::stdout().lock(); // 声明可变变量 stdout
        let _ = writeln!(stdout, "{value}"); // 绑定变量 _
        let _ = stdout.flush(); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

/// 将内嵌视口矩形裁剪到宿主客户区 `[0..client_w, 0..client_h]`；若宽高不足则返回 `None`。
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn clamp_embed_rect(
    vp: LiveEmbedViewport,
    client_w: i32,
    client_h: i32,
) -> Option<(i32, i32, i32, i32)> {
    if client_w <= 1 || client_h <= 1 || vp.width <= 1 || vp.height <= 1 {
        return None;
    }
    let x0 = vp.x.clamp(0, client_w);
    let y0 = vp.y.clamp(0, client_h);
    let x1 = vp.x.saturating_add(vp.width).clamp(0, client_w);
    let y1 = vp.y.saturating_add(vp.height).clamp(0, client_h);
    let w = x1 - x0;
    let h = y1 - y0;
    if w <= 1 || h <= 1 {
        None
    } else {
        Some((x0, y0, w, h))
    }
}

/// 官方页面鉴权只允许在电视业务域名内导航，避免被页面脚本带到任意
/// 第三方站点（包括 `yangshipin.cn.evil.example` 这类后缀伪装）。
pub(crate) fn navigation_allowed(raw: &str) -> bool { // 定义公开函数 navigation_allowed
    if raw.eq_ignore_ascii_case("about:blank") { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    let Ok(url) = Url::parse(raw) else { // 绑定变量 Ok
        return false; // 返回结果
    }; // 结束代码块
    if url.scheme() != "https" { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let Some(host) = url.host_str() else { // 绑定变量 Some
        return false; // 返回结果
    }; // 结束代码块
    wp_domain::domain::live::model::is_allowed_official_host(host) // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::{clamp_embed_rect, navigation_allowed}; // 引入模块 super::navigation_allowed
    use wp_domain::contracts::live::LiveEmbedViewport;

    #[test]
    fn clamp_embed_rect_clips_to_parent_client_area() {
        let vp = LiveEmbedViewport {
            parent_hwnd: 1,
            x: 100,
            y: 50,
            width: 800,
            height: 600,
            visible: true,
        };
        assert_eq!(clamp_embed_rect(vp, 1280, 720), Some((100, 50, 800, 600)));
        assert_eq!(clamp_embed_rect(vp, 600, 400), Some((100, 50, 500, 350)));

        let negative = LiveEmbedViewport {
            parent_hwnd: 1,
            x: -20,
            y: -10,
            width: 200,
            height: 150,
            visible: true,
        };
        assert_eq!(clamp_embed_rect(negative, 500, 400), Some((0, 0, 180, 140)));
        assert_eq!(clamp_embed_rect(negative, 10, 10), Some((0, 0, 10, 10)));
        assert_eq!(clamp_embed_rect(vp, 101, 51), None);

        let offscreen = LiveEmbedViewport {
            parent_hwnd: 1,
            x: 900,
            y: 50,
            width: 300,
            height: 200,
            visible: true,
        };
        assert_eq!(clamp_embed_rect(offscreen, 800, 600), None);
        assert_eq!(clamp_embed_rect(vp, 1, 720), None);
    }

    #[test] // 单元测试用例标记
    fn navigation_is_limited_to_official_television_domains() { // 定义函数 navigation_is_limited_to_official_television_domains
        for url in [ // 遍历循环
            "https://yangshipin.cn/tv/home?pid=600001859", // 执行语句
            "https://www.yangshipin.cn/", // 执行语句
            "https://passport.cctv.com/login", // 执行语句
            "https://tv.cctv.cn/live", // 执行语句
            "https://www.fengshows.com/live/7c96b084-60e1-40a9-89c5-682b994fb680",
            "https://www.gdtv.cn/tvChannelDetail/51",
        ] { // 执行语句
            assert!(navigation_allowed(url), "{url}"); // 断言校验结果
        } // 结束代码块
        assert!(navigation_allowed("about:blank")); // 断言校验结果
        for url in [ // 遍历循环
            "http://yangshipin.cn/tv/home", // 执行语句
            "https://yangshipin.cn.evil.example/tv", // 执行语句
            "https://gdtv.cn.evil.example/tv",
            "https://fengshows.com.evil.example/live",
            "https://evil.example/?next=yangshipin.cn", // 执行语句
            "javascript:alert(1)", // 执行语句
            "file:///C:/Windows/win.ini", // 执行语句
        ] { // 执行语句
            assert!(!navigation_allowed(url), "{url}"); // 断言校验结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
