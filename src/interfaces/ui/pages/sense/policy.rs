//! 锁屏策略：场景预设、离开判定、锁定动作、解锁策略、安全兜底、授权人脸。

use super::{fmt_minutes, setting_row, two_col, SenseCtx, AWAY_STEPS};
use crate::infrastructure::config::LockAction;
use crate::interfaces::ui::kit::{self as ui_kit, CamFrame};
use crate::interfaces::ui::pages::PageAction;
use crate::interfaces::ui::theme;
use eframe::egui;
use egui::{Align, Layout, RichText, Rounding, Sense, Stroke, Ui, Vec2};

pub fn ui(ctx: &mut SenseCtx, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui_kit::page_title(ui, "锁屏策略", "离开多久锁 · 谁能解锁");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui_kit::status_pill(
                ui,
                if ctx.cfg.enable {
                    "策略已启用"
                } else {
                    "已停用"
                },
                if ctx.cfg.enable {
                    theme::accent()
                } else {
                    theme::faint()
                },
            );
            ui.add_space(8.0);
            super::master_switch(ui, ctx);
        });
    });
    ui.add_space(10.0);

    presets(ctx, ui);
    ui.add_space(12.0);

    two_col(ui, ctx.compact, 0.5, 12.0, |ui, right| {
        if !right {
            away_card(ctx, ui);
            ui.add_space(12.0);
            actions_card(ctx, ui);
        } else {
            unlock_card(ctx, ui);
            ui.add_space(12.0);
            fallback_card(ctx, ui);
        }
    });
    ui.add_space(12.0);

    two_col(ui, ctx.compact, 0.5, 12.0, |ui, right| {
        if !right {
            faces_card(ctx, ui);
        } else {
            recent_card(ctx, ui);
        }
    });
}

// ---- 场景预设 ---------------------------------------------------------------

struct Preset {
    name: &'static str,
    desc: &'static str,
    away: u32,
    pin: bool,
    stranger: bool,
    auto_unlock: bool,
}

const PRESETS: [Preset; 3] = [
    Preset {
        name: "办公室",
        desc: "30s · 应用锁屏 · 已录入人脸自动解锁",
        away: 30,
        pin: false,
        stranger: true,
        auto_unlock: true,
    },
    Preset {
        name: "家庭",
        desc: "60s · 仅本人解锁",
        away: 60,
        pin: false,
        stranger: false,
        auto_unlock: true,
    },
    Preset {
        name: "公共空间",
        desc: "10s · 仅手动解锁 · 陌生人立即锁定",
        away: 10,
        pin: true,
        stranger: true,
        auto_unlock: false,
    },
];

fn selected_preset(cfg: &crate::infrastructure::config::SenseCfg) -> Option<usize> {
    // 设计稿只按「离开秒数 + 是否要 PIN」区分预设：这三组在二维上已互不相同，
    // 再把陌生人策略算进来会让用户手动改过它之后整组预设都显示未选中。
    PRESETS
        .iter()
        .position(|p| p.away == cfg.away_secs && p.pin == cfg.require_pin)
}

fn presets(ctx: &mut SenseCtx, ui: &mut Ui) {
    let selected = selected_preset(ctx.cfg);
    let cols = if ctx.compact || ui.available_width() < 620.0 {
        1
    } else {
        3
    };
    let gap = 12.0;
    let w = ui.available_width();
    let card_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;

    let mut clicked: Option<usize> = None;
    for row in 0..(PRESETS.len() + cols - 1) / cols {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for c in 0..cols {
                let i = row * cols + c;
                if i >= PRESETS.len() {
                    continue;
                }
                let p = &PRESETS[i];
                let on = selected == Some(i);
                let resp = egui::Frame::none()
                    .fill(if on {
                        theme::accent_soft()
                    } else {
                        theme::card()
                    })
                    .stroke(Stroke::new(
                        if on { 1.5_f32 } else { 1.0_f32 },
                        if on { theme::accent() } else { theme::border() },
                    ))
                    .rounding(Rounding::same(ui_kit::CARD_R))
                    .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                    .show(ui, |ui| {
                        // `Frame::show` 继承父 Ui 的排版方向；网格在
                        // `horizontal_top` 里，必须显式切成竖向，否则卡片内容横排。
                        ui.vertical(|ui| {
                            ui.set_width(card_w - 28.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(p.name)
                                        .size(12.5)
                                        .strong()
                                        .color(theme::text()),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if on {
                                        ui_kit::badge(ui, "当前", theme::accent(), theme::card());
                                    }
                                });
                            });
                            ui.add_space(2.0);
                            ui.label(RichText::new(p.desc).size(9.5).color(if on {
                                theme::accent_deep()
                            } else {
                                theme::faint()
                            }));
                        });
                    })
                    .response;
                let resp = resp
                    .interact(Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
        });
    }

    if let Some(i) = clicked {
        let p = &PRESETS[i];
        ctx.cfg.away_secs = p.away;
        ctx.cfg.require_pin = p.pin;
        ctx.cfg.stranger_lock = p.stranger;
        ctx.cfg.auto_unlock = p.auto_unlock;
        ctx.actions.push(PageAction::Save);
    }
}

