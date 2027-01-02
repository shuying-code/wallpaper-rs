//! 视频分区 › 电视直播：影院式内嵌桌面端 UI（除全屏外，画面均嵌入主窗口舞台）。
//!
//! 页面只画 UI、返回内嵌视频舞台矩形 `Option<egui::Rect>` 与产出 [`LiveAction`]；
//! WebView2 / 内嵌 `WS_CHILD` 宿主 / mpv 子进程都在 `wp_engine_live::LiveController` 中。

use std::time::Duration;

use eframe::egui;
use egui::{Align, Align2, Color32, Layout, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use wp_domain::contracts::live::{LivePhase, LiveSnapshot};
use wp_domain::domain::live::model::{Channel, ChannelKind};
use wp_ui_kit::kit as ui_kit;
use wp_ui_kit::theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LiveFilter {
    #[default]
    All,
    Cctv,
    Satellite,
    Guangdong,
    Phoenix,
}

impl LiveFilter {
    const LABELS: [&'static str; 5] = ["全部", "央视", "卫视", "广东", "凤凰"];

    fn index(self) -> usize {
        match self {
            Self::All => 0,
            Self::Cctv => 1,
            Self::Satellite => 2,
            Self::Guangdong => 3,
            Self::Phoenix => 4,
        }
    }

    fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Cctv,
            2 => Self::Satellite,
            3 => Self::Guangdong,
            4 => Self::Phoenix,
            _ => Self::All,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LiveUiState {
    pub filter: LiveFilter,
    pub query: String,
    pub selected_pid: Option<String>,
    pub drawer_open: bool,
}

impl Default for LiveUiState {
    fn default() -> Self {
        Self {
            filter: LiveFilter::All,
            query: String::new(),
            selected_pid: None,
            drawer_open: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveAction {
    Play(String),
    Switch(String),
    Quality(String),
    Stop,
    TogglePause,
    Fullscreen,
    Windowed,
    Volume(u32),
    ToggleMute,
}

/// 渲染电视直播页。返回内嵌视频舞台的逻辑矩形（仅当桌面端需要贴入原生画面时为 `Some`）。
pub fn ui(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    channels: &[Channel],
    state: &mut LiveUiState,
    actions: &mut Vec<LiveAction>,
    compact: bool,
) -> Option<Rect> {
    if state.selected_pid.is_none() {
        state.selected_pid = channels
            .iter()
            .find(|c| !c.requires_membership())
            .map(|c| c.pid.clone());
    }

    if !snapshot.supported {
        ui_kit::notice_card(
            ui,
            theme::amber(),
            "电视直播仅支持 Windows",
            "鉴权宿主与内嵌播放器依赖系统 WebView2 Runtime；其它平台仍可使用本地视频播放器。",
            None,
        );
        ui.add_space(10.0);
    }
    if let Some(error) = snapshot.catalog_error.as_deref() {
        ui_kit::notice_card(ui, theme::danger(), "内置频道目录不可用", error, None);
        return None;
    }

    if compact {
        compact_ui(ui, snapshot, channels, state, actions)
    } else {
        desktop_theater_ui(ui, snapshot, channels, state, actions)
    }
}

fn desktop_theater_ui(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    channels: &[Channel],
    state: &mut LiveUiState,
    actions: &mut Vec<LiveAction>,
) -> Option<Rect> {
    let total = ui.available_size();
    let gap = 12.0;
    let drawer_w = if state.drawer_open {
        (total.x * 0.27).clamp(260.0, 310.0)
    } else {
        0.0
    };
    let stage_col_w = if state.drawer_open {
        (total.x - gap - drawer_w).max(320.0)
    } else {
        total.x.max(320.0)
    };
    let col_h = total.y.max(360.0);

    let mut stage_rect_out = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(
            Vec2::new(stage_col_w, col_h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_width(stage_col_w);
                ui.set_height(col_h);
                stage_rect_out = theater_left_column(ui, snapshot, channels, state, actions);
            },
        );
        if state.drawer_open {
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(drawer_w, col_h),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(drawer_w);
                    ui.set_height(col_h);
                    channel_drawer(ui, snapshot, channels, state, actions, col_h);
                },
            );
        }
    });
    stage_rect_out
}

fn theater_left_column(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    channels: &[Channel],
    state: &mut LiveUiState,
    actions: &mut Vec<LiveAction>,
) -> Option<Rect> {
    let selected = selected_channel(channels, state);
    let current_title = snapshot
        .channel
        .as_ref()
        .or(selected)
        .map(|c| c.name.as_str())
        .unwrap_or("未选择频道");

    // 1. 顶部精简信息条
    let top_m = theme::material(theme::GlassLevel::Card);
    egui::Frame::none()
        .fill(top_m.fill_bottom)
        .stroke(Stroke::new(1.0_f32, top_m.stroke))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(14.0, 9.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (pill_fill, pill_fg) = phase_color(snapshot.phase);
                ui_kit::badge(ui, snapshot.phase.label(), pill_fill, pill_fg);
                if snapshot.paused && snapshot.can_change_window() {
                    ui_kit::badge(ui, "已暂停", theme::amber_soft(), theme::amber());
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(current_title)
                        .size(15.0)
                        .strong()
                        .color(theme::text()),
                );
                if let Some(def) = snapshot.definition.as_deref() {
                    ui_kit::badge(ui, def, theme::extreme(), theme::subtext());
                }
                if let Some(elapsed) = snapshot.elapsed {
                    ui.label(
                        RichText::new(format_elapsed(elapsed))
                            .size(10.5)
                            .color(theme::faint()),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let toggle_text = if state.drawer_open {
                        "收起频道 ›"
                    } else {
                        "‹ 频道列表"
                    };
                    if ui_kit::small_button(ui, toggle_text).clicked() {
                        state.drawer_open = !state.drawer_open;
                    }
                    if snapshot.active() {
                        if close_button(ui, "✕ 关闭").clicked() {
                            actions.push(LiveAction::Stop);
                        }
                        if snapshot.can_change_window() {
                            let pause_text = if snapshot.paused {
                                "▶ 继续"
                            } else {
                                "⏸ 暂停"
                            };
                            if ui_kit::small_button(ui, pause_text).clicked() {
                                actions.push(LiveAction::TogglePause);
                            }
                        }
                    }
                });
            });
        });

    ui.add_space(8.0);

    // 预留底部控制坞高度，其余高度全部交给内嵌视频舞台。
    let dock_reserve = if snapshot.qualities.is_empty() {
        96.0
    } else {
        130.0
    };
    let stage_h = (ui.available_height() - dock_reserve).max(180.0);
    let stage_w = ui.available_width();
    let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(stage_w, stage_h), Sense::hover());

    let stage_rect = stage_surface(ui, outer_rect, snapshot, selected, actions);

    ui.add_space(8.0);

    // 3. 底部一体化控制坞
    control_dock(ui, snapshot, channels, state, actions, false);

    stage_rect
}

