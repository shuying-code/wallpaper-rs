//! ATK 键盘页：设备中心 / 灯效 / 改键 / 高级键 / 点阵屏 / 性能 / 宏 / 配置 / 键盘测试。
//!
//! 所有设备数据都来自后台采样快照；页面只改本地配置并发出「下发」动作。
//! 未连接时仍可查看本地配置，但所有下发按钮禁用，并显示真实失败原因。

use super::HwCtx;
use crate::application::service::hardware::keyboard::{
    mode_label, KeyTriplet, KeyboardSnapshot, LIGHT_MODES,
};
use crate::infrastructure::config::{
    AdvancedKeyCfg, KeyBindingCfg, KeyboardCfg, KeyboardMacroCfg, KeyboardMacroStepCfg,
};
use crate::interfaces::ui::pages::PageAction;
use crate::interfaces::ui::{kit as ui_kit, theme};
use eframe::egui;
use egui::{Align, Color32, Layout, RichText, Rounding, Sense, Stroke, Vec2};
use std::collections::BTreeSet;

const PRESET_COLORS: [(&str, &str); 10] = [
    ("#C8645A", "赤陶"),
    ("#FF4D4F", "红"),
    ("#FF9F1C", "橙"),
    ("#FFD166", "黄"),
    ("#7BD88F", "绿"),
    ("#3ED9C8", "青"),
    ("#3E7BFA", "蓝"),
    ("#8B5CF6", "紫"),
    ("#F472B6", "粉"),
    ("#FFFFFF", "白"),
];

const SLEEP_OPTIONS: [(&str, u32); 5] = [
    ("1 分钟", 60),
    ("3 分钟", 180),
    ("5 分钟", 300),
    ("10 分钟", 600),
    ("30 分钟", 1800),
];

const ADV_MODIFIERS: [(&str, u8); 4] = [
    ("Ctrl", 0x01),
    ("Shift", 0x02),
    ("Alt", 0x04),
    ("Win", 0x08),
];

/// YOGO75 PRO 点阵屏模式（ATK HUB v3 `Ws` 表）。
const DOT_MODES: [(&str, i16); 13] = [
    ("全灭", -1),
    ("星空", 0),
    ("幽灵", 1),
    ("扫描", 2),
    ("光芒", 3),
    ("雨滴", 4),
    ("终端", 5),
    ("打字", 7),
    ("夜间烟花", 8),
    ("心跳音乐", 9),
    ("今日心情", 10),
    ("数据穿梭", 11),
    ("YOGO", 12),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum KbPage {
    Lighting,
    Remap,
    Advanced,
    Dot,
    Performance,
    Macro,
    Profile,
    Test,
}

impl KbPage {
    const ALL: [KbPage; 8] = [
        KbPage::Lighting,
        KbPage::Remap,
        KbPage::Advanced,
        KbPage::Dot,
        KbPage::Performance,
        KbPage::Macro,
        KbPage::Profile,
        KbPage::Test,
    ];

    fn id(self) -> &'static str {
        match self {
            KbPage::Lighting => "lighting",
            KbPage::Remap => "remap",
            KbPage::Advanced => "advanced",
            KbPage::Dot => "dot",
            KbPage::Performance => "performance",
            KbPage::Macro => "macro",
            KbPage::Profile => "profile",
            KbPage::Test => "test",
        }
    }

    fn label(self) -> &'static str {
        match self {
            KbPage::Lighting => "灯效",
            KbPage::Remap => "改键",
            KbPage::Advanced => "高级键",
            KbPage::Dot => "点阵屏",
            KbPage::Performance => "性能",
            KbPage::Macro => "宏",
            KbPage::Profile => "配置",
            KbPage::Test => "键盘测试",
        }
    }

    fn from_cfg(s: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|p| p.id() == s)
            .unwrap_or(KbPage::Lighting)
    }
}

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = &ctx.view.keyboard;
    let ready = ctx.view.keyboard_ready();
    ui.add_space(2.0);
    ui_kit::page_title(
        ui,
        "键盘",
        &format!(
            "ATK YOGO75 PRO · Evision V2 · {}",
            if ready {
                format!("固件 {}", snap.firmware)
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
            .keyboard_note()
            .unwrap_or_else(|| "尚未读到 ATK 键盘。".to_string());
        if ui_kit::notice_card(ui, theme::amber(), "键盘不可用", &note, Some("重新检测")) {
            ctx.actions.push(PageAction::RefreshHardware);
        }
        ui.add_space(12.0);
    }

    let mut page = KbPage::from_cfg(&ctx.cfg.keyboard.page);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for p in KbPage::ALL {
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
                ctx.cfg.keyboard.page = p.id().to_string();
            }
        }
    });
    ui.add_space(12.0);

    match page {
        KbPage::Lighting => lighting_tab(ctx, ui),
        KbPage::Remap => remap_tab(ctx, ui),
        KbPage::Advanced => advanced_tab(ctx, ui),
        KbPage::Dot => dot_tab(ctx, ui),
        KbPage::Performance => performance_tab(ctx, ui),
        KbPage::Macro => macro_tab(ctx, ui),
        KbPage::Profile => profile_tab(ctx, ui),
        KbPage::Test => test_tab(ctx, ui),
    }

    ui.add_space(10.0);
    ui.label(
        RichText::new(
            "键盘控制使用 ATK Evision V2 私有 HID 协议，与 ATK HUB v3 同源；恢复出厂设置在「配置 → 设备信息与维护」中提供，不调用 Bootloader / 刷机。",
        )
        .size(9.5)
        .color(theme::faint()),
    );
}

// ---- device center ---------------------------------------------------------

fn device_center(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let ready = snap.health_ok();
    let height = if ctx.compact { 190.0 } else { 210.0 };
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
            let _ = keyboard_canvas(ui, &snap, &ctx.cfg.keyboard, 0, None, None, height, true);
            ui.add_space(8.0);
            device_info(ctx, ui, &snap);
        } else {
            let total = ui.available_width();
            let gap = 16.0;
            let lw = ((total - gap) * 0.62).max(360.0);
            let rw = (total - gap - lw).max(280.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(
                    Vec2::new(lw, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(lw);
                        let _ = keyboard_canvas(
                            ui,
                            &snap,
                            &ctx.cfg.keyboard,
                            0,
                            None,
                            None,
                            height,
                            true,
                        );
                    },
                );
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(rw, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(rw);
                        device_info(ctx, ui, &snap);
                    },
                );
            });
        }
    });
}

fn device_info(_ctx: &HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) {
    let ready = snap.health_ok();
    ui.horizontal(|ui| {
        ui_kit::status_pill(
            ui,
            if ready { "在线" } else { "未连接" },
            if ready { theme::mint() } else { theme::amber() },
        );
        ui_kit::badge(ui, "USB 有线", theme::extreme(), theme::subtext());
        if snap.protocol > 0 {
            ui_kit::badge(ui, "EVISION V2", theme::accent_soft(), theme::accent());
        }
    });
    ui.add_space(6.0);
    ui.label(
        RichText::new(if snap.name.is_empty() {
            "ATK YOGO75 PRO"
        } else {
            &snap.name
        })
        .size(17.0)
        .strong()
        .color(theme::text()),
    );
    ui.label(
        RichText::new("75% 配列 · 三模键盘 · 逐键 RGB")
            .size(10.0)
            .color(theme::faint()),
    );
    ui.add_space(8.0);
    ui_kit::soft_block(ui, |ui| {
        let firmware = if ready && !snap.firmware.is_empty() {
            snap.firmware.clone()
        } else {
            "n/a".to_string()
        };
        let vid_pid = if ready && snap.vid != 0 && snap.pid != 0 {
            format!("{:04X} / {:04X}", snap.vid, snap.pid)
        } else {
            "n/a".to_string()
        };
        let lighting = if ready && snap.light_mode_count > 0 {
            format!(
                "{} 种 · 亮度上限 {}",
                snap.light_mode_count, snap.max_brightness
            )
        } else {
            "n/a".to_string()
        };
        ui_kit::kv_row(ui, "固件", &firmware, theme::text());
        ui_kit::kv_row(ui, "协议", "EVISION V2", theme::subtext());
        ui_kit::kv_row(ui, "VID / PID", &vid_pid, theme::subtext());
        ui_kit::kv_row(ui, "灯效模式", &lighting, theme::subtext());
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

// ---- lighting ---------------------------------------------------------------

fn lighting_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let ready = snap.health_ok();
    let playing = ctx.keyboard_applying;
    let mut apply = false;

    if ctx.compact {
        lighting_preview(ctx, ui, &snap);
        ui.add_space(12.0);
        lighting_modes(ctx, ui);
        ui.add_space(12.0);
        lighting_params(ctx, ui, &snap);
    } else {
        let total = ui.available_width();
        let gap = 12.0;
        let lw = ((total - gap) * 0.58).max(380.0);
        let rw = (total - gap - lw).max(300.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(lw);
                lighting_preview(ctx, ui, &snap);
                ui.add_space(12.0);
                lighting_modes(ctx, ui);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(rw);
                lighting_params(ctx, ui, &snap);
            });
        });
    }
    ui.add_space(12.0);

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let can = ready && !playing;
            if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用到键盘", false))
                .inner
                .clicked()
            {
                apply = true;
            }
            if playing {
                ui.spinner();
                ui.label(
                    RichText::new("正在写入灯效…")
                        .size(10.0)
                        .color(theme::amber()),
                );
            }
            if !ready {
                ui.label(
                    RichText::new("键盘未连接，灯效只保存在本地")
                        .size(10.0)
                        .color(theme::faint()),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if lighting_dirty(&snap, &ctx.cfg.keyboard) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "下发流程：读取当前 0x14 配置 → 只修改灯效字段 → 0x15 写回 56 字节 + 8 字节提交包。不会改动改键与性能字段。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
    });

    if apply {
        ctx.actions.push(PageAction::ApplyKeyboardLighting);
    }
}

fn lighting_preview(ctx: &HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "灯效预览");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(
                    ui,
                    &format!(
                        "{} · {}%",
                        mode_label(ctx.cfg.keyboard.lighting_mode),
                        ctx.cfg.keyboard.brightness
                    ),
                    9.5,
                    theme::subtext(),
                );
            });
        });
        ui.add_space(8.0);
        let _ = keyboard_canvas(
            ui,
            snap,
            &ctx.cfg.keyboard,
            0,
            None,
            None,
            if ctx.compact { 190.0 } else { 240.0 },
            true,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("预览按真实 YOGO75 物理布局绘制，颜色为当前待下发灯效的近似示意；实际灯珠排布以固件为准。")
                .size(9.0)
                .color(theme::faint()),
        );
    });
}

fn lighting_modes(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "灯效模式");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::badge(
                    ui,
                    &format!("{} 种", LIGHT_MODES.len()),
                    theme::extreme(),
                    theme::subtext(),
                );
            });
        });
        ui.add_space(8.0);
        let cols = if ctx.compact { 2 } else { 4 };
        let gap = 6.0;
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(80.0);
        for chunk in 0..((LIGHT_MODES.len() + cols - 1) / cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for j in 0..cols {
                    let idx = chunk * cols + j;
                    let Some((id, name)) = LIGHT_MODES.get(idx) else {
                        break;
                    };
                    let selected = ctx.cfg.keyboard.lighting_mode == *id;
                    let text = RichText::new(*name).size(10.0).color(if selected {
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
                        .rounding(Rounding::same(7.0))
                        .min_size(Vec2::new(w, 30.0));
                    if ui.add(btn).clicked() && !selected {
                        ctx.cfg.keyboard.lighting_mode = *id;
                    }
                }
            });
            ui.add_space(5.0);
        }
        ui.label(
            RichText::new(
                "自定义（253）与音乐律动（254）需要额外的逐键 LED / 音乐同步命令，本版未验证，请使用 ATK HUB v3 设置。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
    });
}