// ---- 离开判定 ---------------------------------------------------------------

fn away_card(ctx: &mut SenseCtx, ui: &mut Ui) {
    ui_kit::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "离开判定");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("三步协同 · 避免误锁")
                        .size(9.0)
                        .color(theme::faint()),
                );
            });
        });
        ui.add_space(8.0);

        let idx = super::away_index(ctx.cfg.away_secs);
        let labels: Vec<String> = AWAY_STEPS.iter().map(|s| format!("{}s", s)).collect();
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let picked = {
            let mut picked = None;
            setting_row(
                ui,
                "人脸消失时长",
                "连续检测不到人脸达到此时长后锁定；没有摄像头时不进行感知",
                super::segments_width(ui, &refs),
                |ui| {
                    picked = super::segmented_right(ui, &refs, idx);
                },
            );
            picked
        };
        if let Some(i) = picked {
            ctx.cfg.away_secs = AWAY_STEPS[i.min(AWAY_STEPS.len() - 1)];
            ctx.actions.push(PageAction::Save);
        }

        setting_row(
            ui,
            "二次确认",
            "倒计时结束前再做一次宽松检测，防止转头误判",
            40.0,
            |ui| {
                ui_kit::switch(ui, &mut ctx.cfg.confirm_second_pass);
            },
        );
        setting_row(
            ui,
            "全屏暂停",
            "检测到视频 / 游戏 / 演示窗口时不判定离开",
            40.0,
            |ui| {
                ui_kit::switch(ui, &mut ctx.cfg.exempt_fullscreen);
            },
        );
        setting_row(
            ui,
            "输入活动续期",
            "键鼠有输入时重置计时（最长豁免 5 分钟）",
            40.0,
            |ui| {
                let mut on = ctx.cfg.input_reset_secs > 0;
                ui_kit::switch(ui, &mut on);
                if !on && ctx.cfg.input_reset_secs > 0 {
                    ctx.cfg.input_reset_secs = 0;
                    ctx.actions.push(PageAction::Save);
                } else if on && ctx.cfg.input_reset_secs == 0 {
                    ctx.cfg.input_reset_secs = 180;
                    ctx.actions.push(PageAction::Save);
                }
            },
        );
        if ctx.cfg.input_reset_secs > 0 {
            let mut v = ctx.cfg.input_reset_secs as f32;
            ui.add_space(2.0);
            if ui_kit::coarse_slider(ui, &mut v, 0.0, 300.0, theme::accent()) {
                ctx.cfg.input_reset_secs = v.round() as u32;
                ctx.actions.push(PageAction::Save);
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new("0").size(8.5).color(theme::faint()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("上限 5 分").size(8.5).color(theme::faint()));
                    ui.label(
                        RichText::new(format!(
                            "当前 {} 分",
                            fmt_minutes(std::time::Duration::from_secs(
                                ctx.cfg.input_reset_secs as u64
                            ))
                        ))
                        .size(8.5)
                        .strong()
                        .color(theme::accent_deep()),
                    );
                });
            });
        }
    });
}

// ---- 锁定动作 ---------------------------------------------------------------

const ACTIONS: [LockAction; 4] = [
    LockAction::Lock,
    LockAction::MonitorOff,
    LockAction::Mute,
    LockAction::Blur,
];

fn action_icon(a: LockAction) -> &'static str {
    match a {
        LockAction::Lock => "🔒",
        LockAction::MonitorOff => "⏻",
        LockAction::Mute => "🔇",
        LockAction::Blur => "▣",
    }
}

fn action_desc(a: LockAction) -> &'static str {
    match a {
        LockAction::Lock => "按上方锁屏方式执行",
        LockAction::MonitorOff => "关闭显示器",
        LockAction::Mute => "暂停媒体",
        LockAction::Blur => "隐藏壁纸",
    }
}

