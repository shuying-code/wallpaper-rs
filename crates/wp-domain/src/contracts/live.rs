//! 电视直播纯状态快照契约。

use crate::domain::live::model::{Channel, QualityOption};
use std::time::Duration;

/// 官方播放器。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LivePhase {
    #[default]
    Idle,
    Authenticating,
    StartingPlayer,
    Playing,
    Official,
    Stopped,
    Failed,
}

impl LivePhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "待播放",
            Self::Authenticating => "正在连接官方页面",
            Self::StartingPlayer => "正在启动播放器",
            Self::Playing => "原生播放中",
            Self::Official => "官方播放器中",
            Self::Stopped => "已停止",
            Self::Failed => "播放失败",
        }
    }

    pub fn active(self) -> bool {
        matches!(
            self,
            Self::Authenticating | Self::StartingPlayer | Self::Playing | Self::Official
        )
    }
}

/// UI 只读快照，避免页面持有宿主或 mpv 的可变引用。
#[derive(Clone, Debug, Default)]
pub struct LiveSnapshot {
    pub phase: LivePhase,
    pub channel: Option<Channel>,
    pub definition: Option<String>,
    pub qualities: Vec<QualityOption>,
    pub current_quality: Option<String>,
    pub busy: bool,
    pub volume: f64,
    pub muted: bool,
    pub fullscreen: bool,
    pub host_ready: bool,
    pub supported: bool,
    pub elapsed: Option<Duration>,
    pub error: Option<String>,
    pub route_note: Option<String>,
    pub catalog_error: Option<String>,
}

impl LiveSnapshot {
    pub fn active(&self) -> bool {
        self.phase.active()
    }

    pub fn can_change_window(&self) -> bool {
        matches!(self.phase, LivePhase::Playing | LivePhase::Official)
    }
}