fn lighting_params(ctx: &mut HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "灯效设置");
        ui.add_space(10.0);

        let max_b = snap.max_brightness.max(90);
        let mut bright = ctx.cfg.keyboard.brightness.min(max_b) as f32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("亮度").size(10.5).color(theme::subtext()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(ui, &format!("{:.0}%", bright), 11.0, theme::text());
            });
        });
        if ui_kit::coarse_slider(ui, &mut bright, 0.0, max_b as f32, theme::accent()) {
            ctx.cfg.keyboard.brightness = bright.round() as u8;
        }
        ui.add_space(8.0);

        let mut speed = ctx.cfg.keyboard.speed.min(4) as f32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("速度").size(10.5).color(theme::subtext()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(ui, &format!("{:.0}", speed), 11.0, theme::text());
            });
        });
        if ui_kit::coarse_slider(ui, &mut speed, 0.0, 4.0, theme::accent()) {
            ctx.cfg.keyboard.speed = speed.round() as u8;
        }
        ui.add_space(10.0);

        ui.label(RichText::new("颜色").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (hex, name) in PRESET_COLORS {
                let color = ui_kit::parse_hex(hex);
                let selected = ctx.cfg.keyboard.color.eq_ignore_ascii_case(hex);
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                ui.painter().circle_filled(rect.center(), 10.0, color);
                if selected {
                    ui.painter().circle_stroke(
                        rect.center(),
                        12.0,
                        Stroke::new(2.0_f32, theme::accent()),
                    );
                }
                if resp.clicked() {
                    ctx.cfg.keyboard.color = hex.to_string();
                }
                resp.on_hover_text(name);
            }
        });
        ui.add_space(6.0);
        let mut rgb = {
            let c = ui_kit::parse_hex(&ctx.cfg.keyboard.color);
            [c.r(), c.g(), c.b()]
        };
        ui.horizontal(|ui| {
            let mut hex = ctx.cfg.keyboard.color.clone();
            let edit = ui.add(
                egui::TextEdit::singleline(&mut hex)
                    .desired_width(86.0)
                    .hint_text("#RRGGBB"),
            );
            if edit.changed() {
                let trimmed = hex.trim();
                if trimmed.len() == 7
                    && trimmed.starts_with('#')
                    && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit())
                {
                    ctx.cfg.keyboard.color = trimmed.to_ascii_uppercase();
                } else {
                    ctx.cfg.keyboard.color = hex;
                }
            }
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                ctx.cfg.keyboard.color = ui_kit::to_hex(Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
            }
            ui.label(
                RichText::new(format!("RGB {} / {} / {}", rgb[0], rgb[1], rgb[2]))
                    .size(9.0)
                    .color(theme::faint()),
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("全彩模式").size(10.5).color(theme::subtext()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut on = ctx.cfg.keyboard.colorful;
                if ui_kit::switch(ui, &mut on).changed() {
                    ctx.cfg.keyboard.colorful = on;
                }
            });
        });
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(
            RichText::new("设备读数")
                .size(10.0)
                .strong()
                .color(theme::text()),
        );
        ui.add_space(4.0);
        if let Some(f) = snap.keyfunc.as_ref() {
            ui_kit::kv_row(ui, "模式", mode_label(f.led_mode), theme::subtext());
            ui_kit::kv_row(
                ui,
                "亮度 / 速度",
                &format!("{}% / {}", f.brightness, 6u8.saturating_sub(f.speed)),
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "颜色",
                &format!("#{:02X}{:02X}{:02X}", f.color[0], f.color[1], f.color[2]),
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "全彩",
                if f.colorful { "开" } else { "关" },
                theme::subtext(),
            );
        } else {
            ui.label(
                RichText::new("未读到设备灯效配置")
                    .size(9.5)
                    .color(theme::faint()),
            );
        }
    });
}

fn lighting_dirty(snap: &KeyboardSnapshot, cfg: &KeyboardCfg) -> bool {
    let Some(f) = snap.keyfunc.as_ref() else {
        return true;
    };
    let color = ui_kit::parse_hex(&cfg.color);
    (cfg.lighting_mode != 0 && !f.led_on)
        || f.led_mode != cfg.lighting_mode
        || f.brightness != cfg.brightness.min(90)
        || 6u8.saturating_sub(f.speed) != cfg.speed.min(4)
        || f.colorful != cfg.colorful
        || f.color != [color.r(), color.g(), color.b()]
}

// ---- remap -----------------------------------------------------------------

fn remap_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let ready = snap.health_ok();
    let mut layer =
        ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_layer"), || 0u8));
    let mut selected = ui.data_mut(|d| {
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_selected"), || None::<usize>)
    });

    if ctx.compact {
        remap_board(ctx, ui, &snap, &mut layer, &mut selected);
        ui.add_space(12.0);
        remap_catalog(ctx, ui, &snap, layer, selected);
    } else {
        let total = ui.available_width();
        let gap = 12.0;
        let lw = ((total - gap) * 0.60).max(400.0);
        let rw = (total - gap - lw).max(300.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(lw);
                remap_board(ctx, ui, &snap, &mut layer, &mut selected);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(rw);
                remap_catalog(ctx, ui, &snap, layer, selected);
            });
        });
    }
    ui.data_mut(|d| {
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_layer"), || 0u8) = layer;
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_selected"), || None::<usize>) =
            selected;
    });
    let _ = ready;
}

fn remap_board(
    ctx: &mut HwCtx,
    ui: &mut egui::Ui,
    snap: &KeyboardSnapshot,
    layer: &mut u8,
    selected: &mut Option<usize>,
) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "键位布局");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::badge(
                    ui,
                    &format!("本地记录 {} 个改键", ctx.cfg.keyboard.remaps.len()),
                    theme::extreme(),
                    theme::subtext(),
                );
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (id, label) in [(0u8, "基础层"), (1u8, "Fn 层")] {
                let on = *layer == id;
                if ui
                    .selectable_label(on, RichText::new(label).size(10.5))
                    .clicked()
                {
                    *layer = id;
                }
            }
            ui.add_space(8.0);
            if snap.health_ok() {
                let custom = if *layer == 0 {
                    snap.base_customized()
                } else {
                    snap.fn_customized()
                };
                ui_kit::badge(
                    ui,
                    if custom {
                        "当前层有自定义"
                    } else {
                        "当前层为默认键位"
                    },
                    if custom {
                        theme::accent_soft()
                    } else {
                        theme::extreme()
                    },
                    if custom {
                        theme::accent()
                    } else {
                        theme::faint()
                    },
                );
            }
        });
        ui.add_space(8.0);
        if let Some(idx) = keyboard_canvas(
            ui,
            snap,
            &ctx.cfg.keyboard,
            *layer,
            *selected,
            None,
            if ctx.compact { 200.0 } else { 250.0 },
            true,
        ) {
            *selected = Some(idx);
        }
        ui.add_space(8.0);
        if let Some(idx) = *selected {
            let t = snap.effective(*layer, idx);
            let stage_key = KeyboardCfg::remap_key(*layer, idx);
            let staged = ctx.cfg.keyboard.remaps.get(&stage_key);
            let synced = staged.map(|b| binding_matches(b, t)).unwrap_or(false);
            ui_kit::soft_block(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("已选择：{} (#{idx})", key_display(t, idx)))
                            .size(11.0)
                            .strong()
                            .color(theme::text()),
                    );
                    if synced {
                        ui_kit::badge(ui, "已写入 · 与设备一致", theme::mint_soft(), theme::mint());
                    } else if staged.is_some() {
                        ui_kit::badge(ui, "本地已暂存", theme::amber_soft(), theme::amber());
                    }
                });
                ui.add_space(3.0);
                ui_kit::kv_row(
                    ui,
                    "原始三元组",
                    &format!("{:02X} {:02X} {:02X}", t.class, t.code, t.code1),
                    theme::subtext(),
                );
                ui_kit::kv_row(
                    ui,
                    "来源",
                    if synced {
                        "设备当前（与本地记录一致）"
                    } else if staged.is_some() {
                        "本地暂存（尚未下发）"
                    } else if t.is_zero() {
                        "空键位"
                    } else {
                        "设备当前 / 默认回退"
                    },
                    if synced {
                        theme::mint()
                    } else if staged.is_some() {
                        theme::amber()
                    } else {
                        theme::faint()
                    },
                );
            });
        } else {
            ui.label(
                RichText::new("点击上方键盘中的任意键查看键位并选择新功能。")
                    .size(9.5)
                    .color(theme::faint()),
            );
        }
    });
}