fn actions_card(ctx: &mut SenseCtx, ui: &mut Ui) {
    ui_kit::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "锁定动作");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("可叠加 · 按顺序执行")
                        .size(9.0)
                        .color(theme::faint()),
                );
            });
        });
        ui.add_space(8.0);

        let cols = if ui.available_width() < 420.0 { 2 } else { 4 };
        let gap = 10.0;
        let w = ui.available_width();
        let tile_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;

        let mut toggled: Option<LockAction> = None;
        for row in 0..(ACTIONS.len() + cols - 1) / cols {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for c in 0..cols {
                    let i = row * cols + c;
                    if i >= ACTIONS.len() {
                        continue;
                    }
                    let a = ACTIONS[i];
                    let on = ctx.cfg.lock_actions.contains(&a);
                    let resp = egui::Frame::none()
                        .fill(if on {
                            theme::accent_soft()
                        } else {
                            theme::card()
                        })
                        .stroke(Stroke::new(
                            if on { 1.2_f32 } else { 1.0_f32 },
                            if on { theme::accent() } else { theme::border() },
                        ))
                        .rounding(Rounding::same(ui_kit::CTL_R))
                        .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(tile_w - 24.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.label(RichText::new(action_icon(a)).size(11.5).color(
                                        if on {
                                            theme::accent()
                                        } else {
                                            theme::subtext()
                                        },
                                    ));
                                    ui.label(
                                        RichText::new(a.label())
                                            .size(11.0)
                                            .strong()
                                            .color(theme::text()),
                                    );
                                });
                                ui.label(
                                    RichText::new(action_desc(a))
                                        .size(9.0)
                                        .color(theme::faint()),
                                );
                            });
                        })
                        .response;
                    let resp = resp
                        .interact(Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        toggled = Some(a);
                    }
                }
            });
        }

        let mut warn = false;
        if let Some(a) = toggled {
            let mut set: Vec<LockAction> = ctx.cfg.lock_actions.clone();
            if let Some(pos) = set.iter().position(|x| *x == a) {
                set.remove(pos);
                if a == LockAction::Lock {
                    warn = true;
                }
            } else {
                set.push(a);
            }
            // 固定顺序：Blur → MonitorOff → Mute → Lock（先软动作，后硬动作）。
            let order = [
                LockAction::Blur,
                LockAction::MonitorOff,
                LockAction::Mute,
                LockAction::Lock,
            ];
            let mut rebuilt: Vec<LockAction> = Vec::new();
            for o in order {
                if set.contains(&o) {
                    rebuilt.push(o);
                }
            }
            if !rebuilt.contains(&LockAction::Lock) {
                rebuilt.push(LockAction::Lock);
                warn = true;
            }
            if rebuilt != ctx.cfg.lock_actions {
                ctx.cfg.lock_actions = rebuilt;
                ctx.actions.push(PageAction::Save);
            }
            if warn {
                super::flash(ui, "policy.need_lock", 2.5);
            }
        }

        if super::flashing(ui, "policy.need_lock") {
            ui.label(
                RichText::new("必须保留锁屏动作：已自动补回「锁定屏幕」")
                    .size(9.5)
                    .strong()
                    .color(theme::danger()),
            );
        }

        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "应用锁屏会保留本地识别并自动解除；系统锁屏进入 Windows 安全桌面，摄像头只能用于唤醒提示。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
    });
}

// ---- 解锁策略 ---------------------------------------------------------------

