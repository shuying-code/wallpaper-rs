//! 远程桌面引擎门面：集成 Aurora Desk 客户端核心（`aurora-viewer`、`aurora-host`、
//! `aurora-p2p`、`aurora-video`、`aurora-client-core`）。
//!
//! 职责：
//! - 在主程序启动最早期拦截 Windows 安全桌面服务与提权输入助手内部参数；
//! - 托管共享的 Tokio 运行时、`HostSession`（本机被控共享）与 `ControllerSession`（远程控制端）；
//! - 复用 Aurora Desk 的帧合成管线（关键帧 + 局部补丁顺序叠加、NV12→RGBA、光标形态缓存、文件传输）；
//! - 向 `wallpaper-app` 与 `wp-ui-pages` 暴露轻量的只读视图/动作接口。

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use aurora_client_core::config::host_config::{HostConfig, HostStatus};
use aurora_client_core::contract::{
    accepts_frame, partial_frame_is_contiguous, ControllerCommand, ControllerConfig,
    ControllerEvent, ControllerStatus, CursorState, FileDirection, RemoteFrame, RouteInfo,
    TransportStats,
};
use aurora_client_core::repository::settings_repository::Settings;
use aurora_host::{host::permission_service, HostSession};
use aurora_p2p::network::session_transport::{connect_relay, websocket_url};
use aurora_proto::proto::{
    generate_password, generate_session_code, normalize_code, KeyEvent, MonitorInfo, NoticeLevel,
};
use aurora_viewer::{ControllerSession, NativeCursorManager};
use eframe::egui::{self, Color32, TextureHandle, TextureOptions, Vec2};
use zeroize::Zeroize;

pub use aurora_client_core::config::host_config::HostStatus as RemoteHostStatus;
pub use aurora_client_core::contract::{
    ControllerCommand as RemoteCommand, ControllerStatus as RemoteControllerStatus,
    CursorState as RemoteCursorState, FileDirection as RemoteFileDirection,
    RouteInfo as RemoteRouteInfo, TransportStats as RemoteTransportStats,
};
pub use aurora_client_core::repository::settings_repository::{
    Settings as RemoteSettings, MAX_TARGET_FPS, MIN_TARGET_FPS,
};
pub use aurora_proto::proto::{KeyEvent as RemoteKeyEvent, MonitorInfo as RemoteMonitorInfo, MouseButton as RemoteMouseButton, MouseEventKind as RemoteMouseEventKind};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_NOTICES: usize = 6;
const NOTICE_TTL: Duration = Duration::from_secs(10);

/// 在 GUI 初始化前拦截 Aurora Desk 的内部助手进程参数（安全桌面服务、UAC 输入助手）。
///
/// 普通启动 `wallpaper-rs` 时不会触发 UAC 提权，直接返回 `None`。
pub fn handle_internal_args(args: &[String]) -> Option<i32> {
    #[cfg(windows)]
    {
        let tail = if args.len() > 1 { &args[1..] } else { &[] };
        if tail.first().map(String::as_str) == Some(aurora_host::system::secure::SECURE_SERVICE_FLAG)
        {
            return Some(aurora_host::system::secure::service_cli_with_args(
                &tail[1..],
            ));
        }
        if let Some((port, token, user_sid)) = input_helper_request(tail) {
            if let Err(err) = aurora_host::system::elevated::run_input_helper(
                port,
                &token,
                user_sid.as_deref(),
            ) {
                eprintln!("aurora input helper failed: {err}");
                return Some(1);
            }
            return Some(0);
        }
    }
    #[cfg(not(windows))]
    let _ = args;
    None
}

#[cfg(windows)]
fn input_helper_request(args: &[String]) -> Option<(u16, String, Option<String>)> {
    let port = args
        .iter()
        .position(|arg| arg == "--input-helper-port")
        .and_then(|index| args.get(index + 1))?
        .parse::<u16>()
        .ok()?;
    let token = args
        .iter()
        .position(|arg| arg == "--input-helper-token")
        .and_then(|index| args.get(index + 1))?
        .clone();
    let user_sid = args
        .iter()
        .position(|arg| arg == "--input-helper-user-sid")
        .and_then(|index| args.get(index + 1))
        .cloned();
    Some((port, token, user_sid))
}

/// 中继连接检测状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayCheckState {
    NotConfigured,
    Checking,
    Connected,
    Failed(String),
}

impl RelayCheckState {
    pub fn label(&self) -> String {
        match self {
            Self::NotConfigured => "未配置中继".into(),
            Self::Checking => "正在检测…".into(),
            Self::Connected => "中继可用".into(),
            Self::Failed(reason) => reason.clone(),
        }
    }
}

/// 已解码的远端光标字形缓存。
pub struct CursorSprite {
    pub width: u16,
    pub height: u16,
    pub hotspot_x: u16,
    pub hotspot_y: u16,
    pub rgba: Vec<u8>,
    pub texture: Option<TextureHandle>,
}

/// 待确认的接收文件请求。
#[derive(Clone, Debug)]
pub struct FileOfferItem {
    pub transfer_id: u32,
    pub name: String,
    pub size: u64,
}

/// 文件传输进度记录。
#[derive(Clone, Debug)]
pub struct FileTransferItem {
    pub transfer_id: u32,
    pub direction: FileDirection,
    pub name: String,
    pub transferred: u64,
    pub total: u64,
    pub status: String,
    pub path: Option<PathBuf>,
}

