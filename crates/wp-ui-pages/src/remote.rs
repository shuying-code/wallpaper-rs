//! 远程桌面分区 UI（Aurora Desk 客户端原生集成）。
//!
//! 三个子页共用 `wp-ui-kit` 星雾玻璃视觉语言：
//! - 远程连接（`connect_ui`）：未连接时双栏连接面板，已连接时铺满式远控画布与精简工具条；
//! - 本机共享（`host_ui`）：本机 9 位会话码、密码管理、共享状态与能力说明；
//! - 远程设置（`settings_ui`）：中继 / P2P、帧率、目录与权限说明。

use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use wp_engine_remote::{
    format_session_code, human_size, parse_share_pair, RelayCheckState, RemoteCommand,
    RemoteController, RemoteControllerStatus, RemoteFileDirection, RemoteHostStatus,
    RemoteKeyEvent, RemoteMouseButton, RemoteMouseEventKind, MAX_TARGET_FPS, MIN_TARGET_FPS,
};
use wp_ui_kit::kit as ui_kit;
use wp_ui_kit::theme;

use crate::remote_input::{key_event_from_key, modifier_events, shortcut_modifier_active};

/// 远程桌面页面 UI 状态（仅保存在内存）。
#[derive(Clone, Debug)]
pub struct RemoteUiState {
    pub code_input: String,
    pub password_input: String,
    pub show_password: bool,
    pub show_share_password: bool,
    pub share_password_draft: String,
    pub share_password_error: Option<String>,
    pub show_transfers: bool,
    pub copied_hint_at: Option<Instant>,
}

impl Default for RemoteUiState {
    fn default() -> Self {
        Self {
            code_input: String::new(),
            password_input: String::new(),
            show_password: false,
            show_share_password: false,
            share_password_draft: String::new(),
            share_password_error: None,
            show_transfers: false,
            copied_hint_at: None,
        }
    }
}

/// 远程页面发出的外部动作（由 `App` 执行，如系统文件框、页面跳转、提权重启）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteAction {
    Connect { code: String, password: String },
    Disconnect,
    ToggleFullscreen,
    PickSendFile,
    PickDownloadDir,
    PickShareDir,
    OpenHostTab,
    OpenSettingsTab,
    RestartElevated,
    CopyText(String),
}

/// 渲染「远程连接」页面。已连接时使用铺满式画布布局，不依赖外层滚动。
pub fn connect_ui(
    ui: &mut egui::Ui,
    remote: &mut RemoteController,
    state: &mut RemoteUiState,
    actions: &mut Vec<RemoteAction>,
    compact: bool,
) {
    if remote.is_live() {
        live_session_ui(ui, remote, state, actions);
        return;
    }

    ui_kit::page_title(
        ui,
        "远程连接",
        "Aurora Desk · 端到端加密 · 中继与 P2P 直连双通道",
    );
    ui.add_space(12.0);

    if compact {
        connect_form_card(ui, remote, state, actions);
        ui.add_space(12.0);
        connect_info_card(ui, remote, actions);
    } else {
        let total = ui.available_width();
        let gap = 12.0;
        let lw = ((total - gap) * 0.56).max(320.0);
        let rw = (total - gap - lw).max(240.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(lw, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(lw);
                    connect_form_card(ui, remote, state, actions);
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(rw, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(rw);
                    connect_info_card(ui, remote, actions);
                },
            );
        });
    }
}