fn remap_catalog(
    ctx: &mut HwCtx,
    ui: &mut egui::Ui,
    snap: &KeyboardSnapshot,
    layer: u8,
    selected: Option<usize>,
) {
    let groups = key_catalog();
    let mut group =
        ui.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_group"), || 0usize));
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "按键功能");
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in groups.iter().enumerate() {
                if ui
                    .selectable_label(group == i, RichText::new(*name).size(10.0))
                    .clicked()
                {
                    group = i;
                }
            }
        });
        ui.add_space(8.0);

        let Some(idx) = selected else {
            ui_kit::notice_card(
                ui,
                theme::subtext(),
                "先选择一个键",
                "在左侧键盘布局中点击目标键，再从下方选择要绑定的功能。",
                None,
            );
            return;
        };
        let Some((_, items)) = groups.get(group) else {
            return;
        };
        let stage_key = KeyboardCfg::remap_key(layer, idx);
        let staged = ctx.cfg.keyboard.remaps.get(&stage_key).cloned();
        let synced = staged
            .as_ref()
            .map(|b| binding_matches(b, snap.effective(layer, idx)))
            .unwrap_or(false);
        ui.label(
            RichText::new(format!(
                "目标键位：{} · {}",
                key_display(snap.effective(layer, idx), idx),
                if layer == 0 { "基础层" } else { "Fn 层" }
            ))
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(5.0);
        let cols = if ctx.compact { 3 } else { 4 };
        let gap = 5.0;
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(64.0);
        for chunk in 0..((items.len() + cols - 1) / cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for j in 0..cols {
                    let Some(binding) = items.get(chunk * cols + j) else {
                        break;
                    };
                    let selected_binding = staged.as_ref() == Some(binding);
                    let btn = egui::Button::new(RichText::new(&binding.label).size(9.5).color(
                        if selected_binding {
                            theme::accent()
                        } else {
                            theme::text()
                        },
                    ))
                    .fill(if selected_binding {
                        theme::accent_soft()
                    } else {
                        theme::extreme()
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if selected_binding {
                            theme::accent()
                        } else {
                            theme::border()
                        },
                    ))
                    .rounding(Rounding::same(6.0))
                    .min_size(Vec2::new(w, 27.0));
                    if ui.add(btn).clicked() {
                        ctx.cfg.keyboard.advanced.remove(&stage_key);
                        ctx.cfg
                            .keyboard
                            .remaps
                            .insert(stage_key.clone(), binding.clone());
                        ctx.actions.push(PageAction::Save);
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
        if let Some(binding) = staged {
            let badge_text = if synced {
                format!("已写入设备：{}", binding.label)
            } else {
                format!("待写入：{}", binding.label)
            };
            ui.horizontal(|ui| {
                ui_kit::badge(
                    ui,
                    &badge_text,
                    if synced {
                        theme::mint_soft()
                    } else {
                        theme::amber_soft()
                    },
                    if synced {
                        theme::mint()
                    } else {
                        theme::amber()
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clear_label = if synced {
                        "清除本地记录"
                    } else {
                        "清除"
                    };
                    if ui_kit::ghost_button(ui, clear_label).clicked() {
                        ctx.cfg.keyboard.remaps.remove(&stage_key);
                        ctx.actions.push(PageAction::Save);
                    }
                });
            });
            ui.add_space(6.0);
            let can = snap.health_ok() && !ctx.keyboard_applying;
            if ui
                .add_enabled_ui(can, |ui| {
                    ui_kit::primary_button(
                        ui,
                        if synced {
                            "重新写入"
                        } else {
                            "下发当前键位"
                        },
                        false,
                    )
                })
                .inner
                .clicked()
            {
                ctx.actions.push(PageAction::ApplyKeyboardKeymap {
                    layer,
                    index: idx as u16,
                    binding: binding.clone(),
                });
            }
            ui.label(
                RichText::new(if synced {
                    "该键位已写入键盘；清除只会删除本地记录，不会恢复固件默认键位；可用设置页「恢复出厂设置」复位。"
                } else {
                    "写入前会把当前 / 默认矩阵备份到配置目录（armoury/keyboard/*.json）。"
                })
                .size(9.0)
                .color(theme::faint()),
            );
        } else {
            ui.label(
                RichText::new(
                    "尚未暂存改键。选择功能后会先记在本地，点「下发当前键位」才会写入固件。",
                )
                .size(9.5)
                .color(theme::faint()),
            );
        }
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(9.5).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    ui.data_mut(|d| {
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_remap_group"), || 0usize) = group;
    });
}

// ---- advanced keys ----------------------------------------------------------

fn advanced_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let mut selected = ui.data_mut(|d| {
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_advanced_selected"), || {
            first_advanced_index(&ctx.cfg.keyboard)
        })
    });

    if ctx.compact {
        advanced_board(ctx, ui, &snap, &mut selected);
        ui.add_space(12.0);
        advanced_editor(ctx, ui, &snap, selected);
    } else {
        let total = ui.available_width();
        let gap = 12.0;
        let lw = ((total - gap) * 0.60).max(400.0);
        let rw = (total - gap - lw).max(320.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(lw);
                advanced_board(ctx, ui, &snap, &mut selected);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(rw);
                advanced_editor(ctx, ui, &snap, selected);
            });
        });
    }

    ui.data_mut(|d| {
        *d.get_temp_mut_or_insert_with(egui::Id::new("kb_advanced_selected"), || None::<usize>) =
            selected;
    });
}

fn first_advanced_index(cfg: &KeyboardCfg) -> Option<usize> {
    cfg.advanced
        .keys()
        .find_map(|key| key.strip_prefix("base:").and_then(|i| i.parse().ok()))
}

fn advanced_board(
    ctx: &mut HwCtx,
    ui: &mut egui::Ui,
    snap: &KeyboardSnapshot,
    selected: &mut Option<usize>,
) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "高级键布局");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::badge(
                    ui,
                    &format!("本地记录 {} 个高级键", ctx.cfg.keyboard.advanced.len()),
                    theme::extreme(),
                    theme::subtext(),
                );
            });
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new("选择要设置高级功能的按键；Evision V2 仅提供连发与组合键。")
                .size(9.5)
                .color(theme::faint()),
        );
        ui.add_space(8.0);
        if let Some(idx) = keyboard_canvas(
            ui,
            snap,
            &ctx.cfg.keyboard,
            0,
            *selected,
            None,
            if ctx.compact { 210.0 } else { 260.0 },
            true,
        ) {
            *selected = Some(idx);
        }
        ui.add_space(8.0);
        if let Some(idx) = *selected {
            let t = snap.effective(0, idx);
            ui_kit::soft_block(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("已选择：{} (#{idx})", key_display(t, idx)))
                            .size(11.0)
                            .strong()
                            .color(theme::text()),
                    );
                    if let Some(adv) = advanced_from_triplet(t) {
                        ui_kit::badge(
                            ui,
                            if adv.kind == "fire" {
                                "设备：连发"
                            } else {
                                "设备：组合键"
                            },
                            theme::mint_soft(),
                            theme::mint(),
                        );
                    }
                });
                ui.add_space(3.0);
                ui_kit::kv_row(
                    ui,
                    "设备三元组",
                    &format!("{:02X} {:02X} {:02X}", t.class, t.code, t.code1),
                    theme::subtext(),
                );
            });
        } else {
            ui.label(
                RichText::new("点击上方键盘中的任意键开始配置高级键。")
                    .size(9.5)
                    .color(theme::faint()),
            );
        }
    });
}

fn advanced_editor(
    ctx: &mut HwCtx,
    ui: &mut egui::Ui,
    snap: &KeyboardSnapshot,
    selected: Option<usize>,
) {
    let ready = snap.health_ok();
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "高级键设置");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(idx) = selected {
                    let stage_key = KeyboardCfg::advanced_key(0, idx);
                    if ctx.cfg.keyboard.advanced.contains_key(&stage_key) {
                        ui_kit::badge(ui, "本地已暂存", theme::amber_soft(), theme::amber());
                    }
                }
            });
        });
        ui.add_space(8.0);

        let Some(idx) = selected else {
            ui_kit::notice_card(
                ui,
                theme::subtext(),
                "先选择一个键",
                "在左侧键盘布局中点击目标键，再选择「连发」或「组合键」。",
                None,
            );
            return;
        };

        let stage_key = KeyboardCfg::advanced_key(0, idx);
        let triple = snap.effective(0, idx);
        let device_cfg = advanced_from_triplet(triple);
        let mut draft = ctx
            .cfg
            .keyboard
            .advanced
            .get(&stage_key)
            .cloned()
            .or_else(|| device_cfg.clone())
            .unwrap_or_else(default_advanced_key);
        let before = draft.clone();

        ui.label(
            RichText::new(format!("目标键位：{} · 基础层", key_display(triple, idx)))
                .size(10.0)
                .color(theme::subtext()),
        );
        ui.add_space(6.0);
        let kind_index = if draft.kind == "combo" { 1 } else { 0 };
        if let Some(new_kind) = ui_kit::segmented(ui, &["连发", "组合键"], kind_index) {
            let kind = if new_kind == 1 { "combo" } else { "fire" };
            if draft.kind != kind {
                draft.kind = kind.to_string();
            }
        }
        ui.add_space(8.0);

        if draft.kind == "combo" {
            ui.label(
                RichText::new("组合键修饰键（最多同时选择 2 个）")
                    .size(10.0)
                    .color(theme::subtext()),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (label, bit) in ADV_MODIFIERS {
                    let mut on = draft.modifiers & bit != 0;
                    if ui.checkbox(&mut on, label).changed() {
                        let active = draft.modifiers.count_ones();
                        if on {
                            if active < 2 {
                                draft.modifiers |= bit;
                            }
                        } else {
                            draft.modifiers &= !bit;
                        }
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("基础键").size(10.0).color(theme::subtext()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("kb_advanced_target")
                        .selected_text(
                            RichText::new(if draft.target.label.is_empty() {
                                hid_usage_label(draft.target.code1).to_string()
                            } else {
                                draft.target.label.clone()
                            })
                            .size(10.0),
                        )
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for (group, items) in key_catalog() {
                                let usable: Vec<_> = items
                                    .into_iter()
                                    .filter(|b| b.class == 0x10 && b.code == 0 && b.code1 != 0)
                                    .collect();
                                if usable.is_empty() {
                                    continue;
                                }
                                ui.label(RichText::new(group).size(9.0).color(theme::faint()));
                                ui.horizontal_wrapped(|ui| {
                                    for binding in usable {
                                        let selected = draft.target == binding;
                                        if ui
                                            .selectable_label(
                                                selected,
                                                RichText::new(&binding.label).size(9.5),
                                            )
                                            .clicked()
                                        {
                                            draft.target = binding;
                                        }
                                    }
                                });
                                ui.add_space(2.0);
                            }
                        });
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "写入：0x10 · 修饰 0x{:02X} · 键 {}",
                    draft.modifiers,
                    hid_usage_label(draft.target.code1)
                ))
                .size(9.0)
                .color(theme::faint()),
            );
        } else {
            let continuous = draft.count == 255;
            ui.horizontal(|ui| {
                ui.label(RichText::new("连发间隔").size(10.0).color(theme::subtext()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        egui::DragValue::new(&mut draft.interval_ms)
                            .range(1..=254)
                            .suffix(" ms"),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("触发次数").size(10.0).color(theme::subtext()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled(
                        !continuous,
                        egui::DragValue::new(&mut draft.count)
                            .range(1..=254)
                            .suffix(" 次"),
                    );
                });
            });
            let mut cont = continuous;
            if ui.checkbox(&mut cont, "持续触发（直到松开）").changed() {
                draft.count = if cont { 255 } else { 10 };
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "写入：0x70 · 间隔 {} ms · 次数 {}",
                    draft.interval_ms,
                    if draft.count == 255 {
                        "持续".to_string()
                    } else {
                        draft.count.to_string()
                    }
                ))
                .size(9.0)
                .color(theme::faint()),
            );
        }

        if draft != before {
            ctx.cfg
                .keyboard
                .advanced
                .insert(stage_key.clone(), draft.clone());
            ctx.actions.push(PageAction::Save);
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        let binding = advanced_binding(&draft);
        let staged = ctx.cfg.keyboard.advanced.get(&stage_key).cloned();
        let synced = staged
            .as_ref()
            .map(|adv| binding_matches(&advanced_binding(adv), triple))
            .unwrap_or_else(|| binding_matches(&binding, triple));
        if let Some(adv) = staged.as_ref() {
            ui_kit::badge(
                ui,
                &format!("本地暂存：{}", advanced_summary(adv)),
                theme::amber_soft(),
                theme::amber(),
            );
            ui.add_space(6.0);
        }
        ui.horizontal(|ui| {
            let can = ready && !ctx.keyboard_applying;
            if ui
                .add_enabled_ui(can, |ui| {
                    ui_kit::primary_button(
                        ui,
                        if synced {
                            "重新写入高级键"
                        } else {
                            "下发高级键"
                        },
                        false,
                    )
                })
                .inner
                .clicked()
            {
                ctx.cfg.keyboard.remaps.remove(&stage_key);
                ctx.actions.push(PageAction::Save);
                ctx.actions.push(PageAction::ApplyKeyboardKeymap {
                    layer: 0,
                    index: idx as u16,
                    binding: binding.clone(),
                });
            }
            if ui
                .add_enabled_ui(ready && !ctx.keyboard_applying, |ui| {
                    ui_kit::ghost_button(ui, "恢复默认键位")
                })
                .inner
                .clicked()
            {
                ctx.cfg.keyboard.advanced.remove(&stage_key);
                ctx.cfg.keyboard.remaps.remove(&stage_key);
                ctx.actions.push(PageAction::Save);
                ctx.actions.push(PageAction::ApplyKeyboardKeymap {
                    layer: 0,
                    index: idx as u16,
                    binding: KeyBindingCfg::none(),
                });
            }
            if ctx.keyboard_applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint()));
            }
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Evision V2 实测只支持连发（0x70）与组合键（0x10）。TGL / MT / SOCD / DKS 属于其他 BYKB / 磁轴固件，本页不伪造这些选项。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(9.5).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
}

