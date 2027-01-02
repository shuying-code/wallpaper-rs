//! 电视直播纯状态快照契约。

use crate::domain::live::model::{Channel, QualityOption}; // 引入模块 crate::domain::live::model::
use std::time::Duration; // 引入模块 std::time::Duration

/// 官方播放器。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] // 派生常用特征实现
pub enum LivePhase { // 定义枚举 LivePhase
    #[default] // 标记默认枚举分支
    Idle, // 构造或分支 Idle
    Authenticating, // 构造或分支 Authenticating
    StartingPlayer, // 构造或分支 StartingPlayer
    Playing, // 构造或分支 Playing
    Official, // 构造或分支 Official
    Stopped, // 构造或分支 Stopped
    Failed, // 构造或分支 Failed
} // 结束代码块

impl LivePhase { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            Self::Idle => "待播放", // 匹配分支处理
            Self::Authenticating => "正在连接官方页面", // 匹配分支处理
            Self::StartingPlayer => "正在启动播放器", // 匹配分支处理
            Self::Playing => "原生播放中", // 匹配分支处理
            Self::Official => "官方播放器中", // 匹配分支处理
            Self::Stopped => "已停止", // 匹配分支处理
            Self::Failed => "播放失败", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn active(self) -> bool { // 定义公开函数 active
        matches!( // 执行语句
            self, // 传入或列举 self
            Self::Authenticating | Self::StartingPlayer | Self::Playing | Self::Official // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 内嵌播放器在主窗口客户区内的物理像素矩形。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LiveEmbedViewport {
    pub parent_hwnd: isize,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub visible: bool,
}

/// UI 只读快照，避免页面持有宿主或 mpv 的可变引用。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct LiveSnapshot { // 定义结构体 LiveSnapshot
    pub phase: LivePhase, // 字段/参数 phase
    pub channel: Option<Channel>, // 字段/参数 channel
    pub definition: Option<String>, // 字段/参数 definition
    pub qualities: Vec<QualityOption>, // 字段/参数 qualities
    pub current_quality: Option<String>, // 字段/参数 current_quality
    pub busy: bool, // 字段/参数 busy
    pub volume: f64, // 字段/参数 volume
    pub muted: bool, // 字段/参数 muted
    pub paused: bool, // 是否处于暂停状态
    pub fullscreen: bool, // 字段/参数 fullscreen
    pub embedded: bool, // 字段/参数 embedded
    pub host_ready: bool, // 字段/参数 host_ready
    pub supported: bool, // 字段/参数 supported
    pub elapsed: Option<Duration>, // 字段/参数 elapsed
    pub error: Option<String>, // 字段/参数 error
    pub route_note: Option<String>, // 字段/参数 route_note
    pub catalog_error: Option<String>, // 字段/参数 catalog_error
} // 结束代码块

impl LiveSnapshot { // 实现方法或特征
    pub fn active(&self) -> bool { // 定义公开函数 active
        self.phase.active() // 执行语句
    } // 结束代码块

    pub fn can_change_window(&self) -> bool { // 定义公开函数 can_change_window
        matches!(self.phase, LivePhase::Playing | LivePhase::Official) // 执行语句
    } // 结束代码块
} // 结束代码块