fn unlock_card(ctx: &mut SenseCtx, ui: &mut Ui) {
    ui_kit::card(ui, |ui| {
        let current_faces = ctx.view.faces.iter().filter(|f| f.current).count();
        let has_faces = current_faces > 0;
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "解锁策略");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(if has_faces {
                        format!(
                            "{} 位已录入 · 阈值 {:.0}% / {:.0}%",
                            current_faces,
                            ctx.cfg.face_threshold_for(
                                crate::domain::sense::model::FaceModelKind::Sface128
                            ) * 100.0,
                            ctx.cfg.face_threshold_for(
                                crate::domain::sense::model::FaceModelKind::ArcFace512
                            ) * 100.0
                        )
                    } else if ctx.view.camera_live {
                        "摄像头已连接 · 尚未录入人脸".to_string()
                    } else {
                        "等待摄像头".to_string()
                    })
                    .size(9.0)
                    .color(theme::faint()),
                );
            });
        });
        ui.add_space(8.0);

        let mut mode = ctx.cfg.lock_mode;
        setting_row(
            ui,
            "锁屏方式",
            match mode {
                crate::infrastructure::config::LockMode::App => {
                    "应用内全屏锁屏；识别到已录入人脸可自动解除（默认，推荐）"
                }
                crate::infrastructure::config::LockMode::System => {
                    "调用 Win+L 进入 Windows 安全桌面；人回来只能唤醒，无法自动登录"
                }
            },
            150.0,
            |ui| {
                let sel = if mode == crate::infrastructure::config::LockMode::System {
                    1
                } else {
                    0
                };
                if let Some(i) = super::segmented_right(ui, &["应用锁屏", "系统锁屏"], sel)
                {
                    mode = if i == 1 {
                        crate::infrastructure::config::LockMode::System
                    } else {
                        crate::infrastructure::config::LockMode::App
                    };
                }
            },
        );
        if mode != ctx.cfg.lock_mode {
            ctx.cfg.lock_mode = mode;
            ctx.actions.push(PageAction::Save);
        }
        if ctx.cfg.lock_mode == crate::infrastructure::config::LockMode::System {
            ui.add_space(6.0);
            ui_kit::notice_card(
                ui,
                theme::amber(),
                "系统锁屏无法由应用解锁",
                "Win+L 会进入 Windows 安全桌面，第三方程序不能注入凭据。想要“回来自动解锁”，请选择应用锁屏；系统锁屏下人脸只用于点亮屏幕和提示。",
                None,
            );
        }

        setting_row(
            ui,
            "回到座位自动解锁",
            if !has_faces {
                "需先在下方「授权人脸」中录入至少一张人脸"
            } else if ctx.cfg.lock_mode == crate::infrastructure::config::LockMode::System {
                "系统锁屏下仅唤醒屏幕；Windows 安全桌面仍需人工认证"
            } else if ctx.cfg.require_pin {
                "当前为「仅手动解锁」，自动解锁不会触发"
            } else if ctx.view.camera_live {
                "识别到已录入本人后立即解除应用级全屏锁屏"
            } else {
                "摄像头尚未出帧；恢复后自动生效"
            },
            40.0,
            |ui| {
                let mut on = ctx.cfg.auto_unlock;
                if ui_kit::switch(ui, &mut on).changed() {
                    ctx.cfg.auto_unlock = on;
                    ctx.actions.push(PageAction::Save);
                }
            },
        );

        let mut manual_only = ctx.cfg.require_pin;
        setting_row(
            ui,
            "解锁方式",
            if manual_only {
                "不提供 PIN 输入；锁屏后只能点「手动解除应用锁屏」"
            } else {
                "命中已录入本人即自动解除；画面中的其他人脸不会阻止解锁"
            },
            146.0,
            |ui| {
                let sel = if manual_only { 1 } else { 0 };
                if let Some(i) = super::segmented_right(ui, &["人脸自动", "仅手动"], sel) {
                    manual_only = i == 1;
                }
            },
        );
        if manual_only != ctx.cfg.require_pin {
            ctx.cfg.require_pin = manual_only;
            ctx.actions.push(PageAction::Save);
        }

        const VERIFY_STEPS: [u32; 4] = [60, 180, 300, 600];
        let verify_sel = VERIFY_STEPS
            .iter()
            .position(|s| *s == ctx.cfg.verify_interval_secs)
            .unwrap_or(1);
        setting_row(
            ui,
            "身份验证间隔",
            "定时核验主身份；期间约每秒巡检多张人脸，没有本人时未授权人脸会提前锁定",
            250.0,
            |ui| {
                if let Some(i) = super::segmented_right(
                    ui,
                    &["1 分钟", "3 分钟", "5 分钟", "10 分钟"],
                    verify_sel,
                ) {
                    ctx.cfg.verify_interval_secs = VERIFY_STEPS[i.min(VERIFY_STEPS.len() - 1)];
                    ctx.actions.push(PageAction::Save);
                }
            },
        );

        const FAIL_STEPS: [u32; 4] = [3, 5, 10, 20];
        let fail_sel = FAIL_STEPS
            .iter()
            .position(|s| *s == ctx.cfg.verify_fail_limit)
            .unwrap_or(1);
        setting_row(
            ui,
            "连续失败锁定",
            "解锁期间连续这么多次定时验证未通过就立即锁屏；验证成功或手动解锁后重新计数",
            250.0,
            |ui| {
                if let Some(i) =
                    super::segmented_right(ui, &["3 次", "5 次", "10 次", "20 次"], fail_sel)
                {
                    ctx.cfg.verify_fail_limit = FAIL_STEPS[i.min(FAIL_STEPS.len() - 1)];
                    ctx.actions.push(PageAction::Save);
                }
            },
        );

        ui.add_space(10.0);
        ui.label(
            RichText::new("双模型相似度阈值")
                .size(11.5)
                .strong()
                .color(theme::text()),
        );
        ui.label(
            RichText::new(
                "两套模型使用各自的分数分布分别判定；任意一套稳定命中已录入本人即可解锁。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
        for kind in crate::domain::sense::model::FaceModelKind::ALL {
            let (lo, hi) = kind.threshold_range();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(kind.label())
                        .size(9.8)
                        .strong()
                        .color(theme::text()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui_kit::badge(
                        ui,
                        &format!("{:.0}%", ctx.cfg.face_threshold_for(kind) * 100.0),
                        theme::accent_soft(),
                        theme::accent_deep(),
                    );
                });
            });
            let mut threshold = ctx.cfg.face_threshold_for(kind).clamp(lo, hi);
            if ui_kit::coarse_slider(ui, &mut threshold, lo, hi, theme::accent()) {
                ctx.cfg.set_face_threshold_for(kind, threshold);
                ctx.actions.push(PageAction::Save);
            }
            ui.label(
                RichText::new(format!(
                    "默认 {:.0}% · 推荐 {:.0}%–{:.0}%",
                    kind.default_threshold() * 100.0,
                    (kind.default_threshold() - 0.05) * 100.0,
                    (kind.default_threshold() + 0.05) * 100.0
                ))
                .size(8.5)
                .color(theme::faint()),
            );
            ui.add_space(4.0);
        }
        ui.label(
            RichText::new(
                "使用最近约 3–4 秒的多帧综合相似度：至少两帧一致且均值达到阈值才解锁，单帧高分不会单独放行。",
            )
            .size(9.0)
            .color(theme::faint()),
        );

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "立即解锁条件");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(if has_faces {
                        "识别到已录入本人即判定"
                    } else {
                        "录入人脸后才能自动解锁"
                    })
                    .size(9.0)
                    .color(theme::faint()),
                );
            });
        });
        let face = ctx.view.status.face.as_ref();
        let lowest_threshold = crate::domain::sense::model::FaceModelKind::ALL
            .iter()
            .map(|kind| ctx.cfg.face_threshold_for(*kind))
            .fold(f32::INFINITY, f32::min);
        let similarity_ok = face.and_then(|f| {
            f.verified
                .then(|| f.enrolled && f.similarity >= lowest_threshold)
        });
        let items: [(&str, Option<bool>); 6] = [
            ("本地已录入至少一张人脸", Some(has_faces)),
            (
                "锁屏方式为应用锁屏",
                Some(ctx.cfg.lock_mode == crate::infrastructure::config::LockMode::App),
            ),
            ("自动解锁开关已开启", Some(ctx.cfg.auto_unlock)),
            ("最近一次验证相似度达到阈值", similarity_ok),
            ("摄像头正在出帧", Some(ctx.view.camera_live)),
            ("画面中的其他人脸不阻止本人解锁", Some(true)),
        ];
        // 行优先铺：读起来是「左、右、左、右」，而不是先读完整列。
        let rows = (items.len() + 1) / 2;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let w = (ui.available_width() - 12.0) / 2.0;
            for col in 0..2 {
                ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(w);
                    for r in 0..rows {
                        let idx = r * 2 + col;
                        let Some((text, ok)) = items.get(idx) else {
                            continue;
                        };
                        match ok {
                            Some(true) => super::check_item(ui, true, text, theme::mint()),
                            Some(false) => super::check_item(ui, false, text, theme::danger()),
                            None => super::pending_item(ui, text),
                        }
                    }
                });
            }
        });
        ui.label(
            RichText::new(
                "「—」表示还没有完成一次定时验证；只有确实命中本地特征库的人脸才会触发自动解锁。",
            )
            .size(9.0)
            .color(theme::faint()),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("ⓘ").size(10.5).color(theme::accent()));
            ui.label(
                RichText::new(
                    "应用锁屏由本程序绘制和解除，不注入系统密码；切到 Windows 系统锁屏后无法绕过安全桌面。",
                )
                    .size(9.0)
                    .color(theme::subtext()),
            );
        });
    });
}

