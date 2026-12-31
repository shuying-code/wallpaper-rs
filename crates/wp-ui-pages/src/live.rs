//! 视频分区 › 电视直播：频道筛选与直播会话控制。
//!
//! 页面只画 UI 和产出 [`LiveAction`]；WebView2 / mpv / 子进程都在
//! `wp_engine_live::LiveController` 中。频道目录来自官方公开页面适配，仅展示
//! 无需会员的频道，不提供内容源、不绕过付费或 DRM。

use wp_domain::domain::live::model::{Channel, ChannelKind}; // 引入模块 wp_domain::domain::live::model::
use wp_domain::contracts::live::{LivePhase, LiveSnapshot}; // 引入模块 wp_domain::contracts::live::
use wp_ui_kit::kit as ui_kit; // 引入模块 wp_ui_kit::kit as ui_kit
use wp_ui_kit::theme; // 引入模块 wp_ui_kit::theme
use eframe::egui; // 引入模块 eframe::egui
use egui::{Color32, RichText, Rounding, Stroke, Vec2}; // 引入模块 egui::
use std::time::Duration; // 引入模块 std::time::Duration

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] // 派生常用特征实现
pub enum LiveFilter { // 定义枚举 LiveFilter
    #[default] // 标记默认枚举分支
    All, // 构造或分支 All
    Cctv, // 构造或分支 Cctv
    Satellite, // 构造或分支 Satellite
} // 结束代码块