fn compact_ui(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    channels: &[Channel],
    state: &mut LiveUiState,
    actions: &mut Vec<LiveAction>,
) -> Option<Rect> {
    let selected = selected_channel(channels, state);
    if snapshot.active() {
        let top_m = theme::material(theme::GlassLevel::Card);
        let current_title = snapshot
            .channel
            .as_ref()
            .or(selected)
            .map(|c| c.name.as_str())
            .unwrap_or("电视直播");
        egui::Frame::none()
            .fill(top_m.fill_bottom)
            .stroke(Stroke::new(1.0_f32, top_m.stroke))
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(10.0, 7.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(current_title)
                            .size(13.0)
                            .strong()
                            .color(theme::text()),
                    );
                    if snapshot.paused && snapshot.can_change_window() {
                        ui_kit::badge(ui, "已暂停", theme::amber_soft(), theme::amber());
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if close_button(ui, "✕ 关闭").clicked() {
                            actions.push(LiveAction::Stop);
                        }
                        if snapshot.can_change_window() {
                            let pause_text = if snapshot.paused {
                                "▶ 继续"
                            } else {
                                "⏸ 暂停"
                            };
                            if ui_kit::small_button(ui, pause_text).clicked() {
                                actions.push(LiveAction::TogglePause);
                            }
                        }
                    });
                });
            });
        ui.add_space(6.0);
    }
    let w = ui.available_width();
    let h = (w * 9.0 / 16.0).clamp(180.0, 280.0);
    let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let stage_rect = stage_surface(ui, outer_rect, snapshot, selected, actions);
    ui.add_space(10.0);
    control_dock(ui, snapshot, channels, state, actions, true);
    ui.add_space(12.0);
    channel_drawer(ui, snapshot, channels, state, actions, 380.0);
    stage_rect
}