// ---- 安全兜底 ---------------------------------------------------------------

fn fallback_card(ctx: &mut SenseCtx, ui: &mut Ui) {
    ui_kit::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "安全兜底");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("防止把自己锁在外面")
                        .size(9.0)
                        .color(theme::faint()),
                );
            });
        });
        ui.add_space(8.0);
        let cols = if ui.available_width() < 380.0 { 1 } else { 2 };
        let gap = 10.0;
        let w = ui.available_width();
        let cell_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;
        let items: [(&str, &str, &str, &str); 4] = [
            (
                "policy.fb_pin",
                "识别未命中",
                "保留「手动解除应用锁屏」入口",
                "已生效",
            ),
            (
                "policy.fb_cam",
                "摄像头不可用",
                "暂停智能感知，不自动锁屏",
                "已生效",
            ),
            (
                "policy.fb_stranger",
                "陌生人脸",
                "本人出现时仍可立即解除",
                if ctx.cfg.stranger_lock {
                    "已生效"
                } else {
                    "已关闭"
                },
            ),
            (
                "policy.fb_mislock",
                "系统锁屏",
                "由 Windows 安全桌面完成认证",
                "安全桌面",
            ),
        ];
        for row in 0..(items.len() + cols - 1) / cols {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for c in 0..cols {
                    let i = row * cols + c;
                    if i >= items.len() {
                        continue;
                    }
                    let (key, title, desc, state) = items[i];
                    ui.allocate_ui_with_layout(
                        Vec2::new(cell_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui_kit::soft_block(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(title)
                                            .size(11.0)
                                            .strong()
                                            .color(theme::text()),
                                    );
                                    let _ = key;
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui_kit::badge(
                                            ui,
                                            state,
                                            if state == "已生效" {
                                                theme::mint_soft()
                                            } else {
                                                theme::extreme()
                                            },
                                            if state == "已生效" {
                                                theme::mint()
                                            } else {
                                                theme::faint()
                                            },
                                        );
                                    });
                                });
                                ui.label(RichText::new(desc).size(9.3).color(theme::faint()));
                            });
                        },
                    );
                }
            });
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "没有摄像头时完全不进行智能感知，也不会改用键鼠空闲检测锁屏；陌生人锁定后，已录入本人出现在画面中会立即解除。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
    });
}