/// 会话通知条。
#[derive(Clone, Debug)]
pub struct NoticeItem {
    pub at: Instant,
    pub text: String,
    pub color: Color32,
}

/// 控制端画面与会话状态。
pub struct RemoteViewState {
    pub texture: Option<TextureHandle>,
    pub size: [usize; 2],
    canvas: Vec<u8>,
    canvas_size: Option<[usize; 2]>,
    last_seq: u64,
    pub last_frame_at: Option<Instant>,
    pub jpeg_bytes: usize,
    pub fps_estimate: f32,
    pub bandwidth_kbps: f32,
    pub latency_ms: Option<u32>,
    pub command_monitor: u32,
    pub displayed_monitor: Option<u32>,
    pub remote_monitors: Vec<MonitorInfo>,
    pub cursor: Option<CursorState>,
    pub cursor_shapes: HashMap<u64, CursorSprite>,
    cursor_shape_req: Option<(u64, Instant)>,
    pub secure_desktop: bool,
    pub secure_interactive: bool,
    pub secure_reason: String,
    awaiting_keyframe: bool,
    resync_due: bool,
    resync_requested_at: Option<Instant>,
    fps_window_start: Option<Instant>,
    fps_window_frames: u32,
    bw_window_bytes: usize,
}

impl Default for RemoteViewState {
    fn default() -> Self {
        Self {
            texture: None,
            size: [0, 0],
            canvas: Vec::new(),
            canvas_size: None,
            last_seq: 0,
            last_frame_at: None,
            jpeg_bytes: 0,
            fps_estimate: 0.0,
            bandwidth_kbps: 0.0,
            latency_ms: None,
            command_monitor: 0,
            displayed_monitor: None,
            remote_monitors: Vec::new(),
            cursor: None,
            cursor_shapes: HashMap::new(),
            cursor_shape_req: None,
            secure_desktop: false,
            secure_interactive: false,
            secure_reason: String::new(),
            awaiting_keyframe: true,
            resync_due: false,
            resync_requested_at: None,
            fps_window_start: None,
            fps_window_frames: 0,
            bw_window_bytes: 0,
        }
    }
}

impl RemoteViewState {
    pub fn has_picture(&self) -> bool {
        self.texture.is_some()
    }

    pub fn picture_size(&self) -> Option<Vec2> {
        self.texture.as_ref().map(|t| t.size_vec2())
    }
}

/// 远程桌面主控制器。
pub struct RemoteController {
    runtime: Option<tokio::runtime::Runtime>,
    pub settings: Settings,
    pub gpus: Vec<String>,

    // ---- 控制端 ----
    pub session: Option<ControllerSession>,
    pub status: ControllerStatus,
    pub route: Option<RouteInfo>,
    pub transport: Option<TransportStats>,
    pub view: RemoteViewState,
    pub connect_error: Option<String>,
    pub connect_started_at: Option<Instant>,
    pub fullscreen: bool,
    pub file_offers: Vec<FileOfferItem>,
    pub file_transfers: Vec<FileTransferItem>,
    pub notices: Vec<NoticeItem>,
    pub native_cursor: NativeCursorManager,
    pub native_cursor_attached: bool,
    pub pressed_mouse: [bool; 3],
    pub held_keys: HashSet<String>,
    pub last_modifiers: egui::Modifiers,
    pub last_pointer_sent: Option<(u32, f64, f64)>,
    pub last_pointer_sent_at: Option<Instant>,

    // ---- 被控端 ----
    host_session: Option<HostSession>,
    host_status_rx: Option<tokio::sync::watch::Receiver<HostStatus>>,
    pub host_status: Option<HostStatus>,
    pub share_code: String,
    pub share_password: String,
    pub share_running: bool,
    pub share_message: String,

    // ---- 中继检测 ----
    pub relay_check: RelayCheckState,
    relay_check_rx: Option<mpsc::Receiver<Result<(), String>>>,
    last_relay_checked: String,
}

impl Default for RemoteController {
    fn default() -> Self {
        Self::new()
    }
}

impl RemoteController {
    pub fn new() -> Self {
        let mut settings = Settings::load();
        settings.clamp();
        settings.normalize_relay_host();

        let (share_code, share_password) = if settings.keep_share_session
            && !settings.share_code.trim().is_empty()
            && !settings.share_password.trim().is_empty()
        {
            (
                settings.share_code.trim().to_string(),
                settings.share_password.trim().to_string(),
            )
        } else {
            (generate_session_code(), generate_password())
        };

        let relay_check = if settings.relay_url.trim().is_empty() {
            RelayCheckState::NotConfigured
        } else {
            RelayCheckState::Checking
        };

        let gpus = aurora_video::gpus()
            .into_iter()
            .map(|g| format!("{g}"))
            .collect();

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .thread_name("wp-remote")
            .build()
            .ok();

        let mut controller = Self {
            runtime,
            settings,
            gpus,
            session: None,
            status: ControllerStatus::Stopped("未连接".into()),
            route: None,
            transport: None,
            view: RemoteViewState::default(),
            connect_error: None,
            connect_started_at: None,
            fullscreen: false,
            file_offers: Vec::new(),
            file_transfers: Vec::new(),
            notices: Vec::new(),
            native_cursor: NativeCursorManager::default(),
            native_cursor_attached: false,
            pressed_mouse: [false; 3],
            held_keys: HashSet::new(),
            last_modifiers: egui::Modifiers::default(),
            last_pointer_sent: None,
            last_pointer_sent_at: None,
            host_session: None,
            host_status_rx: None,
            host_status: None,
            share_code,
            share_password,
            share_running: false,
            share_message: "本机共享未启动".into(),
            relay_check,
            relay_check_rx: None,
            last_relay_checked: String::new(),
        };

        if !controller.settings.relay_url.trim().is_empty() {
            controller.test_relay();
            if controller.settings.start_host_on_launch {
                controller.start_host();
            }
        }
        controller
    }

