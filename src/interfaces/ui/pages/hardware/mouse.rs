//! 达尔优 EM915 鼠标页：设备中心 / DPI / 灯效 / 性能 / 按键 / 配置。
//!
//! 页面只读后台采样快照、只改本地配置并发出「下发」动作；所有 HID IO 都在
//! `crate::application::service::hardware::mouse` 的后台线程里执行。未连接时仍可查看与保存本地配置，
//! 但所有下发按钮禁用，并显示真实失败原因。

use super::HwCtx;
use crate::application::service::hardware::mouse::{
    binding_label, lighting_packet, lighting_slider_text, lighting_ui_state, report_rate_label,
    snap_dpi, MouseSnapshot, MOUSE_ACTION_GROUPS, SINGLE_KEYS,
};
use crate::infrastructure::config::{MouseCfg, MouseProfileCfg};
use crate::interfaces::ui::pages::PageAction;
use crate::interfaces::ui::{kit as ui_kit, theme};
use eframe::egui;
use egui::{Align, Color32, Layout, RichText, Rounding, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
enum MousePage {
    Dpi,
    Lighting,
    Performance,
    Keys,
    Profile,
}

impl MousePage {
    const ALL: [MousePage; 5] = [
        MousePage::Dpi,
        MousePage::Lighting,
        MousePage::Performance,
        MousePage::Keys,
        MousePage::Profile,
    ];

    fn id(self) -> &'static str {
        match self {
            MousePage::Dpi => "dpi",
            MousePage::Lighting => "lighting",
            MousePage::Performance => "performance",
            MousePage::Keys => "keys",
            MousePage::Profile => "profile",
        }
    }

    fn label(self) -> &'static str {
        match self {
            MousePage::Dpi => "DPI",
            MousePage::Lighting => "灯效",
            MousePage::Performance => "性能",
            MousePage::Keys => "按键",
            MousePage::Profile => "配置",
        }
    }

    fn from_cfg(s: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|p| p.id() == s)
            .unwrap_or(MousePage::Dpi)
    }
}

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    ensure_mouse_vectors(ctx.cfg);
    let snap = ctx.view.mouse.clone();
    let ready = snap.health_ok();
    ui.add_space(2.0);
    ui_kit::page_title(
        ui,
        "鼠标",
        &format!(
            "达尔优 EM915 · HID 私有协议 · {}",
            if ready {
                format!("HID {}", snap.hid_version)
            } else {
                "未连接".to_string()
            }
        ),
    );
    ui.add_space(12.0);

    device_center(ctx, ui);
    ui.add_space(12.0);

    if !ready {
        let note = ctx
            .view
            .mouse_note()
            .unwrap_or_else(|| "尚未读到 EM915 鼠标。".to_string());
        if ui_kit::notice_card(ui, theme::amber(), "鼠标不可用", &note, Some("重新检测")) {
            ctx.actions.push(PageAction::RefreshHardware);
        }
        ui.add_space(12.0);
    }

    let mut page = MousePage::from_cfg(&ctx.cfg.mouse.page);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for p in MousePage::ALL {
            let selected = p == page;
            let text = RichText::new(p.label())
                .size(11.5)
                .strong()
                .color(if selected {
                    theme::accent()
                } else {
                    theme::subtext()
                });
            let btn = egui::Button::new(text)
                .fill(if selected {
                    theme::accent_soft()
                } else {
                    theme::extreme()
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        theme::accent()
                    } else {
                        theme::border()
                    },
                ))
                .rounding(Rounding::same(8.0))
                .min_size(Vec2::new(0.0, 28.0));
            if ui.add(btn).clicked() && !selected {
                page = p;
                ctx.cfg.mouse.page = p.id().to_string();
            }
        }
    });
    ui.add_space(12.0);

    match page {
        MousePage::Dpi => dpi_tab(ctx, ui),
        MousePage::Lighting => lighting_tab(ctx, ui),
        MousePage::Performance => performance_tab(ctx, ui),
        MousePage::Keys => keys_tab(ctx, ui),
        MousePage::Profile => profile_tab(ctx, ui),
    }

    ui.add_space(10.0);
    ui.label(
        RichText::new(
            "鼠标控制使用 EM915 私有 HID 协议（UsagePage FF00）；只实现本机实测确认的命令。\
             宏 / 压枪管理 / 刷机尚未接入；恢复出厂设置在「配置 → 设备信息与维护」中提供。",
        )
        .size(9.5)
        .color(theme::faint()),
    );
}