fn connect_form_card(
    ui: &mut egui::Ui,
    remote: &mut RemoteController,
    state: &mut RemoteUiState,
    actions: &mut Vec<RemoteAction>,
) {
    let connecting = remote.is_connecting();
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "连接到远端设备");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                relay_badge(ui, &remote.relay_check);
            });
        });
        ui.add_space(10.0);

        if remote.settings.relay_url.trim().is_empty() {
            ui_kit::soft_block(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("尚未配置中继服务器地址，请先前往「远程设置」填写。")
                            .size(11.0)
                            .color(theme::amber()),
                    );
                    if ui_kit::small_button(ui, "前往设置").clicked() {
                        actions.push(RemoteAction::OpenSettingsTab);
                    }
                });
            });
            ui.add_space(10.0);
        }

        ui.label(RichText::new("会话码（支持直接粘贴整段共享信息）").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        let code_resp = ui.add_sized(
            Vec2::new(ui.available_width(), 34.0),
            egui::TextEdit::singleline(&mut state.code_input)
                .hint_text("例如：123-456-789")
                .font(egui::FontId::monospace(15.0)),
        );
        // 支持把「会话码 + 密码」整段粘贴自动拆填。
        if code_resp.changed() {
            if let Some((code, password)) = parse_share_pair(&state.code_input) {
                state.code_input = code;
                state.password_input = password;
            }
        }

        ui.add_space(10.0);
        ui.label(RichText::new("连接密码").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 62.0).max(120.0);
            let edit = egui::TextEdit::singleline(&mut state.password_input)
                .hint_text("输入远端共享密码")
                .password(!state.show_password)
                .font(egui::FontId::monospace(14.0));
            ui.add_sized(Vec2::new(w, 34.0), edit);
            if ui_kit::small_button(ui, if state.show_password { "隐藏" } else { "显示" }).clicked()
            {
                state.show_password = !state.show_password;
            }
        });

        ui.add_space(12.0);
        let submit_enter = ui.input(|i| i.key_pressed(egui::Key::Enter))
            && (code_resp.has_focus() || !state.password_input.is_empty());

        ui.horizontal(|ui| {
            let label = if connecting {
                "连接中…"
            } else {
                "立即连接"
            };
            let btn = ui_kit::primary_button(ui, label, connecting);
            if (btn.clicked() || (submit_enter && !connecting))
                && !state.code_input.trim().is_empty()
                && !state.password_input.trim().is_empty()
            {
                actions.push(RemoteAction::Connect {
                    code: state.code_input.clone(),
                    password: state.password_input.clone(),
                });
            }
            if connecting {
                ui.spinner();
                if ui_kit::small_button(ui, "取消").clicked() {
                    actions.push(RemoteAction::Disconnect);
                }
            }
        });

        if connecting {
            ui.add_space(8.0);
            ui.label(
                RichText::new(remote.status.label())
                    .size(11.0)
                    .color(theme::accent()),
            );
        }
        if let Some(err) = remote.connect_error.as_deref() {
            ui.add_space(8.0);
            ui.label(RichText::new(err).size(11.0).color(theme::danger()));
        }
    });
}

fn connect_info_card(
    ui: &mut egui::Ui,
    remote: &RemoteController,
    actions: &mut Vec<RemoteAction>,
) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "连接与本机能力");
        ui.add_space(8.0);

        ui_kit::soft_block(ui, |ui| {
            ui.label(RichText::new("端到端加密传输").size(11.5).strong().color(theme::text()));
            ui.add_space(3.0);
            ui.label(
                RichText::new(
                    "会话密钥经 Noise + Argon2 握手协商，画面、键鼠、剪贴板与文件传输均在本地加密；\
                     优先尝试 P2P 直连，不可达时自动经中继转发。",
                )
                .size(10.2)
                .color(theme::subtext()),
            );
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("中继地址").size(10.5).color(theme::faint()));
            let relay_text = if remote.settings.relay_url.trim().is_empty() {
                "未配置"
            } else {
                remote.settings.relay_url.as_str()
            };
            ui.label(RichText::new(relay_text).size(10.5).color(theme::text()));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("目标帧率").size(10.5).color(theme::faint()));
            ui.label(
                RichText::new(format!("{} FPS · 原画质", remote.settings.target_fps))
                    .size(10.5)
                    .color(theme::text()),
            );
        });

        if !remote.gpus.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new("检测到的本机 GPU").size(10.5).color(theme::faint()));
            for gpu in remote.gpus.iter().take(3) {
                ui.label(RichText::new(format!("• {gpu}")).size(10.0).color(theme::subtext()));
            }
        }

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            let host_text = if remote.share_running {
                "本机共享运行中"
            } else {
                "管理本机共享"
            };
            if ui_kit::small_button(ui, host_text).clicked() {
                actions.push(RemoteAction::OpenHostTab);
            }
            if ui_kit::small_button(ui, "远程设置").clicked() {
                actions.push(RemoteAction::OpenSettingsTab);
            }
        });
    });
}

