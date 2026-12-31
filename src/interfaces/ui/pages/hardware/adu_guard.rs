//! 华硕 `ADU.exe` 句柄泄漏守护页面：实时句柄趋势 + 自动/手动强制结束 + 历史记录。

use super::HwCtx;
use crate::application::service::hardware::adu_guard::{effective_threshold, format_handles};
use crate::interfaces::ui::pages::PageAction;
use crate::interfaces::ui::{kit as ui_kit, theme};
use eframe::egui;
use egui::{Align, Layout, RichText, Vec2};

const THRESHOLD_OPTIONS: &[(u32, &str)] = &[
    (2_000, "2,000"),
    (5_000, "5,000"),
    (10_000, "10,000"),
    (20_000, "20,000"),
];
const POLL_OPTIONS: &[(u64, &str)] = &[(5, "5 秒"), (10, "10 秒"), (30, "30 秒"), (60, "60 秒")];

pub fn ui(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let compact = ctx.compact;

    ui.add_space(2.0);
    ui_kit::page_title(
        ui,
        "ADU 句柄守护",
        "监控华硕 ADU.exe 句柄泄漏 · 超阈值自动强制结束",
    );
    ui.add_space(12.0);

    metric_row(ctx, ui);
    ui.add_space(12.0);

    split_cols(ui, compact, 0.58, ctx, monitor_card, policy_card);
    ui.add_space(12.0);

    history_card(ctx, ui);
}

// ---- metrics ---------------------------------------------------------------

fn metric_row(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = &ctx.view.adu_guard;
    let cfg = &ctx.cfg.adu_guard;
    let compact = ctx.compact;
    let gap = 12.0;
    let threshold = effective_threshold(cfg.handle_threshold);

    let (status_text, status_color) = if !snap.supported {
        ("仅 Windows", theme::amber())
    } else if cfg.enabled {
        ("运行中", theme::mint())
    } else {
        ("已暂停", theme::subtext())
    };
    let status_sub = format!(
        "自动结束：{} · 每 {}s",
        if cfg.auto_kill { "开" } else { "关" },
        cfg.poll_secs.clamp(3, 300)
    );

    let has_adu = !snap.processes.is_empty();
    let handle_color = if !has_adu {
        theme::subtext()
    } else if snap.current_handles >= threshold {
        theme::danger()
    } else if snap.current_handles >= threshold * 7 / 10 {
        theme::amber()
    } else {
        theme::mint()
    };
    let handle_value = if has_adu {
        format_handles(snap.current_handles)
    } else {
        "未运行".to_string()
    };
    let handle_unit = if has_adu { "句柄" } else { "" };
    let handle_frac = (snap.current_handles as f32 / threshold as f32).clamp(0.0, 1.0);

    let peak_value = format_handles(snap.peak_handles);
    let peak_sub = format!("触发阈值：{}", format_handles(threshold));
    let kills_value = snap.total_kills.to_string();
    let last_check_sub = match &snap.last_check_time {
        Some(ts) => format!("最近巡检 {ts}"),
        None => "等待首次巡检".to_string(),
    };

    if compact {
        let total = ui.available_width();
        let w = ((total - gap) / 2.0).max(110.0);
        let cw = (w - 30.0).max(60.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "守护状态", status_text, "", status_color);
                ui.add_space(3.0);
                ui.label(RichText::new(&status_sub).size(9.5).color(theme::faint()));
            });
            ui.add_space(gap);
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "ADU 当前句柄", &handle_value, handle_unit, handle_color);
                ui.add_space(6.0);
                ui_kit::bar(ui, handle_frac, handle_color, 5.0);
            });
        });
        ui.add_space(gap);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "本次最高峰值", &peak_value, "句柄", theme::text());
                ui.add_space(3.0);
                ui.label(RichText::new(&peak_sub).size(9.5).color(theme::faint()));
            });
            ui.add_space(gap);
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "累计强制结束", &kills_value, "次", theme::accent());
                ui.add_space(3.0);
                ui.label(
                    RichText::new(&last_check_sub)
                        .size(9.5)
                        .color(theme::faint()),
                );
            });
        });
    } else {
        let w = ((ui.available_width() - gap * 3.0) / 4.0).max(150.0);
        let cw = (w - 30.0).max(60.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "守护状态", status_text, "", status_color);
                ui.add_space(3.0);
                ui.label(RichText::new(&status_sub).size(9.5).color(theme::faint()));
            });
            ui.add_space(gap);
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "ADU 当前句柄", &handle_value, handle_unit, handle_color);
                ui.add_space(6.0);
                ui_kit::bar(ui, handle_frac, handle_color, 5.0);
            });
            ui.add_space(gap);
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "本次最高峰值", &peak_value, "句柄", theme::text());
                ui.add_space(3.0);
                ui.label(RichText::new(&peak_sub).size(9.5).color(theme::faint()));
            });
            ui.add_space(gap);
            metric_cell(ui, w, cw, |ui| {
                ui_kit::metric(ui, "累计强制结束", &kills_value, "次", theme::accent());
                ui.add_space(3.0);
                ui.label(
                    RichText::new(&last_check_sub)
                        .size(9.5)
                        .color(theme::faint()),
                );
            });
        });
    }
}