fn ensure_mouse_vectors(cfg: &mut crate::infrastructure::config::ArmouryCfg) {
    let defaults = MouseCfg::default();
    if cfg.mouse.dpi.len() < 8 {
        for value in defaults.dpi.iter().skip(cfg.mouse.dpi.len()) {
            cfg.mouse.dpi.push(*value);
        }
    }
    if cfg.mouse.dpi_enabled.len() < 8 {
        for value in defaults
            .dpi_enabled
            .iter()
            .skip(cfg.mouse.dpi_enabled.len())
        {
            cfg.mouse.dpi_enabled.push(*value);
        }
    }
    if cfg.mouse.colors.len() < 6 {
        for value in defaults.colors.iter().skip(cfg.mouse.colors.len()) {
            cfg.mouse.colors.push(value.clone());
        }
    }
    if cfg.mouse.matrix.len() < 16 {
        for value in defaults.matrix.iter().skip(cfg.mouse.matrix.len()) {
            cfg.mouse.matrix.push(*value);
        }
    }
}

// ---- device center ---------------------------------------------------------

fn device_center(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.mouse.clone();
    let ready = snap.health_ok();
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "设备中心");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui_kit::small_button(ui, "刷新").clicked() {
                    ctx.actions.push(PageAction::RefreshHardware);
                }
                ui_kit::badge(
                    ui,
                    if ready { "已连接" } else { "离线" },
                    if ready {
                        theme::mint_soft()
                    } else {
                        theme::amber_soft()
                    },
                    if ready { theme::mint() } else { theme::amber() },
                );
            });
        });
        ui.add_space(8.0);
        if ctx.compact {
            mouse_preview(ui, &snap, &ctx.cfg.mouse, 170.0);
            ui.add_space(8.0);
            device_info(ui, &snap);
        } else {
            let total = ui.available_width();
            let gap = 18.0;
            let lw = ((total - gap) * 0.46).max(260.0);
            let rw = (total - gap - lw).max(280.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(lw, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(lw);
                        mouse_preview(ui, &snap, &ctx.cfg.mouse, 220.0);
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(rw, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(rw);
                        device_info(ui, &snap);
                    },
                );
            });
        }
    });
}