/// 绘制视频舞台容器；仅在「正在播放且非全屏」时返回内嵌矩形供宿主贴入。
fn stage_surface(
    ui: &mut egui::Ui,
    rect: Rect,
    snapshot: &LiveSnapshot,
    selected: Option<&Channel>,
    actions: &mut Vec<LiveAction>,
) -> Option<Rect> {
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(14.0), Color32::from_rgb(8, 10, 15));
    painter.rect_stroke(
        rect,
        Rounding::same(14.0),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 150, 190, 55)),
    );

    let inner = rect.shrink(2.0);
    let clipped = inner.intersect(ui.clip_rect());
    let stage_rect = (clipped.width() > 2.0 && clipped.height() > 2.0).then_some(clipped);
    let playing_now = matches!(snapshot.phase, LivePhase::Playing | LivePhase::Official);

    if playing_now && !snapshot.fullscreen {
        // 画面由原生子窗口（mpv WS_CHILD 或 WebView2 owned popup）精确覆盖该矩形。
        // 底层绘制微弱提示，仅在视频首帧到达前的一瞬间可见。
        painter.text(
            inner.center(),
            Align2::CENTER_CENTER,
            "正在加载直播画面…",
            egui::FontId::proportional(13.0),
            Color32::from_rgba_unmultiplied(200, 212, 230, 130),
        );
        return stage_rect;
    }

    if playing_now && snapshot.fullscreen {
        let name = snapshot
            .channel
            .as_ref()
            .map(|c| c.name.as_str())
            .unwrap_or("直播频道");
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((inner.height() * 0.34).max(20.0));
                ui.label(
                    RichText::new(format!("正在全屏播放「{name}」"))
                        .size(16.0)
                        .strong()
                        .color(Color32::from_rgb(236, 242, 250)),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("按 Esc 或点击下方按钮可退回内嵌窗口播放")
                        .size(11.0)
                        .color(Color32::from_rgb(160, 178, 202)),
                );
                ui.add_space(14.0);
                if ui_kit::primary_button(ui, "退出全屏返回窗口", false).clicked() {
                    actions.push(LiveAction::Windowed);
                }
            });
        });
        return None;
    }

    if matches!(
        snapshot.phase,
        LivePhase::Authenticating | LivePhase::StartingPlayer
    ) {
        let name = snapshot
            .channel
            .as_ref()
            .or(selected)
            .map(|c| c.name.as_str())
            .unwrap_or("频道");
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((inner.height() * 0.34).max(20.0));
                ui.spinner();
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("正在连接「{name}」…"))
                        .size(15.0)
                        .strong()
                        .color(Color32::from_rgb(236, 242, 250)),
                );
                ui.add_space(5.0);
                let note = snapshot
                    .route_note
                    .as_deref()
                    .unwrap_or("正在完成官方页面鉴权，请稍候");
                ui.label(
                    RichText::new(note)
                        .size(11.0)
                        .color(Color32::from_rgb(160, 178, 202)),
                );
            });
        });
        return stage_rect;
    }

    // 待播放 / 已停止 / 失败：影院海报占位
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(inner.left_top(), Color32::from_rgb(18, 26, 44));
    mesh.colored_vertex(inner.right_top(), Color32::from_rgb(26, 20, 46));
    mesh.colored_vertex(inner.left_bottom(), Color32::from_rgb(9, 12, 20));
    mesh.colored_vertex(inner.right_bottom(), Color32::from_rgb(14, 18, 30));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    ui.painter().add(egui::Shape::mesh(mesh));

    let name = selected
        .map(|c| c.name.as_str())
        .unwrap_or("请选择右侧频道");
    let subtitle = if let Some(err) = snapshot.error.as_deref() {
        err
    } else if snapshot.phase == LivePhase::Stopped {
        "本次直播已停止，点击重新观看"
    } else {
        "单击右侧频道即可直接内嵌播放（支持切换全屏）"
    };
    let sub_color = if snapshot.error.is_some() {
        theme::danger()
    } else {
        Color32::from_rgb(165, 182, 206)
    };

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space((inner.height() * 0.28).max(16.0));
            ui.label(
                RichText::new("TV LIVE")
                    .size(10.0)
                    .strong()
                    .color(ui_kit::with_alpha(theme::accent(), 200)),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(name)
                    .size(22.0)
                    .strong()
                    .color(Color32::from_rgb(240, 245, 252)),
            );
            ui.add_space(6.0);
            ui.label(RichText::new(subtitle).size(11.2).color(sub_color));
            ui.add_space(16.0);
            if let Some(ch) = selected {
                let btn_label = if snapshot.phase == LivePhase::Failed {
                    "↻ 重试播放"
                } else {
                    "▶ 开始观看"
                };
                if ui_kit::primary_button(ui, btn_label, false).clicked() {
                    actions.push(LiveAction::Play(ch.pid.clone()));
                }
            }
        });
    });
    stage_rect
}