    /// 供 `App` 附着主窗口句柄以启用 Windows 硬件光标。
    pub fn attach_window(&mut self, hwnd: isize) {
        if hwnd != 0 && !self.native_cursor_attached && self.native_cursor.is_supported() {
            self.native_cursor.attach(hwnd);
            self.native_cursor_attached = true;
        }
    }

    pub fn is_live(&self) -> bool {
        self.status.is_live()
    }

    pub fn is_connecting(&self) -> bool {
        matches!(
            self.status,
            ControllerStatus::Connecting
                | ControllerStatus::WaitingPeer
                | ControllerStatus::Authenticating
                | ControllerStatus::Reconnecting { .. }
        )
    }

    pub fn is_busy(&self) -> bool {
        self.is_live() || self.is_connecting() || self.relay_check_rx.is_some()
    }

    pub fn save_settings(&mut self) {
        self.settings.clamp();
        self.settings.normalize_relay_host();
        if self.settings.keep_share_session {
            self.settings.share_code = self.share_code.clone();
            self.settings.share_password = self.share_password.clone();
        } else {
            self.settings.share_code.clear();
            self.settings.share_password.clear();
        }
        self.settings.save();
    }

    pub fn resolved_relay_ws(&self) -> Result<String, String> {
        let raw = self.settings.relay_url.trim();
        if raw.is_empty() {
            return Err("请先在「远程设置」中填写中继服务器地址".into());
        }
        websocket_url(raw).map_err(|e| e.to_string())
    }

    fn derived_p2p_server(&self) -> Option<String> {
        let explicit = self.settings.p2p_server.trim();
        if !explicit.is_empty() {
            return Some(explicit.to_string());
        }
        let relay = self.settings.relay_url.trim();
        if relay.is_empty() {
            return None;
        }
        aurora_host::derive_p2p_endpoint(relay, None)
            .ok()
            .flatten()
            .map(|addr| addr.to_string())
    }

    pub fn test_relay(&mut self) {
        let url = match self.resolved_relay_ws() {
            Ok(url) => url,
            Err(_) => {
                self.relay_check = RelayCheckState::NotConfigured;
                self.relay_check_rx = None;
                return;
            }
        };
        let Some(runtime) = self.runtime.as_ref() else {
            self.relay_check = RelayCheckState::Failed("异步运行时不可用".into());
            return;
        };
        self.last_relay_checked = url.clone();
        self.relay_check = RelayCheckState::Checking;
        let (tx, rx) = mpsc::channel();
        self.relay_check_rx = Some(rx);
        runtime.spawn(async move {
            let result = match connect_relay(&url).await {
                Ok((ws, _choice, _endpoint)) => {
                    drop(ws);
                    Ok(())
                }
                Err(err) => Err(format!("连接失败：{err}")),
            };
            let _ = tx.send(result);
        });
    }

    pub fn start_host(&mut self) {
        let relay_url = self.settings.relay_url.trim().to_string();
        if relay_url.is_empty() {
            self.share_running = false;
            self.share_message = "请先在「远程设置」中配置中继服务器地址".into();
            self.host_status = Some(HostStatus::Error(self.share_message.clone()));
            return;
        }
        let Some(runtime) = self.runtime.as_ref() else {
            self.share_running = false;
            self.share_message = "异步运行时不可用".into();
            return;
        };

        // 先停止旧会话，避免重复注册房间。
        if let Some(session) = self.host_session.take() {
            session.abort();
        }
        self.host_status_rx = None;

        permission_service::request_startup_permissions(true, true, false);

        let config = HostConfig {
            relay_url,
            code: Some(self.share_code.clone()),
            password: Some(self.share_password.clone()),
            device_name: self.settings.display_name.clone(),
            monitor_id: None,
            quality: self.settings.quality,
            max_width: self.settings.max_width,
            target_fps: self.settings.target_fps,
            allow_input: true,
            elevate_input: true,
            allow_clipboard: true,
            record_dir: None,
            file_receive_dir: Some(PathBuf::from(self.settings.file_download_dir.clone())),
            file_share_dir: (!self.settings.file_share_dir.trim().is_empty())
                .then(|| PathBuf::from(self.settings.file_share_dir.trim())),
            file_receive_quota_bytes: Some(
                u64::from(self.settings.file_receive_quota_gb.max(1)) * 1024 * 1024 * 1024,
            ),
            p2p_server: self.derived_p2p_server(),
        };

        match HostSession::start_on(runtime.handle(), config) {
            Ok(session) => {
                self.share_code = session.code().to_string();
                replace_secret(&mut self.share_password, session.password().to_string());
                if self.settings.keep_share_session {
                    self.settings.share_code = self.share_code.clone();
                    self.settings.share_password = self.share_password.clone();
                    self.settings.save();
                }
                self.host_status_rx = Some(session.status_rx());
                self.host_status = Some(HostStatus::Starting);
                self.share_running = true;
                self.share_message = "被控引擎已启动，正在注册房间…".into();
                self.host_session = Some(session);
            }
            Err(err) => {
                self.share_running = false;
                self.share_message = format!("无法启动本机共享：{err}");
                self.host_status = Some(HostStatus::Error(err.to_string()));
            }
        }
    }