// ---- 授权人脸 ---------------------------------------------------------------

fn faces_card(ctx: &mut SenseCtx, ui: &mut Ui) {
    ui_kit::card(ui, |ui| {
        let count = ctx.view.faces.iter().filter(|f| f.current).count();
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "授权人脸");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{count} 人 · 128 + 512 双模型 · {}",
                        if ctx.view.model_ready {
                            "双模型就绪"
                        } else {
                            "模型准备中"
                        }
                    ))
                    .size(9.0)
                    .color(theme::faint()),
                );
            });
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!("推理后端：{}", ctx.view.compute_backend))
                .size(9.0)
                .color(if ctx.view.compute_backend.starts_with("DirectML") {
                    theme::mint()
                } else {
                    theme::faint()
                }),
        );
        ui.add_space(4.0);

        ui.label(
            RichText::new(
                "录入一次会同时生成 SFace 128 维与 ArcFace 512 维两套特征；识别时两套模型同时参与，不需要切换或重新录入。",
            )
            .size(9.0)
            .color(theme::faint()),
        );
        ui.add_space(6.0);

        for status in &ctx.view.model_statuses {
            ui_kit::soft_block(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(status.kind.label())
                            .size(11.0)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (text, color) = if status.ready {
                            ("已就绪", theme::mint())
                        } else if status.downloading {
                            ("下载中", theme::amber())
                        } else if status.error.is_some() {
                            ("等待重试", theme::danger())
                        } else {
                            ("未下载", theme::faint())
                        };
                        ui.label(RichText::new(text).size(9.0).color(color));
                    });
                });
                ui.label(
                    RichText::new(format!(
                        "{} · 约 {:.0} MB · {}",
                        status.kind.description(),
                        status.kind.approx_mb(),
                        status.kind.license()
                    ))
                    .size(9.0)
                    .color(theme::faint()),
                );
                if status.downloading {
                    let total = status.total.max(1) as f32;
                    let frac = (status.downloaded as f32 / total).clamp(0.0, 1.0);
                    ui.add(
                        egui::ProgressBar::new(frac)
                            .desired_width(ui.available_width())
                            .fill(theme::accent())
                            .text(format!(
                                "{:.1} / {:.1} MB",
                                status.downloaded as f64 / 1_048_576.0,
                                status.total as f64 / 1_048_576.0
                            )),
                    );
                } else if !status.ready {
                    ui.horizontal_wrapped(|ui| {
                        if ui_kit::primary_button(ui, "下载", false).clicked() {
                            ctx.actions.push(PageAction::DownloadFaceModel(status.kind));
                        }
                        if ui_kit::small_button(ui, "导入离线模型").clicked() {
                            ctx.actions.push(PageAction::ImportFaceModel(status.kind));
                        }
                        if let Some(retry) = status.retry_in {
                            ui.label(
                                RichText::new(format!(
                                    "{} 分 {} 秒后自动重试",
                                    retry.as_secs() / 60,
                                    retry.as_secs() % 60
                                ))
                                .size(8.8)
                                .color(theme::faint()),
                            );
                        }
                    });
                }
                if let Some(err) = status.error.as_ref() {
                    ui.label(
                        RichText::new(format!("最近一次失败：{err}"))
                            .size(8.8)
                            .color(theme::danger()),
                    );
                }
            });
            ui.add_space(4.0);
        }

        if cfg!(windows) && !ctx.view.runtime_ready {
            ui_kit::soft_block(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("ONNX Runtime + DirectML")
                            .size(10.5)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(if ctx.view.runtime_downloading {
                                "后台下载中"
                            } else {
                                "未就绪"
                            })
                            .size(9.0)
                            .color(if ctx.view.runtime_downloading {
                                theme::amber()
                            } else {
                                theme::faint()
                            }),
                        );
                    });
                });
                ui.label(
                    RichText::new(
                        "Windows GPU 加速所需；缺失时仍可用 CPU。启动后台自动下载，失败后每 10 分钟重试一次。",
                    )
                    .size(9.0)
                    .color(theme::faint()),
                );
                if let Some(err) = ctx.view.runtime_error.as_ref() {
                    ui.label(
                        RichText::new(format!("最近一次失败：{err}"))
                            .size(8.8)
                            .color(theme::danger()),
                    );
                }
                if let Some(retry) = ctx.view.runtime_retry_in {
                    ui.label(
                        RichText::new(format!(
                            "{} 分 {} 秒后自动重试",
                            retry.as_secs() / 60,
                            retry.as_secs() % 60
                        ))
                        .size(8.8)
                        .color(theme::faint()),
                    );
                }
                if !ctx.view.runtime_downloading
                    && ui_kit::small_button(ui, "手动下载运行库").clicked()
                {
                    ctx.actions.push(PageAction::DownloadSenseDependencies);
                }
            });
            ui.add_space(4.0);
        }
        let missing = ctx.view.model_statuses.iter().any(|status| !status.ready)
            || (cfg!(windows) && !ctx.view.runtime_ready);
        if missing {
            ui.horizontal_wrapped(|ui| {
                if ui_kit::primary_button(ui, "下载全部缺失依赖", false).clicked() {
                    ctx.actions.push(PageAction::DownloadSenseDependencies);
                }
                ui.label(
                    RichText::new(format!(
                        "下载失败会等待 {} 分钟后自动重试；也可随时手动下载",
                        ctx.view.dependency_retry_secs / 60
                    ))
                    .size(8.8)
                    .color(theme::faint()),
                );
            });
            ui.add_space(6.0);
        }

        if let Some(enroll) = ctx.view.enrolling.as_ref() {
            ui_kit::soft_block(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("正在录入「{}」", enroll.name))
                            .size(11.5)
                            .strong()
                            .color(theme::text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui_kit::small_button(ui, "取消录入").clicked() {
                            ctx.actions.push(PageAction::CancelFaceEnroll);
                        }
                    });
                });
                ui.add_space(6.0);
                let current = (enroll.samples + 1).min(enroll.needed.max(1));
                ui_kit::camera_frame(
                    ui,
                    220.0,
                    &CamFrame {
                        label: if ctx.view.camera_live {
                            "录入取景 · 128 + 512 同步采样".to_string()
                        } else {
                            "等待摄像头画面".to_string()
                        },
                        present: false,
                        authorized: false,
                        masked: false,
                        live: ctx.view.camera_live,
                        texture: ctx.view.preview_tex.clone(),
                        bbox: ctx.view.preview_bbox,
                        face_count: ctx.view.face_count,
                        overlay: Some(ui_kit::CamOverlay {
                            title: format!(
                                "第 {current}/{} 步 · {}",
                                enroll.needed,
                                enroll.pose.label()
                            ),
                            detail: enroll.hint.clone(),
                            progress: Some((enroll.samples, enroll.needed)),
                        }),
                    },
                );
                ui.add_space(6.0);
                let frac = enroll.samples as f32 / enroll.needed.max(1) as f32;
                ui.add(
                    egui::ProgressBar::new(frac)
                        .desired_width(ui.available_width())
                        .fill(theme::accent())
                        .text(format!(
                            "{} / {} 个角度 · 当前：{}",
                            enroll.samples,
                            enroll.needed,
                            enroll.pose.label()
                        )),
                );
                ui.label(
                    RichText::new(&enroll.hint)
                        .size(10.5)
                        .strong()
                        .color(theme::accent()),
                );
                ui.label(
                    RichText::new(
                        "画面中会提示当前动作；依次完成正面、左侧、右侧、抬头、低头。每个角度只采样一帧，并同时生成 128 / 512 两套特征。",
                    )
                        .size(9.0)
                        .color(theme::faint()),
                );
            });
            ui.add_space(8.0);
        } else {
            ui.label(
                RichText::new("录入姓名")
                    .size(10.5)
                    .strong()
                    .color(theme::text()),
            );
            ui.add_space(3.0);
            let name_id = egui::Id::new("sense.face.enroll_name");
            let mut name = ui
                .data(|d| d.get_temp::<String>(name_id))
                .unwrap_or_default();
            let resp = ui.add(
                egui::TextEdit::singleline(&mut name)
                    .hint_text("例如：张三")
                    .desired_width(f32::INFINITY),
            );
            let submit = resp.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && !name.trim().is_empty();
            ui.data_mut(|d| d.insert_temp(name_id, name.clone()));
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                let start = ui_kit::primary_button(ui, "开始录入", false).clicked();
                if submit || start {
                    if name.trim().is_empty() {
                        super::flash(ui, "policy.face_name", 2.0);
                    } else {
                        ctx.actions
                            .push(PageAction::StartFaceEnroll(name.trim().to_string()));
                    }
                }
                if !ctx.view.camera_live {
                    if ui_kit::small_button(ui, "请求摄像头权限").clicked() {
                        ctx.actions.push(PageAction::RequestCameraPermission);
                    }
                }
            });
            if super::flashing(ui, "policy.face_name") {
                ui.label(
                    RichText::new("请先填写姓名")
                        .size(9.0)
                        .strong()
                        .color(theme::danger()),
                );
            }
            ui.label(
                RichText::new(if ctx.view.camera_live {
                    "录入会引导完成 5 个角度，侧脸和俯仰样本能明显提高解锁命中率。"
                } else {
                    "没有可用摄像头时无法录入，也不会进行智能感知；接上摄像头后会自动重试。"
                })
                .size(9.0)
                .color(theme::faint()),
            );
            ui.add_space(8.0);
        }

        if count == 0 {
            ui_kit::notice_card(
                ui,
                theme::amber(),
                "尚无授权人脸",
                "128 / 512 两套模型都没有可用档案时不会进行人脸匹配，也不会把用户当成陌生人；请先录入。",
                None,
            );
        }
        if !ctx.view.faces.is_empty() {
            let gap = 10.0;
            let w = ui.available_width();
            let cols = if w < 420.0 { 2 } else { 3 };
            let cell_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;
            let confirm_id = egui::Id::new("sense.face.delete_confirm");
            let confirm = ui
                .data(|d| d.get_temp::<String>(confirm_id))
                .unwrap_or_default();
            let mut next_confirm = confirm.clone();
            let mut delete: Option<String> = None;
            let faces = ctx.view.faces.clone();
            for row in 0..(faces.len() + cols - 1) / cols {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for c in 0..cols {
                        let i = row * cols + c;
                        let Some(face) = faces.get(i) else {
                            continue;
                        };
                        ui.allocate_ui_with_layout(
                            Vec2::new(cell_w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(cell_w);
                                ui_kit::soft_block(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (a, _) = ui
                                            .allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                                        let p = ui.painter();
                                        p.circle_filled(a.center(), 17.0, theme::accent_soft());
                                        p.text(
                                            a.center(),
                                            egui::Align2::CENTER_CENTER,
                                            face.name.chars().next().unwrap_or('人').to_string(),
                                            egui::FontId::proportional(14.0),
                                            theme::accent_deep(),
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&face.name)
                                                    .size(11.0)
                                                    .strong()
                                                    .color(theme::text()),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} 组特征 · {}",
                                                    face.samples,
                                                    face.models
                                                        .iter()
                                                        .map(|kind| kind.label())
                                                        .collect::<Vec<_>>()
                                                        .join(" + ")
                                                ))
                                                .size(9.0)
                                                .color(theme::faint()),
                                            );
                                            if face.models.len()
                                                < crate::domain::sense::model::FaceModelKind::ALL
                                                    .len()
                                            {
                                                ui_kit::badge(
                                                    ui,
                                                    "建议补录双模型",
                                                    theme::amber_soft(),
                                                    theme::amber(),
                                                );
                                            }
                                        });
                                    });
                                    ui.add_space(3.0);
                                    if confirm == face.name {
                                        ui.horizontal(|ui| {
                                            if ui_kit::primary_button(ui, "确认删除", true)
                                                .clicked()
                                            {
                                                delete = Some(face.name.clone());
                                            }
                                            if ui_kit::small_button(ui, "取消").clicked() {
                                                next_confirm.clear();
                                            }
                                        });
                                    } else if ui_kit::small_button(ui, "删除").clicked() {
                                        next_confirm = face.name.clone();
                                    }
                                });
                            },
                        );
                    }
                });
            }
            if let Some(name) = delete {
                next_confirm.clear();
                ctx.actions.push(PageAction::DeleteFace(name));
            }
            ui.data_mut(|d| d.insert_temp(confirm_id, next_confirm));
        }

        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "特征只保存在本机：{}；不上传云端。缩略图仅用于本地管理。",
                ctx.view.face_store_path.display()
            ))
            .size(9.0)
            .color(theme::faint()),
        );
    });
}

