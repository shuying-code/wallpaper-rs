//! Hidden WebView2 host process and the small JSON-Lines protocol it shares
//! with the main wallpaper-rs process.

use super::guide::{self, EpgProgram};
use super::{overlay, transition, BridgeEvent, ChannelCatalog, OverlayState};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use url::Url;

#[derive(Debug)]
pub(crate) enum HostEvent {
    Ready,
    Bridge(BridgeEvent),
    Official { fullscreen: bool },
    SelectChannel(String),
    Quality(String),
    QualityFailed(String),
    Fullscreen(bool),
    ExitRequested,
    Error(String),
    Closed,
}

#[derive(Debug)]
pub(crate) enum HostCommand {
    Native,
    Official { fullscreen: bool },
    LoadChannel(String),
    ApplyQuality(String),
    Overlay(OverlayState),
    TransitionDone,
    Fullscreen,
    Windowed,
    Volume(f64),
    Mute(bool),
    Stop,
}

pub(crate) struct LiveHost {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<HostEvent>,
    closed: bool,
}

impl LiveHost {
    pub(crate) fn spawn(pid: &str) -> Result<Self, String> {
        super::validate_pid(pid).map_err(|error| error.to_string())?;
        let executable =
            std::env::current_exe().map_err(|error| format!("定位直播宿主程序失败：{error}"))?;
        let mut command = Command::new(executable);
        command
            .arg(super::HOST_HELPER_ARG)
            .arg(pid)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("启动直播宿主失败：{error}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "直播宿主 stdin 不可用".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "直播宿主 stdout 不可用".to_string())?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else {
                    break;
                };
                match parse_host_line(&line) {
                    Some(event) => {
                        if tx.send(event).is_err() {
                            break;
                        }
                    }
                    None => {
                        let _ =
                            tx.send(HostEvent::Error("直播宿主返回了无法识别的消息".to_string()));
                    }
                }
            }
            let _ = tx.send(HostEvent::Closed);
        });
        Ok(Self {
            child,
            stdin,
            rx,
            closed: false,
        })
    }

    pub(crate) fn send(&mut self, command: HostCommand) -> Result<(), String> {
        if self.closed {
            return Err("直播宿主已结束".to_string());
        }
        let value = match command {
            HostCommand::Native => serde_json::json!({ "cmd": "native" }),
            HostCommand::Official { fullscreen } => {
                serde_json::json!({ "cmd": "official", "fullscreen": fullscreen })
            }
            HostCommand::LoadChannel(pid) => {
                serde_json::json!({ "cmd": "load_channel", "pid": pid })
            }
            HostCommand::ApplyQuality(definition) => {
                serde_json::json!({ "cmd": "quality", "definition": definition })
            }
            HostCommand::Overlay(state) => {
                serde_json::json!({ "cmd": "overlay", "state": state })
            }
            HostCommand::TransitionDone => serde_json::json!({ "cmd": "transition_done" }),
            HostCommand::Fullscreen => serde_json::json!({ "cmd": "fullscreen" }),
            HostCommand::Windowed => serde_json::json!({ "cmd": "windowed" }),
            HostCommand::Volume(volume) => {
                serde_json::json!({ "cmd": "volume", "volume": volume })
            }
            HostCommand::Mute(mute) => serde_json::json!({ "cmd": "mute", "mute": mute }),
            HostCommand::Stop => serde_json::json!({ "cmd": "stop" }),
        };
        writeln!(self.stdin, "{value}")
            .and_then(|_| self.stdin.flush())
            .map_err(|error| format!("向直播宿主发送命令失败：{error}"))
    }

    pub(crate) fn try_recv(&self) -> Option<HostEvent> {
        self.rx.try_recv().ok()
    }

    pub(crate) fn is_alive(&mut self) -> bool {
        if self.closed {
            return false;
        }
        match self.child.try_wait() {
            Ok(None) => true,
            Ok(Some(_)) | Err(_) => {
                self.closed = true;
                false
            }
        }
    }

    pub(crate) fn stop(&mut self) {
        let _ = self.send(HostCommand::Stop);
        self.closed = true;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(450);
        while std::time::Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) | Err(_) => return,
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for LiveHost {
    fn drop(&mut self) {
        self.stop();
    }
}

fn parse_host_line(line: &str) -> Option<HostEvent> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    match value.get("type")?.as_str()? {
        "host_ready" => Some(HostEvent::Ready),
        "host_official" => Some(HostEvent::Official {
            fullscreen: value
                .get("fullscreen")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(true),
        }),
        "host_channel" => Some(HostEvent::SelectChannel(
            value
                .get("pid")
                .and_then(serde_json::Value::as_str)?
                .to_string(),
        )),
        "host_quality" => Some(HostEvent::Quality(
            value
                .get("definition")
                .and_then(serde_json::Value::as_str)?
                .to_string(),
        )),
        "host_quality_error" => Some(HostEvent::QualityFailed(
            value
                .get("message")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("当前频道暂不支持切换清晰度")
                .to_string(),
        )),
        "host_fullscreen" => Some(HostEvent::Fullscreen(
            value
                .get("fullscreen")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
        )),
        "host_exit" => Some(HostEvent::ExitRequested),
        "host_error" => Some(HostEvent::Error(
            value
                .get("message")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("直播宿主未知错误")
                .to_string(),
        )),
        "host_closed" => Some(HostEvent::Closed),
        "bridge" => {
            let payload = value.get("payload")?;
            let raw = serde_json::to_string(payload).ok()?;
            BridgeEvent::from_ipc(&raw).ok().map(HostEvent::Bridge)
        }
        _ => None,
    }
}