    pub fn stop_host(&mut self) {
        if let Some(session) = self.host_session.take() {
            session.abort();
        }
        self.host_status_rx = None;
        self.host_status = Some(HostStatus::Stopped);
        self.share_running = false;
        self.share_message = "本机共享已停止".into();
    }

    pub fn regenerate_share_code(&mut self) {
        self.share_code = generate_session_code();
        replace_secret(&mut self.share_password, generate_password());
        if self.settings.keep_share_session {
            self.save_settings();
        }
        if self.share_running {
            self.start_host();
        }
    }

    pub fn apply_share_password(&mut self, new_password: String) -> Result<(), String> {
        let trimmed = new_password.trim();
        if trimmed.len() < 4 {
            return Err("共享密码至少需要 4 个字符".into());
        }
        replace_secret(&mut self.share_password, trimmed.to_string());
        if self.settings.keep_share_session {
            self.save_settings();
        }
        if self.share_running {
            self.start_host();
        }
        Ok(())
    }

    pub fn set_keep_share_session(&mut self, keep: bool) {
        self.settings.keep_share_session = keep;
        self.save_settings();
    }

    pub fn connect(
        &mut self,
        code_input: &str,
        password_input: &str,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> Result<(), String> {
        let code = normalize_code(code_input).map_err(|e| format!("会话码无效：{e}"))?;
        let password = password_input.trim().to_string();
        if password.is_empty() {
            return Err("请输入连接密码".into());
        }
        let relay_url = self.resolved_relay_ws()?;
        let runtime_handle = self
            .runtime
            .as_ref()
            .ok_or_else(|| "异步运行时不可用".to_string())?
            .handle()
            .clone();

        self.disconnect();
        self.connect_error = None;
        self.connect_started_at = Some(Instant::now());
        self.status = ControllerStatus::Connecting;
        self.route = None;
        self.transport = None;
        self.view = RemoteViewState::default();
        self.file_offers.clear();
        self.file_transfers.clear();

        let config = ControllerConfig {
            relay_url,
            code,
            password,
            client_name: self.settings.display_name.clone(),
            quality: self.settings.quality,
            max_width: self.settings.max_width,
            target_fps: self.settings.target_fps,
            input_enabled: true,
            allow_clipboard: true,
            allow_clipboard_image: true,
            auto_reconnect: self.settings.auto_reconnect,
            download_dir: Some(PathBuf::from(self.settings.file_download_dir.clone())),
            p2p_server: self.derived_p2p_server(),
            prefer_nv12: false,
        };

        let session = ControllerSession::connect_with_repaint(&runtime_handle, config, repaint);
        self.session = Some(session);
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if let Some(mut session) = self.session.take() {
            session.stop();
        }
        self.native_cursor.clear_active();
        self.native_cursor.clear_cache();
        self.status = ControllerStatus::Stopped("已断开".into());
        self.connect_started_at = None;
        self.fullscreen = false;
        self.view = RemoteViewState::default();
        self.route = None;
        self.transport = None;
        self.pressed_mouse = [false; 3];
        self.held_keys.clear();
        self.last_pointer_sent = None;
        self.last_pointer_sent_at = None;
    }

    pub fn send_command(&self, cmd: ControllerCommand) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.try_command(cmd))
    }

    pub fn select_monitor(&mut self, monitor_id: u32) {
        self.view.command_monitor = monitor_id;
        self.view.awaiting_keyframe = true;
        self.view.resync_due = true;
        let _ = self.send_command(ControllerCommand::RequestKeyframe);
    }

    pub fn request_keyframe(&mut self) {
        self.view.awaiting_keyframe = true;
        let _ = self.send_command(ControllerCommand::RequestKeyframe);
    }

    pub fn send_file(&mut self, path: PathBuf) {
        if self.send_command(ControllerCommand::FileUpload(path.clone())) {
            self.push_notice(
                format!(
                    "已请求发送文件：{}",
                    path.file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("文件")
                ),
                Color32::from_rgb(90, 170, 255),
            );
        }
    }

    pub fn accept_file_offer(&mut self, transfer_id: u32) {
        if self.send_command(ControllerCommand::FileAccept { transfer_id }) {
            self.file_offers.retain(|o| o.transfer_id != transfer_id);
        }
    }

    pub fn reject_file_offer(&mut self, transfer_id: u32) {
        if self.send_command(ControllerCommand::FileCancel { transfer_id }) {
            self.file_offers.retain(|o| o.transfer_id != transfer_id);
        }
    }

    pub fn send_ctrl_alt_del(&self) {
        for code in ["ControlLeft", "AltLeft", "Delete"] {
            let _ = self.send_command(ControllerCommand::Key(KeyEvent::Down {
                key: code.into(),
            }));
        }
        for code in ["Delete", "AltLeft", "ControlLeft"] {
            let _ = self.send_command(ControllerCommand::Key(KeyEvent::Up {
                key: code.into(),
            }));
        }
    }

    pub fn push_notice(&mut self, text: String, color: Color32) {
        self.notices.push(NoticeItem {
            at: Instant::now(),
            text,
            color,
        });
        if self.notices.len() > MAX_NOTICES {
            let drop_count = self.notices.len() - MAX_NOTICES;
            self.notices.drain(0..drop_count);
        }
    }

    /// 每帧调用：轮询中继探测、被控端状态、控制端事件并合成远端帧纹理。
    pub fn tick(&mut self, ctx: &egui::Context) {
        self.poll_relay_check();
        self.poll_host();
        self.enforce_connect_timeout();
        self.drain_events(ctx);
        self.notices.retain(|n| n.at.elapsed() < NOTICE_TTL);

        // 若本地缺失帧基线，按节流请求关键帧重同步。
        if self.view.resync_due && self.is_live() {
            let due = self
                .view
                .resync_requested_at
                .is_none_or(|at| at.elapsed() >= Duration::from_millis(800));
            if due {
                self.view.resync_due = false;
                self.view.resync_requested_at = Some(Instant::now());
                let _ = self.send_command(ControllerCommand::RequestKeyframe);
            }
        }

        // 按需请求远端光标形态。
        if let Some(cursor) = self.view.cursor {
            if cursor.visible
                && cursor.hash != 0
                && !self.view.cursor_shapes.contains_key(&cursor.hash)
            {
                let should_req = match self.view.cursor_shape_req {
                    Some((h, at)) => h != cursor.hash || at.elapsed() >= Duration::from_secs(2),
                    None => true,
                };
                if should_req {
                    self.view.cursor_shape_req = Some((cursor.hash, Instant::now()));
                    let _ = self.send_command(ControllerCommand::RequestCursorShape {
                        hash: cursor.hash,
                    });
                }
            }
        }
    }

    pub fn shutdown(&mut self) {
        self.disconnect();
        self.stop_host();
    }

    fn poll_relay_check(&mut self) {
        let Some(rx) = self.relay_check_rx.as_ref() else {
            return;
        };
        let Ok(result) = rx.try_recv() else {
            return;
        };
        self.relay_check_rx = None;
        self.relay_check = match result {
            Ok(()) => RelayCheckState::Connected,
            Err(reason) => RelayCheckState::Failed(reason),
        };
    }

    fn poll_host(&mut self) {
        let Some(rx) = self.host_status_rx.as_mut() else {
            return;
        };
        if !rx.has_changed().unwrap_or(false) {
            return;
        }
        let current = rx.borrow_and_update().clone();
        self.share_message = match &current {
            HostStatus::Starting => "正在启动本机共享…".into(),
            HostStatus::WaitingPeer { .. } => "已就绪，等待控制端接入".into(),
            HostStatus::Connected { peer } => format!("控制端 {peer} 已连接，正在共享屏幕"),
            HostStatus::Locked { remaining_secs } => {
                format!("密码错误次数过多，已锁定 {remaining_secs} 秒")
            }
            HostStatus::Error(err) => format!("共享出错：{err}"),
            HostStatus::Stopped => {
                self.share_running = false;
                "本机共享已停止".into()
            }
        };
        self.host_status = Some(current);
    }

    fn enforce_connect_timeout(&mut self) {
        let Some(started) = self.connect_started_at else {
            return;
        };
        if self.is_live() {
            self.connect_started_at = None;
            return;
        }
        if started.elapsed() >= CONNECT_TIMEOUT && self.is_connecting() {
            self.disconnect();
            let msg = "连接超时，请检查会话码、密码或中继服务器状态".to_string();
            self.connect_error = Some(msg.clone());
            self.status = ControllerStatus::Stopped(msg);
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        let mut best_full: Option<RemoteFrame> = None;
        let mut partials = Vec::new();
        let mut events = Vec::new();
        if let Some(session) = self.session.as_mut() {
            while let Ok(event) = session.events.try_recv() {
                events.push(event);
                if events.len() >= 128 {
                    break;
                }
            }
        }
        if events.is_empty() {
            return;
        }

        let mut new_notices = Vec::new();
        for event in events {
            match event {
                ControllerEvent::Status(status) => {
                    if status.session_id() != self.status.session_id() {
                        best_full = None;
                        partials.clear();
                    }
                    if matches!(
                        &status,
                        ControllerStatus::Connected { .. }
                            | ControllerStatus::AuthFailed(_)
                            | ControllerStatus::Stopped(_)
                    ) {
                        self.connect_started_at = None;
                    }
                    if let ControllerStatus::AuthFailed(ref reason) = status {
                        self.connect_error = Some(reason.clone());
                    }
                    if let ControllerStatus::Connected { monitors, .. } = &status {
                        self.view = RemoteViewState::default();
                        self.route = None;
                        self.native_cursor.clear_cache();
                        self.pressed_mouse = [false; 3];
                        self.held_keys.clear();
                        self.last_modifiers = egui::Modifiers::default();
                        self.view.remote_monitors = monitors.clone();
                        if let Some(first) = monitors.first() {
                            self.view.command_monitor = first.id;
                        }
                    }
                    self.status = status;
                }
                ControllerEvent::Frame(frame) => {
                    if self.status.session_id() == Some(frame.session_id) {
                        if frame.is_full() {
                            if best_full
                                .as_ref()
                                .is_none_or(|current| frame.seq > current.seq)
                            {
                                best_full = Some(frame);
                            }
                        } else {
                            partials.push(frame);
                        }
                    }
                }
                ControllerEvent::FrameDecodeFailed(err) => {
                    self.view.awaiting_keyframe = true;
                    self.view.resync_due = true;
                    new_notices.push((err, Color32::from_rgb(245, 180, 65)));
                }
                ControllerEvent::Cursor(cursor) => {
                    self.view.cursor = Some(cursor);
                    ctx.request_repaint();
                }
                ControllerEvent::CursorShape(shape) => {
                    self.view.cursor_shape_req = None;
                    if !self.view.cursor_shapes.contains_key(&shape.hash) {
                        if let Ok(dynamic) = image::load_from_memory(&shape.png) {
                            let rgba = dynamic.to_rgba8();
                            self.view.cursor_shapes.insert(
                                shape.hash,
                                CursorSprite {
                                    width: shape.width,
                                    height: shape.height,
                                    hotspot_x: shape.hotspot_x,
                                    hotspot_y: shape.hotspot_y,
                                    rgba: rgba.into_raw(),
                                    texture: None,
                                },
                            );
                        }
                    }
                }
                ControllerEvent::PlainVideoEnabled => {}
                ControllerEvent::Latency(ms) => {
                    self.view.latency_ms = Some(ms);
                }
                ControllerEvent::Notice(level, text) => {
                    let color = match level {
                        NoticeLevel::Info => Color32::from_rgb(90, 170, 255),
                        NoticeLevel::Warning => Color32::from_rgb(245, 180, 65),
                        NoticeLevel::Error => Color32::from_rgb(240, 95, 95),
                    };
                    new_notices.push((text, color));
                }
                ControllerEvent::SecureDesktop {
                    active,
                    interactive,
                    reason,
                } => {
                    self.view.secure_desktop = active;
                    self.view.secure_interactive = active && interactive;
                    self.view.secure_reason = reason;
                    if active {
                        self.held_keys.clear();
                        self.pressed_mouse = [false; 3];
                        self.native_cursor.clear_active();
                    } else {
                        if self.view.cursor.is_some_and(|c| c.hash == 0) {
                            self.view.cursor = None;
                        }
                        self.view.awaiting_keyframe = true;
                        self.view.resync_due = true;
                    }
                }
                ControllerEvent::ClipboardText(text) => {
                    new_notices.push((
                        format!("已同步远端剪贴板（{} 字符）", text.chars().count()),
                        Color32::from_rgb(120, 210, 165),
                    ));
                }
                ControllerEvent::Transport(stats) => {
                    self.transport = Some(stats);
                }
                ControllerEvent::Route(route) => {
                    self.route = Some(route);
                }
                ControllerEvent::FileOffer {
                    transfer_id,
                    name,
                    size,
                    ..
                } => {
                    if !self
                        .file_offers
                        .iter()
                        .any(|o| o.transfer_id == transfer_id)
                    {
                        self.file_offers.push(FileOfferItem {
                            transfer_id,
                            name,
                            size,
                        });
                    }
                }
                ControllerEvent::FileProgress {
                    transfer_id,
                    direction,
                    name,
                    transferred,
                    total,
                } => {
                    self.upsert_transfer(
                        transfer_id,
                        direction,
                        name,
                        transferred,
                        total,
                        "传输中".into(),
                        None,
                    );
                }
                ControllerEvent::FileCompleted {
                    transfer_id,
                    direction,
                    name,
                    path,
                    ..
                } => {
                    self.upsert_transfer(
                        transfer_id,
                        direction,
                        name.clone(),
                        1,
                        1,
                        "已完成".into(),
                        Some(path.clone()),
                    );
                    self.file_offers.retain(|o| o.transfer_id != transfer_id);
                    new_notices.push((
                        format!("文件传输完成：{name} → {}", path.display()),
                        Color32::from_rgb(80, 210, 145),
                    ));
                }
                ControllerEvent::FileFailed {
                    transfer_id,
                    direction,
                    name,
                    error,
                } => {
                    self.upsert_transfer(
                        transfer_id,
                        direction,
                        name.clone(),
                        0,
                        1,
                        format!("失败：{error}"),
                        None,
                    );
                    self.file_offers.retain(|o| o.transfer_id != transfer_id);
                    new_notices.push((
                        format!("文件传输失败：{name} · {error}"),
                        Color32::from_rgb(240, 95, 95),
                    ));
                }
            }
        }
        for (text, color) in new_notices {
            self.push_notice(text, color);
        }

        let frames = select_batch_frames(best_full, partials);
        for mut frame in frames {
            if !accepts_frame(self.view.last_seq, frame.seq) {
                continue;
            }
            let full = frame.is_full();
            let canvas_size = [frame.frame_width as usize, frame.frame_height as usize];
            let needs_base = self.view.canvas_size != Some(canvas_size);
            if !full
                && !partial_patch_can_apply(
                    self.view.last_seq,
                    frame.seq,
                    !needs_base && self.view.has_picture(),
                    self.view.awaiting_keyframe,
                )
            {
                self.view.awaiting_keyframe = true;
                self.view.resync_due = true;
                self.view.last_seq = frame.seq;
                self.view.displayed_monitor = Some(frame.monitor_id);
                continue;
            }

            self.view.awaiting_keyframe = false;
            self.view.last_seq = frame.seq;
            self.view.displayed_monitor = Some(frame.monitor_id);
            self.view.size = canvas_size;
            self.view.jpeg_bytes = frame.jpeg_bytes;
            let now = Instant::now();
            self.view.last_frame_at = Some(now);
            let win_start = self.view.fps_window_start.get_or_insert(now);
            self.view.fps_window_frames = self.view.fps_window_frames.saturating_add(1);
            self.view.bw_window_bytes = self.view.bw_window_bytes.saturating_add(frame.jpeg_bytes);
            let elapsed = win_start.elapsed().as_secs_f32();
            if elapsed >= 0.8 {
                self.view.fps_estimate = self.view.fps_window_frames as f32 / elapsed;
                self.view.bandwidth_kbps =
                    (self.view.bw_window_bytes as f32 * 8.0 / 1000.0) / elapsed;
                self.view.fps_window_start = Some(now);
                self.view.fps_window_frames = 0;
                self.view.bw_window_bytes = 0;
            }

            if full {
                let rgba_data = if let Some(nv12_data) = frame.nv12.take() {
                    match aurora_video::nv12_to_rgba(
                        &nv12_data,
                        frame.frame_width,
                        frame.frame_height,
                    ) {
                        Ok(rgba) => rgba,
                        Err(_) => {
                            self.view.awaiting_keyframe = true;
                            self.view.resync_due = true;
                            continue;
                        }
                    }
                } else {
                    std::mem::take(&mut frame.rgba)
                };
                if rgba_data.len() < canvas_size[0].saturating_mul(canvas_size[1]).saturating_mul(4)
                {
                    self.view.awaiting_keyframe = true;
                    self.view.resync_due = true;
                    continue;
                }
                self.view.canvas = rgba_data;
                self.view.canvas_size = Some(canvas_size);
                let image = egui::ColorImage::from_rgba_premultiplied(canvas_size, &self.view.canvas);
                if let Some(texture) = self.view.texture.as_mut() {
                    texture.set(image, TextureOptions::LINEAR);
                } else {
                    self.view.texture = Some(ctx.load_texture(
                        "aurora-remote-frame",
                        image,
                        TextureOptions::LINEAR,
                    ));
                }
            } else if let Some(texture) = self.view.texture.as_mut() {
                if !blit_rgba(
                    &mut self.view.canvas,
                    canvas_size,
                    frame.x,
                    frame.y,
                    frame.width,
                    frame.height,
                    &frame.rgba,
                ) {
                    self.view.awaiting_keyframe = true;
                    self.view.resync_due = true;
                } else {
                    let patch = egui::ColorImage::from_rgba_premultiplied(
                        [frame.width as usize, frame.height as usize],
                        &frame.rgba,
                    );
                    texture.set_partial(
                        [frame.x as usize, frame.y as usize],
                        patch,
                        TextureOptions::LINEAR,
                    );
                }
            }
            ctx.request_repaint();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn upsert_transfer(
        &mut self,
        transfer_id: u32,
        direction: FileDirection,
        name: String,
        transferred: u64,
        total: u64,
        status: String,
        path: Option<PathBuf>,
    ) {
        if let Some(item) = self
            .file_transfers
            .iter_mut()
            .find(|t| t.transfer_id == transfer_id)
        {
            item.transferred = transferred;
            item.total = total;
            item.status = status;
            if path.is_some() {
                item.path = path;
            }
        } else {
            self.file_transfers.push(FileTransferItem {
                transfer_id,
                direction,
                name,
                transferred,
                total,
                status,
                path,
            });
            if self.file_transfers.len() > 24 {
                self.file_transfers.remove(0);
            }
        }
    }
}

impl Drop for RemoteController {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn replace_secret(target: &mut String, value: String) {
    target.zeroize();
    *target = value;
}

/// 将局部 RGBA 补丁写入保留画布；越界直接拒绝。
pub fn blit_rgba(
    canvas: &mut [u8],
    canvas_size: [usize; 2],
    x: u32,
    y: u32,
    patch_width: u32,
    patch_height: u32,
    patch: &[u8],
) -> bool {
    let [canvas_width, canvas_height] = canvas_size;
    let (x, y) = (x as usize, y as usize);
    let (patch_width, patch_height) = (patch_width as usize, patch_height as usize);
    let row_bytes = patch_width.saturating_mul(4);
    if patch_width == 0
        || patch_height == 0
        || patch.len() < row_bytes.saturating_mul(patch_height)
        || x.saturating_add(patch_width) > canvas_width
        || y.saturating_add(patch_height) > canvas_height
    {
        return false;
    }
    for row in 0..patch_height {
        let source = row * row_bytes;
        let target = (y + row) * canvas_width * 4 + x * 4;
        canvas[target..target + row_bytes].copy_from_slice(&patch[source..source + row_bytes]);
    }
    true
}

/// 选择同一批次中的最新关键帧及其后的所有局部帧并按序排列。
pub fn select_batch_frames(
    best_full: Option<RemoteFrame>,
    mut partials: Vec<RemoteFrame>,
) -> Vec<RemoteFrame> {
    let base_seq = best_full.as_ref().map(|f| f.seq);
    partials.retain(|f| base_seq.is_none_or(|seq| f.seq > seq));
    partials.sort_by_key(|f| f.seq);
    partials.dedup_by_key(|f| f.seq);
    let mut out = Vec::with_capacity(partials.len() + usize::from(best_full.is_some()));
    if let Some(full) = best_full {
        out.push(full);
    }
    out.extend(partials);
    out
}

pub fn partial_patch_can_apply(
    last_seq: u64,
    seq: u64,
    has_canvas: bool,
    awaiting_keyframe: bool,
) -> bool {
    has_canvas && !awaiting_keyframe && last_seq != 0 && partial_frame_is_contiguous(last_seq, seq)
}

/// 把 9 位会话码格式化为 `123 456 789`。
pub fn format_session_code(code: &str) -> String {
    let digits: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if digits.len() == 9 {
        format!("{} {} {}", &digits[0..3], &digits[3..6], &digits[6..9])
    } else {
        code.to_string()
    }
}

/// 从粘贴文本中解析「会话码 + 密码」组合。
pub fn parse_share_pair(text: &str) -> Option<(String, String)> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut code = labeled_value(text, &["会话码", "session code", "code"])
        .and_then(|v| normalize_code(&v).ok());
    let mut password = labeled_raw_value(text, &["密码", "password", "pass"]);
    if code.is_none() || password.is_none() {
        let tokens: Vec<&str> = text
            .split(|c: char| {
                c.is_whitespace() || matches!(c, '，' | ',' | '；' | ';' | '|' | '/' | '\\' | '：' | ':')
            })
            .filter(|t| !t.is_empty())
            .collect();
        if code.is_none() {
            code = tokens.iter().find_map(|t| normalize_code(t).ok());
        }
        if password.is_none() {
            if let Some(code_value) = code.as_deref() {
                if let Some(idx) = tokens
                    .iter()
                    .position(|t| normalize_code(t).ok().as_deref() == Some(code_value))
                {
                    if idx + 1 < tokens.len() {
                        password = Some(tokens[idx + 1..].join(" "));
                    }
                }
            }
        }
    }
    let code = code?;
    let password = password?;
    if normalize_code(&password).ok().as_deref() == Some(code.as_str()) && password.len() <= 16 {
        return None;
    }
    Some((code, password))
}

fn labeled_raw_value(text: &str, labels: &[&str]) -> Option<String> {
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        for label in labels {
            let needle = label.to_ascii_lowercase();
            let Some(index) = lower.find(&needle) else {
                continue;
            };
            let rest = &line[index + label.len()..];
            let rest = rest.trim_start_matches(|c: char| {
                c.is_whitespace() || matches!(c, ':' | '：' | '=' | '＝')
            });
            return Some(rest.trim().to_string());
        }
    }
    None
}

fn labeled_value(text: &str, labels: &[&str]) -> Option<String> {
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        for label in labels {
            let needle = label.to_ascii_lowercase();
            let Some(index) = lower.find(&needle) else {
                continue;
            };
            let rest = &line[index + label.len()..];
            let rest = rest.trim_start_matches(|c: char| {
                c.is_whitespace() || matches!(c, ':' | '：' | '=' | '＝')
            });
            let value = rest
                .split(|c: char| c.is_whitespace() || matches!(c, '，' | ',' | '；' | ';'))
                .next()
                .unwrap_or("")
                .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

pub fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aurora_proto::proto::Codec;
    use std::sync::Arc;

    fn frame(seq: u64, patch: bool) -> RemoteFrame {
        RemoteFrame {
            session_id: 1,
            seq,
            timestamp_ms: 0,
            monitor_id: 0,
            frame_width: 4,
            frame_height: 4,
            x: if patch { 1 } else { 0 },
            y: 0,
            width: if patch { 2 } else { 4 },
            height: if patch { 2 } else { 4 },
            rgba: vec![255; 4 * 4 * 4],
            nv12: None,
            codec: Codec::Jpeg,
            jpeg: Vec::new(),
            received_at: Instant::now(),
            jpeg_bytes: 64,
            via_p2p: false,
        }
    }

    #[test]
    fn batch_selection_orders_keyframe_and_newer_patches() {
        let selected = select_batch_frames(
            Some(frame(10, false)),
            vec![frame(12, true), frame(9, true), frame(11, true), frame(11, true)],
        );
        let seqs: Vec<u64> = selected.into_iter().map(|f| f.seq).collect();
        assert_eq!(seqs, vec![10, 11, 12]);
    }

    #[test]
    fn partial_patch_requires_contiguous_canvas() {
        assert!(partial_patch_can_apply(5, 6, true, false));
        assert!(!partial_patch_can_apply(5, 7, true, false));
        assert!(!partial_patch_can_apply(5, 6, false, false));
        assert!(!partial_patch_can_apply(5, 6, true, true));
    }

    #[test]
    fn blit_rgba_rejects_out_of_bounds() {
        let mut canvas = vec![0u8; 4 * 4 * 4];
        let patch = vec![200u8; 2 * 2 * 4];
        assert!(blit_rgba(&mut canvas, [4, 4], 1, 1, 2, 2, &patch));
        assert!(!blit_rgba(&mut canvas, [4, 4], 3, 1, 2, 2, &patch));
        assert_eq!(canvas[(4 + 1) * 4], 200);
    }

    #[test]
    fn parse_share_pair_handles_labeled_and_plain() {
        let labeled = "会话码：123-456-789\n密码：Abc12345";
        let (code, pw) = parse_share_pair(labeled).unwrap();
        assert_eq!(code, "123456789");
        assert_eq!(pw, "Abc12345");

        let plain = "123456789 MySecret!";
        let (code2, pw2) = parse_share_pair(plain).unwrap();
        assert_eq!(code2, "123456789");
        assert_eq!(pw2, "MySecret!");
    }

    #[test]
    fn format_session_code_groups_digits() {
        assert_eq!(format_session_code("123456789"), "123 456 789");
        assert_eq!(format_session_code("123-456-789"), "123 456 789");
    }

    #[test]
    fn internal_args_ignore_normal_flags() {
        let args = vec!["wallpaper-rs.exe".into(), "--tab".into(), "remote".into()];
        assert_eq!(handle_internal_args(&args), None);
        let _ = Arc::new(0u8);
    }
}