fn control_dock(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    channels: &[Channel],
    state: &LiveUiState,
    actions: &mut Vec<LiveAction>,
    compact: bool,
) {
    let dock_m = theme::material(theme::GlassLevel::Card);
    egui::Frame::none()
        .fill(dock_m.fill_bottom)
        .stroke(Stroke::new(1.0_f32, dock_m.stroke))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(12.0, 9.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let selected = selected_channel(channels, state);
            let current_pid = snapshot
                .channel
                .as_ref()
                .map(|c| c.pid.as_str())
                .or(state.selected_pid.as_deref());
            let prev = current_pid.and_then(|pid| adjacent_channel(channels, pid, -1));
            let next = current_pid.and_then(|pid| adjacent_channel(channels, pid, 1));

            let draw_controls = |ui: &mut egui::Ui, actions: &mut Vec<LiveAction>| {
                if snapshot.active() {
                    if snapshot.can_change_window() {
                        let pause_text = if snapshot.paused {
                            "▶ 继续"
                        } else {
                            "⏸ 暂停"
                        };
                        if ui_kit::small_button(ui, pause_text).clicked() {
                            actions.push(LiveAction::TogglePause);
                        }
                    }
                    if close_button(ui, "✕ 关闭").clicked() {
                        actions.push(LiveAction::Stop);
                    }
                    if let Some(ch) = prev {
                        if ui_kit::small_button(ui, "⏮ 上一台").clicked() {
                            actions.push(LiveAction::Switch(ch.pid.clone()));
                        }
                    }
                    if let Some(ch) = next {
                        if ui_kit::small_button(ui, "下一台 ⏭").clicked() {
                            actions.push(LiveAction::Switch(ch.pid.clone()));
                        }
                    }
                } else if let Some(ch) = selected {
                    if ui_kit::primary_button(ui, "▶ 播放", false).clicked() {
                        actions.push(LiveAction::Play(ch.pid.clone()));
                    }
                }
            };

            if compact {
                ui.horizontal_wrapped(|ui| {
                    draw_controls(ui, actions);
                    if snapshot.can_change_window() {
                        if snapshot.fullscreen {
                            if ui_kit::small_button(ui, "退出全屏").clicked() {
                                actions.push(LiveAction::Windowed);
                            }
                        } else if ui_kit::small_button(ui, "⛶ 全屏").clicked() {
                            actions.push(LiveAction::Fullscreen);
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    volume_controls(ui, snapshot, actions, (ui.available_width() - 96.0).max(80.0));
                });
            } else {
                ui.horizontal(|ui| {
                    draw_controls(ui, actions);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if snapshot.can_change_window() {
                            if snapshot.fullscreen {
                                if ui_kit::small_button(ui, "↙ 窗口").clicked() {
                                    actions.push(LiveAction::Windowed);
                                }
                            } else if ui_kit::primary_button(ui, "⛶ 全屏", false).clicked() {
                                actions.push(LiveAction::Fullscreen);
                            }
                        }
                        ui.add_space(8.0);
                        volume_controls(ui, snapshot, actions, 110.0);
                    });
                });
            }

            if !snapshot.qualities.is_empty() {
                ui.add_space(7.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("清晰度").size(10.0).color(theme::faint()));
                    for quality in &snapshot.qualities {
                        let active =
                            snapshot.current_quality.as_deref() == Some(quality.definition.as_str());
                        let text = if active {
                            format!("✓ {}", quality.label)
                        } else {
                            quality.label.clone()
                        };
                        let btn = egui::Button::new(
                            RichText::new(text).size(10.2).color(if active {
                                theme::accent()
                            } else {
                                theme::subtext()
                            }),
                        )
                        .fill(if active {
                            theme::accent_soft()
                        } else {
                            theme::extreme()
                        })
                        .rounding(7.0);
                        if ui.add_enabled(!snapshot.busy, btn).clicked() {
                            actions.push(LiveAction::Quality(quality.definition.clone()));
                        }
                    }
                    if snapshot.busy {
                        ui.spinner();
                        ui.label(RichText::new("切换中…").size(10.0).color(theme::amber()));
                    }
                });
            }

            ui.add_space(5.0);
            let foot = snapshot
                .route_note
                .as_deref()
                .unwrap_or("目录与鉴权适配自 MIT 许可的 ysp-live · 仅展示官方免费频道 · 不代理视频、不绕过会员或 DRM");
            ui.label(RichText::new(foot).size(9.6).color(theme::faint()));
        });
}