fn live_session_ui(
    ui: &mut egui::Ui,
    remote: &mut RemoteController,
    state: &mut RemoteUiState,
    actions: &mut Vec<RemoteAction>,
) {
    let fullscreen = remote.fullscreen;
    let host_label = match &remote.status {
        RemoteControllerStatus::Connected { host, os, .. } => format!("{host} · {os}"),
        other => other.label(),
    };
    let p2p_active = remote.transport.as_ref().is_some_and(|t| t.p2p_active);

    // 顶部精简控制栏
    egui::Frame::none()
        .fill(theme::material(theme::GlassLevel::Card).fill_bottom)
        .stroke(Stroke::new(1.0_f32, theme::border()))
        .rounding(Rounding::same(if fullscreen { 0.0 } else { 10.0 }))
        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui_kit::status_pill(ui, if p2p_active { "P2P 直连" } else { "中继连接" }, if p2p_active { theme::mint() } else { theme::accent() });
                ui.label(RichText::new(host_label).size(11.5).strong().color(theme::text()));
                if remote.view.fps_estimate > 0.1 {
                    ui_kit::badge(
                        ui,
                        &format!("{:.0} FPS", remote.view.fps_estimate),
                        theme::extreme(),
                        theme::subtext(),
                    );
                }
                if let Some(ms) = remote.view.latency_ms {
                    ui_kit::badge(ui, &format!("{ms} ms"), theme::extreme(), theme::subtext());
                }
                if remote.view.bandwidth_kbps > 1.0 {
                    let bw = if remote.view.bandwidth_kbps >= 1000.0 {
                        format!("{:.1} Mbps", remote.view.bandwidth_kbps / 1000.0)
                    } else {
                        format!("{:.0} Kbps", remote.view.bandwidth_kbps)
                    };
                    ui_kit::badge(ui, &bw, theme::extreme(), theme::subtext());
                }

                if remote.view.remote_monitors.len() > 1 {
                    for (idx, m) in remote.view.remote_monitors.clone().iter().enumerate() {
                        let active = remote.view.command_monitor == m.id;
                        let label = format!("屏{} {}×{}", idx + 1, m.width, m.height);
                        let btn = egui::Button::new(RichText::new(label).size(10.0).color(if active {
                            theme::accent()
                        } else {
                            theme::subtext()
                        }))
                        .fill(if active {
                            theme::accent_soft()
                        } else {
                            theme::extreme()
                        })
                        .rounding(6.0);
                        if ui.add(btn).clicked() {
                            remote.select_monitor(m.id);
                        }
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui_kit::small_button(ui, "断开").clicked() {
                        actions.push(RemoteAction::Disconnect);
                    }
                    if ui_kit::small_button(ui, if fullscreen { "退出全屏" } else { "全屏" }).clicked()
                    {
                        actions.push(RemoteAction::ToggleFullscreen);
                    }
                    if ui_kit::small_button(ui, "Ctrl+Alt+Del").clicked() {
                        remote.send_ctrl_alt_del();
                    }
                    if ui_kit::small_button(ui, "关键帧").clicked() {
                        remote.request_keyframe();
                    }
                    let offer_count = remote.file_offers.len();
                    let tr_label = if offer_count > 0 {
                        format!("传输 ({offer_count})")
                    } else {
                        "传输".into()
                    };
                    if ui_kit::small_button(ui, &tr_label).clicked() {
                        state.show_transfers = !state.show_transfers;
                    }
                    if ui_kit::small_button(ui, "发文件").clicked() {
                        actions.push(RemoteAction::PickSendFile);
                    }
                });
            });
        });

    if remote.view.secure_desktop {
        ui.add_space(4.0);
        let color = if remote.view.secure_interactive {
            theme::mint()
        } else {
            theme::amber()
        };
        let msg = if remote.view.secure_reason.is_empty() {
            if remote.view.secure_interactive {
                "当前处于 Windows 安全桌面，键鼠与画面可正常交互。"
            } else {
                "远端处于 Windows 安全桌面（UAC / 锁屏），暂不可交互。"
            }
        } else {
            remote.view.secure_reason.as_str()
        };
        ui.label(RichText::new(msg).size(10.5).color(color));
    }

    // 待接收文件或传输列表
    if !remote.file_offers.is_empty() || state.show_transfers {
        ui.add_space(4.0);
        transfers_panel(ui, remote);
    }

    // 通知条
    if let Some(last) = remote.notices.last() {
        ui.add_space(3.0);
        ui.label(RichText::new(&last.text).size(10.2).color(last.color));
    }

    ui.add_space(6.0);

    // 主远控画布
    let avail = ui.available_size();
    let canvas_size = Vec2::new(avail.x.max(200.0), avail.y.max(160.0));
    let (canvas_rect, resp) = ui.allocate_exact_size(canvas_size, Sense::click_and_drag());
    ui.painter()
        .rect_filled(canvas_rect, Rounding::same(if fullscreen { 0.0 } else { 10.0 }), Color32::from_rgb(10, 12, 18));

    let mut image_rect = None;
    if let Some(tex) = remote.view.texture.as_ref() {
        let src = tex.size_vec2();
        if src.x > 0.0 && src.y > 0.0 {
            let scale = (canvas_rect.width() / src.x).min(canvas_rect.height() / src.y);
            let draw_size = src * scale;
            let rect = Rect::from_center_size(canvas_rect.center(), draw_size);
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            image_rect = Some(rect);
        }
    } else {
        ui.painter().text(
            canvas_rect.center(),
            egui::Align2::CENTER_CENTER,
            "正在等待远端画面…",
            egui::FontId::proportional(14.0),
            Color32::from_rgba_unmultiplied(220, 230, 245, 190),
        );
    }

    if let Some(rect) = image_rect {
        paint_remote_cursor(ui, remote, rect);
        handle_remote_input(ui, remote, rect, &resp);
    }
}