fn mouse_preview(ui: &mut egui::Ui, snap: &MouseSnapshot, cfg: &MouseCfg, height: f32) {
    let width = ui.available_width().min(320.0).max(210.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let body_h = height * 0.82;
    let body_w = (body_h * 0.46).min(width * 0.52);
    let body = egui::Rect::from_center_size(
        rect.center() + Vec2::new(0.0, -height * 0.01),
        Vec2::new(body_w, body_h),
    );
    let radius = body_w * 0.45;
    painter.rect_filled(body, Rounding::same(radius), theme::surface());
    painter.rect_stroke(
        body,
        Rounding::same(radius),
        Stroke::new(1.4_f32, theme::border2()),
    );
    // 左右键分缝与滚轮。
    let split_top = body.top() + body_h * 0.04;
    let split_bottom = body.top() + body_h * 0.36;
    painter.line_segment(
        [
            egui::pos2(body.center().x, split_top),
            egui::pos2(body.center().x, split_bottom),
        ],
        Stroke::new(1.0_f32, theme::border2()),
    );
    let wheel = egui::Rect::from_center_size(
        egui::pos2(body.center().x, body.top() + body_h * 0.24),
        Vec2::new(body_w * 0.12, body_h * 0.13),
    );
    painter.rect_filled(wheel, Rounding::same(3.0), theme::extreme());
    painter.rect_stroke(
        wheel,
        Rounding::same(3.0),
        Stroke::new(1.0_f32, theme::border2()),
    );
    // 侧键。
    for i in 0..2 {
        let y = body.top() + body_h * (0.32 + i as f32 * 0.07);
        painter.rect_filled(
            egui::Rect::from_center_size(
                egui::pos2(body.left() + 2.0, y),
                Vec2::new(4.0, body_h * 0.05),
            ),
            Rounding::same(2.0),
            theme::border2(),
        );
    }
    // 灯带：用当前灯效颜色画一条发光条；常亮 0% 即关灯，预览保持熄灭。
    let off = cfg.lighting_mode == 1 && cfg.lighting_slider.min(4) == 0;
    let glow = if cfg.colors.is_empty() {
        theme::accent()
    } else {
        let rgb = cfg.color_rgb(0);
        Color32::from_rgb(rgb[0], rgb[1], rgb[2])
    };
    let strip_top = body.top() + body_h * 0.44;
    let strip_bottom = body.top() + body_h * 0.78;
    if !off {
        painter.line_segment(
            [
                egui::pos2(body.center().x, strip_top),
                egui::pos2(body.center().x, strip_bottom),
            ],
            Stroke::new(10.0_f32, ui_kit::with_alpha(glow, 22)),
        );
        painter.line_segment(
            [
                egui::pos2(body.center().x, strip_top),
                egui::pos2(body.center().x, strip_bottom),
            ],
            Stroke::new(3.5_f32, glow),
        );
    }
    // 官方 7 个可编程位置的编号。
    let labels = if snap.matrix.is_empty() {
        cfg.matrix16().into_iter().take(7).collect::<Vec<_>>()
    } else {
        snap.keys7()
    };
    let points = [
        egui::pos2(body.left() + body_w * 0.28, body.top() + body_h * 0.18),
        egui::pos2(body.right() - body_w * 0.28, body.top() + body_h * 0.18),
        egui::pos2(body.right() + body_w * 0.28, body.top() + body_h * 0.42),
        egui::pos2(body.left() - body_w * 0.28, body.top() + body_h * 0.44),
        egui::pos2(body.left() - body_w * 0.28, body.top() + body_h * 0.70),
        egui::pos2(body.right() + body_w * 0.28, body.top() + body_h * 0.64),
        egui::pos2(body.right() + body_w * 0.28, body.top() + body_h * 0.82),
    ];
    for (i, p) in points.iter().enumerate() {
        painter.circle_filled(*p, 9.0, theme::card());
        painter.circle_stroke(*p, 9.0, Stroke::new(1.2_f32, theme::accent()));
        painter.text(
            *p,
            egui::Align2::CENTER_CENTER,
            format!("{}", i + 1),
            egui::FontId::proportional(9.5),
            theme::accent(),
        );
        let label = labels
            .get(i)
            .map(binding_label)
            .unwrap_or_else(|| "—".to_string());
        let x = if p.x < body.center().x {
            p.x - 10.0
        } else {
            p.x + 10.0
        };
        painter.text(
            egui::pos2(x, p.y + 12.0),
            if p.x < body.center().x {
                egui::Align2::RIGHT_TOP
            } else {
                egui::Align2::LEFT_TOP
            },
            label,
            egui::FontId::proportional(8.0),
            theme::faint(),
        );
    }
}

fn device_info(ui: &mut egui::Ui, snap: &MouseSnapshot) {
    let ready = snap.health_ok();
    ui.horizontal(|ui| {
        ui_kit::status_pill(
            ui,
            if ready { "在线" } else { "未连接" },
            if ready { theme::mint() } else { theme::amber() },
        );
        ui_kit::badge(ui, "USB 有线", theme::extreme(), theme::subtext());
        if ready {
            ui_kit::badge(ui, "6 档 DPI", theme::accent_soft(), theme::accent());
        }
    });
    ui.add_space(6.0);
    ui.label(
        RichText::new(if snap.name.is_empty() {
            "USB Gaming Mouse"
        } else {
            &snap.name
        })
        .size(17.0)
        .strong()
        .color(theme::text()),
    );
    ui.label(
        RichText::new("达尔优 EM915 · 可编程 7 键 · RGB 灯效")
            .size(10.0)
            .color(theme::faint()),
    );
    ui.add_space(8.0);
    ui_kit::soft_block(ui, |ui| {
        let vid_pid = if ready && snap.vid != 0 && snap.pid != 0 {
            format!("{:04X} / {:04X}", snap.vid, snap.pid)
        } else {
            "n/a".to_string()
        };
        ui_kit::kv_row(
            ui,
            "HID 版本",
            if ready && !snap.hid_version.is_empty() {
                &snap.hid_version
            } else {
                "n/a"
            },
            theme::subtext(),
        );
        ui_kit::kv_row(ui, "VID / PID", &vid_pid, theme::subtext());
        let profile_text = if ready {
            format!("配置 {}", snap.profile.max(1))
        } else {
            "n/a".to_string()
        };
        ui_kit::kv_row(ui, "设备配置", &profile_text, theme::subtext());
        ui_kit::kv_row(
            ui,
            "回报率",
            if ready {
                report_rate_label(snap.report_rate)
            } else {
                "n/a"
            },
            theme::subtext(),
        );
        let dpi_stage_text = if ready {
            format!("{}", snap.current_dpi_stage.max(1))
        } else {
            "n/a".to_string()
        };
        ui_kit::kv_row(ui, "当前 DPI 档位", &dpi_stage_text, theme::subtext());
        ui_kit::kv_row(
            ui,
            "采样",
            &match snap.sampled {
                Some(t) => format!("{:.1} 秒前", t.elapsed().as_secs_f32()),
                None => "尚未采样".to_string(),
            },
            theme::faint(),
        );
    });
    if let Some(err) = snap.error.as_ref() {
        ui.add_space(6.0);
        ui.label(RichText::new(err).size(9.0).color(theme::danger()));
    }
}

// ---- DPI -------------------------------------------------------------------

fn dpi_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.mouse.clone();
    let ready = snap.health_ok();
    let mut apply = false;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "DPI 设置");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if dpi_dirty(&snap, &ctx.cfg.mouse) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        ui.label(
            RichText::new(
                "6 个档位与官方 DPI 滑杆一致；DPI+ / DPI- 按键在设备上循环已启用的档位。\
                 每档颜色用于指示当前档位。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(10.0);
        egui::Grid::new("mouse_dpi_grid")
            .num_columns(4)
            .spacing([14.0, 9.0])
            .show(ui, |ui| {
                ui.label(RichText::new("档位").size(10.0).color(theme::faint()));
                ui.label(RichText::new("DPI").size(10.0).color(theme::faint()));
                ui.label(RichText::new("启用").size(10.0).color(theme::faint()));
                ui.label(RichText::new("颜色").size(10.0).color(theme::faint()));
                ui.end_row();
                for i in 0..6 {
                    ui.label(
                        RichText::new(format!("DPI {}", i + 1))
                            .size(11.0)
                            .strong()
                            .color(theme::text()),
                    );
                    let mut value = ctx.cfg.mouse.dpi[i] as f32;
                    let resp = ui.add_sized(
                        [210.0, 18.0],
                        egui::Slider::new(&mut value, 100.0..=9800.0)
                            .step_by(100.0)
                            .suffix(" DPI")
                            .show_value(true),
                    );
                    if resp.changed() {
                        ctx.cfg.mouse.dpi[i] = snap_dpi(value.round() as u16);
                    }
                    let mut enabled = ctx.cfg.mouse.dpi_enabled[i];
                    if ui_kit::switch(ui, &mut enabled).changed() {
                        ctx.cfg.mouse.dpi_enabled[i] = enabled;
                    }
                    let mut rgb = ctx.cfg.mouse.color_rgb(i);
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        ctx.cfg.mouse.colors[i] =
                            ui_kit::to_hex(Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                    }
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
        if let Some(d) = snap.dpi.iter().take(6).next() {
            let device = (0..6)
                .map(|i| {
                    if snap.dpi_enabled[i] {
                        format!("{}", snap.dpi[i])
                    } else {
                        "关".to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(" / ");
            let _ = d;
            ui.label(
                RichText::new(format!(
                    "设备读数：{device} · 当前档位 {}",
                    snap.current_dpi_stage.max(1)
                ))
                .size(9.5)
                .color(theme::faint()),
            );
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can = ready && !ctx.mouse_applying;
            if ui
                .add_enabled_ui(can, |ui| {
                    ui_kit::primary_button(ui, "应用 DPI 与颜色", false)
                })
                .inner
                .clicked()
            {
                apply = true;
            }
            if ctx.mouse_applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint()));
            }
        });
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    if apply {
        ctx.actions.push(PageAction::ApplyMouseDpi);
    }
}

fn dpi_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool {
    if !snap.health_ok() {
        return true;
    }
    let dpi = cfg.dpi8();
    let enabled = cfg.dpi_enabled8();
    for i in 0..8 {
        if enabled[i] != snap.dpi_enabled[i] {
            return true;
        }
        if enabled[i] && snap.dpi[i] != dpi[i] {
            return true;
        }
    }
    for i in 0..6 {
        if snap.colors[i] != cfg.color_rgb(i) {
            return true;
        }
    }
    false
}

// ---- lighting --------------------------------------------------------------

fn lighting_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.mouse.clone();
    let mut apply = false;

    if ctx.compact {
        apply = lighting_controls(
            ui,
            &snap,
            &mut ctx.cfg.mouse,
            ctx.mouse_applying,
            ctx.mouse_apply_msg.clone(),
        );
    } else {
        let total = ui.available_width();
        let gap = 16.0;
        let lw = ((total - gap) * 0.44).max(260.0);
        let rw = (total - gap - lw).max(300.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(lw);
                ui_kit::card(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui_kit::card_title(ui, "灯效预览");
                    ui.add_space(4.0);
                    mouse_preview(ui, &snap, &ctx.cfg.mouse, 230.0);
                });
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(rw);
                apply = lighting_controls(
                    ui,
                    &snap,
                    &mut ctx.cfg.mouse,
                    ctx.mouse_applying,
                    ctx.mouse_apply_msg.clone(),
                );
            });
        });
    }
    if apply {
        ctx.actions.push(PageAction::ApplyMouseLighting);
    }
}

