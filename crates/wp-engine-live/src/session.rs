//! 直播会话状态机：隐藏 WebView2 鉴权宿主、mpv 原生播放与官方播放器回退。
//!
//! 会话层不把播放地址写入配置、日志或界面快照。地址只存在于桥事件和
//! mpv 子进程命令行中；失败提示只包含频道与原因，不包含 token / query。

use super::bridge::{formats_high_to_low, BridgeEvent, LiveInfo, StreamFormat}; // 引入模块 super::bridge::
use super::embed::{EmbedEvent, LiveEmbedHost}; // 引入模块 super::embed::
use super::host::{HostCommand, HostEvent, LiveHost}; // 引入模块 super::host::
use wp_engine_peripherals::media::Mpv; // 引入模块 wp_engine_peripherals::media::Mpv
use wp_domain::contracts::live::LiveEmbedViewport; // 引入模块 wp_domain::contracts::live::LiveEmbedViewport
use wp_domain::domain::live::model::{Channel, ChannelCatalog, OverlayState, QualityOption}; // 引入模块 wp_domain::domain::live::model::
use std::sync::mpsc::{self, Receiver}; // 引入模块 std::sync::mpsc::
use std::time::{Duration, Instant}; // 引入模块 std::time::

const VOLUME_DEFAULT: f64 = 80.0; // 定义常量 VOLUME_DEFAULT
const QUALITY_WAIT_TIMEOUT: Duration = Duration::from_secs(15); // 定义常量 QUALITY_WAIT_TIMEOUT

pub use wp_domain::contracts::live::{LivePhase, LiveSnapshot}; // 引入模块 wp_domain::contracts::live::

pub struct LiveController { // 定义结构体 LiveController
    catalog: ChannelCatalog, // 字段/参数 catalog
    catalog_error: Option<String>, // 字段/参数 catalog_error
    selected: Option<Channel>, // 字段/参数 selected
    phase: LivePhase, // 字段/参数 phase
    host: Option<LiveHost>, // 字段/参数 host
    host_ready: bool, // 字段/参数 host_ready
    mpv: Option<Mpv>, // 字段/参数 mpv
    mpv_start: Option<Receiver<Result<Mpv, String>>>, // 字段/参数 mpv_start
    definition: Option<String>, // 字段/参数 definition
    qualities: Vec<StreamFormat>, // 字段/参数 qualities
    current_quality: Option<String>, // 字段/参数 current_quality
    pending_quality: Option<String>, // 字段/参数 pending_quality
    quality_started_at: Option<Instant>, // 字段/参数 quality_started_at
    volume: f64, // 字段/参数 volume
    muted: bool, // 字段/参数 muted
    paused: bool, // 字段/参数 paused
    native_fullscreen: bool, // 字段/参数 native_fullscreen
    official_fullscreen: bool, // 字段/参数 official_fullscreen
    started_at: Option<Instant>, // 字段/参数 started_at
    error: Option<String>, // 字段/参数 error
    route_note: Option<String>, // 字段/参数 route_note
    last_overlay: OverlayState, // 字段/参数 last_overlay
    transition_pending: bool, // 字段/参数 transition_pending
    embed_host: Option<LiveEmbedHost>, // 字段/参数 embed_host
    embed_viewport: LiveEmbedViewport, // 字段/参数 embed_viewport
    last_sent_embed: Option<LiveEmbedViewport>, // 字段/参数 last_sent_embed
} // 结束代码块

impl Default for LiveController { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::new() // 执行语句
    } // 结束代码块
} // 结束代码块

impl LiveController { // 实现方法或特征
    pub fn new() -> Self { // 定义公开函数 new
        let (catalog, catalog_error) = match ChannelCatalog::bundled() { // 解构绑定变量
            Ok(catalog) => (catalog, None), // 返回成功结果
            Err(error) => (ChannelCatalog::default(), Some(error.to_string())), // 返回错误结果
        }; // 结束代码块
        Self { // 构造或分支 Self
            catalog, // 传入或列举 catalog
            catalog_error, // 传入或列举 catalog_error
            selected: None, // 字段/参数 selected
            phase: LivePhase::Idle, // 字段/参数 phase
            host: None, // 字段/参数 host
            host_ready: false, // 字段/参数 host_ready
            mpv: None, // 字段/参数 mpv
            mpv_start: None, // 字段/参数 mpv_start
            definition: None, // 字段/参数 definition
            qualities: Vec::new(), // 字段/参数 qualities
            current_quality: None, // 字段/参数 current_quality
            pending_quality: None, // 字段/参数 pending_quality
            quality_started_at: None, // 字段/参数 quality_started_at
            volume: VOLUME_DEFAULT, // 字段/参数 volume
            muted: false, // 字段/参数 muted
            paused: false, // 字段/参数 paused
            native_fullscreen: false, // 字段/参数 native_fullscreen
            official_fullscreen: false, // 字段/参数 official_fullscreen
            started_at: None, // 字段/参数 started_at
            error: None, // 字段/参数 error
            route_note: None, // 字段/参数 route_note
            last_overlay: OverlayState::default(), // 字段/参数 last_overlay
            transition_pending: false, // 字段/参数 transition_pending
            embed_host: None, // 字段/参数 embed_host
            embed_viewport: LiveEmbedViewport::default(), // 字段/参数 embed_viewport
            last_sent_embed: None, // 字段/参数 last_sent_embed
        } // 结束代码块
    } // 结束代码块

    pub fn channels(&self) -> &[Channel] { // 定义公开函数 channels
        &self.catalog.channels // 执行语句
    } // 结束代码块

    pub fn channel(&self, pid: &str) -> Option<&Channel> { // 定义公开函数 channel
        self.catalog.find_pid(pid) // 执行语句
    } // 结束代码块