fn transfers_panel(ui: &mut egui::Ui, remote: &mut RemoteController) {
    ui_kit::soft_block(ui, |ui| {
        if !remote.file_offers.is_empty() {
            let offers = remote.file_offers.clone();
            for offer in offers {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "收到文件：{}（{}）",
                            offer.name,
                            human_size(offer.size)
                        ))
                        .size(10.5)
                        .color(theme::text()),
                    );
                    if ui_kit::small_button(ui, "接受").clicked() {
                        remote.accept_file_offer(offer.transfer_id);
                    }
                    if ui_kit::small_button(ui, "拒绝").clicked() {
                        remote.reject_file_offer(offer.transfer_id);
                    }
                });
            }
        }
        if remote.file_transfers.is_empty() {
            if remote.file_offers.is_empty() {
                ui.label(RichText::new("暂无文件传输记录").size(10.0).color(theme::faint()));
            }
        } else {
            for t in remote.file_transfers.iter().rev().take(6) {
                let dir = match t.direction {
                    RemoteFileDirection::Upload => "发送",
                    RemoteFileDirection::Download => "接收",
                };
                let pct = if t.total > 0 {
                    ((t.transferred as f64 / t.total as f64) * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                ui.label(
                    RichText::new(format!("[{dir}] {} · {} ({pct:.0}%)", t.name, t.status))
                        .size(10.0)
                        .color(theme::subtext()),
                );
            }
        }
    });
}