/// 灯效编辑卡；返回是否点击了「应用灯效」。
fn lighting_controls(
    ui: &mut egui::Ui,
    snap: &MouseSnapshot,
    cfg: &mut MouseCfg,
    applying: bool,
    apply_msg: Option<(bool, String)>,
) -> bool {
    let ready = snap.health_ok();
    let mut apply = false;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "灯效");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if lighting_dirty(snap, cfg) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        ui.add_space(8.0);
        let current = cfg.lighting_mode.saturating_sub(1) as usize;
        if let Some(idx) = ui_kit::segmented(ui, &["常亮", "呼吸", "霓虹", "指动"], current.min(3))
        {
            cfg.lighting_mode = idx as u8 + 1;
        }
        ui.add_space(12.0);
        let labels: [&str; 5] = match cfg.lighting_mode {
            2 => ["4S", "5S", "6S", "7S", "8S"],
            3 | 4 => ["3S", "6S", "9S", "12S", "15S"],
            _ => ["0%", "25%", "50%", "75%", "100%"],
        };
        let mut slider = cfg.lighting_slider.min(4) as f32;
        let value_text = lighting_slider_text(cfg.lighting_mode, cfg.lighting_slider);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(match cfg.lighting_mode {
                    1 => "亮度",
                    2 => "呼吸周期",
                    3 => "霓虹速度",
                    4 => "指动速度",
                    _ => "亮度",
                })
                .size(10.5)
                .color(theme::subtext()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(ui, &value_text, 10.5, theme::accent());
            });
        });
        ui.add_space(2.0);
        if ui_kit::level_slider(ui, &mut slider, &labels, theme::accent()) {
            cfg.lighting_slider = slider.round().clamp(0.0, 4.0) as u8;
        }
        if cfg.lighting_mode == 1 {
            ui.add_space(4.0);
            ui.label(
                RichText::new(if cfg.lighting_slider == 0 {
                    "亮度 0% = 关闭灯光"
                } else {
                    "亮度拉到 0% 即关闭灯光（与官方驱动一致）"
                })
                .size(9.5)
                .color(if cfg.lighting_slider == 0 {
                    theme::amber()
                } else {
                    theme::faint()
                }),
            );
        }
        ui.add_space(10.0);
        let (device_mode, device_slider) =
            lighting_ui_state(snap.lighting.effect, snap.lighting.option1);
        ui.label(
            RichText::new(format!(
                "设备读数：{} · 对应{} · option1={} · option2={}",
                snap.lighting.label(),
                match device_mode {
                    1 => format!("常亮 {}", device_slider * 25) + "%",
                    2 => format!("呼吸 {} 秒", 4 + device_slider),
                    _ => format!("霓虹/指动 {} 秒", 3 + 3 * device_slider),
                },
                snap.lighting.option1,
                snap.lighting.option2
            ))
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can = ready && !applying;
            if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用灯效", false))
                .inner
                .clicked()
            {
                apply = true;
            }
            if applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint()));
            }
        });
        if let Some((ok, msg)) = apply_msg {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    apply
}