fn metric_cell(ui: &mut egui::Ui, w: f32, cw: f32, contents: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_max_width(w);
        ui.set_min_width(w);
        ui_kit::card(ui, |ui| {
            ui.set_min_width(cw);
            ui.set_max_width(cw);
            ui.set_min_height(66.0);
            contents(ui);
        });
    });
}

// ---- monitor + policy ------------------------------------------------------

fn monitor_card(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let snap = &ctx.view.adu_guard;
    let threshold = effective_threshold(ctx.cfg.adu_guard.handle_threshold);
    let elevated = ctx.view.elevated;

    let (pill_text, pill_color) = if snap.needs_admin && !elevated {
        ("需管理员权限", theme::amber())
    } else if snap.processes.is_empty() {
        ("未检测到 ADU", theme::subtext())
    } else if snap.current_handles >= threshold {
        ("检测到泄漏", theme::danger())
    } else {
        ("句柄正常", theme::mint())
    };

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "实时监控与句柄趋势");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui_kit::status_pill(ui, pill_text, pill_color);
            });
        });

        if snap.needs_admin && !elevated {
            ui.add_space(6.0);
            if ui_kit::notice_card(
                ui,
                theme::amber(),
                "需要管理员权限",
                "ADU.exe 由系统服务拉起时，普通权限可能无法读取句柄数或强制结束进程。",
                Some("以管理员身份重启"),
            ) {
                ctx.actions.push(PageAction::RestartElevated);
            }
        }

        ui.add_space(8.0);
        let y_max = (threshold as f32 * 1.2)
            .max(snap.peak_handles as f32 * 1.15)
            .max(1000.0);
        let chart_color = if snap.current_handles >= threshold {
            theme::danger()
        } else if snap.current_handles >= threshold * 7 / 10 {
            theme::amber()
        } else {
            theme::accent()
        };
        if snap.handle_history.len() >= 2 {
            ui_kit::line_chart(ui, 118.0, &snap.handle_history, y_max, chart_color);
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "近 {} 次采样 · 图表上限 {} · 告警阈值 {}",
                    snap.handle_history.len(),
                    format_handles(y_max as u32),
                    format_handles(threshold)
                ))
                .size(9.5)
                .color(theme::faint()),
            );
        } else {
            ui_kit::soft_block(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.add_space(22.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("等待更多采样点以绘制句柄趋势曲线…")
                            .size(10.5)
                            .color(theme::subtext()),
                    );
                });
                ui.add_space(22.0);
            });
        }

        ui.add_space(10.0);
        ui.label(
            RichText::new("当前活动进程")
                .size(10.5)
                .strong()
                .color(theme::subtext()),
        );
        ui.add_space(4.0);
        if snap.processes.is_empty() {
            ui_kit::soft_block(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new("当前未检测到 ADU.exe 进程运行。")
                        .size(10.5)
                        .color(theme::subtext()),
                );
            });
        } else {
            for proc_info in &snap.processes {
                let over = proc_info.handles >= threshold;
                ui_kit::soft_block(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui_kit::mono(ui, &format!("PID {}", proc_info.pid), 11.0, theme::text());
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{} 句柄", format_handles(proc_info.handles)))
                                .size(11.0)
                                .strong()
                                .color(if over { theme::danger() } else { theme::text() }),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("{} MB", proc_info.working_set_mb))
                                .size(10.0)
                                .color(theme::subtext()),
                        );
                        ui.add_space(6.0);
                        if over {
                            ui_kit::badge(ui, "泄漏超标", theme::danger_soft(), theme::danger());
                        } else {
                            ui_kit::badge(ui, "正常", theme::mint_soft(), theme::mint());
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui_kit::small_button(ui, "强制结束").clicked() {
                                ctx.actions
                                    .push(PageAction::AduGuardKillNow(Some(proc_info.pid)));
                            }
                        });
                    });
                });
                ui.add_space(4.0);
            }
        }

        if let Some(note) = &snap.last_note {
            ui.add_space(6.0);
            ui.label(RichText::new(note).size(9.8).color(theme::subtext()));
        }
    });
}