fn volume_controls(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    actions: &mut Vec<LiveAction>,
    slider_w: f32,
) {
    ui.label(
        RichText::new(format!("{:.0}%", snapshot.volume))
            .size(10.0)
            .color(theme::faint()),
    );
    let mut volume = snapshot.volume as f32;
    if ui
        .add_sized(
            egui::vec2(slider_w, 18.0),
            egui::Slider::new(&mut volume, 0.0..=100.0)
                .show_value(false)
                .trailing_fill(true),
        )
        .changed()
    {
        actions.push(LiveAction::Volume(volume.round() as u32));
    }
    let mute_label = if snapshot.muted { "取消静音" } else { "静音" };
    if ui_kit::small_button(ui, mute_label).clicked() {
        actions.push(LiveAction::ToggleMute);
    }
}

fn channel_drawer(
    ui: &mut egui::Ui,
    snapshot: &LiveSnapshot,
    channels: &[Channel],
    state: &mut LiveUiState,
    actions: &mut Vec<LiveAction>,
    max_height: f32,
) {
    let m = theme::material(theme::GlassLevel::Card);
    egui::Frame::none()
        .fill(m.fill_bottom)
        .stroke(Stroke::new(1.0_f32, m.stroke))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::symmetric(12.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let free_count = channels.iter().filter(|c| !c.requires_membership()).count();
            ui.horizontal(|ui| {
                ui_kit::card_title(ui, "频道");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui_kit::badge(
                        ui,
                        &format!("免费 {free_count}"),
                        theme::mint_soft(),
                        theme::mint(),
                    );
                });
            });
            ui.add_space(8.0);
            if let Some(index) = ui_kit::segmented(ui, &LiveFilter::LABELS, state.filter.index()) {
                state.filter = LiveFilter::from_index(index);
            }
            ui.add_space(7.0);
            search_box(ui, &mut state.query);
            ui.add_space(8.0);

            let shown = visible_channels(channels, state.filter, &state.query);
            if shown.is_empty() {
                ui.label(
                    RichText::new("没有匹配的免费频道")
                        .size(10.5)
                        .color(theme::subtext()),
                );
                return;
            }

            let list_h = (max_height - 132.0).max(160.0);
            egui::ScrollArea::vertical()
                .id_salt("live_channel_drawer_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_w = ui.available_width();
                    for channel in shown {
                        let playing = snapshot.channel.as_ref().is_some_and(|cur| {
                            cur.pid == channel.pid && snapshot.active()
                        });
                        let selected =
                            state.selected_pid.as_deref() == Some(channel.pid.as_str());
                        let resp = channel_row(ui, channel, selected, playing, row_w);
                        if resp.clicked() {
                            state.selected_pid = Some(channel.pid.clone());
                            if snapshot.active() {
                                actions.push(LiveAction::Switch(channel.pid.clone()));
                            } else {
                                actions.push(LiveAction::Play(channel.pid.clone()));
                            }
                        }
                        ui.add_space(4.0);
                    }
                });
        });
}