fn lighting_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool {
    if !snap.health_ok() {
        return true;
    }
    let (effect, option1, option2) = lighting_packet(cfg.lighting_mode, cfg.lighting_slider);
    snap.lighting.effect != effect
        || snap.lighting.option1 != option1
        || snap.lighting.option2 != option2
}

// ---- performance -----------------------------------------------------------

fn performance_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.mouse.clone();
    let ready = snap.health_ok();
    let mut apply_perf = false;
    let mut apply_os = false;

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "USB 输出报告率");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if performance_dirty(&snap, &ctx.cfg.mouse) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        ui.add_space(8.0);
        let options = [8u8, 4, 2, 1];
        let selected = options
            .iter()
            .position(|r| *r == ctx.cfg.mouse.report_rate)
            .unwrap_or(2);
        if let Some(idx) = ui_kit::segmented(
            ui,
            &["125Hz / 8ms", "250Hz / 4ms", "500Hz / 2ms", "1000Hz / 1ms"],
            selected,
        ) {
            ctx.cfg.mouse.report_rate = options[idx];
        }
        ui.label(
            RichText::new(format!("设备读数：{}", report_rate_label(snap.report_rate)))
                .size(9.5)
                .color(theme::faint()),
        );
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(12.0);
        ui.label(
            RichText::new("X / Y 轴设置")
                .size(12.5)
                .strong()
                .color(theme::text()),
        );
        ui.label(
            RichText::new("官方 UI 的 1–10 档；写入时换算为设备原生的 20–200。")
                .size(9.5)
                .color(theme::faint()),
        );
        ui.add_space(8.0);
        for (label, idx) in [("X 轴", 0usize), ("Y 轴", 1usize)] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(label)
                        .size(11.0)
                        .strong()
                        .color(theme::text()),
                );
                let mut ui_value = (ctx.cfg.mouse.xy[idx] as f32 / 20.0 - 1.0).clamp(0.0, 9.0);
                if ui
                    .add_sized(
                        [220.0, 18.0],
                        egui::Slider::new(&mut ui_value, 0.0..=9.0)
                            .step_by(1.0)
                            .show_value(false),
                    )
                    .changed()
                {
                    ctx.cfg.mouse.xy[idx] = ((ui_value.round() as u16 + 1) * 20) as u8;
                }
                ui.label(
                    RichText::new(format!("{:.0} / {}", ui_value + 1.0, ctx.cfg.mouse.xy[idx]))
                        .size(10.0)
                        .color(theme::subtext()),
                );
            });
        }
        ui.label(
            RichText::new(format!("设备读数：X {} · Y {}", snap.xy.0, snap.xy.1))
                .size(9.5)
                .color(theme::faint()),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can = ready && !ctx.mouse_applying;
            if ui
                .add_enabled_ui(can, |ui| {
                    ui_kit::primary_button(ui, "应用回报率与 X/Y", false)
                })
                .inner
                .clicked()
            {
                apply_perf = true;
            }
            if ctx.mouse_applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint()));
            }
        });
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });

    ui.add_space(12.0);
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "Windows 鼠标设置");
        ui.label(
            RichText::new(
                "与官方驱动的「鼠标速度 / 双击速度 / 滚动速度」对应，写入系统设置而不是鼠标固件。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("指针速度").size(11.0).color(theme::text()));
            let mut speed = ctx.cfg.mouse.cursor_speed.clamp(1, 20) as f32;
            if ui
                .add_sized(
                    [220.0, 18.0],
                    egui::Slider::new(&mut speed, 1.0..=20.0)
                        .step_by(1.0)
                        .show_value(false),
                )
                .changed()
            {
                ctx.cfg.mouse.cursor_speed = speed.round().clamp(1.0, 20.0) as u8;
            }
            ui.label(
                RichText::new(format!(
                    "{} / 20（系统 {}）",
                    ctx.cfg.mouse.cursor_speed, snap.os.speed
                ))
                .size(10.0)
                .color(theme::subtext()),
            );
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("双击速度").size(11.0).color(theme::text()));
            let mut ms = ctx.cfg.mouse.double_click_ms.clamp(200, 900) as f32;
            if ui
                .add_sized(
                    [220.0, 18.0],
                    egui::Slider::new(&mut ms, 200.0..=900.0)
                        .step_by(10.0)
                        .suffix(" ms"),
                )
                .changed()
            {
                ctx.cfg.mouse.double_click_ms = ms.round() as u16;
            }
            ui.label(
                RichText::new(format!("系统 {} ms", snap.os.double_click_ms))
                    .size(10.0)
                    .color(theme::subtext()),
            );
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("滚轮行数").size(11.0).color(theme::text()));
            let mut lines = ctx.cfg.mouse.scroll_lines;
            egui::ComboBox::from_id_salt("mouse_scroll_lines")
                .selected_text(if lines == 0 {
                    "一次滚动一屏".to_string()
                } else {
                    format!("{lines} 行")
                })
                .show_ui(ui, |ui| {
                    for n in 1..=20u16 {
                        ui.selectable_value(&mut lines, n, format!("{n} 行"));
                    }
                    ui.selectable_value(&mut lines, 0, "一次滚动一屏");
                });
            ctx.cfg.mouse.scroll_lines = lines;
            ui.label(
                RichText::new(format!(
                    "系统 {}",
                    if snap.os.scroll_lines == 0 {
                        "一屏".to_string()
                    } else {
                        format!("{} 行", snap.os.scroll_lines)
                    }
                ))
                .size(10.0)
                .color(theme::subtext()),
            );
        });
        ui.add_space(10.0);
        if ui_kit::primary_button(ui, "应用 Windows 鼠标设置", false).clicked() {
            apply_os = true;
        }
    });

    if apply_perf {
        ctx.actions.push(PageAction::ApplyMousePerformance);
    }
    if apply_os {
        ctx.actions.push(PageAction::ApplyMouseOs);
    }
}