fn default_advanced_key() -> AdvancedKeyCfg {
    AdvancedKeyCfg {
        kind: "fire".to_string(),
        interval_ms: 50,
        count: 10,
        modifiers: 0x01,
        target: KeyBindingCfg::new(0x10, 0, 0x04, "A"),
    }
}

fn advanced_from_triplet(t: KeyTriplet) -> Option<AdvancedKeyCfg> {
    // Evision V2（YOGO75 PRO）的连发键类别是 0x70；0x14 属于旧版 Evision V1。
    if t.class == 0x70 && t.code > 0 && t.code1 > 0 {
        return Some(AdvancedKeyCfg {
            kind: "fire".to_string(),
            interval_ms: t.code,
            count: t.code1,
            modifiers: 0,
            target: KeyBindingCfg::none(),
        });
    }
    if t.class == 0x10 && t.code > 0 && t.code1 > 0 {
        return Some(AdvancedKeyCfg {
            kind: "combo".to_string(),
            interval_ms: 50,
            count: 10,
            modifiers: t.code,
            target: KeyBindingCfg::new(0x10, 0, t.code1, hid_usage_label(t.code1)),
        });
    }
    None
}

fn advanced_binding(adv: &AdvancedKeyCfg) -> KeyBindingCfg {
    if adv.kind == "combo" {
        let mut label = String::new();
        for (name, bit) in ADV_MODIFIERS {
            if adv.modifiers & bit != 0 {
                if !label.is_empty() {
                    label.push('+');
                }
                label.push_str(name);
            }
        }
        if !label.is_empty() {
            label.push('+');
        }
        label.push_str(if adv.target.label.is_empty() {
            hid_usage_label(adv.target.code1)
        } else {
            &adv.target.label
        });
        KeyBindingCfg::new(0x10, adv.modifiers, adv.target.code1, label)
    } else {
        KeyBindingCfg::new(
            0x70,
            adv.interval_ms.max(1),
            adv.count.max(1),
            advanced_summary(adv),
        )
    }
}

fn advanced_summary(adv: &AdvancedKeyCfg) -> String {
    if adv.kind == "combo" {
        let mut label = String::new();
        for (name, bit) in ADV_MODIFIERS {
            if adv.modifiers & bit != 0 {
                if !label.is_empty() {
                    label.push('+');
                }
                label.push_str(name);
            }
        }
        if !label.is_empty() {
            label.push('+');
        }
        label.push_str(if adv.target.label.is_empty() {
            hid_usage_label(adv.target.code1)
        } else {
            &adv.target.label
        });
        label
    } else if adv.count == 255 {
        format!("连发 {}ms·持续", adv.interval_ms)
    } else {
        format!("连发 {}ms×{}", adv.interval_ms, adv.count)
    }
}

// ---- dot screen -------------------------------------------------------------

fn dot_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let ready = snap.health_ok();
    let mut apply = false;

    if ctx.compact {
        dot_preview(ctx, ui);
        ui.add_space(12.0);
        dot_settings(ctx, ui, &snap);
    } else {
        let total = ui.available_width();
        let gap = 12.0;
        let lw = ((total - gap) * 0.52).max(360.0);
        let rw = (total - gap - lw).max(340.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(lw);
                dot_preview(ctx, ui);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(rw);
                dot_settings(ctx, ui, &snap);
            });
        });
    }
    ui.add_space(12.0);
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let can = ready && !ctx.keyboard_applying;
            if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用到点阵屏", false))
                .inner
                .clicked()
            {
                apply = true;
            }
            if ctx.keyboard_applying {
                ui.spinner();
                ui.label(
                    RichText::new("正在写入点阵屏…")
                        .size(10.0)
                        .color(theme::amber()),
                );
            }
            if !ready {
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if dot_dirty(&snap, &ctx.cfg.keyboard) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(9.5).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "下发流程：读取 0x14 → 只修改 LedTFT 字段 → 0x15 写回。全灭使用亮度 0，不改灯效或按键性能。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
    });
    if apply {
        ctx.actions.push(PageAction::ApplyKeyboardDotLight);
    }
}

fn dot_preview(ctx: &HwCtx, ui: &mut egui::Ui) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "点阵屏预览");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(
                    ui,
                    &format!(
                        "{} · {}",
                        dot_display_name(&ctx.cfg.keyboard),
                        ctx.cfg.keyboard.dot_brightness
                    ),
                    9.5,
                    theme::subtext(),
                );
            });
        });
        ui.add_space(8.0);
        let width = ui.available_width().max(260.0);
        let height = if ctx.compact { 150.0 } else { 190.0 };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let p = ui.painter_at(rect);
        p.rect(
            rect,
            Rounding::same(10.0),
            Color32::from_rgb(8, 8, 10),
            Stroke::new(1.0_f32, theme::border()),
        );
        let cols = 16usize;
        let rows = 6usize;
        let pad = 16.0;
        let cw = (rect.width() - pad * 2.0) / cols as f32;
        let ch = (rect.height() - pad * 2.0) / rows as f32;
        let base = ui_kit::parse_hex(&ctx.cfg.keyboard.dot_color);
        let bright = ctx.cfg.keyboard.dot_brightness as f32 / 255.0;
        for y in 0..rows {
            for x in 0..cols {
                let intensity = dot_intensity(&ctx.cfg.keyboard, x, y, cols, rows);
                if intensity <= 0.02 {
                    continue;
                }
                let color = Color32::from_rgba_unmultiplied(
                    base.r(),
                    base.g(),
                    base.b(),
                    (intensity * bright * 255.0) as u8,
                );
                let center = egui::pos2(
                    rect.left() + pad + x as f32 * cw + cw * 0.5,
                    rect.top() + pad + y as f32 * ch + ch * 0.5,
                );
                p.circle_filled(center, (cw.min(ch) * 0.24).max(2.0), color);
            }
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new("矩阵预览为模式示意；真实点阵分辨率与动画由固件绘制。")
                .size(9.0)
                .color(theme::faint()),
        );
    });
}

fn dot_intensity(cfg: &KeyboardCfg, x: usize, y: usize, cols: usize, rows: usize) -> f32 {
    let mode = if cfg.dot_brightness == 0 {
        -1
    } else {
        cfg.dot_mode as i16
    };
    let fx = x as f32 / cols as f32;
    let fy = y as f32 / rows as f32;
    match mode {
        -1 => 0.0,
        0 => {
            let h = ((x * 73 + y * 131 + 17) % 97) as f32 / 97.0;
            if h > 0.78 {
                h
            } else {
                0.0
            }
        }
        1 => {
            let dx = fx - 0.5;
            let dy = fy - 0.55;
            (1.0 - (dx * dx * 8.0 + dy * dy * 12.0)).max(0.0) * 0.9
        }
        2 => {
            let line = (x as f32 * 0.8) % cols as f32;
            if (line - 8.0).abs() < 1.2 {
                0.95
            } else {
                0.12
            }
        }
        3 => {
            let dx = fx - 0.5;
            let dy = fy - 0.5;
            (1.0 - (dx * dx + dy * dy).sqrt() * 2.2).max(0.0)
        }
        4 => {
            let h = ((x * 31 + y * 7) % 11) as f32 / 11.0;
            if h > 0.55 {
                0.85
            } else {
                0.15
            }
        }
        5 => {
            if x < 9 && y % 2 == 0 {
                0.8
            } else {
                0.08
            }
        }
        7 => {
            let h = ((x * 17 + y * 29 + 5) % 13) as f32 / 13.0;
            if h > 0.5 {
                0.9
            } else {
                0.05
            }
        }
        8 => {
            let dx = fx - 0.5;
            let dy = fy - 0.6;
            let d = (dx * dx + dy * dy).sqrt();
            if (d - 0.25).abs() < 0.08 {
                1.0
            } else {
                0.0
            }
        }
        9 => {
            let wave = ((x as f32 * 0.65).sin() * 0.5 + 0.5) * (1.0 - (fy - 0.5).abs() * 2.0);
            wave.max(0.0) * 0.9
        }
        10 => {
            let dx = (fx - 0.5).abs();
            let dy = fy - 0.55;
            (1.0 - (dx * 6.0 + dy.abs() * 4.0)).max(0.0)
        }
        11 => {
            let h = ((x * 3 + y * 5) % 17) as f32 / 17.0;
            if h > 0.7 {
                0.95
            } else {
                0.1
            }
        }
        12 => {
            if (6..=9).contains(&x) && (1..=3).contains(&y) {
                0.9
            } else {
                0.05
            }
        }
        _ => 0.0,
    }
}