// ---- 最近锁定 ---------------------------------------------------------------

fn recent_card(ctx: &mut SenseCtx, ui: &mut Ui) {
    ui_kit::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "最近锁定");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("今日 {} 次", ctx.view.locked_today))
                        .size(9.0)
                        .color(theme::faint()),
                );
            });
        });
        ui.add_space(6.0);
        let rows: Vec<&(String, String)> = ctx
            .view
            .events
            .iter()
            .filter(|(_, t)| t.contains("锁定") || t.contains("锁屏") || t.contains("陌生人"))
            .take(4)
            .collect();
        if rows.is_empty() {
            ui.label(
                RichText::new("今日尚无锁定记录。")
                    .size(10.0)
                    .color(theme::faint()),
            );
        }
        for (time, text) in rows {
            let (fill, color) = if text.contains("陌生人") {
                (theme::danger_soft(), theme::danger())
            } else if text.contains("手动") {
                (theme::extreme(), theme::subtext())
            } else {
                (theme::amber_soft(), theme::amber())
            };
            ui.horizontal(|ui| {
                ui_kit::mono(ui, time, 9.0, theme::faint());
                ui.label(RichText::new(text).size(10.5).color(theme::text()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui_kit::badge(
                        ui,
                        if text.contains("陌生人") {
                            "已拦截"
                        } else if text.contains("手动") {
                            "手动"
                        } else if ctx.cfg.lock_mode
                            == crate::infrastructure::config::LockMode::System
                        {
                            "Win+L"
                        } else {
                            "应用锁"
                        },
                        fill,
                        color,
                    );
                });
            });
        }
        ui.add_space(6.0);
        ui_kit::kv_row(
            ui,
            "陌生人快照",
            if ctx.cfg.stranger_snapshot {
                "开 · 保存在 faces/strangers"
            } else {
                "关"
            },
            theme::faint(),
        );
    });
}