fn performance_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool {
    if !snap.health_ok() {
        return true;
    }
    snap.report_rate != cfg.report_rate || snap.xy.0 != cfg.xy[0] || snap.xy.1 != cfg.xy[1]
}

// ---- keys ------------------------------------------------------------------

fn keys_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.mouse.clone();
    let ready = snap.health_ok();
    // 首次进入按键页时，如果本地仍是默认矩阵，就先继承设备当前矩阵，
    // 这样已有宏绑定不会被误显示成「按键关闭」，原样应用也不会覆盖。
    if ready && ctx.cfg.mouse.matrix == MouseCfg::default().matrix {
        ctx.cfg.mouse.matrix = snap.matrix.clone();
    }
    let mut apply = false;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "按键分配");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if matrix_dirty(&snap, &ctx.cfg.mouse) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        ui.label(
            RichText::new(
                "前 7 个按键与官方「按键分配」一致：支持鼠标动作、DPI、多媒体、\
                 快捷键、Windows 与火力键，也可绑定键盘单键；写入时会完整回写 \
                 16 项矩阵，滚轮上 / 下等固定项保持不变。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        let macro_keys: Vec<String> = (0..7)
            .filter(|i| {
                snap.matrix
                    .get(*i)
                    .map(|item| item[0] == 0x09)
                    .unwrap_or(false)
            })
            .map(|i| (i + 1).to_string())
            .collect();
        if ready && !macro_keys.is_empty() {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "注意：按键 {} 当前为宏绑定。本页不支持编辑宏，应用按键分配会覆盖这些宏；\
                     需要保留或修改宏请使用官方驱动。",
                    macro_keys.join(" / ")
                ))
                .size(9.5)
                .color(theme::amber()),
            );
        }
        ui.add_space(10.0);
        for i in 0..7 {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("按键 {}", i + 1))
                        .size(11.5)
                        .strong()
                        .color(theme::text()),
                );
                ui.add_space(4.0);
                ui_kit::badge(
                    ui,
                    &binding_label(&ctx.cfg.mouse.matrix[i]),
                    theme::extreme(),
                    theme::subtext(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut current = ctx.cfg.mouse.matrix[i];
                    if binding_combo(ui, i, &mut current) {
                        ctx.cfg.mouse.matrix[i] = current;
                    }
                });
            });
            ui.add_space(6.0);
        }
        ui.add_space(4.0);
        ui_kit::soft_block(ui, |ui| {
            ui.label(
                RichText::new("固定项（只读）")
                    .size(9.5)
                    .strong()
                    .color(theme::subtext()),
            );
            let matrix = ctx.cfg.mouse.matrix16();
            for (idx, name) in [(14usize, "滚轮上"), (15usize, "滚轮下")] {
                ui_kit::kv_row(ui, name, &binding_label(&matrix[idx]), theme::faint());
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can = ready && !ctx.mouse_applying;
            if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用按键分配", false))
                .inner
                .clicked()
            {
                apply = true;
            }
            if ctx.mouse_applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint()));
            }
        });
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    ui.add_space(12.0);
    ui_kit::notice_card(
        ui,
        theme::amber(),
        "宏 / 压枪管理暂未接入",
        "官方驱动还有「宏」与「压枪管理」菜单：宏写入使用的 0x13 协议与 128 字节数据格式\
         尚未验证，压枪管理依赖游戏配置数据，本版本不提供空壳按钮。快捷键、多媒体、\
         Windows 与火力键已在「按键」页支持；需要宏 / 压枪请使用官方驱动。",
        None,
    );
    if apply {
        ctx.actions.push(PageAction::ApplyMouseMatrix);
    }
}