    pub fn snapshot(&self) -> LiveSnapshot { // 定义公开函数 snapshot
        LiveSnapshot { // 构造或分支 LiveSnapshot
            phase: self.phase, // 字段/参数 phase
            channel: self.selected.clone(), // 字段/参数 channel
            definition: self.definition.clone(), // 字段/参数 definition
            qualities: self.quality_options(), // 字段/参数 qualities
            current_quality: self.current_quality.clone(), // 字段/参数 current_quality
            busy: self.pending_quality.is_some(), // 字段/参数 busy
            volume: self.volume, // 字段/参数 volume
            muted: self.muted, // 字段/参数 muted
            paused: self.paused, // 字段/参数 paused
            fullscreen: match self.phase { // 字段/参数 fullscreen
                LivePhase::Playing => self.native_fullscreen, // 匹配分支处理
                LivePhase::Official => self.official_fullscreen, // 匹配分支处理
                _ => false, // 匹配分支处理
            }, // 结束代码块
            embedded: self.is_embedded(), // 字段/参数 embedded
            host_ready: self.host_ready, // 字段/参数 host_ready
            supported: super::supported(), // 字段/参数 supported
            elapsed: self.started_at.map(|started| started.elapsed()), // 字段/参数 elapsed
            error: self.error.clone(), // 字段/参数 error
            route_note: self.route_note.clone(), // 字段/参数 route_note
            catalog_error: self.catalog_error.clone(), // 字段/参数 catalog_error
        } // 结束代码块
    } // 结束代码块

    fn quality_options(&self) -> Vec<QualityOption> { // 定义函数 quality_options
        self.qualities // 执行语句
            .iter() // 调用方法 iter
            .filter_map(|format| { // 调用方法 filter_map
                Some(QualityOption { // 构造有值选项
                    definition: format.fn_name.clone()?, // 字段/参数 definition
                    label: format.label(), // 字段/参数 label
                }) // 结束代码块
            }) // 结束代码块
            .collect() // 收集为集合
    } // 结束代码块

    pub fn is_embedded(&self) -> bool {
        match self.phase {
            LivePhase::Playing => !self.native_fullscreen && self.embed_host.is_some(),
            LivePhase::Official => !self.official_fullscreen && self.embed_viewport.parent_hwnd != 0,
            _ => false,
        }
    }

    /// 每帧同步桌面端内嵌视频舞台的物理像素区域。
    pub fn sync_embed_viewport(&mut self, viewport: LiveEmbedViewport) {
        self.embed_viewport = viewport;
        if let Some(host) = self.embed_host.as_mut() {
            let show_embed = self.phase == LivePhase::Playing;
            let mut vp = viewport;
            if !show_embed {
                vp.visible = false;
            }
            host.sync(vp, self.native_fullscreen && show_embed);
        }
        if let Some(host) = self.host.as_mut() {
            if self.last_sent_embed != Some(viewport) {
                if host.send(HostCommand::EmbedBounds(viewport)).is_ok() {
                    self.last_sent_embed = Some(viewport);
                }
            }
        }
    }