fn dot_settings(ctx: &mut HwCtx, ui: &mut egui::Ui, snap: &KeyboardSnapshot) {
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "点阵屏设置");
        ui.add_space(8.0);

        ui.label(RichText::new("显示模式").size(10.5).color(theme::subtext()));
        ui.add_space(5.0);
        let cols = if ctx.compact { 3 } else { 4 };
        let gap = 5.0;
        let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(68.0);
        for chunk in 0..((DOT_MODES.len() + cols - 1) / cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for j in 0..cols {
                    let Some((name, value)) = DOT_MODES.get(chunk * cols + j) else {
                        break;
                    };
                    let selected = dot_mode_value(&ctx.cfg.keyboard) == *value;
                    let text = RichText::new(*name).size(9.5).color(if selected {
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
                        .rounding(Rounding::same(7.0))
                        .min_size(Vec2::new(w, 28.0));
                    if ui.add(btn).clicked() && !selected {
                        if *value < 0 {
                            ctx.cfg.keyboard.dot_mode = 0;
                            ctx.cfg.keyboard.dot_brightness = 0;
                        } else {
                            if ctx.cfg.keyboard.dot_brightness == 0 {
                                ctx.cfg.keyboard.dot_brightness = 75;
                            }
                            ctx.cfg.keyboard.dot_mode = *value as u8;
                        }
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.label(
            RichText::new("自定义（6）需在 ATK HUB v3 上传图像 / 动画；本页不伪造上传通道。")
                .size(9.0)
                .color(theme::faint()),
        );
        ui.add_space(8.0);

        let off = ctx.cfg.keyboard.dot_brightness == 0;
        let mut brightness = ctx.cfg.keyboard.dot_brightness as f32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("亮度").size(10.5).color(theme::subtext()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(ui, &format!("{:.0} / 255", brightness), 11.0, theme::text());
            });
        });
        if ui_kit::coarse_slider(ui, &mut brightness, 0.0, 255.0, theme::accent()) {
            ctx.cfg.keyboard.dot_brightness = brightness.round() as u8;
        }
        ui.add_space(8.0);

        let mut speed = ctx.cfg.keyboard.dot_speed.min(6) as f32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("速度").size(10.5).color(theme::subtext()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::mono(ui, &format!("{:.0}", speed), 11.0, theme::text());
            });
        });
        if ui_kit::coarse_slider(ui, &mut speed, 0.0, 6.0, theme::accent()) {
            ctx.cfg.keyboard.dot_speed = speed.round() as u8;
        }
        ui.add_space(8.0);

        let color_allowed = !off && ctx.cfg.keyboard.dot_mode != 8;
        if color_allowed {
            ui.label(RichText::new("颜色").size(10.5).color(theme::subtext()));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (hex, name) in PRESET_COLORS {
                    let color = ui_kit::parse_hex(hex);
                    let selected = ctx.cfg.keyboard.dot_color.eq_ignore_ascii_case(hex);
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    ui.painter().circle_filled(rect.center(), 10.0, color);
                    if selected {
                        ui.painter().circle_stroke(
                            rect.center(),
                            12.0,
                            Stroke::new(2.0_f32, theme::accent()),
                        );
                    }
                    if resp.clicked() {
                        ctx.cfg.keyboard.dot_color = hex.to_string();
                    }
                    resp.on_hover_text(name);
                }
            });
            ui.add_space(6.0);
            let mut rgb = {
                let c = ui_kit::parse_hex(&ctx.cfg.keyboard.dot_color);
                [c.r(), c.g(), c.b()]
            };
            ui.horizontal(|ui| {
                let mut hex = ctx.cfg.keyboard.dot_color.clone();
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut hex)
                            .desired_width(86.0)
                            .hint_text("#RRGGBB"),
                    )
                    .changed()
                {
                    let trimmed = hex.trim();
                    if trimmed.len() == 7
                        && trimmed.starts_with('#')
                        && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit())
                    {
                        ctx.cfg.keyboard.dot_color = trimmed.to_ascii_uppercase();
                    }
                }
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    ctx.cfg.keyboard.dot_color =
                        ui_kit::to_hex(Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                }
            });
        } else if !off {
            ui.label(
                RichText::new("此模式固定使用内置配色，颜色不可调。")
                    .size(9.5)
                    .color(theme::faint()),
            );
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(
            RichText::new("设备读数")
                .size(10.0)
                .strong()
                .color(theme::text()),
        );
        ui.add_space(4.0);
        if let Some(f) = snap.keyfunc.as_ref() {
            ui_kit::kv_row(
                ui,
                "模式",
                if f.dot_brightness == 0 {
                    "全灭".to_string()
                } else {
                    dot_mode_name_ui(f.dot_mode)
                }
                .as_str(),
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "亮度 / 速度",
                &format!("{} / {}", f.dot_brightness, 6u8.saturating_sub(f.dot_speed)),
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "颜色",
                &format!(
                    "#{:02X}{:02X}{:02X}",
                    f.dot_color[0], f.dot_color[1], f.dot_color[2]
                ),
                theme::subtext(),
            );
        } else {
            ui.label(
                RichText::new("未读到设备点阵配置")
                    .size(9.5)
                    .color(theme::faint()),
            );
        }
    });
}

fn dot_mode_value(cfg: &KeyboardCfg) -> i16 {
    if cfg.dot_brightness == 0 {
        -1
    } else {
        cfg.dot_mode as i16
    }
}

fn dot_display_name(cfg: &KeyboardCfg) -> String {
    let mode = dot_mode_value(cfg);
    if mode < 0 {
        return "全灭".to_string();
    }
    dot_mode_name_ui(mode as u8)
}

fn dot_mode_name_ui(mode: u8) -> String {
    if mode == 6 {
        return "自定义".to_string();
    }
    DOT_MODES
        .iter()
        .find(|(_, value)| *value >= 0 && *value as u8 == mode)
        .map(|(name, _)| (*name).to_string())
        .unwrap_or_else(|| "未知模式".to_string())
}

fn dot_dirty(snap: &KeyboardSnapshot, cfg: &KeyboardCfg) -> bool {
    let Some(f) = snap.keyfunc.as_ref() else {
        return true;
    };
    let color = ui_kit::parse_hex(&cfg.dot_color);
    f.dot_mode != cfg.dot_mode
        || f.dot_brightness != cfg.dot_brightness
        || 6u8.saturating_sub(f.dot_speed) != cfg.dot_speed.min(6)
        || f.dot_color != [color.r(), color.g(), color.b()]
}

// ---- performance ------------------------------------------------------------

fn performance_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let ready = snap.health_ok();
    let mut apply = false;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "按键性能");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if performance_dirty(&snap, &ctx.cfg.keyboard) {
                    ui_kit::badge(ui, "本地待下发", theme::amber_soft(), theme::amber());
                } else if ready {
                    ui_kit::badge(ui, "与设备一致", theme::mint_soft(), theme::mint());
                }
            });
        });
        ui.add_space(10.0);

        setting_switch(
            ui,
            "Win 键锁定",
            "锁定后 Win 键不触发，避免游戏中误切桌面",
            &mut ctx.cfg.keyboard.win_lock,
        );
        setting_switch(
            ui,
            "WASD 与方向键互换",
            "把 W/A/S/D 与 ↑/←/↓/→ 对调",
            &mut ctx.cfg.keyboard.wasd_exchange,
        );
        setting_switch(
            ui,
            "Win / Mac 模式",
            "切换 macOS 键位映射（Ctrl / Command / Alt）",
            &mut ctx.cfg.keyboard.mac_mode,
        );
        setting_switch(
            ui,
            "六键无冲",
            "开启后同时按下多键不互相屏蔽",
            &mut ctx.cfg.keyboard.six_key,
        );
        setting_switch(
            ui,
            "低延迟模式",
            "把扫描延迟写到 0；关闭时恢复固件默认值 2",
            &mut ctx.cfg.keyboard.low_latency,
        );
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("睡眠时间")
                    .size(12.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let current = SLEEP_OPTIONS
                    .iter()
                    .find(|(_, v)| *v == ctx.cfg.keyboard.sleep_time)
                    .map(|(n, _)| *n)
                    .unwrap_or("自定义");
                egui::ComboBox::from_id_salt("kb_sleep")
                    .selected_text(RichText::new(current).size(10.0))
                    .show_ui(ui, |ui| {
                        for (name, value) in SLEEP_OPTIONS {
                            ui.selectable_value(&mut ctx.cfg.keyboard.sleep_time, value, name);
                        }
                    });
            });
        });
        ui.label(
            RichText::new("只暴露已通过 0x14 / 0x15 验证的字段；未确认的磁轴参数不会显示成可调。")
                .size(9.0)
                .color(theme::faint()),
        );
        ui.add_space(12.0);
        if let Some(f) = snap.keyfunc.as_ref() {
            ui.label(
                RichText::new("设备读数")
                    .size(10.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.add_space(4.0);
            ui_kit::kv_row(
                ui,
                "Win 锁",
                if f.win_lock { "开" } else { "关" },
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "WASD 互换",
                if f.wasd_exchange { "开" } else { "关" },
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "Mac 模式",
                if f.mac_win { "开" } else { "关" },
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "六键无冲",
                if f.six_key { "开" } else { "关" },
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "扫描延迟",
                &format!(
                    "{}（{}）",
                    f.scan_delay,
                    if f.scan_delay == 0 {
                        "低延迟"
                    } else {
                        "默认"
                    }
                ),
                theme::subtext(),
            );
            ui_kit::kv_row(
                ui,
                "睡眠时间",
                &format!("{} 秒", f.sleep_time),
                theme::subtext(),
            );
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let can = ready && !ctx.keyboard_applying;
            if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "应用到键盘", false))
                .inner
                .clicked()
            {
                apply = true;
            }
            if ctx.keyboard_applying {
                ui.spinner();
                ui.label(RichText::new("正在写入…").size(10.0).color(theme::amber()));
            }
            if !ready {
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint()));
            }
        });
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(10.0).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    if apply {
        ctx.actions.push(PageAction::ApplyKeyboardPerformance);
    }
}

fn performance_dirty(snap: &KeyboardSnapshot, cfg: &KeyboardCfg) -> bool {
    let Some(f) = snap.keyfunc.as_ref() else {
        return true;
    };
    f.win_lock != cfg.win_lock
        || f.wasd_exchange != cfg.wasd_exchange
        || f.mac_win != cfg.mac_mode
        || f.six_key != cfg.six_key
        || f.scan_delay != if cfg.low_latency { 0 } else { 2 }
        || f.sleep_time != cfg.sleep_time
}

fn setting_switch(ui: &mut egui::Ui, title: &str, desc: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .size(12.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(RichText::new(desc).size(9.5).color(theme::faint()));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui_kit::switch(ui, value);
        });
    });
    ui.add_space(8.0);
}

// ---- macro ------------------------------------------------------------------

fn macro_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let ready = snap.health_ok();
    let mut add = false;
    let mut remove = None;
    let mut apply = false;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "宏编辑");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui_kit::small_button(ui, "+ 新建宏").clicked() {
                    add = true;
                }
                let n = ctx.cfg.keyboard.macros.len();
                ui_kit::badge(
                    ui,
                    &format!("{n} / 16 槽位"),
                    if n > 16 {
                        theme::danger_soft()
                    } else {
                        theme::extreme()
                    },
                    if n > 16 {
                        theme::danger()
                    } else {
                        theme::subtext()
                    },
                );
            });
        });
        ui.add_space(6.0);
        ui_kit::notice_card(
            ui,
            theme::accent(),
            "宏可写入键盘固件",
            "Evision V2 使用 0x2D 写入宏数据包，最多 16 个宏槽位；每次下发会覆盖设备上现有的 16 个宏槽位。每个步骤按「延时 → 按下 → 按住时长 → 抬起」生成动作。写入前会把本地宏定义与数据包备份到配置目录（备份不含设备原有宏）。",
            None,
        );
        if ctx.cfg.keyboard.macros.len() > 16 {
            ui.add_space(6.0);
            ui.label(
                RichText::new("宏数量超过固件上限 16 个，下发会被拒绝；请先删除多余宏。")
                    .size(9.5)
                    .color(theme::danger()),
            );
        }
        ui.add_space(8.0);
        if ctx.cfg.keyboard.macros.is_empty() {
            ui.label(
                RichText::new("还没有宏。点击右上角「+ 新建宏」开始编辑。")
                    .size(10.0)
                    .color(theme::faint()),
            );
        }
        for (mi, m) in ctx.cfg.keyboard.macros.iter_mut().enumerate() {
            egui::Frame::none()
                .fill(theme::extreme())
                .stroke(Stroke::new(1.0_f32, theme::border()))
                .rounding(Rounding::same(9.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("宏 {}", mi + 1))
                                .size(9.0)
                                .color(theme::faint()),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut m.name)
                                .hint_text("宏名称")
                                .desired_width(150.0),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui_kit::ghost_button(ui, "删除宏").clicked() {
                                remove = Some(mi);
                            }
                        });
                    });
                    ui.add_space(4.0);
                    let mut remove_step: Option<usize> = None;
                    for (si, step) in m.steps.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}", si + 1))
                                    .size(9.0)
                                    .color(theme::faint()),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut step.key)
                                    .hint_text("按键，如 A / Enter")
                                    .desired_width(120.0),
                            );
                            ui.add(
                                egui::DragValue::new(&mut step.delay_ms)
                                    .range(0..=5000)
                                    .suffix(" ms"),
                            );
                            ui.label(RichText::new("按住").size(9.0).color(theme::faint()));
                            ui.add(
                                egui::DragValue::new(&mut step.hold_ms)
                                    .range(1..=5000)
                                    .suffix(" ms"),
                            );
                            if ui_kit::ghost_button(ui, "×").clicked() {
                                remove_step = Some(si);
                            }
                        });
                    }
                    if let Some(si) = remove_step {
                        m.steps.remove(si);
                    }
                    if ui_kit::small_button(ui, "+ 添加步骤").clicked() {
                        m.steps.push(KeyboardMacroStepCfg {
                            key: "A".to_string(),
                            delay_ms: 30,
                            hold_ms: 30,
                        });
                    }
                });
            ui.add_space(6.0);
        }
        if let Some(mi) = remove {
            ctx.cfg.keyboard.macros.remove(mi);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let can = ready
                && !ctx.keyboard_applying
                && !ctx.cfg.keyboard.macros.is_empty()
                && ctx.cfg.keyboard.macros.len() <= 16;
            if ui
                .add_enabled_ui(can, |ui| ui_kit::primary_button(ui, "下发宏到键盘", false))
                .inner
                .clicked()
            {
                apply = true;
            }
            if ctx.keyboard_applying {
                ui.spinner();
                ui.label(
                    RichText::new("正在写入宏…")
                        .size(10.0)
                        .color(theme::amber()),
                );
            }
            if !ready {
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint()));
            } else if ctx.cfg.keyboard.macros.is_empty() {
                ui.label(
                    RichText::new("请先新建至少 1 个宏；空表不会覆盖设备现有宏")
                        .size(10.0)
                        .color(theme::faint()),
                );
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "提示：宏键位绑定在「改键 › 宏」分组中（0x60），选择 M1–M16 后下发到目标键即可触发对应宏。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
        if let Some((ok, msg)) = ctx.keyboard_apply_msg.clone() {
            ui.add_space(6.0);
            ui.label(RichText::new(msg).size(9.5).color(if ok {
                theme::mint()
            } else {
                theme::danger()
            }));
        }
    });
    if add {
        let n = ctx.cfg.keyboard.macros.len() + 1;
        ctx.cfg.keyboard.macros.push(KeyboardMacroCfg {
            name: format!("宏 {n}"),
            steps: vec![KeyboardMacroStepCfg {
                key: "A".to_string(),
                delay_ms: 30,
                hold_ms: 30,
            }],
        });
        ctx.actions.push(PageAction::Save);
    }
    if apply {
        ctx.actions.push(PageAction::ApplyKeyboardMacros);
    }
}