fn binding_combo(ui: &mut egui::Ui, index: usize, current: &mut [u8; 4]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(("mouse_binding", index))
        .selected_text(RichText::new(binding_label(current)).size(10.0))
        .width(150.0)
        .show_ui(ui, |ui| {
            for (group, actions) in MOUSE_ACTION_GROUPS {
                ui.label(RichText::new(*group).size(9.0).color(theme::faint()));
                for (label, bytes) in *actions {
                    if ui.selectable_label(*current == *bytes, *label).clicked() {
                        *current = *bytes;
                        changed = true;
                    }
                }
                ui.separator();
            }
            ui.label(RichText::new("键盘单键").size(9.0).color(theme::faint()));
            for (label, usage) in SINGLE_KEYS {
                let bytes = [0x00, 0x00, *usage, 0x00];
                if ui
                    .selectable_label(*current == bytes, format!("键盘 {label}"))
                    .clicked()
                {
                    *current = bytes;
                    changed = true;
                }
            }
        });
    changed
}

fn matrix_dirty(snap: &MouseSnapshot, cfg: &MouseCfg) -> bool {
    if !snap.health_ok() {
        return true;
    }
    let matrix = cfg.matrix16();
    (0..7).any(|i| matrix[i] != snap.matrix.get(i).copied().unwrap_or_default())
}

// ---- profile ---------------------------------------------------------------