fn policy_card(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let cfg = &mut ctx.cfg.adu_guard;

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui_kit::card_title(ui, "自动清理策略与控制");
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("后台持续监控（托盘隐藏时仍生效）")
                    .size(11.0)
                    .color(theme::text()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui_kit::switch(ui, &mut cfg.enabled).changed() {
                    ctx.actions.push(PageAction::Save);
                }
            });
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("超阈值自动强制结束 ADU.exe")
                    .size(11.0)
                    .color(theme::text()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui_kit::switch(ui, &mut cfg.auto_kill).changed() {
                    ctx.actions.push(PageAction::Save);
                }
            });
        });
        ui.add_space(10.0);

        ui.label(
            RichText::new("泄漏句柄阈值")
                .size(10.5)
                .color(theme::subtext()),
        );
        ui.add_space(4.0);
        let th_labels: Vec<&str> = THRESHOLD_OPTIONS.iter().map(|(_, l)| *l).collect();
        let th_sel = THRESHOLD_OPTIONS
            .iter()
            .position(|(v, _)| *v == cfg.handle_threshold)
            .unwrap_or(1);
        if let Some(i) = ui_kit::segmented(ui, &th_labels, th_sel) {
            let next = THRESHOLD_OPTIONS[i].0;
            if cfg.handle_threshold != next {
                cfg.handle_threshold = next;
                ctx.actions.push(PageAction::Save);
            }
        }
        ui.add_space(10.0);

        ui.label(RichText::new("巡检间隔").size(10.5).color(theme::subtext()));
        ui.add_space(4.0);
        let poll_labels: Vec<&str> = POLL_OPTIONS.iter().map(|(_, l)| *l).collect();
        let poll_sel = POLL_OPTIONS
            .iter()
            .position(|(v, _)| *v == cfg.poll_secs)
            .unwrap_or(1);
        if let Some(i) = ui_kit::segmented(ui, &poll_labels, poll_sel) {
            let next = POLL_OPTIONS[i].0;
            if cfg.poll_secs != next {
                cfg.poll_secs = next;
                ctx.actions.push(PageAction::Save);
            }
        }
        ui.add_space(12.0);

        ui.horizontal_wrapped(|ui| {
            if ui_kit::small_button(ui, "立即检测").clicked() {
                ctx.actions.push(PageAction::AduGuardCheckNow);
            }
            if ui_kit::primary_button(ui, "立即强制结束 ADU.exe", true).clicked() {
                ctx.actions.push(PageAction::AduGuardKillNow(None));
            }
        });
        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "触发策略：句柄连续 2 次达到阈值（或单次超过 2 倍阈值）时立即自动强制结束，\
                 防止内核句柄池耗尽拖垮任务管理器与浏览器。",
            )
            .size(9.5)
            .color(theme::faint()),
        );
    });
}