#[cfg(windows)]
pub(crate) use windows_impl::run_helper_cli;

#[cfg(not(windows))]
pub(crate) fn run_helper_cli(_pid: &str) -> i32 {
    eprintln!("电视直播的 WebView2 宿主仅支持 Windows");
    2
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use std::collections::{HashMap, VecDeque};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    #[cfg(windows)]
    use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
    use tao::window::{Fullscreen, Window, WindowBuilder};
    use wry::{WebView, WebViewBuilder};

    const AUTH_TIMEOUT: Duration = Duration::from_secs(60);
    const QUALITY_TIMEOUT: Duration = Duration::from_secs(12);
    const POLL_INTERVAL: Duration = Duration::from_millis(40);
    const OVERLAY_HIDE_DELAY: Duration = Duration::from_secs(5);
    const TRANSITION_TIMEOUT: Duration = Duration::from_secs(20);
    const TRANSITION_NATIVE_SETTLE: Duration = Duration::from_millis(450);
    const TRANSITION_RAISE_INTERVAL: Duration = Duration::from_millis(350);

    #[derive(Debug, Clone)]
    enum HelperCommand {
        Native,
        Official { fullscreen: bool },
        LoadChannel(String),
        Quality(String),
        Overlay(OverlayState),
        TransitionDone,
        Fullscreen,
        Windowed,
        Volume(f64),
        Mute(bool),
        Stop,
    }

    #[derive(Debug, Clone, Copy)]
    enum HostControl {
        Escape,
        Exit,
    }

    #[derive(Default)]
    struct TransitionState {
        active: bool,
        done: bool,
        started_at: Option<Instant>,
        done_at: Option<Instant>,
        last_raised_at: Option<Instant>,
    }

    struct EpgResult {
        generation: u64,
        pid: String,
        result: Result<Vec<EpgProgram>, String>,
    }

    #[derive(Clone, Copy)]
    struct ScreenBounds {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    }

    pub(crate) fn run_helper_cli(pid: &str) -> i32 {
        match run(pid) {
            Ok(()) => 0,
            Err(error) => {
                emit(&serde_json::json!({
                    "type": "host_error",
                    "message": error,
                }));
                1
            }
        }
    }

    fn run(pid: &str) -> Result<(), String> {
        let catalog =
            ChannelCatalog::bundled().map_err(|error| format!("读取内置频道失败：{error}"))?;
        let channel = catalog
            .find_pid(pid)
            .ok_or_else(|| "未知频道 PID".to_string())?;
        let page_url = channel
            .page_url()
            .map_err(|error| format!("生成官方页面地址失败：{error}"))?;

        let event_loop = EventLoopBuilder::<HelperCommand>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        std::thread::spawn(move || {
            use std::io::BufRead;
            let stdin = std::io::stdin();
            for line in stdin.lock().lines() {
                let Ok(line) = line else {
                    break;
                };
                let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) else {
                    continue;
                };
                let command = match value.get("cmd").and_then(serde_json::Value::as_str) {
                    Some("native") => Some(HelperCommand::Native),
                    Some("official") => Some(HelperCommand::Official {
                        fullscreen: value
                            .get("fullscreen")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(true),
                    }),
                    Some("load_channel") => Some(HelperCommand::LoadChannel(
                        value
                            .get("pid")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                    )),
                    Some("quality") => Some(HelperCommand::Quality(
                        value
                            .get("definition")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                    )),
                    Some("overlay") => serde_json::from_value::<OverlayState>(
                        value.get("state").cloned().unwrap_or_default(),
                    )
                    .ok()
                    .map(HelperCommand::Overlay),
                    Some("transition_done") => Some(HelperCommand::TransitionDone),
                    Some("fullscreen") => Some(HelperCommand::Fullscreen),
                    Some("windowed") => Some(HelperCommand::Windowed),
                    Some("volume") => Some(HelperCommand::Volume(
                        value
                            .get("volume")
                            .and_then(serde_json::Value::as_f64)
                            .unwrap_or(80.0),
                    )),
                    Some("mute") => Some(HelperCommand::Mute(
                        value
                            .get("mute")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                    )),
                    Some("stop") => Some(HelperCommand::Stop),
                    _ => None,
                };
                if let Some(command) = command {
                    if proxy.send_event(command).is_err() {
                        break;
                    }
                }
            }
        });

        let window = WindowBuilder::new()
            .with_title("Wallpaper Studio · 电视直播")
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_visible(false)
            .with_decorations(true)
            .build(&event_loop)
            .map_err(|error| format!("创建直播窗口失败：{error}"))?;

        let overlay_html = overlay::build_html(&catalog, Some(pid))?;
        let overlay_window = WindowBuilder::new()
            .with_title("Wallpaper Studio · 直播控制")
            .with_inner_size(LogicalSize::new(470.0, 720.0))
            .with_visible(false)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_skip_taskbar(true)
            .build(&event_loop)
            .map_err(|error| format!("创建直播控制面板失败：{error}"))?;
        overlay_window.set_visible(false);
        let overlay_window_id = overlay_window.id();

        let screen = primary_screen_bounds(&event_loop);
        let transition_window = WindowBuilder::new()
            .with_title("Wallpaper Studio · 正在切换频道")
            .with_inner_size(PhysicalSize::new(screen.width, screen.height))
            .with_position(PhysicalPosition::new(screen.x, screen.y))
            .with_visible(false)
            .with_focused(false)
            .with_focusable(false)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_skip_taskbar(true)
            .build(&event_loop)
            .map_err(|error| format!("创建切台过渡窗口失败：{error}"))?;
        transition_window.set_visible(false);

        let bridge_events = Arc::new(Mutex::new(VecDeque::<String>::new()));
        let handler_events = Arc::clone(&bridge_events);
        let control_events = Arc::new(Mutex::new(VecDeque::<HostControl>::new()));
        let handler_controls = Arc::clone(&control_events);
        let ipc = move |request: wry::http::Request<String>| {
            let raw = request.body();
            if raw.len() > 64 * 1024 {
                return;
            }
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) {
                let control = match value
                    .get("type")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                {
                    "host_escape" => Some(HostControl::Escape),
                    "host_exit" => Some(HostControl::Exit),
                    _ => None,
                };
                if let Some(control) = control {
                    if let Ok(mut events) = handler_controls.lock() {
                        if events.len() < 32 {
                            events.push_back(control);
                        }
                    }
                    return;
                }
            }
            if BridgeEvent::from_ipc(raw).is_ok() {
                if let Ok(mut events) = handler_events.lock() {
                    if events.len() < 128 {
                        events.push_back(raw.clone());
                    }
                }
            }
        };

        let transition_controls = Arc::clone(&control_events);
        let transition_ipc = move |request: wry::http::Request<String>| {
            let raw = request.body();
            if raw.len() > 64 * 1024 {
                return;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
                return;
            };
            let control = match value
                .get("type")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
            {
                "host_escape" => Some(HostControl::Escape),
                "host_exit" => Some(HostControl::Exit),
                _ => None,
            };
            if let Some(control) = control {
                if let Ok(mut events) = transition_controls.lock() {
                    if events.len() < 32 {
                        events.push_back(control);
                    }
                }
            }
        };

        let overlay_events = Arc::new(Mutex::new(VecDeque::<String>::new()));
        let handler_overlay = Arc::clone(&overlay_events);
        let overlay_ipc = move |request: wry::http::Request<String>| {
            let raw = request.body();
            if raw.len() <= 64 * 1024 {
                if let Ok(mut events) = handler_overlay.lock() {
                    if events.len() < 64 {
                        events.push_back(raw.clone());
                    }
                }
            }
        };

        let data_dir = webview_data_dir()?;
        std::fs::create_dir_all(&data_dir)
            .map_err(|error| format!("创建 WebView2 数据目录失败：{error}"))?;
        let mut web_context = wry::WebContext::new(Some(data_dir));
        let webview = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_url(&page_url)
            .with_autoplay(true)
            .with_initialization_script(include_str!("../../../../assets/live/auth_bridge.js"))
            .with_navigation_handler(|url| navigation_allowed(&url))
            .with_ipc_handler(ipc)
            .build(&window)
            .map_err(|error| format!("创建 WebView2 失败：{error}"))?;
        // 悬浮控制面板与切台过渡页共用主 WebContext：不会在 exe 旁生成
        // `<exe>.WebView2`，也避免为两个本地页面再建一套浏览器进程与 profile。
        let overlay_webview = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_html(overlay_html)
            .with_ipc_handler(overlay_ipc)
            .build(&overlay_window)
            .map_err(|error| format!("创建直播控制面板 WebView2 失败：{error}"))?;
        let transition_webview = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_html(transition::build_html())
            .with_ipc_handler(transition_ipc)
            .build(&transition_window)
            .map_err(|error| format!("创建切台过渡页面失败：{error}"))?;

        emit(&serde_json::json!({ "type": "host_ready" }));
        let mut got_info = false;
        let mut official = false;
        let mut deadline = Instant::now() + AUTH_TIMEOUT;
        let mut quality_deadline: Option<Instant> = None;
        let mut exiting = false;
        let mut overlay_state = OverlayState::default();
        let mut overlay_visible = false;
        let mut overlay_hide_at: Option<Instant> = None;
        let mut last_cursor: Option<(i32, i32)> = None;
        let mut last_input_tick = current_input_tick();
        let mut last_overlay_bounds: Option<ScreenRect> = None;
        let mut transition = TransitionState::default();
        let mut official_info_seen = false;
        let mut official_ready = false;
        let mut epg_cache: HashMap<String, (String, Vec<EpgProgram>)> = HashMap::new();
        let (epg_tx, epg_rx) = mpsc::channel::<EpgResult>();
        let mut guide_generation = 0u64;
        let mut guide_request_pid: Option<String> = None;
        let screen_scale = event_loop
            .primary_monitor()
            .map(|monitor| monitor.scale_factor())
            .unwrap_or(1.0);

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::WaitUntil(Instant::now() + POLL_INTERVAL);

            if quality_deadline.is_some_and(|limit| Instant::now() >= limit) {
                quality_deadline = None;
                got_info = true;
                emit(&serde_json::json!({
                    "type": "host_quality_error",
                    "message": "清晰度请求超时，已保留当前画面",
                }));
            }
            if !got_info && quality_deadline.is_none() && Instant::now() >= deadline {
                emit(&serde_json::json!({
                    "type": "host_error",
                    "message": "官方页面在 60 秒内未返回可用直播流",
                }));
                *control_flow = ControlFlow::Exit;
                return;
            }

            let mut pending = Vec::new();
            if let Ok(mut events) = bridge_events.lock() {
                while let Some(raw) = events.pop_front() {
                    pending.push(raw);
                }
            }
            for raw in pending {
                let Ok(value) = serde_json::from_str::<serde_json::Value>(&raw) else {
                    continue;
                };
                let kind = value
                    .get("type")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                if kind == "live_info" {
                    got_info = true;
                    quality_deadline = None;
                    official_info_seen = true;
                    official_ready = false;
                    pause_official(&webview);
                }
                if official_info_seen && kind == "playing" {
                    official_ready = true;
                }
                if official_info_seen && kind == "video_size" {
                    let width = value
                        .get("width")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0);
                    let height = value
                        .get("height")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0);
                    if width > 0 && height > 0 {
                        official_ready = true;
                    }
                }
                emit(&serde_json::json!({ "type": "bridge", "payload": value }));
            }

            let mut pending_controls = Vec::new();
            if let Ok(mut events) = control_events.lock() {
                while let Some(control) = events.pop_front() {
                    pending_controls.push(control);
                }
            }
            for control in pending_controls {
                match control {
                    HostControl::Escape => {
                        if !exiting {
                            exiting = true;
                            emit(&serde_json::json!({ "type": "host_exit" }));
                        }
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    HostControl::Exit => {
                        if !exiting {
                            exiting = true;
                            emit(&serde_json::json!({ "type": "host_exit" }));
                        }
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                }
            }

            let mut pending_overlay = Vec::new();
            if let Ok(mut events) = overlay_events.lock() {
                while let Some(raw) = events.pop_front() {
                    pending_overlay.push(raw);
                }
            }
            for raw in pending_overlay {
                let Some(message) = overlay::OverlayMessage::parse(&raw) else {
                    continue;
                };
                match message {
                    overlay::OverlayMessage::SelectChannel(target_pid) => {
                        if let Some(channel) = catalog.find_pid(&target_pid) {
                            show_transition(
                                &transition_window,
                                &transition_webview,
                                &channel.name,
                                screen,
                                &mut transition,
                            );
                        }
                        official_info_seen = false;
                        official_ready = false;
                        hide_overlay(
                            &overlay_window,
                            &mut overlay_visible,
                            &mut overlay_hide_at,
                        );
                        emit(&serde_json::json!({
                            "type": "host_channel",
                            "pid": target_pid,
                        }));
                    }
                    overlay::OverlayMessage::Quality(definition) => {
                        emit(&serde_json::json!({
                            "type": "host_quality",
                            "definition": definition,
                        }));
                    }
                    overlay::OverlayMessage::Windowed => {
                        if official {
                            show_official(&window, &webview, false);
                            emit(&serde_json::json!({
                                "type": "host_official",
                                "fullscreen": false,
                            }));
                        } else {
                            emit(&serde_json::json!({
                                "type": "host_fullscreen",
                                "fullscreen": false,
                            }));
                        }
                    }
                    overlay::OverlayMessage::Fullscreen => {
                        if official {
                            show_official(&window, &webview, true);
                            emit(&serde_json::json!({
                                "type": "host_official",
                                "fullscreen": true,
                            }));
                        } else {
                            emit(&serde_json::json!({
                                "type": "host_fullscreen",
                                "fullscreen": true,
                            }));
                        }
                    }
                    overlay::OverlayMessage::Exit => {
                        if !exiting {
                            exiting = true;
                            emit(&serde_json::json!({ "type": "host_exit" }));
                        }
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    overlay::OverlayMessage::Escape => {
                        if !exiting {
                            exiting = true;
                            emit(&serde_json::json!({ "type": "host_exit" }));
                        }
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    overlay::OverlayMessage::Close => {
                        hide_overlay(&overlay_window, &mut overlay_visible, &mut overlay_hide_at);
                    }
                    overlay::OverlayMessage::Activity => {
                        if overlay_visible {
                            overlay_hide_at = Some(Instant::now() + OVERLAY_HIDE_DELAY);
                        }
                    }
                }
            }

            match event {
                Event::UserEvent(command) => match command {
                    HelperCommand::Native => {
                        official = false;
                        window.set_fullscreen(None);
                        window.set_decorations(true);
                        window.set_visible(false);
                        pause_official(&webview);
                    }
                    HelperCommand::Official { fullscreen: want } => {
                        official = true;
                        show_official(&window, &webview, want);
                        emit(&serde_json::json!({
                            "type": "host_official",
                            "fullscreen": want,
                        }));
                    }
                    HelperCommand::LoadChannel(target_pid) => {
                        if let Some(channel) = catalog.find_pid(&target_pid) {
                            show_transition(
                                &transition_window,
                                &transition_webview,
                                &channel.name,
                                screen,
                                &mut transition,
                            );
                            official_info_seen = false;
                            official_ready = false;
                            match channel.page_url() {
                                Ok(target_url) => {
                                    if let Ok(mut events) = bridge_events.lock() {
                                        events.clear();
                                    }
                                    pause_official(&webview);
                                    if let Err(error) = webview.load_url(&target_url) {
                                        emit(&serde_json::json!({
                                            "type": "host_error",
                                            "message": format!("切换频道页面失败：{error}"),
                                        }));
                                    } else {
                                        got_info = false;
                                        quality_deadline = None;
                                        deadline = Instant::now() + AUTH_TIMEOUT;
                                    }
                                }
                                Err(error) => emit(&serde_json::json!({
                                    "type": "host_error",
                                    "message": format!("生成官方页面地址失败：{error}"),
                                })),
                            }
                        } else {
                            emit(&serde_json::json!({
                                "type": "host_error",
                                "message": "频道不存在或目录已损坏",
                            }));
                        }
                    }
                    HelperCommand::Quality(definition) => {
                        if let Ok(quoted) = serde_json::to_string(&definition) {
                            got_info = false;
                            quality_deadline = Some(Instant::now() + QUALITY_TIMEOUT);
                            let script = format!(
                                "(function(){{try{{return (window.__yspApplyLiveQuality&&\
                                 window.__yspApplyLiveQuality({quoted}))?'ok':'unsupported';}}\
                                 catch(_){{return 'error';}}}})();"
                            );
                            let callback_definition = definition.clone();
                            if webview
                                .evaluate_script_with_callback(&script, move |result| {
                                    if result.contains("unsupported") || result.contains("error") {
                                        emit(&serde_json::json!({
                                            "type": "host_quality_error",
                                            "message": format!(
                                                "「{callback_definition}」清晰度请求未被官方页面接受"
                                            ),
                                        }));
                                    }
                                })
                                .is_err()
                            {
                                emit(&serde_json::json!({
                                    "type": "host_quality_error",
                                    "message": "无法向官方页面请求清晰度",
                                }));
                            }
                        } else {
                            emit(&serde_json::json!({
                                "type": "host_quality_error",
                                "message": "清晰度参数无效",
                            }));
                        }
                    }
                    HelperCommand::TransitionDone => {
                        transition.done = true;
                        transition.done_at = Some(Instant::now());
                    }
                    HelperCommand::Overlay(state) => {
                        let channel_changed = overlay_state.channel != state.channel;
                        overlay_state = state;
                        sync_overlay(&overlay_webview, &overlay_state);
                        if channel_changed {
                            request_guide(
                                &overlay_webview,
                                &overlay_state,
                                &mut epg_cache,
                                &epg_tx,
                                &mut guide_generation,
                                &mut guide_request_pid,
                            );
                        }
                    }
                    HelperCommand::Fullscreen => {
                        if official {
                            show_official(&window, &webview, true);
                            emit(&serde_json::json!({
                                "type": "host_official",
                                "fullscreen": true,
                            }));
                        } else {
                            emit(&serde_json::json!({
                                "type": "host_fullscreen",
                                "fullscreen": true,
                            }));
                        }
                    }
                    HelperCommand::Windowed => {
                        if official {
                            show_official(&window, &webview, false);
                            emit(&serde_json::json!({
                                "type": "host_official",
                                "fullscreen": false,
                            }));
                        } else {
                            emit(&serde_json::json!({
                                "type": "host_fullscreen",
                                "fullscreen": false,
                            }));
                        }
                    }
                    HelperCommand::Volume(volume) => {
                        let volume = volume.clamp(0.0, 100.0) / 100.0;
                        let script = format!(
                            "document.querySelectorAll('video,audio').forEach(function(v){{\
                             try{{v.volume={volume:.3};}}catch(_){{}}}});"
                        );
                        let _ = webview.evaluate_script(&script);
                    }
                    HelperCommand::Mute(mute) => {
                        let script = format!(
                            "document.querySelectorAll('video,audio').forEach(function(v){{\
                             try{{v.muted={};}}catch(_){{}}}});",
                            if mute { "true" } else { "false" }
                        );
                        let _ = webview.evaluate_script(&script);
                    }
                    HelperCommand::Stop => {
                        exiting = true;
                        *control_flow = ControlFlow::Exit;
                    }
                },
                Event::WindowEvent {
                    window_id,
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    if window_id == overlay_window_id {
                        hide_overlay(
                            &overlay_window,
                            &mut overlay_visible,
                            &mut overlay_hide_at,
                        );
                        return;
                    }
                    if !exiting {
                        exiting = true;
                        emit(&serde_json::json!({ "type": "host_closed" }));
                    }
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            }

            while let Ok(result) = epg_rx.try_recv() {
                if result.generation != guide_generation {
                    continue;
                }
                if overlay_state.channel.as_deref() != Some(result.pid.as_str()) {
                    guide_request_pid = None;
                    continue;
                }
                guide_request_pid = None;
                match result.result {
                    Ok(programs) => {
                        let status = if programs.is_empty() { "empty" } else { "ready" };
                        epg_cache.insert(
                            result.pid.clone(),
                            (guide::today_key(), programs.clone()),
                        );
                        set_guide(&overlay_webview, &result.pid, &programs, status, "");
                    }
                    Err(error) => {
                        set_guide(&overlay_webview, &result.pid, &[], "error", &error);
                    }
                }
            }

            if transition.active {
                let should_raise = transition
                    .last_raised_at
                    .is_none_or(|raised| raised.elapsed() >= TRANSITION_RAISE_INTERVAL);
                if should_raise {
                    raise_topmost(&transition_window);
                    transition.last_raised_at = Some(Instant::now());
                }
                let native_settled = transition.done
                    && !official
                    && transition
                        .done_at
                        .is_some_and(|done| done.elapsed() >= TRANSITION_NATIVE_SETTLE);
                let official_settled = transition.done && official && official_ready;
                let timed_out = transition
                    .started_at
                    .is_some_and(|started| started.elapsed() >= TRANSITION_TIMEOUT);
                if native_settled || official_settled || timed_out {
                    hide_transition(&transition_window, &mut transition);
                }
            }

            let playback_bounds = match overlay_state.mode.as_deref() {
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
            };
            let foreground_ok = foreground_pid().is_some_and(|pid| {
                pid == std::process::id() || Some(pid) == overlay_state.player_pid
            });
            let cursor = cursor_position();
            let cursor_moved = cursor.is_some() && cursor != last_cursor;
            last_cursor = cursor;
            let input_tick = current_input_tick();
            let input_active = matches!(
                (last_input_tick, input_tick),
                (Some(previous), Some(current)) if current != previous
            );
            if input_tick.is_some() {
                last_input_tick = input_tick;
            }

            let overlay_rect = window_rect(&overlay_window);
            let cursor_on_overlay = cursor
                .zip(overlay_rect)
                .is_some_and(|((x, y), rect)| rect.contains(x, y));

            if let Some(bounds) = playback_bounds {
                let cursor_on_video = cursor.is_some_and(|(x, y)| bounds.contains(x, y));
                // 鼠标移动只在画面/面板范围内唤出；键盘按键、点击或滚轮即使
                // 指针没有移动，也视为对前台播放器的操作并刷新面板计时。
                let pointer_activity = cursor_moved && (cursor_on_video || cursor_on_overlay);
                let keyboard_activity = input_active && !cursor_moved;
                let should_show = foreground_ok
                    && !transition.active
                    && (pointer_activity || keyboard_activity);
                if should_show {
                    layout_overlay(&overlay_window, bounds);
                    if !overlay_visible {
                        overlay_window.set_visible(true);
                        overlay_visible = true;
                        sync_overlay(&overlay_webview, &overlay_state);
                        request_guide(
                            &overlay_webview,
                            &overlay_state,
                            &mut epg_cache,
                            &epg_tx,
                            &mut guide_generation,
                            &mut guide_request_pid,
                        );
                    }
                    overlay_hide_at = Some(Instant::now() + OVERLAY_HIDE_DELAY);
                    last_overlay_bounds = Some(bounds);
                } else if overlay_visible && last_overlay_bounds != Some(bounds) {
                    layout_overlay(&overlay_window, bounds);
                    last_overlay_bounds = Some(bounds);
                }
            }

            if overlay_visible {
                let expired = overlay_hide_at.is_some_and(|limit| Instant::now() >= limit);
                if !foreground_ok
                    || expired
                    || playback_bounds.is_none()
                    || transition.active
                {
                    hide_overlay(
                        &overlay_window,
                        &mut overlay_visible,
                        &mut overlay_hide_at,
                    );
                    last_overlay_bounds = None;
                }
            }
        });
    }

    fn webview_data_dir() -> Result<PathBuf, String> {
        if let Some(dir) = std::env::var_os("WALLPAPER_WEBVIEW_DATA_DIR") {
            if !dir.is_empty() {
                return Ok(PathBuf::from(dir));
            }
        }
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .map(|base| base.join("wallpaper-rs").join("webview2"))
            .ok_or_else(|| "无法确定 WebView2 数据目录".to_string())
    }

    fn pause_official(webview: &wry::WebView) {
        let script = "window.__yspSetNativeMode&&window.__yspSetNativeMode(true);\
                      window.__yspPauseOfficialVideo&&window.__yspPauseOfficialVideo();";
        let _ = webview.evaluate_script(script);
    }

    fn show_official(window: &tao::window::Window, webview: &wry::WebView, fullscreen: bool) {
        window.set_visible(true);
        if fullscreen {
            window.set_decorations(false);
            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
        } else {
            window.set_fullscreen(None);
            window.set_decorations(true);
            window.set_inner_size(PhysicalSize::new(1280, 720));
        }
        window.set_focus();
        let script = "window.__yspSetNativeMode&&window.__yspSetNativeMode(false);\
                      window.__yspUseOfficialPlayer&&window.__yspUseOfficialPlayer();\
                      window.__yspFocusOfficialVideo&&window.__yspFocusOfficialVideo();";
        let _ = webview.evaluate_script(script);
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct ScreenRect {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        scale: f64,
    }

    impl ScreenRect {
        fn contains(self, x: i32, y: i32) -> bool {
            x >= self.x
                && y >= self.y
                && x < self.x + self.width as i32
                && y < self.y + self.height as i32
        }
    }

    fn window_rect(window: &Window) -> Option<ScreenRect> {
        let position = window.outer_position().ok()?;
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return None;
        }
        Some(ScreenRect {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            scale: window.scale_factor(),
        })
    }

    fn primary_screen_bounds(
        event_loop: &tao::event_loop::EventLoop<HelperCommand>,
    ) -> ScreenBounds {
        if let Some(monitor) = event_loop.primary_monitor() {
            let position = monitor.position();
            let size = monitor.size();
            if size.width > 0 && size.height > 0 {
                return ScreenBounds {
                    x: position.x,
                    y: position.y,
                    width: size.width,
                    height: size.height,
                };
            }
        }
        ScreenBounds {
            x: 0,
            y: 0,
            width: 1280,
            height: 720,
        }
    }

    fn show_transition(
        window: &Window,
        webview: &WebView,
        channel_name: &str,
        screen: ScreenBounds,
        state: &mut TransitionState,
    ) {
        window.set_outer_position(PhysicalPosition::new(screen.x, screen.y));
        window.set_inner_size(PhysicalSize::new(screen.width.max(1), screen.height.max(1)));
        window.set_always_on_top(true);
        let script = transition::channel_script(channel_name);
        let _ = webview.evaluate_script(&script);
        window.set_visible(true);
        raise_topmost(window);
        let now = Instant::now();
        state.active = true;
        state.done = false;
        state.started_at = Some(now);
        state.done_at = None;
        state.last_raised_at = Some(now);
    }

    fn hide_transition(window: &Window, state: &mut TransitionState) {
        if !state.active {
            return;
        }
        window.set_visible(false);
        *state = TransitionState::default();
    }

    fn set_guide(
        webview: &WebView,
        pid: &str,
        programs: &[EpgProgram],
        status: &str,
        message: &str,
    ) {
        if let Ok(script) = overlay::guide_script(pid, programs, status, message) {
            let _ = webview.evaluate_script(&script);
        }
    }

    fn request_guide(
        webview: &WebView,
        state: &OverlayState,
        cache: &mut HashMap<String, (String, Vec<EpgProgram>)>,
        tx: &mpsc::Sender<EpgResult>,
        generation: &mut u64,
        pending: &mut Option<String>,
    ) {
        let Some(pid) = state
            .channel
            .as_deref()
            .filter(|pid| !pid.is_empty())
            .map(str::to_string)
        else {
            set_guide(webview, "", &[], "idle", "");
            *pending = None;
            return;
        };

        let date = guide::today_key();
        if let Some((cached_date, programs)) = cache.get(&pid) {
            if cached_date == &date {
                let status = if programs.is_empty() {
                    "empty"
                } else {
                    "ready"
                };
                set_guide(webview, &pid, programs, status, "");
                return;
            }
        }
        if pending.as_deref() == Some(pid.as_str()) {
            return;
        }

        *generation = generation.wrapping_add(1);
        let request_generation = *generation;
        *pending = Some(pid.clone());
        set_guide(webview, &pid, &[], "loading", "");
        let tx = tx.clone();
        std::thread::spawn(move || {
            let result = guide::fetch_today(&pid);
            let _ = tx.send(EpgResult {
                generation: request_generation,
                pid,
                result,
            });
        });
    }

    fn layout_overlay(window: &Window, bounds: ScreenRect) {
        let scale = bounds.scale.max(1.0);
        let margin = (12.0 * scale) as u32;
        let max_width = bounds.width.saturating_sub(margin * 2).max(280);
        let width = ((470.0 * scale) as u32)
            .min(max_width)
            .max((280u32).min(bounds.width))
            .min(bounds.width);
        let height = bounds
            .height
            .saturating_sub(margin * 2)
            .max((240u32).min(bounds.height))
            .min(bounds.height);
        window.set_outer_position(PhysicalPosition::new(
            bounds.x + margin as i32,
            bounds.y + margin as i32,
        ));
        window.set_inner_size(PhysicalSize::new(width, height));
        raise_topmost(window);
    }

    fn hide_overlay(window: &Window, visible: &mut bool, hide_at: &mut Option<Instant>) {
        if *visible {
            window.set_visible(false);
            *visible = false;
        }
        *hide_at = None;
    }

    fn sync_overlay(webview: &WebView, state: &OverlayState) {
        if let Ok(script) = overlay::state_script(state) {
            let _ = webview.evaluate_script(&script);
        }
    }

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        time: u32,
    }

    type Hwnd = isize;

    #[link(name = "user32")]
    extern "system" {
        fn GetCursorPos(point: *mut Point) -> i32;
        fn GetLastInputInfo(info: *mut LastInputInfo) -> i32;
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
        fn GetWindowThreadProcessId(window: *mut std::ffi::c_void, process_id: *mut u32) -> u32;
        fn GetWindowRect(window: *mut std::ffi::c_void, rect: *mut Rect) -> i32;
        fn IsWindowVisible(window: Hwnd) -> i32;
        fn EnumWindows(
            callback: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>,
            lparam: isize,
        ) -> i32;
        fn SetWindowPos(
            window: *mut std::ffi::c_void,
            insert_after: *mut std::ffi::c_void,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            flags: u32,
        ) -> i32;
    }

    fn cursor_position() -> Option<(i32, i32)> {
        let mut point = Point { x: 0, y: 0 };
        (unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y))
    }

    /// 系统最近一次键盘或鼠标输入的时间戳（毫秒 tick）。用于在鼠标静止
    /// 时仍能感知按键，让悬浮面板按真实输入活动显隐。
    fn current_input_tick() -> Option<u32> {
        let mut info = LastInputInfo {
            cb_size: std::mem::size_of::<LastInputInfo>() as u32,
            time: 0,
        };
        (unsafe { GetLastInputInfo(&mut info) } != 0).then_some(info.time)
    }

    fn foreground_pid() -> Option<u32> {
        let window = unsafe { GetForegroundWindow() };
        if window.is_null() {
            return None;
        }
        let mut process_id = 0u32;
        unsafe { GetWindowThreadProcessId(window, &mut process_id) };
        (process_id != 0).then_some(process_id)
    }

    fn process_window_rect(process_id: u32, scale: f64) -> Option<ScreenRect> {
        struct Search {
            process_id: u32,
            window: Hwnd,
            area: i64,
        }

        unsafe extern "system" fn callback(window: Hwnd, lparam: isize) -> i32 {
            let search = &mut *(lparam as *mut Search);
            let mut owner = 0u32;
            GetWindowThreadProcessId(window as *mut std::ffi::c_void, &mut owner);
            if owner != search.process_id || IsWindowVisible(window) == 0 {
                return 1;
            }
            let mut rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(window as *mut std::ffi::c_void, &mut rect) == 0 {
                return 1;
            }
            let width = (rect.right - rect.left).max(0) as i64;
            let height = (rect.bottom - rect.top).max(0) as i64;
            let area = width * height;
            if area > search.area {
                search.window = window;
                search.area = area;
            }
            1
        }

        let mut search = Search {
            process_id,
            window: 0,
            area: 0,
        };
        unsafe {
            EnumWindows(Some(callback), &mut search as *mut Search as isize);
        }
        if search.window == 0 {
            return None;
        }
        let mut rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetWindowRect(search.window as *mut std::ffi::c_void, &mut rect) } == 0 {
            return None;
        }
        Some(ScreenRect {
            x: rect.left,
            y: rect.top,
            width: (rect.right - rect.left).max(0) as u32,
            height: (rect.bottom - rect.top).max(0) as u32,
            scale,
        })
    }

    fn raise_topmost(window: &Window) {
        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        const HWND_TOPMOST: isize = -1;
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_SHOWWINDOW: u32 = 0x0040;
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST as *mut std::ffi::c_void,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
    }

    fn emit(value: &serde_json::Value) {
        let mut stdout = std::io::stdout().lock();
        let _ = writeln!(stdout, "{value}");
        let _ = stdout.flush();
    }
}