fn channel_row(
    ui: &mut egui::Ui,
    channel: &Channel,
    selected: bool,
    playing: bool,
    width: f32,
) -> egui::Response {
    let height = 42.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let fill = if playing || selected {
        theme::accent_soft()
    } else if resp.hovered() {
        theme::extreme()
    } else {
        ui_kit::with_alpha(theme::extreme(), 110)
    };
    ui.painter().rect_filled(rect, Rounding::same(8.0), fill);
    if playing || selected {
        ui.painter().rect_stroke(
            rect,
            Rounding::same(8.0),
            Stroke::new(1.1_f32, theme::accent()),
        );
    }

    ui.painter().text(
        egui::pos2(rect.left() + 10.0, rect.center().y - 6.5),
        Align2::LEFT_CENTER,
        &channel.name,
        egui::FontId::proportional(11.6),
        if playing || selected {
            theme::accent()
        } else {
            theme::text()
        },
    );
    let sub = if channel.is_4k {
        format!("{} · 4K · 免费", channel.kind.label())
    } else {
        format!("{} · 免费", channel.kind.label())
    };
    ui.painter().text(
        egui::pos2(rect.left() + 10.0, rect.center().y + 8.5),
        Align2::LEFT_CENTER,
        sub,
        egui::FontId::proportional(8.8),
        theme::faint(),
    );

    if playing {
        let galley = ui.painter().layout_no_wrap(
            "LIVE".to_string(),
            egui::FontId::proportional(8.2),
            Color32::WHITE,
        );
        let size = Vec2::new(galley.size().x + 10.0, 16.0);
        let badge = Rect::from_min_size(
            egui::pos2(rect.right() - size.x - 8.0, rect.center().y - 8.0),
            size,
        );
        ui.painter()
            .rect_filled(badge, Rounding::same(7.0), theme::danger());
        ui.painter().galley(
            egui::pos2(
                badge.center().x - galley.size().x * 0.5,
                badge.center().y - galley.size().y * 0.5,
            ),
            galley,
            Color32::WHITE,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn selected_channel<'a>(channels: &'a [Channel], state: &LiveUiState) -> Option<&'a Channel> {
    state
        .selected_pid
        .as_deref()
        .and_then(|pid| channels.iter().find(|c| c.pid == pid))
        .or_else(|| channels.iter().find(|c| !c.requires_membership()))
}

fn visible_channels<'a>(
    channels: &'a [Channel],
    filter: LiveFilter,
    query: &str,
) -> Vec<&'a Channel> {
    let query = query.trim().to_lowercase();
    channels
        .iter()
        .filter(|channel| !channel.requires_membership())
        .filter(|channel| match filter {
            LiveFilter::All => true,
            LiveFilter::Cctv => channel.kind == ChannelKind::Cctv,
            LiveFilter::Satellite => channel.kind == ChannelKind::Satellite,
            LiveFilter::Guangdong => channel.kind == ChannelKind::Guangdong,
            LiveFilter::Phoenix => channel.kind == ChannelKind::Phoenix,
        })
        .filter(|channel| {
            query.is_empty()
                || channel.name.to_lowercase().contains(&query)
                || channel.kind.label().contains(&query)
        })
        .collect()
}