fn profile_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.mouse.clone();
    let ready = snap.health_ok();
    let mut switch: Option<u8> = None;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "设备配置");
        ui.label(
            RichText::new(
                "EM915 内置 6 个配置；切换后由鼠标固件加载对应 DPI / 灯效 / 按键设置。\
                 页面数据会在下一次采样时刷新。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(8.0);
        let current = snap.profile.max(1).min(6) as usize - 1;
        if let Some(idx) = ui_kit::segmented(ui, &["1", "2", "3", "4", "5", "6"], current) {
            switch = Some(idx as u8 + 1);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!("设备当前配置：{}", snap.profile.max(1)))
                .size(9.5)
                .color(theme::faint()),
        );
        if let Some((ok, msg)) = ctx.mouse_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    ui.add_space(12.0);

    let mut save_profile = false;
    let mut apply_name: Option<String> = None;
    let mut delete_name: Option<String> = None;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "本机配置");
        ui.label(
            RichText::new(
                "本机配置保存 DPI / 灯效 / 回报率 / X-Y / 按键与 Windows 鼠标设置；\
                 切换只更新本地，仍需到各页手动下发。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut ctx.cfg.mouse.active_profile)
                    .hint_text("配置名称")
                    .desired_width(180.0),
            );
            if ui_kit::primary_button(ui, "保存当前配置", false).clicked() {
                save_profile = true;
            }
        });
        ui.add_space(8.0);
        if ctx.cfg.mouse.profiles.is_empty() {
            ui.label(
                RichText::new("暂无本机配置。")
                    .size(10.0)
                    .color(theme::faint()),
            );
        }
        for profile in ctx.cfg.mouse.profiles.clone() {
            profile_row(ui, &profile, &mut apply_name, &mut delete_name);
        }
    });
    ui.add_space(12.0);

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "设备信息与维护");
        ui.add_space(6.0);
        ui_kit::kv_row(
            ui,
            "型号",
            if snap.name.is_empty() {
                "USB Gaming Mouse"
            } else {
                &snap.name
            },
            theme::text(),
        );
        ui_kit::kv_row(
            ui,
            "HID 版本",
            if snap.hid_version.is_empty() {
                "n/a"
            } else {
                &snap.hid_version
            },
            theme::subtext(),
        );
        ui_kit::kv_row(
            ui,
            "VID / PID",
            &format!("{:04X} / {:04X}", snap.vid, snap.pid),
            theme::subtext(),
        );
        ui_kit::kv_row(ui, "接口", "UsagePage FF00 / MI_02", theme::subtext());
        ui.add_space(8.0);
        ui_kit::card_title(ui, "恢复出厂设置");
        ui.label(
            RichText::new(
                "与官方驱动同款：写入出厂默认回报率 / X-Y / DPI / 颜色 / 灯效 / 按键矩阵，\
                 并把 Windows 指针、双击与滚轮恢复默认值。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(8.0);
        let confirm_id = egui::Id::new("hardware.mouse.factory_reset_confirm");
        let confirmed = ui.data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false);
        let mut next_confirmed = confirmed;
        let mut do_reset = false;
        ui.horizontal(|ui| {
            let can = ready && !ctx.mouse_applying;
            if confirmed {
                if ui
                    .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "确认恢复出厂", true))
                    .inner
                    .clicked()
                {
                    do_reset = true;
                    next_confirmed = false;
                }
                if ui_kit::ghost_button(ui, "取消").clicked() {
                    next_confirmed = false;
                }
                ui.label(
                    RichText::new("鼠标当前配置会被出厂默认值覆盖，再次点击确认。")
                        .size(9.5)
                        .color(theme::amber()),
                );
            } else if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "恢复出厂设置", true))
                .inner
                .clicked()
            {
                next_confirmed = true;
            }
            if ctx.mouse_applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("鼠标未连接").size(10.0).color(theme::faint()));
            }
        });
        if do_reset {
            ctx.actions.push(PageAction::ResetMouseFactory);
        }
        ui.data_mut(|d| d.insert_temp(confirm_id, next_confirmed));
        ui.add_space(6.0);
        ui_kit::notice_card(
            ui,
            theme::amber(),
            "固件升级请在官方驱动中操作",
            "本程序不调用刷机与固件复位命令，避免把鼠标置于无法恢复的状态。",
            None,
        );
    });

    if let Some(profile) = switch {
        if ready && !ctx.mouse_applying {
            ctx.actions.push(PageAction::ApplyMouseProfile(profile));
        }
    }
    if save_profile {
        let name = ctx.cfg.mouse.active_profile.trim().to_string();
        if !name.is_empty() {
            ctx.cfg.mouse.save_profile(&name);
            ctx.actions.push(PageAction::Save);
        }
    }
    if let Some(name) = apply_name {
        if ctx.cfg.mouse.load_profile(&name) {
            ctx.actions.push(PageAction::Save);
        }
    }
    if let Some(name) = delete_name {
        ctx.cfg.mouse.profiles.retain(|p| p.name != name);
        if ctx.cfg.mouse.active_profile == name {
            ctx.cfg.mouse.active_profile.clear();
        }
        ctx.actions.push(PageAction::Save);
    }
}

fn profile_row(
    ui: &mut egui::Ui,
    profile: &MouseProfileCfg,
    apply_name: &mut Option<String>,
    delete_name: &mut Option<String>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(&profile.name)
                .size(11.5)
                .strong()
                .color(theme::text()),
        );
        ui_kit::badge(
            ui,
            &format!("DPI {} 档", profile.dpi.len().min(6)),
            theme::extreme(),
            theme::subtext(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui_kit::ghost_button(ui, "删除").clicked() {
                *delete_name = Some(profile.name.clone());
            }
            if ui_kit::small_button(ui, "应用").clicked() {
                *apply_name = Some(profile.name.clone());
            }
        });
    });
    ui.add_space(4.0);
}