// ---- profiles ---------------------------------------------------------------

fn profile_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let mut apply_name: Option<String> = None;
    let mut delete_name: Option<String> = None;
    let mut save_profile = false;
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "本机配置");
        ui.add_space(6.0);
        ui.label(
            RichText::new("配置保存灯效、性能、改键、高级键、点阵屏与宏到本地；切换配置只更新本地，仍需手动下发到键盘。")
                .size(9.5)
                .color(theme::faint()),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut ctx.cfg.keyboard.active_profile)
                    .hint_text("配置名称")
                    .desired_width(180.0),
            );
            if ui_kit::primary_button(ui, "保存当前配置", false).clicked() {
                save_profile = true;
            }
        });
        ui.add_space(8.0);
        if ctx.cfg.keyboard.profiles.is_empty() {
            ui.label(
                RichText::new("暂无本机配置。")
                    .size(10.0)
                    .color(theme::faint()),
            );
        }
        for p in ctx.cfg.keyboard.profiles.clone() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&p.name)
                        .size(11.5)
                        .strong()
                        .color(theme::text()),
                );
                ui_kit::badge(
                    ui,
                    &format!("{} 改键 / {} 宏", p.remaps.len(), p.macros.len()),
                    theme::extreme(),
                    theme::subtext(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui_kit::ghost_button(ui, "删除").clicked() {
                        delete_name = Some(p.name.clone());
                    }
                    if ui_kit::small_button(ui, "应用").clicked() {
                        apply_name = Some(p.name.clone());
                    }
                });
            });
            ui.add_space(4.0);
        }
    });
    ui.add_space(12.0);

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "设备信息与维护");
        ui.add_space(8.0);
        let snap = &ctx.view.keyboard;
        let ready = snap.health_ok();
        let model = if snap.name.is_empty() {
            "ATK YOGO75 PRO".to_string()
        } else {
            snap.name.clone()
        };
        let firmware = if ready && !snap.firmware.is_empty() {
            snap.firmware.clone()
        } else {
            "n/a".to_string()
        };
        let vid_pid = if ready && snap.vid != 0 && snap.pid != 0 {
            format!("{:04X} / {:04X}", snap.vid, snap.pid)
        } else {
            "n/a".to_string()
        };
        ui_kit::kv_row(ui, "型号", &model, theme::text());
        ui_kit::kv_row(ui, "固件", &firmware, theme::subtext());
        ui_kit::kv_row(ui, "协议", "EVISION V2", theme::subtext());
        ui_kit::kv_row(ui, "VID / PID", &vid_pid, theme::subtext());
        ui.add_space(8.0);
        ui_kit::card_title(ui, "恢复出厂设置");
        ui.label(
            RichText::new(
                "与 ATK HUB v3 同款 0x31 复位：键盘自行恢复全部出厂数据（灯效 / 键位 / 宏 / 性能），\
                 会丢弃设备上的自定义设置。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        ui.add_space(8.0);
        let confirm_id = egui::Id::new("hardware.keyboard.factory_reset_confirm");
        let confirmed = ui.data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false);
        let mut next_confirmed = confirmed;
        let mut do_reset = false;
        ui.horizontal(|ui| {
            let can = ready && !ctx.keyboard_applying;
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
                    RichText::new("键盘全部设置将被清零，可能短暂离线，再次点击确认。")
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
            if ctx.keyboard_applying {
                ui.spinner();
                ui.label(
                    RichText::new("正在下发复位命令…")
                        .size(10.0)
                        .color(theme::amber()),
                );
            }
            if !ready {
                ui.label(RichText::new("键盘未连接").size(10.0).color(theme::faint()));
            }
        });
        if do_reset {
            ctx.actions.push(PageAction::ResetKeyboardFactory);
        }
        ui.data_mut(|d| d.insert_temp(confirm_id, next_confirmed));
        ui.add_space(6.0);
        ui_kit::notice_card(
            ui,
            theme::amber(),
            "固件升级请在 ATK HUB 中操作",
            "本程序不调用 Bootloader 或刷机命令，避免把键盘置于无法恢复的状态。",
            None,
        );
    });

    if save_profile {
        let name = ctx.cfg.keyboard.active_profile.trim().to_string();
        if !name.is_empty() {
            ctx.cfg.keyboard.save_profile(&name);
            ctx.actions.push(PageAction::Save);
        }
    }
    if let Some(name) = apply_name {
        if ctx.cfg.keyboard.load_profile(&name) {
            ctx.actions.push(PageAction::Save);
        }
    }
    if let Some(name) = delete_name {
        ctx.cfg.keyboard.profiles.retain(|p| p.name != name);
        if ctx.cfg.keyboard.active_profile == name {
            ctx.cfg.keyboard.active_profile.clear();
        }
        ctx.actions.push(PageAction::Save);
    }
}

// ---- keyboard test ----------------------------------------------------------

fn test_tab(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = ctx.view.keyboard.clone();
    let pressed = pressed_hid_usages(ui);
    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "键盘测试");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::badge(
                    ui,
                    &format!("按下 {} 键", pressed.len()),
                    theme::accent_soft(),
                    theme::accent(),
                );
            });
        });
        ui.add_space(8.0);
        let _ = keyboard_canvas(
            ui,
            &snap,
            &ctx.cfg.keyboard,
            0,
            None,
            Some(&pressed),
            if ctx.compact { 220.0 } else { 280.0 },
            true,
        );
        ui.add_space(8.0);
        if pressed.is_empty() {
            ui.label(
                RichText::new("按下键盘按键即可在上方高亮；请保持本窗口聚焦。")
                    .size(10.0)
                    .color(theme::faint()),
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                for usage in &pressed {
                    ui_kit::badge(
                        ui,
                        hid_usage_label(*usage),
                        theme::accent_soft(),
                        theme::accent(),
                    );
                }
            });
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new("测试只读取 Windows 前台键盘事件，不通过 HID 轮询；不会影响键盘固件。")
                .size(9.0)
                .color(theme::faint()),
        );
    });
}

fn pressed_hid_usages(ui: &egui::Ui) -> BTreeSet<u8> {
    let keys = ui.input(|i| i.keys_down.clone());
    let mut out = BTreeSet::new();
    for key in keys {
        if let Some(usage) = egui_key_usage(key) {
            out.insert(usage);
        }
    }
    // 修饰键不在 egui::Key 里，单独映射成 HID 修饰键哨兵值。
    let mods = ui.input(|i| i.modifiers);
    if mods.ctrl {
        out.insert(0xE0);
    }
    if mods.shift {
        out.insert(0xE1);
    }
    if mods.alt {
        out.insert(0xE2);
    }
    if mods.mac_cmd || mods.command {
        out.insert(0xE3);
    }
    out
}

// ---- keyboard canvas --------------------------------------------------------

fn layout_rows() -> Vec<Vec<(u16, f32)>> {
    vec![
        (0..=15).map(|i| (i, 1.0)).collect(),
        (16..=30)
            .map(|i| (i, if i == 29 { 2.3 } else { 1.0 }))
            .collect(),
        vec![
            (32, 1.8),
            (33, 1.0),
            (34, 1.0),
            (35, 1.0),
            (36, 1.0),
            (37, 1.0),
            (38, 1.0),
            (39, 1.0),
            (40, 1.0),
            (41, 1.0),
            (42, 1.0),
            (43, 1.0),
            (44, 1.0),
            (45, 1.8),
            (31, 1.0),
        ],
        vec![
            (48, 2.0),
            (49, 1.0),
            (50, 1.0),
            (51, 1.0),
            (52, 1.0),
            (53, 1.0),
            (54, 1.0),
            (55, 1.0),
            (56, 1.0),
            (57, 1.0),
            (58, 1.0),
            (59, 1.0),
            (61, 2.5),
            (62, 1.0),
        ],
        vec![
            (64, 2.2),
            (66, 1.0),
            (67, 1.0),
            (68, 1.0),
            (69, 1.0),
            (70, 1.0),
            (71, 1.0),
            (72, 1.0),
            (73, 1.0),
            (74, 1.0),
            (75, 1.0),
            (77, 2.0),
            (78, 1.0),
            (63, 1.0),
        ],
        vec![
            (80, 1.3),
            (81, 1.3),
            (82, 1.3),
            (85, 6.4),
            (89, 1.0),
            (90, 1.0),
            (92, 1.0),
            (93, 1.0),
            (94, 1.0),
            (95, 1.0),
        ],
    ]
}

fn extra_keys() -> [u16; 5] {
    [46, 47, 112, 114, 113]
}