fn paint_remote_cursor(ui: &egui::Ui, remote: &mut RemoteController, image_rect: Rect) {
    let Some(cursor) = remote.view.cursor else {
        return;
    };
    if !cursor.visible {
        return;
    }
    let mon_id = remote.view.displayed_monitor.unwrap_or(remote.view.command_monitor);
    if cursor.monitor_id != mon_id {
        return;
    }
    let (phys_w, phys_h) = remote
        .view
        .remote_monitors
        .iter()
        .find(|m| m.id == mon_id)
        .map(|m| (m.width.max(1) as f32, m.height.max(1) as f32))
        .unwrap_or_else(|| (remote.view.size[0].max(1) as f32, remote.view.size[1].max(1) as f32));
    let nx = (cursor.x as f32 / phys_w).clamp(0.0, 1.0);
    let ny = (cursor.y as f32 / phys_h).clamp(0.0, 1.0);
    let pos = Pos2::new(
        image_rect.left() + nx * image_rect.width(),
        image_rect.top() + ny * image_rect.height(),
    );

    if let Some(sprite) = remote.view.cursor_shapes.get_mut(&cursor.hash) {
        let tex = sprite.texture.get_or_insert_with(|| {
            let img = egui::ColorImage::from_rgba_unmultiplied(
                [sprite.width as usize, sprite.height as usize],
                &sprite.rgba,
            );
            ui.ctx()
                .load_texture(format!("remote-cur-{}", cursor.hash), img, egui::TextureOptions::LINEAR)
        });
        let sx = image_rect.width() / phys_w;
        let sy = image_rect.height() / phys_h;
        let size = Vec2::new(sprite.width as f32 * sx, sprite.height as f32 * sy);
        let top_left = Pos2::new(
            pos.x - sprite.hotspot_x as f32 * sx,
            pos.y - sprite.hotspot_y as f32 * sy,
        );
        let rect = Rect::from_min_size(top_left, size);
        ui.painter().image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        // 简约白色箭头回退光标
        let pts = vec![
            pos,
            pos + Vec2::new(0.0, 14.0),
            pos + Vec2::new(4.0, 10.5),
            pos + Vec2::new(10.0, 10.5),
        ];
        ui.painter()
            .add(egui::Shape::convex_polygon(pts, Color32::WHITE, Stroke::new(1.0_f32, Color32::BLACK)));
    }
}