// ---- history ---------------------------------------------------------------

fn history_card(ctx: &mut HwCtx, ui: &mut egui::Ui) {
    let history = &ctx.view.adu_guard.kill_history;

    ui_kit::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui_kit::card_title(ui, "已强制结束记录");
            ui.add_space(6.0);
            ui_kit::badge(
                ui,
                &format!("共 {} 条", history.len()),
                theme::accent_soft(),
                theme::accent(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !history.is_empty() && ui_kit::ghost_button(ui, "清空记录").clicked() {
                    ctx.actions.push(PageAction::AduGuardClearHistory);
                }
            });
        });
        ui.add_space(6.0);

        if history.is_empty() {
            ui.label(
                RichText::new(
                    "暂无强制结束记录。当 ADU.exe 出现句柄泄漏被自动拦截，或你手动点击强制结束后，会在此留档。",
                )
                .size(10.5)
                .color(theme::subtext()),
            );
            return;
        }

        egui::ScrollArea::vertical()
            .id_salt("adu_guard_history_scroll")
            .max_height(260.0)
            .show(ui, |ui| {
                for ev in history {
                    let over = ev.handles >= ev.threshold;
                    ui_kit::soft_block(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui_kit::mono(ui, &ev.timestamp, 10.0, theme::faint());
                            if ev.auto {
                                ui_kit::badge(
                                    ui,
                                    "自动拦截",
                                    theme::accent_soft(),
                                    theme::accent(),
                                );
                            } else {
                                ui_kit::badge(ui, "手动结束", theme::amber_soft(), theme::amber());
                            }
                            ui_kit::mono(ui, &format!("PID {}", ev.pid), 10.5, theme::text());
                            ui.label(
                                RichText::new(format!(
                                    "{} 句柄 / 阈值 {}",
                                    format_handles(ev.handles),
                                    format_handles(ev.threshold)
                                ))
                                .size(10.5)
                                .color(if over {
                                    theme::danger()
                                } else {
                                    theme::text()
                                }),
                            );
                            ui.label(
                                RichText::new(format!("{} MB", ev.working_set_mb))
                                    .size(10.0)
                                    .color(theme::subtext()),
                            );
                            if ev.success {
                                ui_kit::badge(ui, "已结束", theme::mint_soft(), theme::mint());
                            } else {
                                ui_kit::badge(ui, "失败", theme::danger_soft(), theme::danger());
                            }
                        });
                        if !ev.message.is_empty() {
                            ui.add_space(2.0);
                            ui.label(RichText::new(&ev.message).size(9.5).color(theme::subtext()));
                        }
                    });
                    ui.add_space(4.0);
                }
            });
    });
}

// ---- layout helper ---------------------------------------------------------

fn split_cols(
    ui: &mut egui::Ui,
    compact: bool,
    frac: f32,
    ctx: &mut HwCtx,
    left: fn(&mut HwCtx, &mut egui::Ui),
    right: fn(&mut HwCtx, &mut egui::Ui),
) {
    if compact {
        left(ctx, ui);
        ui.add_space(12.0);
        right(ctx, ui);
        return;
    }
    let total = ui.available_width();
    let gap = 12.0;
    let lw = ((total - gap) * frac).max(240.0);
    let rw = (total - gap - lw).max(240.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(Vec2::new(lw, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(lw);
            left(ctx, ui);
        });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(Vec2::new(rw, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(rw);
            right(ctx, ui);
        });
    });
}