fn keyboard_canvas(
    ui: &mut egui::Ui,
    snap: &KeyboardSnapshot,
    cfg: &KeyboardCfg,
    layer: u8,
    selected: Option<usize>,
    pressed: Option<&BTreeSet<u8>>,
    height: f32,
    show_labels: bool,
) -> Option<usize> {
    let width = ui.available_width().max(240.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect(
        rect,
        Rounding::same(12.0),
        theme::extreme(),
        Stroke::new(1.0_f32, theme::border()),
    );
    let pad = 10.0;
    let gap = 2.5;
    let rows = layout_rows();
    let main_h = height * 0.78;
    let row_h = (main_h - pad * 2.0 - gap * (rows.len() as f32 - 1.0)) / rows.len() as f32;
    let max_units = rows
        .iter()
        .map(|r| r.iter().map(|(_, w)| *w).sum::<f32>())
        .fold(16.6_f32, f32::max)
        .max(16.6);
    let unit_w = (rect.width() - pad * 2.0) / max_units;
    let mut clicked = None;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    for (row_i, row) in rows.iter().enumerate() {
        let y = rect.top() + pad + row_i as f32 * (row_h + gap);
        let mut x = rect.left() + pad;
        for (idx, units) in row {
            let kw = units * unit_w - gap;
            let kr = egui::Rect::from_min_size(
                egui::pos2(x, y),
                Vec2::new(kw.max(8.0), row_h.max(10.0)),
            );
            x += units * unit_w;
            draw_key(
                &p,
                kr,
                *idx,
                snap,
                cfg,
                layer,
                selected,
                pressed,
                show_labels,
                &mut clicked,
                pointer,
            );
        }
    }
    // 扩展键：显示在主键区下方的一排小键帽。
    let strip_y = rect.top() + main_h + 4.0;
    let strip_h = (rect.bottom() - strip_y - 8.0).max(12.0);
    let slot_w = (rect.width() - pad * 2.0 - gap * 4.0) / 5.0;
    for (i, idx) in extra_keys().iter().enumerate() {
        let kr = egui::Rect::from_min_size(
            egui::pos2(rect.left() + pad + i as f32 * (slot_w + gap), strip_y),
            Vec2::new(slot_w, strip_h),
        );
        draw_key(
            &p,
            kr,
            *idx,
            snap,
            cfg,
            layer,
            selected,
            pressed,
            show_labels,
            &mut clicked,
            pointer,
        );
    }
    clicked
}

#[allow(clippy::too_many_arguments)]
fn draw_key(
    p: &egui::Painter,
    rect: egui::Rect,
    idx: u16,
    snap: &KeyboardSnapshot,
    cfg: &KeyboardCfg,
    layer: u8,
    selected: Option<usize>,
    pressed: Option<&BTreeSet<u8>>,
    show_labels: bool,
    clicked: &mut Option<usize>,
    pointer: Option<egui::Pos2>,
) {
    let t = snap.effective(layer, idx as usize);
    let is_pressed = pressed
        .map(|set| t.class == 0x10 && triplet_pressed(t, set))
        .unwrap_or(false);
    let is_selected = selected == Some(idx as usize);
    let key_color = preview_key_color(cfg, idx as usize);
    let fill = if is_pressed {
        theme::accent()
    } else if is_selected {
        theme::accent_soft()
    } else {
        ui_kit::with_alpha(key_color, 28)
    };
    let stroke = if is_pressed || is_selected {
        Stroke::new(1.6_f32, theme::accent())
    } else {
        Stroke::new(0.8_f32, ui_kit::with_alpha(key_color, 80))
    };
    p.rect(rect, Rounding::same(3.0), fill, stroke);
    if show_labels && rect.height() > 10.0 {
        let label = key_label(t, idx as usize);
        if !label.is_empty() {
            let size = (rect.height() * 0.34).clamp(5.5, 8.5);
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(size),
                if is_pressed {
                    Color32::WHITE
                } else {
                    theme::subtext()
                },
            );
        }
    }
    if let Some(pos) = pointer {
        if rect.contains(pos) && p.ctx().input(|i| i.pointer.any_click()) {
            *clicked = Some(idx as usize);
        }
    }
}

/// 键盘测试用：判断一个 `0x10` 键盘三元组是否被当前按下的键满足。
fn triplet_pressed(t: KeyTriplet, set: &BTreeSet<u8>) -> bool {
    if t.code == 0 && t.code1 == 0 {
        return false;
    }
    let mods_ok = if t.code == 0 {
        true
    } else {
        // 固件修饰位：0x01/0x10 = Ctrl，0x02/0x20 = Shift，0x04/0x40 = Alt，0x08/0x80 = Win。
        modifier_bit_pressed((0x01, 0xE0, 0x10), t.code, set)
            && modifier_bit_pressed((0x02, 0xE1, 0x20), t.code, set)
            && modifier_bit_pressed((0x04, 0xE2, 0x40), t.code, set)
            && modifier_bit_pressed((0x08, 0xE3, 0x80), t.code, set)
    };
    let key_ok = t.code1 == 0 || set.contains(&t.code1);
    mods_ok && key_ok
}

fn modifier_bit_pressed(bits: (u8, u8, u8), code: u8, set: &BTreeSet<u8>) -> bool {
    let (left, usage, right) = bits;
    if code & (left | right) == 0 {
        return true;
    }
    set.contains(&usage)
}

fn preview_key_color(cfg: &KeyboardCfg, idx: usize) -> Color32 {
    let brightness = (cfg.brightness.min(90) as f32 / 90.0).clamp(0.15, 1.0);
    if cfg.lighting_mode == 4 {
        let hue = (idx as f32 * 0.027) % 1.0;
        let c = hsv_to_rgb(hue, 0.55, brightness);
        Color32::from_rgb(c.0, c.1, c.2)
    } else {
        let c = ui_kit::parse_hex(&cfg.color);
        Color32::from_rgb(
            (c.r() as f32 * brightness) as u8,
            (c.g() as f32 * brightness) as u8,
            (c.b() as f32 * brightness) as u8,
        )
    }
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

// ---- key labels -------------------------------------------------------------

fn key_label(t: KeyTriplet, idx: usize) -> String {
    if t.is_zero() {
        return fallback_label(idx).to_string();
    }
    match t.class {
        0x10 => {
            if t.code != 0 {
                let m = modifier_label(t.code);
                if t.code1 == 0 {
                    m.to_string()
                } else {
                    format!("{m}+{}", hid_usage_label(t.code1))
                }
            } else if t.code1 != 0 {
                hid_usage_label(t.code1).to_string()
            } else {
                fallback_label(idx).to_string()
            }
        }
        0x30 => consumer_label(t.code, t.code1).to_string(),
        0x50 => special_label(t.code).to_string(),
        0x60 | 0x61 => {
            if t.code < 16 {
                format!("M{}", t.code + 1)
            } else {
                "宏".to_string()
            }
        }
        0x70 => "连发".to_string(),
        _ => format!("{:02X}:{:02X}", t.class, t.code),
    }
}

fn key_display(t: KeyTriplet, idx: usize) -> String {
    let label = key_label(t, idx);
    if label.is_empty() {
        format!("键位 {idx}")
    } else {
        label
    }
}

fn binding_matches(binding: &KeyBindingCfg, t: KeyTriplet) -> bool {
    binding.class == t.class && binding.code == t.code && binding.code1 == t.code1
}

fn modifier_label(code: u8) -> &'static str {
    match code {
        0x01 => "LCtrl",
        0x02 => "LShift",
        0x04 => "LAlt",
        0x08 => "Win",
        0x10 => "RCtrl",
        0x20 => "RShift",
        0x40 => "RAlt",
        0x80 => "RWin",
        _ => "Mod",
    }
}

fn hid_usage_label(usage: u8) -> &'static str {
    match usage {
        0x04 => "A",
        0x05 => "B",
        0x06 => "C",
        0x07 => "D",
        0x08 => "E",
        0x09 => "F",
        0x0A => "G",
        0x0B => "H",
        0x0C => "I",
        0x0D => "J",
        0x0E => "K",
        0x0F => "L",
        0x10 => "M",
        0x11 => "N",
        0x12 => "O",
        0x13 => "P",
        0x14 => "Q",
        0x15 => "R",
        0x16 => "S",
        0x17 => "T",
        0x18 => "U",
        0x19 => "V",
        0x1A => "W",
        0x1B => "X",
        0x1C => "Y",
        0x1D => "Z",
        0x1E => "1",
        0x1F => "2",
        0x20 => "3",
        0x21 => "4",
        0x22 => "5",
        0x23 => "6",
        0x24 => "7",
        0x25 => "8",
        0x26 => "9",
        0x27 => "0",
        0x28 => "Enter",
        0x29 => "Esc",
        0x2A => "Backspace",
        0x2B => "Tab",
        0x2C => "Space",
        0x2D => "-",
        0x2E => "=",
        0x2F => "[",
        0x30 => "]",
        0x31 => "\\",
        0x33 => ";",
        0x34 => "'",
        0x35 => "`",
        0x36 => ",",
        0x37 => ".",
        0x38 => "/",
        0x39 => "Caps",
        0x3A => "F1",
        0x3B => "F2",
        0x3C => "F3",
        0x3D => "F4",
        0x3E => "F5",
        0x3F => "F6",
        0x40 => "F7",
        0x41 => "F8",
        0x42 => "F9",
        0x43 => "F10",
        0x44 => "F11",
        0x45 => "F12",
        0x46 => "PrtSc",
        0x47 => "ScrLk",
        0x48 => "Pause",
        0x49 => "Insert",
        0x4A => "Home",
        0x4B => "PgUp",
        0x4C => "Delete",
        0x4D => "End",
        0x4E => "PgDn",
        0x4F => "→",
        0x50 => "←",
        0x51 => "↓",
        0x52 => "↑",
        0x53 => "NumLk",
        0x54 => "Num/",
        0x55 => "Num*",
        0x56 => "Num-",
        0x57 => "Num+",
        0x58 => "NumEnter",
        0x59 => "Num1",
        0x5A => "Num2",
        0x5B => "Num3",
        0x5C => "Num4",
        0x5D => "Num5",
        0x5E => "Num6",
        0x5F => "Num7",
        0x60 => "Num8",
        0x61 => "Num9",
        0x62 => "Num0",
        0x63 => "Num.",
        0x64 => "<",
        0x65 => "Menu",
        0x66 => "Power",
        0x67 => "=",
        0x68 => "F13",
        0x69 => "F14",
        0x6A => "F15",
        0x6B => "F16",
        0x6C => "F17",
        0x6D => "F18",
        0x6E => "F19",
        0x6F => "F20",
        0x70 => "F21",
        0x71 => "F22",
        0x72 => "F23",
        0x73 => "F24",
        0xE0 => "LCtrl",
        0xE1 => "LShift",
        0xE2 => "LAlt",
        0xE3 => "Win",
        0xE4 => "RCtrl",
        0xE5 => "RShift",
        0xE6 => "RAlt",
        0xE7 => "RWin",
        _ => "键",
    }
}

fn consumer_label(code: u8, code1: u8) -> &'static str {
    match code as u16 | (code1 as u16) << 8 {
        0x006F => "亮度-",
        0x0070 => "亮度+",
        0x00B3 => "快进",
        0x00B4 => "快退",
        0x00B5 => "下一曲",
        0x00B6 => "上一曲",
        0x00B7 => "停止",
        0x00CD => "播放/暂停",
        0x00E2 => "静音",
        0x00E9 => "音量+",
        0x00EA => "音量-",
        0x018A => "邮件",
        0x0192 => "计算器",
        0x0194 => "我的电脑",
        0x0221 => "搜索",
        0x0223 => "主页",
        0x0224 => "后退",
        0x0225 => "前进",
        0x0227 => "刷新",
        0x0228 => "收藏",
        0x01CB => "旋钮左",
        0x00CF => "旋钮按下",
        _ => "多媒体",
    }
}