/// 官方页面鉴权只允许在电视业务域名内导航，避免被页面脚本带到任意
/// 第三方站点（包括 `yangshipin.cn.evil.example` 这类后缀伪装）。
pub(crate) fn navigation_allowed(raw: &str) -> bool {
    if raw.eq_ignore_ascii_case("about:blank") {
        return true;
    }
    let Ok(url) = Url::parse(raw) else {
        return false;
    };
    if url.scheme() != "https" {
        return false;
    }
    let Some(host) = url.host_str().map(str::to_ascii_lowercase) else {
        return false;
    };
    const ALLOWED_ROOTS: [&str; 4] = ["yangshipin.cn", "cctv.com", "cctv.cn", "cntv.cn"];
    ALLOWED_ROOTS
        .iter()
        .any(|root| host == *root || host.ends_with(&format!(".{root}")))
}

#[cfg(test)]
mod tests {
    use super::navigation_allowed;

    #[test]
    fn navigation_is_limited_to_official_television_domains() {
        for url in [
            "https://yangshipin.cn/tv/home?pid=600001859",
            "https://www.yangshipin.cn/",
            "https://passport.cctv.com/login",
            "https://tv.cctv.cn/live",
        ] {
            assert!(navigation_allowed(url), "{url}");
        }
        assert!(navigation_allowed("about:blank"));
        for url in [
            "http://yangshipin.cn/tv/home",
            "https://yangshipin.cn.evil.example/tv",
            "https://evil.example/?next=yangshipin.cn",
            "javascript:alert(1)",
            "file:///C:/Windows/win.ini",
        ] {
            assert!(!navigation_allowed(url), "{url}");
        }
    }
}