    fn overlay_state(&self) -> OverlayState { // 定义函数 overlay_state
        let (mode, fullscreen) = match self.phase { // 解构绑定变量
            LivePhase::Playing => ("native", self.native_fullscreen), // 匹配分支处理
            LivePhase::StartingPlayer => ("native", self.native_fullscreen), // 匹配分支处理
            LivePhase::Official => ("official", self.official_fullscreen), // 匹配分支处理
            _ => ("", false), // 匹配分支处理
        }; // 结束代码块
        OverlayState { // 构造或分支 OverlayState
            channel: self.selected.as_ref().map(|channel| channel.pid.clone()), // 字段/参数 channel
            mode: (!mode.is_empty()).then(|| mode.to_string()), // 字段/参数 mode
            fullscreen, // 传入或列举 fullscreen
            busy: self.pending_quality.is_some() || self.phase == LivePhase::Authenticating, // 字段/参数 busy
            qualities: self.quality_options(), // 字段/参数 qualities
            current_quality: self.current_quality.clone(), // 字段/参数 current_quality
            player_pid: if matches!(self.phase, LivePhase::Playing | LivePhase::StartingPlayer) { // 字段/参数 player_pid
                self.mpv.as_ref().and_then(Mpv::process_id) // 执行语句
            } else { // 否则分支
                None // 空选项值
            }, // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn sync_overlay(&mut self) { // 定义函数 sync_overlay
        let state = self.overlay_state(); // 绑定变量 state
        if state == self.last_overlay { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if let Some(host) = self.host.as_mut() { // 模式匹配条件分支
            if host.send(HostCommand::Overlay(state.clone())).is_ok() { // 条件判断
                self.last_overlay = state; // 赋值 self.last_overlay
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 开始频道。会先结束上一路直播，确保同一时间只有一个鉴权宿主和一个
    /// 直播 mpv，避免两个声音源重叠。
    pub fn play(&mut self, pid: &str) { // 定义公开函数 play
        if !super::supported() { // 条件判断
            self.fail_with("电视直播目前仅支持 Windows（需要 WebView2）".to_string()); // 调用 fail_with
            return; // 返回结果
        } // 结束代码块
        let Some(channel) = self.catalog.find_pid(pid).cloned() else { // 绑定变量 Some
            self.fail_with("频道不存在或目录已损坏".to_string()); // 调用 fail_with
            return; // 返回结果
        }; // 结束代码块
        if channel.requires_membership() { // 条件判断
            self.fail_with("该频道需要会员，应用不绕过付费限制".to_string()); // 调用 fail_with
            return; // 返回结果
        } // 结束代码块

        self.end_session(false); // 调用 end_session
        self.selected = Some(channel.clone()); // 赋值 self.selected
        self.phase = LivePhase::Authenticating; // 赋值 self.phase
        self.host_ready = false; // 赋值 self.host_ready
        self.definition = None; // 赋值 self.definition
        self.qualities.clear(); // 执行语句
        self.current_quality = None; // 赋值 self.current_quality
        self.pending_quality = None; // 赋值 self.pending_quality
        self.quality_started_at = None; // 赋值 self.quality_started_at
        self.started_at = None; // 赋值 self.started_at
        self.paused = false; // 赋值 self.paused
        self.error = None; // 赋值 self.error
        self.route_note = Some("正在由官方页面完成鉴权，请稍候".to_string()); // 赋值 self.route_note
        self.last_overlay = OverlayState::default(); // 赋值 self.last_overlay
        self.last_sent_embed = None; // 赋值 self.last_sent_embed
        self.transition_pending = false; // 赋值 self.transition_pending

        match LiveHost::spawn(&channel.pid) { // 模式匹配分支
            Ok(mut host) => {
                let _ = host.send(HostCommand::EmbedBounds(self.embed_viewport));
                self.last_sent_embed = Some(self.embed_viewport);
                self.host = Some(host);
            }
            Err(error) => { // 返回错误结果
                self.fail_with(format!("无法启动直播宿主：{error}")); // 调用 fail_with
            } // 结束代码块
        } // 结束代码块
        self.sync_overlay(); // 调用 sync_overlay
    } // 结束代码块

    /// 在已启动的鉴权宿主内切台，避免反复初始化 WebView2。当前 mpv 会先
    /// 收掉；官方窗口继续显示并导航到新频道，等新的 `live_info` 到达后再
    /// 决定原生或官方播放。
    pub fn switch_channel(&mut self, pid: &str) { // 定义公开函数 switch_channel
        if !super::supported() { // 条件判断
            self.fail_with("电视直播目前仅支持 Windows（需要 WebView2）".to_string()); // 调用 fail_with
            return; // 返回结果
        } // 结束代码块
        let Some(channel) = self.catalog.find_pid(pid).cloned() else { // 绑定变量 Some
            self.fail_with("频道不存在或目录已损坏".to_string()); // 调用 fail_with
            return; // 返回结果
        }; // 结束代码块
        if channel.requires_membership() { // 条件判断
            self.fail_with("该频道需要会员，应用不绕过付费限制".to_string()); // 调用 fail_with
            return; // 返回结果
        } // 结束代码块
        if self // 条件判断
            .selected // 调用方法 selected
            .as_ref() // 调用方法 as_ref
            .is_some_and(|current| current.pid == channel.pid) // 调用方法 is_some_and
            && self.phase.active() // 执行语句
        { // 开始代码块
            return; // 返回结果
        } // 结束代码块
        if self.host.is_none() { // 条件判断
            self.play(&channel.pid); // 调用 play
            return; // 返回结果
        } // 结束代码块

        self.transition_pending = true; // 赋值 self.transition_pending
        self.mpv = None; // 赋值 self.mpv
        self.mpv_start = None; // 赋值 self.mpv_start
        self.selected = Some(channel.clone()); // 赋值 self.selected
        self.phase = LivePhase::Authenticating; // 赋值 self.phase
        self.host_ready = false; // 赋值 self.host_ready
        self.definition = None; // 赋值 self.definition
        self.qualities.clear(); // 执行语句
        self.current_quality = None; // 赋值 self.current_quality
        self.pending_quality = None; // 赋值 self.pending_quality
        self.quality_started_at = None; // 赋值 self.quality_started_at
        self.started_at = None; // 赋值 self.started_at
        self.paused = false; // 赋值 self.paused
        self.error = None; // 赋值 self.error
        self.route_note = Some(format!("正在切换到「{}」…", channel.name)); // 赋值 self.route_note

        let result = self // 绑定变量 result
            .host // 调用方法 host
            .as_mut() // 调用方法 as_mut
            .ok_or_else(|| "直播宿主已结束".to_string()) // 错误处理与转换
            .and_then(|host| host.send(HostCommand::LoadChannel(channel.pid.clone()))); // 映射转换值
        if let Err(error) = result { // 模式匹配条件分支
            self.fail_with(format!("切换频道失败：{error}")); // 调用 fail_with
            return; // 返回结果
        } // 结束代码块
        self.sync_overlay(); // 调用 sync_overlay
    } // 结束代码块

    /// 请求官方页面切换到指定清晰度。保持当前画面直到新流返回，避免切换
    /// 期间黑屏；新流仍按原生 / 官方两条路径重新分流。
    pub fn set_quality(&mut self, definition: &str) { // 定义公开函数 set_quality
        if !self.phase.active() || self.pending_quality.is_some() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if !self // 条件判断
            .qualities // 调用方法 qualities
            .iter() // 调用方法 iter
            .any(|format| format.fn_name.as_deref() == Some(definition)) // 调用方法 any
        { // 开始代码块
            self.error = Some("该清晰度不在当前频道的可选范围内".to_string()); // 赋值 self.error
            self.sync_overlay(); // 调用 sync_overlay
            return; // 返回结果
        } // 结束代码块
        if self.current_quality.as_deref() == Some(definition) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let result = self // 绑定变量 result
            .host // 调用方法 host
            .as_mut() // 调用方法 as_mut
            .ok_or_else(|| "直播宿主已结束".to_string()) // 错误处理与转换
            .and_then(|host| host.send(HostCommand::ApplyQuality(definition.to_string()))); // 映射转换值
        if let Err(error) = result { // 模式匹配条件分支
            self.error = Some(format!("切换清晰度失败：{error}")); // 赋值 self.error
            self.sync_overlay(); // 调用 sync_overlay
            return; // 返回结果
        } // 结束代码块
        self.pending_quality = Some(definition.to_string()); // 赋值 self.pending_quality
        self.quality_started_at = Some(Instant::now()); // 赋值 self.quality_started_at
        self.error = None; // 赋值 self.error
        self.route_note = Some("正在切换清晰度，当前画面会保持到新流就绪".to_string()); // 赋值 self.route_note
        self.sync_overlay(); // 调用 sync_overlay
    } // 结束代码块

    pub fn stop(&mut self) { // 定义公开函数 stop
        self.end_session(true); // 调用 end_session
        self.error = None; // 赋值 self.error
        self.route_note = None; // 赋值 self.route_note
        self.pending_quality = None; // 赋值 self.pending_quality
        self.quality_started_at = None; // 赋值 self.quality_started_at
    } // 结束代码块

    /// 每帧调用。宿主事件与 mpv 启动都在后台，本函数只做非阻塞收取。
    pub fn tick(&mut self) { // 定义公开函数 tick
        let mut events = Vec::new(); // 声明可变变量 events
        if let Some(host) = self.host.as_mut() { // 模式匹配条件分支
            while let Some(event) = host.try_recv() { // 模式匹配循环
                events.push(event); // 执行语句
                if events.len() >= 64 { // 条件判断
                    break; // 跳出循环
                } // 结束代码块
            } // 结束代码块
            if !host.is_alive() && events.is_empty() { // 条件判断
                events.push(HostEvent::Closed); // 执行语句
            } // 结束代码块
        } // 结束代码块
        for event in events { // 遍历循环
            self.handle_host_event(event); // 调用 handle_host_event
            if self.host.is_none() { // 条件判断
                break; // 跳出循环
            } // 结束代码块
        } // 结束代码块

        let mut start_result = None; // 声明可变变量 start_result
        if let Some(rx) = self.mpv_start.as_ref() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(result) => start_result = Some(result), // 返回成功结果
                Err(mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    start_result = Some(Err("直播播放器线程意外结束".to_string())) // 赋值 start_result
                } // 结束代码块
                Err(mpsc::TryRecvError::Empty) => {} // 返回错误结果
            } // 结束代码块
        } // 结束代码块
        if let Some(result) = start_result { // 模式匹配条件分支
            self.mpv_start = None; // 赋值 self.mpv_start
            match result { // 模式匹配分支
                Ok(mpv) => { // 返回成功结果
                    if self.phase == LivePhase::StartingPlayer && self.host.is_some() { // 条件判断
                        self.mpv = Some(mpv); // 赋值 self.mpv
                        self.phase = LivePhase::Playing; // 赋值 self.phase
                        self.started_at = Some(Instant::now()); // 赋值 self.started_at
                        if let Some(embed) = self.embed_host.as_mut() {
                            embed.sync(self.embed_viewport, self.native_fullscreen);
                        } else if self.native_fullscreen {
                            if let Some(mpv) = self.mpv.as_mut() {
                                let _ = mpv.set_fullscreen(true);
                            }
                        }
                        self.finish_transition(); // 调用 finish_transition
                    } // 结束代码块
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    self.fallback_official(format!("原生播放器不可用，已改用官方播放器：{error}")); // 调用 fallback_official
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        if let Some(embed_ev) = self.embed_host.as_ref().and_then(LiveEmbedHost::poll_event) {
            match embed_ev {
                EmbedEvent::ToggleFullscreen => {
                    let want = !self.native_fullscreen;
                    self.set_fullscreen(want);
                }
                EmbedEvent::ExitFullscreen => {
                    if self.native_fullscreen {
                        self.set_fullscreen(false);
                    }
                }
            }
        }

        if self.phase == LivePhase::Playing {
            if let Some(embed) = self.embed_host.as_mut() {
                embed.sync(self.embed_viewport, self.native_fullscreen);
            }
        }

        self.poll_mpv(); // 调用 poll_mpv
        if self // 条件判断
            .quality_started_at // 调用方法 quality_started_at
            .is_some_and(|started| started.elapsed() >= QUALITY_WAIT_TIMEOUT) // 调用方法 is_some_and
        { // 开始代码块
            self.pending_quality = None; // 赋值 self.pending_quality
            self.quality_started_at = None; // 赋值 self.quality_started_at
            self.error = Some("清晰度切换超时，已保留当前画面".to_string()); // 赋值 self.error
            self.route_note = Some("清晰度切换超时，已保留当前画面".to_string()); // 赋值 self.route_note
        } // 结束代码块
        self.sync_overlay(); // 调用 sync_overlay
    } // 结束代码块

    pub fn set_volume(&mut self, volume: f64) { // 定义公开函数 set_volume
        self.volume = volume.clamp(0.0, 100.0); // 赋值 self.volume
        if let Some(mpv) = self.mpv.as_mut() { // 模式匹配条件分支
            let _ = mpv.set_volume(self.volume); // 绑定变量 _
        } // 结束代码块
        if let Some(host) = self.host.as_mut() { // 模式匹配条件分支
            let _ = host.send(HostCommand::Volume(self.volume)); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    pub fn toggle_mute(&mut self) { // 定义公开函数 toggle_mute
        self.muted = !self.muted; // 赋值 self.muted
        if let Some(mpv) = self.mpv.as_mut() { // 模式匹配条件分支
            let _ = mpv.set_muted(self.muted); // 绑定变量 _
        } // 结束代码块
        if let Some(host) = self.host.as_mut() { // 模式匹配条件分支
            let _ = host.send(HostCommand::Mute(self.muted)); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    pub fn toggle_pause(&mut self) {
        self.set_paused(!self.paused);
    }

    pub fn set_paused(&mut self, paused: bool) {
        match self.phase {
            LivePhase::Playing => {
                if let Some(mpv) = self.mpv.as_mut() {
                    if mpv.set_paused(paused).is_ok() {
                        self.paused = paused;
                    }
                }
            }
            LivePhase::Official => {
                if let Some(host) = self.host.as_mut() {
                    if host.send(HostCommand::Pause(paused)).is_ok() {
                        self.paused = paused;
                    }
                }
            }
            _ => {
                self.paused = false;
            }
        }
    }

    pub fn set_fullscreen(&mut self, fullscreen: bool) { // 定义公开函数 set_fullscreen
        match self.phase { // 模式匹配分支
            LivePhase::Playing => { // 匹配分支处理
                self.native_fullscreen = fullscreen; // 赋值 self.native_fullscreen
                if let Some(embed) = self.embed_host.as_mut() {
                    embed.sync(self.embed_viewport, fullscreen);
                } else if let Some(mpv) = self.mpv.as_mut() {
                    let _ = mpv.set_fullscreen(fullscreen);
                }
            } // 结束代码块
            LivePhase::StartingPlayer => { // 匹配分支处理
                self.native_fullscreen = fullscreen; // 赋值 self.native_fullscreen
            } // 结束代码块
            LivePhase::Official => { // 匹配分支处理
                if let Some(host) = self.host.as_mut() { // 模式匹配条件分支
                    let command = if fullscreen { // 绑定变量 command
                        HostCommand::Fullscreen // 执行语句
                    } else { // 否则分支
                        HostCommand::Windowed // 执行语句
                    }; // 结束代码块
                    if host.send(command).is_ok() { // 条件判断
                        self.official_fullscreen = fullscreen; // 赋值 self.official_fullscreen
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            _ => {} // 匹配分支处理
        } // 结束代码块
        self.sync_overlay(); // 调用 sync_overlay
    } // 结束代码块

    fn handle_host_event(&mut self, event: HostEvent) { // 定义函数 handle_host_event
        match event { // 模式匹配分支
            HostEvent::Ready => { // 匹配分支处理
                self.host_ready = true; // 赋值 self.host_ready
                if self.phase == LivePhase::Authenticating { // 条件判断
                    self.route_note = Some("官方页面已就绪，正在等待直播流".to_string()); // 赋值 self.route_note
                } // 结束代码块
            } // 结束代码块
            HostEvent::Bridge(BridgeEvent::LiveInfo(info)) => { // 匹配分支处理
                // 官方页面可能重复上报同一路流。只在首次鉴权或用户主动
                // 切清晰度时接受，避免已经在 mpv / 官方播放器里的会话被重启。
                if let (Some(channel), Some(live_pid)) = // 模式匹配条件分支
                    (self.selected.as_ref(), info.live_pid.as_deref()) // 执行语句
                { // 开始代码块
                    if !live_pid.is_empty() && channel.pid != live_pid { // 条件判断
                        return; // 返回结果
                    } // 结束代码块
                } // 结束代码块
                let awaiting_quality = self.pending_quality.is_some(); // 绑定变量 awaiting_quality
                if self.phase == LivePhase::Authenticating || awaiting_quality { // 条件判断
                    if let (Some(wanted), Some(actual)) = // 模式匹配条件分支
                        (self.pending_quality.as_deref(), info.definition.as_deref()) // 执行语句
                    { // 开始代码块
                        if wanted != actual { // 条件判断
                            return; // 返回结果
                        } // 结束代码块
                    } // 结束代码块
                    if awaiting_quality { // 条件判断
                        self.pending_quality = None; // 赋值 self.pending_quality
                        self.quality_started_at = None; // 赋值 self.quality_started_at
                    } // 结束代码块
                    self.handle_live_info(info); // 调用 handle_live_info
                } // 结束代码块
            } // 结束代码块
            HostEvent::Bridge(BridgeEvent::Playback(status)) => { // 匹配分支处理
                if status.kind == "playback_error" && self.phase != LivePhase::Failed { // 条件判断
                    if let Some(message) = status.message { // 模式匹配条件分支
                        self.error = Some(format!("官方播放器提示：{message}")); // 赋值 self.error
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            HostEvent::Bridge(BridgeEvent::Error { code, message }) => { // 匹配分支处理
                if code.as_deref() == Some("geo_blocked") && self.phase == LivePhase::Authenticating {
                    self.fail_with(message);
                } else if self.phase != LivePhase::Failed {
                    self.error = Some(format!("官方页面：{message}")); // 赋值 self.error
                }
            } // 结束代码块
            HostEvent::Bridge(BridgeEvent::Ready { .. }) // 执行语句
            | HostEvent::Bridge(BridgeEvent::Ignored { .. }) => {} // 匹配分支处理
            HostEvent::Official { fullscreen } => { // 匹配分支处理
                self.official_fullscreen = fullscreen; // 赋值 self.official_fullscreen
                if self.phase != LivePhase::Failed { // 条件判断
                    self.phase = LivePhase::Official; // 赋值 self.phase
                } // 结束代码块
            } // 结束代码块
            HostEvent::SelectChannel(pid) => { // 匹配分支处理
                self.switch_channel(&pid); // 调用 switch_channel
            } // 结束代码块
            HostEvent::Quality(definition) => { // 匹配分支处理
                self.set_quality(&definition); // 调用 set_quality
            } // 结束代码块
            HostEvent::QualityFailed(message) => { // 匹配分支处理
                if self.pending_quality.take().is_some() { // 条件判断
                    self.error = Some(message); // 赋值 self.error
                    self.route_note = Some("清晰度切换失败，已保留当前画面".to_string()); // 赋值 self.route_note
                } // 结束代码块
                self.quality_started_at = None; // 赋值 self.quality_started_at
            } // 结束代码块
            HostEvent::Fullscreen(want) => { // 匹配分支处理
                self.set_fullscreen(want); // 调用 set_fullscreen
            } // 结束代码块
            HostEvent::ExitRequested => { // 匹配分支处理
                self.end_session(false); // 调用 end_session
                self.phase = LivePhase::Stopped; // 赋值 self.phase
                self.route_note = Some("直播已退出".to_string()); // 赋值 self.route_note
                self.pending_quality = None; // 赋值 self.pending_quality
                self.quality_started_at = None; // 赋值 self.quality_started_at
            } // 结束代码块
            HostEvent::Error(message) => { // 匹配分支处理
                self.fail_with(message); // 调用 fail_with
            } // 结束代码块
            HostEvent::Closed => { // 匹配分支处理
                let was_failed = self.phase == LivePhase::Failed; // 绑定变量 was_failed
                self.end_session(false); // 调用 end_session
                if was_failed { // 条件判断
                    self.phase = LivePhase::Failed; // 赋值 self.phase
                } else { // 否则分支
                    self.phase = LivePhase::Stopped; // 赋值 self.phase
                    self.route_note = Some("播放器窗口已关闭".to_string()); // 赋值 self.route_note
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        self.sync_overlay(); // 调用 sync_overlay
    } // 结束代码块

    fn handle_live_info(&mut self, info: LiveInfo) { // 定义函数 handle_live_info
        let Some(channel) = self.selected.as_ref() else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let decision = route_decision(&info, &channel.pid); // 绑定变量 decision
        if decision == RouteDecision::Ignore { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if !info.formats.is_empty() { // 条件判断
            self.qualities = formats_high_to_low(&info.formats); // 赋值 self.qualities
        } // 结束代码块
        if let Some(definition) = info.definition.clone() { // 模式匹配条件分支
            self.current_quality = Some(definition); // 赋值 self.current_quality
        } // 结束代码块
        match decision { // 模式匹配分支
            RouteDecision::Ignore => {} // 匹配分支处理
            RouteDecision::Insecure => { // 匹配分支处理
                self.fallback_official("官方接口返回的地址不是 HTTPS，已拒绝交给 mpv".to_string()); // 调用 fallback_official
            } // 结束代码块
            RouteDecision::Official => { // 匹配分支处理
                self.definition = definition_label(&info); // 赋值 self.definition
                let note = if info.play_url.is_flv() {
                    "该频道由官方播放器播放"
                } else {
                    "该频道由官方加密播放器播放"
                };
                self.fallback_official(note.to_string()); // 调用 fallback_official
            } // 结束代码块
            RouteDecision::Native => { // 匹配分支处理
                self.start_native(info, channel.name.clone(), channel.source.referer()); // 调用 start_native
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn start_native(&mut self, info: LiveInfo, title: String, referer: &'static str) { // 定义函数 start_native
        let Some(host) = self.host.as_mut() else { // 绑定变量 Some
            self.fail_with("直播宿主已结束，无法继续播放".to_string()); // 调用 fail_with
            return; // 返回结果
        }; // 结束代码块
        let _ = host.send(HostCommand::Native); // 绑定变量 _
        self.mpv_start = None; // 赋值 self.mpv_start
        self.mpv = None; // 赋值 self.mpv
        self.definition = definition_label(&info); // 赋值 self.definition
        self.phase = LivePhase::StartingPlayer; // 赋值 self.phase
        self.paused = false; // 赋值 self.paused
        self.started_at = Some(Instant::now()); // 赋值 self.started_at
        self.error = None; // 赋值 self.error

        // 优先尝试创建内嵌 WS_CHILD 宿主窗口，让 mpv 渲染在主窗口舞台内。
        let mut embed_wid = None;
        if self.embed_viewport.parent_hwnd != 0 {
            if self.embed_host.is_none() {
                if let Ok(embed) = LiveEmbedHost::ensure(self.embed_viewport.parent_hwnd) {
                    self.embed_host = Some(embed);
                }
            }
            if let Some(embed) = self.embed_host.as_mut() {
                // 启动 mpv 前保持子窗口隐藏但使用真实舞台尺寸，避免首帧以 1x1 初始化。
                let mut vp = self.embed_viewport;
                vp.visible = false;
                embed.sync(vp, false);
                embed_wid = Some(embed.hwnd());
            }
        }
        self.route_note = Some(if embed_wid.is_some() {
            "清晰流已内嵌到桌面播放器（点击全屏可切换整屏）".to_string()
        } else {
            "清晰流交给独立 mpv 窗口播放".to_string()
        });

        let url = info.play_url.as_str().to_string(); // 绑定变量 url
        let volume = self.volume; // 绑定变量 volume
        let muted = self.muted; // 绑定变量 muted
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        self.mpv_start = Some(rx); // 赋值 self.mpv_start
        std::thread::spawn(move || { // 字段/参数 std
            let started = Instant::now(); // 绑定变量 started
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { // 绑定变量 result
                let mut mpv =
                    Mpv::start_live_embedded_with_referer(&url, &title, volume, muted, embed_wid, referer)?; // 声明可变变量 mpv
                // 给 mpv 一小段时间报告“立即退出”。HLS 正常加载时进程会
                // 持续存活，不需要等视频真正出帧。
                while started.elapsed() < Duration::from_millis(180) { // 条件循环
                    std::thread::sleep(Duration::from_millis(30)); // 字段/参数 std
                } // 结束代码块
                mpv.poll(); // 执行语句
                if !mpv.is_running() { // 条件判断
                    return Err("mpv 启动后立即退出（可能被上游拒绝）".to_string()); // 返回结果
                } // 结束代码块
                if mpv.state.ended { // 条件判断
                    return Err("mpv 未能打开直播流".to_string()); // 返回结果
                } // 结束代码块
                Ok(mpv) // 返回成功结果
            })) // 执行语句
            .unwrap_or_else(|_| Err("直播播放器初始化异常".to_string())); // 调用方法 unwrap_or_else
            let _ = tx.send(result); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块

    fn fallback_official(&mut self, note: String) { // 定义函数 fallback_official
        self.mpv_start = None; // 赋值 self.mpv_start
        self.mpv = None; // 赋值 self.mpv
        if let Some(embed) = self.embed_host.as_mut() {
            embed.hide();
        }
        let Some(host) = self.host.as_mut() else { // 绑定变量 Some
            self.fail_with("直播宿主已结束，无法打开官方播放器".to_string()); // 调用 fail_with
            return; // 返回结果
        }; // 结束代码块
        let _ = host.send(HostCommand::EmbedBounds(self.embed_viewport));
        self.last_sent_embed = Some(self.embed_viewport);
        let fullscreen = self.official_fullscreen; // 绑定变量 fullscreen
        if let Err(error) = host.send(HostCommand::Official { fullscreen }) { // 模式匹配条件分支
            self.fail_with(error); // 调用 fail_with
            return; // 返回结果
        } // 结束代码块
        self.phase = LivePhase::Official; // 赋值 self.phase
        self.paused = false; // 赋值 self.paused
        self.started_at.get_or_insert_with(Instant::now); // 执行语句
        self.error = None; // 赋值 self.error
        self.route_note = Some(note); // 赋值 self.route_note
        let _ = host.send(HostCommand::Volume(self.volume)); // 绑定变量 _
        let _ = host.send(HostCommand::Mute(self.muted)); // 绑定变量 _
        self.finish_transition(); // 调用 finish_transition
    } // 结束代码块

    fn finish_transition(&mut self) { // 定义函数 finish_transition
        if !self.transition_pending { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if let Some(host) = self.host.as_mut() { // 模式匹配条件分支
            let _ = host.send(HostCommand::TransitionDone); // 绑定变量 _
        } // 结束代码块
        self.transition_pending = false; // 赋值 self.transition_pending
    } // 结束代码块

    fn poll_mpv(&mut self) { // 定义函数 poll_mpv
        let Some(mpv) = self.mpv.as_mut() else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        mpv.poll(); // 执行语句
        let running = mpv.is_running(); // 绑定变量 running
        let ended = mpv.state.ended; // 绑定变量 ended
        if running { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.mpv = None; // 赋值 self.mpv
        if self.phase != LivePhase::Playing { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if ended { // 条件判断
            self.fallback_official("原生直播流已结束，已改用官方播放器".to_string()); // 调用 fallback_official
        } else { // 否则分支
            self.end_session(false); // 调用 end_session
            self.phase = LivePhase::Stopped; // 赋值 self.phase
            self.route_note = Some("播放器窗口已关闭，本次直播已结束".to_string()); // 赋值 self.route_note
        } // 结束代码块
    } // 结束代码块

    fn fail_with(&mut self, message: String) { // 定义函数 fail_with
        self.end_session(false); // 调用 end_session
        self.phase = LivePhase::Failed; // 赋值 self.phase
        self.error = Some(message); // 赋值 self.error
        self.route_note = None; // 赋值 self.route_note
    } // 结束代码块

    /// `mark_stopped`：用户主动停止时保留频道并显示“已停止”；内部切台时
    /// 回到 Idle，随后由 `play` 设置新状态。
    fn end_session(&mut self, mark_stopped: bool) { // 定义函数 end_session
        self.mpv_start = None; // 赋值 self.mpv_start
        self.mpv = None; // 赋值 self.mpv
        self.pending_quality = None; // 赋值 self.pending_quality
        self.quality_started_at = None; // 赋值 self.quality_started_at
        self.transition_pending = false; // 赋值 self.transition_pending
        if let Some(mut host) = self.host.take() { // 模式匹配条件分支
            host.stop(); // 执行语句
        } // 结束代码块
        if let Some(mut embed) = self.embed_host.take() {
            embed.hide();
        }
        self.last_sent_embed = None;
        self.host_ready = false; // 赋值 self.host_ready
        self.native_fullscreen = false; // 赋值 self.native_fullscreen
        self.official_fullscreen = false; // 赋值 self.official_fullscreen
        self.paused = false; // 赋值 self.paused
        self.started_at = None; // 赋值 self.started_at
        if mark_stopped { // 条件判断
            self.phase = LivePhase::Stopped; // 赋值 self.phase
        } else if self.phase != LivePhase::Failed { // 否则若满足条件
            self.phase = LivePhase::Idle; // 赋值 self.phase
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl Drop for LiveController { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.mpv_start = None; // 赋值 self.mpv_start
        self.mpv = None; // 赋值 self.mpv
        if let Some(mut host) = self.host.take() { // 模式匹配条件分支
            host.stop(); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
enum RouteDecision { // 定义枚举 RouteDecision
    Ignore, // 构造或分支 Ignore
    Insecure, // 构造或分支 Insecure
    Official, // 构造或分支 Official
    Native, // 构造或分支 Native
} // 结束代码块

fn route_decision(info: &LiveInfo, selected_pid: &str) -> RouteDecision { // 定义函数 route_decision
    if info // 条件判断
        .live_pid // 调用方法 live_pid
        .as_deref() // 调用方法 as_deref
        .is_some_and(|pid| pid != selected_pid) // 调用方法 is_some_and
    { // 开始代码块
        return RouteDecision::Ignore; // 返回结果
    } // 结束代码块
    if !info.play_url.is_https() { // 条件判断
        return RouteDecision::Insecure; // 返回结果
    } // 结束代码块
    if info.encrypted() || info.play_url.is_flv() { // 条件判断
        RouteDecision::Official // 执行语句
    } else { // 否则分支
        RouteDecision::Native // 执行语句
    } // 结束代码块
} // 结束代码块

fn definition_label(info: &LiveInfo) -> Option<String> { // 定义函数 definition_label
    let definition = info.definition.as_deref()?; // 绑定变量 definition
    info.formats // 执行语句
        .iter() // 调用方法 iter
        .find(|format| format.fn_name.as_deref() == Some(definition)) // 调用方法 find
        .map(|format| format.label()) // 映射转换值
        .or_else(|| Some(definition.to_string())) // 调用方法 or_else
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use crate::bridge::{PlayUrl, StreamFormat}; // 引入模块 crate::bridge::

    fn info(url: &str, encrypt: Option<i64>, live_pid: Option<&str>) -> LiveInfo { // 定义函数 info
        LiveInfo { // 构造或分支 LiveInfo
            play_url: PlayUrl::parse(url).unwrap(), // 字段/参数 play_url
            definition: Some("fhd".into()), // 字段/参数 definition
            formats: vec![StreamFormat { // 字段/参数 formats
                id: Some(1), // 字段/参数 id
                encrypt, // 传入或列举 encrypt
                fn_name: Some("fhd".into()), // 字段/参数 fn_name
                fnname: Some("蓝光 1080P".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("1080P".into()), // 字段/参数 defnrate
            }], // 执行语句
            live_pid: live_pid.map(str::to_string), // 字段/参数 live_pid
            encrypt, // 传入或列举 encrypt
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn routes_clear_https_stream_to_native_player() { // 定义函数 routes_clear_https_stream_to_native_player
        let info = info( // 绑定变量 info
            "https://live.example.cctv.cn/a/channel.m3u8?token=secret", // 执行语句
            Some(0), // 构造有值选项
            Some("600152137"), // 构造有值选项
        ); // 执行语句
        assert_eq!(route_decision(&info, "600152137"), RouteDecision::Native); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn routes_encrypted_stream_to_official_player() { // 定义函数 routes_encrypted_stream_to_official_player
        let info = info( // 绑定变量 info
            "https://live.example.cctv.cn/a/channel.m3u8?token=secret", // 执行语句
            Some(2), // 构造有值选项
            Some("600001859"), // 构造有值选项
        ); // 执行语句
        assert_eq!(route_decision(&info, "600001859"), RouteDecision::Official); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn routes_flv_stream_to_official_player() {
        let info = info(
            "https://tlive.fengshows.com/live/0701pin48.flv?txSecret=abc",
            Some(0),
            Some("fengshows-7c96b084-60e1-40a9-89c5-682b994fb680"),
        );
        assert_eq!(
            route_decision(&info, "fengshows-7c96b084-60e1-40a9-89c5-682b994fb680"),
            RouteDecision::Official
        );
    }

    #[test] // 单元测试用例标记
    fn rejects_http_even_if_bridge_parser_accepts_it() { // 定义函数 rejects_http_even_if_bridge_parser_accepts_it
        let info = info("http://live.example.cctv.cn/a/channel.m3u8", Some(0), None); // 绑定变量 info
        assert_eq!(route_decision(&info, "600001859"), RouteDecision::Insecure); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn ignores_stale_channel_callback() { // 定义函数 ignores_stale_channel_callback
        let info = info( // 绑定变量 info
            "https://live.example.cctv.cn/a/channel.m3u8", // 执行语句
            Some(0), // 构造有值选项
            Some("other"), // 构造有值选项
        ); // 执行语句
        assert_eq!(route_decision(&info, "600001859"), RouteDecision::Ignore); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn definition_uses_human_readable_label() { // 定义函数 definition_uses_human_readable_label
        let info = info("https://live.example.cctv.cn/a/channel.m3u8", Some(0), None); // 绑定变量 info
        assert_eq!(definition_label(&info).as_deref(), Some("蓝光 1080P")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn controller_snapshot_has_bundled_catalog() { // 定义函数 controller_snapshot_has_bundled_catalog
        let controller = LiveController::new(); // 绑定变量 controller
        assert_eq!(controller.channels().len(), 85); // 断言校验结果
        assert_eq!( // 断言校验结果
            controller // 执行语句
                .channels() // 调用方法 channels
                .iter() // 调用方法 iter
                .filter(|channel| !channel.requires_membership()) // 按条件过滤
                .count(), // 调用方法 count
            72 // 执行语句
        ); // 执行语句
        assert_eq!(controller.snapshot().volume, VOLUME_DEFAULT); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn overlay_state_identifies_the_channel_by_pid() { // 定义函数 overlay_state_identifies_the_channel_by_pid
        let mut controller = LiveController::new(); // 声明可变变量 controller
        let channel = controller // 绑定变量 channel
            .channels() // 调用方法 channels
            .iter() // 调用方法 iter
            .find(|channel| !channel.requires_membership()) // 调用方法 find
            .cloned() // 调用方法 cloned
            .unwrap(); // 提取结果值
        controller.selected = Some(channel.clone()); // 赋值 controller.selected
        assert_eq!( // 断言校验结果
            controller.overlay_state().channel.as_deref(), // 执行语句
            Some(channel.pid.as_str()) // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test]
    fn toggle_pause_is_noop_when_idle_and_resets_on_stop() {
        let mut controller = LiveController::new();
        assert!(!controller.snapshot().paused);
        controller.toggle_pause();
        assert!(!controller.snapshot().paused);
        controller.paused = true;
        controller.stop();
        assert!(!controller.snapshot().paused);
    }

    #[test]
    fn geo_blocked_error_is_not_overwritten_by_trailing_events() {
        use crate::bridge::PlaybackStatus;
        let mut controller = LiveController::new();
        controller.phase = LivePhase::Authenticating;
        let msg = "该频道受官方地区限制，当前地区暂不可播（HTTP 403）".to_string();
        controller.handle_host_event(HostEvent::Bridge(BridgeEvent::Error {
            code: Some("geo_blocked".to_string()),
            message: msg.clone(),
        }));
        assert_eq!(controller.phase, LivePhase::Failed);
        assert_eq!(controller.error.as_deref(), Some(msg.as_str()));

        controller.handle_host_event(HostEvent::Bridge(BridgeEvent::Playback(PlaybackStatus {
            kind: "playback_error".to_string(),
            width: 0,
            height: 0,
            current_time: None,
            backup: false,
            message: Some("video error 0".to_string()),
        })));
        assert_eq!(controller.error.as_deref(), Some(msg.as_str()));

        controller.handle_host_event(HostEvent::Bridge(BridgeEvent::Error {
            code: None,
            message: "trailing script error".to_string(),
        }));
        assert_eq!(controller.error.as_deref(), Some(msg.as_str()));
    }
} // 结束代码块