fn special_label(code: u8) -> &'static str {
    match code {
        0x02 => "Fn",
        0x41 => "特殊 41",
        0x47 => "旋钮右",
        0x48 => "旋钮左",
        _ => "特殊键",
    }
}

fn fallback_label(idx: usize) -> &'static str {
    match idx {
        0 => "Esc",
        1 => "F1",
        2 => "F2",
        3 => "F3",
        4 => "F4",
        5 => "F5",
        6 => "F6",
        7 => "F7",
        8 => "F8",
        9 => "F9",
        10 => "F10",
        11 => "F11",
        12 => "F12",
        16 => "`",
        17 => "1",
        18 => "2",
        19 => "3",
        20 => "4",
        21 => "5",
        22 => "6",
        23 => "7",
        24 => "8",
        25 => "9",
        26 => "0",
        27 => "-",
        28 => "=",
        29 => "Backspace",
        30 => "Insert",
        31 => "Tab",
        32 => "Q",
        33 => "W",
        34 => "E",
        35 => "R",
        36 => "T",
        37 => "Y",
        38 => "U",
        39 => "I",
        40 => "O",
        41 => "P",
        42 => "[",
        43 => "]",
        44 => "\\",
        45 => "Del",
        48 => "Caps",
        49 => "A",
        50 => "S",
        51 => "D",
        52 => "F",
        53 => "G",
        54 => "H",
        55 => "J",
        56 => "K",
        57 => "L",
        58 => ";",
        59 => "'",
        61 => "Enter",
        62 => "PgUp",
        63 => "PgDn",
        64 => "LShift",
        66 => "Z",
        67 => "X",
        68 => "C",
        69 => "V",
        70 => "B",
        71 => "N",
        72 => "M",
        73 => ",",
        74 => ".",
        75 => "/",
        77 => "RShift",
        78 => "↑",
        80 => "LCtrl",
        81 => "Win",
        82 => "LAlt",
        85 => "Space",
        89 => "RAlt",
        90 => "Fn",
        92 => "RCtrl",
        93 => "←",
        94 => "↓",
        95 => "→",
        46 => "Delete",
        47 => "旋钮",
        112 => "旋钮+",
        113 => "旋钮-",
        114 => "静音",
        _ => "",
    }
}

// ---- key catalog ------------------------------------------------------------

fn key_catalog() -> Vec<(&'static str, Vec<KeyBindingCfg>)> {
    let letters = (0x04u8..=0x1D)
        .map(|u| KeyBindingCfg::new(0x10, 0, u, hid_usage_label(u)))
        .collect::<Vec<_>>();
    let numbers = (0x1Eu8..=0x27)
        .map(|u| KeyBindingCfg::new(0x10, 0, u, hid_usage_label(u)))
        .collect::<Vec<_>>();
    let mut functions = vec![
        KeyBindingCfg::new(0x10, 0, 0x29, "Esc"),
        KeyBindingCfg::new(0x10, 0, 0x2B, "Tab"),
        KeyBindingCfg::new(0x10, 0, 0x39, "CapsLock"),
        KeyBindingCfg::new(0x10, 0, 0x28, "Enter"),
        KeyBindingCfg::new(0x10, 0, 0x2A, "Backspace"),
        KeyBindingCfg::new(0x10, 0, 0x2C, "Space"),
    ];
    for u in 0x3Au8..=0x45 {
        functions.push(KeyBindingCfg::new(0x10, 0, u, hid_usage_label(u)));
    }
    let navigation = vec![
        KeyBindingCfg::new(0x10, 0, 0x49, "Insert"),
        KeyBindingCfg::new(0x10, 0, 0x4C, "Delete"),
        KeyBindingCfg::new(0x10, 0, 0x4A, "Home"),
        KeyBindingCfg::new(0x10, 0, 0x4D, "End"),
        KeyBindingCfg::new(0x10, 0, 0x4B, "PageUp"),
        KeyBindingCfg::new(0x10, 0, 0x4E, "PageDown"),
        KeyBindingCfg::new(0x10, 0, 0x52, "↑"),
        KeyBindingCfg::new(0x10, 0, 0x51, "↓"),
        KeyBindingCfg::new(0x10, 0, 0x50, "←"),
        KeyBindingCfg::new(0x10, 0, 0x4F, "→"),
    ];
    let media = vec![
        KeyBindingCfg::new(0x30, 0xE2, 0x00, "静音"),
        KeyBindingCfg::new(0x30, 0xE9, 0x00, "音量+"),
        KeyBindingCfg::new(0x30, 0xEA, 0x00, "音量-"),
        KeyBindingCfg::new(0x30, 0xCD, 0x00, "播放/暂停"),
        KeyBindingCfg::new(0x30, 0xB5, 0x00, "下一曲"),
        KeyBindingCfg::new(0x30, 0xB6, 0x00, "上一曲"),
        KeyBindingCfg::new(0x30, 0x6F, 0x00, "亮度-"),
        KeyBindingCfg::new(0x30, 0x70, 0x00, "亮度+"),
        KeyBindingCfg::new(0x30, 0x92, 0x01, "计算器"),
        KeyBindingCfg::new(0x30, 0x21, 0x02, "搜索"),
    ];
    let macros = (0..16u8)
        .map(|i| KeyBindingCfg::new(0x60, i, 0, format!("M{}", i + 1)))
        .collect::<Vec<_>>();
    let system = vec![
        KeyBindingCfg::none(),
        KeyBindingCfg::new(0x10, 0x01, 0, "Ctrl"),
        KeyBindingCfg::new(0x10, 0x02, 0, "Shift"),
        KeyBindingCfg::new(0x10, 0x04, 0, "Alt"),
        KeyBindingCfg::new(0x10, 0x08, 0, "Win"),
        KeyBindingCfg::new(0x50, 0x02, 0, "Fn"),
    ];
    vec![
        ("字母", letters),
        ("数字", numbers),
        ("功能", functions),
        ("导航", navigation),
        ("多媒体", media),
        ("宏", macros),
        ("系统", system),
    ]
}

// egui Key -> HID usage（用于键盘测试）。
fn egui_key_usage(key: egui::Key) -> Option<u8> {
    use egui::Key as K;
    Some(match key {
        K::A => 0x04,
        K::B => 0x05,
        K::C => 0x06,
        K::D => 0x07,
        K::E => 0x08,
        K::F => 0x09,
        K::G => 0x0A,
        K::H => 0x0B,
        K::I => 0x0C,
        K::J => 0x0D,
        K::K => 0x0E,
        K::L => 0x0F,
        K::M => 0x10,
        K::N => 0x11,
        K::O => 0x12,
        K::P => 0x13,
        K::Q => 0x14,
        K::R => 0x15,
        K::S => 0x16,
        K::T => 0x17,
        K::U => 0x18,
        K::V => 0x19,
        K::W => 0x1A,
        K::X => 0x1B,
        K::Y => 0x1C,
        K::Z => 0x1D,
        K::Num1 => 0x1E,
        K::Num2 => 0x1F,
        K::Num3 => 0x20,
        K::Num4 => 0x21,
        K::Num5 => 0x22,
        K::Num6 => 0x23,
        K::Num7 => 0x24,
        K::Num8 => 0x25,
        K::Num9 => 0x26,
        K::Num0 => 0x27,
        K::Enter => 0x28,
        K::Escape => 0x29,
        K::Backspace => 0x2A,
        K::Tab => 0x2B,
        K::Space => 0x2C,
        K::Minus => 0x2D,
        K::Equals | K::Plus => 0x2E,
        K::OpenBracket => 0x2F,
        K::CloseBracket => 0x30,
        K::Backslash | K::Pipe => 0x31,
        K::Semicolon | K::Colon => 0x33,
        K::Quote => 0x34,
        K::Backtick => 0x35,
        K::Comma => 0x36,
        K::Period => 0x37,
        K::Slash | K::Questionmark => 0x38,
        K::F1 => 0x3A,
        K::F2 => 0x3B,
        K::F3 => 0x3C,
        K::F4 => 0x3D,
        K::F5 => 0x3E,
        K::F6 => 0x3F,
        K::F7 => 0x40,
        K::F8 => 0x41,
        K::F9 => 0x42,
        K::F10 => 0x43,
        K::F11 => 0x44,
        K::F12 => 0x45,
        K::Insert => 0x49,
        K::Delete => 0x4C,
        K::Home => 0x4A,
        K::End => 0x4D,
        K::PageUp => 0x4B,
        K::PageDown => 0x4E,
        K::ArrowRight => 0x4F,
        K::ArrowLeft => 0x50,
        K::ArrowDown => 0x51,
        K::ArrowUp => 0x52,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advanced_fire_and_combo_triplets() {
        let fire = AdvancedKeyCfg {
            kind: "fire".to_string(),
            interval_ms: 50,
            count: 10,
            modifiers: 0,
            target: KeyBindingCfg::none(),
        };
        let binding = advanced_binding(&fire);
        assert_eq!((binding.class, binding.code, binding.code1), (0x70, 50, 10));
        let decoded = advanced_from_triplet(KeyTriplet::new(0x70, 50, 10)).expect("fire");
        assert_eq!(decoded.kind, "fire");
        assert_eq!((decoded.interval_ms, decoded.count), (50, 10));
        // 0x14 只属于旧版 Evision V1，0x72 不是连发类别；都不能误判成高级键。
        assert!(advanced_from_triplet(KeyTriplet::new(0x14, 50, 10)).is_none());
        assert!(advanced_from_triplet(KeyTriplet::new(0x72, 50, 10)).is_none());

        let combo = AdvancedKeyCfg {
            kind: "combo".to_string(),
            interval_ms: 50,
            count: 10,
            modifiers: 0x03,
            target: KeyBindingCfg::new(0x10, 0, 0x04, "A"),
        };
        let binding = advanced_binding(&combo);
        assert_eq!(
            (binding.class, binding.code, binding.code1),
            (0x10, 0x03, 0x04)
        );
        let decoded = advanced_from_triplet(KeyTriplet::new(0x10, 0x03, 0x04)).expect("combo");
        assert_eq!(decoded.kind, "combo");
        assert_eq!(decoded.modifiers, 0x03);
        assert_eq!(decoded.target.code1, 0x04);
    }

    #[test]
    fn dot_off_and_mode_names() {
        let mut cfg = KeyboardCfg::default();
        cfg.dot_brightness = 0;
        assert_eq!(dot_mode_value(&cfg), -1);
        assert_eq!(dot_display_name(&cfg), "全灭");
        cfg.dot_brightness = 75;
        cfg.dot_mode = 12;
        assert_eq!(dot_mode_value(&cfg), 12);
        assert_eq!(dot_display_name(&cfg), "YOGO");
        assert_eq!(dot_mode_name_ui(8), "夜间烟花");
    }

    #[test]
    fn macro_catalog_has_sixteen_slots() {
        let groups = key_catalog();
        let macros = groups
            .iter()
            .find(|(name, _)| *name == "宏")
            .map(|(_, items)| items)
            .expect("macro group");
        assert_eq!(macros.len(), 16);
        assert_eq!(macros[0].label, "M1");
        assert_eq!(
            (macros[0].class, macros[0].code, macros[0].code1),
            (0x60, 0, 0)
        );
        assert_eq!(key_label(KeyTriplet::new(0x60, 1, 0), 0), "M2");
    }
}