impl LiveFilter { // 实现方法或特征
    const LABELS: [&'static str; 3] = ["全部", "央视", "卫视"]; // 定义常量 LABELS

    fn index(self) -> usize { // 定义函数 index
        match self { // 模式匹配分支
            Self::All => 0, // 匹配分支处理
            Self::Cctv => 1, // 匹配分支处理
            Self::Satellite => 2, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn from_index(index: usize) -> Self { // 定义函数 from_index
        match index { // 模式匹配分支
            1 => Self::Cctv, // 匹配分支处理
            2 => Self::Satellite, // 匹配分支处理
            _ => Self::All, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Clone, Debug)] // 派生常用特征实现
pub struct LiveUiState { // 定义结构体 LiveUiState
    pub filter: LiveFilter, // 字段/参数 filter
    pub query: String, // 字段/参数 query
    pub selected_pid: Option<String>, // 字段/参数 selected_pid
} // 结束代码块

impl Default for LiveUiState { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            filter: LiveFilter::All, // 字段/参数 filter
            query: String::new(), // 字段/参数 query
            selected_pid: None, // 字段/参数 selected_pid
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum LiveAction { // 定义枚举 LiveAction
    Play(String), // 调用 Play
    Switch(String), // 调用 Switch
    Quality(String), // 调用 Quality
    Stop, // 构造或分支 Stop
    Fullscreen, // 构造或分支 Fullscreen
    Windowed, // 构造或分支 Windowed
    Volume(u32), // 调用 Volume
    ToggleMute, // 构造或分支 ToggleMute
} // 结束代码块

pub fn ui( // 定义公开函数 ui
    ui: &mut egui::Ui, // 字段/参数 ui
    snapshot: &LiveSnapshot, // 字段/参数 snapshot
    channels: &[Channel], // 字段/参数 channels
    state: &mut LiveUiState, // 字段/参数 state
    actions: &mut Vec<LiveAction>, // 字段/参数 actions
    compact: bool, // 字段/参数 compact
) { // 执行语句
    ui_kit::page_title( // 字段/参数 ui_kit
        ui, // 传入或列举 ui
        "电视直播", // 执行语句
        "央视 / 卫视 · 官方页面鉴权 · mpv 或官方播放器", // 执行语句
    ); // 执行语句
    ui.add_space(12.0); // 执行语句

    if !snapshot.supported { // 条件判断
        ui_kit::notice_card( // 字段/参数 ui_kit
            ui, // 传入或列举 ui
            theme::amber(), // 字段/参数 theme
            "电视直播仅支持 Windows", // 执行语句
            "鉴权宿主依赖系统 WebView2 Runtime；其它平台仍可使用本地视频播放器。", // 执行语句
            None, // 空选项值
        ); // 执行语句
        ui.add_space(10.0); // 执行语句
    } // 结束代码块
    if let Some(error) = snapshot.catalog_error.as_deref() { // 模式匹配条件分支
        ui_kit::notice_card(ui, theme::danger(), "内置频道目录不可用", error, None); // 字段/参数 ui_kit
        return; // 返回结果
    } // 结束代码块

    status_card(ui, snapshot, channels, state, actions, compact); // 调用 status_card
    ui.add_space(12.0); // 执行语句
    channel_card(ui, snapshot, channels, state, actions, compact); // 调用 channel_card
    ui.add_space(12.0); // 执行语句
    compliance_card(ui); // 调用 compliance_card
} // 结束代码块

fn status_card( // 定义函数 status_card
    ui: &mut egui::Ui, // 字段/参数 ui
    snapshot: &LiveSnapshot, // 字段/参数 snapshot
    channels: &[Channel], // 字段/参数 channels
    state: &LiveUiState, // 字段/参数 state
    actions: &mut Vec<LiveAction>, // 字段/参数 actions
    compact: bool, // 字段/参数 compact
) { // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        let selected = state // 绑定变量 selected
            .selected_pid // 调用方法 selected_pid
            .as_deref() // 调用方法 as_deref
            .and_then(|pid| channels.iter().find(|channel| channel.pid == pid)); // 映射转换值
        let selected_name = selected // 绑定变量 selected_name
            .map(|channel| channel.name.as_str()) // 映射转换值
            .unwrap_or("未选择频道"); // 调用方法 unwrap_or
        let current_pid = snapshot // 绑定变量 current_pid
            .channel // 调用方法 channel
            .as_ref() // 调用方法 as_ref
            .map(|channel| channel.pid.as_str()) // 映射转换值
            .or(state.selected_pid.as_deref()); // 调用方法 or
        let previous = current_pid.and_then(|pid| adjacent_channel(channels, pid, -1)); // 绑定变量 previous
        let next = current_pid.and_then(|pid| adjacent_channel(channels, pid, 1)); // 绑定变量 next
        ui.horizontal_wrapped(|ui| { // 执行语句
            let (fill, color) = phase_color(snapshot.phase); // 解构绑定变量
            ui_kit::badge(ui, snapshot.phase.label(), fill, color); // 字段/参数 ui_kit
            if let Some(definition) = snapshot.definition.as_deref() { // 模式匹配条件分支
                ui_kit::badge(ui, definition, theme::extreme(), theme::subtext()); // 字段/参数 ui_kit
            } // 结束代码块
            ui.add_space(2.0); // 执行语句
            let title = snapshot // 绑定变量 title
                .channel // 调用方法 channel
                .as_ref() // 调用方法 as_ref
                .map(|channel| channel.name.as_str()) // 映射转换值
                .unwrap_or(selected_name); // 调用方法 unwrap_or
            ui.label( // 执行语句
                RichText::new(title) // 执行语句
                    .size(15.0) // 调用方法 size
                    .strong() // 调用方法 strong
                    .color(theme::text()), // 调用方法 color
            ); // 执行语句
            if let Some(elapsed) = snapshot.elapsed { // 模式匹配条件分支
                ui.label( // 执行语句
                    RichText::new(format_elapsed(elapsed)) // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            } // 结束代码块
        }); // 结束代码块

        if let Some(note) = snapshot.route_note.as_deref() { // 模式匹配条件分支
            ui.add_space(5.0); // 执行语句
            ui.label(RichText::new(note).size(10.5).color(theme::subtext())); // 执行语句
        } // 结束代码块
        if !snapshot.host_ready && snapshot.phase == LivePhase::Authenticating { // 条件判断
            ui.add_space(4.0); // 执行语句
            ui.label( // 执行语句
                RichText::new("正在启动隐藏 WebView2 宿主；首次可能需要系统组件初始化。") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        } // 结束代码块
        if let Some(error) = snapshot.error.as_deref() { // 模式匹配条件分支
            ui.add_space(6.0); // 执行语句
            ui.label(RichText::new(error).size(10.5).color(theme::danger())); // 执行语句
        } // 结束代码块

        ui.add_space(10.0); // 执行语句
        if compact { // 条件判断
            ui.horizontal_wrapped(|ui| { // 执行语句
                if ui_kit::primary_button(ui, &format!("▶ 播放「{selected_name}」"), false) // 条件判断
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    if let Some(channel) = selected { // 模式匹配条件分支
                        actions.push(LiveAction::Play(channel.pid.clone())); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if snapshot.active() && ui_kit::small_button(ui, "停止").clicked() { // 条件判断
                    actions.push(LiveAction::Stop); // 执行语句
                } // 结束代码块
                if snapshot.active() { // 条件判断
                    if let Some(channel) = previous { // 模式匹配条件分支
                        if ui_kit::small_button(ui, "⏮ 上一台").clicked() { // 条件判断
                            actions.push(LiveAction::Switch(channel.pid.clone())); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    if let Some(channel) = next { // 模式匹配条件分支
                        if ui_kit::small_button(ui, "下一台 ⏭").clicked() { // 条件判断
                            actions.push(LiveAction::Switch(channel.pid.clone())); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                if snapshot.can_change_window() { // 条件判断
                    if ui_kit::small_button(ui, "全屏").clicked() { // 条件判断
                        actions.push(LiveAction::Fullscreen); // 执行语句
                    } // 结束代码块
                    if ui_kit::small_button(ui, "窗口").clicked() { // 条件判断
                        actions.push(LiveAction::Windowed); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
        } else { // 否则分支
            ui.horizontal(|ui| { // 执行语句
                if ui_kit::primary_button(ui, &format!("▶ 播放「{selected_name}」"), false) // 条件判断
                    .clicked() // 调用方法 clicked
                { // 开始代码块
                    if let Some(channel) = selected { // 模式匹配条件分支
                        actions.push(LiveAction::Play(channel.pid.clone())); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if snapshot.active() && ui_kit::small_button(ui, "停止").clicked() { // 条件判断
                    actions.push(LiveAction::Stop); // 执行语句
                } // 结束代码块
                if snapshot.active() { // 条件判断
                    if let Some(channel) = previous { // 模式匹配条件分支
                        if ui_kit::small_button(ui, "⏮ 上一台").clicked() { // 条件判断
                            actions.push(LiveAction::Switch(channel.pid.clone())); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    if let Some(channel) = next { // 模式匹配条件分支
                        if ui_kit::small_button(ui, "下一台 ⏭").clicked() { // 条件判断
                            actions.push(LiveAction::Switch(channel.pid.clone())); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                if snapshot.can_change_window() { // 条件判断
                    if ui_kit::small_button(ui, "全屏").clicked() { // 条件判断
                        actions.push(LiveAction::Fullscreen); // 执行语句
                    } // 结束代码块
                    if ui_kit::small_button(ui, "窗口").clicked() { // 条件判断
                        actions.push(LiveAction::Windowed); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                    ui.label( // 执行语句
                        RichText::new(format!("{:.0}%", snapshot.volume)) // 执行语句
                            .size(10.0) // 调用方法 size
                            .color(theme::faint()), // 调用方法 color
                    ); // 执行语句
                    let mut volume = snapshot.volume as f32; // 声明可变变量 volume
                    if ui // 条件判断
                        .add_sized( // 调用方法 add_sized
                            egui::vec2(150.0, 18.0), // 字段/参数 egui
                            egui::Slider::new(&mut volume, 0.0..=100.0) // 字段/参数 egui
                                .show_value(false) // 调用方法 show_value
                                .trailing_fill(true), // 调用方法 trailing_fill
                        ) // 结束代码块
                        .changed() // 调用方法 changed
                    { // 开始代码块
                        actions.push(LiveAction::Volume(volume.round() as u32)); // 执行语句
                    } // 结束代码块
                    if ui_kit::small_button( // 条件判断
                        ui, // 传入或列举 ui
                        if snapshot.muted { // 条件判断
                            "取消静音" // 执行语句
                        } else { // 否则分支
                            "静音" // 执行语句
                        }, // 结束代码块
                    ) // 结束代码块
                    .clicked() // 调用方法 clicked
                    { // 开始代码块
                        actions.push(LiveAction::ToggleMute); // 执行语句
                    } // 结束代码块
                }); // 结束代码块
            }); // 结束代码块
        } // 结束代码块

        if compact { // 条件判断
            ui.add_space(5.0); // 执行语句
            ui.horizontal(|ui| { // 执行语句
                if ui_kit::small_button( // 条件判断
                    ui, // 传入或列举 ui
                    if snapshot.muted { // 条件判断
                        "取消静音" // 执行语句
                    } else { // 否则分支
                        "静音" // 执行语句
                    }, // 结束代码块
                ) // 结束代码块
                .clicked() // 调用方法 clicked
                { // 开始代码块
                    actions.push(LiveAction::ToggleMute); // 执行语句
                } // 结束代码块
                let mut volume = snapshot.volume as f32; // 声明可变变量 volume
                let width = (ui.available_width() - 48.0).max(80.0); // 绑定变量 width
                if ui // 条件判断
                    .add_sized( // 调用方法 add_sized
                        egui::vec2(width, 18.0), // 字段/参数 egui
                        egui::Slider::new(&mut volume, 0.0..=100.0) // 字段/参数 egui
                            .show_value(false) // 调用方法 show_value
                            .trailing_fill(true), // 调用方法 trailing_fill
                    ) // 结束代码块
                    .changed() // 调用方法 changed
                { // 开始代码块
                    actions.push(LiveAction::Volume(volume.round() as u32)); // 执行语句
                } // 结束代码块
                ui.label( // 执行语句
                    RichText::new(format!("{:.0}%", snapshot.volume)) // 执行语句
                        .size(10.0) // 调用方法 size
                        .color(theme::faint()), // 调用方法 color
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块

        if !snapshot.qualities.is_empty() { // 条件判断
            ui.add_space(8.0); // 执行语句
            ui.horizontal_wrapped(|ui| { // 执行语句
                ui.label(RichText::new("清晰度").size(10.0).color(theme::faint())); // 执行语句
                for quality in &snapshot.qualities { // 遍历循环
                    let selected = // 绑定变量 selected
                        snapshot.current_quality.as_deref() == Some(quality.definition.as_str()); // 执行语句
                    let text = if selected { // 绑定变量 text
                        format!("✓ {}", quality.label) // 格式化字符串
                    } else { // 否则分支
                        quality.label.clone() // 执行语句
                    }; // 结束代码块
                    let button = // 绑定变量 button
                        egui::Button::new(RichText::new(text).size(10.5).color(if selected { // 字段/参数 egui
                            theme::accent() // 字段/参数 theme
                        } else { // 否则分支
                            theme::subtext() // 字段/参数 theme
                        })) // 执行语句
                        .fill(if selected { // 调用方法 fill
                            theme::accent_soft() // 字段/参数 theme
                        } else { // 否则分支
                            theme::extreme() // 字段/参数 theme
                        }) // 结束代码块
                        .rounding(7.0); // 调用方法 rounding
                    if ui.add_enabled(!snapshot.busy, button).clicked() { // 条件判断
                        actions.push(LiveAction::Quality(quality.definition.clone())); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                if snapshot.busy { // 条件判断
                    ui.spinner(); // 执行语句
                    ui.label(RichText::new("正在切换…").size(10.0).color(theme::amber())); // 执行语句
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块

        ui.add_space(7.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "清晰流在独立 mpv 窗口播放；加密频道自动使用官方播放器。\
                 播放时移动鼠标或按任意键可呼出频道列表 / 节目单面板：Esc 或 Ctrl+Q 直接结束直播，\
                 全屏与窗口模式用面板按钮切换。", // 执行语句
            ) // 结束代码块
            .size(10.0) // 调用方法 size
            .color(theme::faint()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn channel_card( // 定义函数 channel_card
    ui: &mut egui::Ui, // 字段/参数 ui
    snapshot: &LiveSnapshot, // 字段/参数 snapshot
    channels: &[Channel], // 字段/参数 channels
    state: &mut LiveUiState, // 字段/参数 state
    actions: &mut Vec<LiveAction>, // 字段/参数 actions
    compact: bool, // 字段/参数 compact
) { // 执行语句
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            ui_kit::card_title(ui, "频道目录"); // 字段/参数 ui_kit
            ui_kit::badge(ui, "仅免费频道", theme::mint_soft(), theme::mint()); // 字段/参数 ui_kit
            if let Some(index) = ui_kit::segmented(ui, &LiveFilter::LABELS, state.filter.index()) { // 模式匹配条件分支
                state.filter = LiveFilter::from_index(index); // 赋值 state.filter
            } // 结束代码块
        }); // 结束代码块
        ui.add_space(7.0); // 执行语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            search_box(ui, &mut state.query, if compact { 150.0 } else { 220.0 }); // 调用 search_box
            ui.label( // 执行语句
                RichText::new("可按频道名或“CCTV / 卫视”搜索") // 执行语句
                    .size(10.0) // 调用方法 size
                    .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(8.0); // 执行语句

        let shown = visible_channels(channels, state.filter, &state.query); // 绑定变量 shown
        if state.selected_pid.is_none() { // 条件判断
            state.selected_pid = shown.first().map(|channel| channel.pid.clone()); // 赋值 state.selected_pid
        } // 结束代码块
        ui.horizontal_wrapped(|ui| { // 执行语句
            ui.label( // 执行语句
                RichText::new(format!( // 执行语句
                    "显示 {} 路 · 免费频道 {} 路", // 执行语句
                    shown.len(), // 执行语句
                    channels // 执行语句
                        .iter() // 调用方法 iter
                        .filter(|channel| !channel.requires_membership()) // 按条件过滤
                        .count() // 调用方法 count
                )) // 执行语句
                .size(10.0) // 调用方法 size
                .color(theme::faint()), // 调用方法 color
            ); // 执行语句
        }); // 结束代码块
        ui.add_space(7.0); // 执行语句

        if shown.is_empty() { // 条件判断
            ui.label( // 执行语句
                RichText::new("没有匹配的免费频道，请更换筛选或搜索词。") // 执行语句
                    .size(10.5) // 调用方法 size
                    .color(theme::subtext()), // 调用方法 color
            ); // 执行语句
            return; // 返回结果
        } // 结束代码块

        let cols: usize = if compact { 1 } else { 2 }; // 绑定变量 cols
        let gap = 8.0; // 绑定变量 gap
        let tile_width = ((ui.available_width() - gap * (cols.saturating_sub(1) as f32)) // 绑定变量 tile_width
            / cols as f32) // 执行语句
            .max(150.0); // 调用方法 max
        egui::Grid::new("wallpaper_live_channel_grid") // 字段/参数 egui
            .num_columns(cols) // 调用方法 num_columns
            .spacing(egui::vec2(gap, gap)) // 调用方法 spacing
            .show(ui, |ui| { // 调用方法 show
                for (index, channel) in shown.iter().enumerate() { // 遍历循环
                    let playing = snapshot.channel.as_ref().is_some_and(|current| { // 绑定变量 playing
                        current.pid == channel.pid // 执行语句
                            && matches!( // 执行语句
                                snapshot.phase, // 执行语句
                                LivePhase::Authenticating // 执行语句
                                    | LivePhase::StartingPlayer // 执行语句
                                    | LivePhase::Playing // 执行语句
                                    | LivePhase::Official // 执行语句
                            ) // 结束代码块
                    }); // 结束代码块
                    let selected = state.selected_pid.as_deref() == Some(channel.pid.as_str()); // 绑定变量 selected
                    let response = channel_tile(ui, channel, selected, playing, tile_width); // 绑定变量 response
                    if response.clicked() { // 条件判断
                        state.selected_pid = Some(channel.pid.clone()); // 赋值 state.selected_pid
                    } // 结束代码块
                    if response.double_clicked() { // 条件判断
                        state.selected_pid = Some(channel.pid.clone()); // 赋值 state.selected_pid
                        actions.push(LiveAction::Play(channel.pid.clone())); // 执行语句
                    } // 结束代码块
                    if (index + 1) % cols == 0 { // 条件判断
                        ui.end_row(); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }); // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn compliance_card(ui: &mut egui::Ui) { // 定义函数 compliance_card
    ui_kit::card(ui, |ui| { // 字段/参数 ui_kit
        ui.set_min_width(ui.available_width()); // 执行语句
        ui_kit::card_title(ui, "来源与使用说明"); // 字段/参数 ui_kit
        ui.add_space(6.0); // 执行语句
        ui.label( // 执行语句
            RichText::new( // 执行语句
                "频道目录、官方页面鉴权脚本与播放规则适配自 MIT 许可的 ysp-live 项目。\
                 画面来自央视频官方网站；本应用不提供内容源、不代理视频、不绕过会员或 DRM。\
                 频道可用性、清晰度与登录要求由官方决定，需保持联网。\n\
                 Windows 需要 Microsoft Edge WebView2 Runtime（Windows 11 通常已内置）。", // 执行语句
            ) // 结束代码块
            .size(10.2) // 调用方法 size
            .color(theme::subtext()), // 调用方法 color
        ); // 执行语句
    }); // 结束代码块
} // 结束代码块

fn channel_tile( // 定义函数 channel_tile
    ui: &mut egui::Ui, // 字段/参数 ui
    channel: &Channel, // 字段/参数 channel
    selected: bool, // 字段/参数 selected
    playing: bool, // 字段/参数 playing
    width: f32, // 字段/参数 width
) -> egui::Response { // 执行语句
    let height = 46.0; // 绑定变量 height
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click()); // 解构绑定变量
    let fill = if selected { // 绑定变量 fill
        theme::accent_soft() // 字段/参数 theme
    } else if response.hovered() { // 否则若满足条件
        theme::extreme() // 字段/参数 theme
    } else { // 否则分支
        ui_kit::with_alpha(theme::extreme(), 135) // 字段/参数 ui_kit
    }; // 结束代码块
    ui.painter().rect_filled(rect, Rounding::same(9.0), fill); // 执行语句
    if selected { // 条件判断
        ui.painter().rect_stroke( // 执行语句
            rect, // 传入或列举 rect
            Rounding::same(9.0), // 执行语句
            Stroke::new(1.2_f32, theme::accent()), // 执行语句
        ); // 执行语句
    } // 结束代码块

    let name_color = if selected { // 绑定变量 name_color
        theme::accent() // 字段/参数 theme
    } else { // 否则分支
        theme::text() // 字段/参数 theme
    }; // 结束代码块
    ui.painter().text( // 执行语句
        egui::pos2(rect.left() + 11.0, rect.center().y - 7.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        &channel.name, // 执行语句
        egui::FontId::proportional(12.0), // 字段/参数 egui
        name_color, // 传入或列举 name_color
    ); // 执行语句
    let subtitle = format!( // 绑定变量 subtitle
        "{} · {}{}", // 执行语句
        channel.kind.label(), // 执行语句
        if channel.is_4k { "4K · " } else { "" }, // 条件判断
        "免费" // 执行语句
    ); // 执行语句
    ui.painter().text( // 执行语句
        egui::pos2(rect.left() + 11.0, rect.center().y + 9.0), // 字段/参数 egui
        egui::Align2::LEFT_CENTER, // 字段/参数 egui
        subtitle, // 传入或列举 subtitle
        egui::FontId::proportional(9.0), // 字段/参数 egui
        theme::faint(), // 字段/参数 theme
    ); // 执行语句

    if playing { // 条件判断
        let label = "LIVE"; // 绑定变量 label
        let font = egui::FontId::proportional(8.5); // 绑定变量 font
        let galley = ui // 绑定变量 galley
            .painter() // 调用方法 painter
            .layout_no_wrap(label.to_string(), font, Color32::WHITE); // 调用方法 layout_no_wrap
        let size = Vec2::new(galley.size().x + 12.0, 17.0); // 绑定变量 size
        let live_rect = egui::Rect::from_min_size( // 绑定变量 live_rect
            egui::pos2(rect.right() - size.x - 9.0, rect.center().y - 8.5), // 字段/参数 egui
            size, // 传入或列举 size
        ); // 执行语句
        ui.painter() // 执行语句
            .rect_filled(live_rect, Rounding::same(8.0), theme::danger()); // 调用方法 rect_filled
        ui.painter().galley( // 执行语句
            egui::pos2( // 字段/参数 egui
                live_rect.center().x - galley.size().x * 0.5, // 执行语句
                live_rect.center().y - galley.size().y * 0.5, // 执行语句
            ), // 结束代码块
            galley, // 传入或列举 galley
            Color32::WHITE, // 执行语句
        ); // 执行语句
    } else if channel.kind == ChannelKind::Cctv { // 否则若满足条件
        ui.painter().text( // 执行语句
            egui::pos2(rect.right() - 10.0, rect.center().y), // 字段/参数 egui
            egui::Align2::RIGHT_CENTER, // 字段/参数 egui
            "CCTV", // 执行语句
            egui::FontId::proportional(8.5), // 字段/参数 egui
            ui_kit::with_alpha(theme::accent(), 150), // 字段/参数 ui_kit
        ); // 执行语句
    } // 结束代码块

    if response.hovered() { // 条件判断
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); // 执行语句
    } // 结束代码块
    response // 执行语句
} // 结束代码块

fn visible_channels<'a>( // 定义函数 visible_channels
    channels: &'a [Channel], // 字段/参数 channels
    filter: LiveFilter, // 字段/参数 filter
    query: &str, // 字段/参数 query
) -> Vec<&'a Channel> { // 执行语句
    let query = query.trim().to_lowercase(); // 绑定变量 query
    channels // 执行语句
        .iter() // 调用方法 iter
        .filter(|channel| !channel.requires_membership()) // 按条件过滤
        .filter(|channel| match filter { // 按条件过滤
            LiveFilter::All => true, // 匹配分支处理
            LiveFilter::Cctv => channel.kind == ChannelKind::Cctv, // 匹配分支处理
            LiveFilter::Satellite => channel.kind == ChannelKind::Satellite, // 匹配分支处理
        }) // 结束代码块
        .filter(|channel| { // 按条件过滤
            query.is_empty() // 执行语句
                || channel.name.to_lowercase().contains(&query) // 执行语句
                || channel.kind.label().contains(&query) // 执行语句
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

fn adjacent_channel<'a>( // 定义函数 adjacent_channel
    channels: &'a [Channel], // 字段/参数 channels
    current_pid: &str, // 字段/参数 current_pid
    step: i32, // 字段/参数 step
) -> Option<&'a Channel> { // 执行语句
    let free = channels // 绑定变量 free
        .iter() // 调用方法 iter
        .filter(|channel| !channel.requires_membership()) // 按条件过滤
        .collect::<Vec<_>>(); // 收集为集合
    if free.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let index = free // 绑定变量 index
        .iter() // 调用方法 iter
        .position(|channel| channel.pid == current_pid) // 调用方法 position
        .unwrap_or(0); // 调用方法 unwrap_or
    let len = free.len() as i32; // 绑定变量 len
    let next = (index as i32 + step).rem_euclid(len) as usize; // 绑定变量 next
    free.get(next).copied() // 执行语句
} // 结束代码块

fn search_box(ui: &mut egui::Ui, text: &mut String, width: f32) { // 定义函数 search_box
    egui::Frame::none() // 字段/参数 egui
        .fill(theme::extreme()) // 调用方法 fill
        .stroke(Stroke::new(1.0_f32, theme::border())) // 调用方法 stroke
        .rounding(Rounding::same(8.0)) // 调用方法 rounding
        .inner_margin(egui::Margin::symmetric(9.0, 4.0)) // 调用方法 inner_margin
        .show(ui, |ui| { // 调用方法 show
            ui.add( // 执行语句
                egui::TextEdit::singleline(text) // 字段/参数 egui
                    .hint_text("搜索频道…") // 调用方法 hint_text
                    .desired_width(width) // 调用方法 desired_width
                    .frame(false), // 调用方法 frame
            ); // 执行语句
        }); // 结束代码块
} // 结束代码块

fn phase_color(phase: LivePhase) -> (Color32, Color32) { // 定义函数 phase_color
    match phase { // 模式匹配分支
        LivePhase::Playing => (theme::mint_soft(), theme::mint()), // 匹配分支处理
        LivePhase::Official => (theme::amber_soft(), theme::amber()), // 匹配分支处理
        LivePhase::Failed => (theme::danger_soft(), theme::danger()), // 匹配分支处理
        LivePhase::Authenticating | LivePhase::StartingPlayer => { // 匹配分支处理
            (theme::accent_soft(), theme::accent()) // 执行语句
        } // 结束代码块
        LivePhase::Idle | LivePhase::Stopped => (theme::extreme(), theme::subtext()), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn format_elapsed(elapsed: Duration) -> String { // 定义函数 format_elapsed
    let seconds = elapsed.as_secs(); // 绑定变量 seconds
    let hours = seconds / 3600; // 绑定变量 hours
    let minutes = (seconds % 3600) / 60; // 绑定变量 minutes
    let seconds = seconds % 60; // 绑定变量 seconds
    if hours > 0 { // 条件判断
        format!("{hours}:{minutes:02}:{seconds:02}") // 格式化字符串
    } else { // 否则分支
        format!("{minutes}:{seconds:02}") // 格式化字符串
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use wp_domain::domain::live::model::ChannelCatalog; // 引入模块 wp_domain::domain::live::model::Chann...

    #[test] // 单元测试用例标记
    fn only_free_channels_are_listed() { // 定义函数 only_free_channels_are_listed
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        let all = visible_channels(&catalog.channels, LiveFilter::All, ""); // 绑定变量 all
        assert_eq!(all.len(), 51); // 断言校验结果
        assert!(all.iter().all(|channel| !channel.requires_membership())); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn kind_and_name_filters_work() { // 定义函数 kind_and_name_filters_work
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        let cctv = visible_channels(&catalog.channels, LiveFilter::Cctv, "cctv"); // 绑定变量 cctv
        assert!(!cctv.is_empty()); // 断言校验结果
        assert!(cctv.iter().all(|channel| channel.kind == ChannelKind::Cctv)); // 断言校验结果

        let satellite = visible_channels(&catalog.channels, LiveFilter::Satellite, "天津"); // 绑定变量 satellite
        assert_eq!(satellite.len(), 1); // 断言校验结果
        assert_eq!(satellite[0].name, "天津卫视"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn missing_query_returns_empty_list() { // 定义函数 missing_query_returns_empty_list
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        assert!(visible_channels(&catalog.channels, LiveFilter::All, "不存在的频道").is_empty()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn adjacent_channels_skip_membership_and_wrap() { // 定义函数 adjacent_channels_skip_membership_and_wrap
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        let free = catalog // 绑定变量 free
            .channels // 调用方法 channels
            .iter() // 调用方法 iter
            .filter(|channel| !channel.requires_membership()) // 按条件过滤
            .collect::<Vec<_>>(); // 收集为集合
        let first = free.first().unwrap(); // 绑定变量 first
        let last = free.last().unwrap(); // 绑定变量 last
        assert_eq!( // 断言校验结果
            adjacent_channel(&catalog.channels, &first.pid, -1).map(|channel| channel.pid.as_str()), // 调用 adjacent_channel
            Some(last.pid.as_str()) // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            adjacent_channel(&catalog.channels, &last.pid, 1).map(|channel| channel.pid.as_str()), // 调用 adjacent_channel
            Some(first.pid.as_str()) // 构造有值选项
        ); // 执行语句
    } // 结束代码块
} // 结束代码块