fn handle_remote_input(
    ui: &egui::Ui,
    remote: &mut RemoteController,
    image_rect: Rect,
    resp: &egui::Response,
) {
    let ctx = ui.ctx();
    let monitor_id = remote
        .view
        .displayed_monitor
        .unwrap_or(remote.view.command_monitor);

    let (pointer_pos, events, modifiers, raw_wheel) = ctx.input(|i| {
        (
            i.pointer.hover_pos().or_else(|| i.pointer.latest_pos()),
            i.events.clone(),
            i.modifiers,
            i.smooth_scroll_delta,
        )
    });

    let inside = pointer_pos.is_some_and(|p| image_rect.contains(p));
    let active = inside || resp.has_focus() || resp.dragged();

    if let Some(pos) = pointer_pos.filter(|p| image_rect.contains(*p)) {
        let nx = ((pos.x - image_rect.left()) / image_rect.width()).clamp(0.0, 1.0) as f64;
        let ny = ((pos.y - image_rect.top()) / image_rect.height()).clamp(0.0, 1.0) as f64;
        let moved = remote
            .last_pointer_sent
            .is_none_or(|(m, x, y)| m != monitor_id || (x - nx).abs() > 0.0005 || (y - ny).abs() > 0.0005);
        let throttled_ok = remote
            .last_pointer_sent_at
            .is_none_or(|at| at.elapsed() >= Duration::from_millis(8));
        if moved && throttled_ok {
            remote.last_pointer_sent = Some((monitor_id, nx, ny));
            remote.last_pointer_sent_at = Some(Instant::now());
            let _ = remote.send_command(RemoteCommand::PointerMove {
                monitor_id,
                x: nx,
                y: ny,
            });
        }
    }

    if !active {
        return;
    }

    // 同步修饰键变化
    for ev in modifier_events(remote.last_modifiers, modifiers) {
        let _ = remote.send_command(RemoteCommand::Key(ev));
    }
    remote.last_modifiers = modifiers;

    for event in events {
        match event {
            egui::Event::PointerButton {
                pos,
                button,
                pressed,
                ..
            } => {
                if !image_rect.contains(pos) && pressed {
                    continue;
                }
                let mapped = match button {
                    egui::PointerButton::Primary => Some((0usize, RemoteMouseButton::Left)),
                    egui::PointerButton::Secondary => Some((1usize, RemoteMouseButton::Right)),
                    egui::PointerButton::Middle => Some((2usize, RemoteMouseButton::Middle)),
                    _ => None,
                };
                if let Some((idx, mb)) = mapped {
                    if remote.pressed_mouse[idx] != pressed {
                        remote.pressed_mouse[idx] = pressed;
                        let nx = ((pos.x - image_rect.left()) / image_rect.width()).clamp(0.0, 1.0) as f64;
                        let ny = ((pos.y - image_rect.top()) / image_rect.height()).clamp(0.0, 1.0) as f64;
                        let action = if pressed {
                            RemoteMouseEventKind::Down
                        } else {
                            RemoteMouseEventKind::Up
                        };
                        let _ = remote.send_command(RemoteCommand::MouseButtonAt {
                            monitor_id,
                            x: nx,
                            y: ny,
                            button: mb,
                            action,
                        });
                    }
                }
            }
            egui::Event::Key {
                key,
                pressed,
                repeat,
                modifiers: ev_mods,
                ..
            } => {
                if repeat && pressed {
                    continue;
                }
                if let Some(kev) = key_event_from_key(key, pressed, ev_mods) {
                    let _ = remote.send_command(RemoteCommand::Key(kev));
                }
            }
            egui::Event::Text(text) => {
                if !shortcut_modifier_active(modifiers) && !text.is_empty() {
                    let _ = remote.send_command(RemoteCommand::Key(RemoteKeyEvent::Text { text }));
                }
            }
            _ => {}
        }
    }

    if inside && (raw_wheel.x.abs() > 0.5 || raw_wheel.y.abs() > 0.5) {
        let _ = remote.send_command(RemoteCommand::Wheel {
            horizontal: (raw_wheel.x * 2.0).round() as i32,
            vertical: (raw_wheel.y * 2.0).round() as i32,
        });
    }
}