fn adjacent_channel<'a>(
    channels: &'a [Channel],
    current_pid: &str,
    step: i32,
) -> Option<&'a Channel> {
    let free = channels
        .iter()
        .filter(|channel| !channel.requires_membership())
        .collect::<Vec<_>>();
    if free.is_empty() {
        return None;
    }
    let index = free
        .iter()
        .position(|channel| channel.pid == current_pid)
        .unwrap_or(0);
    let len = free.len() as i32;
    let next = (index as i32 + step).rem_euclid(len) as usize;
    free.get(next).copied()
}

fn search_box(ui: &mut egui::Ui, text: &mut String) {
    egui::Frame::none()
        .fill(theme::extreme())
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(text)
                    .hint_text("搜索频道（如 CCTV / 卫视）…")
                    .desired_width(ui.available_width())
                    .frame(false),
            );
        });
}

fn close_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(text).size(11.0).color(theme::danger()))
        .fill(theme::danger_soft())
        .stroke(Stroke::new(1.0_f32, theme::danger()))
        .rounding(Rounding::same(8.0))
        .min_size(egui::vec2(0.0, 26.0));
    ui.add(btn)
}

fn phase_color(phase: LivePhase) -> (Color32, Color32) {
    match phase {
        LivePhase::Playing => (theme::mint_soft(), theme::mint()),
        LivePhase::Official => (theme::amber_soft(), theme::amber()),
        LivePhase::Failed => (theme::danger_soft(), theme::danger()),
        LivePhase::Authenticating | LivePhase::StartingPlayer => {
            (theme::accent_soft(), theme::accent())
        }
        LivePhase::Idle | LivePhase::Stopped => (theme::extreme(), theme::subtext()),
    }
}

fn format_elapsed(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wp_domain::domain::live::model::ChannelCatalog;

    #[test]
    fn only_free_channels_are_listed() {
        let catalog = ChannelCatalog::bundled().unwrap();
        let all = visible_channels(&catalog.channels, LiveFilter::All, "");
        assert_eq!(all.len(), 72);
        assert!(all.iter().all(|channel| !channel.requires_membership()));
    }

    #[test]
    fn kind_and_name_filters_work() {
        let catalog = ChannelCatalog::bundled().unwrap();
        let cctv = visible_channels(&catalog.channels, LiveFilter::Cctv, "cctv");
        assert!(!cctv.is_empty());
        assert!(cctv.iter().all(|channel| channel.kind == ChannelKind::Cctv));

        let satellite = visible_channels(&catalog.channels, LiveFilter::Satellite, "天津");
        assert_eq!(satellite.len(), 1);
        assert_eq!(satellite[0].name, "天津卫视");

        let gd = visible_channels(&catalog.channels, LiveFilter::Guangdong, "大湾区");
        assert_eq!(gd.len(), 2);
        assert!(gd.iter().all(|channel| channel.kind == ChannelKind::Guangdong));

        let phoenix = visible_channels(&catalog.channels, LiveFilter::Phoenix, "");
        assert_eq!(phoenix.len(), 3);
        assert!(phoenix.iter().all(|channel| channel.kind == ChannelKind::Phoenix));
    }

    #[test]
    fn missing_query_returns_empty_list() {
        let catalog = ChannelCatalog::bundled().unwrap();
        assert!(visible_channels(&catalog.channels, LiveFilter::All, "不存在的频道").is_empty());
    }

    #[test]
    fn adjacent_channels_skip_membership_and_wrap() {
        let catalog = ChannelCatalog::bundled().unwrap();
        let free = catalog
            .channels
            .iter()
            .filter(|channel| !channel.requires_membership())
            .collect::<Vec<_>>();
        let first = free.first().unwrap();
        let last = free.last().unwrap();
        assert_eq!(
            adjacent_channel(&catalog.channels, &first.pid, -1).map(|channel| channel.pid.as_str()),
            Some(last.pid.as_str())
        );
        assert_eq!(
            adjacent_channel(&catalog.channels, &last.pid, 1).map(|channel| channel.pid.as_str()),
            Some(first.pid.as_str())
        );
    }
}