/// 渲染「本机共享」页面。
pub fn host_ui(
    ui: &mut egui::Ui,
    remote: &mut RemoteController,
    state: &mut RemoteUiState,
    actions: &mut Vec<RemoteAction>,
    compact: bool,
) {
    ui_kit::page_title(ui, "本机共享", "允许其他授权设备通过会话码与密码远程控制本机");
    ui.add_space(12.0);

    if state.share_password_draft.is_empty() {
        state.share_password_draft = remote.share_password.clone();
    }

    let status_pill_info = match &remote.host_status {
        Some(RemoteHostStatus::WaitingPeer { .. }) => ("等待连接", theme::mint()),
        Some(RemoteHostStatus::Connected { .. }) => ("正在被控", theme::accent()),
        Some(RemoteHostStatus::Starting) => ("启动中", theme::amber()),
        Some(RemoteHostStatus::Locked { .. }) => ("已锁定", theme::danger()),
        Some(RemoteHostStatus::Error(_)) => ("错误", theme::danger()),
        _ if remote.share_running => ("运行中", theme::mint()),
        _ => ("未启动", theme::subtext()),
    };

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui_kit::card_title(ui, "本机共享凭据");
            ui_kit::status_pill(ui, status_pill_info.0, status_pill_info.1);
            if remote.settings.relay_url.trim().is_empty() {
                if ui_kit::small_button(ui, "先配置中继").clicked() {
                    actions.push(RemoteAction::OpenSettingsTab);
                }
            }
        });
        ui.add_space(12.0);

        ui_kit::soft_block(ui, |ui| {
            ui.label(RichText::new("本机会话码").size(10.5).color(theme::faint()));
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format_session_code(&remote.share_code))
                        .font(egui::FontId::monospace(if compact { 24.0 } else { 30.0 }))
                        .strong()
                        .color(theme::accent()),
                );
                if ui_kit::small_button(ui, "复制会话码与密码").clicked() {
                    let pair = format!(
                        "会话码：{}\n密码：{}",
                        remote.share_code, remote.share_password
                    );
                    actions.push(RemoteAction::CopyText(pair));
                    state.copied_hint_at = Some(Instant::now());
                }
                if state
                    .copied_hint_at
                    .is_some_and(|at| at.elapsed() < Duration::from_secs(2))
                {
                    ui.label(RichText::new("已复制").size(10.5).color(theme::mint()));
                }
            });
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("共享密码").size(10.5).color(theme::subtext()));
            let shown_pw = if state.show_share_password {
                remote.share_password.clone()
            } else {
                "•".repeat(remote.share_password.chars().count().max(6))
            };
            ui.label(
                RichText::new(shown_pw)
                    .font(egui::FontId::monospace(14.0))
                    .color(theme::text()),
            );
            if ui_kit::small_button(ui, if state.show_share_password { "隐藏" } else { "显示" })
                .clicked()
            {
                state.show_share_password = !state.show_share_password;
            }
            if ui_kit::small_button(ui, "随机重置").clicked() {
                remote.regenerate_share_code();
                state.share_password_draft = remote.share_password.clone();
                state.share_password_error = None;
            }
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_sized(
                Vec2::new(200.0, 28.0),
                egui::TextEdit::singleline(&mut state.share_password_draft)
                    .hint_text("自定义密码（至少 4 位）")
                    .password(!state.show_share_password),
            );
            if ui_kit::small_button(ui, "应用密码").clicked() {
                match remote.apply_share_password(state.share_password_draft.clone()) {
                    Ok(()) => state.share_password_error = None,
                    Err(e) => state.share_password_error = Some(e),
                }
            }
        });
        if let Some(err) = state.share_password_error.as_deref() {
            ui.add_space(4.0);
            ui.label(RichText::new(err).size(10.5).color(theme::danger()));
        }

        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if remote.share_running {
                if ui_kit::small_button(ui, "停止共享").clicked() {
                    remote.stop_host();
                }
            } else if ui_kit::primary_button(ui, "启动本机共享", false).clicked() {
                remote.start_host();
            }
            let mut keep = remote.settings.keep_share_session;
            if ui.checkbox(&mut keep, "重启后保留当前会话码与密码").changed() {
                remote.set_keep_share_session(keep);
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new(&remote.share_message).size(10.5).color(theme::subtext()));
    });

    ui.add_space(12.0);
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "已启用的共享能力");
        ui.add_space(6.0);
        for (name, desc) in [
            ("画面与多显示器", "按显示器原生分辨率采集，支持硬件加速编码"),
            ("键鼠控制", "支持普通窗口键鼠注入；如需控制 UAC / 任务管理器请使用管理员启动"),
            ("剪贴板同步", "支持文本与图片双向同步"),
            ("文件传输", "支持接收配额控制与传输完成校验"),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui_kit::badge(ui, name, theme::accent_soft(), theme::accent());
                ui.label(RichText::new(desc).size(10.5).color(theme::subtext()));
            });
            ui.add_space(3.0);
        }
        ui.add_space(6.0);
        if ui_kit::small_button(ui, "以管理员权限重启（增强安全桌面控制）").clicked() {
            actions.push(RemoteAction::RestartElevated);
        }
    });
}

/// 渲染「远程设置」页面。
pub fn settings_ui(
    ui: &mut egui::Ui,
    remote: &mut RemoteController,
    actions: &mut Vec<RemoteAction>,
) {
    ui_kit::page_title(ui, "远程设置", "配置中继服务器、P2P 端点、画质帧率与文件目录");
    ui.add_space(12.0);

    let mut dirty = false;

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "网络与中继");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                relay_badge(ui, &remote.relay_check);
            });
        });
        ui.add_space(8.0);

        ui.label(RichText::new("中继服务器地址（IP、域名或 wss:// 端点）").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 92.0).max(160.0);
            if ui
                .add_sized(
                    Vec2::new(w, 30.0),
                    egui::TextEdit::singleline(&mut remote.settings.relay_url)
                        .hint_text("例如：relay.example.com 或 wss://relay.example.com/ws"),
                )
                .changed()
            {
                dirty = true;
            }
            if ui_kit::small_button(ui, "测试连接").clicked() {
                remote.save_settings();
                remote.test_relay();
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new("可选 P2P 信令端点（留空自动从中继推导）").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 30.0),
                egui::TextEdit::singleline(&mut remote.settings.p2p_server)
                    .hint_text("留空即可自动推导"),
            )
            .changed()
        {
            dirty = true;
        }
    });

    ui.add_space(12.0);
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "设备与性能");
        ui.add_space(8.0);

        ui.label(RichText::new("本机显示名称").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 30.0),
                egui::TextEdit::singleline(&mut remote.settings.display_name),
            )
            .changed()
        {
            dirty = true;
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("目标帧率").size(10.5).color(theme::subtext()));
            let mut fps = remote.settings.target_fps as f32;
            if ui
                .add_sized(
                    Vec2::new(220.0, 20.0),
                    egui::Slider::new(&mut fps, MIN_TARGET_FPS as f32..=MAX_TARGET_FPS as f32)
                        .step_by(15.0)
                        .show_value(false),
                )
                .changed()
            {
                remote.settings.target_fps = fps.round() as u8;
                dirty = true;
            }
            ui.label(
                RichText::new(format!("{} FPS", remote.settings.target_fps))
                    .size(11.0)
                    .color(theme::accent()),
            );
        });

        ui.add_space(8.0);
        if ui
            .checkbox(&mut remote.settings.auto_reconnect, "连接中断后自动重连")
            .changed()
        {
            dirty = true;
        }
        if ui
            .checkbox(&mut remote.settings.start_host_on_launch, "应用启动时自动开启本机共享")
            .changed()
        {
            dirty = true;
        }
    });

    ui.add_space(12.0);
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "文件传输");
        ui.add_space(8.0);

        ui.label(RichText::new("接收文件保存目录").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 96.0).max(160.0);
            if ui
                .add_sized(
                    Vec2::new(w, 30.0),
                    egui::TextEdit::singleline(&mut remote.settings.file_download_dir),
                )
                .changed()
            {
                dirty = true;
            }
            if ui_kit::small_button(ui, "选择目录").clicked() {
                actions.push(RemoteAction::PickDownloadDir);
            }
        });

        ui.add_space(8.0);
        ui.label(RichText::new("共享给控制端的目录（留空不主动共享）").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 96.0).max(160.0);
            if ui
                .add_sized(
                    Vec2::new(w, 30.0),
                    egui::TextEdit::singleline(&mut remote.settings.file_share_dir),
                )
                .changed()
            {
                dirty = true;
            }
            if ui_kit::small_button(ui, "选择目录").clicked() {
                actions.push(RemoteAction::PickShareDir);
            }
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("接收配额上限").size(10.5).color(theme::subtext()));
            let mut gb = remote.settings.file_receive_quota_gb as f32;
            if ui
                .add_sized(
                    Vec2::new(180.0, 20.0),
                    egui::Slider::new(&mut gb, 1.0..=256.0).show_value(false),
                )
                .changed()
            {
                remote.settings.file_receive_quota_gb = gb.round() as u32;
                dirty = true;
            }
            ui.label(
                RichText::new(format!("{} GB", remote.settings.file_receive_quota_gb))
                    .size(11.0)
                    .color(theme::text()),
            );
        });
    });

    if dirty {
        remote.save_settings();
    }
}

fn relay_badge(ui: &mut egui::Ui, state: &RelayCheckState) {
    let (fill, color) = match state {
        RelayCheckState::Connected => (theme::mint_soft(), theme::mint()),
        RelayCheckState::Checking => (theme::accent_soft(), theme::accent()),
        RelayCheckState::Failed(_) => (theme::danger_soft(), theme::danger()),
        RelayCheckState::NotConfigured => (theme::extreme(), theme::subtext()),
    };
    ui_kit::badge(ui, &state.label(), fill, color);
}
